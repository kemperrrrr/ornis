//! Library growth and a large crowd submit for GPU sample (issue #636).
//!
//! Reusing one `SampleCompute` across frames must rewrite clip tables when
//! the library buffer grows. A crowd of thousands of roots must submit, and
//! the shared IK crowd must match the CPU skin on several roots.

use super::common;
use super::ik_parity::reference_palette;
use super::sample_chain::{assert_palette, crowd};
use super::sample_parity::{JOINTS, admit_gpu, sample_cpu, spawn_root, world};
use glam::{Mat4, Vec3};
use ornis_animation::{SampleMode, pack_sample_scene};
use ornis_core::{Entity, SmartStore};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute};
use ornis_render::sample::{SampleBuffers, SampleCompute};
use ornis_render::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

/// Adding roots grows the library. The reused upload must still sample a
/// nonzero root translation, matching a fresh compute.
#[test]
fn library_growth_rewrites_clip_tables() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (mut engine, root, playlist) = world();
    admit_gpu(&mut engine, root);
    sample_cpu(&mut engine);
    let compute = SampleCompute::new(&device);
    let store = engine.world().store().expect("store");
    let before = pack_sample_scene(store);
    let first = sample_all_tx(&device, &queue, &compute, store);
    assert!(
        first[0].x.abs() > 0.05,
        "first frame root translation {:?}",
        first[0]
    );

    {
        let store = engine.world_mut().store_mut().expect("store");
        for _ in 0..3 {
            let extra = spawn_root(store, playlist);
            store.insert(extra, SampleMode::Gpu);
        }
    }
    engine.run_frame(1.0 / 60.0);
    let store = engine.world().store().expect("store");
    let after = pack_sample_scene(store);
    assert!(
        after.library.len() > before.library.len(),
        "library {} did not grow past {}",
        after.library.len(),
        before.library.len()
    );
    assert_eq!(after.slices.len(), 4);

    let reused = sample_all_tx(&device, &queue, &compute, store);
    let fresh = SampleCompute::new(&device);
    let reference = sample_all_tx(&device, &queue, &fresh, store);
    assert_eq!(reused.len(), 4);
    for (index, (got, expect)) in reused.iter().zip(&reference).enumerate() {
        assert!(
            got.x.abs() > 0.05,
            "root {index} translation {got:?} after library growth"
        );
        assert!(
            (*got - *expect).length() < ornis_animation::CPU_GPU_TOLERANCE,
            "root {index} reused {got:?} vs fresh {expect:?}"
        );
    }
}

/// Five thousand roots record one sample pass and one IK crowd, and the
/// palette after IK/FK matches the CPU skin on several roots, including the last.
#[test]
fn crowd_submit_starts_for_five_thousand_roots() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let mut cpu = crowd(5000, SampleMode::Cpu);
    sample_cpu(&mut cpu);
    let mut gpu = crowd(5000, SampleMode::Gpu);
    sample_cpu(&mut gpu);
    let upload = extract_render_data(gpu.world().store().expect("store"));
    assert_eq!(upload.sample.slices.len(), 5000);
    let sample = SampleCompute::new(&device);
    let buffers = sample
        .upload(&device, &queue, &upload.sample)
        .expect("sample buffers");
    let ik = IkCompute::new(&device);
    let mut cache = IkBufferCache::default();
    let palette = palette_buffer(&device, upload.custom_meshes.len());
    let per_object = per_object_buffer(&device);
    cache.begin_frame();
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        cache.stage(&device, &queue, entry, &[slot as u32], Vec::new());
    }
    let crowd = cache.upload_crowd(&device, &queue).expect("crowd buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    sample.record(&device, &mut encoder, &buffers);
    crowd.copy_sample_locals(&mut encoder, &buffers.locals);
    ik.record_crowd(&device, &mut encoder, &crowd, &palette, &per_object);
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(
        submitted.is_some(),
        "5000-root sample+IK submit was dropped"
    );
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let last = upload.sample.slices.len() - 1;
    for index in [0, 1, last / 2, last] {
        let root = upload.sample.slices[index].root;
        let slot = palette_slot(&upload, root);
        let got = read_palette(&device, &queue, &palette, slot);
        let expect = reference_palette(cpu.world().store().expect("store"), root);
        assert_palette(&got, &expect);
    }

    // A second frame reuses the static IK blocks and the crowd buffers.
    cpu.run_frame(1.0 / 60.0);
    gpu.run_frame(1.0 / 60.0);
    let upload = extract_render_data(gpu.world().store().expect("store"));
    let buffers = sample
        .upload(&device, &queue, &upload.sample)
        .expect("sample buffers");
    cache.begin_frame();
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        cache.stage(&device, &queue, entry, &[slot as u32], Vec::new());
    }
    let crowd = cache.upload_crowd(&device, &queue).expect("crowd buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    sample.record(&device, &mut encoder, &buffers);
    crowd.copy_sample_locals(&mut encoder, &buffers.locals);
    ik.record_crowd(&device, &mut encoder, &crowd, &palette, &per_object);
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(submitted.is_some(), "second crowd submit was dropped");
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let root = upload.sample.slices[last].root;
    let slot = palette_slot(&upload, root);
    let got = read_palette(&device, &queue, &palette, slot);
    let expect = reference_palette(cpu.world().store().expect("store"), root);
    assert_palette(&got, &expect);
}

fn palette_slot(upload: &ornis_render::extraction::FrameUpload, root: Entity) -> u32 {
    upload
        .custom_meshes
        .iter()
        .enumerate()
        .find(|(_, mesh)| mesh.ik.as_ref().is_some_and(|entry| entry.root == root))
        .map(|(slot, _)| slot as u32)
        .expect("palette slot")
}

fn read_palette(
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

fn palette_buffer(device: &wgpu::Device, meshes: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd palette"),
        size: PALETTE_BYTE_SIZE as u64 * meshes.max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

fn per_object_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd per-object"),
        size: 52 * 4,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    })
}

fn sample_all_tx(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    compute: &SampleCompute,
    store: &SmartStore,
) -> Vec<Vec3> {
    let scene = pack_sample_scene(store);
    let buffers = compute
        .upload(device, queue, &scene)
        .expect("sample buffers");
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record(device, &mut encoder, &buffers);
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(submitted.is_some(), "sample submit was dropped");
    scene
        .slices
        .iter()
        .map(|slice| read_root_tx(device, queue, &buffers, &scene, slice.root))
        .collect()
}

fn read_root_tx(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffers: &SampleBuffers,
    scene: &ornis_animation::SampleScene,
    root: Entity,
) -> Vec3 {
    let slice = scene
        .slices
        .iter()
        .find(|slice| slice.root == root)
        .expect("slice");
    let bytes = u64::from(slice.joints) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("growth readback"),
        size: bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(
        &buffers.locals,
        u64::from(slice.joint_offset) * u64::from(ornis_animation::SAMPLE_JOINT_WORDS) * 4,
        &readback,
        0,
        bytes,
    );
    queue.submit(Some(encoder.finish()));
    let mapped = readback.slice(..);
    mapped.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let data = mapped.get_mapped_range().expect("mapped");
    let words: Vec<u32> = bytemuck::cast_slice(&data).to_vec();
    Vec3::new(
        f32::from_bits(words[0]),
        f32::from_bits(words[1]),
        f32::from_bits(words[2]),
    )
}
