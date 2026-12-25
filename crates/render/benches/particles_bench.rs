// qual:allow(srp, file_length=482) reason: "one criterion bench: device setup, one cell timer and the printed table"
// qual:allow(srp, max_independent_clusters=4) reason: "device setup, the emitter scene, the cell timer and the collider-cost timer are the four phases of one bench binary"
//! Particle record cost bench: N emitters × K particles, billboard/mesh,
//! sorted or not.
//!
//! The CPU column is the particle record path (spawn accounting plus command
//! encoding) under criterion; the GPU column is the particle pass's timestamp
//! interval, printed as "—" when the adapter lacks timestamp queries. One
//! markdown row per cell is printed after the criterion run.
//!
//! Run from the workspace root:
//!   cargo bench -p ornis-render --bench particles_bench -- --quick
//!
//! The scene is deterministic: fixed seeds, a fixed 1/60 s step and emitters
//! on a fixed grid, so two runs on one machine compare directly.

use std::cell::RefCell;
use std::time::Duration;
use std::time::Instant;

use criterion::{
    BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime,
};
use glam::Mat4;
use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_render::particles::EmitterInstance;
use ornis_render::particles::EmitterShape;
use ornis_render::particles::ParticleBlend;
use ornis_render::particles::ParticleCollider;
use ornis_render::particles::ParticleColliders;
use ornis_render::particles::ParticleEmitter;
use ornis_render::particles::ParticleForces;
use ornis_render::particles::ParticleStyle;
use ornis_render::renderer::DEFERRED_HDR_FORMAT;
use ornis_render::{Renderer3D, gpu_required};

/// Square target side, matching the renderer's surface stand-in.
const SIZE: u32 = 128;
/// Fixed frame step.
const DT: f32 = 1.0 / 60.0;
/// Emitter counts of the matrix.
const EMITTER_COUNTS: [u32; 2] = [1, 4];
/// Per-emitter particle caps of the matrix.
const PARTICLE_COUNTS: [u32; 2] = [256, 1024];
/// Frames averaged for the GPU column.
const GPU_FRAMES: u32 = 8;
/// Bytes of the two timestamp words (begin/end).
const TIMESTAMP_BYTES: u64 = 2 * std::mem::size_of::<u64>() as u64;
/// Camera eye.
const CAMERA: Vec3 = Vec3::new(0.0, 0.0, 3.0);
/// Vertical field of view, degrees.
const FOV_DEGREES: f32 = 60.0;
const NEAR: f32 = 0.1;
const FAR: f32 = 100.0;
/// Depth the particle pass reads: the far plane, so nothing is occluded.
const DEPTH_CLEAR: f32 = 1.0;
/// Bench mesh: a small sphere shared by the mesh-style cells.
const MESH_RADIUS: f32 = 0.05;
const MESH_SECTORS: u32 = 8;
const MESH_STACKS: u32 = 6;
/// Bytes of one timestamp word (begin or end).
const TIMESTAMP_WORD_BYTES: usize = std::mem::size_of::<u64>();
/// Nanoseconds per millisecond (timestamp ticks to the GPU column unit).
const NANOS_PER_MILLI: f64 = 1.0e6;
/// Milliseconds per second (recorded durations to the table unit).
const MILLIS_PER_SECOND: f64 = 1.0e3;
/// Criterion samples per cell.
const CRITERION_SAMPLES: usize = 10;
/// Criterion warm-up window.
const WARM_UP: Duration = Duration::from_millis(300);
/// Criterion measurement window.
const MEASUREMENT: Duration = Duration::from_secs(1);
/// Particles of the collider-cost cell.
const COLLIDER_PARTICLES: u32 = 1024;
/// Radius of one bench collider.
const COLLIDER_RADIUS: f32 = 0.25;
/// Half the spacing of the collider row (it is centred on the emitter).
const COLLIDER_HALF_SPACING: f32 = 0.5;
/// Restitution of the collider-cost cell.
const COLLIDER_RESTITUTION: f32 = 0.5;
/// Friction of the collider-cost cell.
const COLLIDER_FRICTION: f32 = 0.1;

/// One matrix cell: how many emitters, how many particles each, drawn how.
#[derive(Clone, Copy)]
struct Cell {
    emitters: u32,
    particles: u32,
    style: ParticleStyle,
    sorted: bool,
}

impl Cell {
    fn label(self) -> String {
        format!(
            "e{}_p{}_{}_{}",
            self.emitters,
            self.particles,
            match self.style {
                ParticleStyle::Billboard => "billboard",
                ParticleStyle::Mesh => "mesh",
            },
            if self.sorted { "sorted" } else { "unsorted" },
        )
    }
}

/// One measured row of the printed table.
struct Row {
    cell: Cell,
    /// Median of the criterion iterations, milliseconds.
    record_ms: f64,
    /// Mean particle-pass GPU time, milliseconds (`None` without timestamp
    /// queries).
    gpu_ms: Option<f64>,
}

/// Headless device, the renderer, the shared mesh and the pass targets.
struct Setup {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    mesh: ornis_render::Mesh,
    target: wgpu::TextureView,
    depth: wgpu::TextureView,
    /// Timestamp pair around the particle pass, when the device has the
    /// feature.
    queries: Option<wgpu::QuerySet>,
    /// Destination of the resolved timestamp words.
    resolve: Option<wgpu::Buffer>,
    /// Nanoseconds per timestamp tick.
    period_ns: f32,
}

fn texture_view(
    device: &wgpu::Device,
    label: &str,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: SIZE,
                height: SIZE,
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
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Clears the sampled depth to the far plane (a render pass is the only
/// clear path of a borrowed texture view).
fn clear_depth(device: &wgpu::Device, queue: &wgpu::Queue, depth: &wgpu::TextureView) {
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particles bench depth clear"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(DEPTH_CLEAR),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    queue.submit(std::iter::once(encoder.finish()));
}

/// The device and renderer, or `None` on a host with no wgpu adapter.
fn setup() -> Option<Setup> {
    let wanted = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    let (device, queue) = match ornis_render::gpu_test::device(wanted, false) {
        Ok(pair) => pair,
        Err(error) => {
            assert!(
                !gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu adapter: {error}"
            );
            eprintln!("SKIP particles_bench: no wgpu adapter ({error})");
            return None;
        }
    };
    let surface_config = wgpu::SurfaceConfiguration {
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
    let renderer = Renderer3D::new(&device, &surface_config, 1);
    let mesh = ornis_render::create_sphere(&device, MESH_RADIUS, MESH_SECTORS, MESH_STACKS);
    let target = texture_view(
        &device,
        "particles bench target",
        DEFERRED_HDR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let depth = texture_view(
        &device,
        "particles bench depth",
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    clear_depth(&device, &queue, &depth);

    let aspect = 1.0;
    let view = glam::camera::rh::view::look_at_mat4(CAMERA, Vec3::ZERO, Vec3::Y);
    let projection =
        glam::camera::rh::proj::directx::perspective(FOV_DEGREES.to_radians(), aspect, NEAR, FAR);
    let view_proj: Mat4 = projection * view;
    renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), CAMERA.to_array());

    let timestamps = device.features().contains(wanted);
    if !timestamps {
        let missing = wanted - device.features();
        eprintln!(
            "particles_bench: GPU timestamps unavailable (missing {missing:?}); the gpu column stays unmeasured"
        );
    }
    let (queries, resolve, period_ns) = timestamp_queries(&device, &queue, timestamps);

    Some(Setup {
        device,
        queue,
        renderer,
        mesh,
        target,
        depth,
        queries,
        resolve,
        period_ns,
    })
}

/// The timestamp query pair around the particle pass when `enabled`: the
/// query set, its resolve buffer and the nanoseconds per tick.
fn timestamp_queries(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    enabled: bool,
) -> (Option<wgpu::QuerySet>, Option<wgpu::Buffer>, f32) {
    if !enabled {
        return (None, None, 0.0);
    }
    let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("particles bench timestamps"),
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });
    let resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particles bench timestamp resolve"),
        size: TIMESTAMP_BYTES,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    (Some(queries), Some(resolve), queue.get_timestamp_period())
}

/// `count` emitters on a square grid, each capped at `particles`, drawn in
/// `style`; `sorted` switches the blend mode that turns the frame sort on.
fn cell_emitters(cell: Cell) -> Vec<EmitterInstance> {
    let side = (cell.emitters as f32).sqrt().ceil() as u32;
    (0..cell.emitters)
        .map(|index| {
            let x = index % side;
            let y = index / side;
            let position = Vec3::new(
                (x as f32 - (side as f32 - 1.0) * 0.5) * 1.2,
                (y as f32 - (side as f32 - 1.0) * 0.5) * 1.2,
                0.0,
            );
            let emitter = ParticleEmitter {
                shape: EmitterShape::Sphere,
                shape_extent: Vec3::splat(0.2),
                spawn_rate: cell.particles as f32 * 60.0,
                lifetime: [10.0, 10.0],
                speed: [0.2, 0.8],
                direction: Vec3::Y,
                spread_degrees: 180.0,
                size: [0.05, 0.05],
                color_start: Vec4::new(0.4, 0.4, 0.4, 0.4),
                color_end: Vec4::new(0.2, 0.2, 0.2, 0.0),
                blend: if cell.sorted {
                    ParticleBlend::Alpha
                } else {
                    ParticleBlend::Additive
                },
                style: cell.style,
                seed: index.wrapping_mul(0x9E37_79B9).wrapping_add(7),
                max_particles: cell.particles,
                ..Default::default()
            };
            EmitterInstance::placed(Entity::new(index), emitter, position, Quat::IDENTITY)
        })
        .collect()
}

/// Frame forces of every cell: no gravity so the particles stay in view.
fn forces() -> ParticleForces {
    ParticleForces {
        gravity: Vec3::ZERO,
        ..Default::default()
    }
}

impl Setup {
    /// Records one particle frame (spawn accounting plus encoding).
    fn record(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        emitters: &[EmitterInstance],
        forces: ParticleForces,
        colliders: &ParticleColliders,
    ) {
        self.renderer.set_frame_time(DT);
        self.renderer.set_particles(emitters, forces);
        self.renderer.set_particle_colliders(colliders);
        self.renderer.record_particles_for_bench(
            &self.device,
            &self.queue,
            encoder,
            &self.depth,
            &self.target,
            &self.mesh,
        );
    }

    /// Mean particle-pass GPU time over [`GPU_FRAMES`] submitted frames, or
    /// `None` when the device has no timestamp queries.
    fn gpu_ms(
        &self,
        emitters: &[EmitterInstance],
        forces: ParticleForces,
        colliders: &ParticleColliders,
    ) -> Option<f64> {
        let queries = self.queries.as_ref()?;
        let resolve = self.resolve.as_ref()?;
        let mut total = 0.0f64;
        for _ in 0..GPU_FRAMES {
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
            encoder.write_timestamp(queries, 0);
            self.record(&mut encoder, emitters, forces, colliders);
            encoder.write_timestamp(queries, 1);
            encoder.resolve_query_set(queries, 0..2, resolve, 0);
            self.queue.submit(std::iter::once(encoder.finish()));
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
            let words =
                ornis_render::read_bytes_back(&self.device, &self.queue, resolve, TIMESTAMP_BYTES)?;
            let begin = u64::from_le_bytes(words.get(0..TIMESTAMP_WORD_BYTES)?.try_into().ok()?);
            let end = u64::from_le_bytes(
                words
                    .get(TIMESTAMP_WORD_BYTES..2 * TIMESTAMP_WORD_BYTES)?
                    .try_into()
                    .ok()?,
            );
            total += end.saturating_sub(begin) as f64 * f64::from(self.period_ns) / NANOS_PER_MILLI;
        }
        Some(total / f64::from(GPU_FRAMES))
    }
}

/// Median of `samples` (sorted copy; `0` when empty).
fn median(samples: &mut [f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

/// Times one cell: the criterion record loop plus the GPU column.
fn bench_cell(
    group: &mut BenchmarkGroup<'_, WallTime>,
    setup: &Setup,
    forces: ParticleForces,
    cell: Cell,
) -> Row {
    let instances = cell_emitters(cell);
    let colliders = ParticleColliders::new();
    let samples = RefCell::new(Vec::new());
    group.bench_function(cell.label(), |b| {
        b.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let mut encoder = setup
                    .device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                let start = Instant::now();
                setup.record(&mut encoder, &instances, forces, &colliders);
                let elapsed = start.elapsed();
                std::hint::black_box(encoder.finish());
                total += elapsed;
                samples
                    .borrow_mut()
                    .push(elapsed.as_secs_f64() * MILLIS_PER_SECOND);
            }
            total
        })
    });
    Row {
        cell,
        record_ms: median(&mut samples.borrow_mut()),
        gpu_ms: setup.gpu_ms(&instances, forces, &colliders),
    }
}

/// Cost of the analytic collider path: the same emitter at the empty set and
/// at the full budget, so the per-frame upload and the per-particle tests show
/// up as one delta.
#[allow(dead_code)]
fn bench_collider_cost(c: &mut Criterion) {
    let Some(setup) = setup() else {
        return;
    };
    let forces = ParticleForces {
        gravity: Vec3::ZERO,
        collision: ornis_render::particles::ParticleCollision::Bounce {
            restitution: COLLIDER_RESTITUTION,
            friction: COLLIDER_FRICTION,
        },
        ..Default::default()
    };
    let cell = Cell {
        emitters: 1,
        particles: COLLIDER_PARTICLES,
        style: ParticleStyle::Billboard,
        sorted: false,
    };
    let instances = cell_emitters(cell);
    let empty = ParticleColliders::new();
    let mut full = ParticleColliders::new();
    for index in 0..ParticleColliders::capacity() {
        let x = index as f32 - ParticleColliders::capacity() as f32 * COLLIDER_HALF_SPACING;
        full.push(ParticleCollider::sphere(
            Vec3::new(x, 0.0, 0.0),
            COLLIDER_RADIUS,
        ));
    }
    let mut group = c.benchmark_group("particle_colliders");
    group.sample_size(CRITERION_SAMPLES);
    group.warm_up_time(WARM_UP);
    group.measurement_time(MEASUREMENT);
    let mut rows = Vec::new();
    for (label, colliders) in [("none", &empty), ("budget", &full)] {
        let samples = RefCell::new(Vec::new());
        group.bench_function(label, |b| {
            b.iter_custom(|iters| {
                let mut total = Duration::ZERO;
                for _ in 0..iters {
                    let mut encoder = setup
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                    let start = Instant::now();
                    setup.record(&mut encoder, &instances, forces, colliders);
                    let elapsed = start.elapsed();
                    std::hint::black_box(encoder.finish());
                    total += elapsed;
                    samples
                        .borrow_mut()
                        .push(elapsed.as_secs_f64() * MILLIS_PER_SECOND);
                }
                total
            })
        });
        rows.push((
            label,
            median(&mut samples.borrow_mut()),
            setup.gpu_ms(&instances, forces, colliders),
        ));
    }
    group.finish();
    println!();
    println!(
        "collider cost (one emitter, {} particles, budget {})",
        cell.particles,
        ParticleColliders::capacity()
    );
    println!("| colliders | record ms | gpu ms |");
    println!("|---|---:|---:|");
    for (label, record_ms, gpu_ms) in rows {
        println!(
            "| {label} | {record_ms:.3} | {} |",
            gpu_ms.map_or_else(|| "—".to_string(), |ms| format!("{ms:.3}")),
        );
    }
}

// The test-helper marker is deliberately not used: criterion_group! calls it
// through the generated main, which the call graph cannot see, so the marker
// would be the "uncalled" variant it does not silence.
#[allow(dead_code)]
fn bench_particles(c: &mut Criterion) {
    let Some(setup) = setup() else {
        return;
    };
    let forces = forces();
    let mut rows = Vec::new();
    let mut group = c.benchmark_group("particles");
    group.sample_size(CRITERION_SAMPLES);
    group.warm_up_time(WARM_UP);
    group.measurement_time(MEASUREMENT);
    for emitters in EMITTER_COUNTS {
        for particles in PARTICLE_COUNTS {
            for style in [ParticleStyle::Billboard, ParticleStyle::Mesh] {
                for sorted in [false, true] {
                    rows.push(bench_cell(
                        &mut group,
                        &setup,
                        forces,
                        Cell {
                            emitters,
                            particles,
                            style,
                            sorted,
                        },
                    ));
                }
            }
        }
    }
    group.finish();

    println!();
    println!(
        "particle cost (record: median of criterion iterations; gpu: particle pass, mean of {GPU_FRAMES} frames)"
    );
    println!("| emitters | particles | style | sort | record ms | gpu ms |");
    println!("|---:|---:|---|---|---:|---:|");
    for row in &rows {
        println!(
            "| {} | {} | {:?} | {} | {:.3} | {} |",
            row.cell.emitters,
            row.cell.particles,
            row.cell.style,
            if row.cell.sorted { "on" } else { "off" },
            row.record_ms,
            row.gpu_ms
                .map_or_else(|| "—".to_string(), |ms| format!("{ms:.3}")),
        );
    }
}

criterion_group!(benches, bench_particles, bench_collider_cost);
criterion_main!(benches);
