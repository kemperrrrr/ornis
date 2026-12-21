//! The dispatch records of the walk passes: the workgroups of a pass over
//! its entries, and their growth by each range of slots, so the producers
//! of a pass's entries size its dispatch themselves.

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;

use super::DISPATCH_WORDS;
use crate::WORKGROUP;

/// The workgroups of a walk pass over `count` entries, at most `row` per
/// row (at least one): `(x, y)` of its dispatch record, `x · y`
/// workgroups of [`WORKGROUP`] invocations covering every entry. The
/// clamp keeps the division from a panic path: its call would link the
/// dependency closure into the meshlet culling's module, whose entries'
/// uniform struct ids clash with this crate's.
#[must_use]
#[inline(always)]
pub fn walk_dispatch(count: u32, row: u32) -> (u32, u32) {
    let row = if row > 0 { row } else { 1 };
    let groups = count.div_ceil(WORKGROUP);
    let x = if groups < row { groups } else { row };
    (x, groups.div_ceil(row))
}

/// What entries `slot..slot + count` of a pass add to its dispatch record
/// (`x`, `y`, `z`), positions capped at `cap`, `row` workgroups per row:
/// the growth of [`walk_dispatch`] from `slot` to `slot + count`, and `z`
/// from `0` to `1` for the entries from slot `0`. [`walk_dispatch`] only
/// grows with the count, and a pass's ranges tile its slots from `0`, so
/// the additions of every range, in any order, sum to `walk_dispatch` of
/// the pass's capped count and a `z` of `1` — or all `0` for no entries:
/// the producers size the dispatch with relaxed atomic adds alone, and
/// none waits for the others (see [`grow_dispatch`]).
#[must_use]
#[inline(always)]
pub fn dispatch_growth(slot: u32, count: u32, cap: u32, row: u32) -> (u32, u32, u32) {
    let end = slot + count;
    let start = if slot < cap { slot } else { cap };
    let end = if end < cap { end } else { cap };
    let (x0, y0) = walk_dispatch(start, row);
    let (x1, y1) = walk_dispatch(end, row);
    let z = if slot == 0 && count > 0 { 1 } else { 0 };
    (x1 - x0, y1 - y0, z)
}

/// Adds the [`dispatch_growth`] of entries `slot..slot + count` to
/// dispatch record `record` of `dispatch` (zeroed by the host before the
/// walk): one atomic add per word that grows, none for a range within the
/// workgroups the ranges before it opened — most of them.
#[inline(always)]
pub fn grow_dispatch<const GROUP: u32, const BINDING: u32>(
    dispatch: &Storage<AtomicU32, GROUP, BINDING, ReadWrite>,
    record: u32,
    (slot, count): (u32, u32),
    (cap, row): (u32, u32),
) {
    let (x, y, z) = dispatch_growth(slot, count, cap, row);
    let at = record * DISPATCH_WORDS;
    if x > 0 {
        dispatch.atomic_add(at, x);
    }
    if y > 0 {
        dispatch.atomic_add(at + 1, y);
    }
    if z > 0 {
        dispatch.atomic_add(at + 2, z);
    }
}
