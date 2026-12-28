//! Sky and environment GPU gates (#157).
//!
//! Skip contract: returns early with a note when no adapter exists.
//! `ORNIS_REQUIRE_GPU=1` panics when no adapter exists.

#[allow(dead_code)]
use super::common;

use common::sized::{FrameSpec, render_and_readback};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::{
    CameraView, InstanceData, LargeWorldConfig, MaterialIdx, OpenPBRMaterial, Renderer3D,
    SkySource, camera_view_projection_ex, create_sphere,
};
use ornis_texture::EquirectHdr;

const W: u32 = 64;
const H: u32 = 64;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

fn try_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    match ornis_render::gpu_test::device(wgpu::Features::empty(), false) {
        Ok(pair) => Some(pair),
        Err(error) => {
            assert!(
                !ornis_render::gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu adapter: {error}"
            );
            eprintln!("SKIPPED (sky_environment): no wgpu adapter ({error})");
            None
        }
    }
}

fn surface() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: FORMAT,
        width: W,
        height: H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

fn axis_equirect() -> EquirectHdr {
    let width = 32;
    let height = 16;
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let v = (y as f32 + 0.5) / height as f32;
            rgb.extend_from_slice(&axis_color(u, v));
        }
    }
    EquirectHdr::from_rgb(width, height, rgb).expect("equirect")
}

fn axis_color(u: f32, v: f32) -> [f32; 3] {
    let dir = ornis_render::sky::equirect_direction(u, v);
    let a = dir.abs();
    if a.x >= a.y && a.x >= a.z {
        if dir.x >= 0.0 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 1.0]
        }
    } else if a.y >= a.z {
        if dir.y >= 0.0 {
            [1.0, 1.0, 1.0]
        } else {
            [0.05, 0.05, 0.05]
        }
    } else if dir.z >= 0.0 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn look_dir(dir: glam::Vec3, config: LargeWorldConfig) -> ([[f32; 4]; 4], [f32; 3]) {
    let axis = dir.normalize();
    let eye = -axis * 4.0;
    let up = if axis.y.abs() > 0.9 {
        glam::Vec3::Z
    } else {
        glam::Vec3::Y
    };
    let view = CameraView {
        eye,
        target: glam::Vec3::ZERO,
        up,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(60.0),
        near: Meters::new(0.1),
        far: Meters::new(50.0),
    };
    let (vp, eye) = camera_view_projection_ex(&view, (W, H), config);
    (vp.to_cols_array_2d(), eye.to_array())
}

fn world_config(large: bool) -> LargeWorldConfig {
    if large {
        LargeWorldConfig::LARGE_WORLD
    } else {
        LargeWorldConfig::COMPATIBILITY
    }
}

fn render_sky(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: SkySource,
    dir: glam::Vec3,
    large: bool,
) -> Vec<u8> {
    let config = world_config(large);
    let mut renderer = if large {
        Renderer3D::new_with_large_world(device, &surface(), 1, config)
    } else {
        Renderer3D::new(device, &surface(), 1)
    };
    renderer
        .set_sky(device, queue, source, UnitVec3::Y)
        .expect("sky");
    let mesh = create_sphere(device, 0.01, 4, 4);
    renderer.upload_materials(device, queue, &[OpenPBRMaterial::dielectric()]);
    renderer.upload_instances(device, queue, &[]);
    let (vp, eye) = look_dir(dir, config);
    renderer.set_camera(queue, &vp, eye);
    renderer.set_lights(queue, [0.0, 0.0, 0.0], &[]);
    draw(device, queue, &renderer, &mesh, 0)
}

fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &ornis_render::Mesh,
    instances: u32,
) -> Vec<u8> {
    render_and_readback(
        device,
        queue,
        &FrameSpec {
            size: (W, H),
            format: FORMAT,
        },
        |encoder, view| {
            renderer.render_scene(device, queue, encoder, view, mesh, instances);
        },
    )
}

fn center(pixels: &[u8]) -> [u8; 3] {
    let i = (((H / 2) * W + W / 2) * 4) as usize;
    [pixels[i], pixels[i + 1], pixels[i + 2]]
}

#[test]
fn skybox_axis_views_match_in_both_depth_conventions() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let source = SkySource::Hdri(axis_equirect());
    for large in [false, true] {
        let plus_x = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::X,
            large,
        ));
        let minus_x = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::NEG_X,
            large,
        ));
        let plus_y = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::Y,
            large,
        ));
        let minus_y = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::NEG_Y,
            large,
        ));
        let plus_z = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::Z,
            large,
        ));
        let minus_z = center(&render_sky(
            &device,
            &queue,
            source.clone(),
            glam::Vec3::NEG_Z,
            large,
        ));
        assert!(
            plus_x[0] > plus_x[1] && plus_x[0] > plus_x[2],
            "+X {plus_x:?} large={large}"
        );
        assert!(
            minus_x[1] > minus_x[0] && minus_x[2] > minus_x[0],
            "-X {minus_x:?} large={large}"
        );
        assert!(
            plus_y[0] > 80 && plus_y[1] > 80 && plus_y[2] > 80,
            "+Y {plus_y:?} large={large}"
        );
        assert!(
            minus_y[0] < plus_y[0] && minus_y[1] < plus_y[1] && minus_y[2] < plus_y[2],
            "-Y {minus_y:?} should be darker than +Y {plus_y:?} large={large}"
        );
        assert!(
            plus_z[1] > plus_z[0] && plus_z[1] > plus_z[2],
            "+Z {plus_z:?} large={large}"
        );
        assert!(
            minus_z[2] > minus_z[0] && minus_z[2] > minus_z[1],
            "-Z {minus_z:?} large={large}"
        );
    }
}

#[test]
fn metal_sphere_reflects_the_sky() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let mut renderer = Renderer3D::new(&device, &surface(), 1);
    renderer
        .set_sky(
            &device,
            &queue,
            SkySource::Hdri(axis_equirect()),
            UnitVec3::Y,
        )
        .expect("sky");
    let mesh = create_sphere(&device, 1.0, 16, 12);
    let mut material = OpenPBRMaterial::metal();
    material.specular.roughness(0.0);
    renderer.upload_materials(&device, &queue, &[material]);
    let model = glam::Mat4::IDENTITY;
    renderer.upload_instances(
        &device,
        &queue,
        &[InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    // Camera on +Z looking at the origin: the centre reflection looks down +Z.
    let (vp, eye) = look_dir(glam::Vec3::NEG_Z, LargeWorldConfig::COMPATIBILITY);
    renderer.set_camera(&queue, &vp, eye);
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &[]);
    let pixels = draw(&device, &queue, &renderer, &mesh, 1);
    let mid = center(&pixels);
    let sky = renderer.sky_environment().expect("sky");
    let cpu = sky.cube.sample(UnitVec3::Z).to_linear_rgb().as_array();
    let expected = display_metal_reflection(cpu);
    for channel in 0..3 {
        let delta = (f32::from(mid[channel]) - expected[channel]).abs();
        assert!(
            delta < 48.0,
            "mirror sphere {mid:?} vs CPU display {expected:?} linear {cpu:?}"
        );
    }
}

fn display_metal_reflection(prefiltered: [f32; 3]) -> [f32; 3] {
    let lut = ornis_render::integrate_brdf(
        ornis_core::units::Clamped01::ONE,
        ornis_core::units::Clamped01::ZERO,
    );
    let f0 = 0.9;
    let mut out = [0.0; 3];
    for channel in 0..3 {
        let fresnel = f0 * lut.scale() + lut.bias();
        let hdr = prefiltered[channel] * fresnel;
        out[channel] = linear_to_srgb_byte(aces(hdr));
    }
    out
}

fn aces(x: f32) -> f32 {
    let fitted = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
    fitted.clamp(0.0, 1.0)
}

fn linear_to_srgb_byte(linear: f32) -> f32 {
    let encoded = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    encoded.clamp(0.0, 1.0) * 255.0
}

#[test]
fn procedural_sky_zenith_horizon_and_sun_sit_in_range() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let source = SkySource::Procedural {
        turbidity: 2.5,
        intensity: 1.0,
    };
    let zenith = center(&render_sky(
        &device,
        &queue,
        source.clone(),
        glam::Vec3::Y,
        false,
    ));
    let horizon = center(&render_sky(
        &device,
        &queue,
        source.clone(),
        glam::Vec3::Z,
        false,
    ));
    let sun = glam::Vec3::new(0.0, 0.4, 1.0).normalize();
    let toward = center(&render_sky(&device, &queue, source, sun, false));
    assert!(
        zenith[2] as u16 + 10 >= zenith[0] as u16,
        "zenith {zenith:?}"
    );
    assert!(
        horizon[0] > 0 || horizon[1] > 0 || horizon[2] > 0,
        "horizon {horizon:?}"
    );
    assert!(toward[0] as u16 + toward[1] as u16 > 20, "sun {toward:?}");
}

#[test]
fn default_off_matches_an_unbound_sky() {
    let Some((device, queue)) = try_device() else {
        return;
    };
    let mesh = create_sphere(&device, 1.0, 8, 6);
    let mut baseline = Renderer3D::new(&device, &surface(), 1);
    let mut off = Renderer3D::new(&device, &surface(), 1);
    off.set_sky(&device, &queue, SkySource::Off, UnitVec3::Y)
        .expect("off");
    for renderer in [&mut baseline, &mut off] {
        renderer.upload_materials(&device, &queue, &[OpenPBRMaterial::dielectric()]);
        let model = glam::Mat4::IDENTITY;
        renderer.upload_instances(
            &device,
            &queue,
            &[InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: MaterialIdx::from_raw(0),
            }],
        );
        let (vp, eye) = look_dir(glam::Vec3::Z, LargeWorldConfig::COMPATIBILITY);
        renderer.set_camera(&queue, &vp, eye);
        renderer.set_lights(&queue, [0.1, 0.1, 0.15], &[]);
    }
    let a = draw(&device, &queue, &baseline, &mesh, 1);
    let b = draw(&device, &queue, &off, &mesh, 1);
    assert_eq!(a, b);
}
