//! Device-gated tests of the IK pre-pass: every GPU-side copy (attach model,
//! attach palette, per-object history) rotates what the next frame
//! reprojects from, and the attach pass composes into the palette.
//!
//! Each test skips (returns) on a host without a wgpu adapter.

use super::*;
use crate::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

#[test]
fn attach_history_rotates_on_the_gpu() {
    use crate::renderer::PerObjectGpu;
    use ornis_core::Entity;
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!("SKIPPED (attach_history_rotates_on_the_gpu): no wgpu adapter");
        return;
    };
    let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
    let records: usize = 4;
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("attach history per-object"),
        size: record_bytes * records as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let history = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("attach history"),
        size: MATRIX_BYTES * records as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let initial: Vec<PerObjectGpu> = (0..records)
        .map(|slot| {
            let mut record: PerObjectGpu = bytemuck::Zeroable::zeroed();
            record.model = glam::Mat4::from_translation(glam::Vec3::new(slot as f32, 0.0, 0.0))
                .to_cols_array_2d();
            record
        })
        .collect();
    queue.write_buffer(&per_object, 0, bytemuck::cast_slice(&initial));
    // The entity was drawn at slot 1 last frame.
    let previous_matrix = glam::Mat4::from_translation(glam::Vec3::new(41.0, 0.0, 0.0));
    queue.write_buffer(
        &history,
        MATRIX_BYTES,
        bytemuck::cast_slice(&previous_matrix.to_cols_array()),
    );
    let entity = Entity::new(7);
    let previous = std::collections::HashMap::from([(entity, 1u32)]);
    let current = std::collections::HashMap::from([(entity, 3u32)]);
    // The solve's output at the new slot (written by the IK compute in a
    // real frame; a queue write here).
    let solved = glam::Mat4::from_translation(glam::Vec3::new(99.0, 0.0, 0.0));
    queue.write_buffer(
        &per_object,
        record_bytes * 3 + PER_OBJECT_MODEL_BYTES,
        bytemuck::cast_slice(&solved.to_cols_array()),
    );
    let pairs: Vec<(u32, u32)> = previous
        .iter()
        .filter_map(|(entity, from)| current.get(entity).map(|to| (*from, *to)))
        .collect();
    let slots: Vec<u32> = current.values().copied().collect();
    let mut encoder = device.create_command_encoder(&Default::default());
    copy_attach_previous_models(&mut encoder, &per_object, &history, &pairs);
    publish_attach_models(&mut encoder, &per_object, &history, &slots);
    queue.submit(Some(encoder.finish()));

    let record =
        crate::read_bytes_back(&device, &queue, &per_object, record_bytes * records as u64)
            .expect("per-object readback");
    let record: &[PerObjectGpu] = bytemuck::cast_slice(&record);
    assert_eq!(
        glam::Mat4::from_cols_array_2d(&record[3].previous_model),
        previous_matrix,
        "the record reprojects from last frame's GPU model"
    );
    assert_eq!(
        glam::Mat4::from_cols_array_2d(&record[1].previous_model),
        glam::Mat4::ZERO,
        "another slot's record is untouched"
    );
    let history_bytes =
        crate::read_bytes_back(&device, &queue, &history, MATRIX_BYTES * records as u64)
            .expect("history readback");
    let history_models: &[[[f32; 4]; 4]] = bytemuck::cast_slice(&history_bytes);
    assert_eq!(
        glam::Mat4::from_cols_array_2d(&history_models[3]),
        solved,
        "the solved model becomes the next frame's history"
    );
}

#[test]
fn attach_palette_history_rotates_on_the_gpu() {
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!("SKIPPED (attach_palette_history_rotates_on_the_gpu): no wgpu adapter");
        return;
    };
    let slots: u32 = 4;
    let slot_bytes = u64::from(PALETTE_BYTE_SIZE as u32);
    let create = |label: &str| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: slot_bytes * u64::from(slots),
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    };
    let palette = create("attach palette");
    let history = create("attach palette history");
    let previous = create("attach previous palette");
    let pattern = |value: u8| [value; PALETTE_BYTE_SIZE];
    for slot in 0..slots {
        queue.write_buffer(
            &palette,
            u64::from(slot) * slot_bytes,
            &pattern(slot as u8 + 1),
        );
        queue.write_buffer(
            &history,
            u64::from(slot) * slot_bytes,
            &pattern(slot as u8 + 11),
        );
    }
    // The object was attached at palette slot 1 last frame; it draws at
    // slot 3 now, where the attach pass patched the palette.
    let previous_attach = std::collections::HashMap::from([(ornis_core::Entity::new(7), 1u32)]);
    let current = 3u32;
    let pairs: Vec<(u32, u32)> = previous_attach
        .values()
        .map(|from| (*from, current))
        .collect();
    let mut encoder = device.create_command_encoder(&Default::default());
    copy_attach_previous_palettes(&mut encoder, &history, &previous, &pairs);
    publish_attach_palettes(&mut encoder, &palette, &history, &[current]);
    queue.submit(Some(encoder.finish()));

    let bytes = crate::read_bytes_back(&device, &queue, &previous, slot_bytes * u64::from(slots))
        .expect("previous palette readback");
    let slots_read: &[[u8; PALETTE_BYTE_SIZE]] = bytemuck::cast_slice(&bytes);
    assert_eq!(
        slots_read[3],
        pattern(12),
        "the previous palette is last frame's patched one, not the CPU upload"
    );
    assert_eq!(
        slots_read[1], [0u8; PALETTE_BYTE_SIZE],
        "another slot's previous palette is untouched"
    );
    let bytes = crate::read_bytes_back(&device, &queue, &history, slot_bytes * u64::from(slots))
        .expect("palette history readback");
    let slots_read: &[[u8; PALETTE_BYTE_SIZE]] = bytemuck::cast_slice(&bytes);
    assert_eq!(
        slots_read[3],
        pattern(4),
        "the patched palette becomes the next frame's history"
    );
}

/// The per-object model history rotates every slot: the previous model comes
/// from last frame's GPU copy (not the CPU reference), the model is kept, and
/// the publish stores this frame's model.
#[test]
fn per_object_history_rotates_on_the_gpu() {
    use crate::renderer::PerObjectGpu;
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!("SKIPPED (per_object_history_rotates_on_the_gpu): no wgpu adapter");
        return;
    };
    let records: u32 = 4;
    let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
    let storage =
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("history per-object"),
        size: record_bytes * u64::from(records),
        usage: storage,
        mapped_at_creation: false,
    });
    let history = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("model history"),
        size: MATRIX_BYTES * u64::from(records),
        usage: storage,
        mapped_at_creation: false,
    });
    let source = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("history source"),
        size: 2 * 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let models: Vec<PerObjectGpu> = (0..records)
        .map(|slot| {
            let mut record: PerObjectGpu = bytemuck::Zeroable::zeroed();
            record.model = glam::Mat4::from_translation(glam::Vec3::new(slot as f32, 0.0, 0.0))
                .to_cols_array_2d();
            record
        })
        .collect();
    queue.write_buffer(&per_object, 0, bytemuck::cast_slice(&models));
    let history_models: Vec<[[f32; 4]; 4]> = (0..records)
        .map(|slot| {
            glam::Mat4::from_translation(glam::Vec3::new(100.0 + slot as f32, 0.0, 0.0))
                .to_cols_array_2d()
        })
        .collect();
    queue.write_buffer(&history, 0, bytemuck::cast_slice(&history_models));
    queue.write_buffer(&source, 0, bytemuck::cast_slice(&[records, 0u32]));
    let compute = IkCompute::new(&device);
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record_history_previous(
        &device,
        &mut encoder,
        &source,
        &per_object,
        &history,
        records,
    );
    compute.record_history_publish(
        &device,
        &mut encoder,
        &source,
        &per_object,
        &history,
        records,
    );
    queue.submit(Some(encoder.finish()));

    let raw = crate::read_bytes_back(
        &device,
        &queue,
        &per_object,
        record_bytes * u64::from(records),
    )
    .expect("per-object readback");
    let records_read: &[PerObjectGpu] = bytemuck::cast_slice(&raw);
    for (slot, record) in records_read.iter().enumerate() {
        assert_eq!(
            record.previous_model, history_models[slot],
            "slot {slot} reprojects from the GPU history"
        );
        assert_eq!(
            record.model, models[slot].model,
            "slot {slot} keeps its solved model"
        );
    }
    let raw = crate::read_bytes_back(&device, &queue, &history, MATRIX_BYTES * u64::from(records))
        .expect("history readback");
    let history_read: &[[[f32; 4]; 4]] = bytemuck::cast_slice(&raw);
    for (slot, model) in history_read.iter().enumerate() {
        assert_eq!(
            *model, models[slot].model,
            "slot {slot} publishes this frame's model"
        );
    }
}

/// A changed dense order skips the previous-model copy: history slot `i` may
/// belong to another entity, so the CPU-staged previous model stays.
#[test]
fn per_object_history_skips_a_changed_order() {
    use crate::renderer::PerObjectGpu;
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!("SKIPPED (per_object_history_skips_a_changed_order): no wgpu adapter");
        return;
    };
    let records: u32 = 2;
    let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
    let storage =
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("changed order per-object"),
        size: record_bytes * u64::from(records),
        usage: storage,
        mapped_at_creation: false,
    });
    let history = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("changed order history"),
        size: MATRIX_BYTES * u64::from(records),
        usage: storage,
        mapped_at_creation: false,
    });
    let source = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("changed order source"),
        size: 2 * 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let history_models: Vec<[[f32; 4]; 4]> = (0..records)
        .map(|slot| {
            glam::Mat4::from_translation(glam::Vec3::new(100.0 + slot as f32, 0.0, 0.0))
                .to_cols_array_2d()
        })
        .collect();
    queue.write_buffer(&history, 0, bytemuck::cast_slice(&history_models));
    queue.write_buffer(&source, 0, bytemuck::cast_slice(&[records, 1u32]));
    let compute = IkCompute::new(&device);
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record_history_previous(
        &device,
        &mut encoder,
        &source,
        &per_object,
        &history,
        records,
    );
    queue.submit(Some(encoder.finish()));

    let raw = crate::read_bytes_back(
        &device,
        &queue,
        &per_object,
        record_bytes * u64::from(records),
    )
    .expect("per-object readback");
    let records_read: &[PerObjectGpu] = bytemuck::cast_slice(&raw);
    for (slot, record) in records_read.iter().enumerate() {
        assert_eq!(
            record.previous_model, [[0.0; 4]; 4],
            "slot {slot} keeps the staged previous model on a reordered frame"
        );
    }
}

#[test]
fn attach_pass_composes_the_node_delta_into_the_palette() {
    use ornis_animation::{
        IK_ATTACH_LOCAL, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET,
        IK_NODE_WORDS, IK_ROOT_META_WORDS,
    };
    use ornis_core::Entity;
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!(
            "SKIPPED (attach_pass_composes_the_node_delta_into_the_palette): no wgpu adapter"
        );
        return;
    };
    // One root, one node, one attached object drawing through palette
    // slot 0 with two joints. The attach local is the correction; the
    // main pass would have stored `node_global · correction` there.
    let mut roots = vec![0u32; IK_ROOT_META_WORDS as usize];
    roots[META_MODELS_OFFSET as usize] = 0;
    roots[META_NODE_OFFSET as usize] = 0;
    roots[META_NODE_COUNT as usize] = 1;
    let attach_at = IK_NODE_WORDS as usize;
    let mut nodes = vec![0u32; (IK_NODE_WORDS + IK_ATTACH_WORDS) as usize];
    nodes[IK_NODE_ATTACH_OFFSET as usize] = IK_NODE_WORDS;
    nodes[IK_NODE_ATTACH_COUNT as usize] = 1;
    let delta = glam::Mat4::from_rotation_translation(
        glam::Quat::from_rotation_z(0.3),
        glam::Vec3::new(1.0, 2.0, 3.0),
    );
    for (word, value) in delta.to_cols_array().iter().enumerate() {
        nodes[attach_at + IK_ATTACH_LOCAL as usize + word] = value.to_bits();
    }
    let entry = IkEntry {
        roots,
        nodes,
        scratch_words: IK_NODE_WORDS + IK_ATTACH_WORDS,
        root_count: 1,
        root: Entity::new(1),
        ..Default::default()
    };
    let targets = vec![AttachStage {
        entity: Entity::new(2),
        instance_slot: 0,
        palette: Some(AttachPalette { slot: 0, joints: 2 }),
    }];
    let mut cache = IkBufferCache::default();
    let draw = cache.stage_group(
        &device,
        &queue,
        IkStage {
            entry: &entry,
            nodes: &entry.nodes,
            slots: &[0],
            history: Vec::new(),
            attach_targets: targets,
        },
    );
    assert_eq!(
        draw.attach_targets,
        vec![Entity::new(2)],
        "the draw keeps the attached entity for the motion history"
    );
    assert_eq!(
        draw.attach_palette_slots,
        vec![(Entity::new(2), 0)],
        "the draw names the palette the attach pass patches, for its history"
    );
    let initial = [
        glam::Mat4::from_translation(glam::Vec3::X),
        glam::Mat4::from_scale(glam::Vec3::splat(2.0)),
    ];
    let palette = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("attach pass palette"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut bytes = vec![0u8; PALETTE_BYTE_SIZE];
    for (index, matrix) in initial.iter().enumerate() {
        let at = index * std::mem::size_of::<SkinJoint>();
        bytes[at..at + MATRIX_BYTES as usize]
            .copy_from_slice(bytemuck::cast_slice(&matrix.to_cols_array()));
    }
    queue.write_buffer(&palette, 0, &bytes);
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("attach pass per-object"),
        size: std::mem::size_of::<crate::renderer::PerObjectGpu>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
    });
    let compute = IkCompute::new(&device);
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record_attach(&device, &mut encoder, &draw, &palette, &per_object);
    queue.submit(Some(encoder.finish()));
    let raw = crate::read_bytes_back(&device, &queue, &palette, PALETTE_BYTE_SIZE as u64)
        .expect("palette readback");
    let joints: &[SkinJoint] = bytemuck::cast_slice(&raw);
    for (index, matrix) in initial.iter().enumerate() {
        let expected = delta * *matrix;
        let got = glam::Mat4::from_cols_array_2d(&joints[index].matrix);
        assert!(
            got.abs_diff_eq(expected, ornis_animation::CPU_GPU_TOLERANCE),
            "joint {index} drifts\n gpu {got:?}\n cpu {expected:?}"
        );
        let normal = glam::Mat4::from_cols_array_2d(&joints[index].normal_matrix);
        let expected_normal = ornis_animation::joint_normal_matrix(&expected);
        assert!(
            normal.abs_diff_eq(expected_normal, ornis_animation::CPU_GPU_TOLERANCE),
            "joint {index} normal drifts\n gpu {normal:?}\n cpu {expected_normal:?}"
        );
    }
    assert_eq!(
        joints[2].matrix, [[0.0; 4]; 4],
        "joints past the target count stay untouched"
    );
}

/// The ragdoll pose hand-off copies device words into the side-data region
/// after the palette slots, bounded by the staged records: the render-side
/// destination of a device-resident ragdoll chain, no CPU round-trip.
#[test]
fn ragdoll_pose_hands_off_on_the_gpu() {
    use ornis_animation::{IK_RAGDOLL_JOINT_WORDS, IK_ROOT_META_WORDS};
    let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!("SKIPPED (ragdoll_pose_hands_off_on_the_gpu): no wgpu adapter");
        return;
    };
    let records = 2u32;
    let words: Vec<u32> = (0..records * IK_RAGDOLL_JOINT_WORDS)
        .map(|lane| 0xB000_0000 + lane)
        .collect();
    let source = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ragdoll pose source"),
        size: u64::from(records * IK_RAGDOLL_JOINT_WORDS) * WORD_BYTES,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    queue.write_buffer(&source, 0, bytemuck::cast_slice(&words));
    let entry = IkEntry {
        roots: vec![0u32; IK_ROOT_META_WORDS as usize],
        ragdoll: words.clone(),
        ..Default::default()
    };
    let slot = 5u32;
    let mut cache = IkBufferCache::default();
    let draw = cache.stage(&device, &queue, &entry, &[slot], Vec::new());
    assert_eq!(
        draw.ragdoll_offset(),
        WORD_BYTES,
        "the ragdoll records follow the one slot"
    );
    let mut encoder = device.create_command_encoder(&Default::default());
    assert!(draw.record_ragdoll_pose(&mut encoder, &source, 0, records));
    assert!(
        !draw.record_ragdoll_pose(&mut encoder, &source, 0, records + 1),
        "a pose past the staged region is refused"
    );
    queue.submit([encoder.finish()]);
    let bytes = crate::read_bytes_back(
        &device,
        &queue,
        &draw.buffers.slots,
        u64::from(1 + records * IK_RAGDOLL_JOINT_WORDS) * WORD_BYTES,
    )
    .expect("side-data readback");
    let staged: &[u32] = bytemuck::cast_slice(&bytes);
    assert_eq!(staged[0], slot, "the slot list stays");
    assert_eq!(
        &staged[1..],
        words.as_slice(),
        "the pose region is the device source"
    );
}
