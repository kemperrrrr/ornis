//! Collecting placed fog volumes from a live [`SmartStore`] or a serialized [`Scene`].

use std::collections::{HashMap, HashSet};

use ornis_core::{
    ComponentStore, Entity, GlobalTransform, HIERARCHY_WALK_LIMIT, SceneEntityId, SmartStore,
    Transform,
};

use super::{FogVolumeDesc, PlacedFogVolume};
use crate::scene::{EntityDesc, FogDesc, IdAllocator, Scene, TransformDesc};

/// Collects every `FogVolume` (and legacy `Fog`) component from a live
/// [`SmartStore`], using the entity's [`SceneEntityId`] (or `extra_ids`, or a
/// generation-ordered handle key) as `stable_id`.
///
/// Shared by the native renderer (`gpu_resources`) and the editor session so
/// both observe the exact same volume set and tie-breaking keys.
#[must_use]
pub fn collect_store_fog_volumes(
    store: &SmartStore,
    filter: Option<&HashSet<Entity>>,
    extra_ids: Option<&HashMap<Entity, String>>,
) -> Vec<PlacedFogVolume> {
    let volume_lane = store.read_lane::<FogVolumeDesc>();
    let legacy_lane = store.read_lane::<FogDesc>();
    let has_volumes = volume_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    let has_legacy = legacy_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    if !has_volumes && !has_legacy {
        return Vec::new();
    }
    let id_lane = store.read_lane::<SceneEntityId>();
    let global_lane = store.read_lane::<GlobalTransform>();
    let local_lane = store.read_lane::<TransformDesc>();

    let mut volumes = Vec::new();
    let mut seen_volumes = HashSet::new();
    if let Some(lane) = volume_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            if !entity_included(entity, filter) {
                continue;
            }
            seen_volumes.insert(entity);
            volumes.push(make_placed(
                entity,
                desc.clone(),
                id_lane.as_deref(),
                extra_ids,
                global_lane.as_deref(),
                local_lane.as_deref(),
            ));
        }
    }
    if let Some(lane) = legacy_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            if !entity_included(entity, filter) || seen_volumes.contains(&entity) {
                continue;
            }
            volumes.push(make_placed(
                entity,
                FogVolumeDesc::from_legacy_fog(desc),
                id_lane.as_deref(),
                extra_ids,
                global_lane.as_deref(),
                local_lane.as_deref(),
            ));
        }
    }
    volumes
}

fn make_placed(
    entity: Entity,
    volume: FogVolumeDesc,
    id_lane: Option<&ComponentStore<SceneEntityId>>,
    extra_ids: Option<&HashMap<Entity, String>>,
    global_lane: Option<&ComponentStore<GlobalTransform>>,
    local_lane: Option<&ComponentStore<TransformDesc>>,
) -> PlacedFogVolume {
    PlacedFogVolume {
        stable_id: resolve_store_id(entity, id_lane, extra_ids),
        world_pose: resolve_store_pose(entity, global_lane, local_lane),
        volume,
    }
}

fn entity_included(entity: Entity, filter: Option<&HashSet<Entity>>) -> bool {
    filter.is_none_or(|set| set.contains(&entity))
}

fn resolve_store_id(
    entity: Entity,
    id_lane: Option<&ComponentStore<SceneEntityId>>,
    extra_ids: Option<&HashMap<Entity, String>>,
) -> String {
    if let Some(id) = id_lane.and_then(|lane| lane.get(entity)) {
        return id.0.clone();
    }
    if let Some(id) = extra_ids.and_then(|map| map.get(&entity)) {
        return id.clone();
    }
    format!("~entity:{:010}:{:010}", entity.generation(), entity.id())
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
    let has_any = scene.entities.iter().any(|entity| {
        entity.components.contains_key("FogVolume") || entity.components.contains_key("Fog")
    });
    if !has_any {
        return Vec::new();
    }
    let ids = scene_entity_ids(scene);
    let by_id: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut cache: Vec<Option<GlobalTransform>> = vec![None; scene.entities.len()];

    let mut volumes = Vec::new();
    for (index, (entity, id)) in scene.entities.iter().zip(&ids).enumerate() {
        let Some(volume) = parse_entity_fog_volume(entity) else {
            continue;
        };
        let world_pose = resolve_scene_pose(scene, index, &by_id, &mut cache);
        volumes.push(PlacedFogVolume {
            stable_id: id.clone(),
            world_pose,
            volume,
        });
    }
    volumes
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

fn parse_entity_fog_volume(entity: &EntityDesc) -> Option<FogVolumeDesc> {
    if let Some(raw) = entity.components.get("FogVolume")
        && let Ok(volume) = serde_json::from_value::<FogVolumeDesc>(raw.clone())
    {
        return Some(volume);
    }
    if let Some(raw) = entity.components.get("Fog")
        && let Ok(legacy) = serde_json::from_value::<FogDesc>(raw.clone())
    {
        return Some(FogVolumeDesc::from_legacy_fog(&legacy));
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
