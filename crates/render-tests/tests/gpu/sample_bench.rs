//! Optional end-to-end sample frame bench (`ORNIS_SAMPLE_BENCH=1`).
//!
//! CPU frames run sample, skinning and extraction. GPU frames run sample,
//! extraction, the sample dispatch, one locals copy and the IK crowd.
//! Crowd roots have no `IkStack`, so CPU IK is a no-op and the GPU solve is FK.
//!
//! GPU frames are submitted without waiting, like the renderer: the frame
//! work is the host staging plus one submit, and the GPU pass time comes from
//! timestamp queries resolved and read back once after the timed loop.

use super::common;
use super::sample_chain::crowd;
use super::sample_parity::sample_cpu;
use ornis_animation::{SampleMode, SkelSkinSystem};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute};
use ornis_render::sample::SampleCompute;
use ornis_render::skinning::PALETTE_BYTE_SIZE;

/// Warmup frames before the timed submits.
const WARMUP: u32 = 8;
/// Timed submits. The printed times are the median.
const TIMED: u32 = 9;

/// Prints CPU and GPU frame microseconds and, when the adapter exposes
/// timestamps, the median sample+IK pass time.
#[test]
fn sample_frame_bench() {
    if std::env::var_os("ORNIS_SAMPLE_BENCH").is_none() {
        return;
    }
    let Some((_adapter, device, queue)) =
        common::adapter_or_skip_with(wgpu::Features::TIMESTAMP_QUERY)
    else {
        return;
    };
    let timer = PassTimer::new(&device, &queue);
    for count in [100usize, 1000, 5000] {
        let cpu = bench_frames(&device, &queue, count, SampleMode::Cpu, None);
        let gpu = bench_frames(&device, &queue, count, SampleMode::Gpu, timer.as_ref());
        println!(
            "skeletons={count} cpu_us={:.1} gpu_us={:.1} gpu_pass_us={}",
            cpu.0, gpu.0, gpu.1
        );
    }
}

fn bench_frames(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    count: usize,
    mode: SampleMode,
    timer: Option<&PassTimer>,
) -> (f64, String) {
    let mut engine = crowd(count, mode);
    sample_cpu(&mut engine);
    if !mode.is_gpu() {
        engine.add_stage_system(ornis_core::Stage::PostFrame, SkelSkinSystem::new());
    }
    let sample = SampleCompute::new(device);
    let ik = IkCompute::new(device);
    let mut gpu = BenchGpu::default();
    for _ in 0..WARMUP {
        engine.run_frame(1.0 / 60.0);
        let store = engine.world().store().expect("store");
        let upload = extract_render_data(store);
        if mode.is_gpu() {
            time_gpu_pass(device, queue, &upload, &sample, &ik, &mut gpu, None);
        }
        // The frame's upload is consumed before the next frame extracts:
        // keeping it alive would force the IK reuse cache to copy every entry.
        drop(upload);
    }
    let mut walls = Vec::new();
    for frame in 0..TIMED {
        let started = std::time::Instant::now();
        engine.run_frame(1.0 / 60.0);
        let store = engine.world().store().expect("store");
        let upload = extract_render_data(store);
        if mode.is_gpu() {
            time_gpu_pass(
                device,
                queue,
                &upload,
                &sample,
                &ik,
                &mut gpu,
                timer.map(|timer| (timer, frame)),
            );
        }
        drop(upload);
        walls.push(started.elapsed().as_secs_f64() * 1e6);
    }
    let passes = match (mode.is_gpu(), timer) {
        (true, Some(timer)) => timer.read_frames(device, queue, TIMED),
        _ => Vec::new(),
    };
    let pass = if passes.is_empty() {
        "n/a".into()
    } else {
        format!(
            "{:.1}",
            median(&mut passes.into_iter().flatten().collect::<Vec<_>>())
        )
    };
    (median(&mut walls), pass)
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    values[values.len() / 2]
}

/// Palette, per-object and IK crowd buffers reused across bench frames.
#[derive(Default)]
struct BenchGpu {
    cache: IkBufferCache,
    palette: Option<(wgpu::Buffer, usize)>,
    per_object: Option<wgpu::Buffer>,
}

/// Stages and submits one GPU frame. `timer` names the timestamp slot of this
/// frame when the pass time is being recorded.
fn time_gpu_pass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &ornis_render::extraction::FrameUpload,
    sample: &SampleCompute,
    compute: &IkCompute,
    gpu: &mut BenchGpu,
    timer: Option<(&PassTimer, u32)>,
) {
    let scene = &upload.sample;
    if scene.slices.is_empty() {
        return;
    }
    let buffers = sample.upload(device, queue, scene).expect("buffers");
    gpu.cache.begin_frame();
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        gpu.cache
            .stage(device, queue, entry, &[slot as u32], Vec::new());
    }
    let crowd = gpu.cache.upload_crowd(device, queue).expect("crowd");
    let mut encoder = device.create_command_encoder(&Default::default());
    if let Some((timer, _)) = timer {
        ornis_render::gpu_test::timestamp_bracket(&mut encoder, &timer.pipeline, &timer.queries, 0);
    }
    sample.record(device, &mut encoder, &buffers);
    crowd.copy_sample_locals(&mut encoder, &buffers.locals);
    let meshes = upload.custom_meshes.len().max(1);
    if gpu
        .palette
        .as_ref()
        .is_none_or(|(_, slots)| *slots < meshes)
    {
        gpu.palette = Some((
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("bench palette"),
                size: PALETTE_BYTE_SIZE as u64 * meshes as u64,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            }),
            meshes,
        ));
    }
    if gpu.per_object.is_none() {
        gpu.per_object = Some(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bench per-object"),
            size: 52 * 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        }));
    }
    let palette = gpu.palette.as_ref().expect("palette").0.clone();
    let per_object = gpu.per_object.as_ref().expect("per-object").clone();
    compute.record_crowd(device, &mut encoder, &crowd, &palette, &per_object);
    if let Some((timer, frame)) = timer {
        ornis_render::gpu_test::timestamp_bracket(&mut encoder, &timer.pipeline, &timer.queries, 2);
        timer.resolve(&mut encoder, frame);
    }
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(
        submitted.is_some(),
        "sample+IK submit was dropped for {} roots",
        scene.slices.len()
    );
}

/// Timestamp brackets around the sample and IK dispatches.
struct PassTimer {
    pipeline: wgpu::ComputePipeline,
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    period_ns: f64,
}

impl PassTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
            .then(|| Self::build(device, queue))
    }

    fn build(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        const BRACKET: &str = "@compute @workgroup_size(1) fn bracket() {}";
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sample bench bracket"),
            source: wgpu::ShaderSource::Wgsl(BRACKET.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("sample bench bracket"),
            layout: None,
            module: &module,
            entry_point: Some("bracket"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        Self {
            pipeline,
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("sample bench timestamps"),
                ty: wgpu::QueryType::Timestamp,
                count: 4,
            }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sample bench timestamp resolve"),
                size: RESOLVE_STRIDE * u64::from(TIMED),
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            period_ns: f64::from(queue.get_timestamp_period()),
        }
    }

    /// Resolves this frame's timestamps into its slot of the resolve buffer.
    fn resolve(&self, encoder: &mut wgpu::CommandEncoder, frame: u32) {
        encoder.resolve_query_set(
            &self.queries,
            0..4,
            &self.resolve,
            u64::from(frame) * RESOLVE_STRIDE,
        );
    }

    /// Waits once for the queued frames and reads every frame's pass time.
    fn read_frames(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frames: u32,
    ) -> Vec<Option<f64>> {
        let bytes = u64::from(frames) * RESOLVE_STRIDE;
        let Some(data) = ornis_render::read_bytes_back(device, queue, &self.resolve, bytes) else {
            return Vec::new();
        };
        (0..frames)
            .map(|frame| {
                let at = frame as usize * RESOLVE_STRIDE as usize;
                let slot = data.get(at..at + 4 * std::mem::size_of::<u64>())?;
                let stamps: Vec<u64> = slot
                    .chunks_exact(std::mem::size_of::<u64>())
                    .filter_map(|word| word.try_into().ok().map(u64::from_le_bytes))
                    .collect();
                let start = *stamps.get(1)?;
                let end = *stamps.get(2)?;
                (start > 0 && end >= start).then(|| (end - start) as f64 * self.period_ns / 1e3)
            })
            .collect()
    }
}

/// Stride between per-frame timestamp slots: the query-resolve buffer
/// alignment (256 bytes) holds one frame's four timestamps.
const RESOLVE_STRIDE: u64 = 256;
