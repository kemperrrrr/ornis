//! Unit tests for [`super::CullBvh`], [`super::CullAabb`], [`super::ShadowQuery`],
//! and [`super::ProbeQuery`].

use glam::{Mat4, Vec3, Vec4};
use ornis_assets::LightDesc;
use ornis_assets::scene::ShadowCast;
use ornis_core::{Degrees, Meters, UnitVec3};

use crate::camera::Frustum;
use crate::ibl::CubeFace;

use super::arena::BvhArena;
use super::bounds::{
    ALL_PLANES_MASK, classify_aabb_planes, insert_sorted_unique, remove_sorted, same_sphere_bits,
    sphere_overlaps_query,
};
use super::{
    CullAabb, CullBvh, CullSyncMode, CullUpdateOutcome, LightShadowViews, ProbeQuery, ShadowQuery,
    VisibilityVolume,
};

fn perspective_frustum(eye: Vec3, target: Vec3, far: f32) -> Frustum {
    let view = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 16.0 / 9.0, 0.1, far);
    let vp = proj * view;
    Frustum::from_view_proj(&vp)
}

fn linear_frustum_visible(spheres: &[(Vec3, f32)], f: &Frustum) -> Vec<u32> {
    spheres
        .iter()
        .enumerate()
        .filter_map(|(i, &(c, r))| f.sphere_visible(c, r).then_some(i as u32))
        .collect()
}

fn linear_sphere_visible(spheres: &[(Vec3, f32)], center: Vec3, radius: f32) -> Vec<u32> {
    spheres
        .iter()
        .enumerate()
        .filter_map(|(i, &(c, r))| {
            let hit = sphere_overlaps_query(c, r, center, radius);
            hit.then_some(i as u32)
        })
        .collect()
}

#[test]
fn cull_aabb_predicates_and_plane_classification_behave_conservatively() {
    let tight = CullAabb::from_sphere_tight(Vec3::new(1.0, 2.0, 3.0), 1.5);
    let fat = CullAabb::from_sphere_fat(Vec3::new(1.0, 2.0, 3.0), 1.5);
    assert!(fat.contains(&tight));
    assert!(!tight.contains(&fat));
    assert!(fat.half_area() > tight.half_area());

    let merged = tight.union(CullAabb::from_sphere_tight(Vec3::new(-4.0, 0.0, 0.0), 0.5));
    assert!(merged.contains(&tight));
    assert!(tight.overlaps_sphere(Vec3::new(3.4, 2.0, 3.0), 1.0));
    assert!(!tight.overlaps_sphere(Vec3::new(10.0, 2.0, 3.0), 1.0));
    assert!(tight.inside_sphere(Vec3::new(1.0, 2.0, 3.0), 4.0));
    assert!(!tight.inside_sphere(Vec3::new(1.0, 2.0, 3.0), 1.0));

    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 100.0);
    let inside_box = CullAabb::from_sphere_tight(Vec3::ZERO, 0.25);
    let outside_box = CullAabb::from_sphere_tight(Vec3::new(0.0, 0.0, 25.0), 0.5);
    let planes = frustum.planes();
    assert_eq!(
        classify_aabb_planes(&inside_box, &planes, ALL_PLANES_MASK),
        Some(0)
    );
    assert_eq!(
        classify_aabb_planes(&outside_box, &planes, ALL_PLANES_MASK),
        None
    );

    let zero_planes = [Vec4::ZERO; 6];
    assert_eq!(
        classify_aabb_planes(&outside_box, &zero_planes, ALL_PLANES_MASK),
        Some(ALL_PLANES_MASK)
    );
    assert!(sphere_overlaps_query(Vec3::NAN, 1.0, Vec3::ZERO, 1.0));
    assert!(same_sphere_bits((Vec3::NAN, 1.0), (Vec3::NAN, 1.0)));

    let mut list = Vec::new();
    insert_sorted_unique(&mut list, 7);
    insert_sorted_unique(&mut list, 2);
    insert_sorted_unique(&mut list, 7);
    assert_eq!(list, vec![2, 7]);
    remove_sorted(&mut list, 2);
    assert_eq!(list, vec![7]);
}

#[test]
fn empty_single_and_coincident_builds_match_linear_reference() {
    let arena = BvhArena::default();
    assert_eq!(arena.leaf_count, 0);

    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 8.0), Vec3::ZERO, 60.0);
    let mut bvh = CullBvh::new();
    assert!(bvh.is_empty());
    assert_eq!(bvh.active_len(), 0);
    assert!(bvh.query_frustum(&frustum).is_empty());

    let single = [(Vec3::ZERO, 1.0)];
    bvh.rebuild(&single);
    assert_eq!(bvh.active_len(), 1);
    assert_eq!(bvh.query_frustum(&frustum), vec![0]);

    // 32 coincident spheres stress median partitioning when centroid span is zero.
    let coincident = vec![(Vec3::new(0.5, -0.25, -2.0), 0.75); 32];
    let coi_bvh = CullBvh::from_spheres(&coincident);
    assert_eq!(coi_bvh.active_len(), 32);
    assert_eq!(
        coi_bvh.query_frustum(&frustum),
        linear_frustum_visible(&coincident, &frustum)
    );

    bvh.clear();
    assert!(bvh.is_empty());
}

#[test]
fn upsert_uses_fat_aabb_in_place_fast_path_and_reinserts_on_escape() {
    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 80.0);
    let mut bvh = CullBvh::new();

    assert_eq!(bvh.upsert(0, Vec3::ZERO, 1.0), CullUpdateOutcome::Inserted);
    assert_eq!(
        bvh.upsert(1, Vec3::new(40.0, 0.0, 0.0), 1.0),
        CullUpdateOutcome::Inserted
    );
    assert_eq!(bvh.upsert(0, Vec3::ZERO, 1.0), CullUpdateOutcome::Unchanged);
    // Margin for r=1.0 is max(0.25, 0.25) = 0.25 -> delta 0.1 stays inside fat AABB.
    assert_eq!(
        bvh.upsert(0, Vec3::new(0.1, -0.05, 0.05), 1.0),
        CullUpdateOutcome::UpdatedInPlace
    );
    // Moving 30 m escapes the fat AABB and triggers O(log N) SAH reinsertion.
    assert_eq!(
        bvh.upsert(0, Vec3::new(30.0, 0.0, 0.0), 1.0),
        CullUpdateOutcome::Reinserted
    );
    assert!(bvh.query_frustum(&frustum).is_empty());

    // Bring slot 1 into view and remove slot 0.
    assert_eq!(
        bvh.upsert(1, Vec3::new(0.0, 0.0, -2.0), 0.8),
        CullUpdateOutcome::Reinserted
    );
    assert!(bvh.remove(0));
    assert!(!bvh.remove(0));
    assert!(!bvh.remove(99));
    assert_eq!(bvh.active_len(), 1);
    assert_eq!(bvh.query_frustum(&frustum), vec![1]);
}

#[test]
fn non_finite_and_negative_radius_spheres_fail_open_across_all_transitions() {
    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 50.0);
    let mut bvh = CullBvh::from_spheres(&[
        (Vec3::new(100.0, 0.0, 0.0), 1.0),
        (Vec3::NAN, 1.0),
        (Vec3::new(200.0, 0.0, 0.0), -0.5),
    ]);
    assert_eq!(bvh.active_len(), 3);
    assert_eq!(bvh.query_frustum(&frustum), vec![1, 2]);

    // Same NaN bits -> Unchanged; different non-bounded value -> UpdatedInPlace.
    assert_eq!(bvh.upsert(1, Vec3::NAN, 1.0), CullUpdateOutcome::Unchanged);
    assert_eq!(
        bvh.upsert(1, Vec3::INFINITY, 2.0),
        CullUpdateOutcome::UpdatedInPlace
    );
    // Transition FailOpen -> Bounded off-screen -> Reinserted and culled.
    assert_eq!(
        bvh.upsert(1, Vec3::new(120.0, 0.0, 0.0), 1.0),
        CullUpdateOutcome::Reinserted
    );
    assert_eq!(bvh.query_frustum(&frustum), vec![2]);

    // Transition Bounded -> FailOpen -> Reinserted and visible again.
    assert_eq!(
        bvh.upsert(0, Vec3::new(0.0, f32::NAN, 0.0), 1.0),
        CullUpdateOutcome::Reinserted
    );
    assert_eq!(bvh.query_frustum(&frustum), vec![0, 2]);
    assert!(bvh.remove(2));
    assert_eq!(bvh.query_frustum(&frustum), vec![0]);

    // Degenerate zero-matrix frustum fails open for all active slots.
    let degen = Frustum::from_view_proj(&Mat4::ZERO);
    assert_eq!(bvh.query_frustum(&degen), vec![0, 1]);
}

#[test]
fn sync_spheres_and_sync_spheres_changed_track_incremental_and_rebalance_modes() {
    let frustum = perspective_frustum(Vec3::new(0.0, 4.0, 18.0), Vec3::ZERO, 120.0);
    let mut spheres: Vec<(Vec3, f32)> = (0..80)
        .map(|i| {
            let x = (i % 10) as f32 * 4.0 - 18.0;
            let z = (i / 10) as f32 * -5.0;
            (Vec3::new(x, 0.0, z), 0.9)
        })
        .collect();

    let mut bvh = CullBvh::new();
    let initial = bvh.sync_spheres(&spheres);
    assert_eq!(initial.mode, CullSyncMode::BulkRebuild);
    assert_eq!(initial.inserted, 80);
    assert_eq!(
        bvh.query_frustum(&frustum),
        linear_frustum_visible(&spheres, &frustum)
    );

    // Small jitter on 4 slots -> Incremental UpdatedInPlace, 76 Unchanged.
    for s in spheres.iter_mut().take(4) {
        s.0.x += 0.05;
    }
    let inc = bvh.sync_spheres(&spheres);
    assert_eq!(inc.mode, CullSyncMode::Incremental);
    assert_eq!(inc.updated_in_place, 4);
    assert_eq!(inc.unchanged, 76);

    // Dirty-list sync with 2 jittered slots + 2 appended slots.
    spheres[10].0.y += 0.04;
    spheres[20].0.z -= 50.0;
    spheres.push((Vec3::new(0.0, 1.0, -3.0), 0.5));
    spheres.push((Vec3::new(60.0, 0.0, 0.0), 0.5));
    let dirty_stats = bvh.sync_spheres_changed(&spheres, &[10, 20]);
    assert_eq!(dirty_stats.mode, CullSyncMode::Incremental);
    assert_eq!(dirty_stats.inserted, 2);
    assert_eq!(dirty_stats.updated_in_place, 1);
    assert_eq!(dirty_stats.reinserted, 1);
    assert_eq!(
        bvh.query_frustum(&frustum),
        linear_frustum_visible(&spheres, &frustum)
    );

    // Truncate tail and verify parity.
    spheres.truncate(70);
    let shrunk = bvh.sync_spheres_changed(&spheres, &[]);
    assert_eq!(shrunk.removed, 12);
    assert_eq!(
        bvh.query_frustum(&frustum),
        linear_frustum_visible(&spheres, &frustum)
    );

    // Teleport >50% of scene -> automatic BulkRebuild rebalance.
    for s in &mut spheres {
        s.0 += Vec3::new(250.0, 0.0, 0.0);
    }
    let rebalanced = bvh.sync_spheres(&spheres);
    assert_eq!(rebalanced.mode, CullSyncMode::BulkRebuild);

    let cleared = bvh.sync_spheres(&[]);
    assert_eq!(cleared.mode, CullSyncMode::BulkRebuild);
    assert_eq!(cleared.removed, 70);
    assert!(bvh.is_empty());
}

/// 9x9 grid of `0.8 m` spheres at a `5 m` pitch on the `y = 0` plane.
fn shadow_probe_grid() -> Vec<(Vec3, f32)> {
    (-4..=4)
        .flat_map(|ix| {
            let x = ix as f32 * 5.0;
            (-4..=4).map(move |iz| (Vec3::new(x, 0.0, iz as f32 * 5.0), 0.8))
        })
        .collect()
}

/// White unit-intensity `+Y` directional light with the given shadow mode.
fn vertical_directional_light(shadow: ShadowCast) -> LightDesc {
    LightDesc::Directional {
        direction: UnitVec3::Y,
        intensity: 1.0,
        color: [1.0, 1.0, 1.0],
        shadow,
    }
}

#[test]
fn directional_shadow_queries_match_linear_visibility() {
    let spheres = shadow_probe_grid();
    let bvh = CullBvh::from_spheres(&spheres);

    // Vertical +Y directional light exercises the collinear-up (+X) fallback.
    let dir_frustum = ShadowQuery::directional(UnitVec3::Y);
    assert_eq!(
        bvh.query_frustum(&dir_frustum),
        linear_frustum_visible(&spheres, &dir_frustum)
    );

    let fitted =
        ShadowQuery::directional_fitted(UnitVec3::Z, Vec3::new(5.0, 0.0, -5.0), Meters::new(18.0));
    assert_eq!(
        bvh.query_frustum(&fitted),
        linear_frustum_visible(&spheres, &fitted)
    );
    let nan_fitted = ShadowQuery::directional_fitted(UnitVec3::Z, Vec3::NAN, Meters::new(8.0));
    assert_eq!(
        bvh.query_frustum(&nan_fitted),
        linear_frustum_visible(&spheres, &nan_fitted)
    );

    // LightDesc -> Option<LightShadowViews>: Disabled yields no views.
    let unshadowed = vertical_directional_light(ShadowCast::Disabled);
    assert!(ShadowQuery::for_light(&unshadowed).is_none());

    let shadowed_dir = vertical_directional_light(ShadowCast::Enabled);
    let Some(LightShadowViews::Directional(dir_from_desc)) = ShadowQuery::for_light(&shadowed_dir)
    else {
        panic!("expected Directional shadow view");
    };
    assert_eq!(
        bvh.query_frustum(&dir_from_desc),
        bvh.query_frustum(&dir_frustum)
    );
}

#[test]
fn spot_and_point_shadow_queries_match_linear_visibility() {
    let spheres = shadow_probe_grid();
    let bvh = CullBvh::from_spheres(&spheres);

    let spot_light = LightDesc::Spot {
        position: Vec3::new(0.0, 8.0, 0.0),
        direction: UnitVec3::new(Vec3::new(0.0, -1.0, 0.0)).expect("unit -Y"),
        intensity: 10.0,
        color: [1.0, 1.0, 1.0],
        range: Meters::new(25.0),
        inner_angle: Degrees::new(20.0),
        outer_angle: Degrees::new(35.0),
        shadow: ShadowCast::Enabled,
    };
    let Some(LightShadowViews::Spot(spot_frustum)) = ShadowQuery::for_light(&spot_light) else {
        panic!("expected Spot shadow view");
    };
    assert_eq!(
        bvh.query_frustum(&spot_frustum),
        linear_frustum_visible(&spheres, &spot_frustum)
    );

    let point_light = LightDesc::Point {
        position: Vec3::ZERO,
        intensity: 8.0,
        color: [1.0, 1.0, 1.0],
        range: Meters::new(12.0),
        shadow: ShadowCast::Enabled,
    };
    let Some(LightShadowViews::Point { range, faces }) = ShadowQuery::for_light(&point_light)
    else {
        panic!("expected Point shadow views");
    };
    assert_eq!(
        bvh.query_volume(&range),
        linear_sphere_visible(&spheres, Vec3::ZERO, 12.0)
    );
    let single_face = ShadowQuery::point_face(Vec3::ZERO, Meters::new(12.0), CubeFace::PositiveX);
    assert_eq!(
        bvh.query_frustum(&single_face),
        bvh.query_frustum(&faces[0])
    );

    let per_face = bvh.query_many_frustums(&faces[..]);
    for (face_vis, face_frustum) in per_face.iter().zip(faces.iter()) {
        assert_eq!(face_vis, &linear_frustum_visible(&spheres, face_frustum));
    }
}

#[test]
fn probe_queries_match_linear_visibility_and_cover_nearby_casters() {
    let spheres = shadow_probe_grid();
    let bvh = CullBvh::from_spheres(&spheres);

    // Probe influence sphere + 6 cubemap capture faces cover all nearby casters.
    let probe_vol = ProbeQuery::influence_sphere(Vec3::ZERO, Meters::new(9.0));
    assert_eq!(
        bvh.query_volume(&probe_vol),
        linear_sphere_visible(&spheres, Vec3::ZERO, 9.0)
    );
    let probe_face = ProbeQuery::cube_face(
        Vec3::ZERO,
        Meters::new(0.5),
        Meters::new(0.1),
        CubeFace::NegativeZ,
    );
    assert_eq!(
        bvh.query_frustum(&probe_face),
        linear_frustum_visible(&spheres, &probe_face)
    );
    let probe_faces = ProbeQuery::all_cube_faces(Vec3::ZERO, Meters::new(0.1), Meters::new(30.0));
    let mut union_vis: Vec<u32> = bvh
        .query_many_frustums(&probe_faces)
        .into_iter()
        .flatten()
        .collect();
    union_vis.sort_unstable();
    union_vis.dedup();
    // Every non-origin grid sphere (dist >= 5 m, inside 30 m far) is seen by >=1 face.
    assert!(union_vis.len() >= spheres.len() - 1);

    let vp_vol = VisibilityVolume::from_view_proj(&Mat4::IDENTITY);
    let mut into_buf = vec![999];
    bvh.query_volume_into(&vp_vol, &mut into_buf);
    assert_eq!(into_buf, bvh.query_volume(&vp_vol));
}
