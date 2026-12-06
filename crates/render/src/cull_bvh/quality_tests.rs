//! Tree-quality tests for #337 F2: insert rotations keep sequential
//! insertions shallow, long teleport churn keeps the SAH cost near a fresh
//! bulk build without any rebuild, and every mutation path pays the
//! incremental optimizer from one edit credit.

use glam::Vec3;

use super::sync::EDITS_PER_OPTIMIZE;
use super::tests::{assert_frustum_parity, grid80, linear_frustum_visible, perspective_frustum};
use super::{CullBvh, CullSyncMode, CullUpdateOutcome};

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
