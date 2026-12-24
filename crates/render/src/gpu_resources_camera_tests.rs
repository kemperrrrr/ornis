//! Camera render targets driven through the native textured submit path.
//!
//! Sibling of `gpu_resources_textured_tests`: these gates reuse its engine
//! setup and read the camera output textures back, so a change in the
//! offscreen pass, the layer filter or the material binding fails on pixels.

use super::textured_tests::{pixels, setup};
use super::*;
use ornis_assets::material_images::MaterialImages;
use ornis_assets::scene::{
    CameraDesc, CameraLayers, CameraTarget, CameraTextureDesc, CameraViewport, RenderTextureFormat,
    RenderTextureId,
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

/// Reads a `COPY_SRC` camera texture back as tightly packed rows.
fn read_camera_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Vec<u8> {
    let bytes_per_texel = if texture.format() == wgpu::TextureFormat::Rgba16Float {
        8
    } else {
        4
    };
    crate::renderer::test_util::readback_texture(
        device,
        queue,
        texture,
        (texture.width(), texture.height()),
        bytes_per_texel,
    )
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
    // A window frame published these entries; a camera pass draws a filtered
    // subset of the frame and must not replace them with its own.
    let sentinel = ornis_core::Entity::new(0xDEAD);
    fs.renderer.seed_attach_history_for_test(sentinel, 3, 5);
    fs.renderer.publish_history_for_test();
    let published = fs.renderer.published_history_for_test();
    let palette_history = fs.renderer.palette_history_for_test();
    let pattern = [0xA5u8; 64];
    queue.write_buffer(&palette_history, 0, &pattern);
    let orders: Vec<&str> = state
        .camera_passes
        .iter()
        .map(|pass| pass.id().as_str())
        .collect();
    assert_eq!(orders, ["included", "excluded"], "lower order draws first");
    render_camera_passes(device, queue, &mut fs, &mesh, &customs, &mut state, buffers);
    assert_eq!(
        fs.renderer.attach_history_for_test(sentinel),
        (Some(3), Some(5)),
        "camera passes keep the window frame's attach history"
    );
    assert_eq!(
        fs.renderer.published_history_for_test(),
        published,
        "camera passes keep the window frame's dense order and generation"
    );
    let palette_history_after =
        crate::read_bytes_back(device, queue, &palette_history, pattern.len() as u64)
            .expect("palette history readback");
    assert_eq!(
        palette_history_after, pattern,
        "camera passes keep the palette history"
    );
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

/// Builds a textured engine from the shipped render-to-texture example and
/// returns the screen entity.
fn example_engine(device: &wgpu::Device, queue: &wgpu::Queue) -> (Engine, ornis_core::Entity) {
    let scene =
        ornis_assets::scene::Scene::from_ron(include_str!("../../../assets/render_to_texture.ron"))
            .expect("the shipped render-to-texture example parses");
    let mut engine = Engine::new();
    let mut screen = None;
    {
        let store = engine.world_mut().store_mut().unwrap();
        for entity in &scene.entities {
            let handle = store.create_entity();
            if entity.name == "Screen" {
                screen = Some(handle);
            }
            let has = |name: &str| entity.components.contains_key(name);
            if has("Transform") {
                store.insert(handle, entity.transform.clone());
            }
            if has("Mesh") {
                store.insert(handle, entity.mesh.clone());
            }
            if has("Material") {
                store.insert(handle, entity.material.clone());
            }
            if let Some(images) = &entity.material_images {
                store.insert(handle, images.clone());
            }
            if let Some(attributes) = &entity.mesh_attributes {
                store.insert(handle, attributes.clone());
            }
            if let Some(value) = entity.components.get("Camera") {
                store.insert(
                    handle,
                    serde_json::from_value::<CameraDesc>(value.clone()).expect("camera payload"),
                );
            }
            if let Some(value) = entity.components.get("RenderLayer") {
                store.insert(
                    handle,
                    serde_json::from_value::<crate::extraction::RenderLayer>(value.clone())
                        .expect("layer payload"),
                );
            }
        }
    }
    let config = super::tests::surface_config(64);
    let mut renderer = Renderer3D::new(device, &config, 1);
    renderer.set_anti_alias(crate::AntiAliasMode::Off);
    renderer.ensure_textured_gbuffer(device, queue);
    let frame3d = RenderFrame3D::new_textured(config.format, (64, 64), crate::Bloom::Off);
    engine
        .world_mut()
        .insert(Mutex::new(crate::camera::OrbitCamera::looking_at(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
        )));
    engine.world_mut().insert(RenderLights {
        ambient: ornis_core::Color::linear_rgb(1.0, 1.0, 1.0),
        ..Default::default()
    });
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
    crate::gpu_resources::install_frame_buffers(&mut engine);
    (engine, screen.expect("the example has a Screen entity"))
}

#[test]
fn the_shipped_example_stages_the_screen_as_a_textured_draw() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (engine, screen) = example_engine(&device, &queue);
    RenderSubmit.run(engine.world().resources());
    let resources = engine.world().resources();
    assert_eq!(
        resources
            .get::<GpuTexturedMaterials>()
            .unwrap()
            .last_error(),
        None
    );
    let textured = resources.get::<GpuTexturedMaterials>().unwrap();
    let state = textured.0.lock().unwrap();
    let customs = resources
        .get::<GpuCustomMeshes>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let screen_index = customs
        .iter()
        .position(|entry| entry.entity == screen)
        .expect("the example screen is staged as a custom mesh");
    let slot = state.instance_count + screen_index as u32;
    let (_, textured_draws) = mixed_draws(&customs, state.instance_count, &state, &|_| true);
    let draw = textured_draws
        .iter()
        .find(|draw| draw.instance_offset == slot)
        .expect("the example screen is a textured draw, not an untextured copy");
    let handle = state
        .cameras
        .handle(
            state.cache.textures(),
            &RenderTextureId::new("screen").unwrap(),
        )
        .expect("the camera output texture exists");
    assert_eq!(draw.textures.base_color, Some(handle));
    assert!(
        state
            .camera_passes
            .iter()
            .any(|pass| pass.id().as_str() == "screen"),
        "the example camera renders into its texture"
    );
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

    let before = pixels(&engine, &device, &queue);
    let (excluded, included) = render_cameras(&engine, &device, &queue);
    // The window frame must not see the camera passes: camera uniform, batch
    // and material state are restored afterwards.
    assert_eq!(
        pixels(&engine, &device, &queue),
        before,
        "camera passes restore the window camera and its batch"
    );
    assert!(
        red_texels(&included) > 0,
        "the screen object reaches the included camera"
    );
    assert_eq!(red_texels(&excluded), 0, "the excluded layer is not drawn");
    assert_ne!(excluded, included);
}

/// Window camera drawn by the #490 tests: active, looking from `eye` at
/// `target`, with an optional region.
fn window_camera(
    eye: Vec3,
    target: Vec3,
    viewport: Option<CameraViewport>,
    order: i32,
) -> CameraDesc {
    CameraDesc {
        position: eye,
        target,
        viewport,
        order,
        active: true,
        ..CameraDesc::default()
    }
}

/// Renders the frame's window camera passes into an offscreen target (the
/// presented window without a surface) and reads it back as RGBA rows.
fn render_window_target(
    engine: &Engine,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: u32,
) -> Vec<u8> {
    let resources = engine.world().resources();
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("window view test target"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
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
    let mesh = crate::mesh::create_sphere(device, 1.0, 8, 6);
    let customs = resources
        .get::<GpuCustomMeshes>()
        .unwrap()
        .0
        .lock()
        .unwrap();
    let textured = resources.get::<GpuTexturedMaterials>().unwrap();
    let state = textured.0.lock().unwrap();
    let frame_state = resources.get::<Mutex<GpuFrameState>>().unwrap();
    let mut fs = frame_state.lock().unwrap();
    let buffers = resources.get::<FrameCommandBuffers>().unwrap();
    let window_frame = resources.get::<WindowFrame>().unwrap();
    let data = window_frame.0.lock().unwrap();
    draw_window_views_textured(
        device,
        queue,
        &mut fs,
        &state,
        &data,
        WindowViewInputs {
            target: &view,
            buffers,
            customs: &customs,
            mesh: &mesh,
            instance_count: state.instance_count,
        },
    );
    drop(data);
    buffers.flush(queue);
    crate::renderer::test_util::readback_texture(device, queue, &target, (size, size), 4)
}

/// Red texels of the top-left `region` of a `size`-square RGBA frame.
fn red_texels_in(frame: &[u8], size: u32, region: (u32, u32, u32, u32)) -> usize {
    let (x0, y0, width, height) = region;
    let mut red = 0;
    for y in y0..y0 + height {
        for x in x0..x0 + width {
            let texel = &frame[((y * size + x) * 4) as usize..][..4];
            if texel[0] > texel[1].saturating_add(20) && texel[0] > texel[2].saturating_add(20) {
                red += 1;
            }
        }
    }
    red
}

/// Non-black texels of a region: the camera drew something there.
fn lit_texels_in(frame: &[u8], size: u32, region: (u32, u32, u32, u32)) -> usize {
    let (x0, y0, width, height) = region;
    let mut lit = 0;
    for y in y0..y0 + height {
        for x in x0..x0 + width {
            let texel = &frame[((y * size + x) * 4) as usize..][..4];
            if texel[..3].iter().any(|lane| *lane > 8) {
                lit += 1;
            }
        }
    }
    lit
}

#[test]
fn split_screen_cameras_fill_their_own_halves() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (mut engine, _) = setup(&device, &queue, false);
    crate::gpu_resources::install_frame_buffers(&mut engine);
    engine.world_mut().insert(WindowFrame::default());
    // The primary's live view is the orbit camera: point it at the red quad.
    engine
        .world_mut()
        .resources_mut()
        .insert(Mutex::new(crate::camera::OrbitCamera::looking_at(
            Vec3::new(1.0, 0.0, 5.0),
            Vec3::new(1.0, 0.0, 0.0),
        )));
    {
        let store = engine.world_mut().store_mut().unwrap();
        let left = store.create_entity();
        // The primary: left half, every layer (the orbit view at its aspect).
        store.insert(
            left,
            window_camera(
                Vec3::new(1.0, 0.0, 5.0),
                Vec3::ZERO,
                CameraViewport::relative(0.0, 0.0, 0.5, 1.0),
                0,
            ),
        );
        let right = store.create_entity();
        // The other half looks from -2: the red quad at +1 is outside its
        // narrower frustum, the white one at -1 is inside.
        store.insert(
            right,
            window_camera(
                Vec3::new(-2.0, 0.0, 5.0),
                Vec3::new(-2.0, 0.0, 0.0),
                CameraViewport::relative(0.5, 0.0, 0.5, 1.0),
                1,
            ),
        );
    }
    RenderSubmit.run(engine.world().resources());
    let frame = render_window_target(&engine, &device, &queue, 64);
    let left = (0, 0, 32, 64);
    let right = (32, 0, 32, 64);
    let stats = |region| {
        (
            red_texels_in(&frame, 64, region),
            lit_texels_in(&frame, 64, region),
        )
    };
    assert!(
        stats(left).0 > 0,
        "the primary view draws the red quad in the left half (red, lit) = {:?}",
        stats(left)
    );
    assert_eq!(
        stats(right).0,
        0,
        "the right camera cannot see the red quad (red, lit) = {:?}",
        stats(right)
    );
    assert!(
        stats(right).1 > 0,
        "the right camera still draws its own view (red, lit) = {:?}",
        stats(right)
    );
}

#[test]
fn a_later_corner_camera_draws_over_without_erasing_the_main_view() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    let (mut engine, screen) = setup(&device, &queue, false);
    crate::gpu_resources::install_frame_buffers(&mut engine);
    engine.world_mut().insert(WindowFrame::default());
    engine
        .world_mut()
        .resources_mut()
        .insert(Mutex::new(crate::camera::OrbitCamera::looking_at(
            Vec3::new(1.0, 0.0, 5.0),
            Vec3::new(1.0, 0.0, 0.0),
        )));
    {
        let store = engine.world_mut().store_mut().unwrap();
        // The red quad is on layer 1: the main view sees only it...
        store.insert(screen, crate::extraction::RenderLayer::new(1).unwrap());
        let main = store.create_entity();
        let mut desc = window_camera(Vec3::new(1.0, 0.0, 5.0), Vec3::ZERO, None, 0);
        desc.layers = CameraLayers::from_mask(0b10);
        store.insert(main, desc);
        // ... and the overlay (top-right quarter, later order) only layer 0.
        let corner = store.create_entity();
        let mut desc = window_camera(
            Vec3::new(-1.0, 0.0, 5.0),
            Vec3::new(-1.0, 0.0, 0.0),
            CameraViewport::pixels(32, 0, 32, 32),
            1,
        );
        desc.layers = CameraLayers::from_mask(0b01);
        store.insert(corner, desc);
    }
    RenderSubmit.run(engine.world().resources());
    let frame = render_window_target(&engine, &device, &queue, 64);
    let corner = (32, 0, 32, 32);
    let outside = [(0, 0, 32, 64), (32, 32, 32, 32)];
    assert!(
        outside
            .iter()
            .any(|region| red_texels_in(&frame, 64, *region) > 0),
        "the main view is still there outside the overlay"
    );
    assert!(
        lit_texels_in(&frame, 64, corner) > 0,
        "the overlay draws its own view in the corner"
    );
    assert_eq!(
        red_texels_in(&frame, 64, corner),
        0,
        "the later camera draws over the main view inside its region"
    );
}

#[test]
fn every_camera_texture_format_renders() {
    let Some((device, queue)) = device_or_skip() else {
        return;
    };
    // The default (sRGB) format and an HDR one: both go through the
    // per-format composite pipeline.
    for (name, format) in [
        ("srgb", RenderTextureFormat::Rgba8UnormSrgb),
        ("hdr", RenderTextureFormat::Rgba16Float),
    ] {
        let (mut engine, _) = setup(&device, &queue, false);
        crate::gpu_resources::install_frame_buffers(&mut engine);
        {
            let store = engine.world_mut().store_mut().unwrap();
            let entity = store.create_entity();
            let mut desc = camera(name, u16::MAX, 0, 5.0);
            desc.output = CameraTarget::Texture {
                id: RenderTextureId::new(name).unwrap(),
                width: 32,
                height: 32,
                format,
            };
            store.insert(entity, desc);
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
            .handle(state.cache.textures(), &RenderTextureId::new(name).unwrap())
            .unwrap();
        let texture = &state.cache.textures().get(handle).unwrap();
        assert_eq!(
            texture.texture.format(),
            crate::render_targets::texture_format(format)
        );
        let bytes = read_camera_texture(&device, &queue, &texture.texture);
        let non_zero = match format {
            RenderTextureFormat::Rgba16Float => bytes.chunks_exact(2).any(|half| half != [0, 0]),
            _ => bytes.chunks_exact(4).any(|texel| texel != [0, 0, 0, 0]),
        };
        assert!(non_zero, "{name} camera wrote an image");
    }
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
