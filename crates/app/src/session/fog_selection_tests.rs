use glam::Vec3;
use ornis_assets::scene::{
    FogDesc, FogOverrides, FogParameter, FogVolumeDesc, FogVolumeMode, FogVolumeShape,
    TransformDesc, blend_fog_volumes,
};

use super::{EditorSession, Entity, Scene, refresh_environment_from_components};

fn global_vol(priority: f32, weight: f32, overrides: FogOverrides) -> FogVolumeDesc {
    FogVolumeDesc {
        mode: FogVolumeMode::Global,
        priority,
        weight,
        overrides,
    }
}

fn local_box_vol(
    priority: f32,
    weight: f32,
    half_extents: [f32; 3],
    blend_distance: f32,
    overrides: FogOverrides,
) -> FogVolumeDesc {
    FogVolumeDesc {
        mode: FogVolumeMode::Local {
            shape: FogVolumeShape::Box { half_extents },
            blend_distance,
        },
        priority,
        weight,
        overrides,
    }
}

fn attach_volume(world: &mut EditorSession, entity: Entity, vol: &FogVolumeDesc, pos: Vec3) {
    let Some(store) = world.store_mut() else {
        panic!("session store");
    };
    let transform = TransformDesc {
        translation: pos,
        ..TransformDesc::IDENTITY
    };
    store.insert(entity, transform.clone());
    crate::insert_flat_pose(store, entity, &transform);
    store.insert(entity, vol.clone());
    refresh_environment_from_components(world);
}

fn assert_all_paths_at(world: &mut EditorSession, camera_pos: Vec3, expected: &FogDesc) {
    let Some(store) = world.store() else {
        panic!("session store");
    };
    let native = ornis_render::gpu_resources::scene_fog_at_for_test(store, camera_pos);
    assert_eq!(&native, expected, "native at {camera_pos:?}");

    let alive_set: std::collections::HashSet<Entity> = world.alive.iter().copied().collect();
    let session_vols =
        ornis_assets::collect_store_fog_volumes(store, Some(&alive_set), Some(&world.scene_ids));
    let session_fog = blend_fog_volumes(&session_vols, camera_pos);
    assert_eq!(&session_fog, expected, "session at {camera_pos:?}");

    let mut scene = world.to_scene();
    // Scene and WASM both evaluate through Scene::fog_volumes() + blend_fog_volumes().
    let wasm_fog = blend_fog_volumes(&scene.fog_volumes(), camera_pos);
    assert_eq!(
        &scene.fog_at(camera_pos),
        expected,
        "scene at {camera_pos:?}"
    );
    assert_eq!(&wasm_fog, expected, "wasm at {camera_pos:?}");

    scene.entities.reverse();
    assert_eq!(
        &scene.fog_at(camera_pos),
        expected,
        "reversed scene at {camera_pos:?}"
    );
    let Ok(text) = scene.to_ron() else {
        panic!("scene serializes");
    };
    let Ok(parsed) = Scene::from_ron(&text) else {
        panic!("scene parses");
    };
    assert_eq!(
        &parsed.fog_at(camera_pos),
        expected,
        "reloaded scene at {camera_pos:?}"
    );
}

#[test]
fn native_session_scene_and_wasm_match_across_local_volumes_and_recycled_slots() {
    let mut world = EditorSession::new();
    let temp = world.spawn(Some("temp".to_owned()));
    let alpha = world.spawn(Some("alpha".to_owned()));
    let cave = world.spawn(Some("cave".to_owned()));

    let vol_alpha = global_vol(
        1.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.1),
            color: FogParameter::overridden([0.2, 0.3, 0.4]),
            ..FogOverrides::default()
        },
    );
    attach_volume(&mut world, alpha, &vol_alpha, Vec3::ZERO);

    // Recycle temp's slot so the newer entity gets a smaller ECS slot id than alpha,
    // while carrying stable id "beta" > "alpha" at the same priority.
    assert_eq!(world.despawn(temp.id(), temp.generation()), Some(temp));
    let beta = world.spawn(Some("beta".to_owned()));
    assert_eq!(beta.id(), temp.id());
    assert_ne!(beta.generation(), temp.generation());
    assert!(beta.id() < alpha.id());

    let vol_beta = global_vol(
        1.0,
        1.0,
        FogOverrides {
            density: FogParameter::overridden(0.2),
            ..FogOverrides::default()
        },
    );
    attach_volume(&mut world, beta, &vol_beta, Vec3::ZERO);

    let vol_cave = local_box_vol(
        5.0,
        1.0,
        [2.0, 2.0, 2.0],
        4.0,
        FogOverrides {
            density: FogParameter::overridden(0.6),
            color: FogParameter::overridden([0.6, 0.3, 0.4]),
            ..FogOverrides::default()
        },
    );
    attach_volume(&mut world, cave, &vol_cave, Vec3::new(10.0, 0.0, 0.0));

    // Outside local box: alpha sets enabled & color, equal-priority beta ("beta" > "alpha") sets density=0.2.
    let expected_outside = FogDesc {
        enabled: true,
        density: 0.2,
        color: [0.2, 0.3, 0.4],
        ..FogDesc::default()
    };
    assert_all_paths_at(&mut world, Vec3::ZERO, &expected_outside);

    // Inside local box (x=10): cave overrides density=0.6 and color.
    let expected_inside = FogDesc {
        enabled: true,
        density: 0.6,
        color: [0.6, 0.3, 0.4],
        ..FogDesc::default()
    };
    assert_all_paths_at(&mut world, Vec3::new(10.0, 0.0, 0.0), &expected_inside);

    // Halfway in blend zone (x=14 -> dist=2, blend=1 - 4/16 = 0.75):
    // density = 0.2 + (0.6 - 0.2) * 0.75 = 0.5; color.r = 0.2 + (0.6 - 0.2) * 0.75 = 0.5.
    let expected_blend = FogDesc {
        enabled: true,
        density: 0.5,
        color: [0.5, 0.3, 0.4],
        ..FogDesc::default()
    };
    assert_all_paths_at(&mut world, Vec3::new(14.0, 0.0, 0.0), &expected_blend);
}
