//! Tests for runtime tie-breaking and reusable collection filters and buffers.

use ornis_core::{Entity, SceneEntityId, SmartStore};

use super::*;
use crate::scene::{FogEntityFilter, collect_scene_fog_volumes, collect_scene_fog_volumes_into};

fn volume(priority: f32, density: f32) -> FogVolumeDesc {
    FogVolumeDesc {
        priority,
        overrides: FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(density),
            ..FogOverrides::default()
        },
        ..FogVolumeDesc::default()
    }
}

fn blended(store: &SmartStore) -> f32 {
    blend_fog_volumes(&collect_store_fog_volumes(store, None, None), Vec3::ZERO).density
}

#[test]
fn runtime_volumes_override_authored_volumes_at_equal_priority() {
    let mut store = SmartStore::new();
    // Runtime entity is created first, so storage order cannot explain the result.
    let runtime = store.create_entity();
    store.insert(runtime, volume(1.0, 0.6));
    let authored = store.create_entity();
    store.insert(authored, SceneEntityId("zzzz-authored".to_owned()));
    store.insert(authored, volume(1.0, 0.2));
    let extra = store.create_entity();
    store.insert(extra, volume(1.0, 0.3));
    let extra_ids = std::collections::HashMap::from([(extra, "editor-id".to_owned())]);

    let collected = collect_store_fog_volumes(&store, None, Some(&extra_ids));
    assert!((blend_fog_volumes(&collected, Vec3::ZERO).density - 0.6).abs() < 1e-6);

    // A higher runtime slot wins among runtime volumes.
    let runtime2 = store.create_entity();
    store.insert(runtime2, volume(1.0, 0.7));
    assert!((blended(&store) - 0.7).abs() < 1e-6);

    // Non-ASCII ids sort after the fallback keys.
    let unicode = store.create_entity();
    store.insert(unicode, SceneEntityId("туман".to_owned()));
    store.insert(unicode, volume(1.0, 0.4));
    assert!((blended(&store) - 0.4).abs() < 1e-6);

    // An explicit higher priority overrides the tie order.
    store.insert(authored, volume(2.0, 0.2));
    assert!((blended(&store) - 0.2).abs() < 1e-6);
}

#[test]
fn reusable_filter_matches_exact_entities_and_generations() {
    let mut store = SmartStore::new();
    let a = store.create_entity();
    let b = store.create_entity();
    let c = store.create_entity();
    store.insert(a, volume(0.0, 0.1));
    store.insert(b, volume(0.0, 0.2));
    store.insert(
        c,
        FogDesc {
            enabled: true,
            density: 0.3,
            ..FogDesc::default()
        },
    );
    store.insert(a, SceneEntityId("a".to_owned()));
    store.insert(b, SceneEntityId("b".to_owned()));
    store.insert(c, SceneEntityId("c".to_owned()));

    let mut filter = FogEntityFilter::default();
    let mut out = Vec::new();
    let mut check = |store: &SmartStore, alive: &[Entity], expected: &[&str]| {
        collect_store_fog_volumes_filtered_into(store, alive, None, &mut filter, &mut out);
        let ids: Vec<&str> = out.iter().map(|v| v.stable_id.as_str()).collect();
        assert_eq!(ids, expected);
        assert_eq!(out, collect_store_fog_volumes(store, Some(alive), None));
    };
    check(&store, &[], &[]);
    check(&store, &[a, b, c], &["a", "b", "c"]);
    check(&store, &[c, c], &["c"]);
    check(&store, &[b], &["b"]);

    store.destroy_entity(a);
    let new_a = store.create_entity();
    assert_eq!(new_a.id(), a.id());
    assert_ne!(new_a.generation(), a.generation());
    store.insert(new_a, SceneEntityId("new-a".to_owned()));
    store.insert(new_a, volume(0.0, 0.4));
    check(&store, &[a, b], &["b"]);
    check(&store, &[new_a, c], &["new-a", "c"]);
    check(&store, &[a, new_a], &["new-a"]);
    check(&store, &[new_a, a], &["new-a"]);

    // Sparse handles match without growing the table to the largest slot.
    let sparse = Entity::new(u32::MAX);
    check(&store, &[sparse, b], &["b"]);
    let mut direct = FogEntityFilter::default();
    let list = [sparse, a, new_a, b, c, b];
    direct.rebuild(&list);
    for entity in [sparse, a, new_a, b, c, Entity::new(1000)] {
        assert_eq!(direct.contains(entity), list.contains(&entity));
    }
    assert!(direct.slots.len() <= list.len() * 4 + 64);
    direct.rebuild(&[]);
    assert!(!direct.contains(sparse));
    assert!(!direct.contains(b));

    // A dense list reuses its capacity.
    let dense = [new_a, b, c];
    direct.rebuild(&dense);
    let capacity = direct.slots.capacity();
    direct.rebuild(&dense[..1]);
    direct.rebuild(&dense);
    assert_eq!(direct.slots.capacity(), capacity);
}

#[test]
fn reusable_scene_and_store_buffers_follow_growing_and_shrinking_input() {
    let mut store = SmartStore::new();
    let mut entities = Vec::new();
    let mut scene = Scene::default();
    let mut from_store = Vec::new();
    let mut from_scene = Vec::new();
    let mut order = Vec::new();
    for count in [0usize, 1, 3, 1, 0, 2] {
        while entities.len() < count {
            let id = format!("fog-{}", entities.len());
            let entity = store.create_entity();
            store.insert(entity, SceneEntityId(id.clone()));
            let desc = volume(entities.len() as f32, 0.1 * (entities.len() + 1) as f32);
            store.insert(entity, desc.clone());
            entities.push(entity);
            let mut entry = EntityDesc {
                id: Some(id.clone()),
                name: id,
                ..EntityDesc::default()
            };
            entry
                .components
                .insert("FogVolume".to_owned(), serde_json::to_value(desc).unwrap());
            scene.entities.push(entry);
        }
        while entities.len() > count {
            let entity = entities.pop().unwrap();
            store.destroy_entity(entity);
            scene.entities.pop();
        }
        collect_store_fog_volumes_into(&store, None, None, &mut from_store);
        collect_scene_fog_volumes_into(&scene, &mut from_scene);
        sort_fog_volume_order(&from_scene, &mut order);
        assert_eq!(from_store.len(), count);
        assert_eq!(from_scene.len(), count);
        assert_eq!(from_store, collect_store_fog_volumes(&store, None, None));
        assert_eq!(from_scene, collect_scene_fog_volumes(&scene));
        assert_eq!(from_scene, from_store);
        assert_eq!(order, (0..count).collect::<Vec<_>>());
    }
}
