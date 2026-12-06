//! Incremental fat-AABB synchronization, slot state transitions, and rebalance
//! helpers backing [`super::CullBvh`].

use glam::Vec3;

use super::arena::{BvhArena, NULL_NODE};
use super::bounds::{
    CullAabb, insert_sorted_unique, is_bounded_sphere, remove_sorted, same_sphere_bits,
};
use super::{CullSyncMode, CullSyncStats, CullUpdateOutcome};

/// Minimum sphere count above which high-churn incremental syncs (>50%
/// reinserted leaves) rebalance via a fresh `O(N log N)` median-split rebuild.
const BULK_REBUILD_MIN_LEN: usize = 64;

/// Minimum baseline slot count used when detecting 2× scene-load growth.
const GROWTH_BASELINE_MIN: usize = 16;

/// Internal per-slot residency state inside [`super::CullBvh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SlotState {
    /// Slot is not currently active in the BVH.
    Vacant,
    /// Finite non-negative sphere indexed at `leaf` inside `BvhArena`.
    Bounded { leaf: u32 },
    /// Non-finite or negative-radius sphere kept in `fail_open_slots`.
    FailOpen,
}

/// Borrowed mutable view over [`super::CullBvh`]'s backing tables.
pub(super) struct BvhTables<'a> {
    /// Iterative fat-AABB node arena.
    pub(super) arena: &'a mut BvhArena,
    /// Per-slot state table.
    pub(super) slots: &'a mut Vec<SlotState>,
    /// Per-slot exact `(center, radius)` sphere table.
    pub(super) spheres: &'a mut Vec<(Vec3, f32)>,
    /// Sorted unique fail-open slot list.
    pub(super) fail_open: &'a mut Vec<u32>,
}

/// Rebuilds `tables` from `input` in `O(N log N)`.
pub(super) fn rebuild_storage(tables: &mut BvhTables<'_>, input: &[(Vec3, f32)]) {
    let run = |t: &mut BvhTables<'_>| {
        t.spheres.clear();
        t.spheres.extend_from_slice(input);
        t.slots.clear();
        t.slots.resize(input.len(), SlotState::Vacant);
        t.fail_open.clear();

        let mut items: Vec<(u32, CullAabb, Vec3)> = Vec::with_capacity(input.len());
        let mut leaf_for_slot = vec![NULL_NODE; input.len()];
        for (idx, &(center, radius)) in input.iter().enumerate() {
            let slot = idx as u32;
            if is_bounded_sphere(center, radius) {
                items.push((slot, CullAabb::from_sphere_fat(center, radius), center));
            } else {
                t.slots[idx] = SlotState::FailOpen;
                t.fail_open.push(slot);
            }
        }
        t.arena.rebuild_bulk(&mut items, &mut leaf_for_slot);
        for (idx, &leaf) in leaf_for_slot.iter().enumerate() {
            if leaf != NULL_NODE {
                t.slots[idx] = SlotState::Bounded { leaf };
            }
        }
    };
    run(tables);
}

/// Performs a full bulk rebuild on `tables` and returns [`CullSyncStats`].
#[must_use]
pub(super) fn reset_and_bulk_stats(
    tables: &mut BvhTables<'_>,
    input: &[(Vec3, f32)],
) -> CullSyncStats {
    let run = |t: &mut BvhTables<'_>| {
        let removed = if input.is_empty() {
            t.arena.leaf_count + t.fail_open.len()
        } else {
            0
        };
        rebuild_storage(t, input);
        CullSyncStats {
            mode: CullSyncMode::BulkRebuild,
            inserted: input.len(),
            updated_in_place: 0,
            reinserted: 0,
            removed,
            unchanged: 0,
        }
    };
    run(tables)
}

/// Empty incremental [`CullSyncStats`] initialized with `removed` count.
#[must_use]
pub(super) const fn incremental_stats(removed: usize) -> CullSyncStats {
    CullSyncStats {
        mode: CullSyncMode::Incremental,
        inserted: 0,
        updated_in_place: 0,
        reinserted: 0,
        removed,
        unchanged: 0,
    }
}

/// Dense slice sync helper backing [`super::CullBvh::sync_spheres`].
#[must_use]
pub(super) fn sync_dense_tables(
    tables: &mut BvhTables<'_>,
    spheres: &[(Vec3, f32)],
) -> CullSyncStats {
    let run = |t: &mut BvhTables<'_>| {
        let bvh_empty = t.arena.leaf_count == 0 && t.fail_open.is_empty();
        if bvh_empty
            || spheres.is_empty()
            || spheres.len() >= t.slots.len().max(GROWTH_BASELINE_MIN) * 2
        {
            return reset_and_bulk_stats(t, spheres);
        }
        let mut stats = incremental_stats(truncate_tail(t, spheres.len()));
        for (idx, &(center, radius)) in spheres.iter().enumerate() {
            record_outcome(&mut stats, upsert_slot(t, idx as u32, center, radius));
        }
        maybe_rebalance(t, spheres, &mut stats);
        stats
    };
    run(tables)
}

/// Dirty-slot sync helper backing [`super::CullBvh::sync_spheres_changed`].
#[must_use]
pub(super) fn sync_dirty_tables(
    tables: &mut BvhTables<'_>,
    spheres: &[(Vec3, f32)],
    dirty_slots: &[u32],
) -> CullSyncStats {
    let run = |t: &mut BvhTables<'_>| {
        let bvh_empty = t.arena.leaf_count == 0 && t.fail_open.is_empty();
        let high_dirty =
            dirty_slots.len() * 2 > spheres.len() && spheres.len() >= BULK_REBUILD_MIN_LEN;
        if bvh_empty || spheres.is_empty() || high_dirty {
            return reset_and_bulk_stats(t, spheres);
        }
        let old_len = t.slots.len();
        let mut stats = incremental_stats(truncate_tail(t, spheres.len()));
        for (idx, &(center, radius)) in spheres.iter().enumerate().skip(old_len) {
            record_outcome(&mut stats, upsert_slot(t, idx as u32, center, radius));
        }
        let overlap_len = old_len.min(spheres.len());
        for &slot in dirty_slots {
            let idx = slot as usize;
            if idx < overlap_len {
                let (center, radius) = spheres[idx];
                record_outcome(&mut stats, upsert_slot(t, slot, center, radius));
            }
        }
        stats.unchanged = overlap_len.saturating_sub(stats.updated_in_place + stats.reinserted);
        maybe_rebalance(t, spheres, &mut stats);
        stats
    };
    run(tables)
}

/// Inserts or updates a single slot inside `tables`.
pub(super) fn upsert_slot(
    tables: &mut BvhTables<'_>,
    slot: u32,
    center: Vec3,
    radius: f32,
) -> CullUpdateOutcome {
    let run = |t: &mut BvhTables<'_>| {
        let idx = slot as usize;
        if idx >= t.slots.len() {
            let new_len = idx + 1;
            t.slots.resize(new_len, SlotState::Vacant);
            t.spheres.resize(new_len, (Vec3::ZERO, 0.0));
        }
        let prev_state = t.slots[idx];
        let prev_sphere = t.spheres[idx];
        let bounded = is_bounded_sphere(center, radius);
        match prev_state {
            SlotState::Vacant => {
                t.spheres[idx] = (center, radius);
                t.slots[idx] = if bounded {
                    let leaf = t
                        .arena
                        .insert_leaf(slot, CullAabb::from_sphere_fat(center, radius));
                    SlotState::Bounded { leaf }
                } else {
                    insert_sorted_unique(t.fail_open, slot);
                    SlotState::FailOpen
                };
                CullUpdateOutcome::Inserted
            }
            SlotState::Bounded { leaf } => {
                upsert_existing_bounded(t, slot, leaf, prev_sphere, (center, radius))
            }
            SlotState::FailOpen => {
                upsert_existing_fail_open(t, slot, prev_sphere, (center, radius))
            }
        }
    };
    run(tables)
}

/// Updates a slot that previously resided at `leaf` inside `BvhArena`.
pub(super) fn upsert_existing_bounded(
    tables: &mut BvhTables<'_>,
    slot: u32,
    leaf: u32,
    prev_sphere: (Vec3, f32),
    next_sphere: (Vec3, f32),
) -> CullUpdateOutcome {
    let run = |t: &mut BvhTables<'_>| {
        if same_sphere_bits(prev_sphere, next_sphere) {
            return CullUpdateOutcome::Unchanged;
        }
        let idx = slot as usize;
        let (center, radius) = next_sphere;
        t.spheres[idx] = next_sphere;
        if is_bounded_sphere(center, radius) {
            let tight = CullAabb::from_sphere_tight(center, radius);
            if t.arena.leaf_contains(leaf, &tight) {
                return CullUpdateOutcome::UpdatedInPlace;
            }
            t.arena.remove_leaf(leaf);
            let new_leaf = t
                .arena
                .insert_leaf(slot, CullAabb::from_sphere_fat(center, radius));
            t.slots[idx] = SlotState::Bounded { leaf: new_leaf };
        } else {
            t.arena.remove_leaf(leaf);
            insert_sorted_unique(t.fail_open, slot);
            t.slots[idx] = SlotState::FailOpen;
        }
        CullUpdateOutcome::Reinserted
    };
    run(tables)
}

/// Updates a slot that previously resided in `fail_open_slots`.
pub(super) fn upsert_existing_fail_open(
    tables: &mut BvhTables<'_>,
    slot: u32,
    prev_sphere: (Vec3, f32),
    next_sphere: (Vec3, f32),
) -> CullUpdateOutcome {
    let run = |t: &mut BvhTables<'_>| {
        if same_sphere_bits(prev_sphere, next_sphere) {
            return CullUpdateOutcome::Unchanged;
        }
        let idx = slot as usize;
        let (center, radius) = next_sphere;
        t.spheres[idx] = next_sphere;
        if is_bounded_sphere(center, radius) {
            remove_sorted(t.fail_open, slot);
            let leaf = t
                .arena
                .insert_leaf(slot, CullAabb::from_sphere_fat(center, radius));
            t.slots[idx] = SlotState::Bounded { leaf };
            CullUpdateOutcome::Reinserted
        } else {
            CullUpdateOutcome::UpdatedInPlace
        }
    };
    run(tables)
}

/// Removes `slot` from `tables` when present.
pub(super) fn remove_slot(tables: &mut BvhTables<'_>, slot: u32) -> bool {
    let run = |t: &mut BvhTables<'_>| {
        let idx = slot as usize;
        let Some(&state) = t.slots.get(idx) else {
            return false;
        };
        if state == SlotState::Vacant {
            return false;
        }
        t.slots[idx] = SlotState::Vacant;
        match state {
            SlotState::Bounded { leaf } => t.arena.remove_leaf(leaf),
            SlotState::FailOpen => remove_sorted(t.fail_open, slot),
            SlotState::Vacant => {}
        }
        true
    };
    run(tables)
}

/// Removes active slots in `new_len..slots.len()` and truncates the tables.
pub(super) fn truncate_tail(tables: &mut BvhTables<'_>, new_len: usize) -> usize {
    let run = |t: &mut BvhTables<'_>| {
        if t.slots.len() <= new_len {
            return 0;
        }
        let mut removed = 0;
        for slot in new_len..t.slots.len() {
            if remove_slot(t, slot as u32) {
                removed += 1;
            }
        }
        t.slots.truncate(new_len);
        t.spheres.truncate(new_len);
        removed
    };
    run(tables)
}

/// Triggers a median-split rebuild if >50% of a non-trivial scene reinserted.
pub(super) fn maybe_rebalance(
    tables: &mut BvhTables<'_>,
    input: &[(Vec3, f32)],
    stats: &mut CullSyncStats,
) {
    let run = |t: &mut BvhTables<'_>, out_stats: &mut CullSyncStats| {
        if out_stats.reinserted * 2 > input.len() && input.len() >= BULK_REBUILD_MIN_LEN {
            rebuild_storage(t, input);
            out_stats.mode = CullSyncMode::BulkRebuild;
        }
    };
    run(tables, stats);
}

/// Increments the matching counter on `stats` for `outcome`.
pub(super) fn record_outcome(stats: &mut CullSyncStats, outcome: CullUpdateOutcome) {
    match outcome {
        CullUpdateOutcome::Inserted => stats.inserted += 1,
        CullUpdateOutcome::Unchanged => stats.unchanged += 1,
        CullUpdateOutcome::UpdatedInPlace => stats.updated_in_place += 1,
        CullUpdateOutcome::Reinserted => stats.reinserted += 1,
    }
}
