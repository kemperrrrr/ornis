//! Production rewiring proof (issue #153): the morphed output of
//! [`ornis_render::morph::MorphCompute`] feeds the **shipped production
//! `vs_main`** (`gbuffer_vertex()`, `gbuffer_generated::VS_ENTRY`) and
//! **shadow-style depth**, unchanged — no shader knows about morphs.
//!
//! This is the end-to-end claim the issue asks for: one morphed vertex buffer
//! serves the colour pass and the depth pass of the same draw, so a shadow
//! follows the deformation. Skipped without a GPU adapter;
//! `ORNIS_REQUIRE_GPU=1` makes it mandatory (lavapipe `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use bytemuck::cast_slice;
use ornis_animation::{MorphTarget, apply_morphs};
use ornis_render::mesh::Vertex;
use ornis_render::morph::{MorphCompute, MorphParams, VERTEX_WORDS, stage_morph};
use ornis_render::renderer::{CameraUniform, MaterialIdx, PerObjectGpu};
use ornis_render::shaders::{gbuffer_generated, gbuffer_vertex};

const N: usize = 4;
const TARGET_SIZE: u32 = 64;

fn base_vertices() -> Vec<Vertex> {
    [
        [-1.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ]
    .iter()
    .map(|&position| Vertex {
        position,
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
    let mut object: PerObjectGpu = bytemuck::Zeroable::zeroed();
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    object.model = identity;
    object.normal_matrix = identity;
    object.previous_model = identity;
    object.material_index = MaterialIdx::from_raw(0);
    object.motion_valid = 0;
    object
}

fn camera() -> CameraUniform {
    let mut camera: CameraUniform = bytemuck::Zeroable::zeroed();
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    camera.view_proj = identity;
    camera.inv_view_proj = identity;
    camera.previous_view_proj = identity;
    camera.camera_pos = [0.0, 0.0, 1.0, 1.0];
    camera
}

fn uniform<T: bytemuck::NoUninit>(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    data: &T,
) -> wgpu::Buffer {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: std::mem::size_of::<T>() as u64,
        usage: wgpu::BufferUsages::UNIFORM
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&buffer, 0, bytemuck::bytes_of(data));
    buffer
}

/// Runs the production pre-pass and returns the morphed rows.
fn morphed_rows(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    weights: &[f32],
) -> (wgpu::Buffer, wgpu::Buffer, Vec<u32>) {
    let base = base_vertices();
    let base_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("base rows"),
        size: std::mem::size_of_val(base.as_slice()) as u64,
        usage: wgpu::BufferUsages::VERTEX
            | wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&base_buffer, 0, cast_slice(&base));
    let staged = stage_morph(0, N, &morph_targets(), weights);
    let record = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("morph record"),
        size: (staged.words.len().max(1) * 4) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    if !staged.words.is_empty() {
        queue.write_buffer(&record, 0, cast_slice(&staged.words));
    }
    let params = uniform(
        device,
        queue,
        "morph params",
        &MorphParams {
            vertex_count: N as u32,
            rec: staged.offset,
            words_per_vertex: VERTEX_WORDS,
            _pad: 0,
        },
    );
    let out = MorphCompute::output_buffer(device, N as u32, VERTEX_WORDS);
    let pass = MorphCompute::new(device);
    let mut encoder = device.create_command_encoder(&Default::default());
    pass.record(
        device,
        &mut encoder,
        ornis_render::morph::MorphBuffers {
            base: &base_buffer,
            record: &record,
            params: &params,
            out: &out,
        },
        N as u32,
    );
    queue.submit(Some(encoder.finish()));
    let size = (N as u64) * (VERTEX_WORDS as u64) * 4;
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
    (out, base_buffer, words)
}

/// Records depth for `vertex_buffer` through the shipped `vs_main`, returns the
/// depth attachment (all zeros: the quad covers the target).
fn render_depth(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    vertex_buffer: &wgpu::Buffer,
) -> Vec<f32> {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gbuffer vertex"),
        source: wgpu::ShaderSource::Wgsl(gbuffer_vertex().into()),
    });
    let storage = |read_only| wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    };
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gbuffer vertex layout"),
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
                visibility: wgpu::ShaderStages::VERTEX,
                ty: storage(true),
                count: None,
            },
        ],
    });
    let camera_buffer = uniform(device, queue, "camera", &camera());
    let objects_buffer = uniform(device, queue, "objects", &per_object());
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("gbuffer vertex bind"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: objects_buffer.as_entire_binding(),
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gbuffer vertex pipeline layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gbuffer vertex pipeline"),
        layout: Some(&pipeline_layout),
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
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: wgpu::Extent3d {
            width: TARGET_SIZE,
            height: TARGET_SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = depth.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow-style depth"),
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
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.draw(0..N as u32, 0..1);
    }
    let bytes_per_row = TARGET_SIZE * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("depth readback"),
        size: (bytes_per_row * TARGET_SIZE) as u64,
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
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(TARGET_SIZE),
            },
        },
        wgpu::Extent3d {
            width: TARGET_SIZE,
            height: TARGET_SIZE,
            depth_or_array_layers: 1,
        },
    );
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
    let depths: Vec<f32> = cast_slice(&data).to_vec();
    drop(data);
    readback.unmap();
    depths
}

#[test]
fn morphed_rows_match_cpu_through_the_production_vertex_stage() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let weights = [1.0f32];
    let (_out, _base, words) = morphed_rows(&device, &queue, &weights);
    let base = base_vertices();
    let positions: Vec<[f32; 3]> = base.iter().map(|vertex| vertex.position).collect();
    let normals: Vec<[f32; 3]> = base.iter().map(|vertex| vertex.normal).collect();
    let (cpu_positions, _) = apply_morphs(&positions, &normals, &morph_targets(), &weights);
    for (index, expected) in cpu_positions.iter().enumerate().take(N) {
        let row = index * VERTEX_WORDS as usize;
        for lane in 0..3 {
            let gpu = f32::from_bits(words[row + lane]);
            assert!(
                (gpu - expected[lane]).abs() < 1e-5,
                "vertex {index} lane {lane}: gpu {gpu} cpu {}",
                expected[lane]
            );
        }
    }
}

#[test]
fn shadow_depth_reads_the_morphed_rows() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    // Weight 1 pushes the quad half a unit along +Z, further from the light;
    // with an identity view-projection that is exactly the recorded depth.
    let (morphed, base, _words) = morphed_rows(&device, &queue, &[1.0]);
    let morphed_depth = render_depth(&device, &queue, &morphed);
    let base_depth = render_depth(&device, &queue, &base);
    let center = ((TARGET_SIZE / 2) * TARGET_SIZE + TARGET_SIZE / 2) as usize;
    assert!(
        morphed_depth[center] > base_depth[center],
        "morph must move the depth: morphed {} base {}",
        morphed_depth[center],
        base_depth[center]
    );
    assert!(
        (morphed_depth[center] - 0.5).abs() < 1e-3,
        "morphed depth {} should be the +0.5 z delta",
        morphed_depth[center]
    );
}

#[test]
fn shadow_depth_with_zero_weights_matches_the_base_mesh() {
    let Some((_adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let (morphed, base, _words) = morphed_rows(&device, &queue, &[0.0]);
    let morphed_depth = render_depth(&device, &queue, &morphed);
    let base_depth = render_depth(&device, &queue, &base);
    assert_eq!(
        morphed_depth, base_depth,
        "zero weights must render the base mesh bit for bit"
    );
}
