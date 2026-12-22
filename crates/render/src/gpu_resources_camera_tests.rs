//! Camera render targets driven through the native textured submit path.
//!
//! Sibling of `gpu_resources_textured_tests`: these gates reuse its engine
//! setup and read the camera output textures back, so a change in the
//! offscreen pass, the layer filter or the material binding fails on pixels.

use super::textured_tests::{pixels, setup};
use super::*;
use ornis_assets::material_images::MaterialImages;
use ornis_assets::scene::{
    CameraDesc, CameraLayers, CameraTarget, CameraTextureDesc, RenderTextureFormat, RenderTextureId,
};
use ornis_core::Engine;

/// Headless device, or a loud skip on adapter-less hosts (same contract as
/// the textured gates: CI provides lavapipe).
fn device_or_skip() -> Option<(wgpu::Device, wgpu::Queue)> {
    let device = crate::try_headless_device();
    if device.is_none() {
        assert_ne!(
            std::env::var("ORNIS_REQUIRE_GPU").as_deref(),
            Ok("1"),
            "GPU required"
        );
    }
    device
}

/// Camera looking down -Z from `z`, writing into `name`.
fn camera(name: &str, mask: u16, order: i32, z: f32) -> CameraDesc {
    CameraDesc {
        position: Vec3::new(0.0, 0.0, z),
        output: CameraTarget::Texture {
            id: RenderTextureId::new(name).unwrap(),
            width: 32,
            height: 32,
            format: RenderTextureFormat::Rgba8Unorm,
        },
        layers: CameraLayers::from_mask(mask),
        order,
        ..CameraDesc::default()
    }
}

/// Reads a `COPY_SRC` camera texture back as tightly packed RGBA8 rows.
fn read_camera_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Vec<u8> {
    let (width, height) = (texture.width(), texture.height());
    let bytes_per_texel = if texture.format() == wgpu::TextureFormat::Rgba16Float {
        8
    } else {
        4
    };
    let unpadded = width * bytes_per_texel;
    let padded = unpadded.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("camera readback buffer"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("camera readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let bytes = slice.get_mapped_range().unwrap();
    let mut out = Vec::with_capacity((unpadded * height) as usize);
    for row in 0..height {
        let start = (row * padded) as usize;
        out.extend_from_slice(&bytes[start..start + unpadded as usize]);
    }
    drop(bytes);
    buffer.unmap();
    out
}

/// Number of clearly red texels (the textured screen object's color).
fn red_texels(frame: &[u8]) -> usize {
    frame
        .chunks_exact(4)
        .filter(|texel| {
            texel[0] > texel[1].saturating_add(20) && texel[0] > texel[2].saturating_add(20)
        })
        .count()
}

/// Records the frame's texture cameras and returns both camera images.
fn render_cameras(
    engine: &Engine,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (Vec<u8>, Vec<u8>) {
    let resources = engine.world().resources();
    let mesh = crate::mesh::create_sphere(device, 1.0, 8, 6);
    let customs = resources
        .get::<GpuCustomMeshes>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let textured = resources.get::<GpuTexturedMaterials>().unwrap();
    let mut state = textured.0.lock().unwrap();
    let frame_state = resources.get::<Mutex<GpuFrameState>>().unwrap();
    let mut fs = frame_state.lock().unwrap();
    let buffers = resources.get::<FrameCommandBuffers>().unwrap();
    let orders: Vec<&str> = state
        .camera_passes
        .iter()
        .map(|pass| pass.id().as_str())
        .collect();
    assert_eq!(orders, ["included", "excluded"], "lower order draws first");
    render_camera_passes(device, queue, &mut fs, &mesh, &customs, &mut state, buffers);
    let read = |name: &str| {
        let handle = state
            .cameras
            .handle(state.cache.textures(), &RenderTextureId::new(name).unwrap())
            .unwrap();
        read_camera_texture(
            device,
            queue,
            &state.cache.textures().get(handle).unwrap().texture,
        )
    };
    (read("excluded"), read("included"))
}

#[test]
fn texture_cameras_render_in_order_and_honor_render_layers() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (mut engine, screen) = setup(&device, &queue, false);
    crate::gpu_resources::install_frame_buffers(&mut engine);
    {
        let store = engine.world_mut().store_mut().unwrap();
        // The screen object only exists for cameras that include layer 1.
        store.insert(screen, crate::extraction::RenderLayer::new(1).unwrap());
        let excluded = store.create_entity();
        store.insert(excluded, camera("excluded", 0b1, 1, 5.0));
        let included = store.create_entity();
        store.insert(included, camera("included", 0b11, -1, 5.0));
    }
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

    let (excluded, included) = render_cameras(&engine, &device, &queue);
    assert!(
        red_texels(&included) > 0,
        "the screen object reaches the included camera"
    );
    assert_eq!(red_texels(&excluded), 0, "the excluded layer is not drawn");
    assert_ne!(excluded, included);
}

#[test]
fn a_camera_texture_format_other_than_the_surface_renders() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (mut engine, _) = setup(&device, &queue, false);
    crate::gpu_resources::install_frame_buffers(&mut engine);
    {
        let store = engine.world_mut().store_mut().unwrap();
        let entity = store.create_entity();
        let mut hdr = camera("hdr", u16::MAX, 0, 5.0);
        hdr.output = CameraTarget::Texture {
            id: RenderTextureId::new("hdr").unwrap(),
            width: 32,
            height: 32,
            format: RenderTextureFormat::Rgba16Float,
        };
        store.insert(entity, hdr);
    }
    RenderSubmit.run(engine.world().resources());
    let resources = engine.world().resources();
    let mesh = crate::mesh::create_sphere(&device, 1.0, 8, 6);
    let customs = resources
        .get::<GpuCustomMeshes>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let textured = resources.get::<GpuTexturedMaterials>().unwrap();
    let mut state = textured.0.lock().unwrap();
    let frame_state = resources.get::<Mutex<GpuFrameState>>().unwrap();
    let mut fs = frame_state.lock().unwrap();
    let buffers = resources.get::<FrameCommandBuffers>().unwrap();
    render_camera_passes(
        &device, &queue, &mut fs, &mesh, &customs, &mut state, buffers,
    );
    let handle = state
        .cameras
        .handle(
            state.cache.textures(),
            &RenderTextureId::new("hdr").unwrap(),
        )
        .unwrap();
    let texture = &state.cache.textures().get(handle).unwrap();
    assert_eq!(texture.texture.format(), wgpu::TextureFormat::Rgba16Float);
    // The composite pipeline for the non-surface format was created and the
    // image is not empty (f16 texels decode to a non-zero value).
    let bytes = read_camera_texture(&device, &queue, &texture.texture);
    assert!(
        bytes.chunks_exact(2).any(|half| half != [0, 0]),
        "the Rgba16Float camera wrote an image"
    );
}

#[test]
fn a_camera_texture_reaches_the_material_of_the_window_view() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (mut engine, screen) = setup(&device, &queue, false);
    crate::gpu_resources::install_frame_buffers(&mut engine);
    let camera_entity = {
        let store = engine.world_mut().store_mut().unwrap();
        let images = MaterialImages {
            render_targets: crate::render_targets::MaterialRenderTargets {
                base_color: Some(RenderTextureId::new("screen").unwrap()),
                ..Default::default()
            },
            ..Default::default()
        };
        store.insert(screen, images);
        let entity = store.create_entity();
        store.insert(entity, camera("screen", u16::MAX, 0, 5.0));
        entity
    };
    RenderSubmit.run(engine.world().resources());
    // Render the camera once so the texture is not the initial clear.
    {
        let resources = engine.world().resources();
        let mesh = crate::mesh::create_sphere(&device, 1.0, 8, 6);
        let customs = resources
            .get::<GpuCustomMeshes>()
            .unwrap()
            .0
            .lock()
            .unwrap();
        let textured = resources.get::<GpuTexturedMaterials>().unwrap();
        let mut state = textured.0.lock().unwrap();
        let frame_state = resources.get::<Mutex<GpuFrameState>>().unwrap();
        let mut fs = frame_state.lock().unwrap();
        let buffers = resources.get::<FrameCommandBuffers>().unwrap();
        render_camera_passes(
            &device, &queue, &mut fs, &mesh, &customs, &mut state, buffers,
        );
    }
    let with_camera = pixels(&engine, &device, &queue);
    // Without the camera the slot resolves to the neutral fallback.
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .destroy_entity(camera_entity);
    RenderSubmit.run(engine.world().resources());
    let without_camera = pixels(&engine, &device, &queue);
    assert_ne!(
        with_camera, without_camera,
        "the camera image must reach the screen material"
    );
}

#[test]
fn resizing_a_camera_texture_keeps_the_material_bound() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let mut state = TexturedMaterials::default();
    let id = RenderTextureId::new("screen").unwrap();
    let images = [Some(MaterialImages {
        render_targets: crate::render_targets::MaterialRenderTargets {
            base_color: Some(id.clone()),
            ..Default::default()
        },
        ..Default::default()
    })];
    let texture =
        CameraTextureDesc::new(id.clone(), 64, 32, RenderTextureFormat::Rgba8Unorm).unwrap();
    refresh_uploaded_images(&mut state, &device, &queue, &images, &[texture]).unwrap();
    let first = state.cameras.handle(state.cache.textures(), &id).unwrap();
    assert_eq!(state.table[0].unwrap().base_color, Some(first));
    assert_eq!(
        state
            .cache
            .textures()
            .get(first)
            .unwrap()
            .texture
            .size()
            .width,
        64
    );
    // Resize: same name, new extent; the material slot rebinds to the new
    // texture instead of going stale.
    let resized =
        CameraTextureDesc::new(id.clone(), 16, 8, RenderTextureFormat::Rgba8Unorm).unwrap();
    refresh_uploaded_images(&mut state, &device, &queue, &images, &[resized]).unwrap();
    let second = state.cameras.handle(state.cache.textures(), &id).unwrap();
    assert_eq!(state.table[0].unwrap().base_color, Some(second));
    assert_eq!(
        state
            .cache
            .textures()
            .get(second)
            .unwrap()
            .texture
            .size()
            .width,
        16
    );
}
