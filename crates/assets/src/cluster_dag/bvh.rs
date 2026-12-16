//! A bounding volume hierarchy over the groups of a cluster DAG (#385): the
//! cut of a view is found by walking down from a root instead of testing
//! every cluster, the way Bevy's meshlet `cull_bvh` and Nanite do.
//!
//! # Leaves
//!
//! A leaf is one group that simplified: its members, the clusters whose
//! parent is the group's sphere. A cluster is drawn only when its parent's
//! error shows, and all members share that parent, so a leaf whose parent
//! error does not show holds nothing the view draws. A root (a cluster no
//! group simplified, its parent error infinite) is a leaf of its own and
//! is never skipped. Every cluster lies in exactly one leaf.
//!
//! # Nodes
//!
//! A node has up to [`BVH_WIDTH`] children: nodes, or the clusters of its
//! group for a leaf. Its LOD sphere ([`BvhNode::lod`]) bounds the parent
//! spheres of every group below with their largest error, so its projected
//! error is at least each of theirs (the eye is no farther from a sphere
//! than from one inside it): when the node's error does not show, no group
//! below shows its parent's, and the walk skips the subtree. Its bounds
//! ([`BvhNode::center`], [`BvhNode::radius`]) hold the bounding spheres of
//! every cluster below, for frustum and occlusion tests.
//!
//! The groups of each level get a tree of their own, built by splitting
//! along the widest spread of their centres into children as full as the
//! depth allows (Bevy's split); the roots of the levels then hang under
//! one top. Errors grow by level, so a level's nodes skip together: a far
//! view leaves the finest levels at their top node.
//!
//! The nodes are stored breadth first from the root at index `0`, the
//! children of a node next to each other, so a GPU walk can take a node's
//! children as one range.

use std::ops::Range;

use super::{ClusterDag, DagView, LodSphere};

mod build;

pub(super) use build::SimplifiedGroup;

/// Children of one node at most.
pub const BVH_WIDTH: usize = 8;

/// One node of a [`DagBvh`] (see the module docs).
#[derive(Debug, Clone, PartialEq)]
pub struct BvhNode {
    /// A sphere bounding the parent sphere of every group below, with the
    /// largest of their errors (infinite with a root below).
    pub lod: LodSphere,
    /// Centre of a sphere bounding every cluster below.
    pub center: [f32; 3],
    /// Radius of that sphere.
    pub radius: f32,
    /// What lies below.
    pub children: BvhChildren,
}

/// What lies below a [`BvhNode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BvhChildren {
    /// Other nodes: a range of [`DagBvh::nodes`].
    Nodes(Range<u32>),
    /// The clusters of a leaf's group: a range of [`DagBvh::clusters`].
    Clusters(Range<u32>),
}

/// The hierarchy over the groups of one DAG (see the module docs); empty
/// for an empty DAG.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DagBvh {
    /// The nodes, breadth first, the root first.
    pub(crate) nodes: Vec<BvhNode>,
    /// The clusters of the leaves, leaf after leaf.
    pub(crate) clusters: Vec<u32>,
}

impl DagBvh {
    /// The nodes, breadth first: the root at index `0`, the children of a
    /// node next to each other.
    // qual:api — public accessor; the GPU walk of #385 uploads the nodes in a later step.
    #[must_use]
    pub fn nodes(&self) -> &[BvhNode] {
        &self.nodes
    }

    /// The clusters of the leaves, leaf after leaf: every cluster of the
    /// DAG exactly once.
    // qual:api — public accessor; the GPU walk of #385 uploads the leaves in a later step.
    #[must_use]
    pub fn clusters(&self) -> &[u32] {
        &self.clusters
    }

    /// Nodes on the longest path from the root to a leaf, both counted:
    /// the passes a breadth-first GPU walk takes; `0` when empty.
    // qual:api — the GPU walk of #385 sizes its passes from it in a later step.
    #[must_use]
    pub fn depth(&self) -> u32 {
        let mut depths = vec![0; self.nodes.len()];
        if let Some(root) = depths.first_mut() {
            *root = 1;
        }
        for (node, index) in self.nodes.iter().zip(0..) {
            if let BvhChildren::Nodes(children) = &node.children {
                let below = depths[index] + 1;
                depths[children.start as usize..children.end as usize].fill(below);
            }
        }
        depths.into_iter().max().unwrap_or(0)
    }
}

/// What a walk of the hierarchy found and what it cost.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DagWalk {
    /// The clusters the view draws, in cluster order: the cut of
    /// [`ClusterDag::select`].
    pub clusters: Vec<u32>,
    /// Nodes whose LOD sphere was tested.
    pub nodes: usize,
    /// Clusters tested, the members of every leaf reached.
    pub tested: usize,
}

impl ClusterDag {
    /// The hierarchy over the DAG's groups (see the module docs of
    /// `cluster_dag::bvh`).
    // qual:api — public accessor; the GPU walk of #385 uploads it in a later step.
    #[must_use]
    pub fn bvh(&self) -> &DagBvh {
        &self.bvh
    }

    /// The cut of `view` found by walking the hierarchy: the clusters of
    /// [`Self::select`], with the cost of the walk. A node is skipped when
    /// its error surely does not show ([`DagView::may_show`]); a leaf
    /// reached tests each member like [`Self::select`].
    // qual:api — public CPU reference; the GPU walk of #385 is held to it in a later step.
    #[must_use]
    pub fn walk(&self, view: &DagView) -> DagWalk {
        let mut walk = DagWalk::default();
        let mut pending: Vec<u32> = self.bvh.nodes.first().map(|_| 0).into_iter().collect();
        let mut walk_node = |index: u32, pending: &mut Vec<u32>| {
            let node = &self.bvh.nodes[index as usize];
            walk.nodes += 1;
            if !view.may_show(&node.lod) {
                return;
            }
            match &node.children {
                BvhChildren::Nodes(range) => pending.extend(range.clone()),
                BvhChildren::Clusters(range) => {
                    let members = &self.bvh.clusters[range.start as usize..range.end as usize];
                    walk.tested += members.len();
                    let drawn = |cluster: &&u32| view.draws(&self.lods[**cluster as usize]);
                    walk.clusters.extend(members.iter().filter(drawn));
                }
            }
        };
        while let Some(index) = pending.pop() {
            walk_node(index, &mut pending);
        }
        walk.clusters.sort_unstable();
        walk
    }
}
