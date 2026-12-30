// qual:allow(srp, file_length=329) reason: "one bench binary: device setup, the isolated simulate recording, the timestamp readback and the printed table"
//! Isolated cost of the particle simulate dispatch: curl-noise turbulence
//! against no field.
//!
//! Each measured submit records many simulation steps (counter clear plus
//! the simulate dispatch) and nothing else, so spawn, sort and draw do not
//! hide the step cost. Where the adapter has timestamp queries the GPU time
//! of the whole batch is read back and divided by the step count; where it
//! has none the bench says so and reports only the wall-clock time of the
//! submit, waited to completion. Rounds alternate between variants.
//!
//! The sine turbulence of the versions before #614 is gone, so there is no
//! sine variant to compare against.
//!
//! Run from the workspace root:
//!   cargo bench -p ornis-render-particles --features test-util --bench curl_simulate_bench

use std::time::Instant;

use glam::Mat4;
use glam::Quat;
use glam::Vec3;
use ornis_core::Entity;
use ornis_render_particles::EmitterInstance;
use ornis_render_particles::ParticleEmitter;
use ornis_render_particles::ParticleField;
use ornis_render_particles::ParticleSettings;
use ornis_render_particles::ParticleState;
use ornis_render_particles::gpu::ParticleCamera;
use ornis_render_particles::gpu::ParticleLayer;

/// Square side of the bench targets.
const SIZE: u32 = 64;
/// Frame step.
const DT: f32 = 1.0 / 60.0;
/// Frames recorded before measuring, so the list is full.
const WARMUP_FRAMES: u32 = 90;
/// Simulation steps in one measured submit.
const STEPS: u32 = 64;
/// Measured rounds per variant.
const ROUNDS: usize = 15;
/// Particle counts (list capacities).
const COUNTS: [u32; 2] = [10_000, 100_000];
/// Bytes of the two timestamp words.
const TIMESTAMP_BYTES: u64 = 16;
/// Nanoseconds per millisecond.
const NANOS_PER_MILLI: f64 = 1.0e6;
/// Milliseconds per second.
const MILLIS_PER_SECOND: f64 = 1.0e3;
/// Bytes of one timestamp word.
const TIMESTAMP_WORD_BYTES: usize = std::mem::size_of::<u64>();
/// Vertical field of view, degrees.
const FOV_DEGREES: f32 = 60.0;
/// Near and far planes of the bench camera.
const NEAR: f32 = 0.1;
const FAR: f32 = 100.0;
/// Camera distance from the origin.
const CAMERA_DISTANCE: f32 = 3.0;
/// Spawn rate that fills a list of `count` particles within a second.
const FILL_RATE_PER_SECOND: f32 = 60.0;
/// Lifetime long enough that no particle dies during the bench.
const LIFETIME: f32 = 100.0;
/// Speed range of the bench emitter.
const SPEED: [f32; 2] = [0.2, 0.8];
/// Billboard size of the bench emitter.
const SPRITE_SIZE: f32 = 0.05;
/// Seed of the bench emitter.
const SEED: u32 = 7;
/// Field strength and frequency of the curl variants.
const FIELD_STRENGTH: f32 = 2.0;
const FIELD_FREQUENCY: f32 = 1.0;
/// Evolution rate of the evolving curl variant.
const EVOLUTION: f32 = 0.75;
/// Single depth sample of the bench targets.
const SAMPLE_COUNT: u32 = 1;

/// One field variant.
#[derive(Clone, Copy)]
struct Variant {
    label: &'static str,
    field: ParticleField,
}

fn variants() -> Vec<Variant> {
    let curl = |octaves: u32, evolution: f32| ParticleField::Turbulence {
        center: Vec3::ZERO,
        strength: FIELD_STRENGTH,
        frequency: FIELD_FREQUENCY,
        octaves,
        evolution,
    };
    vec![
        Variant {
            label: "none",
            field: ParticleField::None,
        },
        Variant {
            label: "curl octaves 1",
            field: curl(1, 0.0),
        },
        Variant {
            label: "curl octaves 3",
            field: curl(3, 0.0),
        },
        Variant {
            label: "curl octaves 3 evolution 0.75",
            field: curl(3, EVOLUTION),
        },
    ]
}

fn texture(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("curl simulate bench target"),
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

/// One sample: GPU milliseconds per step when timestamps exist, and wall
/// milliseconds per step of the submitted batch.
struct Sample {
    gpu_ms: Option<f64>,
    wall_ms: f64,
}

struct Bench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::TextureView,
    depth: wgpu::TextureView,
    camera: ParticleCamera,
    queries: Option<wgpu::QuerySet>,
    resolve: Option<wgpu::Buffer>,
    period_ns: f32,
}

impl Bench {
    fn frame(
        &self,
        state: &mut ParticleState,
        placed: &EmitterInstance,
        settings: ParticleSettings,
    ) {
        state.update(std::slice::from_ref(placed), settings);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        state.record(
            &self.device,
            &self.queue,
            &mut encoder,
            &self.camera,
            &self.depth,
            &self.target,
            SAMPLE_COUNT,
            ParticleLayer::Deferred,
            None,
        );
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    fn sample(&self, state: &ParticleState) -> Sample {
        let timestamps = self.queries.as_ref().map(|queries| (queries, 0, 1));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let start = Instant::now();
        let recorded =
            state.record_simulate_steps(&self.device, &mut encoder, &self.depth, STEPS, timestamps);
        if !recorded {
            eprintln!("curl_simulate_bench: no recorded generation to measure");
            return Sample {
                gpu_ms: None,
                wall_ms: 0.0,
            };
        }
        if let (Some(resolve), Some(queries)) = (self.resolve.as_ref(), self.queries.as_ref()) {
            encoder.resolve_query_set(queries, 0..2, resolve, 0);
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let wall_ms = start.elapsed().as_secs_f64() * MILLIS_PER_SECOND / f64::from(STEPS);
        let gpu_ms = self.resolve.as_ref().and_then(|resolve| {
            let bytes = read_back(&self.device, &self.queue, resolve)?;
            let begin = u64::from_le_bytes(bytes.get(0..TIMESTAMP_WORD_BYTES)?.try_into().ok()?);
            let end = u64::from_le_bytes(
                bytes
                    .get(TIMESTAMP_WORD_BYTES..TIMESTAMP_BYTES as usize)?
                    .try_into()
                    .ok()?,
            );
            Some(
                end.saturating_sub(begin) as f64 * f64::from(self.period_ns)
                    / NANOS_PER_MILLI
                    / f64::from(STEPS),
            )
        });
        Sample { gpu_ms, wall_ms }
    }
}

fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, src: &wgpu::Buffer) -> Option<Vec<u8>> {
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("curl simulate bench readback"),
        size: TIMESTAMP_BYTES,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_buffer_to_buffer(src, 0, &staging, 0, TIMESTAMP_BYTES);
    queue.submit(std::iter::once(encoder.finish()));
    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
    rx.recv().ok()?.ok()?;
    let data = slice.get_mapped_range().ok()?.to_vec();
    staging.unmap();
    Some(data)
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn setup() -> Option<Bench> {
    let wanted = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
    let timestamps_device = ornis_render_core::gpu_test::device(wanted, false);
    let (device, queue, timestamps) = match timestamps_device {
        Ok((device, queue)) => (device, queue, true),
        Err(_) => {
            let (device, queue) =
                ornis_render_core::gpu_test::device(wgpu::Features::empty(), false)
                    .map_err(|error| eprintln!("curl_simulate_bench: no wgpu device ({error})"))
                    .ok()?;
            (device, queue, false)
        }
    };
    let target = texture(
        &device,
        ornis_render_core::DEFERRED_HDR_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let depth = texture(
        &device,
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let projection =
        glam::camera::rh::proj::directx::perspective(FOV_DEGREES.to_radians(), 1.0, NEAR, FAR);
    let view = glam::camera::rh::view::look_at_mat4(
        Vec3::new(0.0, 0.0, CAMERA_DISTANCE),
        Vec3::ZERO,
        Vec3::Y,
    );
    let view_proj: Mat4 = projection * view;
    let camera = ParticleCamera::from_matrices(
        view_proj.to_cols_array_2d(),
        view_proj.inverse().to_cols_array_2d(),
        [0.0, 0.0, CAMERA_DISTANCE, 1.0],
    );
    let (queries, resolve, period_ns) = if timestamps && device.features().contains(wanted) {
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("curl simulate bench timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("curl simulate bench resolve"),
            size: TIMESTAMP_BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        (Some(queries), Some(resolve), queue.get_timestamp_period())
    } else {
        println!(
            "curl_simulate_bench: GPU timestamps unavailable on this adapter; the gpu column stays unmeasured"
        );
        (None, None, 0.0)
    };
    Some(Bench {
        device,
        queue,
        target,
        depth,
        camera,
        queries,
        resolve,
        period_ns,
    })
}

fn main() {
    let Some(bench) = setup() else {
        return;
    };
    println!(
        "| particles | variant | gpu ms/step (median of {ROUNDS}) | wall ms/step (median of {ROUNDS}) |"
    );
    println!("|---:|---|---:|---:|");
    for count in COUNTS {
        let variants = variants();
        let placed: Vec<EmitterInstance> = variants
            .iter()
            .map(|_| {
                let emitter = ParticleEmitter {
                    spawn_rate: count as f32 * FILL_RATE_PER_SECOND,
                    lifetime: [LIFETIME, LIFETIME],
                    speed: SPEED,
                    size: [SPRITE_SIZE, SPRITE_SIZE],
                    max_particles: count,
                    seed: SEED,
                    ..Default::default()
                };
                EmitterInstance::placed(Entity::new(1), emitter, Vec3::ZERO, Quat::IDENTITY)
            })
            .collect();
        let mut states: Vec<ParticleState> =
            variants.iter().map(|_| ParticleState::default()).collect();
        for (index, variant) in variants.iter().enumerate() {
            let settings = ParticleSettings {
                dt: DT,
                gravity: Vec3::ZERO,
                field: variant.field,
                ..Default::default()
            };
            for _ in 0..WARMUP_FRAMES {
                bench.frame(&mut states[index], &placed[index], settings);
            }
            bench.sample(&states[index]);
        }
        let mut gpu: Vec<Vec<f64>> = variants.iter().map(|_| Vec::new()).collect();
        let mut wall: Vec<Vec<f64>> = variants.iter().map(|_| Vec::new()).collect();
        for round in 0..ROUNDS {
            for offset in 0..variants.len() {
                let index = (offset + round) % variants.len();
                let sample = bench.sample(&states[index]);
                if let Some(ms) = sample.gpu_ms {
                    gpu[index].push(ms);
                }
                wall[index].push(sample.wall_ms);
            }
        }
        for (index, variant) in variants.iter().enumerate() {
            let gpu_text = if gpu[index].is_empty() {
                "unavailable".to_string()
            } else {
                format!("{:.4}", median(&mut gpu[index]))
            };
            println!(
                "| {count} | {} | {gpu_text} | {:.4} |",
                variant.label,
                median(&mut wall[index])
            );
        }
    }
}
