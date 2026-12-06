//! Query execution over [`super::CullBvh`]: tree walk, exact tests for
//! unindexed slots, and ascending output without per-query allocation.

use glam::Vec3;

use crate::camera::Frustum;

use super::VisibilityVolume;
use super::arena::BvhArena;
use super::bounds::sphere_overlaps_query;
use super::slots::SlotTable;
use super::traverse::WalkEntry;

/// Output density (`slots / visible`) at or below which ascending order is
/// produced through a slot bitset (`O(N / 64 + K)`) instead of a
/// comparison sort (`O(K log K)`).
const BITSET_MAX_SPARSITY: usize = 32;

/// Reusable traversal stack and ordering bitset for [`super::CullBvh`] queries.
///
/// Keep one per thread (or per pass) and pass it to every `*_into` query
/// so steady-state frames allocate nothing.
#[derive(Debug, Clone, Default)]
pub struct CullScratch {
    /// Iterative DFS stack shared by frustum and sphere walks.
    pub(super) stack: Vec<WalkEntry>,
    /// One bit per slot, used to emit dense results in ascending order.
    pub(super) words: Vec<u64>,
    /// Result vectors parked when a batch query got fewer frustums than
    /// the previous one, so their allocations come back on regrowth.
    pub(super) spare: Vec<Vec<u32>>,
}

impl CullScratch {
    /// Empty scratch; buffers grow on first use and are then reused.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            stack: Vec::new(),
            words: Vec::new(),
            spare: Vec::new(),
        }
    }
}

/// Everything a query reads: the fat-AABB tree and the slot table.
#[derive(Clone, Copy)]
pub(super) struct TreeView<'a> {
    /// Fat-AABB hierarchy over the indexed slots.
    pub(super) arena: &'a BvhArena,
    /// Exact spheres and the unindexed list.
    pub(super) slots: &'a SlotTable,
}

/// Appends the unindexed slots that pass the exact `visible` test.
fn append_unindexed(slots: &SlotTable, out: &mut Vec<u32>, visible: impl Fn(Vec3, f32) -> bool) {
    out.extend(slots.unindexed.iter().copied().filter(|&slot| {
        let (center, radius) = slots.spheres[slot as usize];
        visible(center, radius)
    }));
}

/// Sorts the unique slots in `out` ascending: through a bitset over
/// `slot_count` slots when `out` is dense, otherwise with `sort_unstable`.
pub(super) fn sort_slots(out: &mut Vec<u32>, slot_count: usize, words: &mut Vec<u64>) {
    if out.len() * BITSET_MAX_SPARSITY < slot_count {
        out.sort_unstable();
        return;
    }
    words.clear();
    words.resize(slot_count.div_ceil(u64::BITS as usize), 0);
    for &slot in out.iter() {
        words[(slot / u64::BITS) as usize] |= 1_u64 << (slot % u64::BITS);
    }
    out.clear();
    for (word_idx, &word) in words.iter().enumerate() {
        let mut bits = word;
        while bits != 0 {
            out.push(word_idx as u32 * u64::BITS + bits.trailing_zeros());
            bits &= bits - 1;
        }
    }
}

/// Visible slots of `frustum`, ascending, into `out` (see
/// [`super::CullBvh::query_frustum_into`]).
pub(super) fn frustum_into(
    tree: TreeView<'_>,
    frustum: &Frustum,
    scratch: &mut CullScratch,
    out: &mut Vec<u32>,
) {
    out.clear();
    let spheres = &tree.slots.spheres;
    tree.arena
        .query_frustum(frustum, spheres, (&mut scratch.stack, out));
    let visible = |center, radius| frustum.sphere_visible(center, radius);
    append_unindexed(tree.slots, out, visible);
    sort_slots(out, spheres.len(), &mut scratch.words);
}

/// Slots overlapping the sphere `query`, ascending, into `out`.
pub(super) fn sphere_into(
    tree: TreeView<'_>,
    query: (Vec3, f32),
    scratch: &mut CullScratch,
    out: &mut Vec<u32>,
) {
    out.clear();
    let spheres = &tree.slots.spheres;
    tree.arena
        .query_sphere(query, spheres, (&mut scratch.stack, out));
    append_unindexed(tree.slots, out, |center, radius| {
        sphere_overlaps_query(center, radius, query.0, query.1)
    });
    sort_slots(out, spheres.len(), &mut scratch.words);
}

/// Dispatches `volume` to the frustum or sphere query.
pub(super) fn volume_into(
    tree: TreeView<'_>,
    volume: &VisibilityVolume,
    scratch: &mut CullScratch,
    out: &mut Vec<u32>,
) {
    match volume {
        VisibilityVolume::Frustum(frustum) => frustum_into(tree, frustum, scratch, out),
        VisibilityVolume::Sphere { center, radius } => {
            sphere_into(tree, (*center, *radius), scratch, out);
        }
    }
}

/// Resizes `outs` to `len` without dropping inner allocations: surplus
/// vectors move to `spare`, and new entries are drawn from it first.
fn fit_len(outs: &mut Vec<Vec<u32>>, len: usize, spare: &mut Vec<Vec<u32>>) {
    spare.extend(outs.drain(len.min(outs.len())..));
    let missing = len.saturating_sub(outs.len());
    outs.extend((0..missing).map(|_| spare.pop().unwrap_or_default()));
}

/// One ascending result per frustum, reusing the inner vectors of `outs`
/// (and those parked in `scratch` by an earlier, larger batch).
pub(super) fn frustums_into(
    tree: TreeView<'_>,
    frustums: &[Frustum],
    scratch: &mut CullScratch,
    outs: &mut Vec<Vec<u32>>,
) {
    fit_len(outs, frustums.len(), &mut scratch.spare);
    for (frustum, out) in frustums.iter().zip(outs.iter_mut()) {
        frustum_into(tree, frustum, scratch, out);
    }
}
