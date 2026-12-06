//! Unit tests for [`super::CullBvh`] and [`super::CullAabb`]: builds,
//! in-place updates, fail-open slots, sync paths, insert rotations, the
//! incremental optimizer, and structural validation (#239, #337 F2).

use glam::{Mat4, Vec3, Vec4};

use crate::camera::Frustum;

use super::bounds::{
    ALL_PLANES_MASK, classify_aabb_planes, same_sphere_bits, sphere_overlaps_query,
};
use super::query::sort_slots;
use super::sync::EDITS_PER_OPTIMIZE;
use super::{CullAabb, CullBvh, CullBvhShape, CullScratch, CullSyncMode, CullUpdateOutcome};

/// 60° perspective frustum from `eye` toward `target` out to `far`.
// qual:test_helper
pub(super) fn perspective_frustum(eye: Vec3, target: Vec3, far: f32) -> Frustum {
    let view = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 16.0 / 9.0, 0.1, far);
    Frustum::from_view_proj(&(proj * view))
}

/// Ascending slots whose sphere passes `frustum` (linear reference).
// qual:test_helper
pub(super) fn linear_frustum_visible(spheres: &[(Vec3, f32)], frustum: &Frustum) -> Vec<u32> {
    (0..spheres.len() as u32)
        .filter(|&slot| {
            let (center, radius) = spheres[slot as usize];
            frustum.sphere_visible(center, radius)
        })
        .collect()
}

/// Asserts the tree validates and answers `frustum` like the linear scan.
fn assert_frustum_parity(
    bvh: &CullBvh,
    spheres: &[(Vec3, f32)],
    frustum: &Frustum,
) -> CullBvhShape {
    let shape = bvh.validate().expect("tree must validate");
    assert_eq!(
        bvh.query_frustum(frustum),
        linear_frustum_visible(spheres, frustum)
    );
    assert!(bvh.matches_spheres(spheres));
    shape
}

/// 80 spheres on a 10×8 grid at `y = 0`.
fn grid80() -> Vec<(Vec3, f32)> {
    (0..80)
        .map(|i| {
            let x = (i % 10) as f32 * 4.0 - 18.0;
            let z = (i / 10) as f32 * -5.0;
            (Vec3::new(x, 0.0, z), 0.9)
        })
        .collect()
}

#[test]
fn aabb_predicates_and_plane_classification_are_conservative() {
    let tight = CullAabb::from_sphere_tight(Vec3::new(1.0, 2.0, 3.0), 1.5);
    let fat = CullAabb::from_sphere_fat(Vec3::new(1.0, 2.0, 3.0), 1.5);
    assert!(fat.contains(&tight) && !tight.contains(&fat));
    assert!(fat.half_area() > tight.half_area());
    let offset = CullAabb::from_sphere_tight(Vec3::NEG_X, 0.5);
    assert!(tight.union(offset).contains(&tight));
    assert!(tight.overlaps_sphere(Vec3::new(3.4, 2.0, 3.0), 1.0));
    assert!(!tight.overlaps_sphere(Vec3::new(10.0, 2.0, 3.0), 1.0));
    assert!(tight.inside_sphere(Vec3::new(1.0, 2.0, 3.0), 4.0));
    assert!(!tight.inside_sphere(Vec3::new(1.0, 2.0, 3.0), 1.0));

    let planes = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 100.0).planes();
    let inside_box = CullAabb::from_sphere_tight(Vec3::ZERO, 0.25);
    let outside_box = CullAabb::from_sphere_tight(Vec3::new(0.0, 0.0, 25.0), 0.5);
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
}

#[test]
fn empty_single_and_coincident_builds_match_linear_reference() {
    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 8.0), Vec3::ZERO, 60.0);
    let mut bvh = CullBvh::new();
    assert!(bvh.is_empty());
    assert_eq!(assert_frustum_parity(&bvh, &[], &frustum).depth, 0);
    bvh.rebuild(&[]);
    assert_eq!(assert_frustum_parity(&bvh, &[], &frustum).indexed, 0);

    let single = [(Vec3::ZERO, 1.0)];
    bvh.rebuild(&single);
    assert_eq!(assert_frustum_parity(&bvh, &single, &frustum).depth, 1);

    // Coincident centroids: the median split must still balance the tree.
    let coincident = vec![(Vec3::new(0.5, -0.25, -2.0), 0.75); 32];
    let shape = assert_frustum_parity(&CullBvh::from_spheres(&coincident), &coincident, &frustum);
    assert_eq!((shape.indexed, shape.depth), (32, 6));

    let epoch = bvh.epoch();
    bvh.clear();
    assert!(bvh.is_empty() && bvh.epoch() > epoch);
}

#[test]
fn upsert_updates_in_place_inside_the_fat_box_and_reinserts_on_escape() {
    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 80.0);
    let mut bvh = CullBvh::new();
    assert_eq!(bvh.upsert(0, Vec3::ZERO, 1.0), CullUpdateOutcome::Inserted);
    assert_eq!(
        bvh.upsert(1, Vec3::new(40.0, 0.0, 0.0), 1.0),
        CullUpdateOutcome::Inserted
    );
    let epoch = bvh.epoch();
    assert_eq!(bvh.upsert(0, Vec3::ZERO, 1.0), CullUpdateOutcome::Unchanged);
    assert!(
        bvh.epoch() > epoch,
        "every mutating call advances the epoch"
    );
    // Margin for r = 1 is 0.25 m: a 0.1 m move stays inside the fat box.
    let nudged = Vec3::new(0.1, -0.05, 0.05);
    assert_eq!(
        bvh.upsert(0, nudged, 1.0),
        CullUpdateOutcome::UpdatedInPlace
    );
    assert_eq!(
        bvh.upsert(0, Vec3::new(30.0, 0.0, 0.0), 1.0),
        CullUpdateOutcome::Reinserted
    );
    assert!(bvh.query_frustum(&frustum).is_empty());

    assert_eq!(
        bvh.upsert(1, Vec3::new(0.0, 0.0, -2.0), 0.8),
        CullUpdateOutcome::Reinserted
    );
    assert!(bvh.remove(0));
    assert!(!bvh.remove(0));
    assert!(!bvh.remove(99));
    assert_eq!(bvh.validate().map(|shape| shape.indexed), Ok(1));
    assert_eq!(bvh.query_frustum(&frustum), vec![1]);
    assert!(bvh.remove(1));
    assert_eq!(bvh.validate().map(|shape| shape.depth), Ok(0));
}

#[test]
fn unindexable_spheres_are_tested_exactly_across_all_transitions() {
    let frustum = perspective_frustum(Vec3::new(0.0, 0.0, 10.0), Vec3::ZERO, 50.0);
    let mut spheres = vec![
        (Vec3::new(100.0, 0.0, 0.0), 1.0),
        (Vec3::NAN, 1.0),
        (Vec3::new(200.0, 0.0, 0.0), -0.5),
        (Vec3::new(f32::MAX, 0.0, 0.0), 1.0),
        (Vec3::ZERO, f32::MAX),
        (Vec3::new(0.0, 0.0, -1.0e30), 1.0e29),
    ];
    let mut bvh = CullBvh::from_spheres(&spheres);
    let shape = assert_frustum_parity(&bvh, &spheres, &frustum);
    assert_eq!((shape.indexed, shape.unindexed), (1, 5));

    assert_eq!(bvh.upsert(1, Vec3::NAN, 1.0), CullUpdateOutcome::Unchanged);
    assert_eq!(
        bvh.upsert(1, Vec3::INFINITY, 2.0),
        CullUpdateOutcome::UpdatedInPlace
    );
    spheres[1] = (Vec3::new(120.0, 0.0, 0.0), 1.0);
    assert_eq!(
        bvh.upsert(1, spheres[1].0, 1.0),
        CullUpdateOutcome::Reinserted
    );
    spheres[0] = (Vec3::new(0.0, f32::NAN, 0.0), 1.0);
    assert_eq!(
        bvh.upsert(0, spheres[0].0, 1.0),
        CullUpdateOutcome::Reinserted
    );
    assert_frustum_parity(&bvh, &spheres, &frustum);

    // Swap-removal from the middle of the unindexed list keeps positions valid.
    assert!(bvh.remove(3));
    spheres[3] = (Vec3::new(500.0, 0.0, 0.0), 1.0);
    bvh.upsert(3, spheres[3].0, 1.0);
    assert_frustum_parity(&bvh, &spheres, &frustum);

    let degenerate = Frustum::from_view_proj(&Mat4::ZERO);
    assert_eq!(bvh.query_frustum(&degenerate), vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn dense_and_dirty_syncs_report_exact_stats() {
    let frustum = perspective_frustum(Vec3::new(0.0, 4.0, 18.0), Vec3::ZERO, 120.0);
    let mut spheres = grid80();
    let mut bvh = CullBvh::new();
    let initial = bvh.sync_spheres(&spheres);
    let initial_counts = (initial.mode, initial.inserted, initial.removed);
    assert_eq!(initial_counts, (CullSyncMode::BulkRebuild, 80, 0));
    assert_eq!(initial.epoch, bvh.epoch());
    assert_frustum_parity(&bvh, &spheres, &frustum);

    for sphere in spheres.iter_mut().take(4) {
        sphere.0.x += 0.05;
    }
    let dense = bvh.sync_spheres(&spheres);
    let dense_counts = (dense.mode, dense.updated_in_place, dense.unchanged);
    assert_eq!(dense_counts, (CullSyncMode::Incremental, 4, 76));
    assert_eq!(dense.skipped, 0);

    spheres[10].0.y += 0.04;
    spheres[20].0.z -= 50.0;
    spheres.push((Vec3::new(0.0, 1.0, -3.0), 0.5));
    spheres.push((Vec3::new(60.0, 0.0, 0.0), 0.5));
    let dirty = bvh.sync_spheres_changed(&spheres, &[10, 20]);
    assert_eq!(dirty.mode, CullSyncMode::Incremental);
    assert_eq!(
        (dirty.inserted, dirty.updated_in_place, dirty.reinserted),
        (2, 1, 1)
    );
    assert_eq!((dirty.unchanged, dirty.skipped), (0, 78));
    assert_frustum_parity(&bvh, &spheres, &frustum);

    spheres.truncate(70);
    let shrunk = bvh.sync_spheres_changed(&spheres, &[75]);
    assert_eq!((shrunk.removed, shrunk.skipped), (12, 70));
    assert_frustum_parity(&bvh, &spheres, &frustum);

    let high_dirty: Vec<u32> = (0..40).collect();
    let bulk = bvh.sync_spheres_changed(&spheres, &high_dirty);
    assert_eq!(
        (bulk.mode, bulk.inserted, bulk.removed),
        (CullSyncMode::BulkRebuild, 70, 70)
    );

    let cleared = bvh.sync_spheres(&[]);
    assert_eq!(
        (cleared.mode, cleared.removed),
        (CullSyncMode::BulkRebuild, 70)
    );
    assert!(bvh.is_empty());
}

/// Deterministic xorshift64* stream of values in `[0, 1)`.
fn unit_stream(mut state: u64) -> impl FnMut() -> f32 {
    move || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        (state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / (1_u64 << 24) as f32
    }
}

/// Random sphere in a 100 × 20 × 100 m box with a 0.3–2.3 m radius.
fn random_sphere(unit: &mut impl FnMut() -> f32) -> (Vec3, f32) {
    let center = Vec3::new(unit() * 100.0 - 50.0, unit() * 20.0, unit() * 100.0 - 50.0);
    (center, 0.3 + 2.0 * unit())
}

#[test]
fn sequential_upserts_rotate_into_a_shallow_tree_without_rebuilds() {
    // Appending along a line is the worst case of greedy SAH insertion:
    // without rotations each new leaf hangs beside the root and the tree
    // degenerates into a 1024-deep list (#337 F2).
    let spheres: Vec<(Vec3, f32)> = (0..1024)
        .map(|i| (Vec3::new(i as f32 * 2.0, 0.0, 0.0), 0.9))
        .collect();
    let mut bvh = CullBvh::new();
    for (slot, &(center, radius)) in spheres.iter().enumerate() {
        assert_eq!(
            bvh.upsert(slot as u32, center, radius),
            CullUpdateOutcome::Inserted
        );
        assert!(bvh.validate().is_ok(), "insert {slot}");
    }
    let frustum = perspective_frustum(
        Vec3::new(600.0, 30.0, 80.0),
        Vec3::new(700.0, 0.0, 0.0),
        400.0,
    );
    let grown = assert_frustum_parity(&bvh, &spheres, &frustum);
    let bulk = CullBvh::from_spheres(&spheres)
        .validate()
        .expect("bulk tree validates");
    assert!(grown.depth <= 2 * bulk.depth, "{grown:?} vs {bulk:?}");
    assert!(
        grown.sah_cost <= 1.25 * bulk.sah_cost,
        "{grown:?} vs {bulk:?}"
    );
}

#[test]
fn long_teleport_churn_keeps_sah_quality_and_pays_the_optimizer_from_edits() {
    let mut unit = unit_stream(0x9E37_79B9_7F4A_7C15);
    let mut spheres: Vec<(Vec3, f32)> = (0..512).map(|_| random_sphere(&mut unit)).collect();
    let mut bvh = CullBvh::from_spheres(&spheres);
    let frustum = perspective_frustum(Vec3::new(0.0, 30.0, 90.0), Vec3::ZERO, 300.0);
    let (mut reinserted, mut optimized) = (0, 0);
    for frame in 0..4000_usize {
        let slot = (unit() * spheres.len() as f32) as usize;
        spheres[slot] = random_sphere(&mut unit);
        let stats = bvh.sync_spheres_changed(&spheres, &[slot as u32]);
        assert_eq!(stats.mode, CullSyncMode::Incremental);
        reinserted += stats.reinserted;
        optimized += stats.optimized;
        if frame % 500 == 499 {
            let shape = assert_frustum_parity(&bvh, &spheres, &frustum);
            let bulk = CullBvh::from_spheres(&spheres)
                .validate()
                .expect("bulk tree validates");
            assert!(
                shape.sah_cost <= 1.25 * bulk.sah_cost,
                "frame {frame}: {shape:?} vs {bulk:?}"
            );
            assert!(
                shape.depth <= 2 * bulk.depth,
                "frame {frame}: {shape:?} vs {bulk:?}"
            );
        }
    }
    // Every reinsertion is two tree edits, each `EDITS_PER_OPTIMIZE` edits
    // bought one round-robin reinsertion, and nothing rebuilt the tree.
    assert!(reinserted > 3900, "{reinserted}");
    assert_eq!(optimized, 2 * reinserted / EDITS_PER_OPTIMIZE);
}

#[test]
fn single_slot_edits_share_the_optimizer_credit_with_the_sync_paths() {
    let frustum = perspective_frustum(Vec3::new(0.0, 4.0, 18.0), Vec3::ZERO, 800.0);
    let mut spheres = grid80();
    let mut bvh = CullBvh::from_spheres(&spheres);
    assert_eq!((bvh.optimize_credit, bvh.optimize_cursor), (0, 0));

    // Three teleports are six edits, short of one optimizer step.
    for sphere in spheres.iter_mut().take(3) {
        sphere.0.x += 300.0;
    }
    for (slot, &(center, radius)) in spheres.iter().enumerate().take(3) {
        assert_eq!(
            bvh.upsert(slot as u32, center, radius),
            CullUpdateOutcome::Reinserted
        );
    }
    assert_eq!(bvh.optimize_credit, 6);

    // A removal and one more teleport reach eight: slot 0 is reinserted
    // and the ninth edit carries over.
    assert!(bvh.remove(79));
    spheres[3].0.x -= 300.0;
    let (center, radius) = spheres[3];
    assert_eq!(bvh.upsert(3, center, radius), CullUpdateOutcome::Reinserted);
    assert_eq!((bvh.optimize_credit, bvh.optimize_cursor), (1, 1));
    assert!(bvh.validate().is_ok());
    assert_eq!(
        bvh.query_frustum(&frustum),
        linear_frustum_visible(&spheres[..79], &frustum)
    );
}

#[test]
fn reused_scratch_and_bitset_ordering_match_sorting() {
    let spheres = grid80();
    let bvh = CullBvh::from_spheres(&spheres);
    let wide = perspective_frustum(
        Vec3::new(0.0, 60.0, 30.0),
        Vec3::new(0.0, 0.0, -15.0),
        200.0,
    );
    let narrow = perspective_frustum(Vec3::new(-18.0, 1.0, 3.0), Vec3::new(-18.0, 0.0, -5.0), 4.0);
    let mut scratch = CullScratch::new();
    let mut outs = vec![vec![99, 98]];
    bvh.query_frustums_into(&[wide.clone(), narrow.clone()], &mut scratch, &mut outs);
    let expected = vec![
        linear_frustum_visible(&spheres, &wide),
        linear_frustum_visible(&spheres, &narrow),
    ];
    assert_eq!(outs, expected);
    assert!(outs[0].len() > outs[1].len());

    let mut words = Vec::new();
    let cases = [
        (vec![9, 3, 70, 64, 0], 80),
        (vec![500, 7], 100_000),
        (vec![], 0),
    ];
    for (input, slot_count) in cases {
        let mut expected = input.clone();
        expected.sort_unstable();
        let mut out = input;
        sort_slots(&mut out, slot_count, &mut words);
        assert_eq!(out, expected);
    }
}
