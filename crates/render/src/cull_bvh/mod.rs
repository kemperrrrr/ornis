//! Dynamic CPU bounding-volume hierarchy ([`CullBvh`]) and shared visibility
//! volumes ([`VisibilityVolume`]) for camera, shadow-caster, and probe
//! culling (#239). [`shadow_views`] builds caster volumes from the
//! renderer's own shadow view-projections (legacy, fitted, CSM cascades,
//! spot, point cube faces); [`probe_views`] covers probe captures.
//!
//! # Design
//!
//! - **Bulk build (`O(N log N)`)**: iterative top-down median split along each
//!   centroid range's longest axis (`select_nth_unstable_by`), producing a
//!   balanced `ceil(log2 N)` tree even on degenerate or coincident inputs.
//! - **Dynamic updates (`O(1)` typical, `O(log N)` worst case)**: leaves store
//!   expanded *fat* AABBs (`max(0.25 m, 0.25 * radius)`). Transforms that stay
//!   inside their fat AABB update their exact sphere in `O(1)` without touching
//!   tree topology; larger moves reinsert via a greedy surface-area heuristic.
//! - **Tree quality without rebuild spikes** (#337 F2): every insertion
//!   repairs its path with `O(1)` SAH rotations (Box2D v3), and a budgeted
//!   incremental optimizer reinserts one leaf round-robin per few tree
//!   edits, so the cost of keeping the tree good is bounded by the frame's
//!   own edits. A full rebuild happens only on a cold start, a 2× scene
//!   growth, or when more than half the slots change in one sync (see
//!   `sync.rs`). [`CullBvhShape::sah_cost`] measures the quality.
//! - **Exact parity with linear culling**: frustum walks use 6-bit plane
//!   masking to accept whole interior subtrees without per-leaf dot products
//!   and evaluate [`crate::camera::Frustum::sphere_visible`] at boundary
//!   leaves. Spheres the tree cannot bound (non-finite, negative radius, or
//!   coordinates beyond `±1e18 m`) stay unindexed and are tested with the same
//!   exact predicate on every query. Results are ascending slot indices,
//!   identical to a linear scan.
//! - **Memory**: about 100 B per slot: `2N - 1` nodes of 40 B (fat AABB,
//!   parent, leaf slot or child pair), a 16 B sphere copy, and an 8 B
//!   slot state. That is about 10 MB at 100k slots and 100 MB at 1M.
//!   Slot indices are bounded by [`CullBvh::MAX_SLOTS`].
//!
//! # Call order
//!
//! A query reflects the spheres of the last mutation. When the BVH mirrors
//! a per-frame array (instances, casters), sync it **after** extraction and
//! **before** any query of that frame. A slot index stays meaningful only
//! while the array keeps its order, so a reordered or swap-removed array
//! must go through [`CullBvh::sync_spheres`] (dense), not the dirty-slot
//! path. [`CullBvh::epoch`] increments on every mutation. Callers that
//! cache "synced for frame X" compare it before trusting a query (see
//! [`crate::extraction::BvhFrameCuller`]), and
//! [`CullBvh::matches_spheres`] verifies the content in `O(N)`.

mod arena;
mod bounds;
pub mod probe_views;
mod query;
mod rotate;
pub mod shadow_views;
mod slots;
mod sync;
mod traverse;
mod views;

use glam::Vec3;

use crate::camera::Frustum;

use arena::BvhArena;
use bounds::same_sphere_bits;
use query::TreeView;
use slots::SlotTable;

pub use bounds::CullAabb;
pub use query::CullScratch;
pub use views::{CsmFrame, LightShadowViews, ShadowRig, VisibilityVolume};

/// Outcome of updating a single slot inside [`CullBvh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullUpdateOutcome {
    /// Previously vacant slot became active.
    Inserted,
    /// Slot already held bit-identical `(center, radius)` coordinates.
    Unchanged,
    /// Sphere moved inside its existing fat AABB (`O(1)`, zero tree edits),
    /// or an unindexed sphere changed but stayed unindexable.
    UpdatedInPlace,
    /// Sphere escaped its fat AABB, or switched between indexed and
    /// unindexed, and was relinked (`O(log N)`).
    Reinserted,
}

/// Strategy chosen by [`CullBvh::sync_spheres`] or [`CullBvh::sync_spheres_changed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullSyncMode {
    /// Full `O(N log N)` top-down median-split rebuild from the input.
    BulkRebuild,
    /// Per-slot updates preserving existing fat-AABB leaves.
    Incremental,
}

/// Per-frame telemetry returned by [`CullBvh::sync_spheres`] and
/// [`CullBvh::sync_spheres_changed`].
///
/// [`CullSyncMode::BulkRebuild`]: `inserted` is the active slot count after
/// the rebuild and `removed` the count before it; the other counters are 0.
/// [`CullSyncMode::Incremental`]: every examined slot lands in exactly one
/// of `inserted`/`unchanged`/`updated_in_place`/`reinserted`, slots a dirty
/// sync did not examine count as `skipped`, so the five sum to the new
/// length; `removed` counts active tail slots dropped by a shrink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CullSyncStats {
    /// Whether the sync rebuilt from the input or ran per slot.
    pub mode: CullSyncMode,
    /// Slots that became active.
    pub inserted: usize,
    /// Slots updated in `O(1)` inside their fat AABB.
    pub updated_in_place: usize,
    /// Slots relinked after escaping their fat AABB.
    pub reinserted: usize,
    /// Active slots removed (shrink, or everything before a bulk rebuild).
    pub removed: usize,
    /// Examined slots whose `(center, radius)` bits did not change.
    pub unchanged: usize,
    /// Existing slots a dirty sync did not examine (not in `dirty_slots`).
    pub skipped: usize,
    /// Leaves the incremental optimizer reinserted at the end of this sync.
    pub optimized: usize,
    /// Dense resyncs forced by a host freshness check (#337 F3): `1` when a
    /// sampled or periodic verification found a tree sphere that no longer
    /// matched the host input, so the host re-synced densely. [`CullBvh`]
    /// itself always reports `0`.
    pub stale_fallbacks: usize,
    /// [`CullBvh::epoch`] right after this sync.
    pub epoch: u64,
}

impl CullSyncStats {
    /// Report for a bulk rebuild from `before` to `after` active slots.
    #[must_use]
    const fn bulk(before: usize, after: usize, epoch: u64) -> Self {
        Self {
            mode: CullSyncMode::BulkRebuild,
            inserted: after,
            updated_in_place: 0,
            reinserted: 0,
            removed: before,
            unchanged: 0,
            skipped: 0,
            optimized: 0,
            stale_fallbacks: 0,
            epoch,
        }
    }

    /// Empty incremental report that already counts `removed` tail slots.
    #[must_use]
    const fn incremental(removed: usize, epoch: u64) -> Self {
        Self {
            mode: CullSyncMode::Incremental,
            inserted: 0,
            updated_in_place: 0,
            reinserted: 0,
            removed,
            unchanged: 0,
            skipped: 0,
            optimized: 0,
            stale_fallbacks: 0,
            epoch,
        }
    }
}

/// Structural defect reported by [`CullBvh::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullBvhError {
    /// Broken parent link, child outside its parent box, or a leaf count
    /// that disagrees with the reachable leaves.
    Tree,
    /// The slot's state disagrees with the tree or the unindexed list.
    Slot(u32),
}

/// Shape summary returned by a successful [`CullBvh::validate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CullBvhShape {
    /// Slots indexed by the tree.
    pub indexed: usize,
    /// Slots tested linearly on every query.
    pub unindexed: usize,
    /// Maximum leaf depth (`0` when the tree is empty).
    pub depth: usize,
    /// SAH cost: summed internal-node half-areas over the root half-area
    /// (`0` for fewer than two indexed slots, lower is better).
    pub sah_cost: f32,
}

/// Dynamic CPU visibility acceleration structure over `u32`-indexed bounding
/// spheres, shared across camera frustums, shadow passes, and probes.
#[derive(Debug, Clone, Default)]
pub struct CullBvh {
    /// Fat-AABB hierarchy over the indexed slots.
    arena: BvhArena,
    /// Per-slot residency, exact spheres, and the unindexed list.
    slots: SlotTable,
    /// Tree edits not yet paid for by the incremental optimizer.
    optimize_credit: usize,
    /// Next slot the incremental optimizer examines.
    optimize_cursor: usize,
    /// Mutation counter (see [`CullBvh::epoch`]).
    epoch: u64,
}

/// Panics unless `slot` is below [`CullBvh::MAX_SLOTS`].
fn assert_slot_index(slot: u32) {
    assert!(
        slot < CullBvh::MAX_SLOTS,
        "CullBvh slot {slot} out of range (MAX_SLOTS = {})",
        CullBvh::MAX_SLOTS
    );
}

/// Panics when `len` slots would exceed [`CullBvh::MAX_SLOTS`].
fn assert_slot_count(len: usize) {
    assert!(
        len <= CullBvh::MAX_SLOTS as usize,
        "CullBvh slot count {len} out of range (MAX_SLOTS = {})",
        CullBvh::MAX_SLOTS
    );
}

impl CullBvh {
    /// Exclusive upper bound on slot indices (`2^26`, about 67 million).
    /// It caps the per-slot tables (see the module docs on memory) and keeps
    /// every node index below `2 * MAX_SLOTS`, clear of the `u32` sentinels,
    /// so the internal `as u32` index casts never truncate.
    pub const MAX_SLOTS: u32 = 1 << 26;

    /// Creates an empty [`CullBvh`] with no allocated storage.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            arena: BvhArena::new(),
            slots: SlotTable::new(),
            optimize_credit: 0,
            optimize_cursor: 0,
            epoch: 0,
        }
    }

    /// Builds a balanced [`CullBvh`] in `O(N log N)` from `spheres` (`0..N`).
    ///
    /// # Panics
    ///
    /// When `spheres` holds more than [`Self::MAX_SLOTS`] entries.
    #[must_use]
    pub fn from_spheres(spheres: &[(Vec3, f32)]) -> Self {
        let mut bvh = Self::new();
        bvh.rebuild(spheres);
        bvh
    }

    /// Clears all slots and tree nodes while keeping `Vec` capacity.
    pub fn clear(&mut self) {
        self.arena.clear();
        self.slots.clear();
        self.optimize_credit = 0;
        self.bump_epoch();
    }

    /// Number of active slots (indexed plus unindexed).
    #[must_use]
    pub fn active_len(&self) -> usize {
        self.arena.leaf_count + self.slots.unindexed.len()
    }

    /// Returns `true` when no slot is active.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.active_len() == 0
    }

    /// Mutation counter: advances on every call that can change a query
    /// result (`rebuild`, `upsert`, `remove`, `sync_*`, `clear`), so a cached
    /// [`CullSyncStats::epoch`] proves nothing changed since that sync.
    #[must_use]
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Advances the mutation epoch (see [`Self::epoch`]).
    fn bump_epoch(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// Borrowed tree and slot table for the query walkers.
    fn tree(&self) -> TreeView<'_> {
        TreeView {
            arena: &self.arena,
            slots: &self.slots,
        }
    }

    /// Replaces every slot with `spheres` (`0..N`) and rebuilds in `O(N log N)`.
    ///
    /// # Panics
    ///
    /// When `spheres` holds more than [`Self::MAX_SLOTS`] entries.
    pub fn rebuild(&mut self, spheres: &[(Vec3, f32)]) {
        assert_slot_count(spheres.len());
        self.bump_epoch();
        sync::rebuild_from(self, spheres.len(), |slot| spheres[slot]);
    }

    /// Inserts or updates `slot` with `(center, radius)`, using an `O(1)`
    /// in-place fast path whenever the sphere stays inside its fat AABB.
    ///
    /// # Panics
    ///
    /// When `slot >= Self::MAX_SLOTS`: the slot tables grow to `slot + 1`
    /// entries, so an unbounded index would be an out-of-memory abort.
    pub fn upsert(&mut self, slot: u32, center: Vec3, radius: f32) -> CullUpdateOutcome {
        assert_slot_index(slot);
        self.bump_epoch();
        let outcome = sync::upsert(self, slot, center, radius);
        sync::optimize_incremental(self);
        outcome
    }

    /// Removes `slot` if active, returning `true` when an entry was present.
    pub fn remove(&mut self, slot: u32) -> bool {
        self.bump_epoch();
        let removed = sync::remove(self, slot);
        sync::optimize_incremental(self);
        removed
    }

    /// Synchronizes with a dense `0..spheres.len()` slice: bulk rebuild on
    /// cold start or 2× growth, otherwise per-slot fat-AABB updates.
    ///
    /// # Panics
    ///
    /// When `spheres` holds more than [`Self::MAX_SLOTS`] entries.
    pub fn sync_spheres(&mut self, spheres: &[(Vec3, f32)]) -> CullSyncStats {
        self.sync_dense_with(spheres.len(), |slot| spheres[slot])
    }

    /// Synchronizes in `O(|dirty_slots| log N)` when only `dirty_slots`
    /// (unique indices) changed since the previous dense-compatible sync;
    /// appended tail slots are inserted and a shrunk tail is removed.
    /// Falls back to a bulk rebuild when more than half the slots are dirty.
    ///
    /// A repeated index is harmless for the tree (its second visit is
    /// `Unchanged`) but counts twice in the stats and in the half-dirty
    /// test, so `skipped` comes out low.
    ///
    /// # Panics
    ///
    /// When `spheres` holds more than [`Self::MAX_SLOTS`] entries.
    pub fn sync_spheres_changed(
        &mut self,
        spheres: &[(Vec3, f32)],
        dirty_slots: &[u32],
    ) -> CullSyncStats {
        self.sync_dirty_with(spheres.len(), dirty_slots, |slot| spheres[slot])
    }

    /// [`Self::sync_spheres`] reading slot `i` through `sphere_at(i)`, so
    /// frame hosts sync straight from their instance arrays.
    pub(crate) fn sync_dense_with(
        &mut self,
        len: usize,
        sphere_at: impl Fn(usize) -> (Vec3, f32),
    ) -> CullSyncStats {
        assert_slot_count(len);
        self.bump_epoch();
        sync::dense(self, len, sphere_at)
    }

    /// [`Self::sync_spheres_changed`] reading slot `i` through `sphere_at(i)`.
    pub(crate) fn sync_dirty_with(
        &mut self,
        len: usize,
        dirty_slots: &[u32],
        sphere_at: impl Fn(usize) -> (Vec3, f32),
    ) -> CullSyncStats {
        assert_slot_count(len);
        self.bump_epoch();
        sync::dirty(self, len, dirty_slots, sphere_at)
    }

    /// Writes the ascending slots visible inside `frustum` into `out`,
    /// reusing `scratch` and `out` allocations across queries.
    pub fn query_frustum_into(
        &self,
        frustum: &Frustum,
        scratch: &mut CullScratch,
        out: &mut Vec<u32>,
    ) {
        query::frustum_into(self.tree(), frustum, scratch, out);
    }

    /// Writes the ascending slots overlapping `volume` into `out`.
    pub fn query_volume_into(
        &self,
        volume: &VisibilityVolume,
        scratch: &mut CullScratch,
        out: &mut Vec<u32>,
    ) {
        query::volume_into(self.tree(), volume, scratch, out);
    }

    /// Evaluates several frustums (CSM cascades, point-shadow or probe cube
    /// faces) against the shared tree, one ascending result per frustum.
    /// `outs` ends with exactly `frustums.len()` entries; inner vectors are
    /// reused, and a shrinking batch parks its surplus in `scratch`.
    pub fn query_frustums_into(
        &self,
        frustums: &[Frustum],
        scratch: &mut CullScratch,
        outs: &mut Vec<Vec<u32>>,
    ) {
        query::frustums_into(self.tree(), frustums, scratch, outs);
    }

    /// Allocating convenience form of [`Self::query_frustum_into`].
    #[must_use]
    pub fn query_frustum(&self, frustum: &Frustum) -> Vec<u32> {
        let mut out = Vec::new();
        self.query_frustum_into(frustum, &mut CullScratch::new(), &mut out);
        out
    }

    /// Allocating convenience form of [`Self::query_volume_into`].
    #[must_use]
    // qual:api — #239 one-off query helper; in-tree callers are tests.
    pub fn query_volume(&self, volume: &VisibilityVolume) -> Vec<u32> {
        let mut out = Vec::new();
        self.query_volume_into(volume, &mut CullScratch::new(), &mut out);
        out
    }

    /// Whether the active slots are exactly `spheres` (`0..N`) bit-for-bit;
    /// `O(N)`, meant for debug assertions and periodic freshness checks.
    #[must_use]
    pub fn matches_spheres(&self, spheres: &[(Vec3, f32)]) -> bool {
        self.matches_with(spheres.len(), |slot| spheres[slot])
    }

    /// Whether the active slots are exactly `sphere_at(0..len)` bit-for-bit:
    /// every slot below `len` is active with identical sphere bits and
    /// nothing else is active. `O(N)`.
    pub(crate) fn matches_with(
        &self,
        len: usize,
        sphere_at: impl Fn(usize) -> (Vec3, f32),
    ) -> bool {
        let sized = self.slots.states.len() == len && self.active_len() == len;
        sized && (0..len).all(|slot| same_sphere_bits(self.slots.spheres[slot], sphere_at(slot)))
    }

    /// Whether `slot` (below the synced length) holds exactly `sphere`,
    /// bit-for-bit: the `O(1)` probe behind the hosts' sampled freshness
    /// checks (#337 F3).
    pub(crate) fn slot_matches(&self, slot: usize, sphere: (Vec3, f32)) -> bool {
        self.slots
            .spheres
            .get(slot)
            .is_some_and(|&held| same_sphere_bits(held, sphere))
    }

    /// Whether the sync token `epoch` still describes this tree for a scene
    /// of `len` slots: no mutation since that sync and the same slot count.
    /// Debug builds also verify the contents bit-for-bit against `sphere_at`.
    pub(crate) fn synced_with(
        &self,
        epoch: u64,
        len: usize,
        sphere_at: impl Fn(usize) -> (Vec3, f32),
    ) -> bool {
        let fresh =
            self.epoch == epoch && self.slots.states.len() == len && self.active_len() == len;
        debug_assert!(
            !fresh || self.matches_with(len, sphere_at),
            "fresh sync token, but the spheres differ from the synced input; sync again"
        );
        fresh
    }

    /// Checks tree links, box containment, slot/leaf cross-references, and
    /// counts; returns the shape on success. `O(N)`.
    pub fn validate(&self) -> Result<CullBvhShape, CullBvhError> {
        self.arena.validate()?;
        self.slots.validate(&self.arena)?;
        Ok(CullBvhShape {
            indexed: self.arena.leaf_count,
            unindexed: self.slots.unindexed.len(),
            depth: self.arena.depth(),
            sah_cost: self.arena.sah_cost(),
        })
    }
}

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;
