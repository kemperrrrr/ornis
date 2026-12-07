//! #337 review F-02: frame A/B of the CPU frame-culling modes through the
//! renderer itself, on the scenes the review asked for.
//!
//! - `vertex`: 1M static unit spheres (24×16 segments) on a grid, the
//!   camera sees well under 5 % of them, one shadowed directional light.
//!   The GPU vertex work of the off-screen instances dominates `Off`.
//! - `cpu`: 100k low-poly spheres, 1 % of them move every frame through
//!   the ECS change feed, shadowed directional, spot, and point lights
//!   (nine culled views per frame: camera, two layers, six cube faces).
//!
//! Every frame runs the production upload (`upload_instances_with_changes`
//! through the `profile_upload_changed` hook: changed-only record build,
//! full write, frame-cull mirror sync), the camera upload, and the
//! g-buffer and shadow encodes. `cpu` times exactly that CPU part. The two
//! encoders are then submitted one at a time: `gbuffer` / `shadows` run
//! from submit to device idle (wall clock, every platform), and with
//! `wgpu::Features::TIMESTAMP_QUERY` `gbuffer_gpu` / `shadows_gpu` are the
//! GPU timestamps between a one-thread compute bracket before and after
//! the renderer's passes in the same encoder. Lighting and composite do
//! not depend on culling and stay out. The modes run in interleaved blocks
//! (`ROUNDS` × `Off`, `Linear`, `Auto`, `Bvh`; `Auto` before `Linear` in
//! odd rounds) on one renderer, and the
//! first `WARM_FRAMES` of each block (the dense re-mirror after the mode
//! switch, the BVH bulk build) are left out. On the `cpu` scene one extra
//! `bvh_audit` block runs the BVH past its first periodic audit round, so
//! its p99 carries the audit.
//!
//! Output: one `frame ab` line per scene and mode (milliseconds), which
//! `.github/scripts/frame-cull-ab-check.py` turns into the run summary and
//! the in-run ratio gate (`Auto` against `Linear` CPU time). On a CPU
//! adapter (lavapipe) the GPU columns measure the software rasterizer.
//!
//! ```text
//! cargo test --release -p ornis-render --features test-util --test frame_cull_ab \
//!     -- --include-ignored --nocapture --test-threads=1
//! ```
//!
//! `ORNIS_FRAME_AB_SCENES=cpu` (or `vertex`) runs one scene only.

#![cfg(feature = "test-util")]

#[path = "frame_cull_ab/report.rs"]
mod report;
#[path = "frame_cull_ab/scene.rs"]
mod scene;
#[path = "frame_cull_ab/stamps.rs"]
mod stamps;

use std::time::{Duration, Instant};

use glam::{Mat4, Vec3};
use ornis_core::{ComponentChanges, Entity};
use ornis_render::{
    FrameCullStats, FrameCulling, InstanceData, Mesh, OpenPBRMaterial, Renderer3D, create_sphere,
};
use report::{Sample, Series, report};
use scene::{EYE, RADIUS, SCENES, SPACING, SceneSpec, camera, grid, lights, surface_config};
use stamps::{Stamps, timed_passes};

/// Mode blocks per scene, each mode once per round.
const ROUNDS: usize = 6;
/// Frames per mode block.
const BLOCK_FRAMES: usize = 10;
/// Leading frames of a block left out of the statistics.
const WARM_FRAMES: usize = 2;
/// Frames of the `bvh_audit` block: past the first audit round (upload
/// 240 checks the mirror, the following uploads one volume each).
const AUDIT_FRAMES: usize = 270;
/// Every `MOVER_STRIDE`-th instance moves per frame (1 %).
const MOVER_STRIDE: usize = 100;
/// The interleaved modes, in block order of the even rounds; the odd
/// rounds swap `Linear` and `Auto`, so the gated pair runs back to back
/// and neither always runs first.
const MODES: [FrameCulling; 4] = [
    FrameCulling::Off,
    FrameCulling::Linear,
    FrameCulling::Auto,
    FrameCulling::Bvh,
];
/// Scene filter variable (`cpu`, `vertex`; unset runs both).
const SCENES_ENV: &str = "ORNIS_FRAME_AB_SCENES";
/// GPU objects and scene state of one A/B run.
struct Bench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    mesh: Mesh,
    instances: Vec<InstanceData>,
    entities: Vec<Entity>,
    spec: SceneSpec,
    view_proj: Mat4,
    step: usize,
    stamps: Option<Stamps>,
}

/// Wall time from submitting `encoder` to an idle device.
fn submit_and_wait(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: wgpu::CommandEncoder,
) -> Duration {
    let clock = Instant::now();
    queue.submit([encoder.finish()]);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    clock.elapsed()
}

impl Bench {
    /// The scene of `spec` on a fresh renderer, lights and camera uploaded.
    fn new(device: wgpu::Device, queue: wgpu::Queue, spec: SceneSpec) -> Self {
        let renderer = Renderer3D::new(&device, &surface_config(), 1);
        let mut gray = OpenPBRMaterial::dielectric();
        gray.base.color_rgb([0.8, 0.8, 0.8]);
        renderer.upload_materials(&device, &queue, &[gray]);
        let view_proj = camera(spec.far);
        renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), EYE);
        renderer.set_lights(&queue, [0.05, 0.05, 0.08], &lights(spec.all_lights));
        let (segments, rings) = spec.tessellation;
        Self {
            mesh: create_sphere(&device, 1.0, segments, rings),
            instances: grid(spec.count),
            entities: (0..spec.count as u32).map(Entity::new).collect(),
            stamps: Stamps::new(&device, &queue),
            device,
            queue,
            renderer,
            spec,
            view_proj,
            step: 0,
        }
    }

    /// Moves this frame's 1 % (a rotating stride, drifting in place) and
    /// returns the change feed of the frame.
    fn motion(&mut self) -> ComponentChanges {
        let first = self.step == 0;
        let offset = self.step % MOVER_STRIDE;
        let drift = if self.step.is_multiple_of(2) {
            0.25
        } else {
            -0.25
        };
        self.step += 1;
        let mut ids = Vec::new();
        if self.spec.moving {
            for index in (offset..self.instances.len()).step_by(MOVER_STRIDE) {
                let model = &mut self.instances[index].model_matrix;
                *model = Mat4::from_translation(Vec3::new(drift, 0.0, 0.0)) * *model;
                ids.push(self.entities[index]);
            }
        }
        ComponentChanges {
            ids,
            exhaustive: first,
        }
    }

    /// One frame: upload, camera, both encodes (timed together), then the
    /// g-buffer and shadow submissions (timed apart), then the timestamps.
    fn frame(&mut self) -> Sample {
        let changes = self.motion();
        let count = self.instances.len() as u32;
        let (device, queue, renderer) = (&self.device, &self.queue, &self.renderer);
        let stamps = self.stamps.as_ref();
        let clock = Instant::now();
        let frame = (self.instances.as_slice(), self.entities.as_slice());
        renderer.profile_upload_changed(device, queue, frame, &changes);
        renderer.set_camera(queue, &self.view_proj.to_cols_array_2d(), EYE);
        let mut gbuffer = device.create_command_encoder(&Default::default());
        let targets = renderer.profile_gbuffer_targets();
        timed_passes(stamps, &mut gbuffer, 0, |encoder| {
            renderer.render_gbuffer(device, encoder, &targets, &self.mesh, count);
        });
        let mut shadows = device.create_command_encoder(&Default::default());
        timed_passes(stamps, &mut shadows, 1, |encoder| {
            renderer.render_shadows(device, encoder, &self.mesh, count);
        });
        let cpu = clock.elapsed();
        if let Some(stamps) = stamps {
            stamps.resolve(&mut shadows);
        }
        let gbuffer = submit_and_wait(device, queue, gbuffer);
        let shadows = submit_and_wait(device, queue, shadows);
        Sample {
            cpu,
            gbuffer,
            shadows,
            gpu: stamps.and_then(|stamps| stamps.read(device, queue)),
        }
    }

    /// Whether the device writes GPU timestamps, and their period.
    fn timestamp_note(&self) -> String {
        let feature = wgpu::Features::TIMESTAMP_QUERY;
        let period = self.queue.get_timestamp_period();
        let adapter = self.device.features().contains(feature);
        format!("TIMESTAMP_QUERY {adapter}, period {period} ns")
    }

    /// A block of `frames` frames under `mode`, the warm-up left out.
    fn block(&mut self, mode: FrameCulling, frames: usize, series: &mut Series) {
        self.renderer.set_frame_culling(mode);
        for index in 0..frames {
            let sample = self.frame();
            if index >= WARM_FRAMES {
                series.samples.push(sample);
            }
        }
        series.stats = self.renderer.frame_cull_stats();
    }
}

/// Panics unless `mode` culled with nothing disengaged (`Off`: never
/// culled), so a silently unculled mode cannot pass for a measurement.
fn assert_engaged(spec: SceneSpec, mode: FrameCulling, stats: FrameCullStats) {
    if mode == FrameCulling::Off {
        assert_eq!(
            stats,
            FrameCullStats::default(),
            "{}: off culls nothing",
            spec.label
        );
        return;
    }
    assert_eq!(stats.disengaged, None, "{} {mode:?}: {stats:?}", spec.label);
    assert!(
        stats.culled > 0 && stats.views >= 2,
        "{} {mode:?}: {stats:?}",
        spec.label
    );
    assert_eq!(
        stats.bvh,
        mode == FrameCulling::Bvh,
        "{} {mode:?}",
        spec.label
    );
}

/// Runs every mode of `spec` and prints one line per mode.
fn run_scene(device: wgpu::Device, queue: wgpu::Queue, spec: SceneSpec) {
    let mut bench = Bench::new(device, queue, spec);
    let mut series: [Series; 4] = Default::default();
    for round in 0..ROUNDS {
        let mut order = [0, 1, 2, 3];
        if round % 2 == 1 {
            order.swap(1, 2);
        }
        for index in order {
            let mode = MODES[index];
            bench.block(mode, BLOCK_FRAMES, &mut series[index]);
            assert_engaged(spec, mode, series[index].stats);
        }
    }
    println!(
        "frame ab {} timestamps: {}",
        spec.label,
        bench.timestamp_note()
    );
    for (mode, series) in MODES.iter().zip(&series) {
        let name = format!("{mode:?}").to_ascii_lowercase();
        println!("{}", report(spec.label, &name, series));
    }
    if spec.moving {
        let mut audit = Series::default();
        bench.block(FrameCulling::Bvh, AUDIT_FRAMES, &mut audit);
        assert_engaged(spec, FrameCulling::Bvh, audit.stats);
        println!("{}", report(spec.label, "bvh_audit", &audit));
    }
}

#[test]
#[ignore = "frame A/B on a GPU; run with --release --features test-util --ignored --nocapture"]
fn frame_ab_reports_every_culling_mode() {
    let filter = std::env::var(SCENES_ENV).unwrap_or_default();
    for spec in SCENES {
        if !filter.is_empty() && !filter.split(',').any(|name| name == spec.label) {
            println!("frame ab {}: skipped by {SCENES_ENV}={filter}", spec.label);
            continue;
        }
        let Some((device, queue)) = ornis_render::try_profile_headless_device() else {
            println!("SKIP frame ab: no wgpu adapter");
            return;
        };
        let record_bytes = std::mem::size_of::<ornis_render::PerObjectGpu>() as u64;
        let needed = spec.count.next_power_of_two() as u64 * record_bytes;
        let limit = device.limits().max_storage_buffer_binding_size;
        if needed > limit {
            println!(
                "frame ab {}: skipped, {needed} B records > binding limit {limit} B",
                spec.label
            );
            continue;
        }
        run_scene(device, queue, spec);
    }
}

#[test]
fn grid_and_camera_keep_the_scene_premises() {
    let instances = grid(40_000);
    let edge = 199.0 * SPACING;
    let last = instances[39_999].model_matrix.w_axis;
    assert_eq!((last.x, last.z), (edge, edge));
    for spec in SCENES {
        let frustum = ornis_render::camera::Frustum::from_view_proj(&camera(spec.far));
        let visible: Vec<Vec3> = instances
            .iter()
            .map(|instance| instance.model_matrix.w_axis.truncate())
            .filter(|&center| frustum.sphere_visible(center, RADIUS))
            .collect();
        assert!(
            !visible.is_empty(),
            "{}: the camera sees the grid",
            spec.label
        );
        // The footprint stays inside this grid, so every larger grid shows
        // the same instances: under 5 % of the scene.
        let inside = visible
            .iter()
            .all(|center| center.x < edge && center.z < edge);
        assert!(
            inside,
            "{}: the footprint reaches the grid edge",
            spec.label
        );
        let share = visible.len() * 100;
        assert!(
            share < spec.count * 5,
            "{}: {} visible",
            spec.label,
            visible.len()
        );
    }
    assert_eq!(lights(true).len(), 3);
    assert_eq!(lights(false).len(), 1);
}
