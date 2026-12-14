//! A DAG of clusters whose cuts draw a mesh at a detail that varies over
//! its surface without cracks.
//!
//! [`ClusterDag::build`](crate::cluster_dag::ClusterDag::build) splits the
//! mesh into the meshlets of [`MeshletSet`](crate::meshlets::MeshletSet)
//! (level 0), then repeats one round per level until the clusters stop
//! simplifying:
//!
//! 1. the round's clusters are partitioned into groups of at most
//!    [`GROUP_SIZE`](crate::cluster_dag::GROUP_SIZE) clusters joined by
//!    shared edges (`group.rs`);
//! 2. every vertex shared by two groups is locked, so each group's border
//!    stays exactly where its neighbours' borders are;
//! 3. each group's triangles are simplified to about half with its border
//!    locked (the vendored meshoptimizer port `ornis-meshopt`, error in
//!    object units), and split into new clusters, the next level;
//! 4. a group that does not simplify below
//!    [`STUCK_RATIO`](crate::cluster_dag::STUCK_RATIO) of its triangles
//!    keeps its clusters for the next round, grouped with other neighbours.
//!
//! Every level indexes the source vertices (the simplifier only collapses
//! vertices onto other source vertices), like the levels of `mesh_lod`.
//!
//! Each cluster carries two spheres with errors
//! ([`ClusterLod`](crate::cluster_dag::ClusterLod)): its own, the sphere
//! and error of the group that produced it (for level 0 the cluster's
//! bounding sphere and no error), and its parent's, the sphere and error of
//! the group it was simplified in (an infinite error for the roots). A
//! group's sphere bounds its clusters' own spheres and its error is at
//! least theirs, so the projected error only grows up the DAG. A view draws
//! the clusters whose own error projects below its threshold and whose
//! parent's does not
//! ([`ClusterDag::select`](crate::cluster_dag::ClusterDag::select)): since
//! all clusters of a group share their own sphere and all children of a
//! group share their parent's, the selection is a cut through the DAG, and
//! the locked borders make that cut watertight.

use std::ops::Range;

use crate::meshlets::{Meshlet, MeshletSet, weld};

mod group;
mod reduce;
mod select;

pub use select::DagView;

/// A point or offset in object space.
type Point = [f32; 3];

/// Clusters one group holds at most.
pub const GROUP_SIZE: usize = 8;

/// Rounds of simplification at most, level 0 included.
pub const MAX_DAG_LEVELS: usize = 32;

/// Share of its triangles a group must simplify below; a group above it
/// keeps its clusters for the next round.
pub const STUCK_RATIO: f32 = 0.85;

/// A sphere in object space and the simplification error (object units)
/// of the clusters it bounds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LodSphere {
    /// Centre of the sphere.
    pub center: [f32; 3],
    /// Radius of the sphere.
    pub radius: f32,
    /// Largest distance the simplification moved the surface by;
    /// [`f32::INFINITY`] for the parent of a root.
    pub error: f32,
}

/// The LOD bounds of one cluster (see the module docs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterLod {
    /// The group that produced the cluster.
    pub own: LodSphere,
    /// The group the cluster was simplified in.
    pub parent: LodSphere,
}

impl ClusterLod {
    /// The bounds of a level-0 cluster `meshlet`, a root until a group
    /// simplifies it.
    fn leaf(meshlet: &Meshlet) -> Self {
        let own = LodSphere {
            center: meshlet.center,
            radius: meshlet.radius,
            error: 0.0,
        };
        Self::root(own)
    }

    /// A root with its `own` bounds.
    fn root(own: LodSphere) -> Self {
        let parent = LodSphere {
            error: f32::INFINITY,
            ..own
        };
        Self { own, parent }
    }
}

/// The clusters of every level of one mesh and their LOD bounds.
#[derive(Debug, Clone, Default, PartialEq)]
// qual:api — the DAG of #385; the renderer's upload consumes it in a later step.
pub struct ClusterDag {
    /// The clusters, one [`MeshletSet`] level per round, level 0 first.
    pub clusters: MeshletSet,
    /// The LOD bounds of each cluster of [`Self::clusters`].
    pub lods: Vec<ClusterLod>,
}

impl ClusterDag {
    /// The DAG of the triangle list `indices` over `positions`.
    ///
    /// Deterministic, and never panics on bad input: what
    /// [`MeshletSet::push_level`] cannot split gives an empty DAG.
    // qual:api — public builder; the renderer's upload of #385 consumes it in a later step.
    #[must_use]
    pub fn build(positions: &[[f32; 3]], indices: &[u32]) -> Self {
        let mut dag = Self::default();
        let leaves = dag.clusters.push_meshlets(positions, indices, 0);
        dag.clusters.levels.push(leaves.clone());
        dag.lods = dag.clusters.meshlets.iter().map(ClusterLod::leaf).collect();
        let weld = weld(positions);
        let mut pending: Vec<u32> = leaves.collect();
        for _ in 1..MAX_DAG_LEVELS {
            if pending.len() <= 1 {
                break;
            }
            let Some(next) = dag.round((positions, &weld), &pending) else {
                break;
            };
            pending = next;
        }
        dag
    }

    /// The clusters at level `level`, or [`None`] past the last level.
    // qual:api — public accessor of the levels; the renderer's upload of #385 reads it in a later step.
    #[must_use]
    pub fn level(&self, level: usize) -> Option<Range<u32>> {
        self.clusters.levels.get(level).cloned()
    }

    /// One round over the `pending` clusters (see the module docs): the
    /// next round's clusters, the new level first, then the clusters of the
    /// groups that did not simplify; [`None`] when no group simplified.
    fn round(&mut self, mesh: (&[[f32; 3]], &[u32]), pending: &[u32]) -> Option<Vec<u32>> {
        let (positions, weld) = mesh;
        let groups = group::partition(&self.clusters, weld, pending);
        let locked = group::borders(&self.clusters, weld, &groups);
        let first = self.clusters.meshlets.len() as u32;
        let mut stuck = Vec::new();
        for members in &groups {
            if !self.reduce(positions, &locked, members) {
                stuck.extend_from_slice(members);
            }
        }
        let level = first..self.clusters.meshlets.len() as u32;
        if level.is_empty() {
            return None;
        }
        self.clusters.levels.push(level.clone());
        Some(level.chain(stuck).collect())
    }

    /// Simplifies the group `members` with the `locked` vertices kept in
    /// place and appends its new clusters; whether it simplified.
    fn reduce(&mut self, positions: &[[f32; 3]], locked: &[bool], members: &[u32]) -> bool {
        let indices: Vec<u32> = members
            .iter()
            .flat_map(|&cluster| {
                self.clusters
                    .corners(&self.clusters.meshlets[cluster as usize])
            })
            .flatten()
            .collect();
        let Some((simplified, error)) = reduce::simplify(positions, &indices, locked) else {
            return false;
        };
        let made = self.clusters.push_meshlets(positions, &simplified, 0);
        if made.is_empty() {
            return false;
        }
        let bounds = reduce::merge(
            members
                .iter()
                .map(|&cluster| self.lods[cluster as usize].own),
        );
        let parent = LodSphere {
            error: bounds.error.max(error),
            ..bounds
        };
        for &cluster in members {
            self.lods[cluster as usize].parent = parent;
        }
        self.lods.extend(made.map(|_| ClusterLod::root(parent)));
        true
    }

    /// The clusters `view` draws: a cut through the DAG (see the module
    /// docs), in cluster order. The CPU reference of the GPU selection.
    // qual:api — public CPU reference; the GPU selection of #385 is gated against it in a later step.
    #[must_use]
    pub fn select(&self, view: &DagView) -> Vec<u32> {
        (0..self.lods.len() as u32)
            .filter(|&cluster| view.draws(&self.lods[cluster as usize]))
            .collect()
    }
}

#[cfg(test)]
mod tests;
