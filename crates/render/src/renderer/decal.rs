//! Deferred decal pass: projects decal boxes into the g-buffer before lighting.
//!
//! One instanced fullscreen quad per decal; the fragment stage (see
//! [`crate::shaders::decal_generated`]) reconstructs the world position from
//! depth and blends the decal material into the albedo and material-parameter
//! layers. An empty decal list records nothing, so a frame without decals is
//! bit-identical to one from before the pass existed.

use std::borrow::Cow;

use super::FULLSCREEN_QUAD_VERTS;
use super::Renderer3D;
use super::write_lock;
use crate::decal::DecalInstance;
use crate::shaders;

/// Minimum storage-buffer size for the packed decal instances.
const MIN_DECAL_BUFFER_BYTES: u64 = 256;

/// G-buffer views the decal pass writes and reconstructs from.
pub(crate) struct DecalTargets<'a> {
    /// Hardware depth of the geometry pass.
    pub depth: &'a wgpu::TextureView,
    /// Albedo layer (RGB blended, alpha kept).
    pub albedo: &'a wgpu::TextureView,
    /// Material-parameter layer (RG blended, emissive and coat kept).
    pub material_params: &'a wgpu::TextureView,
}

/// Decal pipeline, its storage buffer and the current frame's instances.
#[derive(Default)]
pub(super) struct DecalState {
    pipeline: Option<DecalPipeline>,
    buffer: Option<wgpu::Buffer>,
    /// Bytes the storage buffer was created with.
    capacity: u64,
    /// Packed [`DecalInstance::WORDS`] words of the current frame.
    words: Vec<f32>,
}

/// One decal pipeline per sample count.
struct DecalPipeline {
    sample_count: u32,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl Renderer3D {
    /// Replaces the decals the next decal pass draws.
    ///
    /// Hosts that drive the renderer directly (and the pixel gates) use
    /// this; the ECS path fills it from
    /// [`FrameUpload::decals`](crate::extraction::FrameUpload::decals) in
    /// `RenderSubmit`.
    pub fn set_decals(&self, decals: &[DecalInstance]) {
        let mut state = write_lock(&self.decal_state);
        state.words.clear();
        for decal in decals {
            decal.pack_into(&mut state.words);
        }
    }

    /// Records the decal pass: one fullscreen-quad instance per decal, blended
    /// into `targets.albedo` and `targets.material_params` using
    /// `targets.depth` for reconstruction.
    ///
    /// Nothing is recorded when the frame has no decals.
    pub(crate) fn render_decals(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        targets: DecalTargets<'_>,
    ) {
        let DecalTargets {
            depth,
            albedo,
            material_params,
        } = targets;
        let mut state = write_lock(&self.decal_state);
        let count = (state.words.len() / DecalInstance::WORDS) as u32;
        if count == 0 {
            return;
        }
        let sample_count = self.sample_count();
        let DecalState {
            pipeline,
            buffer,
            capacity,
            words,
        } = &mut *state;
        if pipeline
            .as_ref()
            .is_none_or(|current| current.sample_count != sample_count)
        {
            *pipeline = Some(create_decal_pipeline(device, sample_count));
        }
        let Some(pipeline) = pipeline.as_ref() else {
            return;
        };
        let bytes = bytemuck::cast_slice(words.as_slice());
        if *capacity < bytes.len() as u64 {
            let size = (bytes.len() as u64)
                .next_power_of_two()
                .max(MIN_DECAL_BUFFER_BYTES);
            *buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("decal instances"),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            *capacity = size;
        }
        let Some(buffer) = buffer.as_ref() else {
            return;
        };
        queue.write_buffer(buffer, 0, bytes);
        let Some(binding_size) = std::num::NonZeroU64::new(bytes.len() as u64) else {
            return;
        };
        let Some(bind_group) = decal_bind_group(
            device,
            &pipeline.layout,
            &self.camera_buffer,
            depth,
            buffer,
            binding_size,
        ) else {
            return;
        };
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("decal pass"),
            color_attachments: &[
                color_load(albedo),
                None,
                None,
                None,
                color_load(material_params),
            ],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_pipeline(&pipeline.pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..count);
    }
}

/// Bind group of one decal pass: depth, camera and the packed instances.
fn decal_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    camera: &wgpu::Buffer,
    depth: &wgpu::TextureView,
    decals: &wgpu::Buffer,
    size: std::num::NonZeroU64,
) -> Option<wgpu::BindGroup> {
    let entries =
        shaders::bind_group_entries(&shaders::decal_generated::DECAL_RESOURCES, |resource| {
            match resource.name {
                "depth_tex" => Some(wgpu::BindingResource::TextureView(depth)),
                "camera" => Some(camera.as_entire_binding()),
                "decals" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: decals,
                    offset: 0,
                    size: Some(size),
                })),
                _ => None,
            }
        })?;
    Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("decal bind group"),
        layout,
        entries: &entries,
    }))
}

/// Shader module of the decal kernel at `sample_count`.
fn decal_shader_module(device: &wgpu::Device, sample_count: u32) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("decal shader"),
        source: wgpu::ShaderSource::Wgsl(Cow::Owned(
            shaders::decal_generated::wgsl_source_for_samples(sample_count),
        )),
    })
}

/// Builds the decal pipeline for `sample_count`.
// qual:allow(dry, boilerplate) reason: "the primitive and multisample states are wgpu descriptors with two non-default fields"
fn create_decal_pipeline(device: &wgpu::Device, sample_count: u32) -> DecalPipeline {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = shaders::decal_generated::DECAL_RESOURCES
        .iter()
        .map(|resource| shaders::bgl_entry(resource, sample_count > 1))
        .collect();
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("decal bind group layout"),
        entries: &entries,
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("decal pipeline layout"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let module = decal_shader_module(device, sample_count);
    let blend = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent::REPLACE,
    };
    let targets = [
        Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::Rgba8Unorm,
            blend: Some(blend),
            // The albedo alpha is the surface opacity, not the decal mask.
            write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN | wgpu::ColorWrites::BLUE,
        }),
        None,
        None,
        None,
        Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::Rgba16Float,
            blend: Some(blend),
            // z/w stay the surface emissive factor and coat weight.
            write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN,
        }),
    ];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("decal pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some(shaders::decal_generated::VS_ENTRY),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(shaders::decal_generated::FS_ENTRY),
            targets: &targets,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: sample_count,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    });
    DecalPipeline {
        sample_count,
        pipeline,
        layout,
    }
}

/// Colour attachment that keeps the target contents.
fn color_load(view: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Load,
            store: wgpu::StoreOp::Store,
        },
    })
}
