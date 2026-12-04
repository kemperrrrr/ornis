//! GPU pass profiler (#162).
//!
//! A headless hybrid+bloom frame with the profiler off and on must produce
//! the same pixels. When the device has timestamp queries, N graph nodes
//! yield N non-negative intervals whose sum fits in the frame span. Without
//! the feature the profiler stays `None` and the frame is unchanged.
//!
//! Skip contract: returns early when no adapter exists. `ORNIS_REQUIRE_GPU=1`
//! panics instead, and also panics when lavapipe (or whichever adapter CI
//! selected) cannot timestamp — that gate is the point of this test.

#[allow(dead_code)]
mod common;

use common::HeadlessScene;
use ornis_render::render_backend::RenderContext;
use ornis_render::{Bloom, FrameGpuTimes, RenderFrame3D, Technique};

/// Hybrid + bloom nodes, registration order (see `technique_wires_expected_passes`).
const HYBRID_BLOOM_PASSES: &[&str] = &[
    "gbuffer",
    "lighting",
    "forward",
    "bloom_down0",
    "bloom_down1",
    "bloom_down2",
    "bloom_up1",
    "bloom_up0",
    "composite",
];
/// How many submitted frames to wait for one readback.
const READBACK_ATTEMPTS: u32 = 6;

fn timestamp_features() -> wgpu::Features {
    wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS
}

fn gpu_required() -> bool {
    matches!(std::env::var("ORNIS_REQUIRE_GPU").as_deref(), Ok("1"))
}

fn hybrid_plan() -> RenderFrame3D {
    RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (common::SIZE, common::SIZE),
        Technique::Hybrid,
        Bloom::On,
    )
}

fn render_once(scene: &HeadlessScene, plan: &mut RenderFrame3D) -> Vec<u8> {
    let (texture, view) = common::target(&scene.device, "pass profiler target");
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pass profiler frame"),
        });
    plan.render(
        RenderContext {
            device: &scene.device,
            queue: &scene.queue,
            encoder: &mut encoder,
            target: &view,
        },
        &scene.renderer,
        &scene.mesh,
        1,
    );
    scene.queue.submit(std::iter::once(encoder.finish()));
    let _ = scene.device.poll(wgpu::PollType::wait_indefinitely());
    common::read_back(&scene.device, &scene.queue, &texture)
}

fn collect_times(scene: &HeadlessScene, plan: &mut RenderFrame3D) -> Option<FrameGpuTimes> {
    for _ in 0..READBACK_ATTEMPTS {
        let _ = render_once(scene, plan);
        plan.pump_pass_profiler(&scene.device);
        if let Some(times) = plan.pass_gpu_times() {
            return Some(times.clone());
        }
    }
    None
}

fn assert_intervals(times: &FrameGpuTimes) {
    assert_eq!(times.passes.len(), HYBRID_BLOOM_PASSES.len());
    for (pass, name) in times.passes.iter().zip(HYBRID_BLOOM_PASSES) {
        assert_eq!(pass.name, *name);
        assert!(pass.milliseconds >= 0.0);
    }
    assert!(times.frame_ms >= 0.0);
    let sum: f64 = times.passes.iter().map(|pass| pass.milliseconds).sum();
    let slop = times.frame_ms.abs() * f64::EPSILON * f64::from(times.passes.len() as u32);
    assert!(
        sum <= times.frame_ms + slop,
        "pass sum {sum} exceeds frame {}",
        times.frame_ms
    );
}

#[test]
fn enabled_profiler_does_not_change_pixels() {
    let Some(off) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    let Some(on) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    let mut off_plan = hybrid_plan();
    let mut on_plan = hybrid_plan();
    on_plan.enable_pass_profiler(&on.device, &on.queue);
    let off_pixels = render_once(&off, &mut off_plan);
    let on_pixels = render_once(&on, &mut on_plan);
    assert_eq!(off_pixels, on_pixels);
}

#[test]
fn profiled_frame_reports_one_interval_per_pass() {
    let Some(scene) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    let supported = scene.device.features().contains(timestamp_features());
    if !supported && gpu_required() {
        panic!(
            "ORNIS_REQUIRE_GPU is set but the adapter lacks TIMESTAMP_QUERY | TIMESTAMP_QUERY_INSIDE_ENCODERS"
        );
    }
    let mut plan = hybrid_plan();
    plan.enable_pass_profiler(&scene.device, &scene.queue);
    let times = collect_times(&scene, &mut plan);
    if !supported {
        assert!(times.is_none());
        return;
    }
    let Some(times) = times else {
        panic!("timestamp queries are enabled but no pass sample landed");
    };
    assert_intervals(&times);
}

#[test]
fn profiler_without_the_feature_stays_none_and_pixels_match() {
    let Some(off) = HeadlessScene::new() else {
        return;
    };
    let Some(on) = HeadlessScene::new() else {
        return;
    };
    assert!(
        !on.device.features().contains(timestamp_features()),
        "the default device must not enable timestamp queries"
    );
    let mut off_plan = hybrid_plan();
    let mut on_plan = hybrid_plan();
    on_plan.enable_pass_profiler(&on.device, &on.queue);
    let off_pixels = render_once(&off, &mut off_plan);
    let on_pixels = render_once(&on, &mut on_plan);
    assert_eq!(off_pixels, on_pixels);
    assert!(collect_times(&on, &mut on_plan).is_none());
}
