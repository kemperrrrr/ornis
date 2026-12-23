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

/// Device fixture of the per-object history entries: `records` per-object
/// records whose previous model starts at a sentinel no history holds, a
/// distinct model per slot and a distinct history matrix per slot.
struct HistoryRig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    records: u32,
    per_object: wgpu::Buffer,
    history: wgpu::Buffer,
    source: wgpu::Buffer,
    compute: IkCompute,
}

/// The solved model of `slot` (what the IK pass would have written).
fn solved(slot: u32) -> glam::Mat4 {
    glam::Mat4::from_translation(glam::Vec3::new(slot as f32, 0.0, 0.0))
}
/// The model `slot` carried at publication.
fn published(slot: u32) -> glam::Mat4 {
    glam::Mat4::from_translation(glam::Vec3::new(100.0 + slot as f32, 0.0, 0.0))
}
/// A previous model that is neither a solved nor a published matrix.
fn sentinel(slot: u32) -> glam::Mat4 {
    glam::Mat4::from_translation(glam::Vec3::new(-1.0 - slot as f32, 0.0, 0.0))
}

/// A storage buffer of the history fixture: upload, dispatch and readback.
fn storage_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST
            | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    })
}

impl HistoryRig {
    fn new(records: u32) -> Option<Self> {
        let Ok((device, queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
            return None;
        };
        use crate::renderer::PerObjectGpu;
        let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
        let per_object = storage_buffer(
            &device,
            "history per-object",
            record_bytes * u64::from(records),
        );
        let history_buffer =
            storage_buffer(&device, "model history", MATRIX_BYTES * u64::from(records));
        let source = storage_buffer(
            &device,
            "history source",
            (u64::from(HISTORY_SOURCE_WORDS) + u64::from(records)) * 4,
        );
        let initial: Vec<PerObjectGpu> = (0..records)
            .map(|slot| {
                let mut record: PerObjectGpu = bytemuck::Zeroable::zeroed();
                record.model = solved(slot).to_cols_array_2d();
                record.previous_model = sentinel(slot).to_cols_array_2d();
                record
            })
            .collect();
        queue.write_buffer(&per_object, 0, bytemuck::cast_slice(&initial));
        let history_models: Vec<[[f32; 4]; 4]> = (0..records)
            .map(|slot| published(slot).to_cols_array_2d())
            .collect();
        queue.write_buffer(&history_buffer, 0, bytemuck::cast_slice(&history_models));
        Some(Self {
            compute: IkCompute::new(&device),
            device,
            queue,
            records,
            per_object,
            history: history_buffer,
            source,
        })
    }

    /// Writes the source block: the order flag and the slot mapping. A short
    /// mapping keeps the sentinel for the slots it does not name (the kernel
    /// reads one word per record, so the block always covers every slot).
    fn source(&self, order_flag: u32, mapping: &[u32]) {
        assert!(
            mapping.len() <= self.records as usize,
            "the source block holds one mapping word per record"
        );
        let mut words = vec![self.records, order_flag, 0];
        words.extend(
            (0..self.records as usize)
                .map(|slot| mapping.get(slot).copied().unwrap_or(HISTORY_SLOT_NONE)),
        );
        self.queue
            .write_buffer(&self.source, 0, bytemuck::cast_slice(&words));
    }

    /// Records one history dispatch and waits for it.
    fn run(&self, publish: bool) {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if publish {
            self.compute.record_history_publish(
                &self.device,
                &mut encoder,
                &self.source,
                &self.per_object,
                &self.history,
                self.records,
            );
        } else {
            self.compute.record_history_previous(
                &self.device,
                &mut encoder,
                &self.source,
                &self.per_object,
                &self.history,
                self.records,
            );
        }
        self.queue.submit(Some(encoder.finish()));
    }

    fn records(&self) -> Vec<crate::renderer::PerObjectGpu> {
        use crate::renderer::PerObjectGpu;
        let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
        let raw = crate::read_bytes_back(
            &self.device,
            &self.queue,
            &self.per_object,
            record_bytes * u64::from(self.records),
        )
        .expect("per-object readback");
        bytemuck::cast_slice(&raw).to_vec()
    }

    fn history(&self) -> Vec<[[f32; 4]; 4]> {
        let raw = crate::read_bytes_back(
            &self.device,
            &self.queue,
            &self.history,
            MATRIX_BYTES * u64::from(self.records),
        )
        .expect("history readback");
        bytemuck::cast_slice(&raw).to_vec()
    }
}

/// The per-object model history rotates every slot: the previous model comes
/// from last frame's GPU copy (not the CPU reference), the model is kept, and
/// the publish stores this frame's model.
#[test]
fn per_object_history_rotates_on_the_gpu() {
    let Some(rig) = HistoryRig::new(4) else {
        eprintln!("SKIPPED (per_object_history_rotates_on_the_gpu): no wgpu adapter");
        return;
    };
    rig.source(0, &[]);
    rig.run(false);
    let records = rig.records();
    for (slot, record) in records.iter().enumerate() {
        let slot = slot as u32;
        assert_eq!(
            record.previous_model,
            published(slot).to_cols_array_2d(),
            "slot {slot} reprojects from the GPU history"
        );
        assert_eq!(
            record.model,
            solved(slot).to_cols_array_2d(),
            "slot {slot} keeps its solved model"
        );
    }
    rig.run(true);
    let history = rig.history();
    for (slot, model) in history.iter().enumerate() {
        assert_eq!(
            *model,
            solved(slot as u32).to_cols_array_2d(),
            "slot {slot} publishes this frame's model"
        );
    }
}

/// A changed dense order reads the entity mapping: every slot reprojects from
/// the history of the slot its entity occupied at publication, and the swap
/// reads both sources before writing either record.
#[test]
fn per_object_history_maps_a_reordered_dense_order() {
    let Some(rig) = HistoryRig::new(2) else {
        eprintln!("SKIPPED (per_object_history_maps_a_reordered_dense_order): no wgpu adapter");
        return;
    };
    // Slots swapped: current 0 was published at 1 and vice versa.
    rig.source(1, &[1, 0]);
    rig.run(false);
    let records = rig.records();
    assert_eq!(
        records[0].previous_model,
        published(1).to_cols_array_2d(),
        "slot 0 reprojects from the history of slot 1"
    );
    assert_eq!(
        records[1].previous_model,
        published(0).to_cols_array_2d(),
        "slot 1 reprojects from the history of slot 0 (the swap reads before writes)"
    );
    let history = rig.history();
    assert_eq!(
        history,
        vec![
            published(0).to_cols_array_2d(),
            published(1).to_cols_array_2d()
        ],
        "the previous pass never writes the history"
    );
}

/// A slot whose entity has no published history keeps the CPU-staged
/// previous model (a new entity, or one past the published block).
#[test]
fn per_object_history_skips_a_slot_without_history() {
    let Some(rig) = HistoryRig::new(3) else {
        eprintln!("SKIPPED (per_object_history_skips_a_slot_without_history): no wgpu adapter");
        return;
    };
    rig.source(1, &[u32::MAX, 0, u32::MAX]);
    rig.run(false);
    let records = rig.records();
    assert_eq!(
        records[0].previous_model,
        sentinel(0).to_cols_array_2d(),
        "slot 0 has no history and keeps the staged previous model"
    );
    assert_eq!(
        records[1].previous_model,
        published(0).to_cols_array_2d(),
        "slot 1 maps to published slot 0"
    );
    assert_eq!(
        records[2].previous_model,
        sentinel(2).to_cols_array_2d(),
        "slot 2 has no history and keeps the staged previous model"
    );
}

/// The frame after a reorder publishes the new order, so the next previous
/// pass is the identity again: the mapping is a one-frame bridge, not a
/// permanent mode.
#[test]
fn per_object_history_reorder_then_identity_next_frame() {
    let Some(rig) = HistoryRig::new(3) else {
        eprintln!("SKIPPED (per_object_history_reorder_then_identity_next_frame): no wgpu adapter");
        return;
    };
    rig.source(1, &[2, 0, 1]);
    rig.run(false);
    rig.run(true);
    rig.source(0, &[]);
    rig.run(false);
    let records = rig.records();
    for (slot, record) in records.iter().enumerate() {
        assert_eq!(
            record.previous_model,
            solved(slot as u32).to_cols_array_2d(),
            "slot {slot} reprojects from the re-aligned history"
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
