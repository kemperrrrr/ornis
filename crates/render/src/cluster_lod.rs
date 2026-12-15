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

mod gpu;

pub use gpu::ClusterLodSelect;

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
