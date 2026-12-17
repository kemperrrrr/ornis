//! Host checks of the GPU cluster LOD selection (#385): the dispatch
//! record and the records it reads against the `ornis-gpu-cluster-lod`
//! kernel's layout, and the dispatch arithmetic; the same for the walk.
//! The kernels themselves are pinned by `tests/cluster_lod_parity.rs`.

use std::mem::{offset_of, size_of};

use ornis_assets::cluster_dag::{ClusterLod, GPU_LOD_WORDS, GPU_ROOT_ERROR, LodSphere};
use ornis_gpu_cluster_lod as kernel;
use ornis_gpu_cluster_lod::walk;

use super::{
    CLUSTER_LOD_WORKGROUP, ClusterLodError, ClusterLodParams, DagWalkPlan,
    cluster_lod_check_buffers, cluster_lod_output_bytes, cluster_lod_scale, cluster_lod_workgroups,
    dag_walk_check_buffers, dag_walk_plan, dag_walk_queue_bytes,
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

// The walk reads its pass record by field and the hierarchy's records by
// word: pin them against the kernel and the assets crate.
const _: () = {
    use super::{DISPATCH_BYTES, DagWalkPass, ENTRY_WORDS, QUEUE_REGIONS};
    use ornis_assets::cluster_dag::{GPU_LEAF_BIT, GPU_LINK_WORDS, GPU_NODE_WORDS};
    use walk::{
        DEPTH_FIELD, DISPATCH_WORDS, LEAF_BIT, LINK_WORDS, NODE_WORDS, ROOM_FIELD, ROW_FIELD,
        WALK_CLUSTERS_FIELD, WALK_FIRST_CLUSTER_FIELD, WALK_WORDS,
    };
    assert!(size_of::<DagWalkPass>() == VEC4 + (1 + WALK_WORDS) * WORD + 2 * WORD);
    assert!(size_of::<DagWalkPass>().is_multiple_of(VEC4));
    assert!(offset_of!(DagWalkPass, eye) == kernel::EYE_FIELD * VEC4);
    assert!(offset_of!(DagWalkPass, lod_scale) == field(kernel::LOD_SCALE_FIELD));
    assert!(offset_of!(DagWalkPass, first_cluster) == field(WALK_FIRST_CLUSTER_FIELD));
    assert!(offset_of!(DagWalkPass, clusters) == field(WALK_CLUSTERS_FIELD));
    assert!(offset_of!(DagWalkPass, row) == field(ROW_FIELD));
    assert!(offset_of!(DagWalkPass, room) == field(ROOM_FIELD));
    assert!(offset_of!(DagWalkPass, depth) == field(DEPTH_FIELD));
    assert!(GPU_NODE_WORDS == NODE_WORDS as usize);
    assert!(GPU_LINK_WORDS == LINK_WORDS as usize);
    assert!(GPU_LEAF_BIT == LEAF_BIT);
    assert!(ENTRY_WORDS == walk::ENTRY_WORDS as u64);
    assert!(QUEUE_REGIONS == 2);
    assert!(DISPATCH_BYTES == DISPATCH_WORDS as u64 * WORD as u64);
};

/// A walk of `instances` instances, the mesh of `clusters` clusters.
fn walk_params(clusters: u32, instances: u32) -> ClusterLodParams {
    params(0, clusters, instances)
}

/// A region holds an entry per instance and node of the widest depth, the
/// dispatch rows of a full region fit the device, and the queue its
/// storage binding.
#[test]
fn a_walk_queues_the_widest_depth_within_the_device() {
    let plan = dag_walk_plan(&walk_params(9, 10), &[1, 8, 5], 8, 1 << 20);
    assert_eq!(plan, Ok(DagWalkPlan { room: 80, row: 2 }));
    let empty = dag_walk_plan(&walk_params(0, 10), &[], 8, 1 << 20);
    assert_eq!(empty, Ok(DagWalkPlan { room: 0, row: 1 }));
    // 64 · 8 · 8 entries take exactly 8 rows of 8 workgroups; one more does not fit.
    let full = dag_walk_plan(&walk_params(9, 64 * 8), &[8], 8, 1 << 20);
    assert_eq!(
        full,
        Ok(DagWalkPlan {
            room: 64 * 64,
            row: 8
        })
    );
    let over = dag_walk_plan(&walk_params(9, 64 * 8 + 1), &[8], 8, 1 << 20);
    assert!(matches!(
        over,
        Err(ClusterLodError::TooLarge { limit: 8, .. })
    ));
    // 80 entries per region, two regions of two words of four bytes.
    assert_eq!(dag_walk_queue_bytes(80), 80 * 2 * 2 * 4);
    let tight = dag_walk_plan(&walk_params(9, 10), &[1, 8, 5], 8, 80 * 16 - 1);
    assert_eq!(
        tight,
        Err(ClusterLodError::QueueTooLarge {
            entries: 80,
            bytes: 80 * 16,
            limit: 80 * 16 - 1,
        })
    );
    assert_eq!(dag_walk_queue_bytes(0), WORD as u64);
}

/// The node records and the tree must hold a record and a link per node.
#[test]
fn short_hierarchy_buffers_are_refused() {
    let record = (ornis_assets::cluster_dag::GPU_NODE_WORDS * WORD) as u64;
    let link = (ornis_assets::cluster_dag::GPU_LINK_WORDS * WORD) as u64;
    assert_eq!(dag_walk_check_buffers(3, (3 * record, 3 * link)), Ok(()));
    assert!(matches!(
        dag_walk_check_buffers(3, (3 * record - 1, 3 * link)),
        Err(ClusterLodError::ShortBuffer { buffer: "node", .. })
    ));
    assert!(matches!(
        dag_walk_check_buffers(3, (3 * record, 3 * link - 1)),
        Err(ClusterLodError::ShortBuffer { buffer: "tree", .. })
    ));
}
