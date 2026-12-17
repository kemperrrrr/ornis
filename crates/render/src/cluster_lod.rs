//! The LOD cut through a cluster DAG on the GPU (#385): which clusters of
//! an `ornis_assets::cluster_dag::ClusterDag` each instance draws for one
//! view, one invocation per pair of a cluster and an instance.
//!
//! The kernel is `ornis-gpu-cluster-lod` (`cs_main_cluster_lod`), built by
//! `cargo xtask build-shaders` into `cluster_lod/select_generated.wgsl`.
//! It reads the DAG's GPU records
//! ([`ClusterDag::gpu_lods`](ornis_assets::cluster_dag::ClusterDag::gpu_lods))
//! and the instances' [`PerObjectGpu`](crate::PerObjectGpu) records, and
//! writes one word per pair: `1` when the pair is drawn. The CPU reference
//! is `ClusterDag::select` with the eye in the instance's object space;
//! `tests/cluster_lod_parity.rs` gates the kernel against it.
//!
//! The meshlet culling runs the same verdict
//! (`ornis_gpu_cluster_lod::lod::selected`) inside its pair test over a
//! DAG's geometry (`MeshletGeometry::of_cluster_dag`), so stage 2 draws
//! the cut through its lists without this pass's dense map; this pass
//! stays the standalone selection. The CPU selection stays the fallback.
//!
//! [`ClusterDagWalk`](crate::cluster_lod::ClusterDagWalk) finds the same
//! cut by walking the DAG's hierarchy
//! ([`ClusterDag::gpu_bvh`](ornis_assets::cluster_dag::ClusterDag::gpu_bvh))
//! from the root down, one pass per depth (`ornis_gpu_cluster_lod::walk`,
//! built into `cluster_lod/walk_generated.wgsl` and
//! `cluster_lod/walk_args_generated.wgsl`): only the clusters of groups
//! whose parent error may show are tested. It writes the same dense map;
//! the CPU reference is `ClusterDag::walk`.

mod gpu;
mod walk;

pub use gpu::ClusterLodSelect;
pub use walk::{ClusterDagWalk, DagWalkInput, DagWalkOutput};

/// Invocations of one workgroup along the clusters (the kernel's
/// `WORKGROUP`).
pub const CLUSTER_LOD_WORKGROUP: u32 = 64;

/// Bytes of one `PerObject` record the kernel reads.
const RECORD_BYTES: u64 = std::mem::size_of::<crate::PerObjectGpu>() as u64;

/// Bytes of one cluster's GPU LOD record.
const LOD_BYTES: u64 =
    (ornis_assets::cluster_dag::GPU_LOD_WORDS * std::mem::size_of::<f32>()) as u64;

/// Bytes of one output word.
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;

/// Bytes of one hierarchy node's GPU record.
const NODE_BYTES: u64 =
    (ornis_assets::cluster_dag::GPU_NODE_WORDS * std::mem::size_of::<f32>()) as u64;

/// Bytes of one hierarchy node's GPU link.
const LINK_BYTES: u64 =
    (ornis_assets::cluster_dag::GPU_LINK_WORDS * std::mem::size_of::<u32>()) as u64;

/// Words of one walk queue entry (the kernel's `ENTRY_WORDS`): the
/// instance, then the node.
const ENTRY_WORDS: u64 = 2;

/// Regions of the walk queue: one pass reads one, writes the other.
const QUEUE_REGIONS: u64 = 2;

/// Bytes of one `dispatch_workgroups_indirect` record (the kernel's
/// `DISPATCH_WORDS` words).
const DISPATCH_BYTES: u64 = 3 * WORD_BYTES;

/// The dispatch record of one selection, laid out like the kernel's
/// `ClusterLodParams`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ClusterLodParams {
    /// World-space eye (`w` unused).
    pub eye: [f32; 4],
    /// Pixels one world unit covers at distance one over the largest error
    /// a drawn cluster may show in pixels (see [`cluster_lod_scale`]).
    pub lod_scale: f32,
    /// The first cluster's record in the LOD records: the mesh's offset
    /// when several DAGs share one buffer.
    pub first_cluster: u32,
    /// Clusters of the mesh.
    pub clusters: u32,
    /// Instances: instance `i` is the `i`-th `PerObject` record.
    pub instances: u32,
}

/// The pass record of one walk pass, laid out like the kernel's
/// `DagWalkParams` (`48` bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct DagWalkPass {
    /// World-space eye (`w` unused).
    pub(crate) eye: [f32; 4],
    /// As [`ClusterLodParams::lod_scale`].
    pub(crate) lod_scale: f32,
    /// As [`ClusterLodParams::first_cluster`].
    pub(crate) first_cluster: u32,
    /// As [`ClusterLodParams::clusters`]: the length of an output row.
    pub(crate) clusters: u32,
    /// Workgroups per row of the walk dispatch.
    pub(crate) row: u32,
    /// Entries one queue region holds.
    pub(crate) room: u32,
    /// The pass: the depth of its nodes, its count's word, its dispatch
    /// record.
    pub(crate) depth: u32,
    /// Up to a `vec4`.
    pub(crate) padding: [u32; 2],
}

/// The queue and dispatch shape of one walk: the same for every pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DagWalkPlan {
    /// Entries one queue region holds: an entry per instance and node of
    /// the widest depth.
    pub room: u32,
    /// Workgroups per row of a walk dispatch.
    pub row: u32,
}

/// The plan of a walk of `params` over a hierarchy of `widths` nodes per
/// depth, on a device of `limit` workgroups per dimension whose storage
/// bindings hold at most `max_bytes`.
///
/// # Errors
///
/// [`ClusterLodError::QueueTooLarge`] when the queue exceeds `max_bytes`
/// (or `u32` entries), [`ClusterLodError::TooLarge`] when a full region's
/// dispatch exceeds `limit` rows.
pub fn dag_walk_plan(
    params: &ClusterLodParams,
    widths: &[u32],
    limit: u32,
    max_bytes: u64,
) -> Result<DagWalkPlan, ClusterLodError> {
    let widest = widths.iter().copied().max().unwrap_or(0);
    let entries = u64::from(params.instances) * u64::from(widest);
    let bytes = dag_walk_queue_bytes(entries);
    let room = u32::try_from(entries).ok().filter(|_| bytes <= max_bytes);
    let room = room.ok_or(ClusterLodError::QueueTooLarge {
        entries,
        bytes,
        limit: max_bytes,
    })?;
    let groups = room.div_ceil(CLUSTER_LOD_WORKGROUP);
    let row = groups.clamp(1, limit.max(1));
    if groups.div_ceil(row) > limit {
        return Err(ClusterLodError::TooLarge {
            clusters: params.clusters,
            instances: params.instances,
            limit,
        });
    }
    Ok(DagWalkPlan { room, row })
}

/// Bytes of a walk queue whose regions hold `room` entries each (at least
/// one word: a buffer is never empty).
#[must_use]
pub fn dag_walk_queue_bytes(room: u64) -> u64 {
    (room * ENTRY_WORDS * QUEUE_REGIONS).max(1) * WORD_BYTES
}

/// Checks that the walk's node records and tree (sizes in bytes) hold a
/// record and a link for each of `nodes` nodes.
///
/// # Errors
///
/// [`ClusterLodError::ShortBuffer`] naming the first short buffer.
pub fn dag_walk_check_buffers(
    nodes: u64,
    (records, tree): (u64, u64),
) -> Result<(), ClusterLodError> {
    require("node", records, nodes * NODE_BYTES)?;
    require("tree", tree, nodes * LINK_BYTES)
}

/// The [`ClusterLodParams::lod_scale`] of a perspective view `height`
/// pixels tall with a vertical field of view of `fov_y` radians, drawing
/// clusters whose error stays within `threshold` pixels: the
/// `DagView::pixels_per_unit` of the CPU reference over its `threshold`.
/// The meshlet culling's `meshlet_lod_scale` is the same formula
/// (`lod_scale_of`) with the `y` scale read off the view-projection.
// qual:api — the LOD scale from the field of view; the cluster LOD gates and `meshlet_lod_scale`'s test check against it.
#[must_use]
pub fn cluster_lod_scale(height: f32, fov_y: f32, threshold: f32) -> f32 {
    lod_scale_of(1.0 / (fov_y / 2.0).tan(), height, threshold)
}

/// The one LOD-scale formula: a projection of `y` scale `y_scale`
/// (`1 / tan(fov_y / 2)` of a perspective one) over a target `height`
/// pixels tall covers `y_scale · height / 2` pixels per world unit at
/// distance one, over the `threshold` in pixels.
pub(crate) fn lod_scale_of(y_scale: f32, height: f32, threshold: f32) -> f32 {
    y_scale * height / 2.0 / threshold
}

/// Why a selection was not recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ClusterLodError {
    /// The dispatch would exceed the device's workgroups per dimension
    /// (`x` over the clusters, `y` over the instances).
    #[error("{clusters} clusters × {instances} instances exceed {limit} workgroups per dimension")]
    TooLarge {
        /// Clusters of the selection.
        clusters: u32,
        /// Instances of the selection.
        instances: u32,
        /// The device's limit.
        limit: u32,
    },
    /// A walk's queue would exceed the device's storage binding size (or
    /// `u32` entries per region).
    #[error("a walk queue of {entries} entries per region takes {bytes} bytes, past {limit}")]
    QueueTooLarge {
        /// Entries per region: instances × the widest depth's nodes.
        entries: u64,
        /// Bytes of the queue.
        bytes: u64,
        /// The device's storage binding size.
        limit: u64,
    },
    /// A bound buffer is shorter than the selection reads.
    #[error("the {buffer} buffer holds {bytes} bytes, the selection reads {needed}")]
    ShortBuffer {
        /// Which buffer.
        buffer: &'static str,
        /// Its size.
        bytes: u64,
        /// The bytes the selection reads.
        needed: u64,
    },
}

/// The workgroups of the selection `params` on a device of `limit`
/// workgroups per dimension: `x` over the clusters, `y` over the instances.
///
/// # Errors
///
/// [`ClusterLodError::TooLarge`] when either exceeds `limit`.
pub fn cluster_lod_workgroups(
    params: &ClusterLodParams,
    limit: u32,
) -> Result<(u32, u32), ClusterLodError> {
    let groups = params.clusters.div_ceil(CLUSTER_LOD_WORKGROUP);
    if groups > limit || params.instances > limit {
        return Err(ClusterLodError::TooLarge {
            clusters: params.clusters,
            instances: params.instances,
            limit,
        });
    }
    Ok((groups, params.instances))
}

/// Checks that `objects` and `lods` (sizes in bytes) hold what `params`
/// reads.
///
/// # Errors
///
/// [`ClusterLodError::ShortBuffer`] naming the first short buffer.
pub fn cluster_lod_check_buffers(
    params: &ClusterLodParams,
    (objects, lods): (u64, u64),
) -> Result<(), ClusterLodError> {
    let records = u64::from(params.instances) * RECORD_BYTES;
    require("PerObject", objects, records)?;
    let clusters = u64::from(params.first_cluster) + u64::from(params.clusters);
    require("LOD", lods, clusters * LOD_BYTES)
}

/// [`ClusterLodError::ShortBuffer`] when the `buffer` of `bytes` holds
/// fewer than `needed`.
fn require(buffer: &'static str, bytes: u64, needed: u64) -> Result<(), ClusterLodError> {
    if bytes < needed {
        return Err(ClusterLodError::ShortBuffer {
            buffer,
            bytes,
            needed,
        });
    }
    Ok(())
}

/// Bytes of the output of `params`: one word per pair, at least one word
/// (a buffer is never empty).
#[must_use]
pub fn cluster_lod_output_bytes(params: &ClusterLodParams) -> u64 {
    let pairs = u64::from(params.clusters) * u64::from(params.instances);
    pairs.max(1) * WORD_BYTES
}

#[cfg(test)]
mod tests;
