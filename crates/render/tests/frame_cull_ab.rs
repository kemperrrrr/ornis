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
//! (`ROUNDS` × `Off`, `Linear`, `Bvh`, `Auto`) on one renderer, and the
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

use std::time::{Duration, Instant};

use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_core::{ComponentChanges, Entity};
use ornis_render::{
    FrameCullStats, FrameCulling, InstanceData, MaterialIdx, Mesh, OpenPBRMaterial, Renderer3D,
    create_sphere, read_bytes_back,
};

/// Render target size.
const FRAME_W: u32 = 640;
const FRAME_H: u32 = 360;
/// Mode blocks per scene, each mode once per round.
const ROUNDS: usize = 3;
/// Frames per mode block.
const BLOCK_FRAMES: usize = 10;
/// Leading frames of a block left out of the statistics.
const WARM_FRAMES: usize = 2;
/// Frames of the `bvh_audit` block: past the first audit round (upload
/// 240 checks the mirror, the following uploads one volume each).
const AUDIT_FRAMES: usize = 270;
/// Every `MOVER_STRIDE`-th instance moves per frame (1 %).
const MOVER_STRIDE: usize = 100;
/// Grid spacing (m) and instance radius (m).
const SPACING: f32 = 3.0;
const RADIUS: f32 = 0.5;
/// Camera eye and target: a corner of the grid seen from above.
const EYE: [f32; 3] = [-10.0, 15.0, -10.0];
const TARGET: [f32; 3] = [40.0, 0.0, 40.0];
/// Percentile reported next to the median.
const PERCENTILE: usize = 99;
/// The interleaved modes, in block order.
const MODES: [FrameCulling; 4] = [
    FrameCulling::Off,
    FrameCulling::Linear,
    FrameCulling::Bvh,
    FrameCulling::Auto,
];
/// Scene filter variable (`cpu`, `vertex`; unset runs both).
const SCENES_ENV: &str = "ORNIS_FRAME_AB_SCENES";
/// The empty compute kernel of a timestamp bracket.
const BRACKET_WGSL: &str = "@compute @workgroup_size(1) fn main() {}";
/// Timestamp slots per timed encoder: the begin and end of the leading
/// and of the trailing bracket.
const SLOTS_PER_ENCODER: u32 = 4;
/// Timed encoders per frame: g-buffer, shadows.
const TIMED_ENCODERS: u32 = 2;
/// Bytes of one resolved timestamp.
const STAMP_BYTES: u64 = std::mem::size_of::<u64>() as u64;

/// One A/B scene.
#[derive(Debug, Clone, Copy)]
struct SceneSpec {
    label: &'static str,
    count: usize,
    /// Sphere tessellation (segments, rings).
    tessellation: (u32, u32),
    /// Whether 1 % of the instances move every frame.
    moving: bool,
    /// Whether the spot and point lights cast shadows too.
    all_lights: bool,
    /// Camera far plane (m): bounds the visible share.
    far: f32,
}

const SCENES: [SceneSpec; 2] = [
    SceneSpec {
        label: "vertex",
        count: 1_000_000,
        tessellation: (24, 16),
        moving: false,
        all_lights: false,
        far: 200.0,
    },
    SceneSpec {
        label: "cpu",
        count: 100_000,
        tessellation: (8, 6),
        moving: true,
        all_lights: true,
        far: 120.0,
    },
];

/// Timings of one frame.
#[derive(Debug, Clone, Copy)]
struct Sample {
    cpu: Duration,
    gbuffer: Duration,
    shadows: Duration,
    /// GPU timestamps of the g-buffer and shadow passes, when measured.
    gpu: Option<(Duration, Duration)>,
}

/// GPU timestamp brackets around the renderer's passes of each timed
/// encoder: a one-thread compute dispatch before and after them, the GPU
/// time running from the end of the leading to the start of the trailing
/// bracket.
struct Stamps {
    pipeline: wgpu::ComputePipeline,
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    period_ns: f64,
}

impl Stamps {
    /// The brackets, or `None` without `wgpu::Features::TIMESTAMP_QUERY`.
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame ab bracket"),
            source: wgpu::ShaderSource::Wgsl(BRACKET_WGSL.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("frame ab bracket"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let count = SLOTS_PER_ENCODER * TIMED_ENCODERS;
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("frame ab timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame ab timestamp resolve"),
            size: u64::from(count) * STAMP_BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Some(Self {
            pipeline,
            queries,
            resolve,
            period_ns: f64::from(queue.get_timestamp_period()),
        })
    }

    /// One bracket writing the slots `first` and `first + 1`.
    fn bracket(&self, encoder: &mut wgpu::CommandEncoder, first: u32) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("frame ab bracket"),
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &self.queries,
                beginning_of_pass_write_index: Some(first),
                end_of_pass_write_index: Some(first + 1),
            }),
        });
        pass.set_pipeline(&self.pipeline);
        pass.dispatch_workgroups(1, 1, 1);
    }

    /// Runs `body` between the two brackets of timed encoder `index`.
    fn around(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        index: u32,
        body: impl FnOnce(&mut wgpu::CommandEncoder),
    ) {
        let first = index * SLOTS_PER_ENCODER;
        self.bracket(encoder, first);
        body(encoder);
        self.bracket(encoder, first + SLOTS_PER_ENCODER / 2);
    }

    /// Resolves every slot (record after the last timed encoder's passes).
    fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        let count = SLOTS_PER_ENCODER * TIMED_ENCODERS;
        encoder.resolve_query_set(&self.queries, 0..count, &self.resolve, 0);
    }

    /// GPU time of every timed encoder, `None` when a pair did not tick.
    fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<(Duration, Duration)> {
        let size = self.resolve.size();
        let bytes = read_bytes_back(device, queue, &self.resolve, size)?;
        let stamps: Vec<u64> = bytes
            .chunks_exact(STAMP_BYTES as usize)
            .map(|word| u64::from_le_bytes(word.try_into().expect("8-byte word")))
            .collect();
        let span = |index: usize| {
            let first = index * SLOTS_PER_ENCODER as usize;
            let (start, end) = (stamps[first + 1], stamps[first + 2]);
            let nanos = end.checked_sub(start).filter(|_| start > 0)? as f64 * self.period_ns;
            Some(Duration::from_nanos(nanos as u64))
        };
        Some((span(0)?, span(1)?))
    }
}

/// Samples and the latest report of one mode.
#[derive(Debug, Default)]
struct Series {
    samples: Vec<Sample>,
    stats: FrameCullStats,
}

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

fn instance_at(center: Vec3) -> InstanceData {
    let model = Mat4::from_scale_rotation_translation(Vec3::splat(RADIUS), Quat::IDENTITY, center);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// `count` instances on a square grid in the `y = 0` plane.
fn grid(count: usize) -> Vec<InstanceData> {
    let side = (count as f64).sqrt().ceil() as usize;
    (0..count)
        .map(|index| {
            let (x, z) = ((index % side) as f32, (index / side) as f32);
            instance_at(Vec3::new(x * SPACING, 0.0, z * SPACING))
        })
        .collect()
}

fn camera(far: f32) -> Mat4 {
    let eye = Vec3::from_array(EYE);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::from_array(TARGET), Vec3::Y);
    let aspect = FRAME_W as f32 / FRAME_H as f32;
    let proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), aspect, 0.1, far);
    proj * view
}

/// Shadowed directional key light, plus a shadowed spot and point light
/// inside the camera view when `all` holds.
fn lights(all: bool) -> Vec<LightDesc> {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    let mut lights = vec![LightDesc::Directional {
        direction: unit(Vec3::new(0.4, 0.85, 0.3)),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Enabled,
    }];
    if all {
        lights.push(LightDesc::Spot {
            position: Vec3::new(20.0, 12.0, 20.0),
            direction: unit(Vec3::new(0.2, -1.0, 0.1)),
            intensity: 60.0,
            color: [1.0, 0.9, 0.8],
            range: Meters::new(30.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(35.0),
            shadow: ShadowCast::Enabled,
        });
        lights.push(LightDesc::Point {
            position: Vec3::new(12.0, 4.0, 15.0),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Enabled,
        });
    }
    lights
}

fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: FRAME_W,
        height: FRAME_H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 1,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// Records `body` into `encoder`, between the brackets of timed encoder
/// `index` when `stamps` exist.
fn timed_passes(
    stamps: Option<&Stamps>,
    encoder: &mut wgpu::CommandEncoder,
    index: u32,
    body: impl FnOnce(&mut wgpu::CommandEncoder),
) {
    match stamps {
        Some(stamps) => stamps.around(encoder, index, body),
        None => body(encoder),
    }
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

/// `p50 / p99` of `times` in milliseconds.
fn percentiles(mut times: Vec<Duration>) -> (f64, f64) {
    times.sort_unstable();
    let rank = |percent: usize| times[(times.len() - 1) * percent / 100].as_secs_f64() * 1e3;
    (rank(50), rank(PERCENTILE))
}

/// `p50 p99` of one column in milliseconds.
fn column(samples: impl Iterator<Item = Duration>) -> String {
    let (p50, p99) = percentiles(samples.collect());
    format!("{p50:.3} {p99:.3}")
}

/// `p50 p99` of both GPU columns, or `unmeasured` when any frame lacks
/// its timestamps.
fn gpu_columns(samples: &[Sample]) -> String {
    let gpu: Option<Vec<(Duration, Duration)>> = samples.iter().map(|s| s.gpu).collect();
    match gpu {
        Some(gpu) if !gpu.is_empty() => format!(
            "gbuffer_gpu {} shadows_gpu {}",
            column(gpu.iter().map(|pair| pair.0)),
            column(gpu.iter().map(|pair| pair.1))
        ),
        _ => "gbuffer_gpu unmeasured shadows_gpu unmeasured".to_owned(),
    }
}

/// The `frame ab` line of one scene and mode.
fn report(scene: &str, mode: &str, series: &Series) -> String {
    let samples = &series.samples;
    let stats = series.stats;
    format!(
        "frame ab {scene} {mode}: cpu {} gbuffer {} shadows {} {} samples {} views {} listed {} \
         culled {} slots {} disengaged {:?}",
        column(samples.iter().map(|s| s.cpu)),
        column(samples.iter().map(|s| s.gbuffer)),
        column(samples.iter().map(|s| s.shadows)),
        gpu_columns(samples),
        samples.len(),
        stats.views,
        stats.listed,
        stats.culled,
        stats.slots,
        stats.disengaged,
    )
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
    for _ in 0..ROUNDS {
        for (mode, series) in MODES.into_iter().zip(&mut series) {
            bench.block(mode, BLOCK_FRAMES, series);
            assert_engaged(spec, mode, series.stats);
        }
    }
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
