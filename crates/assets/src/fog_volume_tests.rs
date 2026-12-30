use glam::Vec3;
use ornis_core::GlobalTransform;
use ornis_core::units::UnitQuat;

use super::{
    FogOverrides, FogParameter, FogVolumeDesc, FogVolumeMode, FogVolumeShape, PlacedFogVolume,
    blend_fog_volumes, blend_fog_volumes_in_order, collect_store_fog_volumes,
    collect_store_fog_volumes_filtered_into, collect_store_fog_volumes_into, sort_fog_volume_order,
};
use crate::scene::{EntityDesc, FogDesc, Scene, TransformDesc};

fn placed_global(id: &str, priority: f32, weight: f32, overrides: FogOverrides) -> PlacedFogVolume {
    PlacedFogVolume {
        stable_id: id.to_owned(),
        world_pose: GlobalTransform::IDENTITY,
        volume: FogVolumeDesc {
            mode: FogVolumeMode::Global,
            priority,
            weight,
            overrides,
        },
    }
}

fn placed_local_box(
    id: &str,
    priority: f32,
    pose: GlobalTransform,
    mode: FogVolumeMode,
    overrides: FogOverrides,
) -> PlacedFogVolume {
    PlacedFogVolume {
        stable_id: id.to_owned(),
        world_pose: pose,
        volume: FogVolumeDesc {
            mode,
            priority,
            weight: 1.0,
            overrides,
        },
    }
}

#[test]
fn priority_order_applies_higher_on_top_of_lower() {
    let low = placed_global(
        "z-low",
        0.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.05),
            color: FogParameter::overridden([0.2, 0.4, 0.8]),
            ..FogOverrides::default()
        },
    );
    let high = placed_global(
        "a-high",
        10.0,
        1.0,
        FogOverrides {
            density: FogParameter::overridden(0.3),
            ..FogOverrides::default()
        },
    );
    let blended = blend_fog_volumes(&[high.clone(), low.clone()], Vec3::ZERO);
    assert!(blended.enabled);
    assert!((blended.density - 0.3).abs() < 1e-6);
    assert_eq!(blended.color, [0.2, 0.4, 0.8]);
    assert_eq!(blended, blend_fog_volumes(&[low, high], Vec3::ZERO));
}

#[test]
fn equal_priority_breaks_ties_by_stable_id_not_slice_order() {
    let first = placed_global(
        "alpha",
        5.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.1),
            ..FogOverrides::default()
        },
    );
    let second = placed_global(
        "beta",
        5.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.9),
            ..FogOverrides::default()
        },
    );
    let ab = blend_fog_volumes(&[first.clone(), second.clone()], Vec3::ZERO);
    let ba = blend_fog_volumes(&[second, first], Vec3::ZERO);
    assert_eq!(ab, ba);
    assert!((ab.density - 0.9).abs() < 1e-6);
}

#[test]
fn local_box_blends_inside_boundary_shell_and_outside() {
    let base = placed_global(
        "base",
        0.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.1),
            color: FogParameter::overridden([0.0, 0.0, 0.0]),
            ..FogOverrides::default()
        },
    );
    let local = placed_local_box(
        "cave",
        1.0,
        GlobalTransform {
            translation: Vec3::new(10.0, 0.0, 0.0),
            rotation: UnitQuat::IDENTITY,
            scale: Vec3::ONE,
        },
        FogVolumeMode::Local {
            shape: FogVolumeShape::Box {
                half_extents: [2.0, 2.0, 2.0],
            },
            blend_distance: 4.0,
        },
        FogOverrides {
            density: FogParameter::overridden(0.5),
            color: FogParameter::overridden([0.8, 0.4, 0.2]),
            ..FogOverrides::default()
        },
    );
    let vols = [base, local];

    let inside = blend_fog_volumes(&vols, Vec3::new(10.0, 0.0, 0.0));
    let boundary = blend_fog_volumes(&vols, Vec3::new(12.0, 0.0, 0.0));
    assert!((inside.density - 0.5).abs() < 1e-6);
    assert!((boundary.density - 0.5).abs() < 1e-6);
    assert_eq!(inside.color, [0.8, 0.4, 0.2]);

    let mid = blend_fog_volumes(&vols, Vec3::new(14.0, 0.0, 0.0));
    assert!((mid.density - 0.4).abs() < 1e-6);
    assert!((mid.color[0] - 0.6).abs() < 1e-6);
    assert!((mid.color[1] - 0.3).abs() < 1e-6);
    assert!((mid.color[2] - 0.15).abs() < 1e-6);

    let edge = blend_fog_volumes(&vols, Vec3::new(16.0, 0.0, 0.0));
    let outside = blend_fog_volumes(&vols, Vec3::new(25.0, 0.0, 0.0));
    assert!((edge.density - 0.1).abs() < 1e-6);
    assert!((outside.density - 0.1).abs() < 1e-6);
    assert_eq!(outside.color, [0.0, 0.0, 0.0]);
}

#[test]
fn override_flags_weights_and_bool_semantics_match_hdrp() {
    let base = placed_global(
        "base",
        0.0,
        1.0,
        FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.2),
            height_falloff: FogParameter::overridden(0.4),
            use_sky_color: FogParameter::overridden(true),
            ..FogOverrides::default()
        },
    );
    let partial = placed_global(
        "partial",
        1.0,
        0.5,
        FogOverrides {
            density: FogParameter::overridden(0.6),
            height_falloff: FogParameter::new(9.0),
            use_sky_color: FogParameter::overridden(false),
            ..FogOverrides::default()
        },
    );
    let zero_weight = placed_global(
        "zero",
        2.0,
        0.0,
        FogOverrides {
            enabled: FogParameter::overridden(false),
            density: FogParameter::overridden(99.0),
            ..FogOverrides::default()
        },
    );
    let out = blend_fog_volumes(&[base, partial, zero_weight], Vec3::ZERO);
    assert!(out.enabled, "zero-weight volume must not flip bool");
    assert!(!out.use_sky_color, "weight>0 volume flips overridden bool");
    assert!((out.density - 0.4).abs() < 1e-6);
    assert!((out.height_falloff - 0.4).abs() < 1e-6);
}

#[test]
fn legacy_fog_scene_loads_as_global_volume_and_ron_round_trips() {
    let legacy_ron = r#"
Scene(
    format: 2,
    name: "legacy-fog",
    entities: [
        (
            id: "env",
            name: "Env",
            components: {
                "Fog": {
                    "enabled": true,
                    "color": [0.3, 0.4, 0.5],
                    "density": 0.15,
                    "height_falloff": 0.2,
                    "base_height": 1.5,
                    "use_sky_color": false,
                    "inscatter_intensity": 0.6,
                    "inscatter_anisotropy": 0.7
                }
            }
        )
    ]
)
"#;
    let Ok(legacy_scene) = Scene::from_ron(legacy_ron) else {
        panic!("legacy scene should parse");
    };
    let legacy_vols = legacy_scene.fog_volumes();
    assert_eq!(legacy_vols.len(), 1);
    assert_eq!(legacy_vols[0].volume.mode, FogVolumeMode::Global);
    assert_eq!(legacy_vols[0].volume.priority, 0.0);
    assert_eq!(legacy_vols[0].volume.weight, 1.0);
    let env_fog = legacy_scene.environment().fog;
    assert!(env_fog.enabled);
    assert!((env_fog.density - 0.15).abs() < 1e-6);
    assert_eq!(env_fog.color, [0.3, 0.4, 0.5]);

    let mut scene = Scene {
        name: "volumes".to_owned(),
        format: crate::SCENE_FORMAT_CURRENT,
        ..Scene::default()
    };
    let global_vol = FogVolumeDesc {
        mode: FogVolumeMode::Global,
        priority: 0.0,
        weight: 1.0,
        overrides: FogOverrides {
            enabled: FogParameter::overridden(true),
            density: FogParameter::overridden(0.05),
            ..FogOverrides::default()
        },
    };
    let local_vol = FogVolumeDesc {
        mode: FogVolumeMode::Local {
            shape: FogVolumeShape::Box {
                half_extents: [3.0, 3.0, 3.0],
            },
            blend_distance: 2.0,
        },
        priority: 5.0,
        weight: 1.0,
        overrides: FogOverrides {
            density: FogParameter::overridden(0.45),
            ..FogOverrides::default()
        },
    };
    let mut e_global = EntityDesc {
        id: Some("global-fog".to_owned()),
        name: "Global Fog".to_owned(),
        ..EntityDesc::default()
    };
    let Ok(gv_json) = serde_json::to_value(&global_vol) else {
        panic!("global vol serializes");
    };
    e_global.components.insert("FogVolume".to_owned(), gv_json);

    let mut e_local = EntityDesc {
        id: Some("local-fog".to_owned()),
        name: "Local Fog".to_owned(),
        transform: TransformDesc {
            translation: Vec3::new(10.0, 0.0, 0.0),
            ..TransformDesc::IDENTITY
        },
        ..EntityDesc::default()
    };
    let Ok(lv_json) = serde_json::to_value(&local_vol) else {
        panic!("local vol serializes");
    };
    e_local.components.insert("FogVolume".to_owned(), lv_json);
    scene.entities.push(e_global);
    scene.entities.push(e_local);

    let Ok(ron_text) = scene.to_ron() else {
        panic!("scene serializes to RON");
    };
    let Ok(reloaded) = Scene::from_ron(&ron_text) else {
        panic!("scene reloads from RON");
    };
    assert!((reloaded.fog_at(Vec3::ZERO).density - 0.05).abs() < 1e-6);
    assert!((reloaded.fog_at(Vec3::new(10.0, 0.0, 0.0)).density - 0.45).abs() < 1e-6);
}

#[path = "fog_volume_review_tests.rs"]
mod review;

#[path = "fog_volume_filter_tests.rs"]
mod filter;
