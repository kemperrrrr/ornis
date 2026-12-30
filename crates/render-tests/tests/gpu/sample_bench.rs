//! Optional end-to-end sample frame bench (`ORNIS_SAMPLE_BENCH=1`).
//!
//! CPU frames run sample, skinning and extraction. GPU frames run sample,
//! extraction, the sample dispatch, locals copies and FK into the palette.
//! Crowd roots have no `IkStack`, so CPU IK is a no-op and the GPU solve is FK.

use super::common;
use super::sample_chain::crowd;
use super::sample_parity::sample_cpu;
use ornis_animation::{SampleMode, SkelSkinSystem};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute};
use ornis_render::sample::SampleCompute;
use ornis_render::skinning::PALETTE_BYTE_SIZE;

/// Prints CPU and GPU frame microseconds and, when the adapter exposes
/// timestamps, the sample+IK pass time.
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
    // Warm the pipelines and the reused sample buffers before timing.
    for _ in 0..2 {
        engine.run_frame(1.0 / 60.0);
        let store = engine.world().store().expect("store");
        let upload = extract_render_data(store);
        if mode.is_gpu() {
            let _ = time_gpu_pass(device, queue, &upload, &sample, &ik, &mut gpu, timer);
        }
    }
    let started = std::time::Instant::now();
    let frames = 4u32;
    let mut pass_us = String::from("n/a");
    for _ in 0..frames {
        engine.run_frame(1.0 / 60.0);
        let store = engine.world().store().expect("store");
        let upload = extract_render_data(store);
        if mode.is_gpu() {
            pass_us = time_gpu_pass(device, queue, &upload, &sample, &ik, &mut gpu, timer);
        }
    }
    let us = started.elapsed().as_secs_f64() * 1e6 / f64::from(frames);
    (us, pass_us)
}

/// Palette, per-object and IK buffers reused across bench frames.
#[derive(Default)]
struct BenchGpu {
    cache: IkBufferCache,
    palette: Option<(wgpu::Buffer, usize)>,
    per_object: Option<wgpu::Buffer>,
}

fn time_gpu_pass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &ornis_render::extraction::FrameUpload,
    sample: &SampleCompute,
    compute: &IkCompute,
    gpu: &mut BenchGpu,
    timer: Option<&PassTimer>,
) -> String {
    let scene = &upload.sample;
    if scene.slices.is_empty() {
        return "empty".into();
    }
    let buffers = sample.upload(device, queue, scene).expect("buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    if let Some(timer) = timer {
        ornis_render::gpu_test::timestamp_bracket(&mut encoder, &timer.pipeline, &timer.queries, 0);
    }
    sample.record(device, &mut encoder, &buffers);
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
    let mut draws = Vec::new();
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        let draw = gpu
            .cache
            .stage(device, queue, entry, &[slot as u32], Vec::new());
        if let Some(slice) = scene.slices.iter().find(|slice| slice.root == entry.root) {
            let bytes =
                u64::from(slice.joints) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4;
            encoder.copy_buffer_to_buffer(
                &buffers.locals,
                u64::from(slice.joint_offset) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4,
                draw.buffers.locals(),
                0,
                bytes,
            );
        }
        draws.push(draw);
    }
    let draw_refs: Vec<&ornis_render::ik::IkDraw> = draws.iter().collect();
    compute.record_solves(device, &mut encoder, &draw_refs, &palette, &per_object);
    if let Some(timer) = timer {
        ornis_render::gpu_test::timestamp_bracket(&mut encoder, &timer.pipeline, &timer.queries, 2);
        encoder.resolve_query_set(&timer.queries, 0..4, &timer.resolve, 0);
    }
    let started = std::time::Instant::now();
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(
        submitted.is_some(),
        "sample+IK submit was dropped for {} roots",
        scene.slices.len()
    );
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let wall = started.elapsed().as_secs_f64() * 1e6;
    if let Some(timer) = timer
        && let Some(us) = timer.read_us(device, queue)
    {
        return format!("{us:.1}");
    }
    format!("{wall:.1} (wall; timestamps unavailable)")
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
                size: 4 * std::mem::size_of::<u64>() as u64,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            period_ns: f64::from(queue.get_timestamp_period()),
        }
    }

    fn read_us(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<f64> {
        let bytes = ornis_render::read_bytes_back(
            device,
            queue,
            &self.resolve,
            4 * std::mem::size_of::<u64>() as u64,
        )?;
        let stamps: Vec<u64> = bytes
            .chunks_exact(std::mem::size_of::<u64>())
            .filter_map(|word| word.try_into().ok().map(u64::from_le_bytes))
            .collect();
        let start = *stamps.get(1)?;
        let end = *stamps.get(2)?;
        (start > 0 && end >= start).then(|| (end - start) as f64 * self.period_ns / 1e3)
    }
}
