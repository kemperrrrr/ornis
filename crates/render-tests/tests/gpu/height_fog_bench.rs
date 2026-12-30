//! Interleaved A/B benchmark of the atmospheric fog cost through the real
//! scene path (Renderer3D::set_fog + RenderFrame3D::new Hybrid composite, #165).
//!
//! Set ORNIS_FOG_BENCH_ITERS=60 and ORNIS_FOG_BENCH_SIZE=1024 with
//! -- --nocapture --test-threads=1 to capture wall-clock frame medians/p95
//! and composite GPU pass timestamps when the adapter supports encoder queries.

use ornis_core::units::{Degrees, LinearRgb, Meters};
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    CameraView, FogDensity, FogSettings, FogState, InstanceData, LargeWorldConfig, MaterialIdx,
    OpenPBRMaterial, RenderFrame3D, Renderer3D, camera_view_projection_ex, create_sphere,
};
use std::time::Instant;

const FORMAT_SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const WARMUP_ITERS: usize = 3;

struct BenchCtx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    mesh: ornis_render::Mesh,
    view: wgpu::TextureView,
    plan: RenderFrame3D,
}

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

fn build_bench_ctx(device: wgpu::Device, queue: wgpu::Queue, dim: u32) -> BenchCtx {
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

    let mut plan = RenderFrame3D::new(FORMAT_SRGB, size);
    plan.enable_pass_profiler(&device, &queue);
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
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    BenchCtx {
        device,
        queue,
        renderer,
        mesh,
        view,
        plan,
    }
}

fn run_timed(ctx: &mut BenchCtx, state: FogState) -> (f64, Option<f64>) {
    ctx.renderer.set_fog(state);
    let t0 = Instant::now();
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    ctx.plan.render(
        RenderContext {
            device: &ctx.device,
            queue: &ctx.queue,
            encoder: &mut encoder,
            target: &ctx.view,
        },
        &ctx.renderer,
        &ctx.mesh,
        1,
    );
    ctx.queue.submit(Some(encoder.finish()));
    let _ = ctx.device.poll(wgpu::PollType::wait_indefinitely());
    let wall_ms = t0.elapsed().as_secs_f64() * 1000.0;
    ctx.plan.pump_pass_profiler();
    let gpu_composite_ms = ctx.plan.pass_gpu_times().and_then(|times| {
        times
            .passes
            .iter()
            .find(|p| p.name == "composite")
            .map(|p| p.milliseconds)
    });
    (wall_ms, gpu_composite_ms)
}

fn median_p95(mut samples: Vec<f64>) -> (f64, f64) {
    samples.sort_by(|a, b| a.total_cmp(b));
    let mid = samples[samples.len() / 2];
    let p95 = samples[((samples.len() - 1) * 95) / 100];
    (mid, p95)
}

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

#[test]
fn fog_pass_ab_cost() {
    let Some((device, queue)) = bench_device() else {
        return;
    };
    let iters = env_usize("ORNIS_FOG_BENCH_ITERS", 4);
    let dim = env_usize("ORNIS_FOG_BENCH_SIZE", 128) as u32;
    let mut ctx = build_bench_ctx(device, queue, dim);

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
    let modes = [
        FogState::Disabled,
        FogState::Enabled(classic),
        FogState::Enabled(height_sun),
    ];

    for _ in 0..WARMUP_ITERS {
        for &state in &modes {
            let _ = run_timed(&mut ctx, state);
        }
    }

    let mut wall = [
        Vec::with_capacity(iters),
        Vec::with_capacity(iters),
        Vec::with_capacity(iters),
    ];
    let mut gpu = [Vec::new(), Vec::new(), Vec::new()];
    for i in 0..iters {
        let order = [i % 3, (i + 1) % 3, (i + 2) % 3];
        for idx in order {
            let (w, g) = run_timed(&mut ctx, modes[idx]);
            wall[idx].push(w);
            if let Some(ms) = g {
                gpu[idx].push(ms);
            }
        }
    }

    let (off_m, off_p95) = median_p95(wall[0].clone());
    let (cl_m, cl_p95) = median_p95(wall[1].clone());
    let (ht_m, ht_p95) = median_p95(wall[2].clone());
    println!("FOG_BENCH path=set_fog+composite size={dim}x{dim} iters={iters} (wall-clock ms):");
    println!("  off:          median={off_m:.3}ms p95={off_p95:.3}ms");
    println!("  classic_fog:  median={cl_m:.3}ms p95={cl_p95:.3}ms");
    println!("  height+sun:   median={ht_m:.3}ms p95={ht_p95:.3}ms");
    if !gpu[0].is_empty() && !gpu[1].is_empty() && !gpu[2].is_empty() {
        let (go_m, go_p95) = median_p95(gpu[0].clone());
        let (gc_m, gc_p95) = median_p95(gpu[1].clone());
        let (gh_m, gh_p95) = median_p95(gpu[2].clone());
        println!("FOG_BENCH gpu_pass_timestamp (composite, ms):");
        println!("  off:          median={go_m:.4}ms p95={go_p95:.4}ms");
        println!(
            "  classic_fog:  median={gc_m:.4}ms p95={gc_p95:.4}ms (delta={:+.4}ms)",
            gc_m - go_m
        );
        println!(
            "  height+sun:   median={gh_m:.4}ms p95={gh_p95:.4}ms (delta={:+.4}ms)",
            gh_m - go_m
        );
    } else {
        println!(
            "FOG_BENCH gpu_pass_timestamp: unavailable on this adapter (requires TIMESTAMP_QUERY_INSIDE_ENCODERS)"
        );
    }
    assert!(wall[0].len() == iters && wall[1].len() == iters && wall[2].len() == iters);
}
