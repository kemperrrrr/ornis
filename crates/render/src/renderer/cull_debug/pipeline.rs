//! wgpu side of the culling debug overlay (#241): the two line pipelines
//! over the `ornis-gpu-cull-debug` artifacts, their bind groups, and the
//! per-frame buffers.

use wgpu::util::DeviceExt;

use super::shape::{DebugInstance, SPHERE_VERTICES};

/// Generated from `crates/gpu-cull-debug` (`vs_main`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const BOUNDS_WGSL: &str = include_str!("bounds_vertex_generated.wgsl");
/// Generated from `crates/gpu-cull-debug` (`vs_main_hidden`).
const HIDDEN_WGSL: &str = include_str!("hidden_vertex_generated.wgsl");
/// Generated from `crates/gpu-cull-debug` (`fs_main`).
const FRAGMENT_WGSL: &str = include_str!("fragment_generated.wgsl");

/// Bytes of one args word.
pub(super) const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
/// Byte offset of the instance count in `draw_indirect` args.
pub(super) const INSTANCE_COUNT_OFFSET: u64 = WORD_BYTES;
/// Words of `draw_indirect` args: vertex count, instance count, first
/// vertex, first instance.
const DRAW_ARGS_WORDS: usize = 4;

/// The overlay's pipelines for one colour target, and the buffers they
/// draw from.
pub(super) struct CullDebugGpu {
    /// Colour format and sample count the pipelines were built for.
    pub(super) key: (wgpu::TextureFormat, u32),
    /// Classified spheres and frustum edges.
    pub(super) bounds: wgpu::RenderPipeline,
    /// The spheres the Hi-Z test culled on the GPU, and its bind-group
    /// layout (camera, records, list); `None` on a device that reads fewer
    /// than two storage buffers in the vertex stage.
    hidden: Option<(wgpu::RenderPipeline, wgpu::BindGroupLayout)>,
    /// Group 0 of the bounds pipeline: the camera.
    pub(super) camera: wgpu::BindGroup,
    /// `draw_indirect` args of the hidden draw; the instance count is
    /// copied from the occlusion test's args each frame.
    pub(super) hidden_args: wgpu::Buffer,
}

impl CullDebugGpu {
    /// Both pipelines for a `key` colour target, reading `camera`.
    pub(super) fn new(
        device: &wgpu::Device,
        key: (wgpu::TextureFormat, u32),
        camera: &wgpu::Buffer,
    ) -> Self {
        let camera_layout = layout(device, "cull debug camera", &[uniform_entry()]);
        let fragment = module(device, "cull debug fragment", FRAGMENT_WGSL);
        let bounds_vertex = module(device, "cull debug bounds", BOUNDS_WGSL);
        let bounds = line_pipeline(
            device,
            (&camera_layout, &bounds_vertex, "vs_main"),
            (&fragment, key),
            &[Some(point_layout()), Some(instance_layout())],
        );
        let hidden = (device.limits().max_storage_buffers_in_vertex_stage >= HIDDEN_STORAGE)
            .then(|| hidden_pipeline(device, &fragment, key));
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cull debug camera"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        let args: [u32; DRAW_ARGS_WORDS] = [SPHERE_VERTICES, 0, 0, 0];
        let hidden_args = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cull debug hidden args"),
            contents: bytemuck::cast_slice(&args),
            usage: wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST,
        });
        Self {
            key,
            bounds,
            hidden,
            camera,
            hidden_args,
        }
    }

    /// The hidden pipeline and its group 0 over `camera`, the per-object
    /// `records` the test read, and its culled `list`; `None` without the
    /// pipeline.
    pub(super) fn hidden_draw(
        &self,
        device: &wgpu::Device,
        [camera, records, list]: [&wgpu::Buffer; 3],
    ) -> Option<(&wgpu::RenderPipeline, wgpu::BindGroup)> {
        let (pipeline, layout) = self.hidden.as_ref()?;
        let entry = |binding, buffer: &wgpu::Buffer| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cull debug hidden"),
            layout,
            entries: &[
                entry(0, camera),
                entry(STORAGE_RECORDS, records),
                entry(STORAGE_LIST, list),
            ],
        });
        Some((pipeline, group))
    }
}

/// Storage buffers the hidden vertex stage reads.
const HIDDEN_STORAGE: u32 = 2;

/// The hidden pipeline and its bind-group layout.
fn hidden_pipeline(
    device: &wgpu::Device,
    fragment: &wgpu::ShaderModule,
    key: (wgpu::TextureFormat, u32),
) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let group = layout(
        device,
        "cull debug hidden",
        &[
            uniform_entry(),
            storage_entry(STORAGE_RECORDS),
            storage_entry(STORAGE_LIST),
        ],
    );
    let vertex = module(device, "cull debug hidden", HIDDEN_WGSL);
    let pipeline = line_pipeline(
        device,
        (&group, &vertex, "vs_main_hidden"),
        (fragment, key),
        &[Some(point_layout())],
    );
    (pipeline, group)
}

/// Binding of the per-object records in the hidden group.
const STORAGE_RECORDS: u32 = 1;
/// Binding of the culled list in the hidden group.
const STORAGE_LIST: u32 = 2;

/// The camera uniform at binding 0 of the vertex stage.
fn uniform_entry() -> wgpu::BindGroupLayoutEntry {
    vertex_entry(0, wgpu::BufferBindingType::Uniform)
}

/// A read-only storage buffer at `binding` of the vertex stage.
fn storage_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    vertex_entry(
        binding,
        wgpu::BufferBindingType::Storage { read_only: true },
    )
}

/// A buffer of type `ty` at `binding` of the vertex stage.
fn vertex_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// A bind-group layout of `entries`.
fn layout(
    device: &wgpu::Device,
    label: &str,
    entries: &[wgpu::BindGroupLayoutEntry],
) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries,
    })
}

/// A WGSL shader module.
fn module(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// The unit-shape points: location 0, one `vec3` per vertex.
fn point_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<[f32; 3]>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRIBUTES,
    }
}

/// The [`DebugInstance`] records: the sphere at location 1, the colour at
/// location 2, one record per instance.
fn instance_layout() -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4];
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<DebugInstance>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATTRIBUTES,
    }
}

/// A line-list pipeline over one bind group, without depth: the overlay
/// draws over the composited frame.
fn line_pipeline(
    device: &wgpu::Device,
    (group, vertex, entry): (&wgpu::BindGroupLayout, &wgpu::ShaderModule, &str),
    (fragment, (format, sample_count)): (&wgpu::ShaderModule, (wgpu::TextureFormat, u32)),
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry),
        bind_group_layouts: &[Some(group)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(entry),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: vertex,
            entry_point: Some(entry),
            buffers,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fragment,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::LineList,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}
