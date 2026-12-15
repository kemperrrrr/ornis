//! Host checks of the GPU cluster LOD selection (#385): the dispatch
//! record and the records it reads against the `ornis-gpu-cluster-lod`
//! kernel's layout, and the dispatch arithmetic. The kernel itself is
//! pinned by `tests/cluster_lod_parity.rs`.

use std::mem::{offset_of, size_of};

use ornis_assets::cluster_dag::{ClusterLod, GPU_LOD_WORDS, GPU_ROOT_ERROR, LodSphere};
use ornis_gpu_cluster_lod as kernel;

use super::{
    CLUSTER_LOD_WORKGROUP, ClusterLodError, ClusterLodParams, cluster_lod_check_buffers,
    cluster_lod_output_bytes, cluster_lod_scale, cluster_lod_workgroups,
};
use crate::PerObjectGpu;

/// Bytes of one `u32` field.
const WORD: usize = size_of::<u32>();
/// Bytes of one `vec4` field.
const VEC4: usize = size_of::<[f32; 4]>();

/// Byte offset of the kernel's field `index` (after the eye `vec4`).
const fn field(index: usize) -> usize {
    VEC4 + (index - kernel::LOD_SCALE_FIELD) * WORD
}

// The kernel reads the host records by word index: pin every layout it
// relies on at compile time.
const _: () = {
    assert!(size_of::<PerObjectGpu>() == kernel::RECORD_WORDS as usize * WORD);
    assert!(offset_of!(PerObjectGpu, model) == 0);
    assert!(GPU_LOD_WORDS == kernel::LOD_WORDS as usize);
    assert!(GPU_ROOT_ERROR < 0.0);
    assert!(CLUSTER_LOD_WORKGROUP == kernel::WORKGROUP);
    assert!(size_of::<ClusterLodParams>() == VEC4 + (1 + kernel::PARAMS_WORDS) * WORD);
    assert!(size_of::<ClusterLodParams>().is_multiple_of(16));
    assert!(offset_of!(ClusterLodParams, eye) == kernel::EYE_FIELD * VEC4);
    assert!(offset_of!(ClusterLodParams, lod_scale) == field(kernel::LOD_SCALE_FIELD));
    assert!(offset_of!(ClusterLodParams, first_cluster) == field(kernel::FIRST_CLUSTER_FIELD));
    assert!(offset_of!(ClusterLodParams, clusters) == field(kernel::CLUSTERS_FIELD));
    assert!(offset_of!(ClusterLodParams, instances) == field(kernel::INSTANCES_FIELD));
};

/// A selection of `clusters` × `instances` from cluster `first`.
fn params(first: u32, clusters: u32, instances: u32) -> ClusterLodParams {
    ClusterLodParams {
        eye: [0.0; 4],
        lod_scale: 1.0,
        first_cluster: first,
        clusters,
        instances,
    }
}

/// A sphere around `center` of `radius` with `error`.
fn sphere(center: [f32; 3], radius: f32, error: f32) -> LodSphere {
    LodSphere {
        center,
        radius,
        error,
    }
}

/// The record layout of the assets crate matches the kernel's word by
/// word: a root's record read at the kernel's words gives its bounds.
#[test]
fn the_kernel_reads_the_assets_record_words() {
    let own = sphere([1.0, 2.0, 3.0], 4.0, 0.5);
    let parent = sphere([5.0, 6.0, 7.0], 8.0, f32::INFINITY);
    let words = ClusterLod { own, parent }.gpu_record();
    let at = |word: u32| words[word as usize];
    let lane = |word: u32| [at(word), at(word + 1), at(word + 2)];
    assert_eq!(lane(kernel::OWN_CENTER_WORD), own.center);
    assert_eq!(at(kernel::OWN_RADIUS_WORD), own.radius);
    assert_eq!(lane(kernel::PARENT_CENTER_WORD), parent.center);
    assert_eq!(at(kernel::PARENT_RADIUS_WORD), parent.radius);
    assert_eq!(at(kernel::OWN_ERROR_WORD), own.error);
    assert_eq!(at(kernel::PARENT_ERROR_WORD), GPU_ROOT_ERROR);
}

/// A 90° view 1000 pixels tall covers 500 pixels per unit at distance
/// one; a 2-pixel threshold halves that.
#[test]
fn the_lod_scale_is_pixels_per_unit_over_the_threshold() {
    let scale = cluster_lod_scale(1000.0, std::f32::consts::FRAC_PI_2, 2.0);
    assert!((scale - 250.0).abs() < 1e-3, "{scale}");
}

/// Clusters round up to whole workgroups along `x`, instances take one
/// row each along `y`, and either past the device's limit is refused.
#[test]
fn the_dispatch_covers_every_pair_within_the_limit() {
    assert_eq!(cluster_lod_workgroups(&params(0, 65, 3), 8), Ok((2, 3)));
    assert_eq!(cluster_lod_workgroups(&params(0, 0, 0), 8), Ok((0, 0)));
    let too_many = cluster_lod_workgroups(&params(0, 64 * 9, 1), 8);
    assert!(matches!(
        too_many,
        Err(ClusterLodError::TooLarge { limit: 8, .. })
    ));
    let too_tall = cluster_lod_workgroups(&params(0, 1, 9), 8);
    assert!(matches!(
        too_tall,
        Err(ClusterLodError::TooLarge { instances: 9, .. })
    ));
}

/// The bound buffers must hold every instance's record and the mesh's
/// LOD records from its first cluster on.
#[test]
fn short_buffers_are_refused() {
    let record = size_of::<PerObjectGpu>() as u64;
    let lod = (GPU_LOD_WORDS * size_of::<f32>()) as u64;
    let selection = params(2, 3, 4);
    assert_eq!(
        cluster_lod_check_buffers(&selection, (4 * record, 5 * lod)),
        Ok(())
    );
    assert_eq!(
        cluster_lod_check_buffers(&selection, (4 * record - 1, 5 * lod)),
        Err(ClusterLodError::ShortBuffer {
            buffer: "PerObject",
            bytes: 4 * record - 1,
            needed: 4 * record,
        })
    );
    assert_eq!(
        cluster_lod_check_buffers(&selection, (4 * record, 4 * lod)),
        Err(ClusterLodError::ShortBuffer {
            buffer: "LOD",
            bytes: 4 * lod,
            needed: 5 * lod,
        })
    );
}

/// One word per pair, never an empty buffer.
#[test]
fn the_output_holds_a_word_per_pair() {
    assert_eq!(cluster_lod_output_bytes(&params(0, 3, 4)), 12 * WORD as u64);
    assert_eq!(cluster_lod_output_bytes(&params(0, 0, 4)), WORD as u64);
}
