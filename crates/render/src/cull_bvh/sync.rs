//! Slot transitions, dense / dirty synchronization, and the rebalance policy
//! backing [`super::CullBvh`].
//!
//! Every tree edit (leaf insert or removal) adds one to `CullBvh::churn`.
//! Once churn exceeds twice the indexed leaf count, the tree is rebuilt with
//! a median split over the current spheres, which also re-tightens the fat
//! boxes. A full rebuild costs `O(N log N)` and happens at most once per
//! `~N` reinsertions, so the cost per reinsertion stays `O(log N)`. One
//! policy covers [`super::CullBvh::upsert`], [`super::CullBvh::remove`],
//! and both sync paths (#239 R-04).

use glam::Vec3;

use super::arena::NULL_NODE;
use super::bounds::{CullAabb, indexable_fat_aabb, same_sphere_bits};
use super::slots::SlotState;
use super::traverse::BuildItem;
use super::{CullBvh, CullSyncStats, CullUpdateOutcome};

/// Scene size below which no automatic bulk rebuild is triggered by a
/// high dirty ratio, and the floor of the rebalance churn budget.
pub(super) const BULK_REBUILD_MIN_LEN: usize = 64;

/// Minimum baseline slot count used when detecting 2× scene-load growth.
const GROWTH_BASELINE_MIN: usize = 16;

/// Advances the mutation epoch (see [`super::CullBvh::epoch`]).
pub(super) fn bump_epoch(bvh: &mut CullBvh) {
    bvh.epoch = bvh.epoch.wrapping_add(1);
}

/// Indexes `slot` (currently vacant) under `fat`, or lists it unindexed.
fn place(bvh: &mut CullBvh, slot: u32, fat: Option<CullAabb>) {
    let Some(fat) = fat else {
        bvh.slots.push_unindexed(slot);
        return;
    };
    let leaf = bvh.arena.insert_leaf(slot, fat);
    bvh.slots.states[slot as usize] = SlotState::Indexed { leaf };
    bvh.churn += 1;
}

/// Unlinks `slot` from the tree or the unindexed list and marks it vacant.
fn detach(bvh: &mut CullBvh, slot: u32, state: SlotState) {
    match state {
        SlotState::Indexed { leaf } => {
            let removed = bvh.arena.remove_leaf(leaf);
            debug_assert!(removed, "slot {slot} pointed at a non-leaf node {leaf}");
            bvh.churn += 1;
        }
        SlotState::Unindexed { pos } => bvh.slots.swap_remove_unindexed(pos),
        SlotState::Vacant => {}
    }
    bvh.slots.states[slot as usize] = SlotState::Vacant;
}

/// Inserts or updates one slot (no epoch bump, no rebalance check).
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

/// Removes `slot` when active (no epoch bump, no rebalance check).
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

/// Builds the tree from `items` and records each slot's leaf; resets churn.
fn finish_bulk(bvh: &mut CullBvh, items: &mut [BuildItem]) {
    let mut leaves = vec![NULL_NODE; bvh.slots.states.len()];
    bvh.arena.rebuild_bulk(items, &mut leaves);
    for (state, leaf) in bvh.slots.states.iter_mut().zip(leaves) {
        if leaf != NULL_NODE {
            *state = SlotState::Indexed { leaf };
        }
    }
    bvh.churn = 0;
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

/// Rebuilds only the tree from the currently indexed slots, re-fitting each
/// fat box around the slot's current sphere.
fn rebuild_tree_from_slots(bvh: &mut CullBvh) {
    let mut items = Vec::with_capacity(bvh.arena.leaf_count);
    for slot in 0..bvh.slots.states.len() as u32 {
        let SlotState::Indexed { .. } = bvh.slots.states[slot as usize] else {
            continue;
        };
        let (center, radius) = bvh.slots.spheres[slot as usize];
        match indexable_fat_aabb(center, radius) {
            Some(fat) => items.push((slot, fat, center)),
            None => bvh.slots.push_unindexed(slot),
        }
    }
    finish_bulk(bvh, &mut items);
}

/// Applies the churn policy: rebuilds once tree edits since the last build
/// exceed twice the indexed leaf count (floor [`BULK_REBUILD_MIN_LEN`]).
pub(super) fn rebalance_if_degraded(bvh: &mut CullBvh) -> bool {
    let budget = 2 * bvh.arena.leaf_count.max(BULK_REBUILD_MIN_LEN);
    let degraded = bvh.churn > budget;
    if degraded {
        rebuild_tree_from_slots(bvh);
    }
    degraded
}

/// Adds one per-slot `outcome` to `stats`.
fn record(stats: &mut CullSyncStats, outcome: CullUpdateOutcome) {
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
pub(crate) fn sync_dense_with(
    bvh: &mut CullBvh,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> CullSyncStats {
    bump_epoch(bvh);
    let growth = len >= bvh.slots.states.len().max(GROWTH_BASELINE_MIN) * 2;
    if bvh.is_empty() || len == 0 || growth {
        return bulk_sync(bvh, len, sphere_at);
    }
    let mut stats = CullSyncStats::incremental(truncate_tail(bvh, len), bvh.epoch);
    for slot in 0..len {
        let (center, radius) = sphere_at(slot);
        record(&mut stats, upsert(bvh, slot as u32, center, radius));
    }
    stats.rebalanced = rebalance_if_degraded(bvh);
    stats
}

/// Dirty-slot synchronization (see [`CullBvh::sync_spheres_changed`]).
pub(crate) fn sync_dirty_with(
    bvh: &mut CullBvh,
    len: usize,
    dirty_slots: &[u32],
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> CullSyncStats {
    bump_epoch(bvh);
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
        record(&mut stats, upsert(bvh, slot, center, radius));
        examined += 1;
    }
    for slot in overlap..len {
        let (center, radius) = sphere_at(slot);
        record(&mut stats, upsert(bvh, slot as u32, center, radius));
    }
    stats.skipped = overlap - examined.min(overlap);
    stats.rebalanced = rebalance_if_degraded(bvh);
    stats
}

/// Whether `bvh` holds exactly `sphere_at(0..len)` bit-for-bit: every slot
/// below `len` is active with identical sphere bits and nothing else is
/// active. `O(N)`.
pub(crate) fn matches_with(
    bvh: &CullBvh,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> bool {
    let sized = bvh.slots.states.len() == len && bvh.active_len() == len;
    sized && (0..len).all(|slot| same_sphere_bits(bvh.slots.spheres[slot], sphere_at(slot)))
}

/// Whether the sync token `epoch` still describes `bvh` for a scene of `len`
/// slots: no mutation since that sync and the same slot count. Debug builds
/// also verify the contents bit-for-bit against `sphere_at`.
pub(crate) fn synced_with(
    bvh: &CullBvh,
    epoch: u64,
    len: usize,
    sphere_at: impl Fn(usize) -> (Vec3, f32),
) -> bool {
    let fresh = bvh.epoch == epoch && bvh.slots.states.len() == len && bvh.active_len() == len;
    debug_assert!(
        !fresh || matches_with(bvh, len, sphere_at),
        "sync token is fresh but the spheres differ from the synced input; resync after mutating it"
    );
    fresh
}
