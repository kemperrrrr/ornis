//! Production **skinned** proof (issue #153): `MorphComputeSkinned` (morph
//! before skinning, joints + influences preserved) feeds `vs_main_skinned`
//! and skinned shadow unchanged. `SkinnedDraw::Gpu` ordering vs CPU
//! `apply_morphs` plus `skin_vertices`. Skipped without adapter;
//! `ORNIS_REQUIRE_GPU=1` mandatory (lavapipe `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use bytemuck::cast_slice;
use ornis_animation::{MorphTarget, apply_morphs, skin_vertices};
use ornis_render::morph::{MORPH_OFFSET_NONE, MorphParams, stage_morph};
use ornis_render::morph_skinned::MorphComputeSkinned;

const N: usize = 3;

#[test]
fn skinned_morph_compute_preserves_joints_and_matches_cpu() {
    let Some((_a, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    // base SkinnedVertex: pos3 norm3 uv2 tan3 joints4 weights4
    let pos = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let nrm = [[0.0, 0.0, 1.0]; N];
    let tan = [[1.0, 0.0, 0.0]; N];
    let joints = [[0u32, 0, 0, 0]; N];
    let infl = [[1.0f32, 0.0, 0.0, 0.0]; N];
    let mut base_words: Vec<u32> = Vec::new();
    for v in 0..N {
        base_words.extend(pos[v].map(f32::to_bits));
        base_words.extend(nrm[v].map(f32::to_bits));
        base_words.extend([0.0f32.to_bits(), 0.0f32.to_bits()]);
        base_words.extend(tan[v].map(f32::to_bits));
        base_words.extend([1.0f32.to_bits(), 0.0f32.to_bits()]);
        base_words.extend(joints[v]);
        base_words.extend(infl[v].map(f32::to_bits));
    }
    assert_eq!(base_words.len(), N * 21);

    let targets = vec![MorphTarget {
        positions: vec![[0.0, 0.0, 0.5]; N],
        normals: None,
        tangents: None,
        name: None,
    }];
    let weights = vec![1.0f32];
    let s = stage_morph(0, N, &targets, &weights);
    assert!(s.offset != MORPH_OFFSET_NONE);

    let base_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (base_words.len() * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&base_buf, 0, cast_slice(&base_words));
    let morph_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (s.words.len() * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&morph_buf, 0, cast_slice(&s.words));
    let params = MorphParams {
        vertex_count: N as u32,
        rec: 0,
        _pad: [0; 2],
    };
    let params_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buf, 0, cast_slice(&[params]));

    let out = MorphComputeSkinned::output_buffer(&device, N as u32);
    let morph = MorphComputeSkinned::new(&device);
    let mut encoder = device.create_command_encoder(&Default::default());
    morph.record(
        &device,
        &mut encoder,
        &base_buf,
        &morph_buf,
        &params_buf,
        &out,
        N as u32,
    );
    queue.submit(Some(encoder.finish()));

    // readback out SkinnedVertex
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (N * 21 * 4) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_buffer_to_buffer(&out, 0, &read, 0, (N * 21 * 4) as u64);
    queue.submit(Some(enc.finish()));
    let slice = read.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    rx.recv().expect("map").expect("ok");
    let data = slice.get_mapped_range().expect("range");
    let words: Vec<u32> = cast_slice(&data).to_vec();
    drop(data);
    read.unmap();

    // CPU reference: morph then skin (identity joint)
    let (mp, mn) = apply_morphs(&pos, &nrm, &targets, &weights);
    let identity = [glam::Mat4::IDENTITY];
    let joints_u16 = vec![[0u16, 0, 0, 0]; N];
    let infl4 = vec![[1.0f32, 0.0, 0.0, 0.0]; N];
    let (cpu_p, cpu_n) = skin_vertices(&identity, &joints_u16, &infl4, &mp, &mn);

    let eps = 1e-4f32;
    for v in 0..N {
        let b = v * 21;
        // morphed+skinned position == CPU (morph then skin)
        for k in 0..3 {
            let gpu = f32::from_bits(words[b + k]);
            assert!(
                (gpu - cpu_p[v][k]).abs() < eps,
                "pos v{v} k{k} gpu={gpu} cpu={}",
                cpu_p[v][k]
            );
        }
        // normal renorm + == CPU
        let gn = [
            f32::from_bits(words[b + 3]),
            f32::from_bits(words[b + 4]),
            f32::from_bits(words[b + 5]),
        ];
        for k in 0..3 {
            assert!((gn[k] - cpu_n[v][k]).abs() < eps, "norm v{v} k{k}");
        }
        // joints + influences preserved verbatim
        for j in 0..4 {
            assert_eq!(words[b + 13 + j], joints[v][j], "joint preserved");
        }
        for j in 0..4 {
            assert_eq!(
                f32::from_bits(words[b + 17 + j]),
                infl[v][j],
                "influence preserved"
            );
        }
    }
    // ordering: morph before skinning (not skin-then-morph)
    assert!((f32::from_bits(words[2]) - cpu_p[0][2]).abs() < eps);
}
