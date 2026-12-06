//! Tests for the BVH frame-culling host: parity with [`cull_frame_upload`],
//! the ECS change paths, and the sync-token staleness checks (#239).

use glam::Vec3;
use ornis_assets::scene::TransformDesc;
use ornis_core::{Engine, Entity};

use super::*;
use crate::cull_bvh::CullSyncMode;
use crate::extraction::extract_render_data_with_changes;
use crate::extraction::test_util::{test_material, test_sphere};

/// Perspective look-at frame matching the camera tests.
fn view_proj() -> Mat4 {
    let view = crate::camera::CameraView {
        eye: Vec3::new(0.0, 2.5, 9.0),
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: ornis_core::units::Degrees::new(60.0),
        near: ornis_core::units::Meters::new(0.1),
        far: ornis_core::units::Meters::new(100.0),
    };
    crate::camera::camera_view_projection(&view, (160, 90)).0
}

/// Spawns one drawable sphere entity at `at`.
fn spawn(engine: &mut Engine, at: Vec3) -> Entity {
    let store = engine.world_mut().store_mut().expect("store");
    let entity = store.create_entity();
    store.insert(entity, TransformDesc::from_translation(at));
    store.insert(entity, test_sphere());
    store.insert(entity, test_material());
    entity
}

/// Moves `entity` to `at`.
fn move_to(engine: &mut Engine, entity: Entity, at: Vec3) {
    let store = engine.world_mut().store_mut().expect("store");
    store.insert(entity, TransformDesc::from_translation(at));
}

/// 4×4 grid of spheres, some outside the camera frustum.
fn grid(engine: &mut Engine) -> Vec<Entity> {
    (0..16)
        .map(|idx| {
            let x = (idx % 4) as f32 * 8.0 - 12.0;
            let z = (idx / 4) as f32 * -8.0;
            spawn(engine, Vec3::new(x, 0.0, z))
        })
        .collect()
}

/// Extracts the current frame and its change log.
fn extract(engine: &Engine) -> (FrameUpload, ComponentChanges) {
    extract_render_data_with_changes(engine.world().store().expect("store"))
}

/// Asserts the culler result equals the linear cull of the same upload.
fn assert_culler_parity(culler: &mut BvhFrameCuller, upload: &FrameUpload) {
    let vp = view_proj();
    let mut accel = upload.clone();
    let mut linear = upload.clone();
    assert_eq!(
        culler.cull(&mut accel, &vp),
        cull_frame_upload(&mut linear, &vp)
    );
    assert_eq!(accel.instance_entities, linear.instance_entities);
    assert_eq!(accel.instances.len(), linear.instances.len());
}

#[test]
fn change_driven_sync_tracks_moves_and_matches_linear_cull() {
    let mut engine = Engine::new();
    let spawned = grid(&mut engine);
    let mut culler = BvhFrameCuller::new();

    let (upload0, changes0) = extract(&engine);
    let stats0 = culler.sync(&upload0, Some(&changes0));
    assert_eq!(stats0.mode, CullSyncMode::BulkRebuild);
    assert_eq!(stats0.inserted, 16);
    assert_culler_parity(&mut culler, &upload0);

    let (upload1, changes1) = extract(&engine);
    let stats1 = culler.sync(&upload1, Some(&changes1));
    assert_eq!(stats1.mode, CullSyncMode::Incremental);
    assert_eq!((stats1.skipped, stats1.unchanged), (16, 0));

    move_to(&mut engine, spawned[0], Vec3::new(-11.95, 0.0, 0.0));
    move_to(&mut engine, spawned[1], Vec3::ZERO);
    let (upload2, changes2) = extract(&engine);
    let stats2 = culler.sync(&upload2, Some(&changes2));
    assert_eq!(stats2.mode, CullSyncMode::Incremental);
    assert_eq!((stats2.updated_in_place, stats2.reinserted), (1, 1));
    assert_eq!(stats2.skipped, 14);
    assert!(culler.bvh().matches_spheres(&sphere_list(&upload2)));
    assert_culler_parity(&mut culler, &upload2);
}

/// Instance spheres of `upload` in slot order.
fn sphere_list(upload: &FrameUpload) -> Vec<(Vec3, f32)> {
    upload.instances.iter().map(instance_sphere).collect()
}

#[test]
fn despawn_plus_spawn_in_one_frame_takes_the_dense_path() {
    let mut engine = Engine::new();
    let spawned = grid(&mut engine);
    let mut culler = BvhFrameCuller::new();
    let (upload0, changes0) = extract(&engine);
    culler.sync(&upload0, Some(&changes0));

    engine
        .world()
        .store()
        .expect("store")
        .destroy_entity(spawned[5]);
    spawn(&mut engine, Vec3::new(40.0, 0.0, 0.0));
    let (upload1, changes1) = extract(&engine);
    assert_eq!(upload1.instances.len(), upload0.instances.len());
    let stats = culler.sync(&upload1, Some(&changes1));
    assert_eq!(stats.mode, CullSyncMode::Incremental);
    assert_eq!(stats.skipped, 0, "despawn + spawn must take the dense path");
    assert!(culler.bvh().matches_spheres(&sphere_list(&upload1)));
    assert_culler_parity(&mut culler, &upload1);
}

#[test]
fn stale_sync_token_falls_back_to_the_linear_cull() {
    let mut engine = Engine::new();
    grid(&mut engine);
    let (upload, _) = extract(&engine);
    let vp = view_proj();
    let mut bvh = CullBvh::new();
    let token = sync_bvh_with_upload(&mut bvh, &upload);

    let mut fresh = upload.clone();
    let mut linear = upload.clone();
    let expected = cull_frame_upload(&mut linear, &vp);
    assert_eq!(
        cull_frame_upload_with_bvh(&mut fresh, &bvh, &token, &vp),
        expected
    );
    assert_eq!(fresh.instance_entities, linear.instance_entities);

    // Any mutation after the sync advances the epoch: the token is stale.
    bvh.upsert(0, Vec3::new(500.0, 0.0, 0.0), 1.0);
    let mut stale = upload.clone();
    assert_eq!(
        cull_frame_upload_with_bvh(&mut stale, &bvh, &token, &vp),
        expected
    );
    assert_eq!(stale.instance_entities, linear.instance_entities);

    // A culler that never synced culls linearly too.
    assert_culler_parity(&mut BvhFrameCuller::new(), &upload);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "spheres differ")]
fn upload_mutated_after_sync_trips_the_debug_assertion() {
    let mut engine = Engine::new();
    grid(&mut engine);
    let (mut upload, _) = extract(&engine);
    let mut culler = BvhFrameCuller::new();
    culler.sync(&upload, None);
    upload.instances[3].model_matrix.w_axis.x += 50.0;
    culler.cull(&mut upload, &view_proj());
}
