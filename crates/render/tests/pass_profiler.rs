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
    "particles",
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
        plan.pump_pass_profiler();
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
    assert_eq!(times.reversed_pairs, 0);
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
    assert_eq!(plan.skipped_profile_frames(), 0);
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

/// `pump` before `submit` must not map the readback the encoder still copies into.
#[test]
fn pump_before_submit_leaves_the_encoder_submittable() {
    let Some(scene) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    if !scene.device.features().contains(timestamp_features()) {
        return;
    }
    let mut plan = hybrid_plan();
    plan.enable_pass_profiler(&scene.device, &scene.queue);
    let (texture, view) = common::target(&scene.device, "pass profiler early pump");
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pass profiler early pump"),
        });
    plan.render(
        context_of(&scene, &mut encoder, &view),
        &scene.renderer,
        &scene.mesh,
        1,
    );
    plan.pump_pass_profiler();
    assert!(plan.pass_gpu_times().is_none());
    scene.queue.submit(std::iter::once(encoder.finish()));
    let _ = scene.device.poll(wgpu::PollType::wait_indefinitely());
    plan.pump_pass_profiler();
    let Some(times) = plan.pass_gpu_times() else {
        panic!("submit then poll must land the sample pump could not see early");
    };
    assert_intervals(times);
    let _ = common::read_back(&scene.device, &scene.queue, &texture);
}

/// Two recordings share one encoder and one submit. Both frames draw the
/// same picture, so this does not prove a newer slot wins. That choice is
/// `keeps_sample`, covered by `wrapped_ring_keeps_the_newer_slot`.
#[test]
fn two_recordings_before_one_submit_stay_submittable() {
    let Some(scene) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    if !scene.device.features().contains(timestamp_features()) {
        return;
    }
    let mut plan = hybrid_plan();
    plan.enable_pass_profiler(&scene.device, &scene.queue);
    let (_texture, view) = common::target(&scene.device, "pass profiler double record");
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pass profiler double record"),
        });
    plan.render(
        context_of(&scene, &mut encoder, &view),
        &scene.renderer,
        &scene.mesh,
        1,
    );
    plan.render(
        context_of(&scene, &mut encoder, &view),
        &scene.renderer,
        &scene.mesh,
        1,
    );
    plan.pump_pass_profiler();
    assert!(plan.pass_gpu_times().is_none());
    scene.queue.submit(std::iter::once(encoder.finish()));
    let _ = scene.device.poll(wgpu::PollType::wait_indefinitely());
    plan.pump_pass_profiler();
    let Some(times) = plan.pass_gpu_times() else {
        panic!("one submit of two recorded frames must land a sample");
    };
    assert_intervals(times);
}

/// Dropping the encoder without submit must free the ring, not pin every slot.
#[test]
fn discarded_encoder_returns_its_slot() {
    let Some(scene) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    if !scene.device.features().contains(timestamp_features()) {
        return;
    }
    let mut plan = hybrid_plan();
    plan.enable_pass_profiler(&scene.device, &scene.queue);
    for _ in 0..READBACK_ATTEMPTS {
        let (_texture, view) = common::target(&scene.device, "pass profiler discarded");
        let mut encoder = scene
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("pass profiler discarded"),
            });
        plan.render(
            context_of(&scene, &mut encoder, &view),
            &scene.renderer,
            &scene.mesh,
            1,
        );
        drop(encoder);
    }
    plan.pump_pass_profiler();
    assert!(plan.pass_gpu_times().is_none());
    let Some(times) = collect_times(&scene, &mut plan) else {
        panic!("discarded frames must not exhaust the readback ring");
    };
    assert_intervals(&times);
}

#[test]
fn schedule_and_buffer_paths_report_pass_times() {
    let Some(scene) = HeadlessScene::with_features(timestamp_features()) else {
        return;
    };
    if !scene.device.features().contains(timestamp_features()) {
        return;
    }
    let mut scheduled = hybrid_plan();
    scheduled.enable_pass_profiler(&scene.device, &scene.queue);
    let (_texture, view) = common::target(&scene.device, "pass profiler schedule");
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pass profiler schedule"),
        });
    scheduled
        .render_schedule(
            context_of(&scene, &mut encoder, &view),
            &scene.renderer,
            &scene.mesh,
            1,
        )
        .expect("E1 projection: production plans are typed");
    scene.queue.submit(std::iter::once(encoder.finish()));
    let _ = scene.device.poll(wgpu::PollType::wait_indefinitely());
    scheduled.pump_pass_profiler();
    let Some(times) = scheduled.pass_gpu_times() else {
        panic!("E1 schedule path must land pass times");
    };
    assert_intervals(times);

    let mut buffered = hybrid_plan();
    buffered.enable_pass_profiler(&scene.device, &scene.queue);
    let (_texture, view) = common::target(&scene.device, "pass profiler buffers");
    let buffers = ornis_render::gpu_resources::FrameCommandBuffers::default();
    buffered
        .render_to_buffers(ornis_render::frame_exec::BufferRenderContext {
            device: &scene.device,
            queue: &scene.queue,
            target: &view,
            renderer: &scene.renderer,
            mesh: &scene.mesh,
            instance_count: 1,
            buffers: &buffers,
            customs: &[],
        })
        .expect("E2 projection: production plans are typed");
    buffers.flush(&scene.queue);
    let _ = scene.device.poll(wgpu::PollType::wait_indefinitely());
    buffered.pump_pass_profiler();
    let Some(times) = buffered.pass_gpu_times() else {
        panic!("E2 buffer path must land pass times");
    };
    assert_intervals(times);
}

fn context_of<'a>(
    scene: &'a HeadlessScene,
    encoder: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
) -> RenderContext<'a> {
    RenderContext {
        device: &scene.device,
        queue: &scene.queue,
        encoder,
        target: view,
    }
}
