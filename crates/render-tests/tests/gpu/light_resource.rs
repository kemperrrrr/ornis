//! X3 (S5e) gate: lighting as a world resource — `RenderSubmit` no
//! longer hardcodes `set_lights`; ambient and directionals come from the
//! `RenderLights` resource (written by the scene loader, defaulted to
//! the legacy rig). The probe renders the harness scene twice — with
//! the exact legacy hardcoded arguments vs the resource converted
//! through the same `set_lights_args` canon the system uses — and
//! requires identical pixels. Headless — lavapipe on CI, any adapter
//! locally; skipped when no adapter is found. Harness in `common`.

// The harness is shared across the gate binaries; this gate uses only
// the device and render path, not the sequential reference.
#[allow(dead_code)]
use super::common;

use ornis_assets::scene::{
    CameraDesc, CameraProjection, EntityDesc, LightDesc, MaterialDesc, MeshDesc, Scene, ShadowCast,
    TransformDesc,
};
use ornis_core::units::{Clamped01, PositiveF32};
use ornis_render::RenderLights;

/// The legacy rig as scene data — what `RenderLights::default`
/// reproduces and what `RenderSubmit` hardcoded before X3.
fn legacy_scene() -> Scene {
    Scene {
        name: "light probe".into(),
        entities: vec![EntityDesc {
            name: "sphere".into(),
            transform: TransformDesc::from_translation(glam::Vec3::new(1.0, 2.0, 3.0)),
            mesh: MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(2.0),
                segments: 48,
                rings: 32,
            },
            material: MaterialDesc::Metal {
                base_color: [0.9, 0.8, 0.2],
                roughness: Clamped01::new(0.2),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(1.0),
            },
            mesh_attributes: None,
            material_images: None,
            ..EntityDesc::default()
        }],
        lights: vec![
            LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(1.0, 1.0, 1.0))
                    .expect("non-zero direction"),
                intensity: 0.6,
                color: [1.0, 1.0, 1.0],
                shadow: ShadowCast::Disabled,
            },
            LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(-0.5, 0.5, -0.5))
                    .expect("non-zero direction"),
                intensity: 0.3,
                color: [0.8, 0.8, 1.0],
                shadow: ShadowCast::Disabled,
            },
        ],
        camera: CameraDesc {
            position: glam::Vec3::new(0.0, 2.5, 9.0),
            target: glam::Vec3::ZERO,
            up: ornis_core::units::UnitVec3::Y,
            fov: ornis_core::units::Degrees::new(60.0),
            near: ornis_core::units::Meters::new(0.1),
            far: ornis_core::units::Meters::new(100.0),
            projection: CameraProjection::Perspective,
            ..CameraDesc::default()
        },
        ambient: [0.10, 0.10, 0.15],
        ..Scene::default()
    }
}

#[test]
fn world_lights_reproduce_legacy_rig_pixels() {
    common::with_headless_scene(|scene| {
        // Legacy path: the exact arguments `RenderSubmit` inlined.
        let legacy = common::render_frame_pixels(scene, |plan, context| {
            scene.renderer.set_lights(
                context.queue,
                [0.10, 0.10, 0.15],
                &[
                    LightDesc::Directional {
                        direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(
                            1.0, 1.0, 1.0,
                        ))
                        .expect("non-zero direction"),
                        intensity: 0.6,
                        color: [1.0, 1.0, 1.0],
                        shadow: ShadowCast::Disabled,
                    },
                    LightDesc::Directional {
                        direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(
                            -0.5, 0.5, -0.5,
                        ))
                        .expect("non-zero direction"),
                        intensity: 0.3,
                        color: [0.8, 0.8, 1.0],
                        shadow: ShadowCast::Disabled,
                    },
                ],
            );
            plan.render(context, &scene.renderer, &scene.mesh, 1);
        });
        // X3 path: the rig flows Scene -> `RenderLights` resource ->
        // the same `set_lights_args` conversion the system uses.
        let world = ornis_render::RenderWorld::from_scene(&legacy_scene());
        let lights = world
            .engine()
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("scene loader publishes RenderLights");
        let driven = common::render_frame_pixels(scene, |plan, context| {
            scene.renderer.set_lights(
                context.queue,
                lights.ambient.to_linear_rgb().as_array(),
                &lights.set_lights_args(),
            );
            plan.render(context, &scene.renderer, &scene.mesh, 1);
        });
        assert_eq!(
            legacy, driven,
            "X3: world-driven lights must be pixel-identical"
        );
    });
}
