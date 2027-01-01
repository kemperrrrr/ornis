//! GPU gate for the froxel volumetric fog (#165, phase 2).
//!
//! Runs the injection pass (one invocation per froxel writes the density and
//! the sun visibility of its cell) and the integration pass (the view ray
//! walks the volume), and compares the result with the CPU reference of the
//! same walk.
//!
//! The reference assumes an unshadowed sun, so the gate runs without the
//! cascades: with them the froxels carry shadows the CPU cannot reproduce.
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use ornis_core::units::LinearRgb;
use ornis_render::froxel::{FroxelVolume, apply_froxel_fog};
use ornis_render::{
    CameraUniform, CameraView, FogDensity, FogSettings, FroxelFogInputs, LargeWorldConfig,
    Renderer3D, camera_view_projection_ex,
};

use ornis_core::units::{Degrees, Meters};

use common::parity::half_to_f32;

/// The offscreen edge in pixels (square).
const SIZE: u32 = common::SIZE;

/// Bytes per pixel of the `rgba16float` target.
const BPP: u32 = 8;

/// The depth the gate clears the depth buffer to: a plane about 22 metres
/// away, inside the froxel grid and below its transition band.
const DEPTH: f32 = 0.99;

/// The linear HDR colour the gate clears the scene layer to.
const HDR: [f32; 3] = [0.05, 0.05, 0.05];

/// The largest difference the gate accepts between the GPU and the CPU
/// reference.
///
/// The volume is `rgba16float`, so the density the integration reads is the
/// rounded one; the half-float of the target rounds the result again.
const TOLERANCE: f32 = 5.0e-3;

/// The view-projection of the gate's camera.
fn make_vp(eye: glam::Vec3, target: glam::Vec3) -> glam::Mat4 {
    let view = CameraView {
        eye,
        target,
        up: glam::Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(60.0),
        near: Meters::new(0.5),
        far: Meters::new(40.0),
    };
    camera_view_projection_ex(&view, (SIZE, SIZE), LargeWorldConfig::COMPATIBILITY).0
}

/// The fog the gate renders.
fn settings() -> FogSettings {
    FogSettings::new(
        LinearRgb::new([0.35, 0.5, 0.75]),
        FogDensity::expect_valid(0.06),
    )
    .with_height(0.05, 1.0)
    .with_inscattering(
        glam::Vec3::new(0.0, 0.2, -1.0).normalize().to_array(),
        LinearRgb::new([1.0, 0.85, 0.6]),
        1.5,
        0.6,
    )
}

/// The offscreen surface the renderer is built against.
fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: SIZE,
        height: SIZE,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// The renderer of the gate and the camera it renders with.
fn gate(device: &wgpu::Device, queue: &wgpu::Queue) -> (Renderer3D, CameraUniform) {
    let surface = surface_config();
    let renderer = Renderer3D::new(device, &surface, 1);
    renderer.set_lights(queue, [0.15, 0.15, 0.2], &[]);
    let eye = glam::Vec3::new(0.0, 1.0, 5.0);
    let vp = make_vp(eye, glam::Vec3::new(0.0, 1.0, 0.0));
    renderer.set_camera(queue, &vp.to_cols_array_2d(), eye.to_array());
    let camera = renderer.camera_uniform();
    (renderer, camera)
}

/// A colour target of the gate.
fn color_texture(device: &wgpu::Device, label: &str, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// The depth target of the gate.
fn depth_texture(device: &wgpu::Device) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("froxel fog depth"),
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// The colour of the pixel `(x, y)` of the read-back target.
fn pixel(bytes: &[u8], x: u32, y: u32) -> [f32; 3] {
    let base = ((y * SIZE + x) * BPP) as usize;
    let mut out = [0.0f32; 3];
    for (lane, value) in out.iter_mut().enumerate() {
        let offset = base + lane * 2;
        *value = half_to_f32(&bytes[offset..offset + 2]);
    }
    out
}

#[test]
fn the_froxel_fog_matches_the_cpu_reference() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (renderer, camera) = gate(&device, &queue);

    let attach_bind = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    let hdr = color_texture(&device, "froxel fog hdr", attach_bind);
    let depth = depth_texture(&device);
    let target = color_texture(
        &device,
        "froxel fog target",
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let hdr_view = hdr.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let target_view = target.create_view(&Default::default());

    let fog = settings();
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("clear froxel fog inputs"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &hdr_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: f64::from(HDR[0]),
                        g: f64::from(HDR[1]),
                        b: f64::from(HDR[2]),
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(DEPTH),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        drop(_clear);
    }
    renderer.render_froxel_fog(
        &device,
        &queue,
        &mut encoder,
        FroxelFogInputs {
            deferred: &hdr_view,
            forward: &hdr_view,
            bloom: &hdr_view,
            depth: &depth_view,
            target: &target_view,
            settings: fog,
            bloom_intensity: 0.0,
            composite_mode: 0,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    let bytes = common::read_back_with_bpp(&device, &queue, &target, BPP);

    // The CPU reference: the same grid, filled the same way, and the same
    // walk along the view ray.
    let mut volume = FroxelVolume::for_resolution(SIZE, SIZE);
    volume.fill(&camera, &fog);

    let mut checked = 0usize;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let u = (x as f32 + 0.5) / SIZE as f32;
            let v = (y as f32 + 0.5) / SIZE as f32;
            let expected = apply_froxel_fog(HDR, &camera, &volume, &fog, u, v, DEPTH);
            let got = pixel(&bytes, x, y);
            for channel in 0..3 {
                assert!(
                    (got[channel] - expected[channel]).abs() <= TOLERANCE,
                    "pixel ({x}, {y}) channel {channel}: gpu={} vs cpu={expected:?}",
                    got[channel]
                );
            }
            checked += 1;
        }
    }
    assert!(checked > 0, "the gate must compare at least one pixel");
}

#[test]
fn the_froxel_fog_differs_from_the_analytic_one() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (_renderer, camera) = gate(&device, &queue);

    let fog = settings();
    let mut volume = FroxelVolume::for_resolution(SIZE, SIZE);
    volume.fill(&camera, &fog);

    // The froxel walk and the analytic integral disagree: the froxel samples
    // the density per cell, the analytic one integrates it along the ray.
    let u = 0.5;
    let v = 0.5;
    let froxel = apply_froxel_fog(HDR, &camera, &volume, &fog, u, v, DEPTH);
    let analytic = ornis_render::apply_height_fog(
        HDR,
        [0.0, 1.0, 5.0],
        {
            let inv = glam::Mat4::from_cols_array_2d(&camera.inv_view_proj);
            let clip = inv * glam::Vec4::new(u * 2.0 - 1.0, 1.0 - v * 2.0, DEPTH, 1.0);
            clip.truncate() / clip.w
        }
        .to_array(),
        ornis_render::FogState::Enabled(fog),
    );
    let differs = (0..3).any(|channel| (froxel[channel] - analytic[channel]).abs() > 1.0e-4);
    assert!(
        differs,
        "the froxel fog must not be the analytic one: froxel={froxel:?} analytic={analytic:?}"
    );
}
