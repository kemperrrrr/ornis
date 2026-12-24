//! Headless GPU gates for multi-camera window views (#490): split-screen
//! regions and overlapping camera order + layer masks.

use super::camera_tests::device_or_skip;
use super::textured_tests::setup;
use super::window_views::{WindowViewInputs, draw_window_views_textured};
use super::*;
use ornis_assets::scene::{CameraDesc, CameraLayers, CameraViewport};
use ornis_core::Engine;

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
        &mut fs,
        &state,
        &data,
        WindowViewInputs {
            device,
            queue,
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
