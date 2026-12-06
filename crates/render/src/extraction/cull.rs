//! Frustum culling and depth sorting of extracted frame payloads.

use super::FrameUpload;
use crate::camera::Frustum;
use crate::cull_bvh::{CullBvh, CullSyncMode, CullSyncStats, CullUpdateOutcome};
use crate::renderer::InstanceData;
use glam::Mat4;
use glam::Vec3;
use ornis_core::ComponentChanges;
use ornis_core::Entity;
use std::collections::HashSet;

/// Per-frame cull report for [`cull_frame_upload`]: kept versus dropped
/// entries across both instance lanes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CullStats {
    /// Instances and custom entries surviving the frustum test.
    pub kept: usize,
    /// Instances and custom entries fully outside the frustum.
    pub culled: usize,
}

/// Bounding sphere of one drawn instance: the model translation as the
/// center and the longest model-matrix axis as the radius.
///
/// The shared procedural meshes are unit-bounded with the size baked
/// into the model scale (see [`extract_render_data`](super::extract_render_data)), so
/// `max(scale) * 1.0` is the sphere — a conservative overestimate for
/// non-spherical primitives (never falsely culls, may keep a few extra).
pub fn instance_sphere(instance: &InstanceData) -> (Vec3, f32) {
    let model = &instance.model_matrix;
    let radius = model
        .x_axis
        .length()
        .max(model.y_axis.length())
        .max(model.z_axis.length());
    (model.w_axis.truncate(), radius)
}

/// Opt-in frustum culling of an extracted frame: drops the
/// [`FrameUpload`] entries fully outside the six planes of `view_proj`
/// in place and reports the counts.
///
/// Off by default — [`extract_render_data`](super::extract_render_data) never calls this; the
/// caller applies it after extraction when a frame `view_proj` (see
/// [`crate::camera::camera_view_projection`]) is available. Degenerate
/// planes and non-finite bounds fail open (kept, never culled). Cost is
/// `O(n)` sphere tests over both lanes; measure with
/// [`cull_frame_upload_timed`] when the frame budget needs attributing.
pub fn cull_frame_upload(upload: &mut FrameUpload, view_proj: &Mat4) -> CullStats {
    let frustum = Frustum::from_view_proj(view_proj);
    let before = upload.instances.len() + upload.custom_meshes.len();
    let keep_instances: Vec<bool> = upload
        .instances
        .iter()
        .map(|instance| {
            let (center, radius) = instance_sphere(instance);
            frustum.sphere_visible(center, radius)
        })
        .collect();
    let mut index = 0;
    upload.instances.retain(|_| {
        let keep = keep_instances[index];
        index += 1;
        keep
    });
    if upload.instance_entities.len() == keep_instances.len() {
        index = 0;
        upload.instance_entities.retain(|_| {
            let keep = keep_instances[index];
            index += 1;
            keep
        });
    } else {
        // Missing identities cannot be repaired after reordering/culling;
        // the uploader will conservatively disable temporal reuse.
        upload.instance_entities.clear();
    }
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

/// View-space depth of one instance: camera-forward distance of its
/// center (`-z` of the view-transformed translation, so larger means
/// farther from the eye).
pub fn instance_view_depth(instance: &InstanceData, view: &Mat4) -> f32 {
    let world = instance.model_matrix.w_axis;
    -(*view * world).z
}

/// Back-to-front depth sort of an extracted frame, in place.
///
/// Reorders both instance lanes by [`instance_view_depth`] descending
/// (farthest first, stable). Order-only: blending and depth state are
/// untouched. Non-finite depths compare equal (stable, never panics).
/// Cost is `O(n log n)` comparisons over both lanes; measure with
/// [`sort_by_depth_timed`] when the frame budget needs attributing.
///
/// Order contract: the current forward submit is a single instanced draw
/// ([`Renderer3D::render_forward`](crate::renderer::Renderer3D::render_forward))
/// and ignores instance order — this sort is a no-op today, kept for
/// future multi-draw submits where back-to-front order is honored.
pub fn sort_by_depth(upload: &mut FrameUpload, view: &Mat4) {
    if upload.instance_entities.len() == upload.instances.len() {
        let mut paired: Vec<(InstanceData, Entity)> = std::mem::take(&mut upload.instances)
            .into_iter()
            .zip(std::mem::take(&mut upload.instance_entities))
            .collect();
        paired.sort_by(|(a, _), (b, _)| {
            instance_view_depth(b, view)
                .partial_cmp(&instance_view_depth(a, view))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for (instance, entity) in paired {
            upload.instances.push(instance);
            upload.instance_entities.push(entity);
        }
    } else {
        upload.instances.sort_by(|a, b| {
            instance_view_depth(b, view)
                .partial_cmp(&instance_view_depth(a, view))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        upload.instance_entities.clear();
    }
    upload.custom_meshes.sort_by(|a, b| {
        instance_view_depth(&b.instance, view)
            .partial_cmp(&instance_view_depth(&a.instance, view))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// [`cull_frame_upload`] plus its wall time: the [`CullStats`] report and
/// the time spent testing both lanes against the six frustum planes
/// (`O(n)` sphere tests). Use the duration to attribute cull cost inside
/// the frame budget; the culled payload is identical to the untimed call.
pub fn cull_frame_upload_timed(
    upload: &mut FrameUpload,
    view_proj: &Mat4,
) -> (CullStats, std::time::Duration) {
    let started = std::time::Instant::now();
    let stats = cull_frame_upload(upload, view_proj);
    (stats, started.elapsed())
}

/// [`sort_by_depth`] plus its wall time (`O(n log n)` comparisons).
/// Use the duration to attribute sort cost inside the frame budget; the
/// reordered payload is identical to the untimed call.
pub fn sort_by_depth_timed(upload: &mut FrameUpload, view: &Mat4) -> std::time::Duration {
    let started = std::time::Instant::now();
    sort_by_depth(upload, view);
    started.elapsed()
}

/// Synchronizes `bvh` with `upload.instances` by extracting bounding spheres
/// and updating [`CullBvh`] incrementally (or bulk-rebuilding on cold start).
pub fn sync_bvh_with_upload(bvh: &mut CullBvh, upload: &FrameUpload) -> CullSyncStats {
    let run = |tree: &mut CullBvh, instances: &[InstanceData]| {
        let spheres: Vec<(Vec3, f32)> = instances.iter().map(instance_sphere).collect();
        tree.sync_spheres(&spheres)
    };
    run(bvh, &upload.instances)
}

/// Applies in-place / reinsert updates for `dirty_slots` into `bvh`.
#[must_use]
pub(super) fn apply_dirty_slot_upserts(
    bvh: &mut CullBvh,
    instances: &[InstanceData],
    dirty_slots: &[u32],
) -> CullSyncStats {
    let run = |tree: &mut CullBvh| {
        let mut updated_in_place = 0;
        let mut reinserted = 0;
        for &slot in dirty_slots {
            let (center, radius) = instance_sphere(&instances[slot as usize]);
            match tree.upsert(slot, center, radius) {
                CullUpdateOutcome::UpdatedInPlace => updated_in_place += 1,
                CullUpdateOutcome::Reinserted | CullUpdateOutcome::Inserted => reinserted += 1,
                CullUpdateOutcome::Unchanged => {}
            }
        }
        CullSyncStats {
            mode: CullSyncMode::Incremental,
            inserted: 0,
            updated_in_place,
            reinserted,
            removed: 0,
            unchanged: instances
                .len()
                .saturating_sub(updated_in_place + reinserted),
        }
    };
    run(bvh)
}

/// Synchronizes `bvh` with `upload` using ECS [`ComponentChanges`] from
/// [`super::extract_render_data_with_changes`].
///
/// Static frames (`!changes.exhaustive && changes.ids.is_empty()`) return in
/// `O(1)` without extracting spheres; pose-only mutations update only dirty
/// slots when dense order is intact, and structural / exhaustive changes fall
/// back to [`sync_bvh_with_upload`].
// qual:api — host ECS-change BVH sync entry; in-tree callers are tests.
pub fn sync_bvh_with_upload_changes(
    bvh: &mut CullBvh,
    upload: &FrameUpload,
    changes: &ComponentChanges,
) -> CullSyncStats {
    let run = |tree: &mut CullBvh, frame: &FrameUpload, log: &ComponentChanges| {
        let count = frame.instances.len();
        let aligned = !log.exhaustive
            && (count == 0 || !tree.is_empty())
            && tree.active_len() == count
            && frame.instance_entities.len() == count;
        if !aligned {
            return sync_bvh_with_upload(tree, frame);
        }
        if log.ids.is_empty() {
            return apply_dirty_slot_upserts(tree, &frame.instances, &[]);
        }
        let dirty_set: HashSet<Entity> = log.ids.iter().copied().collect();
        let mut dirty_slots: Vec<u32> = Vec::with_capacity(dirty_set.len());
        for (slot, entity) in frame.instance_entities.iter().enumerate() {
            if dirty_set.contains(entity) {
                dirty_slots.push(slot as u32);
            }
        }
        if dirty_slots.len() != dirty_set.len() {
            return sync_bvh_with_upload(tree, frame);
        }
        apply_dirty_slot_upserts(tree, &frame.instances, &dirty_slots)
    };
    run(bvh, upload, changes)
}

/// Accelerated frustum culling of `upload` using a pre-synchronized [`CullBvh`].
///
/// Produces bit-identical surviving `instances`, `instance_entities`,
/// `custom_meshes`, and [`CullStats`] as [`cull_frame_upload`], while reducing
/// procedural-instance query + compaction cost to `O(log N + K)` (`K` = kept).
/// Automatically falls back to [`cull_frame_upload`] if `bvh` is out of sync
/// with `upload.instances.len()`.
pub fn cull_frame_upload_with_bvh(
    upload: &mut FrameUpload,
    bvh: &CullBvh,
    view_proj: &Mat4,
) -> CullStats {
    let run = |frame: &mut FrameUpload, tree: &CullBvh, vp: &Mat4| {
        if tree.active_len() != frame.instances.len() {
            return cull_frame_upload(frame, vp);
        }
        let before = frame.instances.len() + frame.custom_meshes.len();
        let frustum = Frustum::from_view_proj(vp);
        let visible = tree.query_frustum(&frustum);
        let entities_aligned = frame.instance_entities.len() == frame.instances.len();
        for (write_idx, &slot) in visible.iter().enumerate() {
            let src = slot as usize;
            frame.instances[write_idx] = frame.instances[src];
            if entities_aligned {
                frame.instance_entities[write_idx] = frame.instance_entities[src];
            }
        }
        frame.instances.truncate(visible.len());
        if entities_aligned {
            frame.instance_entities.truncate(visible.len());
        } else {
            frame.instance_entities.clear();
        }
        frame.custom_meshes.retain(|entry| {
            let (center, radius) = instance_sphere(&entry.instance);
            frustum.sphere_visible(center, radius)
        });
        let kept = frame.instances.len() + frame.custom_meshes.len();
        CullStats {
            kept,
            culled: before - kept,
        }
    };
    run(upload, bvh, view_proj)
}

/// [`cull_frame_upload_with_bvh`] plus its elapsed wall time.
// qual:api — host profiling entry (like cull_frame_upload_timed); callers are tests.
pub fn cull_frame_upload_with_bvh_timed(
    upload: &mut FrameUpload,
    bvh: &CullBvh,
    view_proj: &Mat4,
) -> (CullStats, std::time::Duration) {
    let run = |frame: &mut FrameUpload, tree: &CullBvh, vp: &Mat4| {
        let started = std::time::Instant::now();
        let stats = cull_frame_upload_with_bvh(frame, tree, vp);
        (stats, started.elapsed())
    };
    run(upload, bvh, view_proj)
}
#[cfg(test)]
mod tests {
    use super::super::CustomMeshEntry;
    use super::super::FrameUpload;
    use super::super::MeshPose;
    use super::super::extract_render_data;
    use super::super::test_util::test_material;
    use super::super::test_util::test_quad;
    use super::super::test_util::test_sphere;
    use super::*;
    use crate::antialias::MotionValidity;
    use ornis_animation::SkinningMode;
    use ornis_assets::scene::TransformDesc;
    use ornis_core::Engine;

    /// Perspective look-at frame matching the camera tests (typed
    /// `Degrees`/`Meters`, never bare `f32`).
    fn perspective_view() -> crate::camera::CameraView {
        crate::camera::CameraView {
            eye: Vec3::new(0.0, 2.5, 9.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            projection: ornis_assets::scene::CameraProjection::Perspective,
            fov: ornis_core::units::Degrees::new(60.0),
            near: ornis_core::units::Meters::new(0.1),
            far: ornis_core::units::Meters::new(100.0),
        }
    }

    #[test]
    fn cull_frame_upload_drops_offscreen_spheres() {
        // 100 spheres: 50 near the origin (visible), 50 at x = 100 (far
        // outside the side plane). Culling is opt-in — extraction keeps
        // all 100, `cull_frame_upload` drops the offscreen half.
        let mut engine = Engine::new();
        for i in 0..100 {
            let x = if i < 50 { i as f32 * 0.05 } else { 100.0 };
            let store = engine.world_mut().store_mut().expect("store");
            let handle = store.create_entity();
            store.insert(
                handle,
                TransformDesc::from_translation(glam::Vec3::new(x, 0.0, 0.0)),
            );
            store.insert(handle, test_sphere());
            store.insert(handle, test_material());
        }
        let mut extracted = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 100, "extraction never culls");

        let view = perspective_view();
        let (view_proj, _) = crate::camera::camera_view_projection(&view, (160, 90));
        let stats = cull_frame_upload(&mut extracted, &view_proj);
        assert!(stats.culled > 0, "offscreen half culled: {stats:?}");
        assert_eq!(stats.culled, 50, "{stats:?}");
        assert_eq!(stats.kept, 50, "{stats:?}");
        assert_eq!(extracted.instances.len(), 50);
        assert_eq!(extracted.instance_entities.len(), 50);
        assert_eq!(extracted.instance_entities[0], Entity::new(0));
    }

    #[test]
    fn cull_frame_upload_keeps_custom_lane_in_lockstep() {
        // One visible quad plus one offscreen quad: the custom lane is
        // culled by the same sphere test as the shared batch.
        let mut upload = FrameUpload::default();
        let quad = test_quad();
        let (positions, indices) = quad.as_custom().expect("quad is custom");
        let (vertices, soup_indices) =
            crate::mesh_upload::custom_vertices(positions, indices).expect("quad valid");
        for (index, x) in [0.0, 100.0].into_iter().enumerate() {
            let model = Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
            upload.custom_meshes.push(CustomMeshEntry {
                entity: ornis_core::Entity::new(index as u32),
                vertices: vertices.clone(),
                indices: soup_indices.clone(),
                instance: InstanceData {
                    model_matrix: model,
                    normal_matrix: model.inverse().transpose(),
                    material_index: crate::renderer::MaterialIdx::from_raw(0),
                },
                motion_valid: MotionValidity::Valid,
                skinning: SkinningMode::Cpu,
                joint_palette: None,
                pose: MeshPose::Skinned,
                morph_targets: Vec::new(),
                morph_stage: None,
            });
        }
        let view = perspective_view();
        let (view_proj, _) = crate::camera::camera_view_projection(&view, (160, 90));
        let stats = cull_frame_upload(&mut upload, &view_proj);
        assert_eq!(stats.kept, 1, "{stats:?}");
        assert_eq!(stats.culled, 1, "{stats:?}");
        assert_eq!(upload.custom_meshes[0].entity, Entity::new(0));
    }

    #[test]
    fn timed_cull_and_sort_match_untimed_payloads() {
        // The timed wrappers report the same payload as the plain calls
        // plus a wall-time measurement for frame-budget attribution.
        let mut engine = Engine::new();
        for i in 0..10 {
            let store = engine.world_mut().store_mut().expect("store");
            let handle = store.create_entity();
            store.insert(
                handle,
                TransformDesc::from_translation(glam::Vec3::new(i as f32 * 0.05, 0.0, -(i as f32))),
            );
            store.insert(handle, test_sphere());
            store.insert(handle, test_material());
        }
        let view = perspective_view();
        let (view_proj, _) = crate::camera::camera_view_projection(&view, (160, 90));
        let mut timed = extract_render_data(engine.world().store().expect("store"));
        let mut plain = timed.clone();
        let (stats, elapsed) = cull_frame_upload_timed(&mut timed, &view_proj);
        let expected = cull_frame_upload(&mut plain, &view_proj);
        assert_eq!(stats, expected);
        assert_eq!(timed.instances.len(), plain.instances.len());
        let _ = elapsed;

        let mut timed_sort = extract_render_data(engine.world().store().expect("store"));
        let mut plain_sort = timed_sort.clone();
        let sort_elapsed = sort_by_depth_timed(&mut timed_sort, &Mat4::IDENTITY);
        sort_by_depth(&mut plain_sort, &Mat4::IDENTITY);
        assert_eq!(
            timed_sort
                .instances
                .iter()
                .map(|instance| instance.model_matrix.w_axis.z)
                .collect::<Vec<_>>(),
            plain_sort
                .instances
                .iter()
                .map(|instance| instance.model_matrix.w_axis.z)
                .collect::<Vec<_>>()
        );
        let _ = sort_elapsed;
    }

    #[test]
    fn sort_by_depth_orders_back_to_front() {
        // Identity view (camera at the origin looking down -Z): depth is
        // `-z`, so z = -1/-5/-10 sorts to -10/-5/-1. Both lanes sort.
        let mut upload = FrameUpload::default();
        for (index, z) in [-5.0, -10.0, -1.0].into_iter().enumerate() {
            let model = Mat4::from_translation(Vec3::new(0.0, 0.0, z));
            upload.instances.push(InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: crate::renderer::MaterialIdx::from_raw(0),
            });
            upload
                .instance_entities
                .push(ornis_core::Entity::new(index as u32));
        }
        sort_by_depth(&mut upload, &Mat4::IDENTITY);
        let depths: Vec<f32> = upload
            .instances
            .iter()
            .map(|instance| instance_view_depth(instance, &Mat4::IDENTITY))
            .collect();
        assert_eq!(depths, vec![10.0, 5.0, 1.0], "{depths:?}");
        assert_eq!(
            upload.instance_entities,
            vec![Entity::new(1), Entity::new(0), Entity::new(2)]
        );
        let zs: Vec<f32> = upload
            .instances
            .iter()
            .map(|instance| instance.model_matrix.w_axis.z)
            .collect();
        assert_eq!(zs, vec![-10.0, -5.0, -1.0], "{zs:?}");
    }

    #[test]
    fn bvh_upload_sync_and_cull_match_linear_cull_and_track_ecs_changes() {
        let mut engine = Engine::new();
        let mut spawned = Vec::new();
        for idx in 0..16 {
            let x = (idx % 4) as f32 * 8.0 - 12.0;
            let z = (idx / 4) as f32 * -8.0;
            let store = engine.world_mut().store_mut().expect("store");
            let entity = store.create_entity();
            store.insert(
                entity,
                TransformDesc::from_translation(Vec3::new(x, 0.0, z)),
            );
            store.insert(entity, test_sphere());
            store.insert(entity, test_material());
            spawned.push(entity);
        }
        let view = perspective_view();
        let (vp, _) = crate::camera::camera_view_projection(&view, (160, 90));

        let (upload0, changes0) =
            super::super::extract_render_data_with_changes(engine.world().store().expect("store"));
        let mut bvh = CullBvh::new();
        let stats0 = sync_bvh_with_upload_changes(&mut bvh, &upload0, &changes0);
        assert_eq!(stats0.mode, CullSyncMode::BulkRebuild);

        let mut linear = upload0.clone();
        let mut accel = upload0.clone();
        let (accel_stats, elapsed) = cull_frame_upload_with_bvh_timed(&mut accel, &bvh, &vp);
        let _ = elapsed;
        let linear_stats = cull_frame_upload(&mut linear, &vp);
        assert_eq!(accel_stats, linear_stats);
        assert_eq!(accel.instance_entities, linear.instance_entities);

        // Static frame -> O(1) Incremental with all 16 unchanged.
        let (upload1, changes1) =
            super::super::extract_render_data_with_changes(engine.world().store().expect("store"));
        let stats1 = sync_bvh_with_upload_changes(&mut bvh, &upload1, &changes1);
        assert_eq!(stats1.mode, CullSyncMode::Incremental);
        assert_eq!(stats1.unchanged, 16);

        // Mutate one entity inside its fat AABB and one outside its fat AABB.
        {
            let store = engine.world_mut().store_mut().expect("store");
            store.insert(
                spawned[0],
                TransformDesc::from_translation(Vec3::new(-11.95, 0.0, 0.0)),
            );
            store.insert(
                spawned[1],
                TransformDesc::from_translation(Vec3::new(0.0, 0.0, 0.0)),
            );
        }
        let (upload2, changes2) =
            super::super::extract_render_data_with_changes(engine.world().store().expect("store"));
        let stats2 = sync_bvh_with_upload_changes(&mut bvh, &upload2, &changes2);
        assert_eq!(stats2.mode, CullSyncMode::Incremental);
        assert_eq!(stats2.updated_in_place, 1);
        assert_eq!(stats2.reinserted, 1);

        let mut linear2 = upload2.clone();
        let mut accel2 = upload2;
        assert_eq!(
            cull_frame_upload_with_bvh(&mut accel2, &bvh, &vp),
            cull_frame_upload(&mut linear2, &vp)
        );
        assert_eq!(accel2.instance_entities, linear2.instance_entities);

        // Unsynced empty BVH falls back safely to linear culling.
        let empty_bvh = CullBvh::new();
        let mut fallback = upload1.clone();
        let mut expected = upload1;
        assert_eq!(
            cull_frame_upload_with_bvh(&mut fallback, &empty_bvh, &vp),
            cull_frame_upload(&mut expected, &vp)
        );
    }
}
