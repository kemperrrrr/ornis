//! The hierarchy walk of a cluster DAG's meshlets (#385): the pairs of a
//! listed instance and a cluster of its LOD cut found from the root of
//! `ClusterDag::bvh` down, instead of one invocation per pair of a listed
//! instance and a cluster — the way Bevy's meshlet `cull_bvh` and Nanite
//! find theirs, and the walk of `ornis-gpu-cluster-lod` with the meshlet
//! culling's bindings.
//!
//! The walk runs breadth first from the hierarchy's seeds — the nodes of
//! the deepest depth with few enough of them, with the leaves above it —
//! one pass per depth below them, each pass one dispatch:
//!
//! 1. Ahead of the passes, [`cs_main_meshlet_walk_args`] (one invocation)
//!    counts the first pass's entries, each of the level's listed
//!    instances (as `cs_main_meshlet` clamps them to the region) with each
//!    seed, into count word `0`, and sizes that pass's dispatch into
//!    its dispatch record, [`ROW_FIELD`] workgroups per row.
//! 2. A walk pass visits one entry per invocation: a pair of a listed
//!    instance (its `PerObject` index) and a node — in pass `0` each
//!    listed instance with each seed. A node whose bounds lie wholly
//!    outside the frustum holds no meshlet `cs_main_meshlet`'s frustum
//!    test keeps, and one whose LOD sphere's error surely does not show
//!    leaves nothing the cut draws below it: either way the entry ends
//!    there (`node_frustum`, `ornis_gpu_cluster_lod::walk::expand_node`). A
//!    node wholly inside the frustum queues its children with
//!    [`CONTAINED_BIT`] set in the instance word, and their subtree skips
//!    the frustum test (it could drop nothing there). Otherwise
//!    a node queues its children for the next pass, and a leaf tests each
//!    member as `cs_main_meshlet`'s LOD test does (`cut_miss`).
//!
//! What a leaf does with the members of its instance's cut depends on the
//! frame. Into the lists, [`draw::cs_main_meshlet_walk_draw`] tests each
//! as `cs_main_meshlet` does (frustum, cone, pixel) and appends the
//! instance to the lists of those it keeps, so the walk ends with its last
//! depth. With the first phase of the occlusion or the triangle stream,
//! [`cs_main_meshlet_walk`] appends the pairs instead, and one more pass
//! runs a pair entry over them: `cs_main_meshlet_pairs_early`
//! ([`crate::occlusion`]) or `cs_main_meshlet_pairs_stream`
//! ([`crate::stream`]), `cs_main_meshlet` minus the LOD test.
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
//! The walk buffer holds the hierarchy from word `0` (`hierarchy`: the
//! nodes' links and the leaves' members; from word [`SEEDS_AT_FIELD`] the
//! seed count, then the seeds; then the node records' bits), then from
//! word [`PAIRS_AT_FIELD`] the pairs ([`PAIR_ROOM_FIELD`] of them,
//! [`ENTRY_WORDS`] words each: the `PerObject` index, then the meshlet),
//! then the two queue regions ([`ROOM_FIELD`] entries of [`ENTRY_WORDS`]
//! words each; pass `depth` reads region `depth % 2`, but pass `0` reads
//! the visible slots and the seeds). The host copies the hierarchy in
//! before each walk: a stage binds eight storage buffers at most, and the
//! drawing walk pass needs all eight with the hierarchy in the walk
//! buffer. The walk's counts are atomic words of their own: word `0` the
//! first pass's entries, word `depth` the entries pass `depth - 1` queued,
//! word [`PASSES_FIELD`] the pairs found (counted by the drawing walk too,
//! which writes none); each pass visits at most [`CAP_FIELD`] of its
//! count. The host zeroes them and the dispatch records before the walk.
//!
//! A region holds an entry per listed instance and node of the widest
//! depth, and the pairs one per listed instance and meshlet, so neither
//! overflows. The node test leans toward showing by
//! `ornis_gpu_cluster_lod::NODE_BAND`, so the walk finds exactly the pairs
//! whose LOD test `cs_main_meshlet` passes, but for rounding between the
//! two entries, less those of nodes wholly outside the frustum — pairs the
//! frustum test would drop anyway.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0 | [`MeshletParams`] uniform: the level's first record |
//! | 0 | 1, 2, 3, 5, 6, 7 | as `cs_main_meshlet` (the visible slots, the culler's args: the walk only; the draw buffer, the lists: the drawing walk and the pair entries) |
//! | 0 | 15 | [`MeshletWalk`] uniform (one record per pass, dynamic offset) |
//! | 0 | 18 | the walk buffer: the hierarchy, the pairs, the queue regions |
//! | 0 | 19 | the walk's counts, then the pair pass's dispatch record (atomic; not the pair entries) |
//! | 0 | 20 | the walk entries: the dispatch records of the passes of the other parity; the args entry: the even passes' (atomic) |
//! | 0 | 22 | the pair entries only: the walk's counts (read-only) |

use ornis_gpu_cluster_lod::LodView;
use ornis_gpu_cluster_lod::walk::{
    Hierarchy, NODE_BOUNDS_RADIUS_WORD, NODE_BOUNDS_WORD, NODE_WORDS, Packed, grow_dispatch,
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
use crate::{
    COUNT_WORD_FIELD, EYE_FIELD, LOD_FIRST_FIELD, LOD_SCALE_FIELD, MeshletParams, REGION_FIELD,
    REGION_FIRST_FIELD, WORKGROUP,
};
use gather::{Share, Sizing};

pub mod draw;
mod gather;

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

/// The hierarchy as the walk reads it from the walk buffer (see the module
/// docs and [`hierarchy`]).
type Tree<'a> = Packed<'a, 18, ReadWrite>;

/// The hierarchy in the walk buffer `walked`: the tree from word `0`, the
/// seed count at word `seeds_at` and the seeds after it, then the node
/// records' bits.
#[inline(always)]
fn hierarchy(walked: &Storage<u32, 0, 18, ReadWrite>, seeds_at: u32) -> Tree<'_> {
    let nodes_at = seeds_at + 1 + walked.load(seeds_at);
    Packed {
        words: walked,
        nodes_at,
    }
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
    tree: Tree<'_>,
    (model, node): (Model, u32),
) -> (f32, f32) {
    let at = node * NODE_WORDS + NODE_BOUNDS_WORD;
    let center = (
        tree.node_word(at),
        tree.node_word(at + 1),
        tree.node_word(at + 2),
    );
    let radius = tree.node_word(node * NODE_WORDS + NODE_BOUNDS_RADIUS_WORD);
    let sphere = node_sphere(model, center, radius);
    (nearest_reach(params, sphere), sphere.reach)
}

/// The entry's frustum verdict from its instance word's `contained` bit:
/// [`OUTSIDE`] for a node wholly beyond a plane (its meshlets all fail
/// `cs_main_meshlet`'s frustum test), else the bit its children inherit —
/// [`CONTAINED_BIT`] once a node lies wholly inside every plane. A
/// contained entry skips the test: it could drop nothing.
///
/// The test runs before `expand_node`'s LOD test: the bounds share the LOD
/// sphere's record, and contained subtrees skip the test altogether, so
/// only the entries straddling a plane pay for it; testing it after the
/// LOD test would split the walk the selection shares.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn node_frustum(
    params: &Uniform<MeshletParams, 0, 0>,
    tree: Tree<'_>,
    entry: (Model, u32),
    contained: u32,
) -> u32 {
    let reach = || node_reach(params, tree, entry);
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

/// Counts the entries of the first pass (see the module docs), each
/// listed instance with each seed, into count word `0` and sizes its
/// dispatch, `walk_dispatch` of them, into dispatch record `0` of the even
/// passes' buffer; both are zeroed by the host, and only atomics add to
/// them. One invocation writes; the host dispatches one workgroup.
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
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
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
    let entries = instances * walked.load(seeds_at);
    counts.atomic_add(0, entries);
    grow_dispatch(&dispatch, 0, (0, entries), (cap, row));
}

/// The scalar fields of one walk pass, every uniform among them read
/// before the pass's first branch, and the invocation's entry.
#[derive(Clone, Copy)]
struct Pass {
    /// The view of the walk.
    view: LodView,
    /// Word of meshlet `0`'s LOD record in the bounds binding.
    lod_first: u32,
    /// The level's first visible slot.
    region_first: u32,
    /// The pass's depth, the walk's passes, the rooms, the row.
    sizing: Sizing,
    /// First word of the pairs.
    pairs_at: u32,
    /// Word of the seed count.
    seeds_at: u32,
    /// Most entries the pass visits.
    cap: u32,
    /// The invocation's index in its workgroup.
    lane: u32,
    /// The invocation's entry: `y · row · WORKGROUP + id`.
    entry: u32,
}

/// Reads pass record `walk` and level record `params` for invocation `id`.
#[inline(always)]
fn load_pass(
    params: &Uniform<MeshletParams, 0, 0>,
    walk: &Uniform<MeshletWalk, 0, 15>,
    id: u32,
) -> Pass {
    let row = walk.field_u32::<ROW_FIELD>();
    let sizing = Sizing {
        depth: walk.field_u32::<DEPTH_FIELD>(),
        passes: walk.field_u32::<PASSES_FIELD>(),
        room: walk.field_u32::<ROOM_FIELD>(),
        pair_room: walk.field_u32::<PAIR_ROOM_FIELD>(),
        row,
    };
    Pass {
        view: LodView {
            eye: (
                params.vec4_lane::<EYE_FIELD, 0>(),
                params.vec4_lane::<EYE_FIELD, 1>(),
                params.vec4_lane::<EYE_FIELD, 2>(),
            ),
            lod_scale: params.field_f32::<LOD_SCALE_FIELD>(),
        },
        lod_first: params.field_u32::<LOD_FIRST_FIELD>(),
        region_first: params.field_u32::<REGION_FIRST_FIELD>(),
        sizing,
        pairs_at: walk.field_u32::<PAIRS_AT_FIELD>(),
        seeds_at: walk.field_u32::<SEEDS_AT_FIELD>(),
        cap: walk.field_u32::<CAP_FIELD>(),
        lane: local_invocation_index(),
        entry: ornis_gpu_shader::global_invocation_lane::<1>() * row * WORKGROUP + id,
    }
}

/// The bindings a walk pass reads: the level record, the instance records,
/// the visible slots, the bounds.
type Reads<'a> = (
    &'a Uniform<MeshletParams, 0, 0>,
    &'a Storage<f32, 0, 1, ReadOnly>,
    &'a Storage<u32, 0, 2, ReadOnly>,
    &'a Storage<f32, 0, 5, ReadOnly>,
);

/// The bindings a walk pass queues into: the walk buffer, the walk's
/// counts, the other parity's dispatch records.
type Queues<'a> = (
    &'a Storage<u32, 0, 18, ReadWrite>,
    &'a Storage<AtomicU32, 0, 19, ReadWrite>,
    &'a Storage<AtomicU32, 0, 20, ReadWrite>,
);

/// Runs pass `pass` up to its leaves' members, in three steps around
/// three workgroup barriers, every invocation reaching each (no early
/// return):
///
/// 1. it gathers its entry (`gather::visit_entry`: dropped, or an inner
///    node's children, or a leaf's members in the cut) and adds what it
///    queues and finds to the workgroup's totals;
/// 2. invocation `0` takes the workgroup's slots, one global add per queue
///    (`gather::claim`; the pairs' dispatch record grows only with a
///    `pair_pass` to follow), and grows the dispatch records they open;
/// 3. it writes its children into the next pass's region.
///
/// The pass's count is read by invocation `0` alone, ahead of the first
/// barrier; only the frustum planes are read after a branch, by an entry
/// `node_frustum` has to test. Returns the entry's share and its first
/// pair slot.
// qual:allow(test_quality, untested) reason: "reads and writes GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn walk_pass(
    pass: Pass,
    (params, objects, visible, bounds): Reads<'_>,
    (walked, counts, next): Queues<'_>,
    pair_pass: bool,
) -> (Share, u32) {
    let sizing = pass.sizing;
    let tree = hierarchy(walked, pass.seeds_at);
    let region = sizing.room * ENTRY_WORDS;
    let regions_at = pass.pairs_at + sizing.pair_room * ENTRY_WORDS;
    let parity = (sizing.depth & 1) * region;
    gather::open(pass.lane, counts, sizing.depth);
    workgroup_barrier();
    let share = if pass.entry < gather::pass_count() && pass.entry < pass.cap {
        let at = regions_at + parity + pass.entry * ENTRY_WORDS;
        let queued = if sizing.depth > 0 {
            (walked.load(at), walked.load(at + 1))
        } else {
            seed_entry(
                (visible, tree),
                (pass.region_first, pass.seeds_at),
                pass.entry,
            )
        };
        let view = (pass.view, pass.lod_first);
        gather::visit_entry(queued, view, (params, objects, tree), bounds)
    } else {
        Share::idle(gather::no_visit(pass.view, pass.lod_first))
    };
    let offsets = gather::take(share);
    workgroup_barrier();
    if pass.lane == 0 {
        gather::claim((counts, next), sizing, pair_pass);
    }
    workgroup_barrier();
    let (child_slot, pair_slot) = gather::first_slots(offsets);
    let there = (regions_at + region - parity, sizing.room);
    gather::write_children(walked, share, there, child_slot);
    (share, pair_slot)
}

/// Visits entry `y · row · WORKGROUP + id` of pass `depth` (at most
/// [`CAP_FIELD`] of its count; see `walk_pass`) and appends the
/// instance with each member of a leaf's cut to the pairs, for the pair
/// pass of the first Hi-Z phase or of the triangle stream to test.
/// Bindings: see the module docs.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_meshlet_walk")]`.
// qual:allow(srp, max_parameters=9) reason: "one parameter per pass binding; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_meshlet_walk(i32)`"
#[allow(clippy::too_many_arguments)]
pub fn cs_main_meshlet_walk(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<MeshletParams>,
    #[gpu(uniform, group = 0, binding = 15)] walk: Uniform<MeshletWalk>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] visible: Storage<u32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] bounds: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 18)] walked: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 19)] counts: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 20)] next: Storage<AtomicU32, ReadWrite>,
) {
    let pass = load_pass(&params, &walk, id);
    let reads = (&params, &objects, &visible, &bounds);
    let (share, slot) = walk_pass(pass, reads, (&walked, &counts, &next), true);
    let tree = hierarchy(&walked, pass.seeds_at);
    let pairs = (pass.pairs_at, pass.sizing.pair_room);
    gather::write_pairs(&walked, (&bounds, tree), share, pairs, slot);
}

/// Entry `entry` of the first pass: listed instance `entry / seeds` (its
/// visible slot from `region_first`) with seed `entry % seeds` of the
/// seeds at tree word `seeds_at` (their count, then the nodes). The
/// clamp keeps the division from a panic path; the host never stages
/// a walk without a seed.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn seed_entry(
    (visible, tree): (&Storage<u32, 0, 2, ReadOnly>, Tree<'_>),
    (region_first, seeds_at): (u32, u32),
    entry: u32,
) -> (u32, u32) {
    let seeds = tree.tree_word(seeds_at);
    let seeds = if seeds > 0 { seeds } else { 1 };
    let instance = visible.load(region_first + entry / seeds);
    (instance, tree.tree_word(seeds_at + 1 + entry % seeds))
}
