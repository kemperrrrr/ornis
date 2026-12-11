//! Frustum culling and depth sorting of extracted frame payloads.

use super::FrameUpload;
use crate::camera::Frustum;
use crate::renderer::InstanceData;
use glam::Mat4;
use glam::Vec3;
use ornis_core::Entity;

/// Per-frame cull report for [`cull_frame_upload`]: kept versus dropped
/// entries across both instance lanes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CullStats {
    /// Instances and custom entries surviving the frustum test.
    pub kept: usize,
    /// Instances and custom entries fully outside the frustum.
    pub culled: usize,
    /// Decals dropped by the [`MAX_DECALS`](crate::decal::MAX_DECALS) cap
    /// after culling (the lowest priorities).
    pub capped: usize,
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
        capped: 0,
    }
}

/// Bounding sphere of one decal box: the box origin as center and the half
/// diagonal as radius.
///
/// The instance keeps the model matrix, whose columns are the world axes of
/// the (scaled, rotated) box: their lengths are the half extents, so the
/// corner distance is the root of their squared sum. Using the longest axis
/// instead would under-cover the corners and cull a decal whose center left
/// the frustum while a corner is still visible. A degenerate matrix fails
/// open with an infinite radius (never culled) instead of a wrong `NaN`.
pub fn decal_sphere(decal: &crate::decal::DecalInstance) -> (Vec3, f32) {
    let model = decal.model;
    let radius = (model.x_axis.length_squared()
        + model.y_axis.length_squared()
        + model.z_axis.length_squared())
    .sqrt();
    let radius = if radius.is_finite() {
        radius
    } else {
        f32::INFINITY
    };
    (model.w_axis.truncate(), radius)
}

/// Frustum-culls decals and applies the [`MAX_DECALS`](crate::decal::MAX_DECALS)
/// cap to the survivors.
///
/// `decals` is in ascending-priority draw order (extraction sorts it that
/// way), so culling first and dropping from the front keeps the highest
/// priorities: an off-screen decal can no longer evict a visible one. The
/// remaining order is unchanged (the last entry still composites on top).
pub fn cull_and_cap_decals(
    decals: &mut Vec<crate::decal::DecalInstance>,
    view_proj: &Mat4,
) -> CullStats {
    let frustum = Frustum::from_view_proj(view_proj);
    let before = decals.len();
    decals.retain(|decal| {
        let (center, radius) = decal_sphere(decal);
        frustum.sphere_visible(center, radius)
    });
    let overflow = decals.len().saturating_sub(crate::decal::MAX_DECALS);
    decals.drain(..overflow);
    CullStats {
        kept: decals.len(),
        culled: before - decals.len() - overflow,
        capped: overflow,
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
#[cfg(test)]
mod tests {
    use super::super::CustomLod;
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
        let vertices: std::sync::Arc<[crate::mesh::Vertex]> = vertices.into();
        let soup_indices: std::sync::Arc<[u32]> = soup_indices.into();
        for (index, x) in [0.0, 100.0].into_iter().enumerate() {
            let model = Mat4::from_translation(Vec3::new(x, 0.0, 0.0));
            upload.custom_meshes.push(CustomMeshEntry {
                entity: ornis_core::Entity::new(index as u32),
                vertices: std::sync::Arc::clone(&vertices),
                indices: std::sync::Arc::clone(&soup_indices),
                instance: InstanceData {
                    model_matrix: model,
                    normal_matrix: model.inverse().transpose(),
                    material_index: crate::renderer::MaterialIdx::from_raw(0),
                },
                motion_valid: MotionValidity::Valid,
                skinning: SkinningMode::Cpu,
                joint_palette: None,
                pose: MeshPose::Skinned,
                morph_targets: Vec::new().into(),
                morph_stage: None,
                lod: CustomLod::Generate,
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
    fn cull_and_cap_decals_drops_offscreen_then_lowest_priorities() {
        // Draw order is ascending priority, so the front of the list is the
        // least important: cull first, then drop from the front.
        let view = perspective_view();
        let (view_proj, _) = crate::camera::camera_view_projection(&view, (160, 90));
        let place = |x: f32, priority: i32| {
            crate::decal::DecalInstance::new(
                &crate::decal::Decal {
                    priority,
                    ..Default::default()
                },
                Vec3::new(x, 0.0, 0.0),
                glam::Quat::IDENTITY,
            )
        };
        let mut decals = vec![place(100.0, 0), place(0.0, 1), place(0.1, 2), place(0.2, 3)];
        let stats = cull_and_cap_decals(&mut decals, &view_proj);
        assert_eq!(stats.culled, 1, "the far decal is outside the frustum");
        assert_eq!(stats.capped, 0);
        assert_eq!(stats.kept, 3);
        assert_eq!(
            decals[0].inverse_model.inverse().w_axis.truncate(),
            Vec3::ZERO,
            "the visible low-priority decal survives an offscreen one"
        );

        let mut many: Vec<_> = (0..crate::decal::MAX_DECALS + 2)
            .map(|index| place(index as f32 * 0.01, index as i32))
            .collect();
        let stats = cull_and_cap_decals(&mut many, &view_proj);
        assert_eq!(stats.capped, 2);
        assert_eq!(stats.kept, crate::decal::MAX_DECALS);
        let first_x = many[0].inverse_model.inverse().w_axis.x;
        assert!(
            (first_x - 0.02).abs() < 1e-5,
            "lowest priorities dropped: {first_x}"
        );
    }

    #[test]
    fn the_decal_bounding_sphere_contains_every_corner() {
        // An elongated, rotated box: the corner distance is the half
        // diagonal, not the longest single axis.
        let instance = crate::decal::DecalInstance::new(
            &crate::decal::Decal {
                half_extents: Vec3::new(2.0, 0.5, 0.2),
                ..Default::default()
            },
            Vec3::new(3.0, -1.0, 2.0),
            glam::Quat::from_rotation_y(0.7),
        );
        let (center, radius) = decal_sphere(&instance);
        for corner in 0..8u32 {
            let local = Vec3::new(
                if corner & 1 != 0 { 1.0 } else { -1.0 },
                if corner & 2 != 0 { 1.0 } else { -1.0 },
                if corner & 4 != 0 { 1.0 } else { -1.0 },
            );
            let world = instance.model.transform_point3(local);
            assert!(
                (world - center).length() <= radius + 1e-5,
                "corner {corner} at {} is outside the sphere (radius {radius})",
                world - center
            );
        }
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
}
