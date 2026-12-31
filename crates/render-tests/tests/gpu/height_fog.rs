//! GPU acceptance tests for exponential height fog, Henyey–Greenstein sun
//! inscattering, sky-horizon colour integration, and host wiring (#165).

#[allow(dead_code)]
use super::common;

use ornis_assets::scene::FogDesc;
use ornis_core::units::{Degrees, LinearRgb, Meters, UnitVec3};
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, CameraView, FogDensity, FogInputs, FogPlacement, FogSettings,
    FogState, FogWiring, InstanceData, LargeWorldConfig, MaterialIdx, OpenPBRMaterial,
    RenderFrame3D, Renderer3D, SkySource, Technique, apply_height_fog, camera_view_projection_ex,
    create_sphere, fog_state_from_desc, sky_horizon_color,
};

pub(super) const SIZE: (u32, u32) = (common::SIZE, common::SIZE);
const FORMAT_UNORM: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub(super) const FORMAT_SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

pub(super) fn try_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    match ornis_render::gpu_test::device(wgpu::Features::empty(), false) {
        Ok(pair) => Some(pair),
        Err(error) => {
            assert!(!ornis_render::gpu_required(), "no wgpu adapter: {error}");
            None
        }
    }
}

pub(super) fn surface(format: wgpu::TextureFormat) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        format,
        width: SIZE.0,
        height: SIZE.1,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

pub(super) fn make_vp(eye: glam::Vec3, target: glam::Vec3, fov_deg: f32) -> glam::Mat4 {
    let view = CameraView {
        eye,
        target,
        up: glam::Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(fov_deg),
        near: Meters::new(0.5),
        far: Meters::new(40.0),
    };
    camera_view_projection_ex(&view, SIZE, LargeWorldConfig::COMPATIBILITY).0
}

fn aces_u8(v: f32) -> u8 {
    let mapped = v * (2.51 * v + 0.03) / (v * (2.43 * v + 0.59) + 0.14);
    (mapped.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub(super) fn pixel(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * SIZE.0 + x) * 4) as usize;
    [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
}

fn unproject_world(inv_vp: glam::Mat4, px: u32, py: u32, depth: f32) -> glam::Vec3 {
    let u = (px as f32 + 0.5) / SIZE.0 as f32;
    let v = (py as f32 + 0.5) / SIZE.1 as f32;
    let world = inv_vp * glam::Vec4::new(u * 2.0 - 1.0, 1.0 - v * 2.0, depth, 1.0);
    world.truncate() / world.w
}

pub(super) fn tex(
    device: &wgpu::Device,
    label: &'static str,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: SIZE.0,
            height: SIZE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn run_direct_fog(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    hdr_rgb: [f64; 3],
    depth_clear: f32,
    settings: FogSettings,
) -> Vec<u8> {
    let attach_bind = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    let hdr_tex = tex(
        device,
        "fog hdr",
        wgpu::TextureFormat::Rgba16Float,
        attach_bind,
    );
    let depth_tex = tex(
        device,
        "fog depth",
        wgpu::TextureFormat::Depth32Float,
        attach_bind,
    );
    let target_tex = tex(
        device,
        "fog target",
        FORMAT_UNORM,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let hdr_view = hdr_tex.create_view(&Default::default());
    let depth_view = depth_tex.create_view(&Default::default());
    let target_view = target_tex.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("clear hdr+depth"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &hdr_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: hdr_rgb[0],
                    g: hdr_rgb[1],
                    b: hdr_rgb[2],
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(depth_clear),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    drop(_clear);
    renderer.render_fog(
        device,
        queue,
        &mut encoder,
        FogInputs::from_settings(&hdr_view, &depth_view, &target_view, settings),
    );
    queue.submit(Some(encoder.finish()));
    common::read_back(device, queue, &target_tex)
}

pub(super) fn try_sphere_setup(
    eye: glam::Vec3,
) -> Option<(wgpu::Device, wgpu::Queue, ornis_render::Mesh, Renderer3D)> {
    let (device, queue) = try_device()?;
    let mesh = create_sphere(&device, 1.0, 12, 8);
    let renderer = Renderer3D::new(&device, &surface(FORMAT_SRGB), 1);
    renderer.upload_materials(&device, &queue, &[OpenPBRMaterial::dielectric()]);
    renderer.upload_instances(
        &device,
        &queue,
        &[InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    let vp = make_vp(eye, glam::Vec3::ZERO, 45.0);
    renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
    renderer.set_lights(&queue, [0.15, 0.15, 0.2], &[]);
    Some((device, queue, mesh, renderer))
}

fn direct_fog_at(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    ray: (glam::Vec3, glam::Vec3),
    hdr_rgb: [f64; 3],
    depth: f32,
    settings: FogSettings,
) -> (Vec<u8>, glam::Mat4) {
    let vp = make_vp(ray.0, ray.1, 60.0);
    renderer.set_camera(queue, &vp.to_cols_array_2d(), ray.0.to_array());
    let rgba = run_direct_fog(device, queue, renderer, hdr_rgb, depth, settings);
    (rgba, vp)
}

pub(super) fn render_plan(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &ornis_render::Mesh,
    plan: &mut RenderFrame3D,
) -> Vec<u8> {
    let target_tex = tex(
        device,
        "plan target",
        FORMAT_SRGB,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let view = target_tex.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    plan.render(
        RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: &view,
        },
        renderer,
        mesh,
        1,
    );
    queue.submit(Some(encoder.finish()));
    common::read_back(device, queue, &target_tex)
}

fn assert_pixel_matches_cpu(got: [u8; 4], expected_lin: [f32; 3], label: &str) {
    for ch in 0..3 {
        let expected = aces_u8(expected_lin[ch]);
        let diff = (i16::from(got[ch]) - i16::from(expected)).abs();
        assert!(
            diff <= 2,
            "{label} ch {ch}: gpu={} vs cpu={expected}",
            got[ch]
        );
    }
}

#[test]
fn height_fog_below_and_above_layer_matches_cpu_integral() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let renderer = Renderer3D::new(&device, &surface(FORMAT_UNORM), 1);
    let eye = glam::Vec3::new(0.0, 2.0, 6.0);
    let vp = make_vp(eye, glam::Vec3::new(0.0, 2.0, 0.0), 60.0);
    let inv_vp = vp.inverse();
    renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());

    let hdr = [0.05f32, 0.05, 0.05];
    let depth = 0.92f32;
    let settings = FogSettings::new(
        LinearRgb::new([0.35, 0.55, 0.85]),
        FogDensity::expect_valid(0.08),
    )
    .with_height(0.35, 2.0);
    let rgba = run_direct_fog(
        &device,
        &queue,
        &renderer,
        [0.05, 0.05, 0.05],
        depth,
        settings,
    );

    let above_y = SIZE.1 / 6;
    let below_y = SIZE.1 - SIZE.1 / 6;
    let mid_x = SIZE.0 / 2;
    assert!(unproject_world(inv_vp, mid_x, above_y, depth).y > 2.0);
    assert!(unproject_world(inv_vp, mid_x, below_y, depth).y < 2.0);
    for &(px, py) in &[
        (SIZE.0 / 4, above_y),
        (mid_x, above_y),
        (SIZE.0 * 3 / 4, above_y),
        (SIZE.0 / 4, below_y),
        (mid_x, below_y),
        (SIZE.0 * 3 / 4, below_y),
    ] {
        let world = unproject_world(inv_vp, px, py, depth);
        let expected = apply_height_fog(
            hdr,
            eye.to_array(),
            world.to_array(),
            FogState::Enabled(settings),
        );
        assert_pixel_matches_cpu(pixel(&rgba, px, py), expected, "height fog");
    }
    let above_px = pixel(&rgba, mid_x, above_y);
    let below_px = pixel(&rgba, mid_x, below_y);
    assert!(
        below_px[2] > above_px[2] + 30,
        "below={below_px:?} above={above_px:?}"
    );
}

#[test]
fn disabled_fog_and_fog_desc_off_match_no_fog_path() {
    let Some((device, queue, mesh, renderer)) = try_sphere_setup(glam::Vec3::new(0.0, 0.0, 4.0))
    else {
        return;
    };

    let mut plain = RenderFrame3D::new(FORMAT_SRGB, SIZE);
    let baseline = render_plan(&device, &queue, &renderer, &mesh, &mut plain);

    let zero_desc = FogDesc {
        enabled: true,
        density: 0.0,
        height_falloff: 0.25,
        inscatter_intensity: 2.0,
        ..Default::default()
    };
    let zero_state = fog_state_from_desc(&zero_desc, &[]);
    assert_eq!(zero_state, FogState::Disabled);
    renderer.set_fog(zero_state);
    let with_zero = render_plan(&device, &queue, &renderer, &mesh, &mut plain);

    let mut disabled_plan = RenderFrame3D::new_with_fog(
        FORMAT_SRGB,
        SIZE,
        Technique::Deferred,
        Bloom::Off,
        FogWiring::new(FogPlacement::AfterComposite, FogState::Disabled),
    );
    let with_disabled = render_plan(&device, &queue, &renderer, &mesh, &mut disabled_plan);
    assert_eq!(
        baseline, with_zero,
        "density=0 must be bit-identical to the no-fog frame"
    );
    assert_eq!(
        baseline, with_disabled,
        "disabled FogPass must be bit-identical to the no-fog frame"
    );

    let desc_off = FogDesc {
        enabled: false,
        density: 0.25,
        height_falloff: 0.4,
        ..FogDesc::default()
    };
    renderer.set_fog(fog_state_from_desc(&desc_off, &[]));
    assert_eq!(renderer.fog_state(), FogState::Disabled);
    let from_desc_off = render_plan(&device, &queue, &renderer, &mesh, &mut plain);
    assert_eq!(
        baseline, from_desc_off,
        "FogDesc {{ enabled: false }} must be bit-identical to the no-fog frame"
    );

    // 128x128 frame rendered by master 856d28bc with the same sphere, camera,
    // lights and RenderFrame3D::new plan (lavapipe).
    let master = include_bytes!("master_disabled_fog_856d28bc.rgba");
    assert_eq!(
        baseline.as_slice(),
        master.as_slice(),
        "disabled fog frame must be bit-identical to master 856d28bc"
    );
    assert_eq!(from_desc_off.as_slice(), master.as_slice());
}

#[test]
fn sun_inscattering_is_brighter_toward_the_sun() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let renderer = Renderer3D::new(&device, &surface(FORMAT_UNORM), 1);
    let eye = glam::Vec3::new(0.0, 1.0, 0.0);
    let sun_dir = glam::Vec3::new(0.0, 0.15, -1.0).normalize();
    let depth = 0.94f32;
    let hdr = [0.02f32, 0.02, 0.03];
    let settings = FogSettings::new(
        LinearRgb::new([0.12, 0.16, 0.22]),
        FogDensity::expect_valid(0.1),
    )
    .with_height(0.15, 1.0)
    .with_inscattering(
        sun_dir.to_array(),
        LinearRgb::new([1.0, 0.85, 0.55]),
        2.5,
        0.75,
    );

    let (toward_buf, vp_toward) = direct_fog_at(
        &device,
        &queue,
        &renderer,
        (eye, eye + sun_dir),
        [0.02, 0.02, 0.03],
        depth,
        settings,
    );
    let (away_buf, _) = direct_fog_at(
        &device,
        &queue,
        &renderer,
        (eye, eye - sun_dir),
        [0.02, 0.02, 0.03],
        depth,
        settings,
    );
    let toward = pixel(&toward_buf, 32, 32);
    let away = pixel(&away_buf, 32, 32);

    assert!(
        toward[0] > away[0] + 60 && toward[1] > away[1] + 50,
        "toward={toward:?} away={away:?}"
    );
    let world_toward = unproject_world(vp_toward.inverse(), 32, 32, depth);
    let expected = apply_height_fog(
        hdr,
        eye.to_array(),
        world_toward.to_array(),
        FogState::Enabled(settings),
    );
    assert_pixel_matches_cpu(toward, expected, "sun inscattering");
}

#[test]
fn sky_color_drives_fog_when_use_sky_color_is_enabled() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let mut renderer = Renderer3D::new(&device, &surface(FORMAT_UNORM), 1);
    let sun = UnitVec3::normalize(glam::Vec3::new(0.0, 0.5, -0.866)).unwrap();
    renderer
        .set_sky(
            &device,
            &queue,
            SkySource::Procedural {
                turbidity: 2.5,
                intensity: 1.0,
            },
            sun,
        )
        .expect("procedural sky");
    let expected_sky = sky_horizon_color(renderer.sky_environment().expect("sky active"));

    let eye = glam::Vec3::new(0.0, 1.0, 5.0);
    let settings = FogSettings::new(
        LinearRgb::new([0.0, 0.0, 0.0]),
        FogDensity::expect_valid(0.5),
    )
    .with_height(0.1, 1.0)
    .with_sky_color(true);
    let depth = 0.95f32;
    let (buf, vp) = direct_fog_at(
        &device,
        &queue,
        &renderer,
        (eye, glam::Vec3::new(0.0, 1.0, 0.0)),
        [0.0, 0.0, 0.0],
        depth,
        settings,
    );
    let center = pixel(&buf, 32, 32);
    assert!(
        center[0] > 5 && center[1] > 5 && center[2] > 5,
        "got {center:?}"
    );

    let world = unproject_world(vp.inverse(), 32, 32, depth);
    let cpu_settings = FogSettings::new(expected_sky, settings.density).with_height(0.1, 1.0);
    let expected = apply_height_fog(
        [0.0; 3],
        eye.to_array(),
        world.to_array(),
        FogState::Enabled(cpu_settings),
    );
    assert_pixel_matches_cpu(center, expected, "sky fog");
}

#[test]
fn renderer_set_fog_applies_through_standard_aa_frame_plan() {
    let Some((device, queue, mesh, renderer)) = try_sphere_setup(glam::Vec3::new(0.0, 0.0, 5.0))
    else {
        return;
    };
    renderer.set_anti_alias(AntiAliasMode::Fxaa);
    let mut plan = RenderFrame3D::new_with_aa(
        FORMAT_SRGB,
        SIZE,
        Technique::Hybrid,
        Bloom::Off,
        AaWiring::new(AntiAliasMode::Fxaa),
    );
    renderer.set_fog(FogState::Disabled);
    let off = render_plan(&device, &queue, &renderer, &mesh, &mut plan);

    let fog = FogSettings::new(
        LinearRgb::new([0.4, 0.6, 0.9]),
        FogDensity::expect_valid(0.25),
    )
    .with_height(0.2, 0.0);
    renderer.set_fog(FogState::Enabled(fog));
    let on = render_plan(&device, &queue, &renderer, &mesh, &mut plan);
    assert_ne!(
        off, on,
        "enabling fog via Renderer3D::set_fog must change the AA frame"
    );
    assert!(pixel(&on, 4, 4)[2] > pixel(&off, 4, 4)[2] + 40);
}
