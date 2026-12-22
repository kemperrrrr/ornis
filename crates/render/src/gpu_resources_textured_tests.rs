// qual:allow(srp, file_length=973) reason: "the native textured submit cases share one engine setup and one readback"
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

/// Surface configuration the headless textured gates render against.
pub(super) fn surface_config(size: u32) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: size,
        height: size,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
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
    let config = surface_config(64);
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
        assert_ne!(
            std::env::var("ORNIS_REQUIRE_GPU").as_deref(),
            Ok("1"),
            "GPU required"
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
        assert_ne!(
            std::env::var("ORNIS_REQUIRE_GPU").as_deref(),
            Ok("1"),
            "GPU required"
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
// qual:allow(complexity, max_function_lines=162) reason: "one submit covers the mixed instances and the rejected image in the same engine"
fn submit_routes_mixed_instances_and_reports_bad_images() {
    let Some((device, queue)) = crate::try_headless_device() else {
        assert_ne!(
            std::env::var("ORNIS_REQUIRE_GPU").as_deref(),
            Ok("1"),
            "GPU required"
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
        assert_ne!(
            std::env::var("ORNIS_REQUIRE_GPU").as_deref(),
            Ok("1"),
            "GPU required"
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
