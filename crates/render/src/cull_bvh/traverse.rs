//! Iterative SAH maintenance and plane-masked / spherical traversal helpers
//! operating on [`super::arena::BvhNode`] slices.

use glam::Vec3;

use crate::camera::Frustum;

use super::arena::{BvhNode, NULL_NODE, NodeKind};
use super::bounds::{ALL_PLANES_MASK, CullAabb, classify_aabb_planes, sphere_overlaps_query};

/// One bulk-build input: `(slot, fat_aabb, centroid)`.
pub(super) type BuildItem = (u32, CullAabb, Vec3);

/// Traversal stack entry: `(node, state)` where `state` is the remaining
/// plane mask for frustum walks or `1` = "subtree fully inside" for sphere walks.
pub(super) type WalkEntry = (u32, u8);

/// Allocates a node index from `free_nodes` or appends `node` to `nodes`.
pub(super) fn alloc_node_in(
    nodes: &mut Vec<BvhNode>,
    free_nodes: &mut Vec<u32>,
    node: BvhNode,
) -> u32 {
    if let Some(idx) = free_nodes.pop() {
        nodes[idx as usize] = node;
        return idx;
    }
    nodes.push(node);
    (nodes.len() - 1) as u32
}

/// Populates `nodes` (cleared by the caller) and `leaves_out` top-down using
/// iterative median splits; an empty `items` slice leaves `nodes` empty.
pub(super) fn build_bulk_nodes(
    nodes: &mut Vec<BvhNode>,
    items: &mut [BuildItem],
    leaves_out: &mut [u32],
) {
    let Some(&(_, first_aabb, _)) = items.first() else {
        return;
    };
    nodes.reserve(items.len() * 2 - 1);
    nodes.push(BvhNode::leaf(first_aabb, NULL_NODE, 0));
    let mut stack = vec![(0_u32, 0_usize, items.len())];
    while let Some((node_idx, start, end)) = stack.pop() {
        let range = &mut items[start..end];
        if let [(slot, fat_aabb, _)] = *range {
            let parent = nodes[node_idx as usize].parent;
            nodes[node_idx as usize] = BvhNode::leaf(fat_aabb, parent, slot);
            if let Some(dst) = leaves_out.get_mut(slot as usize) {
                *dst = node_idx;
            }
            continue;
        }
        let (bounds, axis) = range_bounds_and_split_axis(range);
        let mid_offset = range.len() / 2;
        range.select_nth_unstable_by(mid_offset, |a, b| a.2[axis].total_cmp(&b.2[axis]));
        let left = nodes.len() as u32;
        let placeholder = BvhNode::leaf(bounds, node_idx, 0);
        nodes.extend([placeholder, placeholder]);
        nodes[node_idx as usize].aabb = bounds;
        nodes[node_idx as usize].kind = NodeKind::Internal {
            left,
            right: left + 1,
        };
        stack.extend([
            (left + 1, start + mid_offset, end),
            (left, start, start + mid_offset),
        ]);
    }
}

/// Computes the union AABB and longest centroid axis (`0..=2`) for a
/// non-empty `items` range.
#[must_use]
pub(super) fn range_bounds_and_split_axis(items: &[BuildItem]) -> (CullAabb, usize) {
    let (_, mut bounds, mut c_min) = items[0];
    let mut c_max = c_min;
    for &(_, aabb, centroid) in &items[1..] {
        bounds = bounds.union(aabb);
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

/// SAH cost of hanging `fat_aabb` below `node` with `inherit_cost` already
/// paid by the ancestors.
#[must_use]
fn sibling_cost(node: &BvhNode, fat_aabb: CullAabb, inherit_cost: f32) -> f32 {
    let merged = node.aabb.union(fat_aabb).half_area();
    match node.kind {
        NodeKind::Leaf { .. } => merged + inherit_cost,
        NodeKind::Internal { .. } => merged - node.aabb.half_area() + inherit_cost,
    }
}

/// Greedy branch-and-bound SAH walk picking the lowest-cost sibling for `fat_aabb`.
#[must_use]
pub(super) fn pick_best_sibling_in(nodes: &[BvhNode], root: u32, fat_aabb: CullAabb) -> u32 {
    let mut cur = root;
    while let NodeKind::Internal { left, right } = nodes[cur as usize].kind {
        let cur_aabb = nodes[cur as usize].aabb;
        // Box2D v2.4 `b2DynamicTree::InsertLeaf` costs, with half-area in
        // place of its 2-D perimeter in every term (one unit throughout):
        // `direct_cost` creates a parent for `cur` and the new leaf, and
        // `inherit_cost` is the minimum cost of descending further. The
        // factor 2 is Box2D's weighting, not a unit conversion.
        let combined_area = cur_aabb.union(fat_aabb).half_area();
        let direct_cost = 2.0 * combined_area;
        let inherit_cost = 2.0 * (combined_area - cur_aabb.half_area());
        let left_cost = sibling_cost(&nodes[left as usize], fat_aabb, inherit_cost);
        let right_cost = sibling_cost(&nodes[right as usize], fat_aabb, inherit_cost);
        if direct_cost < left_cost && direct_cost < right_cost {
            break;
        }
        cur = if left_cost <= right_cost { left } else { right };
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

/// Walks upward from `start_idx` recomputing union AABBs, stopping at the
/// first unchanged box: every internal box is exactly the union of its
/// children (min/max is exact), so nothing above it can change either.
pub(super) fn refit_ancestors_in(nodes: &mut [BvhNode], start_idx: u32) {
    let mut walk = start_idx;
    while let Some(&BvhNode {
        aabb,
        kind: NodeKind::Internal { left, right },
        parent,
    }) = nodes.get(walk as usize)
    {
        let merged = nodes[left as usize].aabb.union(nodes[right as usize].aabb);
        if merged == aabb {
            break;
        }
        nodes[walk as usize].aabb = merged;
        walk = parent;
    }
}

/// Iterative plane-masked frustum walk over `nodes` starting at `root`,
/// appending visible slots (DFS order) to `out` and reusing `stack`.
pub(super) fn walk_frustum_nodes(
    nodes: &[BvhNode],
    root: u32,
    frustum: &Frustum,
    spheres: &[(Vec3, f32)],
    (stack, out): (&mut Vec<WalkEntry>, &mut Vec<u32>),
) {
    let planes = frustum.planes();
    stack.clear();
    if root != NULL_NODE {
        stack.push((root, ALL_PLANES_MASK));
    }
    while let Some((node_idx, mask)) = stack.pop() {
        let node = &nodes[node_idx as usize];
        let Some(next_mask) = (if mask == 0 {
            Some(0)
        } else {
            classify_aabb_planes(&node.aabb, &planes, mask)
        }) else {
            continue;
        };
        match node.kind {
            NodeKind::Leaf { slot } => {
                let (center, radius) = spheres[slot as usize];
                if next_mask == 0 || frustum.sphere_visible(center, radius) {
                    out.push(slot);
                }
            }
            NodeKind::Internal { left, right } => {
                stack.extend([(right, next_mask), (left, next_mask)]);
            }
        }
    }
}

/// Iterative AABB-sphere walk over `nodes` starting at `root`, appending
/// overlapping slots (DFS order) to `out` and reusing `stack`.
pub(super) fn walk_sphere_nodes(
    nodes: &[BvhNode],
    root: u32,
    (center, radius): (Vec3, f32),
    spheres: &[(Vec3, f32)],
    (stack, out): (&mut Vec<WalkEntry>, &mut Vec<u32>),
) {
    let query_valid = center.is_finite() && radius.is_finite() && radius >= 0.0;
    stack.clear();
    if root != NULL_NODE {
        stack.push((root, u8::from(!query_valid)));
    }
    while let Some((node_idx, inside)) = stack.pop() {
        let node = &nodes[node_idx as usize];
        if inside == 0 && !node.aabb.overlaps_sphere(center, radius) {
            continue;
        }
        let next_inside = u8::from(inside == 1 || node.aabb.inside_sphere(center, radius));
        match node.kind {
            NodeKind::Leaf { slot } => {
                let (sc, sr) = spheres[slot as usize];
                if next_inside == 1 || sphere_overlaps_query(sc, sr, center, radius) {
                    out.push(slot);
                }
            }
            NodeKind::Internal { left, right } => {
                stack.extend([(right, next_inside), (left, next_inside)]);
            }
        }
    }
}

/// Maximum leaf depth below `root` (`0` for an empty tree, `1` for a single leaf).
#[must_use]
pub(super) fn tree_depth(nodes: &[BvhNode], root: u32) -> usize {
    let mut depth = 0;
    let mut stack = Vec::new();
    if root != NULL_NODE {
        stack.push((root, 1_usize));
    }
    while let Some((idx, level)) = stack.pop() {
        depth = depth.max(level);
        if let NodeKind::Internal { left, right } = nodes[idx as usize].kind {
            stack.extend([(left, level + 1), (right, level + 1)]);
        }
    }
    depth
}
