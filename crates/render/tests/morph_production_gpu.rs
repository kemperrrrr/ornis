//! Production rewiring proof (issue #153): **`render::morph::MorphCompute`**
//! feeds the **shipped production `vs_main`** (classic g-buffer vertex,
//! `gbuffer_vertex()`, `VS_ENTRY`) and **shadow-style depth** — unchanged —
//! reading the compute-pre-pass output. Morph-before-skinning ordering and
//! `SkinnedDraw::Cpu` production path are covered in `morph_gpu` +
//! `crates/animation`. Skipped without a GPU adapter; `ORNIS_REQUIRE_GPU=1`
//! makes it mandatory (lavapipe `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
mod common;

use bytemuck::cast_slice;
use ornis_animation::{MorphTarget, apply_morphs};
use ornis_render::mesh::Vertex;
use ornis_render::morph::{MORPH_OFFSET_NONE, MorphCompute, MorphParams, stage_morph};
use ornis_render::renderer::{CameraUniform, MaterialIdx, PerObjectGpu};
use ornis_render::shaders::{gbuffer_generated, gbuffer_vertex};

const N: usize = 4;
const N_WORDS: usize = N * 13;

fn base_vertices() -> Vec<Vertex> {
    let pos = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    pos.iter()
        .map(|&p| Vertex {
            position: p,
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        })
        .collect()
}

fn morph_targets() -> Vec<MorphTarget> {
    vec![MorphTarget {
        positions: vec![[0.0, 0.0, 0.5]; N],
        normals: None,
        tangents: None,
        name: None,
    }]
}

fn per_object() -> PerObjectGpu {
    let mut po: PerObjectGpu = bytemuck::Zeroable::zeroed();
    let id = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    po.model = id;
    po.normal_matrix = id;
    po.previous_model = id;
    po.material_index = MaterialIdx::from_raw(0);
    po.motion_valid = 0;
    po
}

fn camera() -> CameraUniform {
    let mut cam: CameraUniform = bytemuck::Zeroable::zeroed();
    // simple ortho-ish: identity view_proj
    let id = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    cam.view_proj = id;
    cam.inv_view_proj = id;
    cam.previous_view_proj = id;
    cam.camera_pos = [0.0, 0.0, 1.0, 1.0];
    cam
}

fn storage(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    data: &[f32],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: ((data.len().max(1)) * 4) as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buf, 0, cast_slice(data));
    buf
}

fn staged_morph(targets: &[MorphTarget], weights: &[f32]) -> (Vec<f32>, u32) {
    let s = stage_morph(0, N, targets, weights);
    if s.offset == MORPH_OFFSET_NONE {
        (vec![0.0; 1], MORPH_OFFSET_NONE)
    } else {
        (s.words.clone(), 0)
    }
}

/// Renders shadow-style depth with production `vs_main`, returns readback depth.
fn render_shadow(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    vtx_buf: &wgpu::Buffer,
    camera_buf: &wgpu::Buffer,
    objects_buf: &wgpu::Buffer,
) -> Vec<f32> {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("shadow vs"),
        source: wgpu::ShaderSource::Wgsl(gbuffer_vertex().into()),
    });
    let storage_ro = wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: true },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let vis = wgpu::ShaderStages::VERTEX;
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: vis,
                ty: storage_ro,
                count: None,
            },
        ],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some(gbuffer_generated::VS_ENTRY),
            buffers: &[Some(Vertex::desc())],
            compilation_options: Default::default(),
        },
        fragment: None,
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: objects_buf.as_entire_binding(),
            },
        ],
    });

    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = depth.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.set_vertex_buffer(0, vtx_buf.slice(..));
        pass.draw(0..(N as u32), 0..1);
    }
    // readback depth
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 64 * 64 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &depth,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &read,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(64),
            },
        },
        wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
    );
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
    rx.recv().expect("map").expect("ok");
    let data = slice.get_mapped_range().expect("range");
    let f: Vec<f32> = cast_slice(&data).to_vec();
    drop(data);
    read.unmap();
    f
}

#[test]
fn morph_compute_then_production_vs_main_and_shadow() {
    let Some((_a, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let base = base_vertices();
    let targets = morph_targets();
    let weights = vec![1.0f32];

    // base Vertex storage buffer
    let base_bytes: Vec<f32> = base
        .iter()
        .flat_map(|v| {
            [
                v.position[0],
                v.position[1],
                v.position[2],
                v.normal[0],
                v.normal[1],
                v.normal[2],
                v.uv[0],
                v.uv[1],
                v.tangent[0],
                v.tangent[1],
                v.tangent[2],
                v.handedness[0],
                v.handedness[1],
            ]
        })
        .collect();
    let base_buf = storage(
        &device,
        &queue,
        "base_vtx",
        &base_bytes,
        wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
    );
    let camera_buf = storage(
        &device,
        &queue,
        "camera",
        &vec![0.0f32; 52],
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );
    queue.write_buffer(&camera_buf, 0, cast_slice(bytemuck::bytes_of(&camera())));
    let objects = [per_object()];
    let objects_buf = storage(
        &device,
        &queue,
        "objects",
        &vec![0.0f32; 52],
        wgpu::BufferUsages::STORAGE,
    );
    queue.write_buffer(&objects_buf, 0, bytemuck::cast_slice(&objects));

    // CPU reference (morphed world positions; identity model)
    let base_pos: Vec<[f32; 3]> = base.iter().map(|v| v.position).collect();
    let base_norm: Vec<[f32; 3]> = base.iter().map(|v| v.normal).collect();
    let (cpu_p, _cpu_n) = apply_morphs(&base_pos, &base_norm, &targets, &weights);
    assert!(
        cpu_p.iter().any(|p| (p[2] - 0.5).abs() < 1e-6),
        "morph applied in CPU ref"
    );

    // ── production compute pre-pass → production vs_main + shadow ──
    let (morph_words, rec) = staged_morph(&targets, &weights);
    let morph_buf = storage(
        &device,
        &queue,
        "morph",
        &morph_words,
        wgpu::BufferUsages::STORAGE,
    );
    let out = MorphCompute::output_buffer(&device, N as u32);
    let morph = MorphCompute::new(&device);
    let params = MorphParams {
        vertex_count: N as u32,
        rec,
        _pad: [0; 2],
    };
    let params_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&params_buf, 0, cast_slice(&[params]));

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

    let shadow_morphed = render_shadow(&device, &queue, &out, &camera_buf, &objects_buf);
    let shadow_base = render_shadow(&device, &queue, &base_buf, &camera_buf, &objects_buf);

    // shadow follows deformation: morphed depth differs from base
    assert_ne!(
        shadow_morphed, shadow_base,
        "shadow must follow morph deformation"
    );

    // ── weights-0 production path == base bit-for-bit (shadow) ──
    let (morph_words0, rec0) = staged_morph(&targets, &[0.0]);
    let morph_buf0 = storage(
        &device,
        &queue,
        "morph0",
        &morph_words0,
        wgpu::BufferUsages::STORAGE,
    );
    let out0 = MorphCompute::output_buffer(&device, N as u32);
    let params0 = MorphParams {
        vertex_count: N as u32,
        rec: rec0,
        _pad: [0; 2],
    };
    queue.write_buffer(&params_buf, 0, cast_slice(&[params0]));
    let mut enc0 = device.create_command_encoder(&Default::default());
    morph.record(
        &device,
        &mut enc0,
        &base_buf,
        &morph_buf0,
        &params_buf,
        &out0,
        N as u32,
    );
    queue.submit(Some(enc0.finish()));
    let shadow_zero = render_shadow(&device, &queue, &out0, &camera_buf, &objects_buf);
    assert_eq!(shadow_zero, shadow_base, "weights-0 morph output == base");
    let _ = N_WORDS;
    let _ = gbuffer_generated::VS_ENTRY;
}
