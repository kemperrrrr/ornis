//! The workgroup gather of a walk pass (see the `walk` module docs): each
//! invocation counts what its entry queues and finds into the workgroup's
//! words, one invocation takes the workgroup's slots with one global add
//! per queue, and each invocation writes its entries from its share of
//! them.

use ornis_gpu_cluster_lod::walk::{Children, Hierarchy, expand_node, grow_dispatch};
use ornis_gpu_cluster_lod::{LOD_WORDS, LodView, cut_miss, load_lod};
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::WorkgroupAtomicU32;

use super::{CONTAINED_BIT, ENTRY_WORDS, OUTSIDE, Tree, Visit, node_frustum};
use crate::geometry::Model;
use crate::{MeshletParams, RECORD_WORDS, load_model};

/// Workgroup word of the pass's count, read once per workgroup.
const COUNT_WORD: u32 = 0;
/// Workgroup word of the children the workgroup's entries queue.
const CHILDREN_WORD: u32 = 1;
/// Workgroup word of the pairs the workgroup's entries find.
const PAIRS_WORD: u32 = 2;
/// Workgroup word of the workgroup's first slot in the next pass's region.
const CHILD_BASE_WORD: u32 = 3;
/// Workgroup word of the workgroup's first slot in the pairs.
const PAIR_BASE_WORD: u32 = 4;
/// Members of a leaf whose verdicts [`Share::hits`] keeps; a later member
/// (a group past the usual size) is tested again when written.
const MASKED_MEMBERS: u32 = 32;

/// What one entry queues and finds, gathered before any is written.
#[derive(Clone, Copy)]
pub(super) struct Share {
    /// The entry's instance and view.
    pub(super) visit: Visit,
    /// The instance word its children queue with (`CONTAINED_BIT` and the
    /// `PerObject` index).
    pub(super) instance: u32,
    /// An inner node's children.
    pub(super) children: Children,
    /// A leaf's members.
    pub(super) members: Children,
    /// Bit `member` set for each of the first [`MASKED_MEMBERS`] members in
    /// the cut.
    pub(super) hits: u32,
    /// The members in the cut.
    pub(super) hit_count: u32,
}

impl Share {
    /// An entry that queues and finds nothing.
    #[inline(always)]
    pub(super) fn idle(visit: Visit) -> Self {
        let none = Children { first: 0, count: 0 };
        Self {
            visit,
            instance: 0,
            children: none,
            members: none,
            hits: 0,
            hit_count: 0,
        }
    }
}

/// Opens the workgroup's gather: invocation `0` zeroes the totals and reads
/// count word `depth` once for the workgroup (an atomic read: one per
/// workgroup, not one per invocation). The caller's barrier follows.
#[inline(always)]
pub(super) fn open(lane: u32, counts: &Storage<AtomicU32, 0, 19, ReadWrite>, depth: u32) {
    if lane == 0 {
        WorkgroupAtomicU32::store(CHILDREN_WORD, 0);
        WorkgroupAtomicU32::store(PAIRS_WORD, 0);
        WorkgroupAtomicU32::store(COUNT_WORD, counts.atomic_add(depth, 0));
    }
}

/// The pass's count [`open`] read (after the barrier).
#[inline(always)]
pub(super) fn pass_count() -> u32 {
    WorkgroupAtomicU32::load(COUNT_WORD)
}

/// Whether member `meshlet` of the visited instance is in its LOD cut, as
/// `cs_main_meshlet`'s LOD test decides.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
fn in_cut(visit: Visit, bounds: &Storage<f32, 0, 5, ReadOnly>, meshlet: u32) -> bool {
    let lod = load_lod(bounds, visit.lod_first + meshlet * LOD_WORDS);
    cut_miss(visit.model, lod, visit.view) <= 0.0
}

/// Tests each member of a leaf (none for an inner node) for the cut: the
/// [`Share::hits`] mask and the count.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn leaf_hits(
    visit: Visit,
    members: Children,
    (bounds, tree): (&Storage<f32, 0, 5, ReadOnly>, Tree<'_>),
) -> (u32, u32) {
    let mut hits = 0;
    let mut count = 0;
    let mut member = 0;
    while member < members.count {
        if in_cut(visit, bounds, tree.tree_word(members.first + member)) {
            count += 1;
            if member < MASKED_MEMBERS {
                hits |= 1 << member;
            }
        }
        member += 1;
    }
    (hits, count)
}

/// Adds the entry's children and pairs to the workgroup's totals: its
/// offsets from the workgroup's first slots. The caller's barrier follows.
#[inline(always)]
pub(super) fn take(share: Share) -> (u32, u32) {
    let children = if share.children.count > 0 {
        WorkgroupAtomicU32::add(CHILDREN_WORD, share.children.count)
    } else {
        0
    };
    let pairs = if share.hit_count > 0 {
        WorkgroupAtomicU32::add(PAIRS_WORD, share.hit_count)
    } else {
        0
    };
    (children, pairs)
}

/// The pass's sizing: its depth, the walk's passes, the region's and the
/// pairs' room, the workgroups per row.
#[derive(Clone, Copy)]
pub(super) struct Sizing {
    pub(super) depth: u32,
    pub(super) passes: u32,
    pub(super) room: u32,
    pub(super) pair_room: u32,
    pub(super) row: u32,
}

/// Takes the workgroup's slots (invocation `0`, between the barriers): one
/// global add for its children (count word `depth + 1`) and one for its
/// pairs (count word `passes`), each growing the dispatch record of the
/// pass it queues for by the workgroups its range opens — the next pass's
/// in the other parity's buffer, the pair pass's (record `passes`) in the
/// counts, but only with a `pair_pass` to follow: the drawing walk counts
/// the pairs it finds and writes none. The workgroups' ranges tile the
/// slots from `0` as the invocations' did, so the records still end
/// exactly sized.
#[inline(always)]
pub(super) fn claim(
    (counts, next): (
        &Storage<AtomicU32, 0, 19, ReadWrite>,
        &Storage<AtomicU32, 0, 20, ReadWrite>,
    ),
    sizing: Sizing,
    pair_pass: bool,
) {
    let children = WorkgroupAtomicU32::load(CHILDREN_WORD);
    let pairs = WorkgroupAtomicU32::load(PAIRS_WORD);
    let mut child_base = 0;
    if children > 0 {
        child_base = counts.atomic_add(sizing.depth + 1, children);
        let queued = (child_base, children);
        grow_dispatch(next, sizing.depth + 1, queued, (sizing.room, sizing.row));
    }
    let mut pair_base = 0;
    if pairs > 0 {
        pair_base = counts.atomic_add(sizing.passes, pairs);
        if pair_pass {
            let found = (pair_base, pairs);
            grow_dispatch(counts, sizing.passes, found, (sizing.pair_room, sizing.row));
        }
    }
    WorkgroupAtomicU32::store(CHILD_BASE_WORD, child_base);
    WorkgroupAtomicU32::store(PAIR_BASE_WORD, pair_base);
}

/// The entry's first slots (after the second barrier): the workgroup's
/// [`claim`]ed ones plus its offsets from [`take`].
// qual:allow(test_quality, untested) reason: "reads workgroup memory; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn first_slots((children, pairs): (u32, u32)) -> (u32, u32) {
    (
        WorkgroupAtomicU32::load(CHILD_BASE_WORD) + children,
        WorkgroupAtomicU32::load(PAIR_BASE_WORD) + pairs,
    )
}

/// Writes the entry's children from slot `slot` of the next pass's region
/// (from word `region`, `room` entries), each with the entry's instance
/// word; a slot past the room is dropped rather than written past it,
/// which the host's room rules out.
// qual:allow(test_quality, untested) reason: "writes GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn write_children(
    walked: &Storage<u32, 0, 18, ReadWrite>,
    share: Share,
    (region, room): (u32, u32),
    slot: u32,
) {
    let mut child = 0;
    while child < share.children.count {
        if slot + child < room {
            let at = region + (slot + child) * ENTRY_WORDS;
            walked.store(at, share.instance);
            walked.store(at + 1, share.children.first + child);
        }
        child += 1;
    }
}

/// Whether member `member` of the entry's leaf, meshlet `meshlet`, is in
/// the instance's cut: its bit of [`Share::hits`], or tested again past
/// [`MASKED_MEMBERS`].
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn member_hit(
    share: Share,
    bounds: &Storage<f32, 0, 5, ReadOnly>,
    member: u32,
    meshlet: u32,
) -> bool {
    if member < MASKED_MEMBERS {
        return (share.hits >> member) & 1 != 0;
    }
    in_cut(share.visit, bounds, meshlet)
}

/// Writes the entry's pairs (the instance with each member in its cut)
/// from slot `slot` of the pairs (from word `at`, `room` of them); a slot
/// past the room is dropped as in [`write_children`].
// qual:allow(test_quality, untested) reason: "reads and writes GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn write_pairs(
    walked: &Storage<u32, 0, 18, ReadWrite>,
    (bounds, tree): (&Storage<f32, 0, 5, ReadOnly>, Tree<'_>),
    share: Share,
    (at, room): (u32, u32),
    slot: u32,
) {
    if share.hit_count == 0 {
        return;
    }
    let mut slot = slot;
    let mut member = 0;
    while member < share.members.count {
        let meshlet = tree.tree_word(share.members.first + member);
        if member_hit(share, bounds, member, meshlet) {
            if slot < room {
                walked.store(at + slot * ENTRY_WORDS, share.visit.object);
                walked.store(at + slot * ENTRY_WORDS + 1, meshlet);
            }
            slot += 1;
        }
        member += 1;
    }
}

/// Gathers entry `(word, node)` of the pass (see [`Share`]), writing
/// nothing: an entry whose node lies wholly outside the frustum
/// (`super::node_frustum`) or whose error surely does not show finds nothing;
/// else an inner node's children queue with the entry's frustum verdict,
/// and a leaf's members are tested for the cut.
// qual:allow(test_quality, untested) reason: "reads GPU bindings; the device gate `tests/meshlet_cull_parity/dag_walk.rs` runs it"
#[inline(always)]
pub(super) fn visit_entry(
    (word, node): (u32, u32),
    (view, lod_first): (LodView, u32),
    (params, objects, tree): (
        &Uniform<MeshletParams, 0, 0>,
        &Storage<f32, 0, 1, ReadOnly>,
        Tree<'_>,
    ),
    bounds: &Storage<f32, 0, 5, ReadOnly>,
) -> Share {
    let object = word & (CONTAINED_BIT - 1);
    let model = load_model(objects, object * RECORD_WORDS);
    let visit = Visit {
        view,
        model,
        object,
        lod_first,
    };
    let contained = node_frustum(params, tree, (model, node), word & CONTAINED_BIT);
    if contained == OUTSIDE {
        return Share::idle(visit);
    }
    let expanded = expand_node((model, node, view), tree);
    let (hits, hit_count) = leaf_hits(visit, expanded.members, (bounds, tree));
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
// qual:allow(test_quality, untested) reason: "the visit of an invocation past the pass's count; only the device gate `tests/meshlet_cull_parity/dag_walk.rs` reaches it"
#[inline(always)]
pub(super) fn no_visit(view: LodView, lod_first: u32) -> Visit {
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
