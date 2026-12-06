//! Contract tests from the PR #335 review: the slot-index bound, stale leaf
//! indices after removal, and allocation reuse in batch queries.

use glam::{Mat4, Vec3};

use crate::camera::Frustum;

use super::CullBvh;
use super::arena::BvhArena;
use super::bounds::CullAabb;
use super::query::CullScratch;
use super::tests::linear_frustum_visible;

/// Unit box whose minimum corner sits at `(x, 0, 0)`.
fn unit_box(x: f32) -> CullAabb {
    CullAabb {
        min: Vec3::new(x, 0.0, 0.0),
        max: Vec3::new(x + 1.0, 1.0, 1.0),
    }
}

/// Clip box `|x| <= half_width`, unit `y`, around a row of spheres on `x`.
fn slab(half_width: f32) -> Frustum {
    Frustum::from_view_proj(&Mat4::from_scale(Vec3::new(1.0 / half_width, 1.0, 1.0)))
}

#[test]
#[should_panic(expected = "out of range (MAX_SLOTS")]
fn upsert_rejects_a_slot_at_max_slots_before_allocating() {
    let mut bvh = CullBvh::new();
    let _ = bvh.upsert(CullBvh::MAX_SLOTS, Vec3::ZERO, 1.0);
}

#[test]
#[should_panic(expected = "slot count")]
fn dense_sync_rejects_more_than_max_slots_before_allocating() {
    let mut bvh = CullBvh::new();
    let too_many = CullBvh::MAX_SLOTS as usize + 1;
    let _ = bvh.sync_dense_with(too_many, |_| (Vec3::ZERO, 1.0));
}

#[test]
fn a_removed_leaf_index_is_rejected_and_the_free_list_validates() {
    let mut arena = BvhArena::new();
    let leaves: Vec<u32> = (0..4_u32)
        .map(|slot| arena.insert_leaf(slot, unit_box(slot as f32 * 3.0)))
        .collect();
    assert_eq!(arena.validate(), Ok(()));
    assert!(arena.remove_leaf(leaves[1]));
    assert_eq!(arena.validate(), Ok(()));

    // The freed node still holds its old leaf payload: it must not pass
    // for a linked leaf, or a second removal would corrupt the tree.
    assert!(!arena.remove_leaf(leaves[1]));
    assert_eq!(arena.leaf_count, 3);
    assert_eq!(arena.validate(), Ok(()));

    // Recycled nodes come back as properly linked leaves.
    let again = arena.insert_leaf(9, unit_box(-5.0));
    assert_eq!(arena.leaf_slot(again), Some(9));
    assert_eq!(arena.leaf_count, 4);
    assert_eq!(arena.validate(), Ok(()));
}

#[test]
fn batch_queries_park_and_reuse_inner_vectors_when_the_batch_shrinks() {
    let spheres: Vec<(Vec3, f32)> = (0..64)
        .map(|i| (Vec3::new(i as f32, 0.0, 0.5), 0.25))
        .collect();
    let bvh = CullBvh::from_spheres(&spheres);
    let frustums = [slab(4.0), slab(12.0), slab(30.0)];
    let mut scratch = CullScratch::new();
    let mut outs = Vec::new();

    bvh.query_frustums_into(&frustums, &mut scratch, &mut outs);
    assert_eq!(outs.len(), frustums.len());
    for (frustum, out) in frustums.iter().zip(&outs) {
        assert!(!out.is_empty());
        assert_eq!(out, &linear_frustum_visible(&spheres, frustum));
    }

    // Shrinking keeps the contract `outs.len() == frustums.len()` and
    // parks the two surplus vectors with their capacity.
    bvh.query_frustums_into(&frustums[..1], &mut scratch, &mut outs);
    assert_eq!(outs.len(), 1);
    assert_eq!(scratch.spare.len(), 2);
    assert!(scratch.spare.iter().all(|parked| parked.capacity() > 0));

    // Regrowing draws them back instead of allocating fresh vectors.
    bvh.query_frustums_into(&frustums, &mut scratch, &mut outs);
    assert!(scratch.spare.is_empty());
    for (frustum, out) in frustums.iter().zip(&outs) {
        assert_eq!(out, &linear_frustum_visible(&spheres, frustum));
    }
}
