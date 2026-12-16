//! wgpu side of the debug draw overlay (#163): the line pipelines over the
//! `ornis-gpu-debug-draw` artifacts, the camera bind group and the
//! per-frame interleaved vertex layout.

use wgpu::util::DeviceExt;

use crate::debug_draw::{DebugDepth, DebugLine};

/// Generated from `crates/gpu-debug-draw` (`vs_main`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const VERTEX_WGSL: &str = include_str!("vertex_generated.wgsl");
/// Generated from `crates/gpu-debug-draw` (`fs_main`).
const FRAGMENT_WGSL: &str = include_str!("fragment_generated.wgsl");

/// Depth format of the opaque depth view the tested half reads.
pub(super) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Floats per interleaved debug vertex: position `xyz` then color `rgba`.
const VERTEX_FLOATS: usize = 7;

/// One interleaved line vertex: world position plus linear RGBA color.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct DebugVertex {
    position: [f32; 3],
    color: [f32; 4],
}

impl DebugVertex {
    /// The start and end vertices of `line`.
    fn of(line: &DebugLine) -> [Self; 2] {
        let vertex = |position: glam::Vec3| Self {
            position: position.to_array(),
            color: line.color,
        };
        [vertex(line.from), vertex(line.to)]
    }
}

/// The vertices of `lines`, depth-tested ones first (only when
/// `depth_available`), plus how many vertices belong to that first half.
pub(super) fn debug_vertices(
    lines: &[DebugLine],
    depth_available: bool,
) -> (Vec<DebugVertex>, u32) {
    let mut vertices: Vec<DebugVertex> = depth_available
        .then(|| vertices_of(lines, DebugDepth::Tested))
        .into_iter()
        .flatten()
        .collect();
    let depth_vertices = vertices.len() as u32;
    vertices.extend(vertices_of(lines, DebugDepth::Always));
    (vertices, depth_vertices)
}

/// Every vertex of the `lines` drawn with `depth`.
fn vertices_of(lines: &[DebugLine], depth: DebugDepth) -> impl Iterator<Item = DebugVertex> + '_ {
    lines
        .iter()
        .filter(move |line| line.depth == depth)
        .flat_map(DebugVertex::of)
}

/// The pipelines and camera binding for one target format/sample count.
pub(super) struct DebugDrawGpu {
    /// Color format and sample count the pipelines were built for.
    pub(super) key: (wgpu::TextureFormat, u32),
    /// Depth-tested pipeline; `None` when the target is multisampled (no
    /// single-sample depth view exists to test against).
    depth_tested: Option<wgpu::RenderPipeline>,
    /// Over-everything pipeline in a pass without a depth attachment.
    always: wgpu::RenderPipeline,
    /// Over-everything pipeline in the depth-attached pass (compare
    /// `Always`): a pass with a depth attachment only accepts pipelines
    /// declaring the same depth format.
    always_in_depth: Option<wgpu::RenderPipeline>,
    /// Group 0: the frame camera.
    camera: wgpu::BindGroup,
}

/// The vertex data and attachments of one debug line draw.
pub(super) struct LineBatch<'a> {
    /// Color target the lines draw into.
    pub(super) target: &'a wgpu::TextureView,
    /// Opaque depth view, when the target is single-sample.
    pub(super) depth: Option<&'a wgpu::TextureView>,
    /// Interleaved line vertices.
    pub(super) vertices: &'a [DebugVertex],
    /// Vertices at the front that need the depth test.
    pub(super) depth_vertices: u32,
}

/// The shader-visible inputs a line pipeline is built over.
struct LineTargets<'a> {
    /// Group 0: the camera uniform.
    camera: &'a wgpu::BindGroupLayout,
    /// Debug line vertex module.
    vertex: &'a wgpu::ShaderModule,
    /// Debug line fragment module.
    fragment: &'a wgpu::ShaderModule,
    /// Color target format.
    format: wgpu::TextureFormat,
    /// Color target sample count.
    sample_count: u32,
}

impl DebugDrawGpu {
    /// Builds the pipelines for `key`, reading the renderer's `camera`.
    pub(super) fn new(
        device: &wgpu::Device,
        key: (wgpu::TextureFormat, u32),
        camera: &wgpu::Buffer,
    ) -> Self {
        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("debug draw camera"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let vertex = shader_module(device, "debug draw vertex", VERTEX_WGSL);
        let fragment = shader_module(device, "debug draw fragment", FRAGMENT_WGSL);
        let targets = LineTargets {
            camera: &camera_layout,
            vertex: &vertex,
            fragment: &fragment,
            format: key.0,
            sample_count: key.1,
        };
        let pipeline = |label: &str, depth: Option<wgpu::DepthStencilState>| {
            line_pipeline(device, label, &targets, depth)
        };
        let always = pipeline("debug draw", None);
        let depth_tested = (key.1 == 1).then(|| {
            pipeline(
                "debug draw depth",
                Some(depth_state(wgpu::CompareFunction::LessEqual)),
            )
        });
        let always_in_depth = (key.1 == 1).then(|| {
            pipeline(
                "debug draw depth always",
                Some(depth_state(wgpu::CompareFunction::Always)),
            )
        });
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("debug draw camera"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        Self {
            key,
            depth_tested,
            always,
            always_in_depth,
            camera,
        }
    }

    /// Records the line draw; an empty batch records no pass.
    pub(super) fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        batch: &LineBatch<'_>,
    ) {
        if batch.vertices.is_empty() {
            return;
        }
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("debug draw vertices"),
            contents: bytemuck::cast_slice(batch.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("debug draw pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: batch.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: batch.depth.map(|view| {
                wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_vertex_buffer(0, buffer.slice(..));
        if let Some(tested) = self
            .depth_tested
            .as_ref()
            .filter(|_| batch.depth_vertices > 0)
        {
            pass.set_pipeline(tested);
            pass.set_bind_group(0, &self.camera, &[]);
            pass.draw(0..batch.depth_vertices, 0..1);
        }
        if batch.depth_vertices < batch.vertices.len() as u32 {
            let pipeline = batch
                .depth
                .and(self.always_in_depth.as_ref())
                .unwrap_or(&self.always);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.camera, &[]);
            pass.draw(batch.depth_vertices..batch.vertices.len() as u32, 0..1);
        }
    }
}

/// Depth attachment state of the tested pipelines: the pass's format, no
/// depth writes, `compare` decides which fragments survive.
fn depth_state(compare: wgpu::CompareFunction) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(false),
        depth_compare: Some(compare),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}

/// A WGSL shader module.
fn shader_module(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// The line-list pipeline over one camera bind group, optionally with a
/// depth attachment state (tested or compare-always, no depth writes).
fn line_pipeline(
    device: &wgpu::Device,
    label: &str,
    targets: &LineTargets<'_>,
    depth: Option<wgpu::DepthStencilState>,
) -> wgpu::RenderPipeline {
    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4];
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(targets.camera)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: targets.vertex,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: (VERTEX_FLOATS * std::mem::size_of::<f32>()) as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &ATTRIBUTES,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: targets.fragment,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: targets.format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::LineList,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: depth,
        multisample: wgpu::MultisampleState {
            count: targets.sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    /// Vertices of one line.
    const LINE_VERTICES: u32 = 2;

    #[test]
    fn a_line_pair_is_two_interleaved_vertices() {
        let line = DebugLine {
            from: Vec3::new(1.0, 2.0, 3.0),
            to: Vec3::new(-1.0, -2.0, -3.0),
            color: [0.25, 0.5, 0.75, 1.0],
            depth: DebugDepth::Tested,
        };
        let [from, to] = DebugVertex::of(&line);
        assert_eq!(from.position, [1.0, 2.0, 3.0]);
        assert_eq!(to.position, [-1.0, -2.0, -3.0]);
        assert_eq!(from.color, line.color);
        assert_eq!(to.color, line.color);
        assert_eq!(
            std::mem::size_of::<DebugVertex>(),
            VERTEX_FLOATS * std::mem::size_of::<f32>()
        );
    }

    #[test]
    fn depth_vertices_come_first_and_only_when_depth_is_available() {
        let line = |depth| DebugLine {
            from: Vec3::ZERO,
            to: Vec3::X,
            color: [1.0; 4],
            depth,
        };
        let lines = [line(DebugDepth::Always), line(DebugDepth::Tested)];
        let (without, split) = debug_vertices(&lines, false);
        assert_eq!(split, 0);
        assert_eq!(without.len(), LINE_VERTICES as usize);
        let (with, split) = debug_vertices(&lines, true);
        assert_eq!(split, LINE_VERTICES);
        assert_eq!(with.len(), 2 * LINE_VERTICES as usize);
    }
}
