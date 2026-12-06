//! BVH-accelerated frame culling (#239): keeps a [`CullBvh`] in sync with
//! extracted [`FrameUpload`]s and culls with results bit-identical to
//! [`cull_frame_upload`].
//!
//! Call order per frame: extract → [`sync_bvh_with_upload`] /
//! [`sync_bvh_with_upload_changes`] (or [`BvhFrameCuller::sync`]) → cull.
//! The cull checks that the sync token's epoch still matches the tree
//! and that the instance count agrees, otherwise it falls back to the
//! linear cull. Debug builds also assert that the tree holds exactly the
//! upload's spheres, which catches an upload mutated after the sync.

use std::collections::HashSet;

use glam::{Mat4, Vec3};
use ornis_core::{ComponentChanges, Entity};

use super::{CullStats, FrameUpload, cull_frame_upload, instance_sphere};
use crate::camera::Frustum;
use crate::cull_bvh::{
    CullBvh, CullScratch, CullSyncStats, sync_dense_with, sync_dirty_with, synced_with,
};

/// Bounding sphere of instance `slot` in `upload`.
fn slot_sphere(upload: &FrameUpload, slot: usize) -> (Vec3, f32) {
    instance_sphere(&upload.instances[slot])
}

/// Synchronizes `bvh` with every instance sphere of `upload` (dense path:
/// bulk rebuild on cold start or 2× growth, otherwise per-slot updates).
pub fn sync_bvh_with_upload(bvh: &mut CullBvh, upload: &FrameUpload) -> CullSyncStats {
    sync_dense_with(bvh, upload.instances.len(), |slot| slot_sphere(upload, slot))
}

/// Slots of the changed entities, or `None` when an id is missing from
/// `entities` (despawned or no longer drawn) or maps to several slots, so
/// the dirty path cannot assume an unchanged order.
fn changed_slots(entities: &[Entity], ids: &[Entity]) -> Option<Vec<u32>> {
    let wanted: HashSet<Entity> = ids.iter().copied().collect();
    let slots: Vec<u32> = (0..entities.len() as u32)
        .filter(|&slot| wanted.contains(&entities[slot as usize]))
        .collect();
    (slots.len() == wanted.len()).then_some(slots)
}

/// Whether the dirty-slot path is valid: non-exhaustive changes, aligned
/// entity ids, and an unchanged instance count since the previous sync.
fn dirty_path_allowed(bvh: &CullBvh, upload: &FrameUpload, changes: &ComponentChanges) -> bool {
    let len = upload.instances.len();
    !changes.exhaustive && upload.instance_entities.len() == len && bvh.active_len() == len
}

/// Synchronizes `bvh` with `upload` using the ECS [`ComponentChanges`] from
/// [`super::extract_render_data_with_changes`].
///
/// Pose-only changes update just the changed slots (`O(K log N)` plus an
/// `O(N)` id scan; a frame with no changes skips the scan). A removed
/// entity, a spawn, or an exhaustive change log goes through the dense
/// path, which also covers reordered uploads. `bvh` must have been synced
/// with the previous frame of the same extraction sequence.
// qual:api — host ECS-change BVH sync entry; in-tree callers are tests.
pub fn sync_bvh_with_upload_changes(
    bvh: &mut CullBvh,
    upload: &FrameUpload,
    changes: &ComponentChanges,
) -> CullSyncStats {
    let dirty = if changes.ids.is_empty() {
        Some(Vec::new())
    } else {
        changed_slots(&upload.instance_entities, &changes.ids)
    };
    let len = upload.instances.len();
    match dirty.filter(|_| dirty_path_allowed(bvh, upload, changes)) {
        Some(slots) => sync_dirty_with(bvh, len, &slots, |slot| slot_sphere(upload, slot)),
        None => sync_bvh_with_upload(bvh, upload),
    }
}

/// Whether `bvh` is still the tree synced at `epoch` for `upload`.
fn synced_with_upload(bvh: &CullBvh, epoch: u64, upload: &FrameUpload) -> bool {
    synced_with(bvh, epoch, upload.instances.len(), |slot| slot_sphere(upload, slot))
}

/// Keeps the instances at the ascending `visible` slots, then filters the
/// custom lane linearly against `frustum`.
fn compact_upload(upload: &mut FrameUpload, frustum: &Frustum, visible: &[u32]) -> CullStats {
    debug_assert!(
        visible.windows(2).all(|pair| pair[0] < pair[1]),
        "visible slots must ascend"
    );
    let before = upload.instances.len() + upload.custom_meshes.len();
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
    upload.custom_meshes.retain(|entry| {
        let (center, radius) = instance_sphere(&entry.instance);
        frustum.sphere_visible(center, radius)
    });
    let kept = upload.instances.len() + upload.custom_meshes.len();
    CullStats {
        kept,
        culled: before - kept,
    }
}

/// Frustum culling of `upload` through `bvh`, bit-identical to
/// [`cull_frame_upload`]. `synced` is the token returned by the sync of
/// this frame; a stale token or a length mismatch falls back to the
/// linear cull. Allocates per call; [`BvhFrameCuller`] reuses its buffers.
// qual:api — one-shot host entry; frame hosts wire it in the #239 follow-up.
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

/// Owns a [`CullBvh`] plus reusable query buffers for one frame host:
/// steady-state frames sync and cull without heap allocation, and the
/// tree stays available for shadow and probe queries of the same frame.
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
}

impl BvhFrameCuller {
    /// Empty culler; the first [`Self::sync`] bulk-builds the tree.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            bvh: CullBvh::new(),
            scratch: CullScratch::new(),
            visible: Vec::new(),
            synced_epoch: None,
        }
    }

    /// The synced tree, for shadow-caster and probe queries.
    #[must_use]
    // qual:api — #239 host accessor; frame hosts wire it in the follow-up.
    pub const fn bvh(&self) -> &CullBvh {
        &self.bvh
    }

    /// Syncs with `upload`, through the dirty-slot path when `changes` is
    /// given (see [`sync_bvh_with_upload_changes`]).
    // qual:api — #239 host entry; frame hosts wire it in the follow-up.
    pub fn sync(
        &mut self,
        upload: &FrameUpload,
        changes: Option<&ComponentChanges>,
    ) -> CullSyncStats {
        let stats = match changes {
            Some(log) => sync_bvh_with_upload_changes(&mut self.bvh, upload, log),
            None => sync_bvh_with_upload(&mut self.bvh, upload),
        };
        self.synced_epoch = Some(stats.epoch);
        stats
    }

    /// Culls `upload` like [`cull_frame_upload`]; falls back to it when no
    /// sync happened since the tree last changed or the count differs.
    // qual:api — #239 host entry; frame hosts wire it in the follow-up.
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
