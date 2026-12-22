//! The walk buffer's layout and the pass records of one frame's walk.

use super::super::{WORD_BYTES, WORKGROUP};

/// Words of one queue entry and of one pair (the kernel's `ENTRY_WORDS`).
pub(super) const ENTRY_WORDS: u32 = 2;
/// Queue regions: the pass's entries and the next pass's.
const REGIONS: u32 = 2;
/// Bytes of one pass record.
pub(super) const WALK_BYTES: u64 = std::mem::size_of::<WalkParams>() as u64;

/// One pass record, laid out like the kernel's `MeshletWalk`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct WalkParams {
    /// Workgroups per row of a pass's dispatch.
    pub(super) row: u32,
    /// Entries one queue region holds.
    pub(super) room: u32,
    /// The pass: its depth below the seeds, the word of its count, its
    /// dispatch record.
    pub(super) depth: u32,
    /// The walk's depths: the index of the pair pass.
    pub(super) passes: u32,
    /// First word of the pairs in the walk buffer, past the hierarchy;
    /// the queue regions follow the pairs.
    pub(super) pairs_at: u32,
    /// Word of the seed count in the hierarchy (at the walk buffer's head).
    pub(super) seeds_at: u32,
    /// Pairs the walk buffer holds.
    pub(super) pair_room: u32,
    /// Most entries the pass visits.
    pub(super) cap: u32,
}

/// The walk buffer's layout and the dispatches of one frame's walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct WalkPlan {
    /// Every pass record but the pass and its cap.
    pub(super) record: WalkParams,
    /// Words of the walk buffer.
    pub(super) words: u32,
}

/// The walk of a culler region of `region` slots over a hierarchy whose
/// walk passes take `widths` entries per instance at most (the seeds',
/// then each depth's below), with `clusters` clusters, `hierarchy` words
/// (`DagTree::words`, at the walk buffer's head) and its seeds at word
/// `seeds_at`, at most `rows` workgroups per row (the device's limit per
/// dimension, or the gate's lower one) and `group_limit` rows; [`None`]
/// when the walk buffer passes `max_bytes` or `u32` words, or a pass's
/// dispatch the rows.
pub(super) fn walk_plan(
    region: u32,
    (widths, clusters, (seeds_at, hierarchy)): (&[u32], u32, (u32, u32)),
    (rows, group_limit): (u32, u32),
    max_bytes: u64,
) -> Option<WalkPlan> {
    let passes = u32::try_from(widths.len())
        .ok()
        .filter(|&passes| passes > 0)?;
    let widest = widths.iter().copied().max()?;
    let room = region.checked_mul(widest)?;
    let pair_room = region.checked_mul(clusters)?;
    let pairs_at = hierarchy;
    let regions_at = pairs_at.checked_add(pair_room.checked_mul(ENTRY_WORDS)?)?;
    let words = regions_at.checked_add(room.checked_mul(REGIONS * ENTRY_WORDS)?)?;
    let fits = u64::from(words) * WORD_BYTES <= max_bytes;
    let groups = room.max(pair_room).div_ceil(WORKGROUP);
    let row = groups.clamp(1, rows.max(1));
    let dispatchable = groups.div_ceil(row) <= group_limit;
    let record = WalkParams {
        row,
        room,
        depth: 0,
        passes,
        pairs_at,
        seeds_at,
        pair_room,
        cap: room,
    };
    (fits && dispatchable).then_some(WalkPlan { record, words })
}

/// The pass records of `plan`: one per depth, capped at a queue region,
/// then the pair pass's, capped at the pairs.
pub(super) fn walk_records(plan: &WalkPlan) -> Vec<WalkParams> {
    let passes = plan.record.passes;
    (0..=passes)
        .map(|depth| {
            let mut record = plan.record;
            record.depth = depth;
            if depth == passes {
                record.cap = record.pair_room;
            }
            record
        })
        .collect()
}
