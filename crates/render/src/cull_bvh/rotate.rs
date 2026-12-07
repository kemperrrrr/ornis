//! Local tree rotations on the insert refit walk (Box2D v3 `b2RotateNodes`)
//! and the SAH quality measure of [`super::CullBvh::validate`] (#337 F2).
//!
//! A rotation at an internal node swaps one of its children with a
//! grandchild under the other child whenever that lowers the SAH cost (sum
//! of internal-node half-areas). It is `O(1)`, so repairing the path an
//! insertion touched costs `O(log N)` and keeps sequential or clustered
//! insertions from degenerating into a list, with no full rebuild.

use super::arena::{BvhNode, NodeKind};
use super::bounds::CullAabb;

/// Candidate swap at an internal node: child `moved` trades places with
/// `swapped`, a child of `moved`'s sibling `sibling`, after which `sibling`
/// bounds `moved` and `kept`.
#[derive(Debug, Clone, Copy)]
struct Rotation {
    /// Child of the rotated node that moves one level down.
    moved: u32,
    /// The other child of the rotated node; it keeps its index.
    sibling: u32,
    /// Child of `sibling` that moves one level up.
    swapped: u32,
    /// Child of `sibling` that stays below it.
    kept: u32,
    /// `sibling`'s box after the swap: `moved ∪ kept`.
    sibling_aabb: CullAabb,
    /// SAH cost removed by the swap: `sibling`'s half-area before minus after.
    gain: f32,
}

/// Best swap of `moved` with a child of `sibling`, or `None` when `sibling`
/// is a leaf. Only `sibling`'s box changes, so the gain compares its
/// half-area before and after.
fn best_swap_under(nodes: &[BvhNode], moved: u32, sibling: u32) -> Option<Rotation> {
    let NodeKind::Internal { left, right } = nodes[sibling as usize].kind else {
        return None;
    };
    let base = nodes[sibling as usize].aabb.half_area();
    let moved_aabb = nodes[moved as usize].aabb;
    [(left, right), (right, left)]
        .map(|(swapped, kept)| {
            let sibling_aabb = moved_aabb.union(nodes[kept as usize].aabb);
            Rotation {
                moved,
                sibling,
                swapped,
                kept,
                sibling_aabb,
                gain: base - sibling_aabb.half_area(),
            }
        })
        .into_iter()
        .max_by(|a, b| a.gain.total_cmp(&b.gain))
}

/// Walks upward from `start_idx` like [`super::traverse::refit_ancestors_in`]
/// and applies the best SAH-reducing rotation at every refitted node
/// (Box2D v3 `b2InsertLeaf` stage 3 with `b2RotateNodes`).
///
/// A rotation leaves the rotated node's own box unchanged (same leaves,
/// exact min/max union), so the walk still stops after the first node whose
/// box did not change: no ancestor above it sees a new box, and its
/// rotation choice depends on nothing this edit touched (#335 F9).
pub(super) fn refit_rotating_in(nodes: &mut [BvhNode], start_idx: u32) {
    let mut walk = start_idx;
    while let Some(&BvhNode {
        aabb,
        kind: NodeKind::Internal { left, right },
        parent,
    }) = nodes.get(walk as usize)
    {
        let merged = nodes[left as usize].aabb.union(nodes[right as usize].aabb);
        nodes[walk as usize].aabb = merged;
        let best = [(left, right), (right, left)]
            .into_iter()
            .filter_map(|(moved, sibling)| best_swap_under(nodes, moved, sibling))
            .max_by(|a, b| a.gain.total_cmp(&b.gain));
        if let Some(rotation) = best.filter(|rotation| rotation.gain > 0.0) {
            nodes[walk as usize].kind = NodeKind::Internal {
                left: rotation.swapped,
                right: rotation.sibling,
            };
            nodes[rotation.sibling as usize].kind = NodeKind::Internal {
                left: rotation.moved,
                right: rotation.kept,
            };
            nodes[rotation.sibling as usize].aabb = rotation.sibling_aabb;
            nodes[rotation.moved as usize].parent = rotation.sibling;
            nodes[rotation.swapped as usize].parent = walk;
        }
        if merged == aabb {
            break;
        }
        walk = parent;
    }
}

/// SAH cost of the tree below `root`: the summed half-areas of its internal
/// nodes over the root's half-area (`0` for an empty or single-leaf tree).
/// Lower is better; it measures tree quality independently of edit counts.
#[must_use]
pub(super) fn tree_sah_cost(nodes: &[BvhNode], root: u32) -> f32 {
    let Some(root_node) = nodes.get(root as usize) else {
        return 0.0;
    };
    let root_area = root_node.aabb.half_area().max(f32::MIN_POSITIVE);
    let mut internal_area = 0.0;
    let mut stack = vec![root];
    while let Some(idx) = stack.pop() {
        let node = &nodes[idx as usize];
        if let NodeKind::Internal { left, right } = node.kind {
            internal_area += node.aabb.half_area();
            stack.extend([left, right]);
        }
    }
    internal_area / root_area
}
