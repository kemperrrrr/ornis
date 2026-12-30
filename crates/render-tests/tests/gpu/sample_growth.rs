//! Library growth and a large crowd submit for GPU sample (issue #636).
//!
//! Reusing one `SampleCompute` across frames must rewrite clip tables when
//! the library buffer grows. A crowd of thousands of roots must submit.

use super::common;
use super::sample_chain::attach_mesh;
use super::sample_parity::{admit_gpu, sample_cpu, spawn_root, world};
use glam::Vec3;
use ornis_animation::{IkStack, SampleMode, Skeleton, pack_sample_scene};
use ornis_core::{Entity, SmartStore};
use ornis_render::extraction::extract_render_data;
use ornis_render::ik::{IkBufferCache, IkCompute, IkDraw};
use ornis_render::sample::{SampleBuffers, SampleCompute};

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

/// Five thousand roots record one sample pass and one IK pass, and the
/// submit starts.
#[test]
fn crowd_submit_starts_for_five_thousand_roots() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (engine, _, playlist) = world();
    let mut engine = crowd(engine, playlist, 5000);
    sample_cpu(&mut engine);
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert_eq!(upload.sample.slices.len(), 5000);
    let sample = SampleCompute::new(&device);
    let buffers = sample
        .upload(&device, &queue, &upload.sample)
        .expect("sample buffers");
    let ik = IkCompute::new(&device);
    let mut cache = IkBufferCache::default();
    let palette = palette_buffer(&device, upload.custom_meshes.len());
    let per_object = per_object_buffer(&device);
    let mut draws = Vec::new();
    let mut encoder = device.create_command_encoder(&Default::default());
    sample.record(&device, &mut encoder, &buffers);
    stage_crowd_draws(
        &device,
        &queue,
        &upload,
        &buffers,
        &mut cache,
        &mut encoder,
        &mut draws,
    );
    let draw_refs: Vec<&IkDraw> = draws.iter().collect();
    ik.record_solves(&device, &mut encoder, &draw_refs, &palette, &per_object);
    let submitted = queue.submit(Some(encoder.finish()));
    assert!(
        submitted.is_some(),
        "5000-root sample+IK submit was dropped"
    );
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    let root = upload.sample.slices[0].root;
    let translation = read_root_tx(&device, &queue, &buffers, &upload.sample, root);
    assert!(
        translation.x.abs() > 0.05,
        "5000-root sample left root translation {translation:?}"
    );
}

fn crowd(mut engine: ornis_core::Engine, playlist: Entity, count: usize) -> ornis_core::Engine {
    let store = engine.world_mut().store_mut().expect("store");
    let roots: Vec<Entity> = store
        .read_lane::<Skeleton>()
        .map(|lane| lane.entities.clone())
        .unwrap_or_default();
    for root in roots {
        store.write_lane::<IkStack>().expect("stacks").remove(root);
        store.insert(root, SampleMode::Gpu);
        attach_mesh(store, root);
    }
    for _ in 1..count {
        let root = spawn_root(store, playlist);
        store.write_lane::<IkStack>().expect("stacks").remove(root);
        store.insert(root, SampleMode::Gpu);
        attach_mesh(store, root);
    }
    engine
}

fn stage_crowd_draws(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &ornis_render::extraction::FrameUpload,
    buffers: &SampleBuffers,
    cache: &mut IkBufferCache,
    encoder: &mut wgpu::CommandEncoder,
    draws: &mut Vec<IkDraw>,
) {
    for (slot, mesh) in upload.custom_meshes.iter().enumerate() {
        let Some(entry) = mesh.ik.as_ref() else {
            continue;
        };
        let draw = cache.stage(device, queue, entry, &[slot as u32], Vec::new());
        if let Some(slice) = upload
            .sample
            .slices
            .iter()
            .find(|slice| slice.root == entry.root)
        {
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
}

fn palette_buffer(device: &wgpu::Device, meshes: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("crowd palette"),
        size: ornis_render::skinning::PALETTE_BYTE_SIZE as u64 * meshes.max(1) as u64,
        usage: wgpu::BufferUsages::STORAGE,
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
