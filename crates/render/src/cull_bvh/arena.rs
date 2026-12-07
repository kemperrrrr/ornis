//! Iterative binary fat-AABB bounding volume hierarchy (`BvhArena`) backing
//! [`super::CullBvh`].

use glam::Vec3;

use crate::camera::Frustum;

use super::CullBvhError;
use super::bounds::CullAabb;
use super::rotate::{refit_rotating_in, tree_sah_cost};
use super::traverse::{
    BuildItem, WalkEntry, alloc_node_in, build_bulk_nodes, pick_best_sibling_in,
    refit_ancestors_in, replace_child_in, tree_depth, walk_frustum_nodes, walk_sphere_nodes,
};

/// Sentinel node index representing "no node" (`u32::MAX`).
pub(crate) const NULL_NODE: u32 = u32::MAX;

/// `parent` value of a node on the free list, so a stale index can never
/// pass for a linked leaf (see [`BvhArena::remove_leaf`]).
const FREE_NODE: u32 = u32::MAX - 1;

// Every node index stays below `2 * MAX_SLOTS`, clear of both sentinels.
const _: () = assert!(2 * (super::CullBvh::MAX_SLOTS as u64) < FREE_NODE as u64);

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
    /// along each range's longest centroid axis; `slot_leaves[slot]` receives
    /// each slot's leaf index.
    pub(crate) fn rebuild_bulk(&mut self, items: &mut [BuildItem], slot_leaves: &mut [u32]) {
        self.clear();
        build_bulk_nodes(&mut self.nodes, items, slot_leaves);
        self.leaf_count = items.len();
        self.root = if items.is_empty() { NULL_NODE } else { 0 };
    }

    /// Inserts a single `(slot, fat_aabb)` leaf in `O(log N)` using a greedy
    /// surface-area heuristic (SAH) descent, then refits and rotates the
    /// ancestors (see [`refit_rotating_in`]).
    pub(crate) fn insert_leaf(&mut self, slot: u32, fat_aabb: CullAabb) -> u32 {
        let leaf = BvhNode::leaf(fat_aabb, NULL_NODE, slot);
        let leaf_idx = alloc_node_in(&mut self.nodes, &mut self.free_nodes, leaf);
        self.leaf_count += 1;
        if self.root == NULL_NODE {
            self.root = leaf_idx;
            return leaf_idx;
        }
        let sibling_idx = pick_best_sibling_in(&self.nodes, self.root, fat_aabb);
        let sibling = self.nodes[sibling_idx as usize];
        // The new parent starts with the box its position already had, so
        // the refit walk below stops exactly where the boxes stop changing.
        let parent = BvhNode {
            aabb: sibling.aabb,
            parent: sibling.parent,
            kind: NodeKind::Internal {
                left: sibling_idx,
                right: leaf_idx,
            },
        };
        let parent_idx = alloc_node_in(&mut self.nodes, &mut self.free_nodes, parent);
        self.nodes[sibling_idx as usize].parent = parent_idx;
        self.nodes[leaf_idx as usize].parent = parent_idx;
        self.link_to_parent(sibling.parent, sibling_idx, parent_idx);
        refit_rotating_in(&mut self.nodes, parent_idx);
        leaf_idx
    }

    /// Removes `leaf_idx` in `O(log N)` by promoting its sibling into its
    /// parent's place and refitting ancestor AABBs up to the root.
    ///
    /// Returns `false` (and changes nothing, including `leaf_count`) when
    /// `leaf_idx` is not a linked leaf.
    pub(crate) fn remove_leaf(&mut self, leaf_idx: u32) -> bool {
        let Some(parent_idx) = self.linked_leaf_parent(leaf_idx) else {
            return false;
        };
        if leaf_idx == self.root {
            self.clear();
            return true;
        }
        let Some(&BvhNode {
            kind: NodeKind::Internal { left, right },
            parent: grandparent_idx,
            ..
        }) = self.nodes.get(parent_idx as usize)
        else {
            return false;
        };
        let sibling_idx = if left == leaf_idx { right } else { left };
        self.nodes[sibling_idx as usize].parent = grandparent_idx;
        self.link_to_parent(grandparent_idx, parent_idx, sibling_idx);
        refit_ancestors_in(&mut self.nodes, grandparent_idx);
        self.release_pair(leaf_idx, parent_idx);
        self.leaf_count -= 1;
        true
    }

    /// Parent of `leaf_idx` when it is a leaf that is not on the free list.
    fn linked_leaf_parent(&self, leaf_idx: u32) -> Option<u32> {
        match self.nodes.get(leaf_idx as usize) {
            Some(&BvhNode {
                kind: NodeKind::Leaf { .. },
                parent,
                ..
            }) if parent != FREE_NODE => Some(parent),
            _ => None,
        }
    }

    /// Marks a removed leaf and its old parent as freed and recycles both.
    fn release_pair(&mut self, leaf_idx: u32, parent_idx: u32) {
        self.nodes[leaf_idx as usize].parent = FREE_NODE;
        self.nodes[parent_idx as usize].parent = FREE_NODE;
        self.free_nodes.extend([leaf_idx, parent_idx]);
    }

    /// Whether every node is either reachable (`reachable` of them) or on
    /// the free list exactly once, and every free entry carries [`FREE_NODE`].
    fn free_list_consistent(&self, reachable: usize) -> bool {
        let marked = self.free_nodes.iter().all(|&idx| {
            self.nodes
                .get(idx as usize)
                .is_some_and(|node| node.parent == FREE_NODE)
        });
        marked && reachable + self.free_nodes.len() == self.nodes.len()
    }

    /// Hangs `new_child` where `old_child` was below `parent_idx`, or makes
    /// it the root; the caller refits the ancestors.
    fn link_to_parent(&mut self, parent_idx: u32, old_child: u32, new_child: u32) {
        if parent_idx == NULL_NODE {
            self.root = new_child;
            return;
        }
        replace_child_in(&mut self.nodes, parent_idx, old_child, new_child);
    }

    /// Appends every indexed slot visible in `frustum` to `out` (DFS order).
    pub(crate) fn query_frustum(
        &self,
        frustum: &Frustum,
        spheres: &[(Vec3, f32)],
        buffers: (&mut Vec<WalkEntry>, &mut Vec<u32>),
    ) {
        walk_frustum_nodes(&self.nodes, self.root, frustum, spheres, buffers);
    }

    /// Appends every indexed slot overlapping `query` to `out` (DFS order).
    pub(crate) fn query_sphere(
        &self,
        query: (Vec3, f32),
        spheres: &[(Vec3, f32)],
        buffers: (&mut Vec<WalkEntry>, &mut Vec<u32>),
    ) {
        walk_sphere_nodes(&self.nodes, self.root, query, spheres, buffers);
    }

    /// Maximum leaf depth of the current tree (`0` when empty).
    #[must_use]
    pub(crate) fn depth(&self) -> usize {
        tree_depth(&self.nodes, self.root)
    }

    /// SAH cost of the current tree (see [`tree_sah_cost`]).
    #[must_use]
    pub(crate) fn sah_cost(&self) -> f32 {
        tree_sah_cost(&self.nodes, self.root)
    }

    /// Slot owned by leaf `leaf_idx`, or `None` when it is not a leaf.
    #[must_use]
    pub(crate) fn leaf_slot(&self, leaf_idx: u32) -> Option<u32> {
        match self.nodes.get(leaf_idx as usize)?.kind {
            NodeKind::Leaf { slot } => Some(slot),
            NodeKind::Internal { .. } => None,
        }
    }

    /// Checks parent links, exact child unions (the invariant that lets
    /// refits stop early), the leaf count, and that every unreachable node
    /// sits on the free list, walking every node reachable from the root.
    pub(crate) fn validate(&self) -> Result<(), CullBvhError> {
        let (mut leaves, mut reachable) = (0, 0);
        let mut stack = Vec::new();
        if self.root != NULL_NODE {
            stack.push((self.root, NULL_NODE));
        }
        while let Some((idx, expected_parent)) = stack.pop() {
            let node = self.nodes.get(idx as usize).ok_or(CullBvhError::Tree)?;
            reachable += 1;
            if node.parent != expected_parent {
                return Err(CullBvhError::Tree);
            }
            let NodeKind::Internal { left, right } = node.kind else {
                leaves += 1;
                continue;
            };
            let [first, second] = [left, right].map(|child| self.nodes.get(child as usize));
            let merged = first.zip(second).map(|(l, r)| l.aabb.union(r.aabb));
            if merged != Some(node.aabb) {
                return Err(CullBvhError::Tree);
            }
            stack.extend([(left, idx), (right, idx)]);
        }
        if leaves == self.leaf_count && self.free_list_consistent(reachable) {
            Ok(())
        } else {
            Err(CullBvhError::Tree)
        }
    }
}

#[cfg(test)]
impl BvhArena {
    /// Test hook: moves the root's box far away from every leaf, a
    /// structural fault no sphere sync repairs (#337 review R3).
    pub(crate) fn corrupt_root_for_test(&mut self) {
        if let Some(node) = self.nodes.get_mut(self.root as usize) {
            node.aabb = CullAabb::from_sphere_tight(Vec3::splat(1.0e6), 1.0);
        }
    }
}
