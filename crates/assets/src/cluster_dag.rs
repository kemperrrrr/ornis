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
//!
//! # Open boundaries and several primitives
//!
//! A DAG is built per primitive (one material, one index list), and the
//! primitives of one glTF mesh share their seams as open boundaries. Each
//! DAG picks its cut on its own, so a thinned seam on one side would not
//! match the other side's: the mesh's open boundary is locked on every
//! level by default (`DagOptions::lock_open_boundary`), which keeps seams
//! watertight at the price of boundary vertices that never go; turning it
//! off (crate-internal for now) suits a DAG built over a whole surface.
//! One DAG per mesh with a material per cluster (groups and clusters split
//! by material) is not done here; the GPU layout of #385 decides between
//! the two.
//!
//! # Attributes
//!
//! Hard edges and UV seams are split vertices (the weld only joins
//! positions). The simplifier treats them as seams either way: a seam
//! vertex collapses only along its seam, together with its twin, so no
//! triangle ever spans a seam and both sides keep matching.
//! [`ClusterDag::build`](crate::cluster_dag::ClusterDag::build) otherwise
//! simplifies on positions alone; with
//! [`ClusterDag::build_with_attributes`](crate::cluster_dag::ClusterDag::build_with_attributes)
//! normals, texture coordinates and skinning weights also weigh into
//! which collapses go and into the error, so shading, texture mapping
//! and bend blending inside a smooth region stay close to the source
//! too. Skinning also locks what a pose could tear (see `DagSkin`): the
//! ends of every edge whose dominant joints differ, and split copies at
//! one position whose lanes differ, so no collapse crosses a
//! dominant-joint boundary and no seam twin pair with different lanes
//! merges. That is bind-pose conservatism, not a pose certificate:
//! errors and bounds are still measured on the source positions, and
//! morph targets are not taken.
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
//!
//! # The hierarchy
//!
//! The build also records which groups simplified, and hangs them in a
//! bounding volume hierarchy ([`DagBvh`](crate::cluster_dag::DagBvh)): a
//! view finds its cut by walking down from the root and skipping every
//! subtree whose groups' parent errors cannot show
//! ([`ClusterDag::walk`](crate::cluster_dag::ClusterDag::walk)), instead of
//! testing every cluster.
//!
//! # Posed bounds
//!
//! With skinning lanes and one pose (a palette of joint matrices), the
//! clusters' and hierarchy's posed geometry bounds refit
//! ([`ClusterDag::posed_spheres`](crate::cluster_dag::ClusterDag::posed_spheres),
//! [`ClusterDag::posed_bvh_spheres`](crate::cluster_dag::ClusterDag::posed_bvh_spheres),
//! `refit.rs`): per joint, the bind box of the cluster's influenced
//! vertices, transformed and unioned. The posed LOD errors (and the
//! hierarchy's posed LOD spheres) refit in `refit::errors`, so LOD
//! selection follows the pose ([`ClusterDag::posed_lods`](crate::cluster_dag::ClusterDag::posed_lods)).

use std::ops::Range;

use crate::meshlets::{Meshlet, MeshletSet, weld};

mod bvh;
mod gpu;
mod group;
mod input;
mod provenance;
mod reduce;
mod refit;
mod residency;
mod select;

use bvh::SimplifiedGroup;
pub use bvh::{BVH_WIDTH, BvhChildren, BvhNode, DagBvh, DagWalk};
pub use gpu::{
    GPU_LEAF_BIT, GPU_LINK_WORDS, GPU_LOD_WORDS, GPU_NODE_WORDS, GPU_ROOT_ERROR, GpuBvh,
};
pub(crate) use input::DagOptions;
use input::{ATTRIBUTES, Corner};
pub use input::{DagAttributes, DagSkin};
pub use provenance::{DagProvenance, DagReduction};
pub use refit::{JointMatrix, PosedSphere};
pub use residency::{
    DEMAND_MARGIN, PayloadSource, ResidencyPlan, ResidencyTracker, demand, payload_bytes,
    total_payload_bytes,
};
pub use select::DagView;

/// A point or offset in object space.
type Point = [f32; 3];

/// What every round of one build reads: the source vertices, welded and
/// with their attributes, the vertices locked on every level and the
/// options.
struct Source<'a> {
    /// The source vertices as the simplification sees them.
    corners: &'a [Corner],
    /// The weld of the source positions (see `crate::meshlets`).
    weld: &'a [u32],
    /// Per welded vertex whether it is locked on every level: the open
    /// boundary (when locked), and the skinning locks of
    /// `group::skin_locks`.
    rim: &'a [bool],
    /// Attribute weights of the simplification; [`None`] for a build on
    /// positions alone.
    weights: Option<[f32; ATTRIBUTES]>,
    /// The build's options.
    options: &'a DagOptions,
    indexed_boundaries: bool,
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
///
/// [`Self::lods`] runs parallel to the meshlets of [`Self::clusters`]: the
/// fields are only readable from outside, so that holds by construction.
#[derive(Debug, Clone, Default, PartialEq)]
#[allow(dead_code)] // The DAG of #385 is consumed by the renderer upload on supported targets.
pub struct ClusterDag {
    /// The clusters, one [`MeshletSet`] level per round, level 0 first.
    pub(crate) clusters: MeshletSet,
    /// The LOD bounds of each cluster of [`Self::clusters`].
    pub(crate) lods: Vec<ClusterLod>,
    /// The simplification group that produced each cluster, parallel
    /// to `lods`: `u32::MAX` for level-0 clusters.
    pub(crate) producer: Vec<u32>,
    /// The simplification group that simplified each cluster (its
    /// parent), parallel to `lods`: `u32::MAX` for roots — clusters
    /// no group simplified.
    pub(crate) parent_group: Vec<u32>,
    /// The hierarchy over the groups (see `cluster_dag::bvh`).
    pub(crate) bvh: DagBvh,
}

impl ClusterDag {
    /// The DAG of the triangle list `indices` over `positions`, simplified
    /// on positions alone.
    ///
    /// Deterministic, and never panics on bad input: what
    /// [`MeshletSet::push_level`] cannot split (indices out of range or not
    /// whole triangles, positions that are not finite, no triangle left)
    /// gives an empty DAG.
    // qual:api — public builder; the renderer's upload of #385 consumes it in a later step.
    #[must_use]
    pub fn build(positions: &[[f32; 3]], indices: &[u32]) -> Self {
        let attributes = DagAttributes::default();
        Self::build_with(positions, indices, &attributes, &DagOptions::DEFAULT)
    }

    /// [`Self::build`] that also keeps the `attributes` close to the
    /// source: normals, texture coordinates and skinning weights enter
    /// the simplification with their weights, and so does their deviation
    /// into the errors (scaled by each group's extent, meshoptimizer's
    /// convention); skinning also locks its dominant-joint boundaries
    /// (see the module docs). Bad attributes (another count than
    /// `positions`, values that are not finite or, for skinning, negative
    /// or summing to nothing) give an empty DAG.
    // qual:api — public builder; the renderer's upload of #385 consumes it in a later step.
    #[must_use]
    pub fn build_with_attributes(
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &DagAttributes<'_>,
    ) -> Self {
        Self::build_with(positions, indices, attributes, &DagOptions::DEFAULT)
    }

    /// [`Self::build_with_attributes`] with other `options`.
    pub(crate) fn build_with(
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &DagAttributes<'_>,
        options: &DagOptions,
    ) -> Self {
        Self::build_internal(positions, indices, attributes, options, None, false)
    }

    /// Build an identical DAG while collecting a research-only reduction trace.
    /// The trace checks a combinatorial frontier, not geometric coverage or
    /// seam safety. Normal builds do not allocate this trace.
    #[must_use]
    // qual:api — opt-in diagnostic builder exposed to cross-crate research consumers.
    pub fn build_with_provenance(
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &DagAttributes<'_>,
    ) -> (Self, DagProvenance) {
        let mut trace = DagProvenance::default();
        let dag = Self::build_internal(
            positions,
            indices,
            attributes,
            &DagOptions::DEFAULT,
            Some(&mut trace),
            false,
        );
        (dag, trace)
    }

    /// Experimental indexed-boundary construction for offline research only.
    /// This preserves source indices at accepted group boundaries, not surface
    /// coverage, skinning error, topology, or GPU safety. It does not inspect
    /// joints or weights. The ordinary builders are unchanged.
    #[must_use]
    // qual:api — opt-in cross-crate research builder, not a renderer path.
    pub fn build_with_indexed_boundaries(
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &DagAttributes<'_>,
    ) -> (Self, DagProvenance) {
        let mut trace = DagProvenance::default();
        let dag = Self::build_internal(
            positions,
            indices,
            attributes,
            &DagOptions::DEFAULT,
            Some(&mut trace),
            true,
        );
        (dag, trace)
    }

    fn build_internal(
        positions: &[[f32; 3]],
        indices: &[u32],
        attributes: &DagAttributes<'_>,
        options: &DagOptions,
        mut trace: Option<&mut DagProvenance>,
        indexed_boundaries: bool,
    ) -> Self {
        let mut dag = Self::default();
        // Bad attributes leave no vertex, so no cluster.
        let corners = attributes.corners(positions).unwrap_or_default();
        let leaves = if corners.is_empty() {
            0..0
        } else {
            dag.clusters.push_meshlets(positions, indices, 0)
        };
        dag.clusters.levels.push(leaves.clone());
        dag.lods = dag.clusters.meshlets.iter().map(ClusterLod::leaf).collect();
        dag.producer = vec![u32::MAX; dag.lods.len()];
        dag.parent_group = vec![u32::MAX; dag.lods.len()];
        if let Some(trace) = trace.as_deref_mut() {
            trace.leaves = leaves.clone();
        }
        if leaves.is_empty() {
            return dag;
        }
        // Only valid input gets here: `push_meshlets` checked it.
        let weld = weld(positions);
        let mut rim = group::open_boundary(indices, &weld, options.lock_open_boundary);
        if let Some(skin) = attributes.skin {
            let locks = group::skin_locks(indices, &weld, &skin);
            for (locked, skin_locked) in rim.iter_mut().zip(&locks) {
                *locked |= *skin_locked;
            }
        }
        let source = Source {
            corners: &corners,
            weld: &weld,
            rim: &rim,
            weights: attributes.any().then(|| options.weights()),
            options,
            indexed_boundaries,
        };
        let mut pending: Vec<u32> = leaves.collect();
        let mut simplified = Vec::new();
        for _ in 1..options.max_levels {
            if pending.len() <= 1 {
                break;
            }
            let Some(next) = dag.round(&source, &pending, &mut simplified, trace.as_deref_mut())
            else {
                break;
            };
            pending = next;
        }
        dag.bvh = DagBvh::build(&dag, simplified);
        if let Some(trace) = trace {
            trace.count = dag.clusters.meshlets.len();
        }
        dag
    }

    /// The clusters, one [`MeshletSet`] level per round, level 0 first;
    /// they index the source vertices.
    #[must_use]
    pub fn clusters(&self) -> &MeshletSet {
        &self.clusters
    }

    /// The LOD bounds of each cluster of [`Self::clusters`], in cluster
    /// order.
    // qual:api — public accessor; `ornis-render`'s meshlet culling reference (test-util) reads it.
    #[must_use]
    pub fn lods(&self) -> &[ClusterLod] {
        &self.lods
    }

    /// The clusters at level `level`, or [`None`] past the last level.
    // qual:api — public accessor of the levels; the renderer's upload of #385 reads it in a later step.
    #[must_use]
    pub fn level(&self, level: usize) -> Option<Range<u32>> {
        self.clusters.levels.get(level).cloned()
    }

    /// One round over the `pending` clusters (see the module docs): the
    /// next round's clusters, the new level first, then the clusters of the
    /// groups that did not simplify; [`None`] when no group simplified. The
    /// groups that simplified go to `simplified`.
    fn round(
        &mut self,
        source: &Source<'_>,
        pending: &[u32],
        simplified: &mut Vec<SimplifiedGroup>,
        mut trace: Option<&mut DagProvenance>,
    ) -> Option<Vec<u32>> {
        let size = source.options.group_size;
        let groups = group::partition(&self.clusters, source.weld, pending, size);
        let locked = group::borders(&self.clusters, source.weld, &groups, source.rim);
        let first = self.clusters.meshlets.len() as u32;
        let level = self.clusters.levels.len();
        let mut stuck = Vec::new();
        for members in groups {
            let first_output = self.clusters.meshlets.len() as u32;
            if self.reduce(source, &locked, &members) {
                let outputs = first_output..self.clusters.meshlets.len() as u32;
                if let Ok(group) = u32::try_from(simplified.len()) {
                    let fresh = outputs.len();
                    self.producer.extend(std::iter::repeat_n(u32::MAX, fresh));
                    self.parent_group
                        .extend(std::iter::repeat_n(u32::MAX, fresh));
                    for &member in &members {
                        self.parent_group[member as usize] = group;
                    }
                    for cluster in outputs.clone() {
                        self.producer[cluster as usize] = group;
                    }
                }
                if let Some(trace) = trace.as_deref_mut() {
                    trace.reductions.push(DagReduction {
                        inputs: members.clone(),
                        outputs,
                    });
                }
                simplified.push(SimplifiedGroup { level, members });
            } else {
                stuck.extend(members);
            }
        }
        let level = first..self.clusters.meshlets.len() as u32;
        if level.is_empty() {
            return None;
        }
        self.clusters.levels.push(level.clone());
        Some(level.chain(stuck).collect())
    }

    /// Simplifies the group `members` of `source` with the `locked`
    /// vertices kept in place and appends its new clusters; whether it
    /// simplified below the stuck ratio with a finite error.
    ///
    /// The group is simplified and split over its own vertices only, so a
    /// group costs its size, not the mesh's.
    fn reduce(&mut self, source: &Source<'_>, locked: &[bool], members: &[u32]) -> bool {
        let indices: Vec<u32> = members
            .iter()
            .flat_map(|&cluster| {
                self.clusters
                    .corners(&self.clusters.meshlets[cluster as usize])
            })
            .flatten()
            .collect();
        let mut local = reduce::Local::new((source.corners, locked), &indices);
        let boundary = if source.indexed_boundaries {
            let Some(boundary) = local.lock_indexed_boundary() else {
                return false;
            };
            Some(boundary)
        } else {
            None
        };
        let ratio = source.options.stuck_ratio;
        let Some((simplified, error)) = local.simplify(source.weights.as_ref(), ratio) else {
            return false;
        };
        if boundary.is_some_and(|before| reduce::indexed_boundary(&simplified) != Some(before)) {
            return false;
        }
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
    // qual:api — public CPU reference; `ornis-render`'s cluster LOD parity gate runs against it.
    #[must_use]
    pub fn select(&self, view: &DagView) -> Vec<u32> {
        (0..self.lods.len() as u32)
            .filter(|&cluster| view.draws(&self.lods[cluster as usize]))
            .collect()
    }
}

#[cfg(test)]
mod tests;
