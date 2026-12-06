//! Dynamic CPU bounding-volume hierarchy ([`CullBvh`]) and shared visibility
//! queries ([`VisibilityVolume`], [`ShadowQuery`], [`ProbeQuery`]) for camera,
//! shadow-caster, and probe culling (#239).
//!
//! # Design
//!
//! - **Bulk build (`O(N log N)`)**: iterative top-down median split along each
//!   centroid range's longest axis (`select_nth_unstable_by`), producing a
//!   balanced `ceil(log2 N)` tree even on degenerate or coincident inputs.
//! - **Dynamic updates (`O(1)` typical, `O(log N)` worst-case)**: leaves store
//!   expanded *fat* AABBs (`max(0.25 m, 0.25 * radius)`). Transforms that stay
//!   inside their fat AABB update their exact sphere in `O(1)` without touching
//!   tree topology; larger moves reinsert via a greedy surface-area heuristic.
//! - **Exact parity with linear culling**: frustum walks use 6-bit plane
//!   masking to accept whole interior subtrees without per-leaf dot products,
//!   evaluate [`crate::camera::Frustum::sphere_visible`] at boundary leaves,
//!   keep non-finite or negative-radius spheres in a fail-open side list, and
//!   emit sorted ascending slot indices identical to linear scans.

mod arena;
mod bounds;
mod sync;
mod traverse;
mod views;

use glam::Vec3;

use crate::camera::Frustum;

use arena::BvhArena;
use sync::{
    BvhTables, SlotState, rebuild_storage, remove_slot, sync_dense_tables, sync_dirty_tables,
    upsert_slot,
};

pub use bounds::CullAabb;
pub use views::{LightShadowViews, ProbeQuery, ShadowQuery, VisibilityVolume};

/// Outcome of updating a single slot inside [`CullBvh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullUpdateOutcome {
    /// Previously vacant slot was inserted into the acceleration structure.
    Inserted,
    /// Slot already held bit-identical `(center, radius)` coordinates.
    Unchanged,
    /// Sphere moved inside its existing fat AABB (`O(1)`, zero tree edits).
    UpdatedInPlace,
    /// Sphere escaped its fat AABB and was reinserted (`O(log N)`).
    Reinserted,
}

/// Strategy chosen by [`CullBvh::sync_spheres`] or [`CullBvh::sync_spheres_changed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullSyncMode {
    /// Full `O(N log N)` top-down median-split rebuild.
    BulkRebuild,
    /// Incremental per-slot update preserving existing fat-AABB leaves.
    Incremental,
}

/// Per-frame telemetry returned by [`CullBvh::sync_spheres`] and
/// [`CullBvh::sync_spheres_changed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CullSyncStats {
    /// Whether the sync ran incrementally or triggered a bulk rebuild.
    pub mode: CullSyncMode,
    /// Newly populated slots added during the sync.
    pub inserted: usize,
    /// Active slots updated in `O(1)` inside their fat AABB.
    pub updated_in_place: usize,
    /// Active slots that escaped their fat AABB and were reinserted.
    pub reinserted: usize,
    /// Trailing active slots removed when the input slice shrank.
    pub removed: usize,
    /// Active slots whose `(center, radius)` bits did not change.
    pub unchanged: usize,
}

/// Dynamic CPU visibility acceleration structure over `u32`-indexed bounding
/// spheres, shared across camera frustums, shadow passes, and probes.
#[derive(Debug, Clone, Default)]
pub struct CullBvh {
    /// Iterative fat-AABB hierarchy storing all finite non-negative spheres.
    arena: BvhArena,
    /// Per-slot state indexed by `slot as usize`.
    slots: Vec<SlotState>,
    /// Exact `(center, radius)` sphere per slot for boundary-leaf tests.
    spheres: Vec<(Vec3, f32)>,
    /// Sorted unique slots with non-finite or negative-radius spheres (fail-open).
    fail_open_slots: Vec<u32>,
}

impl CullBvh {
    /// Creates an empty [`CullBvh`] with no allocated storage.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            arena: BvhArena::new(),
            slots: Vec::new(),
            spheres: Vec::new(),
            fail_open_slots: Vec::new(),
        }
    }

    /// Builds a balanced [`CullBvh`] in `O(N log N)` from `spheres` (`0..N`).
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn from_spheres(spheres: &[(Vec3, f32)]) -> Self {
        let mut bvh = Self::new();
        bvh.rebuild(spheres);
        bvh
    }

    /// Clears all indexed spheres and tree nodes while keeping `Vec` capacity.
    pub fn clear(&mut self) {
        self.arena.clear();
        self.slots.clear();
        self.spheres.clear();
        self.fail_open_slots.clear();
    }

    /// Total number of active slots currently tracked by the BVH.
    #[must_use]
    pub fn active_len(&self) -> usize {
        let count = |leaves: usize, fail_open: &[u32]| leaves + fail_open.len();
        count(self.arena.leaf_count, &self.fail_open_slots)
    }

    /// Returns `true` when no active slots are stored in the BVH.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let check = |leaves: usize, fail_open: &[u32]| leaves == 0 && fail_open.is_empty();
        check(self.arena.leaf_count, &self.fail_open_slots)
    }

    /// Rebuilds the entire BVH top-down in `O(N log N)` from `spheres`.
    pub fn rebuild(&mut self, spheres: &[(Vec3, f32)]) {
        let mut tables = BvhTables {
            arena: &mut self.arena,
            slots: &mut self.slots,
            spheres: &mut self.spheres,
            fail_open: &mut self.fail_open_slots,
        };
        rebuild_storage(&mut tables, spheres);
    }

    /// Inserts or updates `slot` with `(center, radius)`, using an `O(1)`
    /// in-place fast path whenever the sphere stays inside its fat AABB.
    pub fn upsert(&mut self, slot: u32, center: Vec3, radius: f32) -> CullUpdateOutcome {
        let mut tables = BvhTables {
            arena: &mut self.arena,
            slots: &mut self.slots,
            spheres: &mut self.spheres,
            fail_open: &mut self.fail_open_slots,
        };
        upsert_slot(&mut tables, slot, center, radius)
    }

    /// Removes `slot` if active, returning `true` when an entry was present.
    pub fn remove(&mut self, slot: u32) -> bool {
        let mut tables = BvhTables {
            arena: &mut self.arena,
            slots: &mut self.slots,
            spheres: &mut self.spheres,
            fail_open: &mut self.fail_open_slots,
        };
        remove_slot(&mut tables, slot)
    }

    /// Synchronizes the BVH with a dense `0..spheres.len()` slice, choosing
    /// bulk rebuild on cold start / major growth and incremental fat-AABB
    /// updates from frame to frame.
    pub fn sync_spheres(&mut self, spheres: &[(Vec3, f32)]) -> CullSyncStats {
        let mut tables = BvhTables {
            arena: &mut self.arena,
            slots: &mut self.slots,
            spheres: &mut self.spheres,
            fail_open: &mut self.fail_open_slots,
        };
        sync_dense_tables(&mut tables, spheres)
    }

    /// Synchronizes the BVH in `O(|dirty_slots| log N)` using explicit dirty
    /// slot indices, handling length growth/shrinkage at the tail automatically.
    pub fn sync_spheres_changed(
        &mut self,
        spheres: &[(Vec3, f32)],
        dirty_slots: &[u32],
    ) -> CullSyncStats {
        let mut tables = BvhTables {
            arena: &mut self.arena,
            slots: &mut self.slots,
            spheres: &mut self.spheres,
            fail_open: &mut self.fail_open_slots,
        };
        sync_dirty_tables(&mut tables, spheres, dirty_slots)
    }

    /// Writes sorted ascending slot indices visible inside `frustum` into `out`,
    /// reusing `out`'s allocation across frames.
    pub fn query_frustum_into(&self, frustum: &Frustum, out: &mut Vec<u32>) {
        out.clear();
        self.arena.query_frustum(frustum, &self.spheres, out);
        out.extend_from_slice(&self.fail_open_slots);
        out.sort_unstable();
    }

    /// Returns sorted ascending slot indices visible inside `frustum`.
    #[must_use]
    pub fn query_frustum(&self, frustum: &Frustum) -> Vec<u32> {
        let mut out = Vec::new();
        self.query_frustum_into(frustum, &mut out);
        out
    }

    /// Writes sorted ascending slot indices overlapping `volume` into `out`.
    pub fn query_volume_into(&self, volume: &VisibilityVolume, out: &mut Vec<u32>) {
        let run = |arena: &BvhArena,
                   spheres: &[(Vec3, f32)],
                   fail_open: &[u32],
                   dst: &mut Vec<u32>| {
            dst.clear();
            match volume {
                VisibilityVolume::Frustum(frustum) => arena.query_frustum(frustum, spheres, dst),
                VisibilityVolume::Sphere { center, radius } => {
                    arena.query_sphere(*center, *radius, spheres, dst);
                }
            }
            dst.extend_from_slice(fail_open);
            dst.sort_unstable();
        };
        run(&self.arena, &self.spheres, &self.fail_open_slots, out);
    }

    /// Returns sorted ascending slot indices overlapping `volume`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn query_volume(&self, volume: &VisibilityVolume) -> Vec<u32> {
        let mut out = Vec::new();
        self.query_volume_into(volume, &mut out);
        out
    }

    /// Evaluates multiple frustums (e.g. CSM cascades, six point-shadow faces,
    /// or six cubemap probe faces) against the shared BVH in one batch.
    #[must_use]
    pub fn query_many_frustums(&self, frustums: &[Frustum]) -> Vec<Vec<u32>> {
        frustums
            .iter()
            .map(|frustum| self.query_frustum(frustum))
            .collect()
    }
}

#[cfg(test)]
mod tests;
