//! Previous instance and palette selection for per-entity motion history.

use super::{Entity, InstanceData, Mat4, MotionValidity, PALETTE_BYTE_SIZE};

pub(super) fn previous_instance_state(
    instance: &InstanceData,
    entity: Option<Entity>,
    previous_by_entity: &std::collections::HashMap<Entity, Mat4>,
    requested_validity: MotionValidity,
    identity_complete: bool,
) -> (Mat4, MotionValidity) {
    let previous = entity
        .and_then(|entity| previous_by_entity.get(&entity).copied())
        .unwrap_or(instance.model_matrix);
    let validity = match entity {
        Some(entity) if identity_complete && previous_by_entity.contains_key(&entity) => {
            requested_validity
        }
        _ => MotionValidity::Invalid,
    };
    (previous, validity)
}

pub(super) fn previous_palette_frame(
    previous_by_entity: &std::collections::HashMap<Entity, Vec<u8>>,
    current_bytes: &[u8],
    entities: &[Entity],
    count: usize,
) -> (
    Vec<u8>,
    Vec<MotionValidity>,
    std::collections::HashMap<Entity, Vec<u8>>,
) {
    let identity_complete = entities.len() >= count;
    let mut previous_bytes = Vec::with_capacity(count * PALETTE_BYTE_SIZE);
    let mut motion_validity = Vec::with_capacity(count);
    let mut next_by_entity = std::collections::HashMap::with_capacity(count);
    for slot in 0..count {
        let start = slot * PALETTE_BYTE_SIZE;
        let end = start + PALETTE_BYTE_SIZE;
        let current = &current_bytes[start..end];
        let entity = entities.get(slot).copied();
        let previous = if identity_complete {
            entity.and_then(|entity| {
                previous_by_entity
                    .get(&entity)
                    .filter(|previous| previous.len() == PALETTE_BYTE_SIZE)
            })
        } else {
            None
        };
        if let Some(previous) = previous {
            previous_bytes.extend_from_slice(previous);
            motion_validity.push(MotionValidity::Valid);
        } else {
            previous_bytes.extend_from_slice(current);
            motion_validity.push(MotionValidity::Invalid);
        }
        if identity_complete && let Some(entity) = entity {
            next_by_entity.insert(entity, current.to_vec());
        }
    }
    (previous_bytes, motion_validity, next_by_entity)
}
