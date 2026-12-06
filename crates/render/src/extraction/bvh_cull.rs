//! BVH-accelerated frame culling (#239, #337): keeps a [`CullBvh`] in sync
//! with extracted [`FrameUpload`]s and culls with results bit-identical to
//! [`cull_frame_upload`].
//!
//! Call order per frame: extract → [`sync_bvh_with_upload`] /
//! [`sync_bvh_with_upload_changes`] (or [`BvhFrameCuller::sync`]) → cull.
//! The cull checks that the sync token's epoch still matches the tree
//! and that the instance count agrees, otherwise it falls back to the
//! linear cull. Debug builds also assert that the tree holds exactly the
//! upload's spheres, which catches an upload mutated after the sync.

use std::collections::HashMap;

use glam::{Mat4, Vec3};
use ornis_core::{ComponentChanges, Entity};

use super::{CullStats, FrameUpload, cull_frame_upload, instance_sphere};
use crate::camera::Frustum;
use crate::cull_bvh::{CullBvh, CullScratch, CullSyncMode, CullSyncStats};

/// Slots a [`BvhFrameCuller`] re-verifies after each incremental sync that
/// skipped slots (#337 F3): a scene of `N` slots is fully re-checked every
/// `N / 32` frames.
const VERIFY_SLOTS_PER_SYNC: usize = 32;

/// Bounding sphere of instance `slot` in `upload`.
fn slot_sphere(upload: &FrameUpload, slot: usize) -> (Vec3, f32) {
    instance_sphere(&upload.instances[slot])
}

/// Synchronizes `bvh` with every instance sphere of `upload` (dense path:
/// bulk rebuild on cold start or 2× growth, otherwise per-slot updates).
pub fn sync_bvh_with_upload(bvh: &mut CullBvh, upload: &FrameUpload) -> CullSyncStats {
    bvh.sync_dense_with(upload.instances.len(), |slot| slot_sphere(upload, slot))
}

/// Entity → slot map of the upload a [`CullBvh`] was last densely synced
/// with, kept across frames (#337 F1).
///
/// [`sync_bvh_with_upload_changes`] resolves the `K` changed ids through it
/// in `O(K)` (plus an `O(K log K)` sort) instead of scanning all `N`
/// entities, and reuses its buffers, so a warm dirty sync allocates
/// nothing. Dense syncs re-key it in `O(N)`.
///
/// An id the map does not know was not drawn when the map was keyed, and
/// the drawn set has not changed since: any change of the drawn set either
/// changes the instance count or moves a mapped entity off its slot, and
/// both force the dense path.
#[derive(Debug, Clone, Default)]
pub struct UploadSlots {
    /// Slot of every drawn entity at the last dense sync.
    slot_of: HashMap<Entity, u32>,
    /// Ascending unique dirty slots of the current sync (reused).
    dirty: Vec<u32>,
    /// Tree epoch the map is valid for; `None` until a dense sync keys it
    /// (or when the upload's entity list cannot key it).
    epoch: Option<u64>,
}

impl UploadSlots {
    /// Empty map; the first sync through it takes the dense path.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Re-keys the map to `entities` after a dense sync that left the tree
    /// at `epoch`. An entity list that does not cover all `len` slots, or
    /// names an entity twice, leaves the map unusable until the next dense
    /// sync.
    fn rekey(&mut self, entities: &[Entity], len: usize, epoch: u64) {
        self.slot_of.clear();
        let mut unique = entities.len() == len;
        for (slot, &entity) in entities.iter().enumerate() {
            unique &= self.slot_of.insert(entity, slot as u32).is_none();
        }
        self.epoch = unique.then_some(epoch);
    }

    /// Resolves `ids` into ascending unique slots in [`Self::dirty`]; ids
    /// the map does not know are not drawn and are skipped. `false` when a
    /// mapped entity no longer sits at its slot (the order changed).
    fn resolve(&mut self, entities: &[Entity], ids: &[Entity]) -> bool {
        self.dirty.clear();
        for id in ids {
            let Some(&slot) = self.slot_of.get(id) else {
                continue;
            };
            if entities.get(slot as usize) != Some(id) {
                return false;
            }
            self.dirty.push(slot);
        }
        self.dirty.sort_unstable();
        self.dirty.dedup();
        true
    }

    /// Whether the entity at `slot` of `entities` is still keyed to `slot`.
    fn keeps_slot(&self, entities: &[Entity], slot: usize) -> bool {
        entities
            .get(slot)
            .and_then(|entity| self.slot_of.get(entity))
            .is_some_and(|&mapped| mapped as usize == slot)
    }
}

/// Whether the dirty-slot path may run: non-exhaustive changes, a map
/// keyed for this very tree, aligned entity ids, and an unchanged instance
/// count since the previous sync.
fn dirty_path_allowed(
    bvh: &CullBvh,
    slots: &UploadSlots,
    upload: &FrameUpload,
    changes: &ComponentChanges,
) -> bool {
    let len = upload.instances.len();
    !changes.exhaustive
        && slots.epoch == Some(bvh.epoch())
        && upload.instance_entities.len() == len
        && bvh.active_len() == len
}

/// Synchronizes `bvh` with `upload` using the ECS [`ComponentChanges`] from
/// [`super::extract_render_data_with_changes`] and the persistent
/// entity → slot map `slots` (#337 F1).
///
/// Pose-only changes update just the changed slots in `O(K log N)`; a
/// frame with no changes costs `O(1)`. A removed entity, a spawn, an
/// exhaustive change log, or a map keyed for another tree goes through
/// the dense path, which also covers reordered uploads and re-keys
/// `slots`. `bvh` and `slots` must have been synced together with the
/// previous frame of the same extraction sequence.
pub fn sync_bvh_with_upload_changes(
    bvh: &mut CullBvh,
    slots: &mut UploadSlots,
    upload: &FrameUpload,
    changes: &ComponentChanges,
) -> CullSyncStats {
    let resolved = dirty_path_allowed(bvh, slots, upload, changes)
        && slots.resolve(&upload.instance_entities, &changes.ids);
    match resolved {
        true => sync_dirty_keyed(bvh, slots, upload),
        false => sync_dense_keyed(bvh, slots, upload),
    }
}

/// Dirty-slot sync over the slots [`UploadSlots::resolve`] left in `slots`;
/// the map stays valid for the new epoch (the order did not change).
fn sync_dirty_keyed(
    bvh: &mut CullBvh,
    slots: &mut UploadSlots,
    upload: &FrameUpload,
) -> CullSyncStats {
    let len = upload.instances.len();
    let stats = bvh.sync_dirty_with(len, &slots.dirty, |slot| slot_sphere(upload, slot));
    slots.epoch = Some(stats.epoch);
    stats
}

/// Dense sync that re-keys `slots` to the upload's entity order.
fn sync_dense_keyed(
    bvh: &mut CullBvh,
    slots: &mut UploadSlots,
    upload: &FrameUpload,
) -> CullSyncStats {
    let stats = sync_bvh_with_upload(bvh, upload);
    let len = upload.instances.len();
    slots.rekey(&upload.instance_entities, len, stats.epoch);
    stats
}

/// Whether `bvh` is still the tree synced at `epoch` for `upload`.
fn synced_with_upload(bvh: &CullBvh, epoch: u64, upload: &FrameUpload) -> bool {
    bvh.synced_with(epoch, upload.instances.len(), |slot| {
        slot_sphere(upload, slot)
    })
}

/// Filters the custom lane linearly against `frustum`, then keeps the
/// instances at the ascending `visible` slots.
fn compact_upload(upload: &mut FrameUpload, frustum: &Frustum, visible: &[u32]) -> CullStats {
    debug_assert!(
        visible.windows(2).all(|pair| pair[0] < pair[1]),
        "visible slots must ascend"
    );
    let before = upload.instances.len() + upload.custom_meshes.len();
    upload.custom_meshes.retain(|entry| {
        let (center, radius) = instance_sphere(&entry.instance);
        frustum.sphere_visible(center, radius)
    });
    let entities_aligned = upload.instance_entities.len() == upload.instances.len();
    for (write_idx, &slot) in visible.iter().enumerate() {
        upload.instances[write_idx] = upload.instances[slot as usize];
    }
    upload.instances.truncate(visible.len());
    if entities_aligned {
        for (write_idx, &slot) in visible.iter().enumerate() {
            upload.instance_entities[write_idx] = upload.instance_entities[slot as usize];
        }
    }
    let kept_entities = if entities_aligned { visible.len() } else { 0 };
    upload.instance_entities.truncate(kept_entities);
    let kept = visible.len() + upload.custom_meshes.len();
    CullStats {
        kept,
        culled: before - kept,
    }
}

/// Frustum culling of `upload` through `bvh`, bit-identical to
/// [`cull_frame_upload`]. `synced` is the token returned by the sync of
/// this frame; a stale token or a length mismatch falls back to the
/// linear cull. Allocates per call; [`BvhFrameCuller`] reuses its buffers.
pub fn cull_frame_upload_with_bvh(
    upload: &mut FrameUpload,
    bvh: &CullBvh,
    synced: &CullSyncStats,
    view_proj: &Mat4,
) -> CullStats {
    if !synced_with_upload(bvh, synced.epoch, upload) {
        return cull_frame_upload(upload, view_proj);
    }
    let frustum = Frustum::from_view_proj(view_proj);
    let mut visible = Vec::new();
    bvh.query_frustum_into(&frustum, &mut CullScratch::new(), &mut visible);
    compact_upload(upload, &frustum, &visible)
}

/// Owns a [`CullBvh`] plus reusable query buffers for one frame host; the
/// tree stays available for shadow and probe queries of the same frame.
///
/// Steady-state frames sync and cull without heap allocation: the dirty
/// path resolves the change log through a persistent [`UploadSlots`] map
/// in `O(K)` (#337 F1), the dense path (`changes: None`) re-keys it in
/// place. Only a bulk rebuild allocates its build items.
///
/// Release builds re-verify a rotating window of slots after every
/// incremental sync that skipped slots (#337 F3): a stale tree sphere or
/// an entity that left its slot without a change-log entry forces a dense
/// resync, reported in [`CullSyncStats::stale_fallbacks`].
#[derive(Debug, Clone, Default)]
pub struct BvhFrameCuller {
    /// Tree mirroring the latest synced upload.
    bvh: CullBvh,
    /// Traversal stack and ordering bitset reused by every query.
    scratch: CullScratch,
    /// Visible-slot buffer reused by [`Self::cull`].
    visible: Vec<u32>,
    /// Epoch recorded by the latest [`Self::sync`].
    synced_epoch: Option<u64>,
    /// Entity → slot map behind the `O(K)` dirty path.
    slots: UploadSlots,
    /// First slot the next sampled freshness check examines.
    verify_cursor: usize,
}

impl BvhFrameCuller {
    /// Empty culler; the first [`Self::sync`] bulk-builds the tree.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The synced tree, for shadow-caster and probe queries.
    #[must_use]
    pub const fn bvh(&self) -> &CullBvh {
        &self.bvh
    }

    /// Syncs with `upload`, through the dirty-slot path when `changes` is
    /// given (see [`sync_bvh_with_upload_changes`]), then runs the sampled
    /// freshness check.
    pub fn sync(
        &mut self,
        upload: &FrameUpload,
        changes: Option<&ComponentChanges>,
    ) -> CullSyncStats {
        let stats = match changes {
            Some(log) => sync_bvh_with_upload_changes(&mut self.bvh, &mut self.slots, upload, log),
            None => sync_dense_keyed(&mut self.bvh, &mut self.slots, upload),
        };
        let stats = self.verified(upload, stats);
        self.synced_epoch = Some(stats.epoch);
        stats
    }

    /// `stats` when the sampled check passes, otherwise the stats of the
    /// dense resync it forces, with `stale_fallbacks = 1`.
    fn verified(&mut self, upload: &FrameUpload, stats: CullSyncStats) -> CullSyncStats {
        match self.sample_is_fresh(upload, &stats) {
            true => stats,
            false => CullSyncStats {
                stale_fallbacks: 1,
                ..sync_dense_keyed(&mut self.bvh, &mut self.slots, upload)
            },
        }
    }

    /// Checks [`VERIFY_SLOTS_PER_SYNC`] slots from the rotating cursor:
    /// the tree sphere equals the upload sphere bit-for-bit and the slot's
    /// entity is still keyed to it. Only incremental syncs that skipped
    /// slots can go stale, so every other sync passes unchecked.
    fn sample_is_fresh(&mut self, upload: &FrameUpload, stats: &CullSyncStats) -> bool {
        let len = upload.instances.len();
        let skipped_any = stats.mode == CullSyncMode::Incremental && stats.skipped > 0;
        if !skipped_any || len == 0 {
            return true;
        }
        let start = self.verify_cursor % len;
        self.verify_cursor = start + VERIFY_SLOTS_PER_SYNC;
        let (bvh, slots) = (&self.bvh, &self.slots);
        (start..start + VERIFY_SLOTS_PER_SYNC.min(len))
            .map(|cursor| cursor % len)
            .all(|slot| {
                bvh.slot_matches(slot, slot_sphere(upload, slot))
                    && slots.keeps_slot(&upload.instance_entities, slot)
            })
    }

    /// Culls `upload` like [`cull_frame_upload`]; falls back to it when no
    /// sync happened since the tree last changed or the count differs.
    // qual:api — #239 upload-culling entry; the renderer lists slots per view instead (#337).
    pub fn cull(&mut self, upload: &mut FrameUpload, view_proj: &Mat4) -> CullStats {
        let fresh = self
            .synced_epoch
            .is_some_and(|epoch| synced_with_upload(&self.bvh, epoch, upload));
        if !fresh {
            return cull_frame_upload(upload, view_proj);
        }
        let frustum = Frustum::from_view_proj(view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        compact_upload(upload, &frustum, &self.visible)
    }
}

#[cfg(test)]
mod tests;
