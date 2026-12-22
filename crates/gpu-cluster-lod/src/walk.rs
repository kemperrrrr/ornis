//! The walk of a cluster DAG's hierarchy (#385): the LOD cut of every
//! instance found from the root of `ClusterDag::bvh` down, instead of one
//! invocation per pair of a cluster and an instance — the way Bevy's
//! meshlet `cull_bvh` and Nanite find theirs.
//!
//! The walk runs breadth first, one pass per depth of the hierarchy
//! (`GpuBvh::widths`), two dispatches per pass:
//!
//! 1. [`cs_main_dag_walk_args`] (one invocation) sizes the pass's
//!    dispatch from the count of its entries into dispatch record
//!    `depth`, [`ROW_FIELD`] workgroups per row.
//! 2. [`cs_main_dag_walk`] visits one queue entry per invocation: a pair
//!    of an instance and a node. A node whose LOD sphere's error surely
//!    does not show leaves nothing the view draws below it, and the entry
//!    ends there. Otherwise a node queues its children for the next pass,
//!    and a leaf tests each member as `cs_main_cluster_lod` does, writing
//!    the drawn ones to the same dense map (`instance · clusters +
//!    cluster`).
//!
//! The entries of a pass sit in one of the two regions of the queue, the
//! next pass's in the other ([`ROOM_FIELD`] entries each, the region of
//! pass `depth` first when `depth` is even); the count of pass `depth` is
//! atomic word `depth` of the counts. The host seeds the first region with
//! every instance at the root and its count, and zeroes the other counts.
//! A region holds an entry per instance and node of the widest depth, so
//! no pass overflows its region.
//!
//! The node test leans toward showing by [`NODE_BAND`], several times the
//! keep band of the cluster test: a node's sphere holds the parent sphere
//! of every group below with at least their error, so whenever the cluster
//! test draws a member of a leaf, every node above it shows. The walk
//! draws exactly the clusters `cs_main_cluster_lod` draws, but for
//! rounding between the two shader modules.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`DagWalkParams`] uniform (both entries) |
//! | 0 | 1 | `PerObject` records, read as `f32` words |
//! | 0 | 2 | LOD records: `LOD_WORDS` `f32`s per cluster |
//! | 0 | 3 | node records: [`NODE_WORDS`] `f32`s per node |
//! | 0 | 4 | the tree: [`LINK_WORDS`] `u32`s per node, then the leaves' members |
//! | 0 | 5 | the queue: two regions of [`ENTRY_WORDS`]-word entries |
//! | 0 | 6 | the counts, one atomic word per pass (the args entry reads them plain) |
//! | 0 | 7 | output: one word per pair |
//! | 0 | 8 | the args entry only: dispatch records, one per pass |

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

use crate::lod::{LodView, Model, Sphere, node_misses, selected};
use crate::{DRAWN, EYE_FIELD, LOD_SCALE_FIELD, LOD_WORDS, WORKGROUP, load_lod, load_model};

mod dispatch;
mod hierarchy;

pub use dispatch::{dispatch_growth, grow_dispatch, walk_dispatch};
pub use hierarchy::{Hierarchy, Packed, Split};

/// The pass record (`48` bytes, laid out like the host struct): the eye
/// as a `vec4`, the LOD scale, then `u32`s up to [`DEPTH_FIELD`] (padded
/// to a `vec4`).
pub struct DagWalkParams;

impl GpuStruct for DagWalkParams {
    /// The pass record is struct 1 (the selection's record is struct 0).
    const ID: u32 = 1;
    /// One `vec4`, one `f32`, then the `u32` fields.
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_VEC4,
        TYPE_TAG_F32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
    ];
}

/// Field of the first cluster's record in the LOD records (the eye and
/// the LOD scale are the selection's fields [`EYE_FIELD`] and
/// [`LOD_SCALE_FIELD`]).
pub const WALK_FIRST_CLUSTER_FIELD: usize = 2;
/// Field of the cluster count: the row of an instance in the output.
pub const WALK_CLUSTERS_FIELD: usize = 3;
/// Field of the workgroups per row of a walk dispatch (at most the
/// device's limit per dimension, at least `1`).
pub const ROW_FIELD: usize = 4;
/// Field of the entries one queue region holds.
pub const ROOM_FIELD: usize = 5;
/// Field of the pass: the depth of its nodes from the root (`0`), the
/// word of its count, the index of its dispatch record.
pub const DEPTH_FIELD: usize = 6;

/// `f32` words of one node's record: the LOD sphere's centre and radius,
/// the bounds' centre and radius, the LOD error (negative with a root
/// below), padding (`ornis_assets::cluster_dag::GPU_NODE_WORDS`).
pub const NODE_WORDS: u32 = 12;
/// Word of the LOD sphere's centre in a node's record.
const NODE_CENTER_WORD: u32 = 0;
/// Word of the LOD sphere's radius.
const NODE_RADIUS_WORD: u32 = 3;
/// Word of the bounds' centre in a node's record: the sphere of every
/// cluster below, for the meshlet culling's frustum test of the node.
pub const NODE_BOUNDS_WORD: u32 = 4;
/// Word of the bounds' radius.
pub const NODE_BOUNDS_RADIUS_WORD: u32 = 7;
/// Word of the LOD error.
const NODE_ERROR_WORD: u32 = 8;

/// `u32` words of one node's link in the tree: its first child, then its
/// child count, [`LEAF_BIT`] set for a leaf
/// (`ornis_assets::cluster_dag::GPU_LINK_WORDS`).
pub const LINK_WORDS: u32 = 2;
/// The bit of a leaf's child count: its children are the members at
/// words `first..first + count` of the tree, not nodes.
pub const LEAF_BIT: u32 = 1 << 31;

/// Words of one queue entry: the instance (its `PerObject` record), then
/// the node.
pub const ENTRY_WORDS: u32 = 2;

/// Words of one `dispatch_workgroups_indirect` record: `x`, `y`, `z`.
pub const DISPATCH_WORDS: u32 = 3;

/// Share of the magnitudes a margin sums by which the node test leans
/// toward showing (`2⁻¹²`). A node's sphere holds a group's parent sphere
/// with at least its error, so exactly the node's margin is at least the
/// group's; the leaned sums differ in the magnitudes they lean by, the
/// group's at most twelve times the node's (its centre and radius lie
/// within the node's), plus rounding of about `2⁻²⁰` of each. Sixteen
/// keep bands cover both, so a group the cluster test may draw never sits
/// under a node the walk skips.
pub const NODE_BAND: f32 = 1.0 / 4096.0;

/// The pass and instance of one queue entry under visit.
#[derive(Clone, Copy)]
struct Visit {
    /// The view of the walk.
    view: LodView,
    /// The instance's model matrix.
    model: Model,
    /// The instance: its `PerObject` record, its row of the output.
    instance: u32,
    /// The mesh's first record in the LOD records.
    first_cluster: u32,
    /// The mesh's clusters: the length of a row of the output.
    clusters: u32,
}

/// A node's children: nodes, or a leaf's members in the tree.
#[derive(Clone, Copy)]
pub struct Children {
    /// The first child (a node index, or the tree word of a member).
    pub first: u32,
    /// How many.
    pub count: u32,
}

/// Where a pass queues the children it finds.
#[derive(Clone, Copy)]
pub struct Queue {
    /// The word of the next pass's count.
    pub count_word: u32,
    /// The first word of the next pass's region.
    pub region: u32,
    /// Entries a region holds.
    pub room: u32,
}

/// One queue entry under visit by a walk pass (see [`walk_node`]).
#[derive(Clone, Copy)]
pub struct NodeVisit {
    /// The instance the entry walks (as the queue numbers it).
    pub instance: u32,
    /// The node.
    pub node: u32,
    /// The instance's model matrix.
    pub model: Model,
    /// The view of the walk.
    pub view: LodView,
    /// Where the pass queues the node's children.
    pub next: Queue,
}

/// What an entry's node holds for the walk: nothing when its error
/// surely does not show (`node_misses`), else an inner node's children
/// (a range of node indices) or a leaf's members (a range of tree words).
#[derive(Clone, Copy)]
pub struct Expanded {
    /// An inner node's children.
    pub children: Children,
    /// A leaf's members.
    pub members: Children,
}

/// Expands node `node` of an instance with model `model` under `view`
/// (see [`Expanded`]) in `hierarchy`, writing nothing: [`walk_node`]
/// queues the children itself, the meshlet culling's walk gathers its
/// workgroup's first.
#[inline(always)]
pub fn expand_node<H: Hierarchy>(
    (model, node, view): (Model, u32, LodView),
    hierarchy: H,
) -> Expanded {
    let none = Children { first: 0, count: 0 };
    if node_misses(model, load_node(hierarchy, node), view) {
        return Expanded {
            children: none,
            members: none,
        };
    }
    let link = node * LINK_WORDS;
    let first = hierarchy.tree_word(link);
    let span = hierarchy.tree_word(link + 1);
    if span < LEAF_BIT {
        return Expanded {
            children: Children { first, count: span },
            members: none,
        };
    }
    Expanded {
        children: none,
        members: Children {
            first,
            count: span - LEAF_BIT,
        },
    }
}

/// Visits a queue entry: drops it when its node's error surely does not
/// show, queues the instance with each child of an inner node for the
/// next pass, and returns a leaf's members ([`expand_node`]; none for an
/// inner or a dropped node). Any bindings.
#[inline(always)]
pub fn walk_node<const NODES: u32, const TREE: u32, const QUEUE: u32, const COUNTS: u32>(
    visit: NodeVisit,
    nodes: &Storage<f32, 0, NODES, ReadOnly>,
    tree: &Storage<u32, 0, TREE, ReadOnly>,
    queue: &Storage<u32, 0, QUEUE, ReadWrite>,
    counts: &Storage<AtomicU32, 0, COUNTS, ReadWrite>,
) -> Children {
    let hierarchy = Split { nodes, tree };
    let expanded = expand_node((visit.model, visit.node, visit.view), hierarchy);
    if expanded.children.count > 0 {
        queue_children(queue, counts, visit.instance, expanded.children, visit.next);
    }
    expanded.members
}

/// The LOD sphere of node `node` in `hierarchy`'s node records (for
/// [`expand_node`]).
#[inline(always)]
fn load_node<H: Hierarchy>(hierarchy: H, node: u32) -> Sphere {
    let base = node * NODE_WORDS;
    let center = base + NODE_CENTER_WORD;
    Sphere {
        center: (
            hierarchy.node_word(center),
            hierarchy.node_word(center + 1),
            hierarchy.node_word(center + 2),
        ),
        radius: hierarchy.node_word(base + NODE_RADIUS_WORD),
        error: hierarchy.node_word(base + NODE_ERROR_WORD),
    }
}

/// Queues `instance` with each of `children` (nodes) for the next pass:
/// one atomic add for the slots, then the entries. A region holds the widest depth, so the slots always fit; were
/// they not to, the entries would be dropped rather than written past it.
/// Any bindings, for [`walk_node`].
#[inline(always)]
fn queue_children<const QUEUE: u32, const COUNTS: u32>(
    queue: &Storage<u32, 0, QUEUE, ReadWrite>,
    counts: &Storage<AtomicU32, 0, COUNTS, ReadWrite>,
    instance: u32,
    children: Children,
    next: Queue,
) {
    let slot = counts.atomic_add(next.count_word, children.count);
    if slot + children.count > next.room {
        return;
    }
    let mut child = 0;
    while child < children.count {
        let at = next.region + (slot + child) * ENTRY_WORDS;
        queue.store(at, instance);
        queue.store(at + 1, children.first + child);
        child += 1;
    }
}

/// Tests each member of a leaf as `cs_main_cluster_lod` does and marks
/// the drawn ones in the output.
// qual:allow(test_quality, untested) reason: "reads and writes GPU bindings; the device gate `tests/cluster_lod_parity.rs` runs it"
#[inline(always)]
fn draw_members(
    visit: Visit,
    members: Children,
    lods: &Storage<f32, 0, 2, ReadOnly>,
    tree: &Storage<u32, 0, 4, ReadOnly>,
    out: &Storage<u32, 0, 7, ReadWrite>,
) {
    let verdict = |cluster: u32| {
        let lod = load_lod(lods, (visit.first_cluster + cluster) * LOD_WORDS);
        selected(visit.model, lod, visit.view)
    };
    let row = visit.instance * visit.clusters;
    let mut member = 0;
    while member < members.count {
        let cluster = tree.load(members.first + member);
        if verdict(cluster) == DRAWN {
            out.store(row + cluster, DRAWN);
        }
        member += 1;
    }
}

/// Sizes the dispatch of pass `depth` from its count: `(x, y, 1)` of
/// [`walk_dispatch`] into dispatch record `depth`. One invocation writes;
/// the host dispatches one workgroup.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_dag_walk_args")]`.
pub fn cs_main_dag_walk_args(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<DagWalkParams>,
    #[gpu(storage_buffer, group = 0, binding = 6, read_only)] counts: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
) {
    let row = params.field_u32::<ROW_FIELD>();
    let depth = params.field_u32::<DEPTH_FIELD>();
    if id > 0 {
        return;
    }
    let (x, y) = walk_dispatch(counts.load(depth), row);
    let at = depth * DISPATCH_WORDS;
    dispatch.store(at, x);
    dispatch.store(at + 1, y);
    dispatch.store(at + 2, 1);
}

/// Visits queue entry `y · row · WORKGROUP + id` of pass `depth`: drops
/// it when its node's error surely does not show, else queues the node's
/// children for the next pass or, for a leaf, draws its members whose
/// error does not show and whose parent's does.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_dag_walk")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_dag_walk(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_dag_walk(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<DagWalkParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] lods: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] nodes: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 4, read_only)] tree: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5)] queue: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 6)] counts: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
) {
    let eye = (
        params.vec4_lane::<EYE_FIELD, 0>(),
        params.vec4_lane::<EYE_FIELD, 1>(),
        params.vec4_lane::<EYE_FIELD, 2>(),
    );
    let lod_scale = params.field_f32::<LOD_SCALE_FIELD>();
    let first_cluster = params.field_u32::<WALK_FIRST_CLUSTER_FIELD>();
    let clusters = params.field_u32::<WALK_CLUSTERS_FIELD>();
    let row = params.field_u32::<ROW_FIELD>();
    let room = params.field_u32::<ROOM_FIELD>();
    let depth = params.field_u32::<DEPTH_FIELD>();
    let entry = ornis_gpu_shader::global_invocation_lane::<1>() * row * WORKGROUP + id;
    let count = counts.atomic_add(depth, 0);
    if entry >= count {
        return;
    }
    let region = room * ENTRY_WORDS;
    let here = (depth & 1) * region;
    let at = here + entry * ENTRY_WORDS;
    let instance = queue.load(at);
    let node_visit = NodeVisit {
        instance,
        node: queue.load(at + 1),
        model: load_model(&objects, instance),
        view: LodView { eye, lod_scale },
        next: Queue {
            count_word: depth + 1,
            region: region - here,
            room,
        },
    };
    let members = walk_node(node_visit, &nodes, &tree, &queue, &counts);
    let visit = Visit {
        view: node_visit.view,
        model: node_visit.model,
        instance,
        first_cluster,
        clusters,
    };
    draw_members(visit, members, &lods, &tree, &out);
}
