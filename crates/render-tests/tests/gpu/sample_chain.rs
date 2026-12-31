//! Render chain for GPU sample: extraction, sample pre-pass, IK locals, palette.
//!
//! Also covers the inertia-capture and unpackable-tree frames.

use super::common;
use super::sample_parity::{JOINTS, admit_gpu, player, sample_cpu, spawn_root, world};
use glam::{Mat4, Vec3};
use ornis_animation::{
    CPU_GPU_TOLERANCE, ClipId, IkStack, SampleMode, SkelInertia, SkelPlayer, SkelTree,
    SkelTreePlayer, Skeleton, SkinnedMesh, pack_sample_scene,
};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Engine, Entity, SmartStore};
use ornis_render::extraction::{FrameUpload, extract_render_data};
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
    let reference = super::ik_parity::reference_palette(store, cpu_root);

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
    let palette = palette_buffer(device, 1);
    let per_object = per_object_buffer(device);
    IkCompute::new(device).record(device, &mut encoder, &draw, &palette, &per_object);
    queue.submit(Some(encoder.finish()));
    read_palette(device, queue, &palette, 0)
}

/// Staged GPU state reused across crowd frames of one test.
struct CrowdHarness {
    device: wgpu::Device,
    queue: wgpu::Queue,
    sample: SampleCompute,
    compute: IkCompute,
    cache: IkBufferCache,
    palette: wgpu::Buffer,
    per_object: wgpu::Buffer,
}

impl CrowdHarness {
    fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        Self {
            sample: SampleCompute::new(&device),
            compute: IkCompute::new(&device),
            palette: palette_buffer(&device, 1),
            per_object: per_object_buffer(&device),
            device,
            queue,
            cache: IkBufferCache::default(),
        }
    }

    /// Runs one extraction through the crowd paths and reads palette slot 0.
    fn run(&mut self, upload: &FrameUpload) -> Vec<Mat4> {
        let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
        self.cache.begin_frame();
        self.cache
            .stage(&self.device, &self.queue, entry, &[0], Vec::new());
        let crowd = self
            .cache
            .upload_crowd(&self.device, &self.queue)
            .expect("crowd");
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if !upload.sample.slices.is_empty() {
            let buffers = self
                .sample
                .upload(&self.device, &self.queue, &upload.sample)
                .expect("sample buffers");
            self.sample.record(&self.device, &mut encoder, &buffers);
            crowd.copy_sample_locals(&mut encoder, &buffers.locals);
        }
        self.compute.record_crowd(
            &self.device,
            &mut encoder,
            &crowd,
            &self.palette,
            &self.per_object,
        );
        self.queue.submit(Some(encoder.finish()));
        read_palette(&self.device, &self.queue, &self.palette, 0)
    }
}

/// Two GPU sample frames leave the cached IK entry sampled; a CPU-mode
/// frame reuses that entry and must switch back to CPU locals.
#[test]
fn gpu_sample_frames_then_cpu_mode_clears_sample_flag() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, root, playlist) = skinned_world(true);
    let mut harness = CrowdHarness::new(device, queue);
    admit_gpu(&mut engine, root);
    sample_cpu(&mut engine);
    for frame in 0..2 {
        if frame == 1 {
            engine.run_frame(1.0 / 60.0);
        }
        let upload = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(upload.sample.slices.len(), 1);
        let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
        assert!(entry.sample_from_gpu, "GPU frame {frame}");
        let _ = harness.run(&upload);
    }
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.insert(root, SampleMode::Cpu);
        store.insert(root, player(playlist, 0.5));
    }
    engine.run_frame(1.0 / 60.0);
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert!(upload.sample.slices.is_empty(), "CPU frame packs no slice");
    let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
    assert!(
        !entry.sample_from_gpu,
        "cached entry must drop the GPU sample flag"
    );
    assert_eq!(entry.sample_joint_offset, 0);
    let got = harness.run(&upload);
    let expect = super::ik_parity::reference_palette(engine.world().store().expect("store"), root);
    assert_palette(&got, &expect);
}

/// A pending inertia frame after a GPU frame stays on CPU locals and
/// renders the host pose, not stale GPU sample locals.
#[test]
fn pending_inertia_after_gpu_frame_clears_sample_flag() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, root, playlist) = skinned_world(true);
    let mut harness = CrowdHarness::new(device, queue);
    sample_cpu(&mut engine);
    admit_gpu(&mut engine, root);
    engine.run_frame(1.0 / 60.0);
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert_eq!(upload.sample.slices.len(), 1);
    let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
    assert!(entry.sample_from_gpu);
    let _ = harness.run(&upload);
    engine.world_mut().store_mut().expect("store").insert(
        root,
        SkelInertia::new(player(playlist, 0.0), Seconds::new(1.0)),
    );
    engine.run_frame(1.0 / 60.0);
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert!(
        upload.sample.slices.is_empty(),
        "pending inertia is unpacked"
    );
    let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
    assert!(!entry.sample_from_gpu);
    assert_eq!(entry.sample_joint_offset, 0);
    let got = harness.run(&upload);
    let expect = super::ik_parity::reference_palette(engine.world().store().expect("store"), root);
    assert_palette(&got, &expect);
}

/// Replacing a skeleton with another of the same joint count invalidates
/// both sampled and static cached IK entries.
#[test]
fn changed_skeleton_with_same_joint_count_repacks_ik_entry() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, root, _) = skinned_world(true);
    let mut harness = CrowdHarness::new(device, queue);
    sample_cpu(&mut engine);
    admit_gpu(&mut engine, root);
    for _ in 0..2 {
        let upload = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(upload.sample.slices.len(), 1);
        let _ = harness.run(&upload);
    }
    let upload = extract_render_data(engine.world().store().expect("store"));
    let old_skeleton = upload.custom_meshes[0]
        .ik
        .as_ref()
        .expect("ik entry")
        .skeleton
        .clone();
    {
        let store = engine.world_mut().store_mut().expect("store");
        let old = store
            .read_lane::<Skeleton>()
            .and_then(|lane| lane.get(root).cloned())
            .expect("skeleton");
        let mut inverse_bind = old.inverse_bind.to_vec();
        inverse_bind[1] = Mat4::from_translation(Vec3::new(0.0, 0.25, 0.0));
        let replacement =
            Skeleton::new(old.parents.to_vec(), inverse_bind, old.joint_names.to_vec())
                .with_rest(old.rest.to_vec());
        store.insert(root, replacement);
    }
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert_eq!(upload.sample.slices.len(), 1);
    let entry = upload.custom_meshes[0].ik.as_ref().expect("ik entry");
    assert!(entry.sample_from_gpu);
    assert_ne!(entry.skeleton, old_skeleton);
    let got = harness.run(&upload);
    let expect = super::ik_parity::reference_palette(engine.world().store().expect("store"), root);
    assert_palette(&got, &expect);
}

pub(crate) fn palette_buffer(device: &wgpu::Device, meshes: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd palette"),
        size: PALETTE_BYTE_SIZE as u64 * meshes.max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

pub(crate) fn per_object_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd per-object"),
        size: 52 * 4,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    })
}

pub(crate) fn read_palette(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    palette: &wgpu::Buffer,
    slot: u32,
) -> Vec<Mat4> {
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd palette readback"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(
        palette,
        u64::from(slot) * PALETTE_BYTE_SIZE as u64,
        &readback,
        0,
        PALETTE_BYTE_SIZE as u64,
    );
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

pub(crate) fn crowd(count: usize, mode: SampleMode) -> Engine {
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

pub(crate) fn attach_mesh(store: &mut SmartStore, root: Entity) {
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

pub(crate) fn assert_palette(gpu: &[Mat4], cpu: &[Mat4]) {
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
