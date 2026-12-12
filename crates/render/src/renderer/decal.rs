// qual:allow(srp, file_length=330) reason: "one subsystem: the decal pass, its pipeline and bind group, and the screen-rect projection that feeds it"
//! Deferred decal pass: projects decal boxes into the g-buffer before lighting.
//!
//! One instanced fullscreen quad per decal; the fragment stage (see
//! [`crate::shaders::decal_generated`]) reconstructs the world position from
//! depth and blends the decal material into the albedo and material-parameter
//! layers. An empty decal list records nothing, so a frame without decals is
//! bit-identical to one from before the pass existed.

use std::borrow::Cow;

use glam::{Mat4, Vec2, Vec3};

use super::FULLSCREEN_QUAD_VERTS;
use super::Renderer3D;
use super::gbuffer::GbufferResolveSlot;
use super::read_lock;
use super::write_lock;
use crate::decal::DecalInstance;
use crate::shaders;

/// Minimum storage-buffer size for the packed decal instances.
const MIN_DECAL_BUFFER_BYTES: u64 = 256;

/// Corners of the decal box in local space (`[-1, 1]³`).
const BOX_CORNERS: [Vec3; 8] = [
    Vec3::new(-1.0, -1.0, -1.0),
    Vec3::new(1.0, -1.0, -1.0),
    Vec3::new(-1.0, 1.0, -1.0),
    Vec3::new(1.0, 1.0, -1.0),
    Vec3::new(-1.0, -1.0, 1.0),
    Vec3::new(1.0, -1.0, 1.0),
    Vec3::new(-1.0, 1.0, 1.0),
    Vec3::new(1.0, 1.0, 1.0),
];

/// G-buffer views the decal pass writes and reconstructs from.
pub(crate) struct DecalTargets<'a> {
    /// Hardware depth of the geometry pass.
    pub depth: &'a wgpu::TextureView,
    /// Albedo layer (RGB blended, alpha kept).
    pub albedo: &'a wgpu::TextureView,
    /// Material-parameter layer (RG blended, emissive and coat kept).
    pub material_params: &'a wgpu::TextureView,
}

/// Decal pipeline, the per-view storage buffers and the frame's instances.
#[derive(Default)]
pub(super) struct DecalState {
    pipeline: Option<DecalPipeline>,
    /// One storage buffer per recorded view of the frame: two views recorded
    /// before the submit must not share an upload.
    slots: Vec<DecalSlot>,
    /// Next slot [`Renderer3D::render_decals`] uses; [`Renderer3D::set_decals`]
    /// resets it (one frame).
    cursor: usize,
    /// Packed [`DecalInstance::WORDS`] words of the current frame.
    words: Vec<f32>,
    /// CPU model matrices of the same instances, for culling and screen
    /// bounds: the inverse in `words` is what the shader needs, the direct
    /// matrix is what the host needs.
    models: Vec<Mat4>,
}

/// One recorded view's storage buffer.
struct DecalSlot {
    buffer: wgpu::Buffer,
    /// Bytes the buffer was created with.
    capacity: u64,
}

/// One decal pipeline per sample count.
#[derive(Clone)]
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
    /// `RenderSubmit`. The list is in draw order (ascending priority): only
    /// the last [`MAX_DECALS`](crate::decal::MAX_DECALS) are kept.
    ///
    /// This starts a frame: the per-view buffer ring restarts at the first
    /// slot, so call it once per frame, before recording the views.
    pub fn set_decals(&self, decals: &[DecalInstance]) {
        let mut state = write_lock(&self.decal_state);
        state.cursor = 0;
        state.words.clear();
        state.models.clear();
        // Ascending priority order: the tail is the highest priority.
        let kept = &decals[decals.len().saturating_sub(crate::decal::MAX_DECALS)..];
        for decal in kept {
            decal.pack_into(&mut state.words);
            state.models.push(decal.model);
        }
    }

    /// Records the decal pass: one fullscreen-quad instance per decal, blended
    /// into `targets.albedo` and `targets.material_params` using
    /// `targets.depth` for reconstruction.
    ///
    /// Each decal is drawn with a scissor rectangle around its projected
    /// box, so the fragment work is bounded by the box's screen footprint
    /// instead of the whole viewport.
    ///
    /// Submit contract: `set_decals` starts a frame and every view recorded
    /// after it gets its own buffer, so several views may be recorded before
    /// one submit. Do not upload a second frame before submitting the first:
    /// `set_decals` restarts the ring.
    ///
    /// Nothing is recorded when the frame has no decals.
    // qual:allow(complexity, max_function_lines=120) reason: "claim this view's buffer, upload the instances, bind depth and the decal buffer, then one scissored draw per decal"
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
        // Snapshot the frame's instances and claim this view's buffer slot;
        // the upload and the pass then run outside the lock. Growing the ring
        // creates a buffer, which is rare (first views, larger frames).
        let (words, models, cached_pipeline, buffer) = {
            let mut state = write_lock(&self.decal_state);
            let words = std::mem::take(&mut state.words);
            let models = std::mem::take(&mut state.models);
            if words.is_empty() {
                state.words = words;
                state.models = models;
                return;
            }
            let required = (words.len() * std::mem::size_of::<f32>()) as u64;
            let cursor = state.cursor;
            state.cursor += 1;
            if state.slots.len() <= cursor {
                let size = required.next_power_of_two().max(MIN_DECAL_BUFFER_BYTES);
                state.slots.push(DecalSlot {
                    buffer: create_decal_buffer(device, size),
                    capacity: size,
                });
            } else if state.slots[cursor].capacity < required {
                let size = required.next_power_of_two().max(MIN_DECAL_BUFFER_BYTES);
                state.slots[cursor] = DecalSlot {
                    buffer: create_decal_buffer(device, size),
                    capacity: size,
                };
            }
            (
                words,
                models,
                state.pipeline.clone(),
                state.slots[cursor].buffer.clone(),
            )
        };
        let sample_count = self.sample_count();
        let pipeline = match cached_pipeline {
            Some(pipeline) if pipeline.sample_count == sample_count => pipeline,
            _ => create_decal_pipeline(device, sample_count),
        };
        let bytes = bytemuck::cast_slice(words.as_slice());
        queue.write_buffer(&buffer, 0, bytes);
        // Bind the whole buffer: it is at least the frame's size, and the
        // shader only indexes the instances that exist.
        let bind_group = decal_bind_group(
            device,
            &pipeline.layout,
            &self.camera_buffer,
            depth,
            wgpu::BufferBinding {
                buffer: &buffer,
                offset: 0,
                size: None,
            },
        );
        let rects = self.decal_screen_rects(&models);
        // At 4x the g-buffer attachments are multisampled and downstream
        // passes read the renderer's resolve views: the decal writes must be
        // resolved here too, or lighting would never see them.
        let albedo_resolve = self.gbuffer_resolve_target(GbufferResolveSlot::Albedo);
        let material_params_resolve =
            self.gbuffer_resolve_target(GbufferResolveSlot::MaterialParams);
        if let Some(bind_group) = bind_group {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("decal pass"),
                color_attachments: &[
                    color_load(albedo, albedo_resolve),
                    None,
                    None,
                    None,
                    color_load(material_params, material_params_resolve),
                ],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rpass.set_pipeline(&pipeline.pipeline);
            rpass.set_bind_group(0, &bind_group, &[]);
            for (index, rect) in rects.iter().enumerate() {
                let Some((x, y, width, height)) = *rect else {
                    continue;
                };
                rpass.set_scissor_rect(x, y, width, height);
                let instance = index as u32;
                rpass.draw(0..FULLSCREEN_QUAD_VERTS, instance..instance + 1);
            }
        } else {
            // The resource table and the shader declarations disagree: a
            // programming error, reported once without losing frame state.
            warn_decal_resources_once();
        }
        // Hand the cached pipeline and the reusable allocations back. The
        // list is kept: a second recording without `set_decals` draws it
        // again (from the next slot).
        let mut state = write_lock(&self.decal_state);
        state.pipeline = Some(pipeline);
        state.words = words;
        state.models = models;
    }

    /// Screen-space rectangles of the decals in `models`, one per instance.
    ///
    /// `None` for a decal whose projected box is empty or off-screen. A box
    /// crossing the eye plane falls back to the whole viewport (the
    /// projection wraps there; a conservative rect is always correct).
    // qual:allow(complexity, magic_numbers) reason: "the NDC→UV remap ([-1, 1] → [0, 1], Y flipped) is the fixed clip-space convention, not a tunable"
    fn decal_screen_rects(&self, models: &[Mat4]) -> Vec<Option<(u32, u32, u32, u32)>> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let width = self.width.max(1);
        let height = self.height.max(1);
        let full = (0, 0, width, height);
        models
            .iter()
            .map(|model| {
                if !model.is_finite() {
                    return None;
                }
                let mut min = Vec2::splat(f32::INFINITY);
                let mut max = Vec2::splat(f32::NEG_INFINITY);
                for corner in BOX_CORNERS {
                    let clip = view_proj * model.transform_point3(corner).extend(1.0);
                    if clip.w <= 0.0 {
                        return Some(full);
                    }
                    let ndc = clip.truncate() / clip.w;
                    let uv = Vec2::new(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
                    min = min.min(uv);
                    max = max.max(uv);
                }
                let scale = Vec2::new(width as f32, height as f32);
                // One pixel of slack: the shader's UV→texel rounding can
                // differ from the CPU's, and the rect must never clip a
                // visible edge. The projection is the same `camera_cpu`
                // matrix `set_camera` uploads to the uniform (jitter
                // included).
                let min = ((min * scale).floor() - Vec2::ONE).clamp(Vec2::ZERO, scale);
                let max = ((max * scale).ceil() + Vec2::ONE).clamp(Vec2::ZERO, scale);
                let rect = (
                    min.x as u32,
                    min.y as u32,
                    (max.x - min.x) as u32,
                    (max.y - min.y) as u32,
                );
                (rect.2 > 0 && rect.3 > 0).then_some(rect)
            })
            .collect()
    }
}

/// Reports once that the decal resource table and the shader disagree.
///
/// A per-frame `eprintln!` would flood the log for a programming error that
/// does not change between frames.
fn warn_decal_resources_once() {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        eprintln!("[ornis-render] decal pass skipped: a resource is not bound");
    });
}

/// Storage buffer for the packed decal instances.
fn create_decal_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("decal instances"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Bind group of one decal pass: depth, camera and the packed instances.
///
/// Rebuilt per frame instead of cached: the depth view is a transient-pool
/// view (new handle every frame) and the binding size is the frame's decal
/// count, so a cache keyed by both would never hit.
fn decal_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    camera: &wgpu::Buffer,
    depth: &wgpu::TextureView,
    decals: wgpu::BufferBinding<'_>,
) -> Option<wgpu::BindGroup> {
    let entries =
        shaders::bind_group_entries(&shaders::decal_generated::DECAL_RESOURCES, |resource| {
            match resource.name {
                "depth_tex" => Some(wgpu::BindingResource::TextureView(depth)),
                "camera" => Some(camera.as_entire_binding()),
                "decals" => Some(wgpu::BindingResource::Buffer(decals.clone())),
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
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(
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
            format: crate::frame_passes::ALBEDO_FORMAT,
            blend: Some(blend),
            // The albedo alpha is the surface opacity, not the decal mask.
            write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN | wgpu::ColorWrites::BLUE,
        }),
        None,
        None,
        None,
        Some(wgpu::ColorTargetState {
            format: crate::frame_passes::MATERIAL_PARAMS_FORMAT,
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

/// Colour attachment that keeps the target contents, resolving at 4x.
fn color_load<'a>(
    view: &'a wgpu::TextureView,
    resolve: Option<&'a wgpu::TextureView>,
) -> Option<wgpu::RenderPassColorAttachment<'a>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: resolve,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Load,
            store: wgpu::StoreOp::Store,
        },
    })
}
