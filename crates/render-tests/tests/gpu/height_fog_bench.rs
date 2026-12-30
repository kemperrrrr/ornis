//! Interleaved A/B benchmark of the atmospheric fog pass cost (#165).
//!
//! Set `ORNIS_FOG_BENCH_ITERS=60` and `ORNIS_FOG_BENCH_SIZE=1024` with
//! `-- --nocapture --test-threads=1` to capture GPU pass timestamps and
//! wall-clock frame medians/p95 on M1 or lavapipe.

use ornis_core::units::{Degrees, LinearRgb, Meters};
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    Bloom, CameraView, FogDensity, FogPlacement, FogSettings, FogState, FogWiring, InstanceData,
    LargeWorldConfig, MaterialIdx, OpenPBRMaterial, RenderFrame3D, Renderer3D, Technique,
    camera_view_projection_ex, create_sphere,
};
use std::time::Instant;

const FORMAT_SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

fn bench_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let ts = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    match ornis_render::gpu_test::device(ts, false)
        .or_else(|_| ornis_render::gpu_test::device(wgpu::Features::empty(), false))
    {
        Ok(pair) => Some(pair),
        Err(error) => {
            assert!(!ornis_render::gpu_required(), "no wgpu adapter: {error}");
            None
        }
    }
}

fn run_timed(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    mesh: &ornis_render::Mesh,
    view: &wgpu::TextureView,
    plan: &mut RenderFrame3D,
) -> (f64, Option<f64>) {
    let t0 = Instant::now();
    let mut encoder = device.create_command_encoder(&Default::default());
    plan.render(
        RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: view,
        },
        renderer,
        mesh,
        1,
    );
    queue.submit(Some(encoder.finish()));
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let wall_ms = t0.elapsed().as_secs_f64() * 1000.0;
    plan.pump_pass_profiler();
    let gpu_fog_ms = plan.pass_gpu_times().and_then(|times| {
        times
            .passes
            .iter()
            .find(|p| p.name == "fog")
            .map(|p| p.milliseconds)
    });
    (wall_ms, gpu_fog_ms)
}

fn median_p95(mut samples: Vec<f64>) -> (f64, f64) {
    samples.sort_by(|a, b| a.total_cmp(b));
    let mid = samples[samples.len() / 2];
    let p95 = samples[((samples.len() - 1) * 95) / 100];
    (mid, p95)
}

#[test]
fn fog_pass_ab_cost() {
    let Some((device, queue)) = bench_device() else {
        return;
    };
    let iters: usize = std::env::var("ORNIS_FOG_BENCH_ITERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let dim: u32 = std::env::var("ORNIS_FOG_BENCH_SIZE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(128);
    let size = (dim, dim);
    let cfg = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: FORMAT_SRGB,
        width: dim,
        height: dim,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    let renderer = Renderer3D::new(&device, &cfg, 1);
    let mesh = create_sphere(&device, 1.0, 12, 8);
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
    let eye = glam::Vec3::new(0.0, 1.0, 5.0);
    let cam = CameraView {
        eye,
        target: glam::Vec3::ZERO,
        up: glam::Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: Degrees::new(45.0),
        near: Meters::new(0.5),
        far: Meters::new(40.0),
    };
    let (vp, _) = camera_view_projection_ex(&cam, size, LargeWorldConfig::COMPATIBILITY);
    renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
    renderer.set_lights(&queue, [0.1, 0.1, 0.15], &[]);

    let classic = FogSettings::new(
        LinearRgb::new([0.4, 0.5, 0.65]),
        FogDensity::expect_valid(0.08),
    );
    let height_sun = classic.with_height(0.25, 0.0).with_inscattering(
        [0.0, 0.3, -0.95],
        LinearRgb::new([1.0, 0.85, 0.6]),
        2.0,
        0.75,
    );

    let mut plan_off = RenderFrame3D::new(FORMAT_SRGB, size);
    let mut plan_classic = RenderFrame3D::new_with_fog(
        FORMAT_SRGB,
        size,
        Technique::Deferred,
        Bloom::Off,
        FogWiring::new(FogPlacement::AfterComposite, FogState::Enabled(classic)),
    );
    let mut plan_height = RenderFrame3D::new_with_fog(
        FORMAT_SRGB,
        size,
        Technique::Deferred,
        Bloom::Off,
        FogWiring::new(FogPlacement::AfterComposite, FogState::Enabled(height_sun)),
    );
    plan_off.enable_pass_profiler(&device, &queue);
    plan_classic.enable_pass_profiler(&device, &queue);
    plan_height.enable_pass_profiler(&device, &queue);

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fog bench target"),
        size: wgpu::Extent3d {
            width: dim,
            height: dim,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT_SRGB,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&Default::default());

    for _ in 0..3 {
        let _ = run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_off);
        let _ = run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_classic);
        let _ = run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_height);
    }

    let mut off_wall = Vec::with_capacity(iters);
    let mut classic_wall = Vec::with_capacity(iters);
    let mut height_wall = Vec::with_capacity(iters);
    let mut classic_gpu = Vec::new();
    let mut height_gpu = Vec::new();

    for i in 0..iters {
        let order = i % 2 == 0;
        if order {
            off_wall.push(run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_off).0);
        }
        let (wc, gc) = run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_classic);
        let (wh, gh) = run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_height);
        classic_wall.push(wc);
        height_wall.push(wh);
        if let Some(ms) = gc {
            classic_gpu.push(ms);
        }
        if let Some(ms) = gh {
            height_gpu.push(ms);
        }
        if !order {
            off_wall.push(run_timed(&device, &queue, &renderer, &mesh, &view, &mut plan_off).0);
        }
    }

    let (off_m, off_p95) = median_p95(off_wall);
    let (cl_m, cl_p95) = median_p95(classic_wall);
    let (ht_m, ht_p95) = median_p95(height_wall);
    eprintln!("FOG_BENCH size={dim}x{dim} iters={iters} (wall-clock ms):");
    eprintln!("  off:          median={off_m:.3}ms p95={off_p95:.3}ms");
    eprintln!("  classic_fog:  median={cl_m:.3}ms p95={cl_p95:.3}ms");
    eprintln!("  height+sun:   median={ht_m:.3}ms p95={ht_p95:.3}ms");
    if !classic_gpu.is_empty() && !height_gpu.is_empty() {
        let (cg_m, cg_p95) = median_p95(classic_gpu);
        let (hg_m, hg_p95) = median_p95(height_gpu);
        eprintln!("FOG_BENCH gpu_pass_timestamp (ms):");
        eprintln!("  classic_fog:  median={cg_m:.4}ms p95={cg_p95:.4}ms");
        eprintln!("  height+sun:   median={hg_m:.4}ms p95={hg_p95:.4}ms");
    }
}
