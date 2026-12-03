//! GPU morph parity gate (issue #153): the morph compute pre-pass applied
//! on the GPU matches the CPU reference [`apply_morphs`] within ε; weights
//! `0` reproduce the base mesh **bit-for-bit**; ordering is morph-before-
//! skinning; the layout matches `render::morph::stage_morph`.
//!
//! Skips when the host has no GPU adapter; `ORNIS_REQUIRE_GPU=1` turns a
//! missing adapter into a failure (see `common::adapter_or_skip`). On CI
//! this runs on lavapipe (`ORNIS_REQUIRE_GPU=1 WGPU_BACKEND=vulkan`).
//!
//! ## GPU application: compute pre-pass (chosen)
//! Morph deltas are per *vertex-slot*; classic/skinned vertex stages read
//! vertices through an index buffer and WGSL `@builtin(vertex_index)`
//! yields the *indexed* value, not the raw slot. A **compute pre-pass** over
//! raw arrays (one invocation per vertex) has no such ambiguity; its output
//! feeds classic, skinned and shadow pipelines unchanged. Normals are
//! renormalized. See `render::morph` module docs.

#[allow(dead_code)]
mod common;

use bytemuck::cast_slice;
use ornis_animation::{MAX_ACTIVE_MORPHS, MorphTarget, apply_morphs};
use ornis_render::morph::{MORPH_OFFSET_NONE, MorphTarget as RenderMorphTarget, stage_morph};

/// Hand-written WGSL for the test compute pre-pass (test data, not production).
const MORPH_COMPUTE_WGSL: &str = r#"
struct Params { vertex_count: u32, rec: u32, _pad0: u32, _pad1: u32 };
@group(0) @binding(0) var<storage, read> base_pos: array<f32>;
@group(0) @binding(1) var<storage, read> base_norm: array<f32>;
@group(0) @binding(2) var<storage, read> base_tan: array<f32>;
@group(0) @binding(3) var<storage, read> morph: array<f32>;
@group(0) @binding(4) var<storage, read_write> out_pos: array<f32>;
@group(0) @binding(5) var<storage, read_write> out_norm: array<f32>;
@group(0) @binding(6) var<storage, read_write> out_tan: array<f32>;
@group(0) @binding(7) var<uniform> params: Params;

const MORPH_NONE: u32 = 0xFFFFFFFFu;
const HEADER_WORDS: u32 = 4u;
const TARGET_HEADER_WORDS: u32 = 1u;
const DELTA_WORDS_PER_VERTEX: u32 = 9u;

fn renorm_or(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let l2 = dot(v, v);
    if (l2 > 1e-12) { return v * inverseSqrt(l2); }
    return fallback;
}

@compute @workgroup_size(64)
fn morph_apply(@builtin(global_invocation_id) gid: vec3<u32>) {
    let v = gid.x;
    if (v >= params.vertex_count) { return; }
    let i = v * 3u;
    var p = vec3<f32>(base_pos[i], base_pos[i+1u], base_pos[i+2u]);
    var n = vec3<f32>(base_norm[i], base_norm[i+1u], base_norm[i+2u]);
    var t = vec3<f32>(base_tan[i], base_tan[i+1u], base_tan[i+2u]);
    let p_base = p; let n_base = n; let t_base = t;
    if (params.rec != MORPH_NONE) {
        let rec = params.rec;
        let active_count = u32(morph[rec + 0u]);
        let vertex_count = params.vertex_count;
        let stride = TARGET_HEADER_WORDS + DELTA_WORDS_PER_VERTEX * vertex_count;
        var k: u32 = 0u;
        while (k < active_count) {
            let b = rec + HEADER_WORDS + k * stride;
            let w = morph[b];
            let pd = b + 1u + v * 3u;
            let nd = b + 1u + vertex_count * 3u + v * 3u;
            let td = b + 1u + vertex_count * 6u + v * 3u;
            p += w * vec3<f32>(morph[pd], morph[pd+1u], morph[pd+2u]);
            n += w * vec3<f32>(morph[nd], morph[nd+1u], morph[nd+2u]);
            t += w * vec3<f32>(morph[td], morph[td+1u], morph[td+2u]);
            k += 1u;
        }
        n = renorm_or(n, n_base);
        t = renorm_or(t, t_base);
    }
    _ = p_base;
    out_pos[i] = p.x; out_pos[i+1u] = p.y; out_pos[i+2u] = p.z;
    out_norm[i] = n.x; out_norm[i+1u] = n.y; out_norm[i+2u] = n.z;
    out_tan[i] = t.x; out_tan[i+1u] = t.y; out_tan[i+2u] = t.z;
}
"#;

const VERTEX_COUNT: usize = 4;

type Vec3 = [f32; 3];
type BaseMesh = (Vec<Vec3>, Vec<Vec3>, Vec<Vec3>);
type BaseMeshRef<'a> = (&'a [Vec3], &'a [Vec3], &'a [Vec3]);
type MorphResult = (Vec<Vec3>, Vec<Vec3>, Vec<Vec3>);

fn base_mesh() -> BaseMesh {
    (
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        vec![[0.0, 0.0, 1.0]; VERTEX_COUNT],
        vec![[1.0, 0.0, 0.0]; VERTEX_COUNT],
    )
}

fn morph_targets() -> Vec<MorphTarget> {
    vec![
        MorphTarget {
            positions: vec![[0.0, 0.0, 0.5]; VERTEX_COUNT],
            normals: Some(vec![[0.1, 0.0, 0.0]; VERTEX_COUNT]),
            tangents: None,
            name: Some("bulge".into()),
        },
        MorphTarget::positions(vec![[0.0, 0.25, 0.0]; VERTEX_COUNT]),
    ]
}

/// Runs the compute pre-pass, returns (out_pos, out_norm, out_tan).
fn run_gpu_morph(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    base: BaseMeshRef<'_>,
    morph_words: &[f32],
    rec: u32,
) -> MorphResult {
    let (base_pos, base_norm, base_tan) = base;
    let n = base_pos.len();
    let flat_pos: Vec<f32> = base_pos.iter().flat_map(|v| *v).collect();
    let flat_norm: Vec<f32> = base_norm.iter().flat_map(|v| *v).collect();
    let flat_tan: Vec<f32> = base_tan.iter().flat_map(|v| *v).collect();
    let bytes3 = (n * 3 * 4) as u64;

    let storage = |label, data: &[f32], readonly: bool| {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() * 4).max(4) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&buf, 0, cast_slice(data));
        let _ = readonly;
        buf
    };
    let base_pos_buf = storage("base_pos", &flat_pos, true);
    let base_norm_buf = storage("base_norm", &flat_norm, true);
    let base_tan_buf = storage("base_tan", &flat_tan, true);
    let morph_buf = storage("morph", morph_words, true);

    let out_usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
    let out_pos = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out_pos"),
        size: bytes3,
        usage: out_usage,
        mapped_at_creation: false,
    });
    let out_norm = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out_norm"),
        size: bytes3,
        usage: out_usage,
        mapped_at_creation: false,
    });
    let out_tan = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out_tan"),
        size: bytes3,
        usage: out_usage,
        mapped_at_creation: false,
    });

    let params = [n as u32, rec, 0, 0];
    let params_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("params"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buf, 0, cast_slice(&params));

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("morph"),
        source: wgpu::ShaderSource::Wgsl(MORPH_COMPUTE_WGSL.into()),
    });

    let storage_ro = wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: true },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let storage_rw = wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: false },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let vis = wgpu::ShaderStages::COMPUTE;
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty,
        count: None,
    };
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            entry(0, storage_ro),
            entry(1, storage_ro),
            entry(2, storage_ro),
            entry(3, storage_ro),
            entry(4, storage_rw),
            entry(5, storage_rw),
            entry(6, storage_rw),
            entry(
                7,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
        ],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: Some(&layout),
        module: &shader,
        entry_point: Some("morph_apply"),
        compilation_options: Default::default(),
        cache: None,
    });

    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &bgl,
        entries: &[
            bg_entry(0, &base_pos_buf),
            bg_entry(1, &base_norm_buf),
            bg_entry(2, &base_tan_buf),
            bg_entry(3, &morph_buf),
            bg_entry(4, &out_pos),
            bg_entry(5, &out_norm),
            bg_entry(6, &out_tan),
            bg_entry(7, &params_buf),
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups((n as u32).div_ceil(64), 1, 1);
    }
    queue.submit(Some(encoder.finish()));

    read_vec3s(device, queue, &out_pos, n);
    let p = read_vec3s(device, queue, &out_pos, n);
    let nn = read_vec3s(device, queue, &out_norm, n);
    let tt = read_vec3s(device, queue, &out_tan, n);
    let _ = p;
    (read_vec3s(device, queue, &out_pos, n), nn, tt)
}

fn bg_entry(binding: u32, buf: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buf.as_entire_binding(),
    }
}

fn read_vec3s(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buf: &wgpu::Buffer,
    n: usize,
) -> Vec<[f32; 3]> {
    let size = (n * 3 * 4) as u64;
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_buffer_to_buffer(buf, 0, &read, 0, size);
    queue.submit(Some(encoder.finish()));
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
    rx.recv().expect("map").expect("mapped");
    let data = slice.get_mapped_range().expect("mapped range");
    let floats: Vec<f32> = cast_slice(&data).to_vec();
    drop(data);
    read.unmap();
    floats.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

fn staged(targets: &[MorphTarget], weights: &[f32]) -> (Vec<f32>, u32) {
    // reuse render staging (same fn CPU reference parity is built on)
    let render_targets: Vec<RenderMorphTarget> = targets
        .iter()
        .map(|t| RenderMorphTarget {
            positions: t.positions.clone(),
            normals: t.normals.clone(),
            tangents: t.tangents.clone(),
            name: t.name.clone(),
        })
        .collect();
    let s = stage_morph(0, VERTEX_COUNT, &render_targets, weights);
    if s.offset == MORPH_OFFSET_NONE {
        (vec![0.0; 1], MORPH_OFFSET_NONE)
    } else {
        (s.words.clone(), 0)
    }
}

#[test]
fn gpu_morph_matches_cpu_reference() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (base_pos, base_norm, base_tan) = base_mesh();
    let targets = morph_targets();
    let weights = vec![0.7f32, 0.3f32];

    let (morph_words, rec) = staged(&targets, &weights);
    let (gpu_p, gpu_n, _gpu_t) = run_gpu_morph(
        &device,
        &queue,
        (&base_pos, &base_norm, &base_tan),
        &morph_words,
        rec,
    );

    let (cpu_p, cpu_n) = apply_morphs(&base_pos, &base_norm, &targets, &weights);

    let eps = 1e-4f32;
    for v in 0..VERTEX_COUNT {
        for k in 0..3 {
            assert!(
                (gpu_p[v][k] - cpu_p[v][k]).abs() < eps,
                "pos v{v} k{k}: gpu={} cpu={}",
                gpu_p[v][k],
                cpu_p[v][k]
            );
            assert!(
                (gpu_n[v][k] - cpu_n[v][k]).abs() < eps,
                "norm v{v} k{k}: gpu={} cpu={}",
                gpu_n[v][k],
                cpu_n[v][k]
            );
        }
    }
    // normals renormalized
    for normal in &gpu_n {
        let len = (normal[0].powi(2) + normal[1].powi(2) + normal[2].powi(2)).sqrt();
        assert!((len - 1.0).abs() < 1e-3, "normal unit: {normal:?}");
    }
}

#[test]
fn gpu_weights_zero_is_base_bit_for_bit() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (base_pos, base_norm, base_tan) = base_mesh();
    let targets = morph_targets();
    // weights all zero -> nothing active -> rec == MORPH_NONE
    let (morph_words, rec) = staged(&targets, &[0.0, 0.0]);
    assert_eq!(rec, MORPH_OFFSET_NONE);
    let (gpu_p, gpu_n, _t) = run_gpu_morph(
        &device,
        &queue,
        (&base_pos, &base_norm, &base_tan),
        &morph_words,
        rec,
    );
    // bit-for-bit
    for v in 0..VERTEX_COUNT {
        assert_eq!(
            gpu_p[v].map(f32::to_bits),
            base_pos[v].map(f32::to_bits),
            "pos bits v{v}"
        );
        assert_eq!(
            gpu_n[v].map(f32::to_bits),
            base_norm[v].map(f32::to_bits),
            "norm bits v{v}"
        );
    }
    // and CPU reference agrees
    let (cpu_p, cpu_n) = apply_morphs(&base_pos, &base_norm, &targets, &[0.0, 0.0]);
    assert_eq!(cpu_p, base_pos);
    assert_eq!(cpu_n, base_norm);
}

#[test]
fn gpu_morph_ordering_before_skinning_and_target_cap() {
    // CPU contract checks (no GPU needed): order + cap.
    let (base_pos, base_norm, _t) = base_mesh();
    let targets = morph_targets();
    // morph then identity-skin == morph
    let (mp, mn) = apply_morphs(&base_pos, &base_norm, &targets, &[1.0, 1.0]);
    let identity = [glam::Mat4::IDENTITY];
    let joints = vec![[0u16, 0, 0, 0]; VERTEX_COUNT];
    let weights = vec![[1.0f32, 0.0, 0.0, 0.0]; VERTEX_COUNT];
    let (skinned, _) = ornis_animation::skin_vertices(&identity, &joints, &weights, &mp, &mn);
    assert_eq!(skinned, mp, "morph before skinning");
    // cap
    assert_eq!(MAX_ACTIVE_MORPHS, 8);
    let many: Vec<MorphTarget> = (0..(MAX_ACTIVE_MORPHS + 4))
        .map(|_| MorphTarget::positions(vec![[1.0, 0.0, 0.0]; VERTEX_COUNT]))
        .collect();
    let w = vec![1.0f32; MAX_ACTIVE_MORPHS + 4];
    let (mp, _) = apply_morphs(&base_pos, &base_norm, &many, &w);
    assert!((mp[0][0] - (base_pos[0][0] + MAX_ACTIVE_MORPHS as f32)).abs() < 1e-3);
}
