//! Review follow-up tests for fog volumes: box orientation and scale, hierarchy,
//! `Fog` + `FogVolume` pairs, malformed payloads, runtime tie keys and buffers.

use super::*;

fn density_overrides(density: f32) -> FogOverrides {
    FogOverrides {
        enabled: FogParameter::overridden(true),
        density: FogParameter::overridden(density),
        ..FogOverrides::default()
    }
}

fn yaw_90() -> UnitQuat {
    UnitQuat::normalize(glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
        .expect("unit rotation")
}

fn base_global() -> PlacedFogVolume {
    placed_global("base", 0.0, 1.0, density_overrides(0.1))
}

fn local_box_mode(half_extents: [f32; 3], blend_distance: f32) -> FogVolumeMode {
    FogVolumeMode::Local {
        shape: FogVolumeShape::Box { half_extents },
        blend_distance,
    }
}

#[test]
fn rotated_local_box_follows_its_oriented_axes() {
    // Box rotated 90° about Y: local X maps to world -Z, local Z to world X.
    let local = placed_local_box(
        "rot",
        1.0,
        GlobalTransform {
            translation: Vec3::ZERO,
            rotation: yaw_90(),
            scale: Vec3::ONE,
        },
        local_box_mode([4.0, 1.0, 1.0], 2.0),
        density_overrides(0.5),
    );
    let vols = [base_global(), local];
    // 3 m along world Z is inside the long axis (half 4) after rotation...
    let along_z = blend_fog_volumes(&vols, Vec3::new(0.0, 0.0, 3.0));
    assert!((along_z.density - 0.5).abs() < 1e-5, "along z: {along_z:?}");
    // ...while 3 m along world X is outside: distance 2 from the face, blend 0.
    let along_x = blend_fog_volumes(&vols, Vec3::new(3.0, 0.0, 0.0));
    assert!((along_x.density - 0.1).abs() < 1e-5, "along x: {along_x:?}");
    // 2 m along X: 1 m outside the face (half 1), shell factor 1 - 1/4 = 0.75.
    let shell = blend_fog_volumes(&vols, Vec3::new(2.0, 0.0, 0.0));
    assert!(
        (shell.density - (0.1 + 0.4 * 0.75)).abs() < 1e-5,
        "shell: {shell:?}"
    );
}

#[test]
fn non_uniform_scale_stretches_local_box_per_axis() {
    let local = placed_local_box(
        "scaled",
        1.0,
        GlobalTransform {
            translation: Vec3::ZERO,
            rotation: UnitQuat::IDENTITY,
            scale: Vec3::new(3.0, 1.0, 0.5),
        },
        local_box_mode([1.0, 1.0, 1.0], 1.0),
        density_overrides(0.5),
    );
    let vols = [base_global(), local];
    // Half extents become (3, 1, 0.5).
    let inside_x = blend_fog_volumes(&vols, Vec3::new(2.5, 0.0, 0.0));
    assert!((inside_x.density - 0.5).abs() < 1e-5, "x: {inside_x:?}");
    let outside_z = blend_fog_volumes(&vols, Vec3::new(0.0, 0.0, 1.6));
    assert!((outside_z.density - 0.1).abs() < 1e-5, "z: {outside_z:?}");
    // 1.0 along Z: 0.5 outside the face, shell factor 1 - 0.25 = 0.75.
    let shell_z = blend_fog_volumes(&vols, Vec3::new(0.0, 0.0, 1.0));
    assert!(
        (shell_z.density - (0.1 + 0.4 * 0.75)).abs() < 1e-5,
        "shell z: {shell_z:?}"
    );
    // Negative scale mirrors but keeps the same extents.
    let mut mirrored = vols.clone();
    mirrored[1].world_pose.scale = Vec3::new(-3.0, 1.0, -0.5);
    let mirrored_x = blend_fog_volumes(&mirrored, Vec3::new(2.5, 0.0, 0.0));
    assert!((mirrored_x.density - 0.5).abs() < 1e-5);
}

fn scene_entity(
    id: &str,
    parent: Option<&str>,
    transform: TransformDesc,
    components: Vec<(&str, serde_json::Value)>,
) -> EntityDesc {
    let mut entity = EntityDesc {
        id: Some(id.to_owned()),
        name: id.to_owned(),
        parent: parent.map(str::to_owned),
        transform,
        ..EntityDesc::default()
    };
    for (name, value) in components {
        entity.components.insert(name.to_owned(), value);
    }
    entity
}

#[test]
fn child_local_box_uses_the_world_pose_through_the_hierarchy() {
    // Parent at x = 10, yaw 90°, scale 2. Child offset (1, 0, 0) in parent
    // space lands at (10, 0, -2) with world scale 2.
    let parent = scene_entity(
        "parent",
        None,
        TransformDesc {
            translation: Vec3::new(10.0, 0.0, 0.0),
            rotation: yaw_90(),
            scale: Vec3::splat(2.0),
        },
        Vec::new(),
    );
    let child_vol = FogVolumeDesc {
        mode: local_box_mode([1.0, 1.0, 1.0], 1.0),
        priority: 1.0,
        weight: 1.0,
        overrides: density_overrides(0.5),
    };
    let child = scene_entity(
        "child",
        Some("parent"),
        TransformDesc {
            translation: Vec3::new(1.0, 0.0, 0.0),
            ..TransformDesc::IDENTITY
        },
        vec![("FogVolume", serde_json::to_value(&child_vol).expect("json"))],
    );
    let base = FogVolumeDesc {
        overrides: density_overrides(0.1),
        ..FogVolumeDesc::default()
    };
    let base_entity = scene_entity(
        "base",
        None,
        TransformDesc::IDENTITY,
        vec![("FogVolume", serde_json::to_value(&base).expect("json"))],
    );
    let scene = Scene {
        name: "child-box".to_owned(),
        format: crate::SCENE_FORMAT_CURRENT,
        entities: vec![parent, child, base_entity],
        ..Scene::default()
    };
    let volumes = scene.fog_volumes();
    let child_placed = volumes
        .iter()
        .find(|placed| placed.stable_id == "child")
        .expect("child volume");
    let expected = Vec3::new(10.0, 0.0, -2.0);
    assert!(
        (child_placed.world_pose.translation - expected).length() < 1e-5,
        "child world translation {:?}",
        child_placed.world_pose.translation
    );
    // Inside the child box (half extent 1 * scale 2 = 2).
    let inside = scene.fog_at(expected + Vec3::new(0.0, 0.0, 1.5));
    assert!((inside.density - 0.5).abs() < 1e-5, "inside: {inside:?}");
    // 3 m from the child centre along Z: 1 m outside, at blend distance.
    let outside = scene.fog_at(expected + Vec3::new(0.0, 0.0, 3.0));
    assert!((outside.density - 0.1).abs() < 1e-5, "outside: {outside:?}");
    // The child's local offset is not its world position.
    let at_local = scene.fog_at(Vec3::new(1.0, 0.0, 0.0));
    assert!((at_local.density - 0.1).abs() < 1e-5, "local: {at_local:?}");
}

#[test]
fn fog_volume_wins_over_legacy_fog_on_the_same_entity() {
    let volume = FogVolumeDesc {
        overrides: density_overrides(0.7),
        ..FogVolumeDesc::default()
    };
    let legacy = FogDesc {
        enabled: true,
        density: 0.2,
        ..FogDesc::default()
    };
    let both = scene_entity(
        "both",
        None,
        TransformDesc::IDENTITY,
        vec![
            ("FogVolume", serde_json::to_value(&volume).expect("json")),
            ("Fog", serde_json::to_value(&legacy).expect("json")),
        ],
    );
    let scene = Scene {
        name: "pair".to_owned(),
        format: crate::SCENE_FORMAT_CURRENT,
        entities: vec![both],
        ..Scene::default()
    };
    let volumes = scene.fog_volumes();
    assert_eq!(volumes.len(), 1);
    assert!((scene.fog_at(Vec3::ZERO).density - 0.7).abs() < 1e-6);

    // Same pair in a live store.
    let mut store = ornis_core::SmartStore::new();
    let entity = store.create_entity();
    store.insert(entity, volume);
    store.insert(entity, legacy);
    let stored = collect_store_fog_volumes(&store, None, None);
    assert_eq!(stored.len(), 1);
    assert!((blend_fog_volumes(&stored, Vec3::ZERO).density - 0.7).abs() < 1e-6);
}

#[test]
fn malformed_fog_volume_does_not_fall_back_to_legacy_fog() {
    let legacy = FogDesc {
        enabled: true,
        density: 0.2,
        ..FogDesc::default()
    };
    let broken = scene_entity(
        "broken",
        None,
        TransformDesc::IDENTITY,
        vec![
            ("FogVolume", serde_json::json!({ "weight": "heavy" })),
            ("Fog", serde_json::to_value(&legacy).expect("json")),
        ],
    );
    let good = scene_entity(
        "good",
        None,
        TransformDesc::IDENTITY,
        vec![("Fog", serde_json::to_value(&legacy).expect("json"))],
    );
    let scene = Scene {
        name: "broken".to_owned(),
        format: crate::SCENE_FORMAT_CURRENT,
        entities: vec![broken, good],
        ..Scene::default()
    };
    let volumes = scene.fog_volumes();
    assert_eq!(volumes.len(), 1, "{volumes:?}");
    assert_eq!(volumes[0].stable_id, "good");
    assert!((scene.fog_at(Vec3::ZERO).density - 0.2).abs() < 1e-6);
}

#[test]
fn runtime_entities_without_scene_id_keep_tie_order_across_slot_generations() {
    let mut store = ornis_core::SmartStore::new();
    let first = store.create_entity();
    let second = store.create_entity();
    let volume = |density: f32| FogVolumeDesc {
        priority: 1.0,
        overrides: density_overrides(density),
        ..FogVolumeDesc::default()
    };
    store.insert(first, volume(0.3));
    store.insert(second, volume(0.6));
    let before = blend_fog_volumes(&collect_store_fog_volumes(&store, None, None), Vec3::ZERO);
    // `second` has the larger slot, so it applies last.
    assert!((before.density - 0.6).abs() < 1e-6);

    // Recycle the lower slot several times: its generation grows, the tie
    // order must not change.
    let mut slot = first;
    for _ in 0..3 {
        store.destroy_entity(slot);
        slot = store.create_entity();
        assert_eq!(slot.id(), first.id());
        store.insert(slot, volume(0.3));
    }
    assert_ne!(slot.generation(), first.generation());
    let after = blend_fog_volumes(&collect_store_fog_volumes(&store, None, None), Vec3::ZERO);
    assert_eq!(before, after);

    // Recycle the higher slot instead: still the same result.
    store.destroy_entity(second);
    let reused = store.create_entity();
    assert_eq!(reused.id(), second.id());
    store.insert(reused, volume(0.6));
    let again = blend_fog_volumes(&collect_store_fog_volumes(&store, None, None), Vec3::ZERO);
    assert_eq!(before, again);
}

#[test]
fn reusable_collection_and_single_sort_match_plain_blending() {
    let mut store = ornis_core::SmartStore::new();
    for (index, (id, priority, density)) in [("c", 2.0, 0.3), ("a", 0.0, 0.1), ("b", 2.0, 0.5)]
        .into_iter()
        .enumerate()
    {
        let entity = store.create_entity();
        store.insert(entity, ornis_core::SceneEntityId(id.to_owned()));
        store.insert(
            entity,
            FogVolumeDesc {
                priority,
                weight: 0.5 + 0.1 * index as f32,
                overrides: density_overrides(density),
                ..FogVolumeDesc::default()
            },
        );
    }
    let mut buffer = Vec::new();
    let mut order = Vec::new();
    collect_store_fog_volumes_into(&store, None, None, &mut buffer);
    sort_fog_volume_order(&buffer, &mut order);
    let capacity = buffer.capacity();
    let id_capacity: Vec<usize> = buffer.iter().map(|v| v.stable_id.capacity()).collect();
    for camera in [Vec3::ZERO, Vec3::new(3.0, 1.0, 0.0)] {
        let plain = blend_fog_volumes(&collect_store_fog_volumes(&store, None, None), camera);
        assert_eq!(blend_fog_volumes_in_order(&buffer, &order, camera), plain);
    }
    // Second collection into the same buffers keeps capacities and result.
    collect_store_fog_volumes_into(&store, None, None, &mut buffer);
    sort_fog_volume_order(&buffer, &mut order);
    assert_eq!(buffer.capacity(), capacity);
    assert_eq!(
        buffer
            .iter()
            .map(|v| v.stable_id.capacity())
            .collect::<Vec<_>>(),
        id_capacity
    );
    assert_eq!(
        blend_fog_volumes_in_order(&buffer, &order, Vec3::ZERO),
        blend_fog_volumes(&buffer, Vec3::ZERO)
    );
}
