//! Regression tests for publishing the frame fog context to window and
//! texture cameras while the number of lights, volumes and passes changes.

use super::*;
use ornis_assets::scene::{FogOverrides, FogParameter, FogVolumeDesc, LightDesc, ShadowCast};

fn lights(count: usize) -> Vec<LightDesc> {
    (0..count)
        .map(|index| LightDesc::Directional {
            direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
                .expect("non-zero direction"),
            intensity: 1.0 + index as f32,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        })
        .collect()
}

fn passes(count: usize, filtered: bool) -> Vec<crate::render_targets::WindowCamera> {
    (0..count)
        .map(|index| crate::render_targets::WindowCamera {
            viewport: None,
            layers: if filtered { 0b100 } else { u16::MAX },
            order: 0,
            view_proj: glam::Mat4::IDENTITY,
            eye: Vec3::new(index as f32, 0.0, 5.0),
            entity_index: 0,
            primary: index == 0,
        })
        .collect()
}

fn add_volume(store: &mut SmartStore, id: &str, priority: f32) -> ornis_core::Entity {
    let entity = store.create_entity();
    store.insert(entity, ornis_core::SceneEntityId(id.to_owned()));
    store.insert(
        entity,
        FogVolumeDesc {
            priority,
            overrides: FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.2),
                ..FogOverrides::default()
            },
            ..FogVolumeDesc::default()
        },
    );
    entity
}

#[test]
fn publish_fog_context_follows_changing_lights_volumes_and_cameras() {
    let mut store = SmartStore::new();
    let first = add_volume(&mut store, "fog-a", 1.0);
    let window = WindowFrame::default();
    let textured = GpuTexturedMaterials::default();
    let mut scratch = FogFrameScratch::default();

    // (lights, windows, filtered windows, volumes)
    let steps = [
        (0usize, 0usize, false, 1usize),
        (1, 1, false, 1),
        (3, 3, true, 3),
        (1, 2, true, 1),
        (0, 0, false, 1),
        (2, 2, false, 0),
        (3, 3, true, 2),
        (0, 1, false, 0),
    ];
    let mut entities = vec![first];
    for (step, &(light_count, window_count, filtered, volume_count)) in steps.iter().enumerate() {
        while entities.len() < volume_count {
            let n = entities.len();
            entities.push(add_volume(
                &mut store,
                &format!("fog-{n}-b"),
                2.0 + n as f32,
            ));
        }
        while entities.len() > volume_count {
            let removed = entities.pop().expect("entity");
            store.destroy_entity(removed);
        }
        let batch_entities: Vec<ornis_core::Entity> =
            (0..window_count).map(|_| store.create_entity()).collect();
        let instances: Vec<InstanceData> = (0..window_count)
            .map(|_| InstanceData {
                model_matrix: glam::Mat4::IDENTITY,
                normal_matrix: glam::Mat4::IDENTITY,
                material_index: crate::renderer::MaterialIdx::from_raw(0),
            })
            .collect();
        let motion = vec![crate::antialias::MotionValidity::Valid; window_count];
        let window_passes = passes(window_count, filtered);
        super::window_views::publish_window_frame(
            Some(&window),
            &window_passes,
            super::window_views::WindowBatchRef {
                instances: &instances,
                entities: &batch_entities,
                motion: &motion,
                sphere_count: window_count as u32,
            },
            &store,
        );
        collect_fog_volumes_into(&store, &mut scratch);
        let frame_lights = lights(light_count);
        publish_fog_context(Some(&textured), Some(&window), &scratch, &frame_lights);

        let expected_lights = if volume_count == 0 {
            Vec::new()
        } else {
            frame_lights.clone()
        };
        assert_eq!(scratch.volumes.len(), volume_count, "step {step}");
        {
            let data = window.0.lock().unwrap();
            assert_eq!(
                data.fog_lights, expected_lights,
                "window lights, step {step}"
            );
            assert_eq!(
                data.fog_volumes, scratch.volumes,
                "window volumes, step {step}"
            );
            assert_eq!(data.fog_order, scratch.order, "window order, step {step}");
            assert_eq!(
                data.passes.len(),
                window_count,
                "window passes, step {step}"
            );
            assert_eq!(data.sphere_count, window_count as u32, "step {step}");
            let copied = if filtered { window_count } else { 0 };
            assert_eq!(data.instances.len(), copied, "instances, step {step}");
            assert_eq!(data.entities.len(), copied, "entities, step {step}");
            assert_eq!(data.motion.len(), copied, "motion, step {step}");
            assert_eq!(data.entity_layers.len(), copied, "layers, step {step}");
        }
        {
            let state = textured.0.lock().unwrap();
            assert_eq!(
                state.fog_lights, expected_lights,
                "texture lights, step {step}"
            );
            assert_eq!(
                state.fog_volumes, scratch.volumes,
                "texture volumes, step {step}"
            );
            assert_eq!(state.fog_order, scratch.order, "texture order, step {step}");
            assert_eq!(
                ornis_assets::blend_fog_volumes_in_order(
                    &state.fog_volumes,
                    &state.fog_order,
                    Vec3::ZERO
                ),
                ornis_assets::blend_fog_volumes(&scratch.volumes, Vec3::ZERO),
                "step {step}"
            );
        }
    }

    // Only one destination present must work as well.
    let _ = add_volume(&mut store, "fog-last", 0.0);
    collect_fog_volumes_into(&store, &mut scratch);
    publish_fog_context(None, Some(&window), &scratch, &lights(1));
    publish_fog_context(Some(&textured), None, &scratch, &lights(3));
    assert_eq!(window.0.lock().unwrap().fog_lights, lights(1));
    assert_eq!(textured.0.lock().unwrap().fog_lights, lights(3));
}
