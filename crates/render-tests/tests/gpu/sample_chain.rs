//! Render chain for GPU sample: extraction, sample pre-pass, IK locals, palette.
//!
//! Also covers the inertia-capture and unpackable-tree frames, and the
//! optional end-to-end frame bench (`ORNIS_SAMPLE_BENCH=1`).

use super::common;
use super::sample_parity::{JOINTS, admit_gpu, player, sample_cpu, spawn_root, world};
use glam::Mat4;
use ornis_animation::{
    CPU_GPU_TOLERANCE, ClipId, IkStack, JointPose, SampleMode, SkelInertia, SkelPlayer, SkelTree,
    SkelTreePlayer, Skeleton, SkinnedMesh, pack_sample_scene, skinning_matrices,
};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Engine, Entity, SmartStore};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute};
use ornis_render::sample::SampleCompute;
use ornis_render::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

/// Crowd root: no `IkStack`. Extraction stages an FK solve, the sample
/// pre-pass fills IK locals, and the palette matches the CPU skin.
#[test]
fn crowd_root_without_stack_reaches_the_palette() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut cpu, cpu_root, _) = skinned_world(false);
    sample_cpu(&mut cpu);
    let store = cpu.world().store().expect("store");
    let skeleton = store
        .read_lane::<Skeleton>()
        .and_then(|lane| lane.get(cpu_root).cloned())
        .expect("skeleton");
    let pose = store
        .read_lane::<JointPose>()
        .and_then(|lane| lane.get(cpu_root).cloned())
        .expect("pose");
    let reference = skinning_matrices(&pose.matrices, &skeleton.inverse_bind);

    let (mut gpu, gpu_root, _) = skinned_world(false);
    admit_gpu(&mut gpu, gpu_root);
    sample_cpu(&mut gpu);
    let upload = extract_render_data(gpu.world().store().expect("store"));
    let entry = upload
        .custom_meshes
        .iter()
        .find(|mesh| mesh.ik.is_some())
        .expect("FK entry for the root without a stack");
    let ik = entry.ik.as_ref().expect("ik");
    assert!(ik.sample_from_gpu, "packed root reads GPU locals");
    assert!(
        entry.joint_palette.is_none(),
        "palette comes from the solve"
    );
    let palette = solve_sampled_palette(
        &device,
        &queue,
        &upload,
        gpu.world().store().expect("store"),
    );
    assert_palette(&palette, &reference);
}

/// Inertia capture and an unpackable tree do not set `sample_from_gpu`.
#[test]
fn unpacked_roots_keep_cpu_locals() {
    let (mut engine, root, playlist) = skinned_world(true);
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<SkelInertia>();
        store.insert(root, SampleMode::Gpu);
        store.insert(
            root,
            SkelInertia::new(player(playlist, 0.0), Seconds::new(1.0)),
        );
    }
    sample_cpu(&mut engine);
    // The capture itself clears `pending`. Re-arm a pending inertia and
    // extract without another sample so the pack sees the capture frame.
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.insert(
            root,
            SkelInertia::new(player(playlist, 0.0), Seconds::new(1.0)),
        );
    }
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert!(
        upload.sample.slices.is_empty(),
        "pending inertia is unpacked"
    );
    let ik = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
    assert!(!ik.sample_from_gpu, "unpacked root uploads CPU locals");

    let (mut tree_engine, tree_root, tree_clip) = skinned_world(true);
    {
        let store = tree_engine.world_mut().store_mut().expect("store");
        store.register::<SkelTreePlayer>();
        store.register_cold::<SkelTree>();
        store.insert(tree_root, SampleMode::Gpu);
        let leaf = store
            .read_lane::<SkelPlayer>()
            .and_then(|lane| lane.get(tree_root).cloned())
            .expect("player");
        store.insert_cold(
            tree_root,
            SkelTree {
                nodes: vec![
                    ornis_animation::TreeNodeDef::Clip {
                        clip: ClipId(tree_clip),
                    },
                    ornis_animation::TreeNodeDef::Blend1d {
                        axis: 4,
                        children: vec![ornis_animation::TreeChild {
                            node: 0,
                            position: 0.0,
                        }],
                    },
                ],
                params: Vec::new(),
            },
        );
        let mut tree_player = SkelTreePlayer::default();
        tree_player.leaves = vec![leaf];
        store.insert(tree_root, tree_player);
    }
    sample_cpu(&mut tree_engine);
    let upload = extract_render_data(tree_engine.world().store().expect("store"));
    assert!(
        upload.sample.slices.is_empty(),
        "unpackable tree is not packed"
    );
    if let Some(ik) = upload.custom_meshes[0].ik.as_ref() {
        assert!(!ik.sample_from_gpu, "unpackable tree uploads CPU locals");
    }
}

fn skinned_world(with_stack: bool) -> (Engine, Entity, Entity) {
    let (mut engine, root, playlist) = world();
    let store = engine.world_mut().store_mut().expect("store");
    store.register::<SkinnedMesh>();
    if !with_stack {
        store
            .write_lane::<IkStack>()
            .expect("stack lane")
            .remove(root);
    }
    attach_mesh(store, root);
    (engine, root, playlist)
}

fn solve_sampled_palette(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &ornis_render::extraction::FrameUpload,
    store: &SmartStore,
) -> Vec<Mat4> {
    let scene = pack_sample_scene(store);
    let sample = SampleCompute::new(device);
    let buffers = sample
        .upload(device, queue, &scene)
        .expect("sample buffers");
    let entry = upload.custom_meshes[0].ik.as_ref().expect("ik");
    let mut cache = IkBufferCache::default();
    let draw = cache.stage(device, queue, entry, &[0], Vec::new());
    let mut encoder = device.create_command_encoder(&Default::default());
    sample.record(device, &mut encoder, &buffers);
    let slice = &scene.slices[0];
    let bytes = u64::from(slice.joints) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4;
    encoder.copy_buffer_to_buffer(
        &buffers.locals,
        u64::from(slice.joint_offset) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4,
        draw.buffers.locals(),
        0,
        bytes,
    );
    let palette = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sample palette"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sample per-object"),
        size: 52 * 4,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    IkCompute::new(device).record(device, &mut encoder, &draw, &palette, &per_object);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sample palette readback"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&palette, 0, &readback, 0, PALETTE_BYTE_SIZE as u64);
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let data = slice.get_mapped_range().expect("mapped");
    let joints =
        bytemuck::cast_slice::<u8, SkinJoint>(&data[..JOINTS * std::mem::size_of::<SkinJoint>()]);
    joints
        .iter()
        .map(|joint| Mat4::from_cols_array_2d(&joint.matrix))
        .collect()
}

/// End-to-end frame bench. Set `ORNIS_SAMPLE_BENCH=1` to run it.
/// Roots have no `IkStack`. Prints CPU and GPU frame microseconds and,
/// when the adapter exposes timestamps, the sample+IK pass time.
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
    let sample = SampleCompute::new(device);
    let ik = IkCompute::new(device);
    let mut cache = IkBufferCache::default();
    // Warm the pipelines and the reused sample buffers before timing.
    for _ in 0..2 {
        engine.run_frame(1.0 / 60.0);
        let store = engine.world().store().expect("store");
        let upload = extract_render_data(store);
        if mode.is_gpu() {
            let _ = time_gpu_pass(device, queue, &upload, &sample, &ik, &mut cache, timer);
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
            pass_us = time_gpu_pass(device, queue, &upload, &sample, &ik, &mut cache, timer);
        }
    }
    let us = started.elapsed().as_secs_f64() * 1e6 / f64::from(frames);
    (us, pass_us)
}

fn crowd(count: usize, mode: SampleMode) -> Engine {
    let (mut engine, _, playlist) = world();
    let store = engine.world_mut().store_mut().expect("store");
    store.register::<SkinnedMesh>();
    // `world` already spawned one stacked root. Drop that stack so the
    // bench matches the crowd case, then clone the root `count` times.
    let roots: Vec<Entity> = store
        .read_lane::<Skeleton>()
        .map(|lane| lane.entities.clone())
        .unwrap_or_default();
    for root in roots {
        store.write_lane::<IkStack>().expect("stacks").remove(root);
        store.insert(root, mode);
        attach_mesh(store, root);
    }
    for _ in 1..count {
        let root = spawn_root(store, playlist);
        store.write_lane::<IkStack>().expect("stacks").remove(root);
        store.insert(root, mode);
        attach_mesh(store, root);
    }
    engine
}

fn attach_mesh(store: &mut SmartStore, root: Entity) {
    let mesh = store.create_entity();
    let joints = vec![[0, 0, 0, 0]; 3];
    let weights = vec![[1.0, 0.0, 0.0, 0.0]; 3];
    store.insert(
        mesh,
        SkinnedMesh::new(
            root,
            joints,
            weights,
            vec![[0.0, 0.0, 0.0]; 3],
            vec![[0.0, 0.0, 1.0]; 3],
            vec![[0.0, 0.0]; 3],
            vec![0, 1, 2],
        ),
    );
    store.insert(mesh, TransformDesc::IDENTITY);
    let soup = MeshDesc::Custom {
        positions: vec![[0.2, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.2]],
        indices: vec![0, 1, 2],
    };
    store.insert(mesh, soup);
    store.insert(
        mesh,
        MaterialDesc::Dielectric {
            base_color: [0.4, 0.4, 0.4],
            roughness: Clamped01::new(0.4),
            emission: [0.0, 0.0, 0.0],
            metallic: ornis_core::Metallic::new(0.0),
        },
    );
}

fn time_gpu_pass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &ornis_render::extraction::FrameUpload,
    sample: &SampleCompute,
    compute: &IkCompute,
    cache: &mut IkBufferCache,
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
    let palette = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bench palette"),
        size: PALETTE_BYTE_SIZE as u64 * upload.custom_meshes.len().max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bench per-object"),
        size: 52 * 4,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        let draw = cache.stage(device, queue, entry, &[slot as u32], Vec::new());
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
        compute.record(device, &mut encoder, &draw, &palette, &per_object);
    }
    if let Some(timer) = timer {
        ornis_render::gpu_test::timestamp_bracket(&mut encoder, &timer.pipeline, &timer.queries, 2);
        encoder.resolve_query_set(&timer.queries, 0..4, &timer.resolve, 0);
    }
    let started = std::time::Instant::now();
    queue.submit(Some(encoder.finish()));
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

fn assert_palette(gpu: &[Mat4], cpu: &[Mat4]) {
    assert_eq!(gpu.len(), cpu.len());
    for (index, (got, expected)) in gpu.iter().zip(cpu).enumerate() {
        let drift = (*got - *expected)
            .to_cols_array()
            .iter()
            .map(|value| value * value)
            .sum::<f32>()
            .sqrt();
        assert!(
            drift < CPU_GPU_TOLERANCE,
            "joint {index} palette drifts {drift}"
        );
    }
}
