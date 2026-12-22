//! Manual timing probe for one window-camera frame path (#528).
//!
//! Records the full deferred plan into an offscreen target a fixed number of
//! times and prints the median/p95 CPU *recording* time (`RenderFrame3D::render`
//! without waiting for the GPU). It measures no GPU execution, so compare
//! before/after numbers only from the same profile and machine:
//!
//! ```sh
//! cargo test -p ornis-render --test window_frame_cost --release -- --ignored --nocapture
//! cargo test -p ornis-render --test window_frame_cost -- --ignored --nocapture
//! ```
//!
//! The probe uses only the pre-existing public API, so the same file compiles
//! against the commit before the render-to-texture change: before/after
//! numbers come from one probe, not two different benchmarks.

use ornis_render::render_backend::RenderContext;
use ornis_render::{
    Bloom, InstanceData, MaterialIdx, OpenPBRMaterial, RenderFrame3D, Renderer3D, Technique,
};

/// Frame edge in pixels (small enough to keep a debug run quick).
const SIZE: u32 = 256;
/// Recorded frames per run (the first few are warm-up).
const FRAMES: usize = 200;
/// Warm-up frames dropped before the statistics.
const WARMUP: usize = 20;
/// Instance count of the frame.
const INSTANCES: u32 = 8;

#[test]
#[ignore = "manual timing probe; run with --ignored --nocapture"]
fn window_camera_frame_cost() {
    // qual:allow(dry, fragment) reason: "the headless-GPU skip line is the shared shape of every GPU gate"
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIP: no wgpu adapter");
        return;
    };
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: SIZE,
        height: SIZE,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let renderer = Renderer3D::new(&device, &config, 1);
    renderer.set_lights(&queue, [0.2; 3], &[]);
    let view_proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 1.0, 0.1, 100.0)
            * glam::camera::rh::view::look_at_mat4(
                glam::Vec3::new(0.0, 0.5, 5.0),
                glam::Vec3::ZERO,
                glam::Vec3::Y,
            );
    renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), [0.0, 0.5, 5.0]);
    renderer.upload_materials(&device, &queue, &[OpenPBRMaterial::default()]);
    let instances: Vec<InstanceData> = (0..INSTANCES)
        .map(|i| {
            let model =
                glam::Mat4::from_translation(glam::Vec3::new(i as f32 * 0.25 - 1.0, 0.0, 0.0));
            InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: MaterialIdx::from_raw(0),
            }
        })
        .collect();
    renderer.upload_instances(&device, &queue, &instances);
    let mesh = ornis_render::create_sphere(&device, 0.25, 16, 12);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("window cost target"),
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut plan = RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (SIZE, SIZE),
        Technique::Hybrid,
        Bloom::Off,
    );
    let mut samples = Vec::with_capacity(FRAMES - WARMUP);
    for frame in 0..FRAMES {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("window cost encoder"),
        });
        let start = std::time::Instant::now();
        plan.render(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target: &view,
            },
            &renderer,
            &mesh,
            INSTANCES,
        );
        let elapsed = start.elapsed();
        queue.submit(std::iter::once(encoder.finish()));
        if frame >= WARMUP {
            samples.push(elapsed);
        }
    }
    samples.sort();
    let median = samples[samples.len() / 2];
    let p95 = samples[samples.len() * 95 / 100];
    eprintln!(
        "window frame record ({SIZE}x{SIZE}, {INSTANCES} instances): median {median:?}, p95 {p95:?} over {} frames",
        samples.len()
    );
}
