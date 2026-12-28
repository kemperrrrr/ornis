//! GPU attachment palette and ragdoll hand-off checks.

use ornis_animation::{
    IK_ATTACH_LOCAL, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET, IK_NODE_WORDS,
    IK_ROOT_META_WORDS,
};
use ornis_core::Entity;
use ornis_render_core::{PerObjectGpu, gpu_test};

use super::*;
use crate::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

fn build_attach_entry(delta: glam::Mat4) -> IkEntry {
    let mut roots = vec![0u32; IK_ROOT_META_WORDS as usize];
    roots[META_MODELS_OFFSET as usize] = 0;
    roots[META_NODE_OFFSET as usize] = 0;
    roots[META_NODE_COUNT as usize] = 1;
    let attach_at = IK_NODE_WORDS as usize;
    let mut nodes = vec![0u32; (IK_NODE_WORDS + IK_ATTACH_WORDS) as usize];
    nodes[IK_NODE_ATTACH_OFFSET as usize] = IK_NODE_WORDS;
    nodes[IK_NODE_ATTACH_COUNT as usize] = 1;
    for (word, value) in delta.to_cols_array().iter().enumerate() {
        nodes[attach_at + IK_ATTACH_LOCAL as usize + word] = value.to_bits();
    }
    IkEntry {
        roots,
        nodes,
        scratch_words: IK_NODE_WORDS + IK_ATTACH_WORDS,
        root_count: 1,
        root: Entity::new(1),
        ..Default::default()
    }
}

#[test]
fn attach_pass_composes_the_node_delta_into_the_palette() {
    let Ok((device, queue)) = gpu_test::device(wgpu::Features::empty(), false) else {
        eprintln!(
            "SKIPPED (attach_pass_composes_the_node_delta_into_the_palette): no wgpu adapter"
        );
        return;
    };
    // One root, one node, one attached object drawing through palette
    // slot 0 with two joints. The attach local is the correction; the
    // main pass would have stored `node_global · correction` there.
    let delta = glam::Mat4::from_rotation_translation(
        glam::Quat::from_rotation_z(0.3),
        glam::Vec3::new(1.0, 2.0, 3.0),
    );
    let entry = build_attach_entry(delta);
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
    let descriptor = wgpu::BufferDescriptor {
        label: Some("attach pass palette"),
        size: PALETTE_BYTE_SIZE as u64,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    };
    let palette = device.create_buffer(&descriptor);
    let mut bytes = vec![0u8; PALETTE_BYTE_SIZE];
    for (index, matrix) in initial.iter().enumerate() {
        let at = index * std::mem::size_of::<SkinJoint>();
        bytes[at..at + MATRIX_BYTES as usize]
            .copy_from_slice(bytemuck::cast_slice(&matrix.to_cols_array()));
    }
    queue.write_buffer(&palette, 0, &bytes);
    let per_object = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("attach pass per-object"),
        size: std::mem::size_of::<PerObjectGpu>() as u64,
        usage: wgpu::BufferUsages::STORAGE,
        ..descriptor
    });
    let compute = IkCompute::new(&device);
    let mut encoder = device.create_command_encoder(&Default::default());
    compute.record_attach(&device, &mut encoder, &draw, &palette, &per_object);
    queue.submit(Some(encoder.finish()));
    let raw = gpu_test::read_bytes_back(&device, &queue, &palette, PALETTE_BYTE_SIZE as u64)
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
