//! CPU tests of the frame culler: the mode-to-path mapping, the
//! conservative record spheres, the mirror sync, and linear-versus-BVH list
//! parity against a brute-force sphere test.

use glam::Vec4;

use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::Meters;

use super::*;
use crate::cull_bvh::{CullSyncMode, ShadowRig, VisibilityVolume};

/// 60° perspective view-projection from `eye` toward `target`.
fn view_proj(eye: Vec3, target: Vec3) -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
    let projection =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 1.0, 0.1, 80.0);
    projection * view
}

/// A record whose model is `model`.
fn instance_record(model: Mat4) -> PerObjectGpu {
    let mut record: PerObjectGpu = bytemuck::Zeroable::zeroed();
    record.model = model.to_cols_array_2d();
    record
}

/// `side`³ unit spheres on a 3 m grid centred on the origin.
fn grid(side: usize) -> Vec<PerObjectGpu> {
    let half = (side as f32 - 1.0) * 1.5;
    (0..side * side * side)
        .map(|index| {
            let (x, y, z) = (index % side, index / side % side, index / (side * side));
            let at = Vec3::new(x as f32, y as f32, z as f32) * 3.0 - Vec3::splat(half);
            instance_record(Mat4::from_translation(at))
        })
        .collect()
}

/// A culler in `mode` with `records` uploaded once.
fn culler(mode: FrameCulling, records: &[PerObjectGpu]) -> FrameCull {
    let mut cull = FrameCull::default();
    cull.set_mode(mode);
    cull.sync_records(records, None);
    cull
}

/// Slots below `limit` whose record sphere touches `view_proj`.
fn brute_force(records: &[PerObjectGpu], view_proj: &Mat4, limit: usize) -> Vec<u32> {
    let frustum = Frustum::from_view_proj_padded(view_proj, PLANE_ERR_ULPS);
    (0..limit.min(records.len()))
        .filter(|&slot| {
            let (center, radius) = record_sphere(&records[slot]);
            frustum.sphere_visible(center, radius)
        })
        .map(|slot| slot as u32)
        .collect()
}

/// The list of the shadow view `view_proj` below `limit`.
fn listed(cull: &mut FrameCull, view_proj: &Mat4, limit: u32) -> Vec<u32> {
    let mut out = Vec::new();
    cull.list_view((view_proj, false), limit, &mut out);
    out
}

/// A handful of views that see the grid partially, fully, and not at all.
fn views() -> Vec<Mat4> {
    vec![
        view_proj(Vec3::new(0.0, 0.0, 30.0), Vec3::ZERO),
        view_proj(Vec3::new(-12.0, 3.0, 4.0), Vec3::new(-20.0, 0.0, 0.0)),
        view_proj(Vec3::new(5.0, 40.0, 5.0), Vec3::new(5.0, 0.0, 6.0)),
        view_proj(Vec3::new(0.0, 0.0, 200.0), Vec3::new(0.0, 0.0, 400.0)),
    ]
}

#[test]
fn only_the_explicit_bvh_mode_queries_the_tree() {
    for mode in [FrameCulling::Off, FrameCulling::Linear, FrameCulling::Auto] {
        assert!(!uses_bvh(mode, false), "{mode:?}");
    }
    assert!(uses_bvh(FrameCulling::Bvh, false));
    assert!(
        !uses_bvh(FrameCulling::Bvh, true),
        "a quarantined tree idles"
    );
}

#[test]
fn record_sphere_is_tight_for_rotation_scale_and_bounds_a_shear() {
    let rotated = Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, 3.0, 2.0),
        glam::Quat::from_rotation_y(0.7),
        Vec3::new(4.0, 5.0, 6.0),
    );
    let (center, radius) = record_sphere(&instance_record(rotated));
    assert_eq!(center, Vec3::new(4.0, 5.0, 6.0));
    let longest = 3.0 * SPHERE_MARGIN;
    assert!((radius - longest).abs() < 1e-4, "longest axis: {radius}");

    let shear = Mat4::from_cols(Vec4::X, Vec4::new(1.0, 1.0, 0.0, 0.0), Vec4::Z, Vec4::W);
    let (_, radius) = record_sphere(&instance_record(shear));
    // The top singular value of [[1, 1], [0, 1]] is the golden ratio.
    let spectral = (1.0 + 5.0_f32.sqrt()) / 2.0;
    assert!(radius >= spectral, "shear escapes: {radius} < {spectral}");
    for corner in [Vec3::new(1.0, 1.0, 0.0), Vec3::new(-1.0, 1.0, 0.0)] {
        let reach = shear.transform_point3(corner.normalize()).length();
        assert!(reach <= radius, "point escapes: {reach} > {radius}");
    }
}

#[test]
fn off_mode_never_covers_and_drops_the_mirror() {
    let records = grid(4);
    let mut cull = culler(FrameCulling::Linear, &records);
    assert!(cull.covers(records.len() as u32));
    let beyond = records.len() as u32 + 1;
    assert!(!cull.covers(beyond), "a batch beyond the mirror draws all");
    cull.set_mode(FrameCulling::Off);
    cull.sync_records(&records, None);
    assert!(!cull.covers(1));
    assert_eq!(cull.stats(), FrameCullStats::default());
}

#[test]
fn pinned_slots_stay_listed_whatever_the_host_sphere_says() {
    // An attached object's model is written on the GPU after this mirror:
    // the CPU reference must not drop it from a view. Slot 5 goes far behind
    // the camera, so the ordinary test culls it.
    let mut records = grid(4);
    records[5] = instance_record(Mat4::from_translation(Vec3::new(0.0, 0.0, -500.0)));
    let view = view_proj(Vec3::new(0.0, 0.0, 30.0), Vec3::ZERO);
    let mut cull = culler(FrameCulling::Linear, &records);
    assert!(!listed(&mut cull, &view, records.len() as u32).contains(&5));
    cull.sync_records_pinned(&records, Some(&[]), &[5]);
    assert!(
        listed(&mut cull, &view, records.len() as u32).contains(&5),
        "a pinned slot is decided on the GPU, not dropped by the host"
    );
    cull.sync_records_pinned(&records, Some(&[]), &[]);
    assert!(
        !listed(&mut cull, &view, records.len() as u32).contains(&5),
        "unpinning restores the ordinary sphere test"
    );
}

#[test]
fn linear_and_bvh_lists_match_the_brute_force_test() {
    let mut records = grid(10);
    let mut linear = culler(FrameCulling::Linear, &records);
    let mut bvh = culler(FrameCulling::Bvh, &records);
    for frame in 0..4_u32 {
        let dirty: Vec<u32> = (0..records.len() as u32).step_by(7).collect();
        for &slot in &dirty {
            let shift = Vec3::new(0.5, -0.25, 0.75) * (frame as f32 + 1.0);
            let model = Mat4::from_cols_array_2d(&records[slot as usize].model);
            records[slot as usize] = instance_record(Mat4::from_translation(shift) * model);
        }
        linear.sync_records(&records, Some(&dirty));
        bvh.sync_records(&records, Some(&dirty));
        assert!(bvh.stats().bvh && !linear.stats().bvh);
        for view in views() {
            for limit in [records.len(), records.len() / 3] {
                let expected = brute_force(&records, &view, limit);
                assert_eq!(listed(&mut linear, &view, limit as u32), expected);
                assert_eq!(listed(&mut bvh, &view, limit as u32), expected);
            }
        }
    }
}

#[test]
fn dirty_uploads_sync_only_the_moved_records() {
    let mut records = grid(10);
    let mut cull = culler(FrameCulling::Bvh, &records);
    assert_eq!(cull.stats().moved, records.len(), "a dense first mirror");
    records[3] = instance_record(Mat4::from_translation(Vec3::splat(1.0)));
    records[40] = instance_record(Mat4::from_translation(Vec3::splat(-1.0)));
    let dirty = [3, 17, 40];
    cull.sync_records(&records, Some(&dirty));
    let stats = cull.stats();
    assert_eq!(stats.moved, 2, "slot 17 was named but did not move");
    let sync = stats.sync.expect("the BVH is in use");
    assert_eq!(sync.mode, CullSyncMode::Incremental);
    assert_eq!(sync.stale_fallbacks, 0);
    assert!(cull.bvh.matches_spheres(&cull.spheres));
}

#[test]
fn a_resized_upload_re_mirrors_densely() {
    let records = grid(6);
    let mut cull = culler(FrameCulling::Bvh, &records);
    let shorter = &records[..records.len() - 5];
    cull.sync_records(shorter, Some(&[]));
    assert_eq!(cull.stats().slots, shorter.len());
    assert_eq!(cull.stats().moved, shorter.len());
    assert!(cull.bvh.matches_spheres(&cull.spheres));
    let view = views()[0];
    let expected = brute_force(shorter, &view, shorter.len());
    assert_eq!(listed(&mut cull, &view, shorter.len() as u32), expected);
}

#[test]
fn periodic_audit_keeps_a_fresh_tree() {
    let mut records = grid(5);
    let mut cull = culler(FrameCulling::Bvh, &records);
    for frame in 0..VERIFY_PERIOD_UPLOADS {
        let slot = (frame as usize * 13) % records.len();
        let model = Mat4::from_translation(Vec3::new(frame as f32 * 0.01, 0.0, 0.0));
        records[slot] = instance_record(model);
        cull.sync_records(&records, Some(&[slot as u32]));
        let sync = cull.stats().sync.expect("the BVH is in use");
        assert_eq!(sync.stale_fallbacks, 0, "frame {frame}");
    }
    assert!(cull.bvh.matches_spheres(&cull.spheres));
}

/// A shadowed point light at `position` reaching `range` metres.
fn point_light(position: Vec3, range: f32) -> LightDesc {
    LightDesc::Point {
        position,
        intensity: 100.0,
        color: [1.0, 1.0, 1.0],
        range: Meters::new(range),
        shadow: ShadowCast::Enabled,
    }
}

#[test]
fn periodic_audit_queries_light_and_published_volumes() {
    let records = grid(5);
    let mut cull = culler(FrameCulling::Bvh, &records);
    let light = point_light(Vec3::new(2.0, 1.0, 0.0), 6.0);
    cull.audit.lights.record(&[light], ShadowRig::default());
    let vp = views()[0].to_cols_array_2d();
    cull.shadow.publish_layer_vps(&[vp], &[]);
    cull.shadow.publish_cascade_vps(&[vp, vp]);
    cull.note_camera(views()[1]);
    // `culler` made the first upload; the round starts on upload 240 with
    // the mirror check and no volume.
    for frame in 2..=VERIFY_PERIOD_UPLOADS {
        cull.sync_records(&records, Some(&[]));
        assert_eq!(cull.stats().audited_volumes, 0, "frame {frame}");
    }
    // Point range plus six faces, the camera, one layer and two cascades:
    // eleven volumes, one per upload.
    let mut audited = Vec::new();
    for _ in 0..12 {
        cull.sync_records(&records, Some(&[]));
        let stats = cull.stats();
        assert_eq!(stats.sync.map(|sync| sync.stale_fallbacks), Some(0));
        audited.push(stats.audited_volumes);
    }
    assert_eq!(audited, [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0]);
}

#[test]
fn query_audit_flags_a_tree_that_answers_unlike_the_mirror() {
    let records = grid(4);
    let cull = culler(FrameCulling::Bvh, &records);
    let volumes = [
        VisibilityVolume::from_view_proj(&views()[0]),
        VisibilityVolume::sphere(Vec3::ZERO, Meters::new(4.0)),
    ];
    assert!(audit::queries_match(&cull.bvh, &cull.spheres, &volumes));
    let moved: Vec<(Vec3, f32)> = cull
        .spheres
        .iter()
        .map(|&(center, radius)| (center + Vec3::splat(500.0), radius))
        .collect();
    assert!(!audit::queries_match(&cull.bvh, &moved, &volumes));
}

#[test]
fn auto_mode_scans_linearly_for_any_scene() {
    let records = grid(10);
    let mut auto = culler(FrameCulling::Auto, &records);
    let mut linear = culler(FrameCulling::Linear, &records);
    for view in [views()[3], view_proj(Vec3::new(0.0, 0.0, 60.0), Vec3::ZERO)] {
        for _ in 0..4 {
            auto.sync_records(&records, Some(&[]));
            let stats = auto.stats();
            assert!(!stats.bvh && stats.sync.is_none(), "{stats:?}");
            let count = records.len() as u32;
            assert_eq!(
                listed(&mut auto, &view, count),
                listed(&mut linear, &view, count)
            );
        }
    }
}

#[test]
fn switching_to_off_clears_the_report() {
    let records = grid(4);
    let mut cull = culler(FrameCulling::Bvh, &records);
    listed(&mut cull, &views()[0], records.len() as u32);
    assert_ne!(cull.stats(), FrameCullStats::default());
    cull.set_mode(FrameCulling::Off);
    assert_eq!(cull.stats(), FrameCullStats::default());
    assert!(!cull.covers(1));
}

#[test]
fn listing_counts_views_listed_and_culled_slots() {
    let records = grid(4);
    let mut cull = culler(FrameCulling::Linear, &records);
    let view = views()[0];
    let first = listed(&mut cull, &view, 40);
    let empty = listed(&mut cull, &views()[3], 40);
    let stats = cull.stats();
    assert!(empty.is_empty());
    assert_eq!(stats.views, 2);
    assert_eq!(stats.listed, first.len());
    assert_eq!(stats.culled, 2 * 40 - first.len());
    let shadow = ViewCullCounts {
        views: 2,
        listed: first.len(),
        culled: 2 * 40 - first.len(),
    };
    assert_eq!(
        (stats.camera, stats.shadow),
        (ViewCullCounts::default(), shadow)
    );
}

#[test]
fn listing_splits_camera_and_shadow_counts() {
    let records = grid(4);
    let mut cull = culler(FrameCulling::Linear, &records);
    let view = views()[0];
    let shadow = listed(&mut cull, &view, 40);
    let mut camera = Vec::new();
    cull.list_view((&view, true), 40, &mut camera);
    let stats = cull.stats();
    assert_eq!(camera, shadow, "no detail thresholds: the same list");
    let counts = ViewCullCounts {
        views: 1,
        listed: camera.len(),
        culled: 40 - camera.len(),
    };
    assert_eq!((stats.camera, stats.shadow), (counts, counts));
    assert_eq!(stats.views, 2);
    assert_eq!(stats.listed, 2 * camera.len());
}

#[test]
fn published_view_projections_mirror_in_order() {
    let mut cull = FrameCull::default();
    let [a, b, c] = [1.0, 2.0, 3.0].map(|s| Mat4::from_scale(Vec3::splat(s)));
    let [ca, cb, cc] = [a, b, c].map(|vp| vp.to_cols_array_2d());
    let shadow = &mut cull.shadow;
    shadow.publish_layer_vps(&[ca, cb], &[cc]);
    shadow.publish_cascade_vps(&[cc]);
    assert_eq!(shadow.vps.layers, vec![a, b]);
    assert_eq!(shadow.vps.cube_faces, vec![c]);
    assert_eq!(shadow.vps.cascades, vec![c]);
    shadow.publish_layer_vps(&[], &[]);
    assert!(shadow.vps.layers.is_empty() && shadow.vps.cube_faces.is_empty());
    shadow.publish_cascade_vps(&[ca]);
    shadow.forget();
    assert!(shadow.pipelines.is_none() && shadow.vps.cascades.is_empty());
}

#[test]
fn shadow_views_order_layers_cascades_faces_then_atlas_tiles() {
    let [a, b, c, d] = [1.0, 2.0, 3.0, 4.0].map(|s| Mat4::from_scale(Vec3::splat(s)));
    let vps = ShadowVps {
        layers: vec![a, b],
        cascades: vec![c],
        cube_faces: vec![d, a],
    };
    let views = ShadowViewSet {
        layers: 1,
        cascades: 1,
        cube_faces: 2,
        atlas: true,
    };
    let (ordered, ends) = ordered_vps(&vps, views, &[None, Some(b)]);
    let expected = [Some(a), Some(c), Some(d), Some(a), None, Some(b)];
    assert_eq!(ordered, expected, "unpublished views are not listed");
    assert_eq!(ends, [1, 2, 4]);
    assert!(!views.is_empty());
    assert!(ShadowViewSet::default().is_empty());
}

#[test]
fn only_cube_faces_flip_the_shadow_winding() {
    assert!(ShadowView::CubeFace(3).mirrored());
    assert!(ShadowView::Atlas(0, true).mirrored());
    assert!(!ShadowView::Atlas(0, false).mirrored());
    assert!(!ShadowView::Layer(0).mirrored());
    assert!(!ShadowView::Cascade(1).mirrored());
}

mod lod;
mod repair;

#[test]
fn detail_lists_drop_exactly_the_slots_the_detail_test_rejects_in_every_mode() {
    let records = grid(9);
    let limit = records.len() as u32;
    let view = view_proj(Vec3::new(0.0, 0.0, 30.0), Vec3::ZERO);
    let thresholds = DetailCulling {
        max_distance: 36.0,
        min_screen_size: 0.04,
    };
    let detail = DetailView::of(thresholds, &view).expect("a perspective camera");
    let frustum = brute_force(&records, &view, records.len());
    let expected: Vec<u32> = frustum
        .iter()
        .copied()
        .filter(|&slot| {
            let (center, radius) = record_sphere(&records[slot as usize]);
            detail.keeps(center, radius)
        })
        .collect();
    let dropped = frustum.len() - expected.len();
    assert!(
        dropped > 0 && !expected.is_empty(),
        "{dropped} of {}",
        frustum.len()
    );
    for mode in [FrameCulling::Linear, FrameCulling::Bvh, FrameCulling::Auto] {
        let mut cull = culler(mode, &records);
        cull.detail = thresholds;
        let mut out = Vec::new();
        cull.list_view((&view, true), limit, &mut out);
        assert_eq!(out, expected, "{mode:?}");
        assert_eq!(cull.stats().detail_culled, dropped, "{mode:?}");
        assert_eq!(
            listed(&mut cull, &view, limit),
            frustum,
            "{mode:?}: shadow views"
        );
        assert_eq!(cull.stats().detail_culled, dropped, "{mode:?}");
        cull.set_mode(FrameCulling::Linear);
        assert_eq!(cull.detail, thresholds, "{mode:?}: a mode switch keeps it");
    }
}
