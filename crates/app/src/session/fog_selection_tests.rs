use ornis_assets::scene::{FogDesc, select_fog};

use super::{EditorSession, Entity, Scene, refresh_environment_from_components};

fn fog(enabled: bool, density: f32) -> FogDesc {
    FogDesc {
        enabled,
        density,
        ..FogDesc::default()
    }
}

fn attach(world: &mut EditorSession, entity: Entity, desc: &FogDesc) {
    let Some(store) = world.store_mut() else {
        panic!("session store");
    };
    store.insert(entity, desc.clone());
    refresh_environment_from_components(world);
}

fn assert_all_paths(world: &mut EditorSession, expected: &FogDesc) {
    let Some(store) = world.store() else {
        panic!("session store");
    };
    let native = ornis_render::gpu_resources::scene_fog_for_test(store);
    assert_eq!(&native, expected, "native");

    let Some(environment) = world.environment() else {
        panic!("session environment");
    };
    assert_eq!(&environment.fog, expected, "session environment");
    let reversed: Vec<Entity> = world.alive.iter().rev().copied().collect();
    assert_eq!(
        &super::environment_from_store(store, &reversed).fog,
        expected,
        "session in reverse alive order"
    );

    let mut scene = world.to_scene();
    assert_eq!(&scene.environment().fog, expected, "saved scene");
    scene.entities.reverse();
    assert_eq!(&scene.environment().fog, expected, "reversed scene");
    assert_eq!(
        scene
            .environment_checked()
            .map(|environment| environment.fog)
            .ok()
            .as_ref(),
        Some(expected),
        "checked scene"
    );
    let Ok(text) = scene.to_ron() else {
        panic!("scene serializes");
    };
    let Ok(parsed) = Scene::from_ron(&text) else {
        panic!("scene parses");
    };
    assert_eq!(&parsed.environment().fog, expected, "reloaded scene");
}

#[test]
fn native_session_and_scene_select_the_same_fog_after_slot_reuse() {
    let mut world = EditorSession::new();
    let early = world.spawn(Some("early".to_owned()));
    let kept = world.spawn(Some("kept".to_owned()));
    let low = fog(true, 0.125);
    let medium = fog(true, 0.25);
    let high = fog(true, 0.5);
    let off = fog(false, 0.0);

    attach(&mut world, early, &high);
    attach(&mut world, kept, &medium);
    assert_all_paths(&mut world, &medium);

    assert_eq!(world.despawn(early.id(), early.generation()), Some(early));
    let recycled = world.spawn(Some("recycled".to_owned()));
    assert_eq!(recycled.id(), early.id());
    assert_ne!(recycled.generation(), early.generation());
    assert!(recycled.id() < kept.id());
    attach(&mut world, recycled, &high);
    assert_all_paths(&mut world, &medium);

    let third = world.spawn(Some("third".to_owned()));
    attach(&mut world, third, &low);
    let fourth = world.spawn(Some("fourth".to_owned()));
    attach(&mut world, fourth, &off);
    assert_all_paths(&mut world, &low);

    assert_eq!(world.despawn(kept.id(), kept.generation()), Some(kept));
    assert_eq!(world.despawn(third.id(), third.generation()), Some(third));
    assert_all_paths(&mut world, &high);

    assert_eq!(
        world.despawn(recycled.id(), recycled.generation()),
        Some(recycled)
    );
    assert_all_paths(&mut world, &off);
}

#[test]
fn select_fog_breaks_ties_by_every_parameter_in_any_order() {
    let base = FogDesc {
        use_sky_color: false,
        ..fog(true, 0.25)
    };
    let variants = [
        base.clone(),
        FogDesc {
            use_sky_color: true,
            ..base.clone()
        },
        FogDesc {
            inscatter_anisotropy: base.inscatter_anisotropy + 0.125,
            ..base.clone()
        },
        FogDesc {
            inscatter_intensity: 0.5,
            ..base.clone()
        },
        FogDesc {
            color: [base.color[0] + 0.125, base.color[1], base.color[2]],
            ..base.clone()
        },
        FogDesc {
            base_height: 1.0,
            ..base.clone()
        },
        FogDesc {
            height_falloff: 0.5,
            ..base.clone()
        },
        FogDesc {
            density: 0.5,
            ..base.clone()
        },
    ];
    assert_eq!(select_fog(&[]), FogDesc::default());
    for (index, expected) in variants.iter().enumerate() {
        let tail = &variants[index..];
        let reversed: Vec<FogDesc> = tail.iter().rev().cloned().collect();
        assert_eq!(&select_fog(tail), expected);
        assert_eq!(&select_fog(&reversed), expected);
    }
}
