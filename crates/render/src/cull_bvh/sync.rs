//! Slot transitions, dense / dirty synchronization, and the incremental
//! optimizer backing [`super::CullBvh`].
//!
//! Tree quality is kept without full rebuilds (#337 F2). Insertions rotate
//! their path (see `rotate.rs`), and every tree edit (leaf insert or
//! removal) earns one credit; each [`EDITS_PER_OPTIMIZE`] credits buy one
//! round-robin reinsertion of an indexed leaf around its current sphere,
//! which also re-centres its fat box (Bullet `optimizeIncremental`). The
//! optimizer's cost is thus a fixed share of the edits the caller already
//! made, with no `O(N log N)` spike. One policy covers
//! [`super::CullBvh::upsert`], [`super::CullBvh::remove`], and both sync
//! paths (#239 R-04). A bulk rebuild happens only on a cold start, a 2×
//! dense growth, or a dirty sync touching more than half the slots.

use glam::Vec3;

use super::arena::NULL_NODE;
use super::bounds::{CullAabb, indexable_fat_aabb, same_sphere_bits};
use super::slots::SlotState;
use super::traverse::BuildItem;
use super::{CullBvh, CullSyncStats, CullUpdateOutcome};

/// Scene size below which no automatic bulk rebuild is triggered by a
/// high dirty ratio.
pub(super) const BULK_REBUILD_MIN_LEN: usize = 64;

/// Tree edits that pay for one optimizer reinsertion (itself two edits), so
/// the optimizer adds at most a quarter to the caller's edit cost.
pub(super) const EDITS_PER_OPTIMIZE: usize = 8;

/// Slots the optimizer examines per reinsertion before giving up, which
/// bounds its scan over vacant or unindexed slots.
const OPTIMIZE_SCAN: usize = 16;

/// Minimum baseline slot count used when detecting 2× scene-load growth.
const GROWTH_BASELINE_MIN: usize = 16;

/// Indexes `slot` (currently vacant) under `fat`, or lists it unindexed.
fn place(bvh: &mut CullBvh, slot: u32, fat: Option<CullAabb>) {
    let Some(fat) = fat else {
        bvh.slots.push_unindexed(slot);
        return;
    };
    let leaf = bvh.arena.insert_leaf(slot, fat);
    bvh.slots.states[slot as usize] = SlotState::Indexed { leaf };
    bvh.optimize_credit += 1;
}

/// Unlinks `slot` from the tree or the unindexed list and marks it vacant.
fn detach(bvh: &mut CullBvh, slot: u32, state: SlotState) {
    match state {
        SlotState::Indexed { leaf } => {
            let removed = bvh.arena.remove_leaf(leaf);
            debug_assert!(removed, "slot {slot} pointed at a non-leaf node {leaf}");
            bvh.optimize_credit += 1;
        }
        SlotState::Unindexed { pos } => bvh.slots.swap_remove_unindexed(pos),
        SlotState::Vacant => {}
    }
    bvh.slots.states[slot as usize] = SlotState::Vacant;
}

/// Inserts or updates one slot (no epoch bump, no optimizer pass).
pub(super) fn upsert(bvh: &mut CullBvh, slot: u32, center: Vec3, radius: f32) -> CullUpdateOutcome {
    bvh.slots.ensure_slot(slot);
    let idx = slot as usize;
    let state = bvh.slots.states[idx];
    if state != SlotState::Vacant && same_sphere_bits(bvh.slots.spheres[idx], (center, radius)) {
        return CullUpdateOutcome::Unchanged;
    }
    bvh.slots.spheres[idx] = (center, radius);
    let fat = indexable_fat_aabb(center, radius);
    let tight = CullAabb::from_sphere_tight(center, radius);
    match (state, fat) {
        (SlotState::Vacant, _) => {
            place(bvh, slot, fat);
            CullUpdateOutcome::Inserted
        }
        (SlotState::Indexed { leaf }, Some(_)) if bvh.arena.leaf_contains(leaf, &tight) => {
            CullUpdateOutcome::UpdatedInPlace
        }
        (SlotState::Unindexed { .. }, None) => CullUpdateOutcome::UpdatedInPlace,
        _ => {
            detach(bvh, slot, state);
            place(bvh, slot, fat);
            CullUpdateOutcome::Reinserted
        }
    }
}

/// Removes `slot` when active (no epoch bump, no optimizer pass).
pub(super) fn remove(bvh: &mut CullBvh, slot: u32) -> bool {
    let state = bvh.slots.state(slot);
    if state == SlotState::Vacant {
        return false;
    }
    detach(bvh, slot, state);
    true
}

/// Removes active slots in `new_len..` and truncates the tables; returns
/// the number of active slots removed.
fn truncate_tail(bvh: &mut CullBvh, new_len: usize) -> usize {
    let old_len = bvh.slots.states.len();
    let removed = (new_len..old_len)
        .filter(|&slot| remove(bvh, slot as u32))
        .count();
    bvh.slots.states.truncate(new_len);
    bvh.slots.spheres.truncate(new_len);
    removed
}

/// Builds the tree from `items` and records each slot's leaf; a fresh tree
/// owes the optimizer nothing.
fn finish_bulk(bvh: &mut CullBvh, items: &mut [BuildItem]) {
    let mut leaves = vec![NULL_NODE; bvh.slots.states.len()];
    bvh.arena.rebuild_bulk(items, &mut leaves);
    for (state, leaf) in bvh.slots.states.iter_mut().zip(leaves) {
        if leaf != NULL_NODE {
            *state = SlotState::Indexed { leaf };
        }
    }
    bvh.optimize_credit = 0;
}

/// Replaces every slot with `sphere_at(0..len)` and bulk-builds the tree.
pub(super) fn rebuild_from(
    bvh: &mut CullBvh,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) {
    bvh.slots.clear();
    bvh.slots.states.resize(len, SlotState::Vacant);
    let mut items = Vec::with_capacity(len);
    for slot in 0..len {
        let (center, radius) = sphere_at(slot);
        bvh.slots.spheres.push((center, radius));
        match indexable_fat_aabb(center, radius) {
            Some(fat) => items.push((slot as u32, fat, center)),
            None => bvh.slots.push_unindexed(slot as u32),
        }
    }
    finish_bulk(bvh, &mut items);
}

/// Advances the optimizer cursor to the next indexed slot, examining at
/// most [`OPTIMIZE_SCAN`] slots; returns the slot and its state.
fn next_indexed_slot(bvh: &mut CullBvh) -> Option<(u32, SlotState)> {
    let len = bvh.slots.states.len();
    for _ in 0..len.min(OPTIMIZE_SCAN) {
        let slot = bvh.optimize_cursor % len;
        bvh.optimize_cursor = slot + 1;
        let state = bvh.slots.states[slot];
        if let SlotState::Indexed { .. } = state {
            return Some((slot as u32, state));
        }
    }
    None
}

/// Reinserts the next indexed slot around its current sphere; `None` when
/// the scan found none.
fn reinsert_next(bvh: &mut CullBvh) -> Option<u32> {
    let (slot, state) = next_indexed_slot(bvh)?;
    let (center, radius) = bvh.slots.spheres[slot as usize];
    detach(bvh, slot, state);
    place(bvh, slot, indexable_fat_aabb(center, radius));
    Some(slot)
}

/// Spends the edit credit on round-robin reinsertions, one per
/// [`EDITS_PER_OPTIMIZE`] edits; returns how many leaves were reinserted.
/// The optimizer's own edits earn no credit.
pub(super) fn optimize_incremental(bvh: &mut CullBvh) -> usize {
    let credit = bvh.optimize_credit;
    let reinserted = (0..credit / EDITS_PER_OPTIMIZE)
        .filter_map(|_| reinsert_next(bvh))
        .count();
    bvh.optimize_credit = credit % EDITS_PER_OPTIMIZE;
    reinserted
}

/// Adds one per-slot `outcome` to `stats`.
fn tally_outcome(stats: &mut CullSyncStats, outcome: CullUpdateOutcome) {
    match outcome {
        CullUpdateOutcome::Inserted => stats.inserted += 1,
        CullUpdateOutcome::Unchanged => stats.unchanged += 1,
        CullUpdateOutcome::UpdatedInPlace => stats.updated_in_place += 1,
        CullUpdateOutcome::Reinserted => stats.reinserted += 1,
    }
}

/// Bulk rebuild over `sphere_at(0..len)` reported as [`super::CullSyncMode::BulkRebuild`].
fn bulk_sync(
    bvh: &mut CullBvh,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> CullSyncStats {
    let before = bvh.active_len();
    rebuild_from(bvh, len, sphere_at);
    CullSyncStats::bulk(before, bvh.active_len(), bvh.epoch)
}

/// Dense synchronization with `sphere_at(0..len)` (see [`CullBvh::sync_spheres`]).
pub(super) fn dense(
    bvh: &mut CullBvh,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> CullSyncStats {
    let growth = len >= bvh.slots.states.len().max(GROWTH_BASELINE_MIN) * 2;
    if bvh.is_empty() || len == 0 || growth {
        return bulk_sync(bvh, len, sphere_at);
    }
    let mut stats = CullSyncStats::incremental(truncate_tail(bvh, len), bvh.epoch);
    for slot in 0..len {
        let (center, radius) = sphere_at(slot);
        tally_outcome(&mut stats, upsert(bvh, slot as u32, center, radius));
    }
    stats.optimized = optimize_incremental(bvh);
    stats
}

/// Dirty-slot synchronization (see [`CullBvh::sync_spheres_changed`]).
pub(super) fn dirty(
    bvh: &mut CullBvh,
    len: usize,
    dirty_slots: &[u32],
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> CullSyncStats {
    let high_dirty = dirty_slots.len() * 2 > len && len >= BULK_REBUILD_MIN_LEN;
    if bvh.is_empty() || len == 0 || high_dirty {
        return bulk_sync(bvh, len, sphere_at);
    }
    let overlap = bvh.slots.states.len().min(len);
    let mut stats = CullSyncStats::incremental(truncate_tail(bvh, len), bvh.epoch);
    let mut examined = 0;
    for &slot in dirty_slots
        .iter()
        .filter(|&&slot| (slot as usize) < overlap)
    {
        let (center, radius) = sphere_at(slot as usize);
        tally_outcome(&mut stats, upsert(bvh, slot, center, radius));
        examined += 1;
    }
    for slot in overlap..len {
        let (center, radius) = sphere_at(slot);
        tally_outcome(&mut stats, upsert(bvh, slot as u32, center, radius));
    }
    stats.skipped = overlap - examined.min(overlap);
    stats.optimized = optimize_incremental(bvh);
    stats
}
