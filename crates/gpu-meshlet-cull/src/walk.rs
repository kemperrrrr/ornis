//! The hierarchy walk of a cluster DAG's meshlets (#385): the pairs of a
//! listed instance and a cluster of its LOD cut found from the root of
//! `ClusterDag::bvh` down, instead of one invocation per pair of a listed
//! instance and a cluster — the way Bevy's meshlet `cull_bvh` and Nanite
//! find theirs, and the walk of `ornis-gpu-cluster-lod` with the meshlet
//! culling's bindings.
//!
//! The walk runs breadth first, one pass per depth of the hierarchy
//! (`GpuBvh::widths`), then one pass over the pairs it found, each pass
//! two dispatches:
//!
//! 1. [`cs_main_meshlet_walk_args`] (one invocation) counts the pass's
//!    entries — at depth `0` the level's listed instances (as
//!    `cs_main_meshlet` clamps them to the region), deeper the entries the
//!    pass before queued, for the pair pass the pairs — clamps them to
//!    [`CAP_FIELD`], stores the count at word [`KEPT_AT_FIELD`]` + depth`
//!    of the walk buffer and sizes the pass's dispatch into dispatch record
//!    `depth`, [`ROW_FIELD`] workgroups per row.
//! 2. [`cs_main_meshlet_walk`] visits one entry per invocation: a pair of
//!    a listed instance (its `PerObject` index) and a node — at depth `0`
//!    each listed instance with the root. A node whose bounds lie wholly
//!    outside the frustum holds no meshlet `cs_main_meshlet`'s frustum
//!    test keeps, and one whose LOD sphere's error surely does not show
//!    leaves nothing the cut draws below it: either way the entry ends
//!    there (`node_frustum`, `ornis_gpu_cluster_lod::walk::walk_node`). A
//!    node wholly inside the frustum queues its children with
//!    [`CONTAINED_BIT`] set in the instance word, and their subtree skips
//!    the frustum test (it could drop nothing there). Otherwise
//!    a node queues its children for the next pass, and a leaf tests each
//!    member as `cs_main_meshlet`'s LOD test does (`cut_miss`), appending
//!    the instance and each cluster of its cut to the pairs.
//!
//!    The pair pass runs one of the pair entries instead: `cs_main_meshlet`
//!    minus the LOD test, over the walk's pairs — [`cs_main_meshlet_pairs`]
//!    into the lists, `cs_main_meshlet_pairs_early` with the first phase
//!    of the occlusion ([`crate::occlusion`]), `cs_main_meshlet_pairs_stream`
//!    into the triangle stream ([`crate::stream`]).
//!
//! The walk buffer holds the two queue regions ([`ROOM_FIELD`] entries of
//! [`ENTRY_WORDS`] words each, the region of pass `depth` first when
//! `depth` is odd: pass `0` reads the visible slots), then from word
//! [`PAIRS_AT_FIELD`] the pairs ([`PAIR_ROOM_FIELD`] of them,
//! [`ENTRY_WORDS`] words each: the `PerObject` index, then the meshlet),
//! then from word [`KEPT_AT_FIELD`] each pass's clamped count. The walk's
//! counts are atomic words of their own: word `depth` the entries pass
//! `depth - 1` queued, word [`PASSES_FIELD`] the pairs. The host zeroes
//! them before the walk.
//!
//! A region holds an entry per listed instance and node of the widest
//! depth, and the pairs one per listed instance and meshlet, so neither
//! overflows. The node test leans toward showing by
//! `ornis_gpu_cluster_lod::NODE_BAND`, so the walk finds exactly the pairs
//! whose LOD test `cs_main_meshlet` passes, but for rounding between the
//! two entries, less those of nodes wholly outside the frustum — pairs the
//! pair pass would drop anyway.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`MeshletParams`] uniform: the level's first record |
//! | 0 | 1, 2, 3, 5, 6, 7 | as `cs_main_meshlet` (the visible slots, the culler's args: the walk only) |
//! | 0 | 8 | the args entry only: dispatch records, one per pass |
//! | 0 | 15 | [`MeshletWalk`] uniform (one record per pass, dynamic offset) |
//! | 0 | 16 | node records: `ornis_gpu_cluster_lod::walk::NODE_WORDS` `f32`s per node |
//! | 0 | 17 | the tree: `ornis_gpu_cluster_lod::walk::LINK_WORDS` `u32`s per node, then the leaves' members |
//! | 0 | 18 | the walk buffer: the queue regions, the pairs, the passes' counts |
//! | 0 | 19 | the walk's counts (atomic) |

use ornis_gpu_cluster_lod::walk::{
    Children, NODE_BOUNDS_RADIUS_WORD, NODE_BOUNDS_WORD, NODE_WORDS, NodeVisit, Queue,
    walk_dispatch, walk_node,
};
use ornis_gpu_cluster_lod::{LOD_WORDS, LodView, cut_miss, load_lod};
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

use crate::geometry::{Model, nearest_reach, node_sphere};
use crate::{
    COUNT_WORD_FIELD, DISPATCH_WORDS, EYE_FIELD, LOD_FIRST_FIELD, LOD_SCALE_FIELD, MeshletParams,
    RECORD_WORDS, REGION_FIELD, REGION_FIRST_FIELD, WORKGROUP, append, load_model,
};

/// The walk's pass record (struct 3, `32` bytes, laid out like the host
/// struct): eight `u32`s.
pub struct MeshletWalk;

impl GpuStruct for MeshletWalk {
    /// The walk's record is struct 3 (the level record, the two-phase and
    /// the stream uniforms are structs 0 to 2).
    const ID: u32 = 3;
    /// Eight `u32`s.
    const FIELD_TAGS: &'static [u8] = &[
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
        TYPE_TAG_U32,
    ];
}

/// Field of the workgroups per row of a pass's dispatch (at least `1`, at
/// most the device's limit per dimension).
pub const ROW_FIELD: usize = 0;
/// Field of the entries one queue region holds.
pub const ROOM_FIELD: usize = 1;
/// Field of the pass: the depth of its nodes from the root (`0`), the
/// word of its count, the index of its dispatch record; the pair pass is
/// pass [`PASSES_FIELD`].
pub const DEPTH_FIELD: usize = 2;
/// Field of the walk's passes: the hierarchy's depths, the index of the
/// pair pass, the word of the pair count.
pub const PASSES_FIELD: usize = 3;
/// Field of the first word of the pairs in the walk buffer.
pub const PAIRS_AT_FIELD: usize = 4;
/// Field of the first word of the passes' clamped counts.
pub const KEPT_AT_FIELD: usize = 5;
/// Field of the pairs the walk buffer holds.
pub const PAIR_ROOM_FIELD: usize = 6;
/// Field of the most entries the pass visits: a queue region's for a walk
/// pass, the pairs' for the pair pass.
pub const CAP_FIELD: usize = 7;

/// Words of one queue entry (the instance, then the node) and of one pair
/// (the instance, then the meshlet).
pub const ENTRY_WORDS: u32 = 2;

/// The view and the instance of one queue entry under visit.
#[derive(Clone, Copy)]
struct Visit {
    /// The view of the walk.
    view: LodView,
    /// The instance's model matrix.
    model: Model,
    /// The instance: its `PerObject` index.
    object: u32,
    /// Word of meshlet `0`'s LOD record in the bounds binding.
    lod_first: u32,
}

/// Where a leaf appends the pairs it finds.
#[derive(Clone, Copy)]
struct Pairs {
    /// The word of the pair count in the walk's counts.
    count_word: u32,
    /// The first word of the pairs in the walk buffer.
    at: u32,
    /// Pairs the walk buffer holds.
    room: u32,
}

/// Bit of a queued entry's instance word: the entry's node lies wholly
/// inside the frustum, and so does its subtree, which skips the frustum
/// test (`node_frustum`). A `PerObject` index stays below it.
pub const CONTAINED_BIT: u32 = 1 << 31;
/// What [`node_frustum`] returns for a node wholly outside the frustum.
const OUTSIDE: u32 = u32::MAX;

/// The frustum test of node `node` of the entry's model: how far its grown
/// sphere ([`node_sphere`]; it holds the sphere of every meshlet below)
/// reaches to the inner side of the nearest plane, and that reach.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn node_reach(
    params: &Uniform<MeshletParams, 0, 0>,
    nodes: &Storage<f32, 0, 16, ReadOnly>,
    (model, node): (Model, u32),
) -> (f32, f32) {
    let at = node * NODE_WORDS + NODE_BOUNDS_WORD;
    let center = (nodes.load(at), nodes.load(at + 1), nodes.load(at + 2));
    let radius = nodes.load(node * NODE_WORDS + NODE_BOUNDS_RADIUS_WORD);
    let sphere = node_sphere(model, center, radius);
    (nearest_reach(params, sphere), sphere.reach)
}

/// The entry's frustum verdict from its instance word's `contained` bit:
/// [`OUTSIDE`] for a node wholly beyond a plane (its meshlets all fail
/// `cs_main_meshlet`'s frustum test), else the bit its children inherit —
/// [`CONTAINED_BIT`] once a node lies wholly inside every plane. A
/// contained entry skips the test: it could drop nothing.
///
/// The test runs before `walk_node`'s LOD test: the bounds share the LOD
/// sphere's record, and contained subtrees skip the test altogether, so
/// only the entries straddling a plane pay for it; testing it after the
/// LOD test would split the walk the selection shares.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn node_frustum(
    params: &Uniform<MeshletParams, 0, 0>,
    nodes: &Storage<f32, 0, 16, ReadOnly>,
    entry: (Model, u32),
    contained: u32,
) -> u32 {
    let reach = || node_reach(params, nodes, entry);
    if contained != 0 {
        return contained;
    }
    let (nearest, own) = reach();
    if nearest < 0.0 {
        return OUTSIDE;
    }
    // The centre lies further than the sphere's reach inside every plane.
    if nearest > own + own {
        return CONTAINED_BIT;
    }
    0
}

/// Tests each member of a leaf as `cs_main_meshlet`'s LOD test does and
/// appends the instance with each member of its cut to the pairs (one
/// atomic add per pair; a pair past the room is dropped rather than
/// written past it, which the host's room rules out).
// qual:allow(test_quality, untested) reason: "reads and writes GPU bindings; the device gate `tests/meshlet_cull_parity.rs` runs it"
#[inline(always)]
fn cut_members(
    (visit, members, pairs): (Visit, Children, Pairs),
    (bounds, tree): (
        &Storage<f32, 0, 5, ReadOnly>,
        &Storage<u32, 0, 17, ReadOnly>,
    ),
    walked: &Storage<u32, 0, 18, ReadWrite>,
    counts: &Storage<AtomicU32, 0, 19, ReadWrite>,
) {
    let mut member = 0;
    while member < members.count {
        let meshlet = tree.load(members.first + member);
        let lod = load_lod(bounds, visit.lod_first + meshlet * LOD_WORDS);
        if cut_miss(visit.model, lod, visit.view) <= 0.0 {
            let slot = counts.atomic_add(pairs.count_word, 1);
            if slot < pairs.room {
                let at = pairs.at + slot * ENTRY_WORDS;
                walked.store(at, visit.object);
                walked.store(at + 1, meshlet);
            }
        }
        member += 1;
    }
}

/// Counts the entries of pass `depth` (see the module docs), stores the
/// clamped count in the walk buffer and writes the pass's dispatch,
/// `(x, y, 1)` of `walk_dispatch`, into dispatch record `depth`. One
/// invocation writes; the host dispatches one workgroup.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_walk_args")]`.
// qual:allow(srp, max_parameters=7) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_walk_args(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_walk_args(
    local: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 3, read_only)] listed: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 8)] dispatch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 19)] counts: Storage<AtomicU32, ReadWrite>,
) {
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let row = walk.field_u32::<ROW_FIELD>();
    let depth = walk.field_u32::<DEPTH_FIELD>();
    let kept_at = walk.field_u32::<KEPT_AT_FIELD>();
    let cap = walk.field_u32::<CAP_FIELD>();
    if local > 0 {
        return;
    }
    // The culler counts the instances it could not store too.
    let instances = listed.load(count_word);
    let instances = if instances < region {
        instances
    } else {
        region
    };
    let queued = counts.atomic_add(depth, 0);
    let count = if depth > 0 { queued } else { instances };
    let kept = if count < cap { count } else { cap };
    walked.store(kept_at + depth, kept);
    let (x, y) = walk_dispatch(kept, row);
    let at = depth * DISPATCH_WORDS;
    dispatch.store(at, x);
    dispatch.store(at + 1, y);
    dispatch.store(at + 2, 1);
}

/// Visits entry `y · row · WORKGROUP + id` of pass `depth`: drops it when
/// its node lies wholly outside the frustum (`node_frustum`) or its
/// error surely does not show, else queues the node's children
/// for the next pass or, for a leaf, appends the instance with each member
/// in its cut to the pairs.
///
/// Every scalar uniform field is read before the first branch, so no read
/// is sunk into one; only the frustum planes are read later, by an entry
/// `node_frustum` has to test (not dropped by the count, not contained).
/// Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_walk")]`.
// qual:allow(srp, max_parameters=10) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_walk(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_walk(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 16, read_only)] nodes: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 17, read_only)] tree: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 19)] counts: Storage<AtomicU32, ReadWrite>,
) {
    let eye = (
        params.vec4_lane::<EYE_FIELD, 0>(),
        params.vec4_lane::<EYE_FIELD, 1>(),
        params.vec4_lane::<EYE_FIELD, 2>(),
    );
    let lod_scale = params.field_f32::<LOD_SCALE_FIELD>();
    let lod_first = params.field_u32::<LOD_FIRST_FIELD>();
    let region_first = params.field_u32::<REGION_FIRST_FIELD>();
    let row = walk.field_u32::<ROW_FIELD>();
    let room = walk.field_u32::<ROOM_FIELD>();
    let depth = walk.field_u32::<DEPTH_FIELD>();
    let passes = walk.field_u32::<PASSES_FIELD>();
    let pairs_at = walk.field_u32::<PAIRS_AT_FIELD>();
    let kept_at = walk.field_u32::<KEPT_AT_FIELD>();
    let pair_room = walk.field_u32::<PAIR_ROOM_FIELD>();
    let entry = ornis_gpu_shader::global_invocation_lane::<1>() * row * WORKGROUP + id;
    if entry >= walked.load(kept_at + depth) {
        return;
    }
    let region = room * ENTRY_WORDS;
    let here = (depth & 1) * region;
    let at = here + entry * ENTRY_WORDS;
    // Pass `0` walks each listed instance from the root.
    let (word, node) = if depth > 0 {
        (walked.load(at), walked.load(at + 1))
    } else {
        (visible.load(region_first + entry), 0)
    };
    let object = word & (CONTAINED_BIT - 1);
    let model = load_model(&objects, object * RECORD_WORDS);
    let contained = node_frustum(&params, &nodes, (model, node), word & CONTAINED_BIT);
    if contained == OUTSIDE {
        return;
    }
    let node_visit = NodeVisit {
        instance: object | contained,
        node,
        model,
        view: LodView { eye, lod_scale },
        next: Queue {
            count_word: depth + 1,
            region: region - here,
            room,
        },
    };
    let members = walk_node(node_visit, &nodes, &tree, &walked, &counts);
    let visit = Visit {
        view: node_visit.view,
        model: node_visit.model,
        object,
        lod_first,
    };
    let pairs = Pairs {
        count_word: passes,
        at: pairs_at,
        room: pair_room,
    };
    cut_members((visit, members, pairs), (&bounds, &tree), &walked, &counts);
}

/// Culls walk pair `y · row · WORKGROUP + id` as `cs_main_meshlet` culls a
/// pair, minus the LOD test the walk ran, and appends the instance to the
/// meshlet's list when it stays.
///
/// Every uniform is read before the first branch, so no read is sunk into
/// one. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_pairs")]`.
// qual:allow(srp, max_parameters=8) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_pairs(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_pairs(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 6)] draw: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] out: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
) {
    let (object, meshlet, _, _, list_stride) =
        walked_pair!(id, (params, walk), (objects, bounds, walked));
    append((&draw, &out), (meshlet, object), list_stride);
}
