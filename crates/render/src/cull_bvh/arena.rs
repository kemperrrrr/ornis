//! Iterative binary fat-AABB bounding volume hierarchy (`BvhArena`) backing
//! [`super::CullBvh`].

use glam::Vec3;

use crate::camera::Frustum;

use super::bounds::CullAabb;
use super::traverse::{
    alloc_node_in, build_bulk_nodes, pick_best_sibling_in, refit_ancestors_in, replace_child_in,
    walk_frustum_nodes, walk_sphere_nodes,
};

/// Sentinel node index representing "no node" (`u32::MAX`).
pub(crate) const NULL_NODE: u32 = u32::MAX;

/// Payload distinguishing internal split nodes from slot-owning leaves.
#[derive(Debug, Clone, Copy)]
pub(super) enum NodeKind {
    /// Leaf node storing an external instance/caster slot index.
    Leaf { slot: u32 },
    /// Internal binary node storing left and right child indices in `nodes`.
    Internal { left: u32, right: u32 },
}

/// Single node inside [`BvhArena`].
#[derive(Debug, Clone, Copy)]
pub(super) struct BvhNode {
    /// Conservative world-space AABB enclosing this node's entire subtree.
    pub(super) aabb: CullAabb,
    /// Parent node index, or [`NULL_NODE`] for the root.
    pub(super) parent: u32,
    /// Leaf slot or child indices.
    pub(super) kind: NodeKind,
}

impl BvhNode {
    /// Leaf node owning `slot` under `parent` with bounds `aabb`.
    #[must_use]
    pub(super) const fn leaf(aabb: CullAabb, parent: u32, slot: u32) -> Self {
        Self {
            aabb,
            parent,
            kind: NodeKind::Leaf { slot },
        }
    }
}

/// Iterative dynamic + bulk-built AABB tree over `u32` slot indices.
#[derive(Debug, Clone)]
pub(crate) struct BvhArena {
    /// Arena of active and recycled tree nodes.
    nodes: Vec<BvhNode>,
    /// Recycled node indices pushed by `remove_leaf`.
    free_nodes: Vec<u32>,
    /// Root node index, or [`NULL_NODE`] when `leaf_count == 0`.
    root: u32,
    /// Number of active leaves currently linked into the tree.
    pub(crate) leaf_count: usize,
}

impl Default for BvhArena {
    fn default() -> Self {
        Self::new()
    }
}

impl BvhArena {
    /// Creates an empty BVH node arena with no allocated storage.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free_nodes: Vec::new(),
            root: NULL_NODE,
            leaf_count: 0,
        }
    }

    /// Resets the arena to empty while retaining backing `Vec` capacity.
    pub(crate) fn clear(&mut self) {
        self.nodes.clear();
        self.free_nodes.clear();
        self.root = NULL_NODE;
        self.leaf_count = 0;
    }

    /// Returns `true` when `leaf_idx` is a valid node whose fat AABB still
    /// encloses `tight_aabb`, allowing an `O(1)` in-place sphere update.
    #[must_use]
    pub(crate) fn leaf_contains(&self, leaf_idx: u32, tight_aabb: &CullAabb) -> bool {
        self.nodes
            .get(leaf_idx as usize)
            .is_some_and(|node| node.aabb.contains(tight_aabb))
    }

    /// Rebuilds the entire tree top-down in `O(N log N)` using median splits
    /// along each range's longest centroid axis.
    pub(crate) fn rebuild_bulk(
        &mut self,
        items: &mut [(u32, CullAabb, Vec3)],
        slot_leaves: &mut [u32],
    ) {
        let count_all = items.len();
        self.leaf_count = count_all;
        let reset_vecs = |nodes: &mut Vec<BvhNode>, free: &mut Vec<u32>| {
            nodes.clear();
            free.clear();
        };
        reset_vecs(&mut self.nodes, &mut self.free_nodes);
        if count_all == 0 {
            self.root = NULL_NODE;
            return;
        }
        self.root = 0;
        let run_build =
            |nodes: &mut Vec<BvhNode>, work: &mut [(u32, CullAabb, Vec3)], leaves: &mut [u32]| {
                build_bulk_nodes(nodes, work, leaves);
            };
        run_build(&mut self.nodes, items, slot_leaves);
    }

    /// Inserts a single `(slot, fat_aabb)` leaf in `O(log N)` using a greedy
    /// surface-area heuristic (SAH) descent and refits ancestor bounds.
    pub(crate) fn insert_leaf(&mut self, slot: u32, fat_aabb: CullAabb) -> u32 {
        self.leaf_count += 1;
        let alloc = |nodes: &mut Vec<BvhNode>, free: &mut Vec<u32>, node: BvhNode| {
            alloc_node_in(nodes, free, node)
        };
        let alloc_leaf = |nodes: &mut Vec<BvhNode>, free: &mut Vec<u32>| {
            alloc_node_in(nodes, free, BvhNode::leaf(fat_aabb, NULL_NODE, slot))
        };
        let leaf_idx = alloc_leaf(&mut self.nodes, &mut self.free_nodes);
        if self.root == NULL_NODE {
            self.root = leaf_idx;
            return leaf_idx;
        }
        let pick = |nodes: &[BvhNode], root: u32| pick_best_sibling_in(nodes, root, fat_aabb);
        let sibling_idx = pick(&self.nodes, self.root);
        let old_parent = self.nodes[sibling_idx as usize].parent;
        let union_boxes = |a: CullAabb, b: CullAabb| a.union(b);
        let combined = union_boxes(self.nodes[sibling_idx as usize].aabb, fat_aabb);
        let new_parent_idx = alloc(
            &mut self.nodes,
            &mut self.free_nodes,
            BvhNode {
                aabb: combined,
                parent: old_parent,
                kind: NodeKind::Internal {
                    left: sibling_idx,
                    right: leaf_idx,
                },
            },
        );
        self.nodes[sibling_idx as usize].parent = new_parent_idx;
        self.nodes[leaf_idx as usize].parent = new_parent_idx;

        if old_parent == NULL_NODE {
            self.root = new_parent_idx;
        } else {
            let link_and_refit = |nodes: &mut [BvhNode]| {
                replace_child_in(nodes, old_parent, sibling_idx, new_parent_idx);
                refit_ancestors_in(nodes, old_parent);
            };
            link_and_refit(&mut self.nodes);
        }
        leaf_idx
    }

    /// Removes `leaf_idx` in `O(log N)` by promoting its sibling into its
    /// parent's slot and refitting ancestor AABBs up to the root.
    pub(crate) fn remove_leaf(&mut self, leaf_idx: u32) {
        self.leaf_count = self.leaf_count.saturating_sub(1);
        if leaf_idx == self.root {
            let reset_vecs = |nodes: &mut Vec<BvhNode>, free: &mut Vec<u32>| {
                nodes.clear();
                free.clear();
            };
            reset_vecs(&mut self.nodes, &mut self.free_nodes);
            self.root = NULL_NODE;
            return;
        }
        let parent_idx = self.nodes[leaf_idx as usize].parent;
        let NodeKind::Internal { left, right } = self.nodes[parent_idx as usize].kind else {
            return;
        };
        let sibling_idx = if left == leaf_idx { right } else { left };
        let grandparent_idx = self.nodes[parent_idx as usize].parent;

        if grandparent_idx == NULL_NODE {
            self.root = sibling_idx;
            self.nodes[sibling_idx as usize].parent = NULL_NODE;
        } else {
            self.nodes[sibling_idx as usize].parent = grandparent_idx;
            let link_and_refit = |nodes: &mut [BvhNode]| {
                replace_child_in(nodes, grandparent_idx, parent_idx, sibling_idx);
                refit_ancestors_in(nodes, grandparent_idx);
            };
            link_and_refit(&mut self.nodes);
        }

        let recycle = |free: &mut Vec<u32>| {
            free.push(leaf_idx);
            free.push(parent_idx);
        };
        recycle(&mut self.free_nodes);
    }

    /// Appends every bounded slot visible in `frustum` to `out` using plane masking.
    pub(crate) fn query_frustum(
        &self,
        frustum: &Frustum,
        spheres: &[(Vec3, f32)],
        out: &mut Vec<u32>,
    ) {
        walk_frustum_nodes(&self.nodes, self.root, frustum, spheres, out);
    }

    /// Appends every bounded slot overlapping `(center, radius)` to `out`.
    pub(crate) fn query_sphere(
        &self,
        center: Vec3,
        radius: f32,
        spheres: &[(Vec3, f32)],
        out: &mut Vec<u32>,
    ) {
        walk_sphere_nodes(&self.nodes, self.root, (center, radius), spheres, out);
    }
}
