//! Iterative SAH maintenance and plane-masked / spherical traversal helpers
//! operating on [`super::arena::BvhNode`] slices.

use glam::Vec3;

use crate::camera::Frustum;

use super::arena::{BvhNode, NULL_NODE, NodeKind};
use super::bounds::{ALL_PLANES_MASK, CullAabb, classify_aabb_planes, sphere_overlaps_query};

/// Allocates a node index from `free_nodes` or appends `node` to `nodes`.
pub(super) fn alloc_node_in(
    nodes: &mut Vec<BvhNode>,
    free_nodes: &mut Vec<u32>,
    node: BvhNode,
) -> u32 {
    let run = |pool: &mut Vec<BvhNode>, free: &mut Vec<u32>| {
        if let Some(idx) = free.pop() {
            pool[idx as usize] = node;
            idx
        } else {
            let idx = pool.len() as u32;
            pool.push(node);
            idx
        }
    };
    run(nodes, free_nodes)
}

/// Populates `nodes` and `leaves_out` top-down using iterative median splits.
pub(super) fn build_bulk_nodes(
    nodes: &mut Vec<BvhNode>,
    work_items: &mut [(u32, CullAabb, Vec3)],
    leaves_out: &mut [u32],
) {
    let run = |pool: &mut Vec<BvhNode>,
               items: &mut [(u32, CullAabb, Vec3)],
               out_leaves: &mut [u32]| {
        pool.reserve(items.len() * 2 - 1);
        pool.push(BvhNode {
            aabb: items[0].1,
            parent: NULL_NODE,
            kind: NodeKind::Leaf { slot: 0 },
        });
        let mut stack = vec![(0_u32, 0_usize, items.len())];
        while let Some((node_idx, start, end)) = stack.pop() {
            let count = end - start;
            if count == 1 {
                let (slot, fat_aabb, _) = items[start];
                pool[node_idx as usize].aabb = fat_aabb;
                pool[node_idx as usize].kind = NodeKind::Leaf { slot };
                if let Some(dst) = out_leaves.get_mut(slot as usize) {
                    *dst = node_idx;
                }
                continue;
            }
            let (bounds, axis) = range_bounds_and_split_axis(&items[start..end]);
            let mid_offset = count / 2;
            items[start..end]
                .select_nth_unstable_by(mid_offset, |a, b| a.2[axis].total_cmp(&b.2[axis]));
            let mid = start + mid_offset;
            let placeholder = BvhNode {
                aabb: bounds,
                parent: node_idx,
                kind: NodeKind::Leaf { slot: 0 },
            };
            let left_idx = pool.len() as u32;
            pool.push(placeholder);
            let right_idx = pool.len() as u32;
            pool.push(placeholder);
            pool[node_idx as usize].aabb = bounds;
            pool[node_idx as usize].kind = NodeKind::Internal {
                left: left_idx,
                right: right_idx,
            };
            stack.push((right_idx, mid, end));
            stack.push((left_idx, start, mid));
        }
    };
    run(nodes, work_items, leaves_out);
}

/// Computes the union AABB and longest centroid axis (`0..=2`) for `items`.
#[must_use]
pub(super) fn range_bounds_and_split_axis(items: &[(u32, CullAabb, Vec3)]) -> (CullAabb, usize) {
    let union_boxes = |a: CullAabb, b: CullAabb| a.union(b);
    let mut bounds = items[0].1;
    let mut c_min = items[0].2;
    let mut c_max = items[0].2;
    for &(_, aabb, centroid) in &items[1..] {
        bounds = union_boxes(bounds, aabb);
        c_min = c_min.min(centroid);
        c_max = c_max.max(centroid);
    }
    let span = c_max - c_min;
    let axis = if span.x >= span.y && span.x >= span.z {
        0
    } else if span.y >= span.z {
        1
    } else {
        2
    };
    (bounds, axis)
}

/// Greedy branch-and-bound SAH walk picking the lowest-cost sibling for `fat_aabb`.
#[must_use]
pub(super) fn pick_best_sibling_in(nodes: &[BvhNode], root: u32, fat_aabb: CullAabb) -> u32 {
    let area_and_union = |a: CullAabb| (a.half_area(), a.union(fat_aabb).half_area());
    let child_cost = |node: &BvhNode, inherit_cost: f32| {
        let (own, merged) = area_and_union(node.aabb);
        match node.kind {
            NodeKind::Leaf { .. } => merged + inherit_cost,
            NodeKind::Internal { .. } => (merged - own) + inherit_cost,
        }
    };
    let mut cur = root;
    while let NodeKind::Internal { left, right } = nodes[cur as usize].kind {
        let (cur_area, combined_area) = area_and_union(nodes[cur as usize].aabb);
        let direct_cost = 2.0 * combined_area;
        let inherit_cost = 2.0 * (combined_area - cur_area);
        let left_cost = child_cost(&nodes[left as usize], inherit_cost);
        let right_cost = child_cost(&nodes[right as usize], inherit_cost);
        if direct_cost < left_cost && direct_cost < right_cost {
            break;
        }
            cur = if left_cost <= right_cost {
                left
            } else {
                right
            };
    }
    cur
}

/// Replaces `old_child` with `new_child` inside an internal `parent_idx`.
pub(super) fn replace_child_in(
    nodes: &mut [BvhNode],
    parent_idx: u32,
    old_child: u32,
    new_child: u32,
) {
    if let NodeKind::Internal { left, right } = &mut nodes[parent_idx as usize].kind {
        if *left == old_child {
            *left = new_child;
        } else {
            *right = new_child;
        }
    }
}

/// Walks upward from `start_idx` to the root recomputing union AABBs.
pub(super) fn refit_ancestors_in(nodes: &mut [BvhNode], start_idx: u32) {
    let union_boxes = |a: CullAabb, b: CullAabb| a.union(b);
    let mut walk = start_idx;
    while walk != NULL_NODE {
        let NodeKind::Internal { left, right } = nodes[walk as usize].kind else {
            break;
        };
        let left_aabb = nodes[left as usize].aabb;
        let right_aabb = nodes[right as usize].aabb;
        nodes[walk as usize].aabb = union_boxes(left_aabb, right_aabb);
        walk = nodes[walk as usize].parent;
    }
}

/// Iterative plane-masked frustum walk over `nodes` starting at `root`.
pub(super) fn walk_frustum_nodes(
    nodes: &[BvhNode],
    root: u32,
    frustum: &Frustum,
    spheres: &[(Vec3, f32)],
    out: &mut Vec<u32>,
) {
    if root == NULL_NODE {
        return;
    }
    let walk = |dst: &mut Vec<u32>| {
        let planes = frustum.planes();
        let mut stack = vec![(root, ALL_PLANES_MASK)];
        while let Some((node_idx, mask)) = stack.pop() {
            let node = &nodes[node_idx as usize];
                let next_mask = if mask == 0 {
                    0
                } else {
                    let Some(m) = classify_aabb_planes(&node.aabb, &planes, mask) else {
                        continue;
                    };
                    m
                };
            match node.kind {
                NodeKind::Leaf { slot } => {
                    if next_mask == 0 {
                        dst.push(slot);
                    } else if let Some(&(center, radius)) = spheres.get(slot as usize)
                        && frustum.sphere_visible(center, radius)
                    {
                        dst.push(slot);
                    }
                }
                NodeKind::Internal { left, right } => {
                    stack.push((right, next_mask));
                    stack.push((left, next_mask));
                }
            }
        }
    };
    walk(out);
}

/// Iterative AABB-sphere walk over `nodes` starting at `root`.
pub(super) fn walk_sphere_nodes(
    nodes: &[BvhNode],
    root: u32,
    query: (Vec3, f32),
    spheres: &[(Vec3, f32)],
    out: &mut Vec<u32>,
) {
    if root == NULL_NODE {
        return;
    }
    let (center, radius) = query;
    let walk = |dst: &mut Vec<u32>| {
        let fail_open = !center.is_finite() || !radius.is_finite() || radius < 0.0;
        let mut stack = vec![(root, fail_open)];
        while let Some((node_idx, all_inside)) = stack.pop() {
            let node = &nodes[node_idx as usize];
            let next_inside = if all_inside {
                true
            } else {
                if !node.aabb.overlaps_sphere(center, radius) {
                    continue;
                }
                node.aabb.inside_sphere(center, radius)
            };
            match node.kind {
                NodeKind::Leaf { slot } => {
                    if next_inside {
                        dst.push(slot);
                    } else if let Some(&(sc, sr)) = spheres.get(slot as usize)
                        && sphere_overlaps_query(sc, sr, center, radius)
                    {
                        dst.push(slot);
                    }
                }
                NodeKind::Internal { left, right } => {
                    stack.push((right, next_inside));
                    stack.push((left, next_inside));
                }
            }
        }
    };
    walk(out);
}
