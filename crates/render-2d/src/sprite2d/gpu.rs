//! wgpu side of the 2D sprite pass: one textured, tinted quad pipeline per
//! blend mode over the `ornis-gpu-sprite2d` artifacts.
//!
//! The pass draws a whole [`SpriteBatch`] as one vertex buffer: vertices are
//! already sorted by layer and expanded on the CPU, so a single pipeline state
//! per blend run reproduces the layer order. Lists are drawn into the caller's
//! target with `Load`, so sprites composite over whatever the frame already
//! rendered (a 3D scene, a tilemap, a previous sprite pass).
//!
//! The atlas sampler is created here per (filter, address) pair and cached:
//! nearest filtering is what keeps magnified pixel art crisp, and the
//! [`GpuTexture`]'s own default sampler is linear for material draws.

use std::collections::HashMap;

use wgpu::util::DeviceExt as _;

use super::batch::SpriteBatch;
use super::camera::Camera2d;
use super::pipeline::{
    SamplerKey, SpriteTargets, VERTEX_STRIDE, blend_index, shader_module, sprite_pipeline,
};
use super::sprite::SpriteBlend;
use ornis_render_core::GpuTexture;

/// Vertex stage generated from `crates/gpu-sprite2d` (`vs_main`).
const VERTEX_WGSL: &str = include_str!("vertex_generated.wgsl");
/// Fragment stage generated from `crates/gpu-sprite2d` (`fs_main`).
const FRAGMENT_WGSL: &str = include_str!("fragment_generated.wgsl");

/// Bind group of the camera, atlas texture and sampler.
const GROUP: u32 = 0;
/// Binding of the camera uniform.
const CAMERA_BINDING: u32 = 0;
/// Binding of the atlas texture.
const ATLAS_BINDING: u32 = 1;
/// Binding of the atlas sampler.
const SAMPLER_BINDING: u32 = 2;
/// Floats of a 4x4 matrix.
const MATRIX_FLOATS: usize = 16;
/// Bytes of the camera uniform (`mat4`).
const CAMERA_BYTES: u64 = (MATRIX_FLOATS * std::mem::size_of::<f32>()) as u64;
/// Blend modes the renderer builds pipelines for.
const BLEND_MODES: usize = 3;

/// Clears `target` to `color` for a sprite draw (the pass itself only loads).
pub fn clear_target(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    color: wgpu::Color,
) {
    let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("sprite2d clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(color),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

/// One sprite draw: where it goes and what it samples.
pub struct SpriteDraw<'a> {
    /// Color target to composite into (loaded, not cleared).
    pub target: &'a wgpu::TextureView,
    /// Orthographic view of the 2D world.
    pub camera: &'a Camera2d,
    /// Sorted sprites to draw.
    pub batch: &'a SpriteBatch,
    /// Texture and default sampler of the batch's sheet (the pass binds its
    /// own sampler, see [`SpriteRenderer2D::draw`]). Must be the texture
    /// `batch.sheet.texture` was uploaded as: the pass binds this view and
    /// cannot check the handle, while the batch's UV rectangles are
    /// normalized by `batch.sheet.texture_size`.
    pub atlas: &'a GpuTexture,
}

/// Sprite pass for one target format and sample count.
///
/// Pipelines are built once in [`SpriteRenderer2D::new`]; a frame then only
/// uploads vertices and records draws. The camera uniform is rewritten by
/// every [`draw`](Self::draw) with the camera it receives.
pub struct SpriteRenderer2D {
    bind_layout: wgpu::BindGroupLayout,
    pipelines: [wgpu::RenderPipeline; BLEND_MODES],
    samplers: HashMap<SamplerKey, wgpu::Sampler>,
}

impl SpriteRenderer2D {
    /// Builds the bind layout and one pipeline per blend mode.
    ///
    /// `format` and `sample_count` must match the target every
    /// [`draw`](Self::draw) receives.
    // qual:allow(dry, boilerplate) reason: "wgpu descriptors are struct literals with one non-default field each"
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, sample_count: u32) -> Self {
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sprite2d bind layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: CAMERA_BINDING,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: ATLAS_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: SAMPLER_BINDING,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let vertex = shader_module(device, "sprite2d vertex", VERTEX_WGSL);
        let fragment = shader_module(device, "sprite2d fragment", FRAGMENT_WGSL);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sprite2d pipeline"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let pipelines = [
            SpriteBlend::Alpha,
            SpriteBlend::Additive,
            SpriteBlend::Opaque,
        ]
        .map(|blend| {
            sprite_pipeline(
                device,
                &SpriteTargets {
                    layout: &layout,
                    vertex: &vertex,
                    fragment: &fragment,
                    blend,
                    format,
                    sample_count,
                },
            )
        });
        Self {
            bind_layout,
            pipelines,
            samplers: HashMap::new(),
        }
    }

    /// Records the draw into its target (loaded, not cleared).
    ///
    /// The atlas supplies the texture view; its sampler is replaced by the
    /// pass's own (filter/address from the batch). The camera uniform is a
    /// fresh buffer per draw, so several draws with different cameras can be
    /// recorded into one submit without the last upload winning.
    // qual:allow(dry, boilerplate) reason: "wgpu bind-group and pass descriptors are struct literals with one non-default field each"
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: SpriteDraw<'_>,
    ) {
        let prepared = draw.batch.prepare();
        if prepared.is_empty() {
            return;
        }
        let matrix = draw.camera.view_projection();
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("sprite2d camera"),
            contents: bytemuck::cast_slice(&matrix),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("sprite2d vertices"),
            contents: bytemuck::cast_slice(prepared.vertices()),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let key = SamplerKey::of(draw.batch);
        let sampler = self
            .samplers
            .entry(key)
            .or_insert_with(|| device.create_sampler(&key.descriptor()));
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sprite2d atlas"),
            layout: &self.bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: CAMERA_BINDING,
                    resource: camera_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: ATLAS_BINDING,
                    resource: wgpu::BindingResource::TextureView(&draw.atlas.view),
                },
                wgpu::BindGroupEntry {
                    binding: SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sprite2d pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: draw.target,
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
        pass.set_bind_group(GROUP, &bind_group, &[]);
        pass.set_vertex_buffer(0, vertices.slice(..));
        for run in prepared.runs() {
            pass.set_pipeline(&self.pipelines[blend_index(run.blend)]);
            pass.draw(run.vertices.clone(), 0..1);
        }
    }
}

/// One vertex is `VERTEX_FLOATS` floats; the pipeline layout test pins the
/// stride to the struct.
const _: () = assert!(VERTEX_STRIDE == 32);

/// The camera uniform is one `mat4`, and the vertex struct is the pipeline
/// stride.
const _: () = {
    assert!(CAMERA_BYTES == 64);
    assert!(CAMERA_BYTES == std::mem::size_of::<[[f32; 4]; 4]>() as u64);
};
