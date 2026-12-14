//! A DAG of clusters whose cuts draw a mesh at a detail that varies over
//! its surface without cracks.
//!
//! [`ClusterDag::build`](crate::cluster_dag::ClusterDag::build) splits the
//! mesh into the meshlets of [`MeshletSet`](crate::meshlets::MeshletSet)
//! (level 0), then repeats one round per level until the clusters stop
//! simplifying:
//!
//! 1. the round's clusters are partitioned into groups of at most 8
//!    clusters joined by shared edges (`group.rs`);
//! 2. every vertex shared by two groups is locked, so each group's border
//!    stays exactly where its neighbours' borders are;
//! 3. each group's triangles are simplified to about half with its border
//!    locked (the vendored meshoptimizer port `ornis-meshopt`, error in
//!    object units), and split into new clusters, the next level;
//! 4. a group that keeps more than 85 % of its triangles is *stuck*: its
//!    clusters go on to the next round, where they are grouped with that
//!    round's new clusters, so one group can hold clusters of several
//!    levels.
//!
//! Every level indexes the source vertices (the simplifier only collapses
//! vertices onto other source vertices), like the levels of `mesh_lod`.
//! A mesh's own open boundary is not locked: the simplifier keeps it on
//! the boundary but may thin it out.
//!
//! # Errors and the cut
//!
//! Each cluster carries two spheres with errors
//! ([`ClusterLod`](crate::cluster_dag::ClusterLod)): its own, the sphere
//! and error of the group that produced it (for level 0 the cluster's
//! bounding sphere and no error), and its parent's, the sphere and error of
//! the group it was simplified in (an infinite error for the roots, the
//! clusters no group simplified). A group's sphere bounds the own spheres
//! of its members, and its error is the largest of their errors **plus**
//! the error of its own simplification: every level simplifies the one
//! below, not the source, so the deviations of a chain add up (as in
//! meshoptimizer's Nanite demo and Bevy's meshlet builder). The simplifier's
//! error is measured at the vertices, so it estimates rather than bounds
//! the distance to the source surface: the tests hold the measured
//! distance within twice the error on a 3 k-triangle sphere, while the
//! first levels of a 1 M-triangle sphere reach about 2.6 times it, falling
//! towards 1 and below up the DAG as the sum takes over.
//!
//! A view draws the clusters whose own error projects within its threshold
//! and whose parent's does not
//! ([`ClusterDag::select`](crate::cluster_dag::ClusterDag::select)). The
//! members of a group need not share their own sphere (a stuck cluster
//! joins a group of newer ones), but all of them share their parent's, and
//! that is the own sphere of every cluster the group produced. Follow any
//! point of the surface from its level-0 cluster up through the groups to a
//! root: each step's parent is the next step's own, a parent's sphere holds
//! its children's and its error is at least theirs, so the projected error
//! only grows along the chain, from `0` to infinity. Exactly one cluster of
//! every chain is drawn, so the selection is a cut through the DAG, and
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
const GROUP_SIZE: usize = 8;

/// Rounds of simplification at most, level 0 included.
const MAX_DAG_LEVELS: usize = 32;

/// Share of its triangles a group must simplify below; a group above it
/// keeps its clusters for the next round.
const STUCK_RATIO: f32 = 0.85;

/// The knobs of [`ClusterDag::build_with`]; [`DagOptions::DEFAULT`] is what
/// [`ClusterDag::build`] uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DagOptions {
    /// Clusters one group holds at most.
    pub(crate) group_size: usize,
    /// Rounds of simplification at most, level 0 included.
    pub(crate) max_levels: usize,
    /// Share of its triangles a group must simplify below; a group above
    /// it keeps its clusters for the next round.
    pub(crate) stuck_ratio: f32,
}

impl DagOptions {
    /// The options of [`ClusterDag::build`].
    pub(crate) const DEFAULT: Self = Self {
        group_size: GROUP_SIZE,
        max_levels: MAX_DAG_LEVELS,
        stuck_ratio: STUCK_RATIO,
    };
}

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
        Self::build_with(positions, indices, &DagOptions::DEFAULT)
    }

    /// [`Self::build`] with other `options`.
    pub(crate) fn build_with(
        positions: &[[f32; 3]],
        indices: &[u32],
        options: &DagOptions,
    ) -> Self {
        let mut dag = Self::default();
        let leaves = dag.clusters.push_meshlets(positions, indices, 0);
        dag.clusters.levels.push(leaves.clone());
        dag.lods = dag.clusters.meshlets.iter().map(ClusterLod::leaf).collect();
        let weld = weld(positions);
        let mut pending: Vec<u32> = leaves.collect();
        for _ in 1..options.max_levels {
            if pending.len() <= 1 {
                break;
            }
            let Some(next) = dag.round((positions, &weld), &pending, options) else {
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
    fn round(
        &mut self,
        mesh: (&[[f32; 3]], &[u32]),
        pending: &[u32],
        options: &DagOptions,
    ) -> Option<Vec<u32>> {
        let (positions, weld) = mesh;
        let groups = group::partition(&self.clusters, weld, pending, options.group_size);
        let locked = group::borders(&self.clusters, weld, &groups);
        let first = self.clusters.meshlets.len() as u32;
        let mut stuck = Vec::new();
        for members in &groups {
            if !self.reduce((positions, &locked), members, options.stuck_ratio) {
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

    /// Simplifies the group `members` of `mesh` (positions and locked
    /// vertices) with the locked vertices kept in place and appends its new
    /// clusters; whether it simplified below `stuck_ratio`.
    ///
    /// The group is simplified and split over its own vertices only, so a
    /// group costs its size, not the mesh's.
    fn reduce(&mut self, mesh: (&[[f32; 3]], &[bool]), members: &[u32], stuck_ratio: f32) -> bool {
        let indices: Vec<u32> = members
            .iter()
            .flat_map(|&cluster| {
                self.clusters
                    .corners(&self.clusters.meshlets[cluster as usize])
            })
            .flatten()
            .collect();
        let local = reduce::Local::new(mesh, &indices);
        let Some((simplified, error)) = local.simplify(stuck_ratio) else {
            return false;
        };
        let first_vertex = self.clusters.vertices.len();
        let made = self
            .clusters
            .push_meshlets(&local.positions, &simplified, 0);
        if made.is_empty() {
            return false;
        }
        local.globalize(&mut self.clusters.vertices[first_vertex..]);
        let bounds = reduce::merge(
            members
                .iter()
                .map(|&cluster| self.lods[cluster as usize].own),
        );
        let parent = LodSphere {
            error: bounds.error + error,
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
