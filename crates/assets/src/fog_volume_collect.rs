//! Collecting placed fog volumes from a live [`SmartStore`] or a serialized [`Scene`].

use std::collections::HashMap;

use ornis_core::{
    ComponentStore, Entity, GlobalTransform, HIERARCHY_WALK_LIMIT, SceneEntityId, SmartStore,
    Transform,
};

use super::{FogVolumeDesc, PlacedFogVolume};
use crate::scene::{EntityDesc, FogDesc, IdAllocator, Scene, TransformDesc, entity_label};

/// Collects every `FogVolume` (and legacy `Fog`) component from a live
/// [`SmartStore`], using the entity's [`SceneEntityId`] (or `extra_ids`, or a
/// slot-ordered handle key) as `stable_id`.
///
/// Shared by the native renderer (`gpu_resources`) and the editor session so
/// both observe the exact same volume set and tie-breaking keys.
#[must_use]
pub fn collect_store_fog_volumes(
    store: &SmartStore,
    filter: Option<&[Entity]>,
    extra_ids: Option<&HashMap<Entity, String>>,
) -> Vec<PlacedFogVolume> {
    let mut out = Vec::new();
    collect_store_fog_volumes_into(store, filter, extra_ids, &mut out);
    out
}

/// [`collect_store_fog_volumes`] writing into a reusable buffer.
///
/// Previous contents of `out` are replaced; existing [`PlacedFogVolume`] slots (and their
/// `stable_id` string capacity) are reused, so a steady set of volumes does
/// not allocate after the first frame.
pub fn collect_store_fog_volumes_into(
    store: &SmartStore,
    filter: Option<&[Entity]>,
    extra_ids: Option<&HashMap<Entity, String>>,
    out: &mut Vec<PlacedFogVolume>,
) {
    match filter {
        Some(alive) => {
            let mut indexed = super::FogEntityFilter::default();
            collect_store_indexed(store, Some((alive, &mut indexed)), extra_ids, out);
        }
        None => collect_store_indexed(store, None, extra_ids, out),
    }
}

pub(super) fn collect_store_indexed(
    store: &SmartStore,
    filter: Option<(&[Entity], &mut super::FogEntityFilter)>,
    extra_ids: Option<&HashMap<Entity, String>>,
    out: &mut Vec<PlacedFogVolume>,
) {
    let volume_lane = store.read_lane::<FogVolumeDesc>();
    let legacy_lane = store.read_lane::<FogDesc>();
    let has_volumes = volume_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    let has_legacy = legacy_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    if !has_volumes && !has_legacy {
        out.clear();
        return;
    }
    let filter = filter.map(|(alive, indexed)| {
        indexed.rebuild(alive);
        &*indexed
    });
    let id_lane = store.read_lane::<SceneEntityId>();
    let global_lane = store.read_lane::<GlobalTransform>();
    let local_lane = store.read_lane::<TransformDesc>();

    let lanes = StoreLanes {
        id_lane: id_lane.as_deref(),
        extra_ids,
        global_lane: global_lane.as_deref(),
        local_lane: local_lane.as_deref(),
    };
    let mut written = 0usize;
    if let Some(lane) = volume_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            if !entity_included(entity, filter) {
                continue;
            }
            write_placed(out, written, entity, desc.clone(), &lanes);
            written += 1;
        }
    }
    if let Some(lane) = legacy_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            let shadowed = volume_lane
                .as_ref()
                .is_some_and(|volumes| volumes.get(entity).is_some());
            if !entity_included(entity, filter) || shadowed {
                continue;
            }
            write_placed(
                out,
                written,
                entity,
                FogVolumeDesc::from_legacy_fog(desc),
                &lanes,
            );
            written += 1;
        }
    }
    out.truncate(written);
}

/// Lanes and id table consulted while placing store volumes.
struct StoreLanes<'a> {
    id_lane: Option<&'a ComponentStore<SceneEntityId>>,
    extra_ids: Option<&'a HashMap<Entity, String>>,
    global_lane: Option<&'a ComponentStore<GlobalTransform>>,
    local_lane: Option<&'a ComponentStore<TransformDesc>>,
}

/// Writes one placed volume into slot `index` of `out`, reusing the slot's
/// allocations when it already exists.
fn write_placed(
    out: &mut Vec<PlacedFogVolume>,
    index: usize,
    entity: Entity,
    volume: FogVolumeDesc,
    lanes: &StoreLanes<'_>,
) {
    let world_pose = resolve_store_pose(entity, lanes.global_lane, lanes.local_lane);
    if let Some(slot) = out.get_mut(index) {
        slot.stable_id.clear();
        resolve_store_id(entity, lanes.id_lane, lanes.extra_ids, &mut slot.stable_id);
        slot.world_pose = world_pose;
        slot.volume = volume;
    } else {
        let mut stable_id = String::new();
        resolve_store_id(entity, lanes.id_lane, lanes.extra_ids, &mut stable_id);
        out.push(PlacedFogVolume {
            stable_id,
            world_pose,
            volume,
        });
    }
}

fn entity_included(entity: Entity, filter: Option<&super::FogEntityFilter>) -> bool {
    filter.is_none_or(|alive| alive.contains(entity))
}

/// Resolves the tie-break key of `entity` into `out`.
///
/// Order: the [`SceneEntityId`] component, then `extra_ids`, then a fallback
/// for entities created at runtime outside the scene loader and the editor
/// session. The fallback uses only the slot index (`Entity::id`), never the
/// slot generation: a slot index is unique among live entities and does not
/// change while an entity lives, whereas the generation grows every time the
/// slot is recycled, which could reorder equal-priority ties. The `~slot:`
/// prefix sorts after ordinary scene ids, so runtime-only entities are
/// applied after authored volumes
/// of the same priority and override them (volumes are applied in ascending
/// order). Among runtime entities, the larger slot index wins. Ids sorting
/// after the fallback keys, such as non-ASCII ids, are applied still later.
/// An explicit different priority overrides this order.
fn resolve_store_id(
    entity: Entity,
    id_lane: Option<&ComponentStore<SceneEntityId>>,
    extra_ids: Option<&HashMap<Entity, String>>,
    out: &mut String,
) {
    use std::fmt::Write as _;
    if let Some(id) = id_lane.and_then(|lane| lane.get(entity)) {
        out.push_str(&id.0);
    } else if let Some(id) = extra_ids.and_then(|map| map.get(&entity)) {
        out.push_str(id);
    } else {
        let _ = write!(out, "~slot:{:010}", entity.id());
    }
}

fn resolve_store_pose(
    entity: Entity,
    global_lane: Option<&ComponentStore<GlobalTransform>>,
    local_lane: Option<&ComponentStore<TransformDesc>>,
) -> GlobalTransform {
    if let Some(pose) = global_lane.and_then(|lane| lane.get(entity)) {
        return *pose;
    }
    if let Some(local) = local_lane.and_then(|lane| lane.get(entity)) {
        return transform_desc_to_global(local);
    }
    GlobalTransform::IDENTITY
}

fn transform_desc_to_local(desc: &TransformDesc) -> Transform {
    Transform {
        translation: desc.translation,
        rotation: desc.rotation,
        scale: desc.scale,
    }
}

fn transform_desc_to_global(desc: &TransformDesc) -> GlobalTransform {
    GlobalTransform::from_local(transform_desc_to_local(desc))
}

/// Collects every `FogVolume` (and legacy `Fog`) component from a serialized
/// [`Scene`], computing each entity's world pose through its `parent` chain.
#[must_use]
pub fn collect_scene_fog_volumes(scene: &Scene) -> Vec<PlacedFogVolume> {
    let mut out = Vec::new();
    collect_scene_fog_volumes_into(scene, &mut out);
    out
}

/// [`collect_scene_fog_volumes`] writing into a reusable buffer, reusing the
/// allocations of previous entries the same way as
/// [`collect_store_fog_volumes_into`].
pub fn collect_scene_fog_volumes_into(scene: &Scene, out: &mut Vec<PlacedFogVolume>) {
    let has_any = scene.entities.iter().any(|entity| {
        entity.components.contains_key("FogVolume") || entity.components.contains_key("Fog")
    });
    if !has_any {
        out.clear();
        return;
    }
    let ids = scene_entity_ids(scene);
    let by_id: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut cache: Vec<Option<GlobalTransform>> = vec![None; scene.entities.len()];

    let mut written = 0usize;
    for (index, (entity, id)) in scene.entities.iter().zip(&ids).enumerate() {
        let Some(volume) = parse_entity_fog_volume(entity) else {
            continue;
        };
        let world_pose = resolve_scene_pose(scene, index, &by_id, &mut cache);
        if let Some(slot) = out.get_mut(written) {
            slot.stable_id.clear();
            slot.stable_id.push_str(id);
            slot.world_pose = world_pose;
            slot.volume = volume;
        } else {
            out.push(PlacedFogVolume {
                stable_id: id.clone(),
                world_pose,
                volume,
            });
        }
        written += 1;
    }
    out.truncate(written);
}

fn scene_entity_ids(scene: &Scene) -> Vec<String> {
    if let Ok(ids) = scene.resolved_ids() {
        return ids;
    }
    let mut allocator = IdAllocator::new();
    scene
        .entities
        .iter()
        .map(|entity| match entity.id.as_deref() {
            Some(id) if !id.is_empty() => allocator.claim(id),
            _ => allocator.derive(&entity.name),
        })
        .collect()
}

/// Parses the fog volume of one scene entity.
///
/// A `FogVolume` payload wins over a legacy `Fog` on the same entity. A
/// malformed payload is never silently replaced: a broken `FogVolume` does
/// not fall back to `Fog`, and the parse error is reported to stderr, the
/// same channel `Scene::environment` uses for malformed environment payloads.
/// The volume is skipped, so one broken entity does not disable the fog of
/// the rest of the scene.
fn parse_entity_fog_volume(entity: &EntityDesc) -> Option<FogVolumeDesc> {
    if let Some(raw) = entity.components.get("FogVolume") {
        match serde_json::from_value::<FogVolumeDesc>(raw.clone()) {
            Ok(volume) => return Some(volume),
            Err(error) => {
                eprintln!(
                    "scene: entity '{}': component 'FogVolume' is malformed: {error}; the volume is skipped",
                    entity_label(entity)
                );
                return None;
            }
        }
    }
    if let Some(raw) = entity.components.get("Fog") {
        match serde_json::from_value::<FogDesc>(raw.clone()) {
            Ok(legacy) => return Some(FogVolumeDesc::from_legacy_fog(&legacy)),
            Err(error) => {
                eprintln!(
                    "scene: entity '{}': component 'Fog' is malformed: {error}; the volume is skipped",
                    entity_label(entity)
                );
                return None;
            }
        }
    }
    None
}

fn resolve_scene_pose(
    scene: &Scene,
    index: usize,
    by_id: &HashMap<&str, usize>,
    cache: &mut [Option<GlobalTransform>],
) -> GlobalTransform {
    if let Some(pose) = cache[index] {
        return pose;
    }
    let mut chain = Vec::new();
    let mut cursor = Some(index);
    let mut steps = 0usize;
    while let Some(current) = cursor {
        if cache[current].is_some() || steps >= HIERARCHY_WALK_LIMIT {
            break;
        }
        chain.push(current);
        steps += 1;
        cursor = scene.entities[current]
            .parent_id()
            .and_then(|parent_id| by_id.get(parent_id).copied());
    }
    let mut acc = cursor
        .and_then(|idx| cache[idx])
        .unwrap_or(GlobalTransform::IDENTITY);
    for idx in chain.into_iter().rev() {
        let local = transform_desc_to_local(&scene.entities[idx].transform);
        acc = acc.mul_local(local);
        cache[idx] = Some(acc);
    }
    cache[index].unwrap_or(GlobalTransform::IDENTITY)
}
