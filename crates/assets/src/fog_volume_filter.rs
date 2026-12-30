//! Reusable entity filter for collecting fog volumes.

use std::collections::{HashMap, HashSet};

use ornis_core::{Entity, SmartStore};

use super::PlacedFogVolume;

/// Upper bound of the slot table, relative to the number of input entities.
const SLOTS_PER_ENTITY: usize = 4;
/// Minimum upper bound of the slot table, for small inputs.
const MIN_SLOT_TABLE: usize = 64;

/// Reusable set of entities indexed by slot, distinguishing generations.
///
/// Build cost is linear in the number of filtered entities; each membership
/// check takes constant time (amortized for the fallback set). The storage is
/// retained between calls, so repeated collections do not allocate once the
/// buffer has grown.
#[derive(Debug, Default)]
pub struct FogEntityFilter {
    pub(super) slots: Vec<Option<Entity>>,
    /// Sparse slot numbers and several generations of one slot in the same
    /// input. Empty for the ordinary list of live entities.
    overflow: HashSet<Entity>,
}

impl FogEntityFilter {
    pub(super) fn rebuild(&mut self, entities: &[Entity]) {
        self.slots.clear();
        self.overflow.clear();
        // Bound memory by the input size even for arbitrary sparse handles.
        let limit = entities
            .len()
            .saturating_mul(SLOTS_PER_ENTITY)
            .saturating_add(MIN_SLOT_TABLE);
        for &entity in entities {
            let slot = entity.id() as usize;
            if slot >= limit {
                self.overflow.insert(entity);
                continue;
            }
            if slot >= self.slots.len() {
                self.slots.resize(slot + 1, None);
            }
            match self.slots[slot] {
                None => self.slots[slot] = Some(entity),
                Some(existing) if existing == entity => {}
                Some(_) => {
                    self.overflow.insert(entity);
                }
            }
        }
    }

    pub(super) fn contains(&self, entity: Entity) -> bool {
        matches!(self.slots.get(entity.id() as usize), Some(Some(found)) if *found == entity)
            || (!self.overflow.is_empty() && self.overflow.contains(&entity))
    }
}

/// Like `[super::collect_store_fog_volumes_into]`, but only for the entities in
/// `alive`, using the caller's reusable `filter` for constant-time lookups.
pub fn collect_store_fog_volumes_filtered_into(
    store: &SmartStore,
    alive: &[Entity],
    extra_ids: Option<&HashMap<Entity, String>>,
    filter: &mut FogEntityFilter,
    out: &mut Vec<PlacedFogVolume>,
) {
    super::collect::collect_store_indexed(store, Some((alive, filter)), extra_ids, out);
}
