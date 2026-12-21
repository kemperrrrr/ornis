//! The hierarchy walk of a cluster DAG's meshlets (#385): the pairs of a
//! listed instance and a cluster of its LOD cut found from the root of
//! `ClusterDag::bvh` down, instead of one invocation per pair of a listed
//! instance and a cluster — the way Bevy's meshlet `cull_bvh` and Nanite
//! find theirs, and the walk of `ornis-gpu-cluster-lod` with the meshlet
//! culling's bindings.
//!
//! The walk runs breadth first from the hierarchy's seeds — the nodes of
//! the deepest depth with few enough of them, with the leaves above it —
//! one pass per depth below them, then one pass over the pairs it found,
//! each pass one dispatch:
//!
//! 1. Ahead of the passes, [`cs_main_meshlet_walk_args`] (one invocation)
//!    counts the first pass's entries, each of the level's listed
//!    instances (as `cs_main_meshlet` clamps them to the region) with each
//!    seed, into count word `0`, and sizes that pass's dispatch into
//!    its dispatch record, [`ROW_FIELD`] workgroups per row.
//! 2. [`cs_main_meshlet_walk`] visits one entry per invocation: a pair of
//!    a listed instance (its `PerObject` index) and a node — in pass `0`
//!    each listed instance with each seed. A node whose bounds lie wholly
//!    outside the frustum holds no meshlet `cs_main_meshlet`'s frustum
//!    test keeps, and one whose LOD sphere's error surely does not show
//!    leaves nothing the cut draws below it: either way the entry ends
//!    there (`node_frustum`, `ornis_gpu_cluster_lod::walk::expand_node`). A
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
//! A walk pass takes its slots a workgroup at a time (`gather`): each
//! invocation adds what its entry queues and finds to the workgroup's
//! words, then one invocation takes the workgroup's slots in the next
//! pass's region and in the pairs with one global atomic add each, and
//! every invocation writes its entries from its share. The global count
//! words then see one add per workgroup instead of one per entry and pair
//! — on a single word, the adds of one pass serialise.
//!
//! No pass needs a dispatch of its own to size the next: each workgroup
//! that takes slots in the next pass's region or the pairs grows that
//! pass's dispatch record by the workgroups its slots open
//! (`ornis_gpu_cluster_lod::walk::grow_dispatch`). The ranges tile the
//! slots from `0`, so the record ends exactly sized, by relaxed atomic adds
//! alone, with no workgroup waiting for another. A pass may not write the
//! buffer it is dispatched from, so record `depth` of pass `depth` sits in
//! the even passes' buffer or the odd passes', and a pass grows the next
//! pass's in the other parity's (binding 20). The pair pass's record is
//! record [`PASSES_FIELD`] of the walk's counts (from word
//! `3 · passes`, past the count words), which every walk pass writes
//! anyway; the pair pass reads its count from them through a read-only
//! binding (22), which may share the dispatch's buffer.
//!
//! The walk buffer holds the two queue regions ([`ROOM_FIELD`] entries of
//! [`ENTRY_WORDS`] words each, the region of pass `depth` first when
//! `depth` is odd: pass `0` reads the visible slots and the seeds), then
//! from word [`PAIRS_AT_FIELD`] the pairs ([`PAIR_ROOM_FIELD`] of them,
//! [`ENTRY_WORDS`] words each: the `PerObject` index, then the meshlet).
//! The seeds follow the leaves' members in the tree: from word
//! [`SEEDS_AT_FIELD`] their count, then the seeds. The walk's counts are
//! atomic words of their own: word `0` the first pass's entries, word
//! `depth` the entries pass `depth - 1` queued, word [`PASSES_FIELD`] the
//! pairs; each pass visits at most [`CAP_FIELD`] of its count. The host
//! zeroes them and the dispatch records before the walk.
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
//! | 0 | 15 | [`MeshletWalk`] uniform (one record per pass, dynamic offset) |
//! | 0 | 16 | node records: `ornis_gpu_cluster_lod::walk::NODE_WORDS` `f32`s per node |
//! | 0 | 17 | the tree: `ornis_gpu_cluster_lod::walk::LINK_WORDS` `u32`s per node, the leaves' members, the seeds |
//! | 0 | 18 | the walk buffer: the queue regions, the pairs |
//! | 0 | 19 | the walk's counts, then the pair pass's dispatch record (atomic; not the pair entries) |
//! | 0 | 20 | the walk entry: the dispatch records of the passes of the other parity; the args entry: the even passes' (atomic) |
//! | 0 | 22 | the pair entries only: the walk's counts (read-only) |

use ornis_gpu_cluster_lod::LodView;
use ornis_gpu_cluster_lod::walk::{
    NODE_BOUNDS_RADIUS_WORD, NODE_BOUNDS_WORD, NODE_WORDS, expand_node, grow_dispatch,
};
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::{local_invocation_index, workgroup_barrier};

use crate::geometry::{Model, nearest_reach, node_sphere};
use gather::{Share, Sizing};

mod gather;
use crate::{
    COUNT_WORD_FIELD, EYE_FIELD, LOD_FIRST_FIELD, LOD_SCALE_FIELD, MeshletParams, RECORD_WORDS,
    REGION_FIELD, REGION_FIRST_FIELD, WORKGROUP, append, load_model,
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
/// Field of the pass: the depth of its nodes below the seeds' (`0`), the
/// word of its count, the index of its dispatch record; the pair pass is
/// pass [`PASSES_FIELD`].
pub const DEPTH_FIELD: usize = 2;
/// Field of the walk's passes: the seeds' and each depth below, the index
/// of the pair pass, the word of the pair count.
pub const PASSES_FIELD: usize = 3;
/// Field of the first word of the pairs in the walk buffer.
pub const PAIRS_AT_FIELD: usize = 4;
/// Field of the word of the seed count in the tree; the seeds (node
/// indices) follow it.
pub const SEEDS_AT_FIELD: usize = 5;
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

/// Gathers entry `(word, node)` of the pass (see [`Share`]), writing
/// nothing: an entry whose node lies wholly outside the frustum
/// (`node_frustum`) or whose error surely does not show finds nothing;
/// else an inner node's children queue with the entry's frustum verdict,
/// and a leaf's members are tested for the cut.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn visit_entry(
    (word, node): (u32, u32),
    (view, lod_first): (LodView, u32),
    (params, objects, nodes): (
        &Uniform<MeshletParams, 0, 0>,
        &Storage<f32, 0, 1, ReadOnly>,
        &Storage<f32, 0, 16, ReadOnly>,
    ),
    leaves: (
        &Storage<f32, 0, 5, ReadOnly>,
        &Storage<u32, 0, 17, ReadOnly>,
    ),
) -> Share {
    let object = word & (CONTAINED_BIT - 1);
    let model = load_model(objects, object * RECORD_WORDS);
    let visit = Visit {
        view,
        model,
        object,
        lod_first,
    };
    let contained = node_frustum(params, nodes, (model, node), word & CONTAINED_BIT);
    if contained == OUTSIDE {
        return Share::idle(visit);
    }
    let expanded = expand_node((model, node, view), nodes, leaves.1);
    let (hits, hit_count) = gather::leaf_hits(visit, expanded.members, leaves);
    Share {
        visit,
        instance: object | contained,
        children: expanded.children,
        members: expanded.members,
        hits,
        hit_count,
    }
}

/// The visit of an entry past the pass's count: no instance, nothing
/// found.
#[inline(always)]
fn no_visit(view: LodView, lod_first: u32) -> Visit {
    let zero = (0.0, 0.0, 0.0);
    Visit {
        view,
        model: Model {
            x: zero,
            y: zero,
            z: zero,
            w: zero,
        },
        object: 0,
        lod_first,
    }
}

/// Counts the entries of the first pass (see the module docs), each
/// listed instance with each seed, into count word `0` and sizes its
/// dispatch, `walk_dispatch` of them, into dispatch record `0` of the even
/// passes' buffer; both are
/// zeroed by the host, and only atomics add to them. One invocation
/// writes; the host dispatches one workgroup.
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
    #[gpu(storage_buffer, group = 0, binding = 17, read_only)] tree: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 19)] counts: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 20)] dispatch: Storage<AtomicU32, ReadWrite>,
) {
    let count_word = params.field_u32::<COUNT_WORD_FIELD>();
    let region = params.field_u32::<REGION_FIELD>();
    let row = walk.field_u32::<ROW_FIELD>();
    let seeds_at = walk.field_u32::<SEEDS_AT_FIELD>();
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
    let entries = instances * tree.load(seeds_at);
    counts.atomic_add(0, entries);
    grow_dispatch(&dispatch, 0, (0, entries), (cap, row));
}

/// Visits entry `y · row · WORKGROUP + id` of pass `depth` (at most
/// [`CAP_FIELD`] of its count) in three steps around two workgroup
/// barriers, every invocation reaching both (no early return):
///
/// 1. it gathers its entry (`visit_entry`: dropped, or an inner node's
///    children, or a leaf's members in the cut) and adds what it queues
///    and finds to the workgroup's totals;
/// 2. invocation `0` takes the workgroup's slots, one global add per queue
///    (`gather::claim`), and grows the dispatch records they open;
/// 3. it writes its children into the next pass's region and its pairs.
///
/// The pass's count is read by invocation `0` alone, ahead of the first
/// barrier. Every scalar uniform field is read before the first branch,
/// so no read is sunk into one; only the frustum planes are read later,
/// by an entry `node_frustum` has to test. Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_walk")]`.
// qual:allow(srp, max_parameters=11) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_walk(i32)`"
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
    #[gpu(storage_buffer, group = 0, binding = 20)] next: Storage<AtomicU32, ReadWrite>,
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
    let seeds_at = walk.field_u32::<SEEDS_AT_FIELD>();
    let pair_room = walk.field_u32::<PAIR_ROOM_FIELD>();
    let cap = walk.field_u32::<CAP_FIELD>();
    let lane = local_invocation_index();
    let entry = ornis_gpu_shader::global_invocation_lane::<1>() * row * WORKGROUP + id;
    let view = LodView { eye, lod_scale };
    let region = room * ENTRY_WORDS;
    let here = (depth & 1) * region;
    gather::open(lane, &counts, depth);
    workgroup_barrier();
    let share = if entry < gather::pass_count() && entry < cap {
        let at = here + entry * ENTRY_WORDS;
        let queued = if depth > 0 {
            (walked.load(at), walked.load(at + 1))
        } else {
            seed_entry((&visible, &tree), (region_first, seeds_at), entry)
        };
        let bindings = (&params, &objects, &nodes);
        visit_entry(queued, (view, lod_first), bindings, (&bounds, &tree))
    } else {
        Share::idle(no_visit(view, lod_first))
    };
    let offsets = gather::take(share);
    workgroup_barrier();
    if lane == 0 {
        let sizing = Sizing {
            depth,
            passes,
            room,
            pair_room,
            row,
        };
        gather::claim((&counts, &next), sizing);
    }
    workgroup_barrier();
    let (child_slot, pair_slot) = gather::first_slots(offsets);
    gather::write_children(&walked, share, (region - here, room), child_slot);
    let pairs = (pairs_at, pair_room);
    gather::write_pairs(&walked, (&bounds, &tree), share, pairs, pair_slot);
}

/// Entry `entry` of the first pass: listed instance `entry / seeds` (its
/// visible slot from `region_first`) with seed `entry % seeds` of the
/// seeds at tree word `seeds_at` (their count, then the nodes). The
/// clamp keeps the division from a panic path; the host never stages
/// a walk without a seed.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn seed_entry(
    (visible, tree): (
        &Storage<u32, 0, 2, ReadOnly>,
        &Storage<u32, 0, 17, ReadOnly>,
    ),
    (region_first, seeds_at): (u32, u32),
    entry: u32,
) -> (u32, u32) {
    let seeds = tree.load(seeds_at);
    let seeds = if seeds > 0 { seeds } else { 1 };
    let instance = visible.load(region_first + entry / seeds);
    (instance, tree.load(seeds_at + 1 + entry % seeds))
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
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_pairs(i32)`"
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
    #[gpu(storage_buffer, group = 0, binding = 22, read_only)] counts: Storage<u32, ReadOnly>,
) {
    let (object, meshlet, _, _, list_stride) =
        walked_pair!(id, (params, walk), (objects, bounds, walked, counts));
    append((&draw, &out), (meshlet, object), list_stride);
}
