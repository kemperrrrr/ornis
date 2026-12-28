//! GPU morph parity gate (issue #153): the production compute pre-pass
//! ([`ornis_render::morph::MorphCompute`], translated from `ornis-gpu-morph`)
//! matches the CPU reference [`apply_morphs`] within ε; weights `0` reproduce
//! the base rows **bit-for-bit**; a skinned row keeps its joints and influence
//! weights; the row width is a dispatch parameter, not a shader constant.
//!
//! Skips when the host has no GPU adapter; `ORNIS_REQUIRE_GPU=1` turns a
//! missing adapter into a failure (see `common::adapter_or_skip`). On CI this
//! runs on lavapipe (`ORNIS_REQUIRE_GPU=1 WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use bytemuck::cast_slice;
use ornis_animation::{MAX_ACTIVE_MORPHS, MorphTarget, apply_morphs};
use ornis_render::mesh::Vertex;
use ornis_render::morph::{
    MORPH_ACTIVE_COUNT_WORD, MORPH_HEADER_WORDS, MORPH_OFFSET_NONE, MORPH_TARGET_HEADER_WORDS,
    MORPH_VERTEX_COUNT_WORD, MorphCompute, MorphParams, SKINNED_VERTEX_WORDS, VERTEX_WORDS,
    stage_morph,
};

const N: usize = 4;

fn base_vertices() -> Vec<Vertex> {
    [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ]
    .iter()
    .map(|&position| Vertex {
        position,
        normal: [0.0, 0.0, 1.0],
        uv: [0.25, 0.75],
        tangent: [1.0, 0.0, 0.0],
        handedness: [1.0, 0.0],
    })
    .collect()
}

/// `SkinnedVertex` rows as `u32` words (pos, normal, uv, tangent, handedness,
/// joints, weights), the layout `vs_main_skinned` reads.
fn base_skinned_words() -> Vec<u32> {
    let mut words = Vec::new();
    for (index, vertex) in base_vertices().iter().enumerate() {
        words.extend(vertex.position.map(f32::to_bits));
        words.extend(vertex.normal.map(f32::to_bits));
        words.extend(vertex.uv.map(f32::to_bits));
        words.extend(vertex.tangent.map(f32::to_bits));
        words.extend(vertex.handedness.map(f32::to_bits));
        words.extend([index as u32, 0, 0, 0]);
        words.extend([1.0f32, 0.0, 0.0, 0.0].map(f32::to_bits));
    }
    words
}

fn targets() -> Vec<MorphTarget> {
    vec![
        MorphTarget {
            positions: vec![[0.0, 0.0, 0.5]; N],
            normals: Some(vec![[0.1, 0.0, 0.0]; N]),
            tangents: None,
            name: Some("bulge".into()),
        },
        MorphTarget::positions(vec![[0.0, 0.25, 0.0]; N]),
    ]
}

fn upload(device: &wgpu::Device, queue: &wgpu::Queue, label: &str, bytes: &[u8]) -> wgpu::Buffer {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (bytes.len() as u64).max(4),
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::VERTEX
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, bytes);
    buffer
}

/// Runs the production pre-pass over `base_bytes` and returns the output words.
fn run_prepass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    base_bytes: &[u8],
    targets: &[MorphTarget],
    weights: &[f32],
    words: u32,
) -> Vec<u32> {
    let base = upload(device, queue, "base rows", base_bytes);
    let staged = stage_morph(0, N, targets, weights);
    let record_bytes = if staged.words.is_empty() {
        vec![0u8; 4]
    } else {
        bytemuck::cast_slice(&staged.words).to_vec()
    };
    let record = upload(device, queue, "morph record", &record_bytes);
    let params = MorphParams {
        vertex_count: N as u32,
        rec: staged.offset,
        words_per_vertex: words,
        _pad: 0,
    };
    let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("morph params"),
        size: std::mem::size_of::<MorphParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buffer, 0, bytemuck::bytes_of(&params));
    let out = MorphCompute::output_buffer(device, N as u32, words);
    let pass = MorphCompute::new(device);
    let mut encoder = device.create_command_encoder(&Default::default());
    pass.record(
        device,
        &mut encoder,
        ornis_render::morph::MorphBuffers {
            base: &base,
            record: &record,
            params: &params_buffer,
            out: &out,
        },
        N as u32,
    );
    queue.submit(Some(encoder.finish()));

    let size = (N as u64) * (words as u64) * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("morph readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(&out, 0, &readback, 0, size);
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    rx.recv().expect("map").expect("mapped");
    let data = slice.get_mapped_range().expect("mapped range");
    let words: Vec<u32> = cast_slice(&data).to_vec();
    drop(data);
    readback.unmap();
    words
}

/// `(position, normal, tangent)` of row `index` in a classic (11-word) output.
fn classic_row(words: &[u32], index: usize) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let base = index * VERTEX_WORDS as usize;
    let lane = |offset: usize| f32::from_bits(words[base + offset]);
    (
        [lane(0), lane(1), lane(2)],
        [lane(3), lane(4), lane(5)],
        [lane(8), lane(9), lane(10)],
    )
}

#[test]
fn gpu_morph_matches_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let base = base_vertices();
    let weights = [0.7f32, 0.3f32];
    let words = run_prepass(
        &device,
        &queue,
        bytemuck::cast_slice(&base),
        &targets(),
        &weights,
        VERTEX_WORDS,
    );
    let positions: Vec<[f32; 3]> = base.iter().map(|vertex| vertex.position).collect();
    let normals: Vec<[f32; 3]> = base.iter().map(|vertex| vertex.normal).collect();
    let (cpu_positions, cpu_normals) = apply_morphs(&positions, &normals, &targets(), &weights);
    for index in 0..N {
        let (position, normal, _tangent) = classic_row(&words, index);
        for lane in 0..3 {
            assert!(
                (position[lane] - cpu_positions[index][lane]).abs() < 1e-5,
                "position v{index} lane {lane}: gpu {} cpu {}",
                position[lane],
                cpu_positions[index][lane]
            );
            assert!(
                (normal[lane] - cpu_normals[index][lane]).abs() < 1e-5,
                "normal v{index} lane {lane}: gpu {} cpu {}",
                normal[lane],
                cpu_normals[index][lane]
            );
        }
        // Normals come back renormalized; the CPU reference does the same.
        let length = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
        assert!((length - 1.0).abs() < 1e-4, "normal not unit: {normal:?}");
    }
    // UVs are not morph targets: they ride through unchanged.
    let first_uv = (f32::from_bits(words[6]), f32::from_bits(words[7]));
    assert_eq!(first_uv, (0.25, 0.75));
}

#[test]
fn gpu_weights_zero_is_base_bit_for_bit() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let base = base_vertices();
    let base_words: Vec<u32> = bytemuck::cast_slice::<Vertex, u8>(&base)
        .chunks_exact(4)
        .map(|word| u32::from_ne_bytes([word[0], word[1], word[2], word[3]]))
        .collect();
    // All weights zero: nothing active, so the record is the sentinel.
    let staged = stage_morph(0, N, &targets(), &[0.0, 0.0]);
    assert_eq!(staged.offset, MORPH_OFFSET_NONE);
    let words = run_prepass(
        &device,
        &queue,
        bytemuck::cast_slice(&base),
        &targets(),
        &[0.0, 0.0],
        VERTEX_WORDS,
    );
    assert_eq!(words, base_words, "weights 0 must copy rows bit for bit");
}

#[test]
fn gpu_skinned_rows_keep_joints_and_influence_weights() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let base_words = base_skinned_words();
    let weights = [1.0f32, 0.0];
    let out = run_prepass(
        &device,
        &queue,
        bytemuck::cast_slice(&base_words),
        &targets(),
        &weights,
        SKINNED_VERTEX_WORDS,
    );
    let stride = SKINNED_VERTEX_WORDS as usize;
    for index in 0..N {
        let row = index * stride;
        let word = |offset: usize| f32::from_bits(out[row + offset]);
        // Position takes the delta; joints and influence weights are copied.
        // The skinned row is position3 + normal3 + uv2 + tangent3 + handedness2
        // + joints4 + weights4, so the joints start at word 13 and the
        // influence weights at word 17.
        assert!((word(2) - 0.5).abs() < 1e-5, "morphed z");
        assert_eq!(out[row + 13] as usize, index, "joint index preserved");
        assert_eq!(word(17), 1.0, "influence weight preserved");
        assert_eq!(word(18), 0.0, "influence weight preserved");
        assert_eq!(
            &out[row + 11..row + stride],
            &base_words[row + 11..row + stride],
            "the tail after the morphed prefix is a verbatim copy"
        );
    }
}

#[test]
fn gpu_does_not_apply_more_than_the_cap() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let base = base_vertices();
    // One more target than the cap, all weight 1, all the same +X delta.
    let many: Vec<MorphTarget> = (0..(MAX_ACTIVE_MORPHS + 4))
        .map(|_| MorphTarget::positions(vec![[1.0, 0.0, 0.0]; N]))
        .collect();
    let weights = vec![1.0f32; many.len()];
    let staged = stage_morph(0, N, &many, &weights);
    assert_eq!(
        staged.words[MORPH_ACTIVE_COUNT_WORD as usize] as usize, MAX_ACTIVE_MORPHS,
        "record header names the clamped count"
    );
    assert_eq!(staged.words[MORPH_VERTEX_COUNT_WORD as usize], N as u32);
    assert_eq!(
        staged.words.len(),
        MORPH_HEADER_WORDS as usize
            + MAX_ACTIVE_MORPHS * (MORPH_TARGET_HEADER_WORDS as usize + 9 * N)
    );
    let out = run_prepass(
        &device,
        &queue,
        bytemuck::cast_slice(&base),
        &many,
        &weights,
        VERTEX_WORDS,
    );
    let (position, _, _) = classic_row(&out, 0);
    assert!(
        (position[0] - MAX_ACTIVE_MORPHS as f32).abs() < 1e-4,
        "capped sum, got {}",
        position[0]
    );
}
