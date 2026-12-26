// qual:allow(srp, file_length=519) reason: "one subsystem: the decal pass, its pipeline and bind group, and the screen-rect projection that feeds it"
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
use ornis_gpu_abi::decal::PARAM_NORMAL_SCALE;
use ornis_gpu_abi::decal::PARAMS_OFFSET;

/// Bytes per RGBA8 texel.
const RGBA8_BYTES: u32 = 4;
/// Half of a normalized 8-bit channel: `0.5` in `Rgba8Unorm`.
const HALF_TEXEL: u8 = 128;
/// NDC spans `[-1, 1]`: half the range maps it to UV.
const NDC_TO_UV: f32 = 0.5;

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
    /// Material id (the object layer is in its high bits).
    pub material_id: &'a wgpu::TextureView,
    /// Albedo layer (RGB blended, alpha kept).
    pub albedo: &'a wgpu::TextureView,
    /// Octahedral normal layer (RG blended).
    pub normal: &'a wgpu::TextureView,
    /// Material-parameter layer (RG blended, emissive and coat kept).
    pub material_params: &'a wgpu::TextureView,
}

/// Uploads the ring keeps: one per list recorded before a submit.
///
/// A new upload happens only when [`Renderer3D::set_decals`] changed the list;
/// repeated recordings of the same list share one buffer, so the ring grows
/// only with distinct lists recorded before a submit (bounded, then reused).
const MAX_RECORDED_UPLOADS: usize = 4;

/// Decal pipeline, the upload ring and the frame's instances.
// qual:allow(srp, god_struct) reason: "one state: the cached pipeline, the upload ring and the frame's packed instances; the fallback view and sampler are lazily built beside them"
#[derive(Default)]
pub(super) struct DecalState {
    pipeline: Option<DecalPipeline>,
    /// Fixed-size ring of storage buffers, at most [`MAX_RECORDED_UPLOADS`].
    slots: Vec<DecalSlot>,
    /// Next ring slot for a new upload.
    next: usize,
    /// Slot holding [`Self::uploaded`].
    current: usize,
    /// Generation of the list uploaded into `current`.
    uploaded: Option<u64>,
    /// Bumped by [`Renderer3D::set_decals`]: a new list needs a new upload.
    generation: u64,
    /// Packed [`DecalInstance::WORDS`] words of the current frame.
    words: Vec<f32>,
    /// CPU model matrices of the same instances, for screen bounds.
    models: Vec<Mat4>,
    /// Resolved material views, parallel to `words`; `None` uses the
    /// fallbacks.
    materials: Vec<Option<DecalMaterial>>,
    /// White 1x view for unbound colour/roughness slots.
    fallback: Option<wgpu::TextureView>,
    /// Flat `(0.5, 0.5, 1)` 1x view for an unbound normal slot: it decodes to
    /// tangent-space +Z, so the normal is not tilted.
    normal_fallback: Option<wgpu::TextureView>,
    /// Shared sampler of the material maps.
    sampler: Option<wgpu::Sampler>,
}

/// One decal's resolved material map views.
#[derive(Clone, Default)]
struct DecalMaterial {
    base_color: Option<wgpu::TextureView>,
    metallic_roughness: Option<wgpu::TextureView>,
    normal: Option<wgpu::TextureView>,
}

/// One recorded view's storage buffer.
struct DecalSlot {
    buffer: wgpu::Buffer,
    /// Bytes the buffer was created with.
    capacity: u64,
}

impl DecalState {
    /// White and flat-normal 1x views bound by the unbound material slots.
    ///
    /// White is neutral for base color and metallic-roughness; the flat
    /// normal decodes to tangent-space +Z, so a missing normal map never
    /// tilts the normal.
    fn ensure_fallback(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> (wgpu::TextureView, wgpu::TextureView) {
        let white = ensure_texel_view(
            &mut self.fallback,
            device,
            queue,
            [u8::MAX; RGBA8_BYTES as usize],
        );
        let flat = ensure_texel_view(
            &mut self.normal_fallback,
            device,
            queue,
            [HALF_TEXEL, HALF_TEXEL, u8::MAX, u8::MAX],
        );
        (white, flat)
    }

    /// Shared sampler of the material maps.
    fn ensure_sampler(&mut self, device: &wgpu::Device) -> wgpu::Sampler {
        if let Some(sampler) = &self.sampler {
            return sampler.clone();
        }
        // Clamp to edge: the footprint UV reaches the box walls, and repeat
        // would blend the opposite edge of the map there.
        let sampler = device.create_sampler(&crate::flags::SamplerKind::LinearClamp.descriptor());
        self.sampler = Some(sampler.clone());
        sampler
    }
}

/// Lazily creates a 1x1 RGBA8 texture holding `texel` and returns its view.
fn ensure_texel_view(
    slot: &mut Option<wgpu::TextureView>,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texel: [u8; RGBA8_BYTES as usize],
) -> wgpu::TextureView {
    if let Some(view) = slot {
        return view.clone();
    }
    let extent = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("decal fallback"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        texture.as_image_copy(),
        &texel,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(RGBA8_BYTES),
            rows_per_image: Some(1),
        },
        extent,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    *slot = Some(view.clone());
    view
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
    /// Each call starts a new upload generation: a recording after it gets a
    /// fresh ring slot, while repeated recordings of the same list share one.
    pub fn set_decals(&self, decals: &[DecalInstance]) {
        self.set_decals_resolved(decals, None);
    }

    /// Like [`Self::set_decals`], resolving the material map handles through
    /// `cache` (the caller keeps the cache alive while the views are used).
    pub fn set_decals_textured(
        &self,
        decals: &[DecalInstance],
        table: &[Option<crate::textures::MaterialTextureSet>],
        cache: &crate::textures::TextureCache,
    ) {
        self.set_decals_resolved(decals, Some((table, cache)));
    }

    fn set_decals_resolved(
        &self,
        decals: &[DecalInstance],
        textures: Option<(
            &[Option<crate::textures::MaterialTextureSet>],
            &crate::textures::TextureCache,
        )>,
    ) {
        let mut state = write_lock(&self.decal_state);
        state.generation = state.generation.wrapping_add(1);
        state.words.clear();
        state.models.clear();
        state.materials.clear();
        // Ascending priority order: the tail is the highest priority.
        let kept = &decals[decals.len().saturating_sub(crate::decal::MAX_DECALS)..];
        for decal in kept {
            let base = state.words.len();
            let mut uploaded = *decal;
            uploaded.model = self.uploaded_model(decal.model, false);
            uploaded.pack_into(&mut state.words);
            state.models.push(uploaded.model);
            let material = textures.map(|(table, cache)| {
                // The material slot's handles are live: the table was rebuilt
                // after this frame's cache eviction.
                let set = decal
                    .material
                    .and_then(|index| table.get(index.index()).copied().flatten());
                let view = |role| {
                    set.and_then(|set| set.binding(role))
                        .and_then(|handle| cache.get(handle))
                        .map(|texture| texture.view.clone())
                };
                let normal = view(crate::textures::TextureRole::Normal);
                if normal.is_some() {
                    // The material owns the normal strength; clamp it here,
                    // the float normal target does not.
                    let normal_scale = set.map_or(0.0, |set| set.normal_scale.clamp(0.0, 1.0));
                    state.words[base + PARAMS_OFFSET as usize + PARAM_NORMAL_SCALE as usize] =
                        normal_scale;
                }
                DecalMaterial {
                    base_color: view(crate::textures::TextureRole::BaseColor),
                    metallic_roughness: view(crate::textures::TextureRole::MetallicRoughness),
                    normal,
                }
            });
            state.materials.push(material);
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
    /// Submit contract: the upload ring holds up to
    /// [`MAX_RECORDED_UPLOADS`] distinct lists recorded before a submit;
    /// recording the same list again reuses its upload. Uploading more frames
    /// than that without submitting reuses the oldest slot.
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
            material_id,
            albedo,
            normal,
            material_params,
        } = targets;
        // Snapshot under the lock: the screen rects (pure CPU math), the
        // pipeline and this view's buffer. The list is copied, never taken,
        // so a parallel recording still sees it; only a new generation
        // uploads.
        let (cached_pipeline, buffer, rects, upload) = {
            let mut state = write_lock(&self.decal_state);
            if state.words.is_empty() {
                return;
            }
            let rects = self.decal_screen_rects(&state.models);
            let cached_pipeline = state.pipeline.clone();
            if state.uploaded == Some(state.generation) {
                // Same list as the last upload: another view draws the same
                // buffer.
                let buffer = state.slots[state.current].buffer.clone();
                (cached_pipeline, buffer, rects, None)
            } else {
                let index = state.next;
                state.next = (index + 1) % MAX_RECORDED_UPLOADS;
                let required = (state.words.len() * std::mem::size_of::<f32>()) as u64;
                if state.slots.len() <= index {
                    let size = required.next_power_of_two().max(MIN_DECAL_BUFFER_BYTES);
                    state.slots.push(DecalSlot {
                        buffer: create_decal_buffer(device, size),
                        capacity: size,
                    });
                } else if state.slots[index].capacity < required {
                    let size = required.next_power_of_two().max(MIN_DECAL_BUFFER_BYTES);
                    state.slots[index] = DecalSlot {
                        buffer: create_decal_buffer(device, size),
                        capacity: size,
                    };
                }
                state.current = index;
                state.uploaded = Some(state.generation);
                let upload = state.words.clone();
                (
                    cached_pipeline,
                    state.slots[index].buffer.clone(),
                    rects,
                    Some(upload),
                )
            }
        };
        let sample_count = self.sample_count();
        let pipeline = match cached_pipeline {
            Some(pipeline) if pipeline.sample_count == sample_count => pipeline,
            _ => create_decal_pipeline(device, sample_count),
        };
        if let Some(upload) = upload {
            queue.write_buffer(&buffer, 0, bytemuck::cast_slice(&upload));
        }
        // Resolve this view's per-decal bind groups once, before the pass:
        // each decal carries its own material views (or the fallbacks), and
        // all share the pipeline's layout.
        let (materials, fallback, normal_fallback, sampler) = {
            let mut state = write_lock(&self.decal_state);
            let (fallback, normal_fallback) = state.ensure_fallback(device, queue);
            let sampler = state.ensure_sampler(device);
            (state.materials.clone(), fallback, normal_fallback, sampler)
        };
        let mut bind_groups = Vec::with_capacity(rects.len());
        for (index, rect) in rects.iter().enumerate() {
            if rect.is_none() {
                bind_groups.push(None);
                continue;
            }
            let material = materials.get(index).and_then(Option::as_ref);
            bind_groups.push(decal_bind_group(
                device,
                &pipeline.layout,
                &DecalBinding {
                    camera: &self.camera_buffer,
                    depth,
                    material_id,
                    decals: wgpu::BufferBinding {
                        buffer: &buffer,
                        offset: 0,
                        size: None,
                    },
                    material,
                    fallback: &fallback,
                    normal_fallback: &normal_fallback,
                    sampler: &sampler,
                },
            ));
        }
        // At 4x the g-buffer attachments are multisampled and downstream
        // passes read the renderer's resolve views: the decal writes must be
        // resolved here too, or lighting would never see them.
        let albedo_resolve = self.gbuffer_resolve_target(GbufferResolveSlot::Albedo);
        let normal_resolve = self.gbuffer_resolve_target(GbufferResolveSlot::Normal);
        let material_params_resolve =
            self.gbuffer_resolve_target(GbufferResolveSlot::MaterialParams);
        let mut missed = 0;
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("decal pass"),
                color_attachments: &[
                    color_load(albedo, albedo_resolve),
                    color_load(normal, normal_resolve),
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
            for (index, rect) in rects.iter().enumerate() {
                let Some((x, y, width, height)) = *rect else {
                    continue;
                };
                let Some(bind_group) = &bind_groups[index] else {
                    missed += 1;
                    continue;
                };
                rpass.set_bind_group(0, bind_group, &[]);
                rpass.set_scissor_rect(x, y, width, height);
                let instance = index as u32;
                rpass.draw(0..FULLSCREEN_QUAD_VERTS, instance..instance + 1);
            }
        }
        if missed > 0 {
            // The resource table and the shader declarations disagree: a
            // programming error, reported once.
            warn_decal_resources_once();
        }
        // Cache the pipeline for the next view; the list stays in the state
        // and the upload ring is bounded, so nothing else has to be handed
        // back.
        write_lock(&self.decal_state).pipeline = Some(pipeline);
    }

    /// Screen-space rectangles of the decals in `models`, one per instance.
    ///
    /// `None` for a decal whose projected box is empty or off-screen; see
    /// [`box_screen_rect`] for the projection.
    fn decal_screen_rects(&self, models: &[Mat4]) -> Vec<Option<(u32, u32, u32, u32)>> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let size = (self.width.max(1), self.height.max(1));
        models
            .iter()
            .map(|model| box_screen_rect(view_proj, *model, size))
            .collect()
    }
}

/// Screen-space rectangle of one decal box, `None` when empty or off screen.
///
/// The eight corners are projected with `view_proj`; a corner behind the eye
/// makes the projection wrap, so the whole viewport is returned (always a
/// superset of the visible part). One pixel of slack covers the shader's
/// UV→texel rounding, and `view_proj` is the same matrix the shader reads
/// (`set_camera` uploads the jittered one to both).
fn box_screen_rect(view_proj: Mat4, model: Mat4, size: (u32, u32)) -> Option<(u32, u32, u32, u32)> {
    let (width, height) = (size.0.max(1), size.1.max(1));
    let full = (0, 0, width, height);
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
        let uv = Vec2::new((ndc.x + 1.0) * NDC_TO_UV, (1.0 - ndc.y) * NDC_TO_UV);
        min = min.min(uv);
        max = max.max(uv);
    }
    let scale = Vec2::new(width as f32, height as f32);
    let min = ((min * scale).floor() - Vec2::ONE).clamp(Vec2::ZERO, scale);
    let max = ((max * scale).ceil() + Vec2::ONE).clamp(Vec2::ZERO, scale);
    let rect = (
        min.x as u32,
        min.y as u32,
        (max.x - min.x) as u32,
        (max.y - min.y) as u32,
    );
    (rect.2 > 0 && rect.3 > 0).then_some(rect)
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

/// Bindings of one decal draw.
struct DecalBinding<'a> {
    camera: &'a wgpu::Buffer,
    depth: &'a wgpu::TextureView,
    material_id: &'a wgpu::TextureView,
    decals: wgpu::BufferBinding<'a>,
    material: Option<&'a DecalMaterial>,
    fallback: &'a wgpu::TextureView,
    normal_fallback: &'a wgpu::TextureView,
    sampler: &'a wgpu::Sampler,
}

/// Bind group of one decal draw: depth, camera, the packed instances and the
/// material maps (or the fallbacks).
///
/// Rebuilt per draw instead of cached: the depth view is a transient-pool
/// view (new handle every frame) and each decal has its own material views, so
/// a cache would never hit.
fn decal_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    binding: &DecalBinding<'_>,
) -> Option<wgpu::BindGroup> {
    let material = binding.material;
    let base_color = material
        .and_then(|material| material.base_color.as_ref())
        .unwrap_or(binding.fallback);
    let metallic_roughness = material
        .and_then(|material| material.metallic_roughness.as_ref())
        .unwrap_or(binding.fallback);
    let normal = material
        .and_then(|material| material.normal.as_ref())
        .unwrap_or(binding.normal_fallback);
    let entries =
        shaders::bind_group_entries(&shaders::decal_generated::DECAL_RESOURCES, |resource| {
            match resource.name {
                "depth_tex" => Some(wgpu::BindingResource::TextureView(binding.depth)),
                "material_id_tex" => Some(wgpu::BindingResource::TextureView(binding.material_id)),
                "camera" => Some(binding.camera.as_entire_binding()),
                "decals" => Some(wgpu::BindingResource::Buffer(binding.decals.clone())),
                "base_color_tex" => Some(wgpu::BindingResource::TextureView(base_color)),
                "metallic_roughness_tex" => {
                    Some(wgpu::BindingResource::TextureView(metallic_roughness))
                }
                "normal_tex" => Some(wgpu::BindingResource::TextureView(normal)),
                "material_sampler" => Some(wgpu::BindingResource::Sampler(binding.sampler)),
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
// qual:allow(complexity, max_function_lines=84) reason: "one pipeline: layout from the resource table, three colour targets and the descriptor"
fn create_decal_pipeline(device: &wgpu::Device, sample_count: u32) -> DecalPipeline {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = shaders::decal_generated::DECAL_RESOURCES
        .iter()
        // Only the depth buffer is multisampled at 4x; the material maps stay
        // single-sample (the 4x artifact lists the depth binding).
        .map(|resource| {
            shaders::bgl_entry(
                resource,
                sample_count > 1 && matches!(resource.name, "depth_tex" | "material_id_tex"),
            )
        })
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
        Some(wgpu::ColorTargetState {
            format: crate::frame_passes::NORMAL_FORMAT,
            blend: Some(blend),
            write_mask: wgpu::ColorWrites::RED | wgpu::ColorWrites::GREEN,
        }),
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

#[cfg(test)]
mod tests {
    use super::box_screen_rect;
    use glam::{Mat4, Quat, Vec3};

    /// Perspective projection looking down -Z from the origin.
    fn projection() -> Mat4 {
        glam::camera::rh::proj::directx::perspective(60f32.to_radians(), 1.0, 0.1, 100.0)
    }

    /// Unit box at `translation`, half extents `0.5`.
    fn boxed(translation: Vec3) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(0.5), Quat::IDENTITY, translation)
    }

    #[test]
    fn a_centered_box_maps_inside_the_viewport() {
        let rect = box_screen_rect(projection(), boxed(Vec3::new(0.0, 0.0, -3.0)), (128, 128))
            .expect("the box is in front of the camera");
        assert!(rect.0 > 0 && rect.1 > 0, "{rect:?}");
        assert!(rect.0 + rect.2 < 128 && rect.1 + rect.3 < 128, "{rect:?}");
    }

    #[test]
    fn an_offscreen_box_has_no_rect() {
        assert_eq!(
            box_screen_rect(projection(), boxed(Vec3::new(100.0, 0.0, -3.0)), (128, 128)),
            None
        );
        // Behind the eye: the whole-viewport fallback still covers the
        // viewport, and the shader then rejects every surface.
        assert_eq!(
            box_screen_rect(projection(), boxed(Vec3::new(0.0, 0.0, 3.0)), (128, 128)),
            Some((0, 0, 128, 128))
        );
    }

    #[test]
    fn a_box_crossing_the_eye_plane_takes_the_viewport() {
        // The camera sits inside the box: corners behind the eye wrap the
        // projection, so the conservative rect is everything.
        let inside =
            Mat4::from_scale_rotation_translation(Vec3::splat(10.0), Quat::IDENTITY, Vec3::ZERO);
        assert_eq!(
            box_screen_rect(projection(), inside, (128, 128)),
            Some((0, 0, 128, 128))
        );
    }

    #[test]
    fn the_rect_clamps_to_the_viewport_with_one_pixel_slack() {
        // Half the box is past the right edge: the rect stops at the viewport.
        let rect = box_screen_rect(projection(), boxed(Vec3::new(1.6, 0.0, -3.0)), (128, 128))
            .expect("partly visible");
        assert_eq!(rect.0 + rect.2, 128, "{rect:?}");
        assert!(rect.1 + rect.3 <= 128, "{rect:?}");
    }

    #[test]
    fn a_non_finite_model_has_no_rect() {
        let bad = Mat4::from_cols_array(&[f32::NAN; 16]);
        assert_eq!(box_screen_rect(projection(), bad, (128, 128)), None);
    }
}
