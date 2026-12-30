//! Final fullscreen transition fade overlay (#502).
//!
//! Recorded at the very end of the frame (after composite, outline, AA,
//! after-composite fog, and debug overlays), only when
//! [`ScreenFade::is_active`](crate::ScreenFade::is_active) is `true`. When the
//! fade is off, no GPU resources are touched and no render pass is recorded,
//! leaving the rendered frame bit-identical at zero GPU cost.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Mutex;

use wgpu::util::DeviceExt;

use crate::ScreenFade;
use crate::shaders;

/// Binding index of `FadeParams` in `hdr_composite_generated.wgsl`.
const FADE_UNIFORM_BINDING: u32 = shaders::hdr_composite_generated::FADE_UNIFORM_BINDING;
/// Vertex count of the fullscreen quad strip emitted by `vs_main`.
const FULLSCREEN_QUAD_VERTICES: u32 = 4;

/// Lazy GPU state for the final fullscreen fade overlay.
pub(super) struct ScreenFadePass {
    params_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    pipeline_layout: wgpu::PipelineLayout,
    shader: wgpu::ShaderModule,
    pipelines: Mutex<HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>>,
}

impl ScreenFadePass {
    /// Allocates the 16-byte fade uniform, bind group, and shared shader module.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("screen fade params buffer"),
            contents: bytemuck::bytes_of(&ScreenFade::OFF.to_uniform()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("screen fade bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: FADE_UNIFORM_BINDING,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("screen fade bind group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: FADE_UNIFORM_BINDING,
                resource: params_buffer.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("screen fade pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("screen fade shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::composite_fragment())),
        });
        Self {
            params_buffer,
            bind_group,
            pipeline_layout,
            shader,
            pipelines: Mutex::new(HashMap::new()),
        }
    }

    /// Uploads `fade` and alpha-blends a fullscreen quad onto `target`.
    ///
    /// On an sRGB target format hardware `ALPHA_BLENDING` decodes the
    /// destination to linear, mixes the linear RGB fade color in linear light,
    /// and re-encodes sRGB.
    pub(super) fn record(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        fade: ScreenFade,
    ) {
        queue.write_buffer(
            &self.params_buffer,
            0,
            bytemuck::bytes_of(&fade.to_uniform()),
        );
        let mut cache = self.pipelines.lock().unwrap_or_else(|e| e.into_inner());
        let pipeline = cache
            .entry(format)
            .or_insert_with(|| self.build_pipeline(device, format));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("screen fade pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..FULLSCREEN_QUAD_VERTICES, 0..1);
    }

    fn build_pipeline(
        &self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("screen fade pipeline"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some(shaders::hdr_composite_generated::FADE_FS_ENTRY),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }
}
