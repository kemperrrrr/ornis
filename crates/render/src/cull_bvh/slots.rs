//! Per-slot residency table of [`super::CullBvh`]: exact spheres, the leaf
//! that indexes each slot, and the unindexed list tested linearly per query.

use glam::Vec3;

use super::CullBvhError;
use super::arena::BvhArena;

/// Residency of one slot inside [`super::CullBvh`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SlotState {
    /// Slot is not currently active.
    Vacant,
    /// Sphere indexed by the tree at `leaf`.
    Indexed { leaf: u32 },
    /// Sphere the tree cannot bound (non-finite, negative radius, or beyond
    /// the indexable range), stored at `unindexed[pos]` and tested exactly
    /// on every query.
    Unindexed { pos: u32 },
}

/// Slot-indexed state plus the unordered unindexed list (`O(1)` insert and
/// swap-remove; queries sort their output anyway).
#[derive(Debug, Clone, Default)]
pub(super) struct SlotTable {
    /// Residency per slot (`slot as usize`).
    pub(super) states: Vec<SlotState>,
    /// Exact `(center, radius)` per slot; stale for vacant slots.
    pub(super) spheres: Vec<(Vec3, f32)>,
    /// Slots currently in [`SlotState::Unindexed`], unordered.
    pub(super) unindexed: Vec<u32>,
}

impl SlotTable {
    /// Empty table with no allocated storage.
    #[must_use]
    pub(super) const fn new() -> Self {
        Self {
            states: Vec::new(),
            spheres: Vec::new(),
            unindexed: Vec::new(),
        }
    }

    /// Drops every slot while keeping capacity.
    pub(super) fn clear(&mut self) {
        self.states.clear();
        self.spheres.clear();
        self.unindexed.clear();
    }

    /// State of `slot`, [`SlotState::Vacant`] past the end of the table.
    #[must_use]
    pub(super) fn state(&self, slot: u32) -> SlotState {
        self.states
            .get(slot as usize)
            .copied()
            .unwrap_or(SlotState::Vacant)
    }

    /// Grows the table so `slot` is addressable (new slots start vacant).
    pub(super) fn ensure_slot(&mut self, slot: u32) {
        let needed = slot as usize + 1;
        if self.states.len() < needed {
            self.states.resize(needed, SlotState::Vacant);
            self.spheres.resize(needed, (Vec3::ZERO, 0.0));
        }
    }

    /// Appends `slot` to the unindexed list and records its position.
    pub(super) fn push_unindexed(&mut self, slot: u32) {
        let pos = self.unindexed.len() as u32;
        self.unindexed.push(slot);
        self.states[slot as usize] = SlotState::Unindexed { pos };
    }

    /// Swap-removes the unindexed entry at `pos`, re-pointing the slot that
    /// moved into its place. The removed slot's state is left to the caller.
    pub(super) fn swap_remove_unindexed(&mut self, pos: u32) {
        self.unindexed.swap_remove(pos as usize);
        if let Some(&moved) = self.unindexed.get(pos as usize) {
            self.states[moved as usize] = SlotState::Unindexed { pos };
        }
    }

    /// Whether `slot` in `state` agrees with `arena` and the unindexed list.
    fn slot_consistent(&self, arena: &BvhArena, slot: u32, state: SlotState) -> bool {
        match state {
            SlotState::Vacant => true,
            SlotState::Indexed { leaf } => arena.leaf_slot(leaf) == Some(slot),
            SlotState::Unindexed { pos } => self.unindexed.get(pos as usize) == Some(&slot),
        }
    }

    /// Cross-checks every slot against `arena` and the unindexed list, and
    /// both counts (each leaf and list entry is owned by exactly one slot).
    pub(super) fn validate(&self, arena: &BvhArena) -> Result<(), CullBvhError> {
        let mut counts = (0, 0);
        for (slot, &state) in self.states.iter().enumerate() {
            if !self.slot_consistent(arena, slot as u32, state) {
                return Err(CullBvhError::Slot(slot as u32));
            }
            match state {
                SlotState::Indexed { .. } => counts.0 += 1,
                SlotState::Unindexed { .. } => counts.1 += 1,
                SlotState::Vacant => {}
            }
        }
        let tables_aligned = self.spheres.len() == self.states.len();
        if counts == (arena.leaf_count, self.unindexed.len()) && tables_aligned {
            Ok(())
        } else {
            Err(CullBvhError::Tree)
        }
    }
}
