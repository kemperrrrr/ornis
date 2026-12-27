//! The DAG's LOD bounds and hierarchy as the GPU reads them
//! (`ornis-gpu-cluster-lod`): one record of [`GPU_LOD_WORDS`] `f32`s per
//! cluster, in cluster order, and the walk's records of the hierarchy
//! ([`GpuBvh`]).

use super::{
    BvhChildren, BvhNode, ClusterDag, ClusterLod, DagSkin, JointMatrix, LodSphere, PosedSphere,
};

/// `f32` words of one cluster's record: the own sphere's centre and
/// radius, the parent sphere's centre and radius, the own error, the
/// parent's error (negative for a root: the GPU test avoids infinities),
/// two words of padding (three `vec4`s).
pub const GPU_LOD_WORDS: usize = 12;

/// The parent error of a root in a GPU record: any negative value means
/// "always shows".
pub const GPU_ROOT_ERROR: f32 = -1.0;

/// `f32` words of one hierarchy node's record: the LOD sphere's centre
/// and radius, the bounds' centre and radius, the LOD error (negative with
/// a root below, like [`GPU_ROOT_ERROR`]), three words of padding (three
/// `vec4`s).
pub const GPU_NODE_WORDS: usize = 12;

/// `u32` words of one node's link at the head of [`GpuBvh::tree`]: its
/// first child and its child count. A node's children are nodes, the
/// first one its index; a leaf's are its members, the first one the word
/// of the tree holding it, and its count carries [`GPU_LEAF_BIT`].
pub const GPU_LINK_WORDS: usize = 2;

/// The bit of a leaf's child count in its link.
pub const GPU_LEAF_BIT: u32 = 1 << 31;

/// Padding words at the end of a cluster's record.
const PADDING: [f32; 2] = [0.0; 2];

/// Padding words at the end of a node's record.
const NODE_PADDING: [f32; 3] = [0.0; 3];

/// The hierarchy of a DAG (`ClusterDag::bvh`) as the GPU walk binds it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuBvh {
    /// One record of [`GPU_NODE_WORDS`] per node, breadth first.
    pub nodes: Vec<f32>,
    /// One link of [`GPU_LINK_WORDS`] per node, then the members of every
    /// leaf, leaf after leaf.
    pub tree: Vec<u32>,
    /// Nodes at each depth, the root's first: a breadth-first walk's
    /// passes and the most entries each can queue per instance.
    pub widths: Vec<u32>,
}

/// An error as a GPU record holds it: infinite ones (a root's parent)
/// become [`GPU_ROOT_ERROR`].
fn gpu_error(error: f32) -> f32 {
    if error.is_finite() {
        error
    } else {
        GPU_ROOT_ERROR
    }
}

impl ClusterLod {
    /// The GPU record of these bounds (see [`GPU_LOD_WORDS`]).
    #[must_use]
    pub fn gpu_record(&self) -> [f32; GPU_LOD_WORDS] {
        let sphere = |sphere: &LodSphere| {
            let [x, y, z] = sphere.center;
            [x, y, z, sphere.radius]
        };
        let words = sphere(&self.own)
            .into_iter()
            .chain(sphere(&self.parent))
            .chain([self.own.error, gpu_error(self.parent.error)])
            .chain(PADDING);
        let mut record = [0.0; GPU_LOD_WORDS];
        record
            .iter_mut()
            .zip(words)
            .for_each(|(slot, word)| *slot = word);
        record
    }
}

impl BvhNode {
    /// The GPU record of this node (see [`GPU_NODE_WORDS`]).
    #[must_use]
    pub fn gpu_record(&self) -> [f32; GPU_NODE_WORDS] {
        let [x, y, z] = self.lod.center;
        let [bx, by, bz] = self.center;
        let words = [x, y, z, self.lod.radius, bx, by, bz, self.radius]
            .into_iter()
            .chain([gpu_error(self.lod.error)])
            .chain(NODE_PADDING);
        let mut record = [0.0; GPU_NODE_WORDS];
        record
            .iter_mut()
            .zip(words)
            .for_each(|(slot, word)| *slot = word);
        record
    }

    /// The GPU link of this node (see [`GPU_LINK_WORDS`]), the members of
    /// the leaves starting at word `members_at` of the tree.
    fn gpu_link(&self, members_at: u32) -> [u32; GPU_LINK_WORDS] {
        match &self.children {
            BvhChildren::Nodes(range) => [range.start, range.end - range.start],
            BvhChildren::Clusters(range) => [
                members_at + range.start,
                (range.end - range.start) | GPU_LEAF_BIT,
            ],
        }
    }
}

impl ClusterDag {
    /// The GPU records of every cluster, in cluster order: what the GPU
    /// selection binds as its LOD records.
    #[must_use]
    pub fn gpu_lods(&self) -> Vec<f32> {
        self.lods.iter().flat_map(ClusterLod::gpu_record).collect()
    }

    /// The hierarchy as the GPU walk binds it under one pose (see
    /// [`GpuBvh`]): the nodes' LOD spheres and bounds refit from the
    /// posed clusters ([`Self::posed_lods`]), the links and widths
    /// unchanged. [`None`] when the pose inputs fail closed (the
    /// conditions of [`Self::posed_lods`]).
    // qual:api — posed walk records; the renderer's posed upload of #385 consumes them.
    #[must_use]
    pub fn posed_gpu_bvh(
        &self,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> Option<GpuBvh> {
        let posed = self.posed_lods(positions, skin, palette)?;
        let spheres: Vec<PosedSphere> = posed
            .iter()
            .map(|lod| PosedSphere {
                center: lod.own.center,
                radius: lod.own.radius,
            })
            .collect();
        let bounds = self.posed_bvh_spheres_from(&spheres)?;
        let lods = super::refit::errors::posed_node_lods(self, &posed);
        let nodes: Vec<f32> = self
            .bvh
            .nodes
            .iter()
            .zip(&lods)
            .zip(&bounds)
            .flat_map(|((_, lod), bound)| {
                let words = [
                    lod.center[0],
                    lod.center[1],
                    lod.center[2],
                    lod.radius,
                    bound.center[0],
                    bound.center[1],
                    bound.center[2],
                    bound.radius,
                    gpu_error(lod.error),
                ]
                .into_iter()
                .chain(NODE_PADDING);
                let mut record = [0.0; GPU_NODE_WORDS];
                record
                    .iter_mut()
                    .zip(words)
                    .for_each(|(slot, word)| *slot = word);
                record
            })
            .collect();
        let bind = self.gpu_bvh();
        Some(GpuBvh {
            nodes,
            tree: bind.tree,
            widths: bind.widths,
        })
    }

    /// The hierarchy as the GPU walk binds it (see [`GpuBvh`]).
    #[must_use]
    pub fn gpu_bvh(&self) -> GpuBvh {
        let nodes = &self.bvh.nodes;
        let members_at = (nodes.len() * GPU_LINK_WORDS) as u32;
        let links = nodes.iter().flat_map(|node| node.gpu_link(members_at));
        GpuBvh {
            nodes: nodes.iter().flat_map(BvhNode::gpu_record).collect(),
            tree: links.chain(self.bvh.clusters.iter().copied()).collect(),
            widths: self.bvh.widths(),
        }
    }
}
