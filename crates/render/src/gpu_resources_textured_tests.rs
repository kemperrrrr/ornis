// qual:allow(srp, file_length=1538) reason: "the native textured submit cases share one engine setup and one readback, with the particle sprite atlas packing, format gate, slot pinning and RenderSubmit integration cases"
//! Native submit and textured draw integration tests.

use super::*;
use ornis_assets::material_images::MaterialImages;
use ornis_core::Engine;
use ornis_core::units::{Clamped01, PositiveF32};
use ornis_texture::{CpuImage, TextureImage};

fn image(pixel: [u8; 4]) -> MaterialImages {
    MaterialImages {
        base_color: Some(TextureImage::Rgba8(
            CpuImage::from_rgba8(1, 1, pixel.to_vec()).unwrap(),
        )),
        ..Default::default()
    }
}

#[test]
fn untexturing_keeps_the_receiver_layer() {
    // The untextured copy is a new table row, not a new layer: a decal mask
    // must still see the object's layer.
    let mut upload = crate::extraction::FrameUpload::default();
    upload
        .materials
        .push(ornis_core::OpenPBRMaterial::default());
    upload.material_images.push(Some(image([255, 0, 0, 255])));
    let packed = crate::renderer::MaterialIdx::with_layer(0, 3);
    let mut shared = std::collections::HashMap::new();
    let untextured = untexture_material(&mut upload, &mut shared, packed);
    assert_eq!(
        untextured.layer(),
        3,
        "the layer survives the untextured copy"
    );
    assert_eq!(untextured.index(), 1, "a new table row holds the copy");
}

fn add_mesh(store: &mut SmartStore, x: f32, textured: bool) -> ornis_core::Entity {
    let entity = store.create_entity();
    store.insert(
        entity,
        TransformDesc::from_translation(Vec3::new(x, 0.0, 0.0)),
    );
    store.insert(
        entity,
        MeshDesc::Custom {
            positions: vec![
                [-0.7, -0.7, 0.0],
                [0.7, -0.7, 0.0],
                [0.7, 0.7, 0.0],
                [-0.7, 0.7, 0.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
        },
    );
    store.insert(
        entity,
        MaterialDesc::Dielectric {
            base_color: [1.0; 3],
            roughness: Clamped01::new(0.5),
            emission: [0.0; 3],
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
    if textured {
        store.insert(entity, image([255, 0, 0, 255]));
        store.insert(
            entity,
            ornis_assets::scene::MeshAttributes {
                normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
                uvs: Some(vec![[0.25, 0.25]; 4]),
                tangents: Some(vec![[1.0, 0.0, 0.0, 1.0]; 4]),
                ..Default::default()
            },
        );
    }
    entity
}

pub(super) fn setup(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    forward: bool,
) -> (Engine, ornis_core::Entity) {
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().unwrap();
    let sphere = store.create_entity();
    store.insert(
        sphere,
        TransformDesc::from_translation(Vec3::new(0.0, -3.0, 0.0)),
    );
    store.insert(
        sphere,
        MeshDesc::Sphere {
            radius: PositiveF32::expect_valid(0.3),
            segments: 8,
            rings: 6,
        },
    );
    store.insert(
        sphere,
        MaterialDesc::Matte {
            base_color: [1.0; 3],
            roughness: Clamped01::new(0.5),
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
    add_mesh(store, -1.0, false);
    let textured = add_mesh(store, 1.0, true);
    let config = super::tests::surface_config(64);
    let mut renderer = Renderer3D::new(device, &config, 1);
    renderer.set_anti_alias(crate::AntiAliasMode::Off);
    let frame3d = if forward {
        renderer.ensure_textured_forward(device, queue);
        RenderFrame3D::new_textured_forward(config.format, (64, 64), crate::Bloom::Off)
    } else {
        renderer.ensure_textured_gbuffer(device, queue);
        RenderFrame3D::new_textured(config.format, (64, 64), crate::Bloom::Off)
    };
    engine
        .world_mut()
        .insert(Mutex::new(crate::camera::OrbitCamera::looking_at(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
        )));
    let lights = RenderLights {
        ambient: ornis_core::Color::linear_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    };
    engine.world_mut().insert(lights);
    engine.world_mut().insert(GpuDevice(device.clone()));
    engine.world_mut().insert(GpuQueue(queue.clone()));
    engine.world_mut().insert(GpuSurfaceState {
        size: (64, 64),
        format: config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
    });
    engine
        .world_mut()
        .insert(Mutex::new(GpuFrameState { renderer, frame3d }));
    engine.world_mut().insert(GpuCustomMeshes::default());
    install_textured_materials(&mut engine);
    (engine, textured)
}

// qual:allow(dry, boilerplate) reason: "the readback copies the surface into a byte buffer the assertions compare"
pub(super) fn pixels(engine: &Engine, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
    let resources = engine.world().resources();
    let customs = resources
        .get::<GpuCustomMeshes>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let state = resources
        .get::<GpuTexturedMaterials>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let (plain, textured) = mixed_draws(&customs, state.instance_count, &state, &|_| true);
    assert!(!textured.is_empty());
    assert_eq!(
        plain.iter().map(|d| d.instance_slot).collect::<Vec<_>>(),
        [1]
    );
    assert_eq!(
        textured
            .iter()
            .map(|d| d.instance_offset)
            .collect::<Vec<_>>(),
        (2..2 + textured.len() as u32).collect::<Vec<_>>()
    );
    let mesh = crate::mesh::create_sphere(device, 1.0, 8, 6);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    let mut frame = resources
        .get::<Mutex<GpuFrameState>>()
        .unwrap()
        .lock()
        .unwrap();
    let GpuFrameState { renderer, frame3d } = &mut *frame;
    frame3d
        .render_textured(
            crate::render_backend::RenderContext {
                device,
                queue,
                encoder: &mut encoder,
                target: &view,
            },
            renderer,
            &mesh,
            state.instance_count,
            &plain,
            &textured,
        )
        .unwrap();
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 64 * 64 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(64),
            },
        },
        wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let bytes = slice.get_mapped_range().unwrap().to_vec();
    buffer.unmap();
    bytes
}

#[test]
fn native_deferred_emissive_images_reach_the_frame() {
    let Some((device, queue)) = crate::try_headless_device() else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
        );
        return;
    };
    let (mut engine, entity) = setup(&device, &queue, false);
    let material = MaterialDesc::Unlit { color: [3.0; 3] };
    let emissive = |pixel| MaterialImages {
        emissive: image(pixel).base_color,
        ..Default::default()
    };
    let store = engine.world_mut().store_mut().unwrap();
    store.insert(entity, material);
    store.insert(entity, emissive([255, 0, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None
    );
    let red = pixels(&engine, &device, &queue);
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, emissive([0, 255, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    let green = pixels(&engine, &device, &queue);
    assert!(red.chunks_exact(4).any(|p| p[0] > p[1].saturating_add(20)));
    assert!(
        green
            .chunks_exact(4)
            .any(|p| p[1] > p[0].saturating_add(20))
    );
    let left = |p: &[u8]| {
        p.chunks_exact(64 * 4)
            .flat_map(|row| row[..32 * 4].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        left(&red),
        left(&green),
        "plain neighbor must remain unchanged"
    );
}

#[test]
fn forward_mixed_preserves_depth_and_samples_emission() {
    let Some((device, queue)) = crate::try_headless_device() else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
        );
        return;
    };
    let (mut engine, near) = setup(&device, &queue, true);
    let emissive = |pixel| MaterialImages {
        emissive: image(pixel).base_color,
        ..Default::default()
    };
    let store = engine.world_mut().store_mut().unwrap();
    store.insert(
        near,
        MaterialDesc::Unlit {
            color: [3.0, 3.0, 3.0],
        },
    );
    store.insert(near, emissive([255, 0, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None
    );
    let red = pixels(&engine, &device, &queue);
    let store = engine.world_mut().store_mut().unwrap();
    let far = add_mesh(store, 1.0, true);
    store.insert(
        far,
        TransformDesc::from_translation(Vec3::new(1.0, 0.0, -0.5)),
    );
    store.insert(
        far,
        MaterialDesc::Unlit {
            color: [3.0, 3.0, 3.0],
        },
    );
    store.insert(far, emissive([0, 255, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        pixels(&engine, &device, &queue),
        red,
        "farther textured draw must not erase the first"
    );
    engine.world_mut().store_mut().unwrap().insert(
        far,
        TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.5)),
    );
    RenderSubmit.run(engine.world().resources());
    let green = pixels(&engine, &device, &queue);
    assert_ne!(
        green, red,
        "nearer green emissive map must affect the frame"
    );
    assert!(
        red.chunks_exact(4).any(|p| p[0] > p[1].saturating_add(20)),
        "red emission is visible"
    );
    assert!(
        green
            .chunks_exact(4)
            .any(|p| p[1] > p[0].saturating_add(20)),
        "green emission is visible"
    );
    let left = |p: &[u8]| {
        p.chunks_exact(64 * 4)
            .flat_map(|row| row[..32 * 4].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_eq!(left(&red), left(&green), "plain neighbor remains intact");
}

#[test]
fn native_submit_accepts_textured_screen_ao_plans() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let (engine, _) = setup(&device, &queue, false);
    for method in [crate::ao::AoMethod::Ssao, crate::ao::AoMethod::Gtao] {
        let settings = crate::ao::AoSettings::new(method, 0.5, 1.0, 0.025).unwrap();
        {
            let mut frame = engine
                .world()
                .resources()
                .get::<Mutex<GpuFrameState>>()
                .unwrap()
                .lock()
                .unwrap();
            frame.frame3d = RenderFrame3D::new_textured_with_ao(
                wgpu::TextureFormat::Rgba8Unorm,
                (64, 64),
                crate::Bloom::Off,
                crate::ao::AoWiring::new(settings),
            );
        }
        RenderSubmit.run(engine.world().resources());
        assert_eq!(
            engine
                .world()
                .resources()
                .get::<GpuTexturedMaterials>()
                .unwrap()
                .last_error(),
            None,
        );
        assert!(
            pixels(&engine, &device, &queue)
                .chunks_exact(4)
                .any(|p| p[0] > 0),
            "{method:?} native frame must draw"
        );
    }
}

#[test]
// qual:allow(complexity, max_function_lines=143) reason: "one submit covers the mixed instances and the rejected image in the same engine"
fn submit_routes_mixed_instances_and_reports_bad_images() {
    let Some((device, queue)) = crate::try_headless_device() else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
        );
        return;
    };
    let (mut engine, entity) = setup(&device, &queue, false);
    RenderSubmit.run(engine.world().resources());
    let state = engine
        .world()
        .resources()
        .get::<GpuTexturedMaterials>()
        .unwrap();
    assert_eq!(state.last_error(), None);
    let red = pixels(&engine, &device, &queue);
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, image([0, 255, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    let green = pixels(&engine, &device, &queue);
    assert_ne!(red, green, "uploaded image changes rendered pixels");
    let left = |p: &[u8]| {
        p.chunks_exact(64 * 4)
            .flat_map(|row| row[..32 * 4].iter().copied())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        left(&red),
        left(&green),
        "untextured neighbor remains unchanged"
    );
    let invalid = MaterialImages {
        base_color: Some(TextureImage::Rgba8(CpuImage::new(1, 1, Vec::<u8>::new()))),
        ..Default::default()
    };
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, invalid);
    RenderSubmit.run(engine.world().resources());
    let state = engine
        .world()
        .resources()
        .get::<GpuTexturedMaterials>()
        .unwrap();
    assert!(
        state
            .last_error()
            .unwrap()
            .contains("material image upload")
    );
    engine.world_mut().store_mut().unwrap().insert(
        entity,
        TransformDesc::from_translation(Vec3::new(0.5, 0.0, 0.0)),
    );
    RenderSubmit.run(engine.world().resources());
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, image([0, 255, 0, 255]));
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None
    );
    let recovered = pixels(&engine, &device, &queue);
    assert_ne!(recovered, green, "recovered frame contains the new pose");

    {
        let frame = engine
            .world()
            .resources()
            .get::<Mutex<GpuFrameState>>()
            .unwrap()
            .lock()
            .unwrap();
        frame.renderer.set_anti_alias(crate::AntiAliasMode::Taa);
    }
    RenderSubmit.run(engine.world().resources());
    assert!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error()
            .unwrap()
            .contains("without TAA")
    );
    engine.world_mut().store_mut().unwrap().insert(
        entity,
        TransformDesc::from_translation(Vec3::new(1.0, 0.0, 0.0)),
    );
    RenderSubmit.run(engine.world().resources());
    {
        let frame = engine
            .world()
            .resources()
            .get::<Mutex<GpuFrameState>>()
            .unwrap()
            .lock()
            .unwrap();
        frame.renderer.set_anti_alias(crate::AntiAliasMode::Off);
    }
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        pixels(&engine, &device, &queue),
        green,
        "pose changes drained during failed frames are restored"
    );
    {
        let mut frame = engine
            .world()
            .resources()
            .get::<Mutex<GpuFrameState>>()
            .unwrap()
            .lock()
            .unwrap();
        frame.frame3d.set_parallel_recording(true);
    }
    RenderSubmit.run(engine.world().resources());
    assert!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error()
            .unwrap()
            .contains("parallel recording")
    );
}

#[test]
fn textured_morph_draws_without_maps_and_plain_morph_stays() {
    let mut store = SmartStore::new();
    let plain = add_mesh(&mut store, -1.0, false);
    let textured = add_mesh(&mut store, 1.0, true);
    let targets =
        ornis_animation::MorphTargets::new(vec![ornis_animation::MorphTarget::positions(
            vec![[0.0; 3]; 4],
        )]);
    store.insert_cold(plain, targets.clone());
    let mut upload = crate::extraction::extract_render_data(&store);
    assert_eq!(
        degrade_unsupported_textured(&store, &mut upload, false).drawn_without_maps,
        0
    );
    store.insert_cold(textured, targets);
    let mut upload = crate::extraction::extract_render_data(&store);
    assert_eq!(
        degrade_unsupported_textured(&store, &mut upload, false).drawn_without_maps,
        1
    );
    let entry = upload
        .custom_meshes
        .iter()
        .find(|entry| entry.entity == textured)
        .expect("morph mesh stays in the frame");
    assert!(upload.material_images[entry.instance.material_index.index()].is_none());
}

#[test]
fn textured_cpu_skinned_mesh_draws_without_maps() {
    let mut store = SmartStore::new();
    let entity = add_mesh(&mut store, 0.0, true);
    let skeleton = store.create_entity();
    let positions = vec![[-0.7, -0.7, 0.0], [0.7, -0.7, 0.0], [0.0, 0.7, 0.0]];
    let skin = SkinnedMesh::new(
        skeleton,
        vec![[0; 4]; 3],
        vec![[1.0, 0.0, 0.0, 0.0]; 3],
        positions,
        vec![[0.0, 0.0, 1.0]; 3],
        vec![[0.0; 2]; 3],
        vec![0, 1, 2],
    );
    store.insert(entity, skin);
    let mut upload = crate::extraction::extract_render_data(&store);
    assert_eq!(upload.custom_meshes.len(), 1);
    assert_eq!(
        degrade_unsupported_textured(&store, &mut upload, false).drawn_without_maps,
        1
    );
    assert!(
        upload.material_images[upload.custom_meshes[0].instance.material_index.index()].is_none()
    );
    store.insert(entity, MaterialImages::default());
    let mut plain = crate::extraction::extract_render_data(&store);
    assert_eq!(
        degrade_unsupported_textured(&store, &mut plain, false).drawn_without_maps,
        0
    );
    assert_eq!(
        degrade_unsupported_textured(&store, &mut plain, true).omitted_gpu_skinned,
        0
    );
    assert_eq!(plain.custom_meshes.len(), 1);
}

#[test]
fn two_textured_spheres_share_one_plain_material() {
    let mut store = SmartStore::new();
    for x in [-1.0, 1.0] {
        let entity = store.create_entity();
        store.insert(
            entity,
            TransformDesc::from_translation(Vec3::new(x, 0.0, 0.0)),
        );
        store.insert(
            entity,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(0.3),
                segments: 8,
                rings: 6,
            },
        );
        store.insert(
            entity,
            MaterialDesc::Dielectric {
                base_color: [1.0; 3],
                roughness: Clamped01::new(0.5),
                emission: [0.0; 3],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        store.insert(entity, image([255, 0, 0, 255]));
    }
    let mut upload = crate::extraction::extract_render_data(&store);
    let before = upload.materials.len();
    let report = degrade_unsupported_textured(&store, &mut upload, false);
    assert_eq!(report.drawn_without_maps, 2);
    assert_eq!(report.omitted_gpu_skinned, 0);
    assert_eq!(upload.materials.len(), before + 1);
    assert_eq!(
        upload.instances[0].material_index,
        upload.instances[1].material_index
    );
    assert!(upload.material_images[upload.instances[0].material_index.index()].is_none());
}

#[test]
fn gpu_skinned_forward_is_omitted_and_counted() {
    let mut store = SmartStore::new();
    let entity = add_mesh(&mut store, 0.0, true);
    let skeleton = store.create_entity();
    store.insert(
        entity,
        SkinnedMesh::new(
            skeleton,
            vec![[0; 4]; 4],
            vec![[1.0, 0.0, 0.0, 0.0]; 4],
            vec![[0.0; 3]; 4],
            vec![[0.0, 0.0, 1.0]; 4],
            vec![[0.0; 2]; 4],
            vec![0, 1, 2, 0, 2, 3],
        ),
    );
    let mut upload = crate::extraction::extract_render_data(&store);
    upload.custom_meshes[0].skinning = ornis_animation::SkinningMode::Gpu;
    let report = degrade_unsupported_textured(&store, &mut upload, true);
    assert_eq!(report.omitted_gpu_skinned, 1);
    assert!(upload.custom_meshes.is_empty());
}

#[test]
fn textured_counts_log_only_when_a_counter_rises() {
    let mut state = TexturedMaterials::default();
    let busy = TexturedDegradeCounts {
        drawn_without_maps: 2,
        ..TexturedDegradeCounts::default()
    };
    assert!(note_textured_counts(&mut state, TexturedDegradeCounts::default()).is_none());
    assert!(note_textured_counts(&mut state, busy).is_some());
    assert!(note_textured_counts(&mut state, busy).is_none());
    let quieter = TexturedDegradeCounts {
        drawn_without_maps: 1,
        ..TexturedDegradeCounts::default()
    };
    assert!(note_textured_counts(&mut state, quieter).is_none());
    assert!(note_textured_counts(&mut state, TexturedDegradeCounts::default()).is_none());
    assert!(note_textured_counts(&mut state, busy).is_some());
    let host = GpuTexturedMaterials(std::sync::Mutex::new(state));
    assert_eq!(host.degrade_counts(), busy);
}

#[test]
fn different_materials_get_different_plain_slots() {
    let mut store = SmartStore::new();
    for (x, pixel) in [(-1.0, [255, 0, 0, 255]), (1.0, [0, 255, 0, 255])] {
        let entity = store.create_entity();
        store.insert(
            entity,
            TransformDesc::from_translation(Vec3::new(x, 0.0, 0.0)),
        );
        store.insert(
            entity,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(0.3),
                segments: 8,
                rings: 6,
            },
        );
        store.insert(
            entity,
            MaterialDesc::Dielectric {
                base_color: [1.0; 3],
                roughness: Clamped01::new(0.5),
                emission: [0.0; 3],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        store.insert(entity, image(pixel));
    }
    let mut upload = crate::extraction::extract_render_data(&store);
    let before = upload.materials.len();
    let report = degrade_unsupported_textured(&store, &mut upload, false);
    assert_eq!(report.drawn_without_maps, 2);
    assert_eq!(upload.materials.len(), before + 2);
    assert_ne!(
        upload.instances[0].material_index,
        upload.instances[1].material_index
    );
}

#[test]
fn a_sphere_and_a_morph_mesh_share_one_plain_slot() {
    let mut store = SmartStore::new();
    let sphere = store.create_entity();
    store.insert(
        sphere,
        TransformDesc::from_translation(Vec3::new(-1.0, 0.0, 0.0)),
    );
    store.insert(
        sphere,
        MeshDesc::Sphere {
            radius: PositiveF32::expect_valid(0.3),
            segments: 8,
            rings: 6,
        },
    );
    store.insert(
        sphere,
        MaterialDesc::Dielectric {
            base_color: [1.0; 3],
            roughness: Clamped01::new(0.5),
            emission: [0.0; 3],
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
    store.insert(sphere, image([255, 0, 0, 255]));
    let morph = add_mesh(&mut store, 1.0, true);
    store.insert_cold(
        morph,
        ornis_animation::MorphTargets::new(vec![ornis_animation::MorphTarget::positions(vec![
            [0.0; 3];
            4
        ])]),
    );
    let mut upload = crate::extraction::extract_render_data(&store);
    let before = upload.materials.len();
    let report = degrade_unsupported_textured(&store, &mut upload, false);
    assert_eq!(report.drawn_without_maps, 2);
    assert_eq!(upload.materials.len(), before + 1);
    let mesh = upload
        .custom_meshes
        .iter()
        .find(|entry| entry.entity == morph)
        .expect("morph mesh stays");
    assert_eq!(
        upload.instances[0].material_index,
        mesh.instance.material_index
    );
}

#[test]
fn gpu_skinned_deferred_draws_without_maps() {
    let mut store = SmartStore::new();
    let entity = add_mesh(&mut store, 0.0, true);
    let skeleton = store.create_entity();
    store.insert(
        entity,
        SkinnedMesh::new(
            skeleton,
            vec![[0; 4]; 4],
            vec![[1.0, 0.0, 0.0, 0.0]; 4],
            vec![[0.0; 3]; 4],
            vec![[0.0, 0.0, 1.0]; 4],
            vec![[0.0; 2]; 4],
            vec![0, 1, 2, 0, 2, 3],
        ),
    );
    let mut upload = crate::extraction::extract_render_data(&store);
    upload.custom_meshes[0].skinning = ornis_animation::SkinningMode::Gpu;
    let report = degrade_unsupported_textured(&store, &mut upload, false);
    assert_eq!(report.omitted_gpu_skinned, 0);
    assert_eq!(report.drawn_without_maps, 1);
    assert_eq!(upload.custom_meshes.len(), 1);
    assert!(
        upload.material_images[upload.custom_meshes[0].instance.material_index.index()].is_none()
    );
}

#[test]
fn omitting_one_gpu_skinned_mesh_keeps_the_other() {
    let mut store = SmartStore::new();
    let kept = add_mesh(&mut store, -1.0, false);
    let omitted = add_mesh(&mut store, 1.0, true);
    let skeleton = store.create_entity();
    store.insert(
        omitted,
        SkinnedMesh::new(
            skeleton,
            vec![[0; 4]; 4],
            vec![[1.0, 0.0, 0.0, 0.0]; 4],
            vec![[0.0; 3]; 4],
            vec![[0.0, 0.0, 1.0]; 4],
            vec![[0.0; 2]; 4],
            vec![0, 1, 2, 0, 2, 3],
        ),
    );
    let mut upload = crate::extraction::extract_render_data(&store);
    for entry in &mut upload.custom_meshes {
        if entry.entity == omitted {
            entry.skinning = ornis_animation::SkinningMode::Gpu;
        }
    }
    let report = degrade_unsupported_textured(&store, &mut upload, true);
    assert_eq!(report.omitted_gpu_skinned, 1);
    assert_eq!(upload.custom_meshes.len(), 1);
    assert_eq!(upload.custom_meshes[0].entity, kept);
}

#[test]
fn a_repeated_present_error_keeps_one_message() {
    let mut state = TexturedMaterials::default();
    assert!(note_present_error(&mut state, "pipeline missing"));
    assert!(!note_present_error(&mut state, "pipeline missing"));
    assert!(note_present_error(&mut state, "other"));
    state.present_error = None;
    assert!(note_present_error(&mut state, "other"));
    assert!(!note_present_error(&mut state, "other"));
}

#[test]
// qual:allow(dry, boilerplate) reason: "the stale view is the ready view with one lane replaced"
fn native_textured_submit_uses_split_view_and_falls_back_when_stale() {
    use ornis_assets::mesh_views::{ImportedMeshView, ImportedMeshViews, TexturedView};
    let Some((device, queue)) = crate::try_headless_device() else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
        );
        return;
    };
    let (mut engine, entity) = setup(&device, &queue, false);
    let store = engine.world().store().unwrap();
    let mesh = store
        .read_lane::<MeshDesc>()
        .unwrap()
        .get(entity)
        .unwrap()
        .clone();
    let mut attrs = store
        .read_lane::<ornis_assets::scene::MeshAttributes>()
        .unwrap()
        .get(entity)
        .unwrap()
        .clone();
    let (positions, indices) = mesh.as_custom().unwrap();
    let original = ImportedMeshView {
        positions: positions.to_vec(),
        indices: indices.to_vec(),
        normals: attrs.normals.clone(),
        uvs: attrs.uvs.clone(),
        tangents: attrs.tangents.clone(),
        joints: None,
        weights: None,
        morph_targets: vec![],
        morph_weights: vec![],
        target_names: vec![],
        origins: Vec::new(),
    };
    let mut split = original.clone();
    split.positions.push(split.positions[0]);
    let normal = split.normals.as_ref().unwrap()[0];
    let uv = split.uvs.as_ref().unwrap()[0];
    split.normals.as_mut().unwrap().push(normal);
    split.uvs.as_mut().unwrap().push(uv);
    split.tangents.as_mut().unwrap().push([1.0, 0.0, 0.0, -1.0]);
    split.indices[0] = 4;
    attrs.mesh_views = Some(ImportedMeshViews {
        original,
        textured: TexturedView::Ready(Box::new(split)),
    });
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, attrs.clone());
    let upload =
        crate::extraction::extract_textured_with_changes(engine.world().store().unwrap()).0;
    let entry = upload
        .custom_meshes
        .iter()
        .find(|entry| entry.entity == entity)
        .unwrap();
    assert_eq!(entry.vertices.len(), 5);
    assert_eq!(entry.indices[0], 4);
    assert_eq!(entry.vertices[4].handedness[0], -1.0);
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None
    );
    let mut edited = mesh;
    if let MeshDesc::Custom { positions, .. } = &mut edited {
        positions[0][0] += 0.1;
    }
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, edited);
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None,
        "a stale tangent view draws the source mesh and keeps the frame"
    );
    let (fallback, _, stats) =
        crate::extraction::extract_textured_with_changes(engine.world().store().unwrap());
    let entry = fallback
        .custom_meshes
        .iter()
        .find(|entry| entry.entity == entity)
        .expect("source mesh stays in the frame");
    assert_eq!(entry.vertices.len(), 4);
    assert_eq!(stats.textured_fallbacks, 1);
}

#[test]
fn particle_sprite_atlas_packs_distinct_emitter_materials() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::renderer::MaterialIdx;

    let textured = GpuTexturedMaterials::default();
    {
        let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
        let images = vec![Some(image([255, 0, 0, 255])), Some(image([0, 0, 255, 255]))];
        state.table = state
            .cache
            .upload_table(&device, &queue, &images, &CameraTextureBindings::default())
            .expect("uploads material images");
    }
    let emitter = |texture| sprite_emitter(1, texture, None, true);
    use crate::particles::sprite_atlas::ParticleSpriteBindings;
    let mut bindings = ParticleSpriteBindings::default();
    let plain = [emitter(None)];
    assert!(
        build_particle_sprite_atlas(
            &device,
            &queue,
            &plain,
            None,
            Some(&textured),
            &mut bindings,
            None,
        )
        .is_none(),
        "without custom emitter textures the single-texture path stays in force"
    );
    let custom = [
        emitter(Some(MaterialIdx::from_raw(0))),
        emitter(Some(MaterialIdx::from_raw(1))),
    ];
    let atlas = build_particle_sprite_atlas(
        &device,
        &queue,
        &custom,
        None,
        Some(&textured),
        &mut bindings,
        None,
    )
    .expect("packs the distinct emitter textures");
    let first = atlas.slots[atlas.slot_map[&MaterialIdx::from_raw(0)] as usize];
    let second = atlas.slots[atlas.slot_map[&MaterialIdx::from_raw(1)] as usize];
    assert_ne!(first, second, "each material gets its own tile");
    assert_eq!(first, crate::particles::sprite_tile(1, 0, 1, 1, 1));
    assert_eq!(second, crate::particles::sprite_tile(2, 0, 1, 1, 1));
    assert_eq!(
        atlas.slots[0],
        crate::particles::sprite_tile(0, 0, 1, 1, 1),
        "slot 0 is the frame-level texture or white fallback"
    );
}

/// Injects a raw base-colour texture (float render target or compressed
/// block data) into `textured` for the blit-packing tests.
// qual:allow(srp, max_parameters=8) reason: "the device, queue, material table, slot, cache key, format, dimensions and block bytes of one injected texture"
#[allow(clippy::too_many_arguments)]
pub(crate) fn insert_raw_material(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    textured: &GpuTexturedMaterials,
    index: usize,
    key: u64,
    format: wgpu::TextureFormat,
    (width, height): (u32, u32),
    data: &[u8],
) {
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle raw base colour"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut padded = data.to_vec();
    padded.resize(data.len().max(1).next_multiple_of(256), 0);
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &padded,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(256),
            rows_per_image: None,
        },
        extent,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&crate::textures::sampler_descriptor_for_role(
        crate::textures::TextureRole::BaseColor,
        crate::flags::AnisotropyLevel::DEFAULT,
    ));
    let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
    let handle = state.cache.textures_mut().insert_keyed(
        key,
        crate::textures::GpuTexture {
            texture,
            view,
            sampler,
            role: crate::textures::TextureRole::BaseColor,
            render_target: true,
            width,
            height,
            payload_bytes: data.len() as u64,
        },
    );
    if state.table.len() <= index {
        state.table.resize(index + 1, None);
    }
    let mut set = crate::textures::MaterialTextureSet::default();
    set.set(crate::textures::TextureRole::BaseColor, handle);
    state.table[index] = Some(set);
}

/// Uploads `colors` as one RGBA8 material image per entry.
pub(crate) fn upload_sprite_materials(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    textured: &GpuTexturedMaterials,
    colors: &[[u8; 4]],
) {
    let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
    let images = colors
        .iter()
        .map(|pixel| Some(image(*pixel)))
        .collect::<Vec<_>>();
    state.table = state
        .cache
        .upload_table(device, queue, &images, &CameraTextureBindings::default())
        .expect("uploads material images");
}

/// Places one emitter with a sprite material and optional sub-emitter.
fn sprite_emitter(
    entity: u32,
    texture: Option<crate::renderer::MaterialIdx>,
    sub: Option<crate::particles::SubEmitter>,
    enabled: bool,
) -> crate::particles::EmitterInstance {
    crate::particles::EmitterInstance::placed(
        ornis_core::Entity::new(entity),
        crate::particles::ParticleEmitter {
            texture,
            sub_emitter: sub,
            enabled,
            ..Default::default()
        },
        Vec3::ZERO,
        glam::Quat::IDENTITY,
    )
}

/// No wgpu validation error was raised while building `result`.
fn assert_no_validation(device: &wgpu::Device, scope: wgpu::ErrorScopeGuard, context: &str) {
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let error = pollster::block_on(scope.pop());
    assert!(error.is_none(), "{context}: {error:?}");
}

/// Inputs of one atlas packing step under a validation error scope.
struct AtlasPackInput<'a> {
    emitters: &'a [crate::particles::EmitterInstance],
    frame_texture: Option<crate::renderer::MaterialIdx>,
    bindings: &'a mut crate::particles::sprite_atlas::ParticleSpriteBindings,
}

/// Default atlas packing input: no frame texture and the given bindings.
fn atlas_pack_input<'a>(
    emitters: &'a [crate::particles::EmitterInstance],
    bindings: &'a mut crate::particles::sprite_atlas::ParticleSpriteBindings,
) -> AtlasPackInput<'a> {
    AtlasPackInput {
        emitters,
        frame_texture: None,
        bindings,
    }
}

/// Packs an atlas and asserts that no wgpu validation error was raised.
fn pack_checked_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    textured: &GpuTexturedMaterials,
    input: AtlasPackInput<'_>,
) -> Option<crate::particles::ParticleSpriteAtlas> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let atlas = build_particle_sprite_atlas(
        device,
        queue,
        input.emitters,
        input.frame_texture,
        Some(textured),
        input.bindings,
        None,
    );
    assert_no_validation(device, scope, "sprite atlas packing");
    atlas
}

/// Blits float render-target and real BC1-compressed base colours into the
/// sprite atlas without wgpu validation errors and without falling back to
/// slot 0 (desktop hosts load base colours in compressed formats).
#[test]
fn particle_sprite_atlas_blits_compressed_and_float_formats() {
    let Ok((device, queue)) =
        crate::gpu_test::device(wgpu::Features::TEXTURE_COMPRESSION_BC, false)
    else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (particle_sprite_atlas_blits_compressed_and_float_formats)");
        return;
    };
    use crate::particles::sprite_atlas::ParticleSpriteBindings;
    use crate::renderer::MaterialIdx;

    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[[255, 0, 0, 255], [0, 255, 0, 255]],
    );
    // f16 white (0x3C00) for the float camera render target.
    let float_white = [0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C];
    insert_raw_material(
        &device,
        &queue,
        &textured,
        2,
        0xF0A7_0001,
        wgpu::TextureFormat::Rgba16Float,
        (1, 1),
        &float_white,
    );
    // BC1 solid-red 4x4 block: two RGB565 endpoints 0xF800 and zero indices.
    let bc1_red = [0x00, 0xF8, 0x00, 0xF8, 0x00, 0x00, 0x00, 0x00];
    insert_raw_material(
        &device,
        &queue,
        &textured,
        3,
        0xF0A7_0002,
        wgpu::TextureFormat::Bc1RgbaUnormSrgb,
        (4, 4),
        &bc1_red,
    );
    let custom = (0..4_u32)
        .map(|index| sprite_emitter(index + 1, Some(MaterialIdx::from_raw(index)), None, true))
        .collect::<Vec<_>>();
    let mut bindings = ParticleSpriteBindings::default();
    let atlas = pack_checked_atlas(
        &device,
        &queue,
        &textured,
        atlas_pack_input(&custom, &mut bindings),
    )
    .expect("blits RGBA8, Rgba16Float and BC7/BC1 emitters into one atlas");
    for index in 0..4 {
        assert!(
            atlas.slot_map.contains_key(&MaterialIdx::from_raw(index)),
            "material {index} has a packed slot"
        );
    }
    assert_eq!(
        (0..4)
            .map(|index| atlas.slot_map[&MaterialIdx::from_raw(index)])
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4],
        "compressed and float materials get their own slots"
    );

    let mut frame_bindings = ParticleSpriteBindings::default();
    let frame_atlas = pack_checked_atlas(
        &device,
        &queue,
        &textured,
        AtlasPackInput {
            frame_texture: Some(MaterialIdx::from_raw(3)),
            ..atlas_pack_input(&custom, &mut frame_bindings)
        },
    );
    assert!(
        frame_atlas.is_some(),
        "a compressed frame texture still blits into slot 0 alongside custom emitters"
    );
}

#[test]
fn particle_sprite_atlas_packs_sub_emitters_and_pins_slots_across_frames() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::particles::sprite_atlas::ParticleSpriteBindings;
    use crate::particles::{ParticleEmitter, SubEmitter, SubEmitterEvent};
    use crate::renderer::MaterialIdx;

    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
        ],
    );
    let sub = |texture| SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            texture,
            ..Default::default()
        }),
    };
    let mat = |index| MaterialIdx::from_raw(index);

    // Two emitters plus a sub-emitter texture in one frame: all three are
    // packed into distinct tiles by the real packing path.
    let frame_one = [
        sprite_emitter(1, Some(mat(0)), None, true),
        sprite_emitter(2, Some(mat(1)), Some(sub(Some(mat(2)))), true),
    ];
    let mut bindings = ParticleSpriteBindings::default();
    let first = pack_checked_atlas(
        &device,
        &queue,
        &textured,
        atlas_pack_input(&frame_one, &mut bindings),
    )
    .expect("packs the distinct materials");
    let slots = [mat(0), mat(1), mat(2)].map(|index| first.slot_map[&index]);
    assert_eq!((slots[0], slots[1], slots[2]), (1, 2, 3));
    assert_ne!(
        first.slots[slots[0] as usize],
        first.slots[slots[1] as usize]
    );
    assert_ne!(
        first.slots[slots[1] as usize],
        first.slots[slots[2] as usize]
    );
    assert_eq!(first.slots[0], crate::particles::sprite_tile(0, 0, 1, 1, 1));

    // Frame two: the first emitter disappears, the second is paused (its
    // children may still be alive), and a fourth material appears. All
    // previous bindings stay pinned and packed; the newcomer gets a free slot.
    let frame_two = [
        sprite_emitter(2, Some(mat(1)), Some(sub(Some(mat(2)))), false),
        sprite_emitter(3, Some(mat(3)), None, true),
    ];
    let second = pack_checked_atlas(
        &device,
        &queue,
        &textured,
        atlas_pack_input(&frame_two, &mut bindings),
    )
    .expect("packs the pinned and newly added materials");
    for index in [mat(0), mat(1), mat(2)] {
        assert_eq!(
            second.slot_map[&index], first.slot_map[&index],
            "pinned material keeps its slot across the emitter-set change"
        );
        assert_eq!(
            second.slots[first.slot_map[&index] as usize],
            first.slots[first.slot_map[&index] as usize],
            "the pinned tile rectangle stays stable so live particles keep their texture"
        );
    }
    assert_eq!(
        second.slot_map[&mat(3)],
        4,
        "the new material takes the next free slot instead of reusing a pinned one"
    );

    // A frame with no textured resources at all must not drop the session's
    // bindings: a later frame restores the same slots.
    bindings.begin_frame(1.0 / 60.0);
    let blank = [sprite_emitter(4, None, None, true)];
    let _ = build_particle_sprite_atlas(&device, &queue, &blank, None, None, &mut bindings, None);
    assert_eq!(
        bindings.slots().len(),
        4,
        "bindings survive an atlas-free frame"
    );
    let third = pack_checked_atlas(
        &device,
        &queue,
        &textured,
        atlas_pack_input(&frame_two, &mut bindings),
    )
    .expect("repacks the pinned slots");
    assert_eq!(third.slot_map, second.slot_map);
}

/// Advances one submit with an explicit frame delta.
fn submit_particle_sprite_frame(engine: &mut Engine, dt: f32) {
    let resources = engine.world().resources();
    resources
        .get::<Mutex<GpuFrameState>>()
        .unwrap()
        .lock()
        .unwrap()
        .renderer
        .set_frame_time(dt);
    RenderSubmit.run(resources);
}

/// Session slot bindings currently held by the ECS resource.
fn sprite_binding_slots(
    engine: &Engine,
) -> std::collections::HashMap<crate::renderer::MaterialIdx, u32> {
    engine
        .world()
        .resources()
        .get::<Mutex<crate::particles::sprite_atlas::ParticleSpriteBindings>>()
        .unwrap()
        .lock()
        .unwrap()
        .slots()
        .clone()
}

/// Slot map currently installed on `Renderer3D`.
fn renderer_sprite_slots(
    engine: &Engine,
) -> Option<std::collections::HashMap<crate::renderer::MaterialIdx, u32>> {
    engine
        .world()
        .resources()
        .get::<Mutex<GpuFrameState>>()
        .unwrap()
        .lock()
        .unwrap()
        .renderer
        .particle_sprite_atlas_slot_map()
}

/// Places or toggles one emitter with a custom sprite material.
fn set_sprite_emitter(
    engine: &mut Engine,
    entity: ornis_core::Entity,
    material: crate::renderer::MaterialIdx,
    enabled: bool,
) {
    let store = engine.world_mut().store_mut().unwrap();
    store.insert(entity, TransformDesc::IDENTITY);
    store.insert(
        entity,
        crate::particles::ParticleEmitter {
            texture: Some(material),
            lifetime: [10.0, 10.0],
            enabled,
            ..Default::default()
        },
    );
}

/// `RenderSubmit` carries `ParticleSpriteBindings` across frames in the ECS
/// world and installs the resulting atlas on `Renderer3D`. Active emitters
/// renew their pins beyond the old frame-level grace, paused emitters keep
/// their pin until their own material grace expires, and the recycled slot is
/// reused when the emitter returns.
#[test]
fn render_submit_carries_particle_sprite_bindings_into_renderer3d() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let (mut engine, _) = setup(&device, &queue, false);
    let material = crate::renderer::MaterialIdx::from_raw(1);
    {
        let textured = engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .unwrap();
        upload_sprite_materials(
            &device,
            &queue,
            textured,
            &[[255, 0, 0, 255], [0, 255, 0, 255]],
        );
    }
    engine.world_mut().insert(Mutex::new(
        crate::particles::sprite_atlas::ParticleSpriteBindings::default(),
    ));
    engine.world_mut().insert(FrameCommandBuffers::default());
    let emitter_entity = ornis_core::Entity::new(900);
    set_sprite_emitter(&mut engine, emitter_entity, material, true);

    // Seven 1 s frames cross the 4 s grace of the old frame-level window.
    for _ in 0..7 {
        submit_particle_sprite_frame(&mut engine, 1.0);
        let slots = sprite_binding_slots(&engine);
        assert_eq!(slots.get(&material), Some(&1));
        assert_eq!(
            renderer_sprite_slots(&engine).as_ref(),
            Some(&slots),
            "Renderer3D receives the session's atlas bindings"
        );
    }

    set_sprite_emitter(&mut engine, emitter_entity, material, false);
    submit_particle_sprite_frame(&mut engine, 1.0);
    assert_eq!(
        renderer_sprite_slots(&engine)
            .as_ref()
            .and_then(|slots| slots.get(&material)),
        Some(&1),
        "a paused emitter keeps its pinned tile for live particles"
    );
    // Past this material's 12 s grace window, the pin expires and the atlas
    // disappears; re-enabling the emitter assigns the recycled slot 1 again.
    for _ in 0..13 {
        submit_particle_sprite_frame(&mut engine, 1.0);
    }
    assert!(sprite_binding_slots(&engine).is_empty());
    assert_eq!(renderer_sprite_slots(&engine), None);
    set_sprite_emitter(&mut engine, emitter_entity, material, true);
    submit_particle_sprite_frame(&mut engine, 1.0);
    assert_eq!(
        renderer_sprite_slots(&engine)
            .as_ref()
            .and_then(|slots| slots.get(&material)),
        Some(&1),
        "re-enabling the emitter restores the recycled slot"
    );
}
