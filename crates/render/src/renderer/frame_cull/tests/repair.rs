//! CPU tests of the frame culler's self-repair and reporting (#337 review
//! R1, R3, R7, R9): a structurally corrupted tree rebuilt by the audit,
//! the quarantine fallback, small objects far from the origin, and the
//! disengage notes; plus the scan each mode routes a view to (#233).

use super::*;

/// Deterministic pseudo-random `f32` in `0..1` (64-bit LCG).
fn next_unit(state: &mut u64) -> f32 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*state >> 40) as f32 / (1_u64 << 24) as f32
}

#[test]
fn audit_rebuilds_a_tree_with_a_corrupted_box() {
    let records = grid(6);
    let count = records.len() as u32;
    let camera = views()[0];
    let expected = brute_force(&records, &camera, records.len());
    let mut cull = culler(FrameCulling::Bvh, &records);
    cull.note_camera(camera);
    cull.bvh.corrupt_root_for_test();
    assert!(
        listed(&mut cull, &camera, count).is_empty(),
        "the fault hides every slot"
    );
    // `culler` made upload 1; upload 240 checks the (intact) mirror.
    for frame in 2..=VERIFY_PERIOD_UPLOADS {
        cull.sync_records(&records, Some(&[]));
        let sync = cull.stats().sync.expect("the BVH is in use");
        assert_eq!(sync.stale_fallbacks, 0, "frame {frame}");
    }
    // Upload 241 compares the camera volume, fails, and rebuilds.
    cull.sync_records(&records, Some(&[]));
    let stats = cull.stats();
    assert_eq!(stats.sync.map(|sync| sync.stale_fallbacks), Some(1));
    assert!(stats.bvh && !stats.bvh_quarantined);
    assert_eq!(listed(&mut cull, &camera, count), expected);
    assert!(cull.bvh.validate().is_ok());
}

#[test]
fn a_quarantined_tree_lists_linearly_until_the_mode_is_selected_again() {
    let records = grid(6);
    let camera = views()[0];
    let mut cull = culler(FrameCulling::Bvh, &records);
    cull.notes.quarantined = true;
    cull.sync_records(&records, Some(&[]));
    let stats = cull.stats();
    assert!(!stats.bvh && stats.bvh_quarantined && stats.sync.is_none());
    let expected = brute_force(&records, &camera, records.len());
    assert_eq!(listed(&mut cull, &camera, records.len() as u32), expected);
    cull.set_mode(FrameCulling::Bvh);
    cull.sync_records(&records, None);
    assert!(cull.stats().bvh && !cull.stats().bvh_quarantined);
}

/// Whether any of the 26 cube, edge, and face directions of the unit
/// sphere under `model` lands inside the clip volume of `view_proj`
/// (computed like the vertex stage: `view_proj * (model * p)` in `f32`).
fn reaches_clip(view_proj: &Mat4, model: &Mat4) -> bool {
    let lattice = |index: usize| (index % 3) as f32 - 1.0;
    (0..27)
        .map(|index| Vec3::new(lattice(index), lattice(index / 3), lattice(index / 9)))
        .filter(|direction| *direction != Vec3::ZERO)
        .any(|direction| {
            let clip = *view_proj * (*model * direction.normalize().extend(1.0));
            let inside = clip.x.abs() <= clip.w && clip.y.abs() <= clip.w;
            inside && clip.z >= 0.0 && clip.z <= clip.w
        })
}

#[test]
fn small_objects_far_from_the_origin_are_never_dropped_while_visible() {
    for origin in [1.0e4_f32, 3.0e4, 1.0e5] {
        let eye = Vec3::new(origin, 2.0, origin);
        let view = glam::camera::rh::view::look_at_mat4(eye, eye - Vec3::Z, Vec3::Y);
        let projection = glam::camera::rh::proj::directx::perspective(1.0, 1.5, 0.1, 400.0);
        let view_proj = projection * view;
        let mut state = origin.to_bits() as u64;
        let records: Vec<PerObjectGpu> = (0..4096)
            .map(|_| {
                let offset = Vec3::new(
                    (next_unit(&mut state) - 0.5) * 600.0,
                    (next_unit(&mut state) - 0.5) * 300.0,
                    -next_unit(&mut state) * 420.0,
                );
                let scale = 0.01 + next_unit(&mut state) * 0.2;
                instance_record(Mat4::from_scale_rotation_translation(
                    Vec3::splat(scale),
                    glam::Quat::from_rotation_y(next_unit(&mut state) * 6.0),
                    eye + offset,
                ))
            })
            .collect();
        for mode in [FrameCulling::Linear, FrameCulling::Bvh] {
            let mut cull = culler(mode, &records);
            let kept = listed(&mut cull, &view_proj, records.len() as u32);
            let dropped =
                (0..records.len() as u32).filter(|slot| kept.binary_search(slot).is_err());
            for slot in dropped {
                let model = Mat4::from_cols_array_2d(&records[slot as usize].model);
                assert!(
                    !reaches_clip(&view_proj, &model),
                    "{mode:?} at {origin}: {slot}"
                );
            }
        }
    }
}

#[test]
fn a_device_without_vertex_storage_drops_culling_to_off() {
    let records = grid(3);
    let mut cull = culler(FrameCulling::Auto, &records);
    assert!(!cull.engage(Some(CullDisengaged::NoVertexStorage), true));
    assert_eq!(cull.mode(), FrameCulling::Off);
    assert!(!cull.covers(1));
    assert_eq!(
        cull.stats().disengaged,
        Some(CullDisengaged::NoVertexStorage)
    );
    assert_eq!(
        cull.notes.take_new_disengaged(),
        Some(CullDisengaged::NoVertexStorage)
    );
    assert_eq!(
        cull.notes.take_new_disengaged(),
        None,
        "each reason is reported once"
    );
}

#[test]
fn disengage_reasons_are_noted_per_draw_and_reported_once() {
    let records = grid(3);
    let mut cull = culler(FrameCulling::Linear, &records);
    assert!(!cull.engage(Some(CullDisengaged::NonUnitMesh), true));
    assert_eq!(cull.stats().disengaged, Some(CullDisengaged::NonUnitMesh));
    assert_eq!(
        cull.notes.take_new_disengaged(),
        Some(CullDisengaged::NonUnitMesh)
    );
    assert!(!cull.engage(Some(CullDisengaged::NonUnitMesh), true));
    assert_eq!(cull.notes.take_new_disengaged(), None);
    assert!(cull.engage(None, true));
    assert_eq!(cull.stats().disengaged, None);
    assert_eq!(cull.notes.take_new_disengaged(), None);
    assert!(!cull.engage(Some(CullDisengaged::IndirectPath), true));
    assert_eq!(
        cull.notes.take_new_disengaged(),
        Some(CullDisengaged::IndirectPath)
    );
    assert!(
        cull.engage(None, false),
        "a culled shadow pass keeps the note"
    );
    assert_eq!(cull.notes.take_new_disengaged(), None);
    assert_eq!(cull.stats().disengaged, Some(CullDisengaged::IndirectPath));
    let mut off = culler(FrameCulling::Off, &records);
    assert!(!off.engage(Some(CullDisengaged::IndirectPath), true));
    assert_eq!(
        off.stats().disengaged,
        None,
        "nothing is noted while culling is off"
    );
}

#[test]
fn each_mode_routes_its_views_to_its_scan() {
    assert_eq!(view_scan(FrameCulling::Auto, false), ViewScan::Parallel);
    assert_eq!(view_scan(FrameCulling::Linear, false), ViewScan::Linear);
    assert_eq!(
        view_scan(FrameCulling::Bvh, false),
        ViewScan::Linear,
        "a quarantined or idle tree scans on the calling thread"
    );
    assert_eq!(view_scan(FrameCulling::Bvh, true), ViewScan::Tree);
    assert_eq!(FrameCulling::default(), FrameCulling::Auto, "#233");
}

#[test]
fn auto_lists_a_large_scene_like_the_single_thread_scan() {
    // 35³ = 42 875 records: past two parallel scan chunks.
    let records = grid(35);
    let count = records.len() as u32;
    assert!(records.len() >= 2 * crate::cull_bvh::PARALLEL_SCAN_CHUNK);
    let mut auto = culler(FrameCulling::Auto, &records);
    let mut linear = culler(FrameCulling::Linear, &records);
    for view in views() {
        let expected = brute_force(&records, &view, records.len());
        assert_eq!(listed(&mut auto, &view, count), expected);
        assert_eq!(listed(&mut linear, &view, count), expected);
        let limit = count - 9;
        assert_eq!(
            listed(&mut auto, &view, limit),
            brute_force(&records, &view, limit as usize)
        );
    }
}
