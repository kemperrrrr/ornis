//! Forward HDR layer: transparency modes, the lit-forward and textured-forward passes, and their `render_forward` entry points.
use super::*;
/// The two shader-visible IBL scalars, packed for an offset write that
/// does not touch the light array.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct IblTail {
    pub(super) weight: f32,
    pub(super) max_mip: f32,
}

/// Bind-group entries shared by the forward and legacy PBR layouts.
#[allow(clippy::too_many_arguments)]
pub(super) fn forward_ibl_entries<'a>(
    camera: &'a wgpu::Buffer,
    per_object: &'a wgpu::Buffer,
    material: &'a wgpu::Buffer,
    lighting: &'a wgpu::Buffer,
    shadow_array_view: &'a wgpu::TextureView,
    shadow_sampler: &'a wgpu::Sampler,
    shadow_cube_array_view: &'a wgpu::TextureView,
    csm_array_view: &'a wgpu::TextureView,
    ibl: &'a crate::ibl::IblTargets,
    clusters: &'a ClusteredLights,
) -> Vec<wgpu::BindGroupEntry<'a>> {
    shaders::bind_group_entries(&shaders::pbr_generated::PBR_RESOURCES, |r| match r.name {
        "camera" => Some(camera.as_entire_binding()),
        "per_objects" => Some(per_object.as_entire_binding()),
        "materials" => Some(material.as_entire_binding()),
        "lighting" => Some(lighting.as_entire_binding()),
        "shadow_tex" => Some(wgpu::BindingResource::TextureView(shadow_array_view)),
        "csm_tex" => Some(wgpu::BindingResource::TextureView(csm_array_view)),
        "shadow_sampler" => Some(wgpu::BindingResource::Sampler(shadow_sampler)),
        "shadow_cube_tex" => Some(wgpu::BindingResource::TextureView(shadow_cube_array_view)),
        "prefilter_cube" | "irradiance_cube" | "brdf_lut" | "ibl_sampler" => ibl.binding(r.name),
        _ => clusters.entry(r.name),
    })
    .unwrap_or_default()
}

/// Blend mode of the forward HDR layer (typed replacement for the
/// `sorted_alpha: bool` flag).
///
/// [`BlendMode::Opaque`] (default) writes with `REPLACE`: the default frame
/// (all opacities at 1.0, where `REPLACE` and `ALPHA_BLENDING` coincide)
/// stays golden-pinned. [`BlendMode::Transparent`] blends with
/// `ALPHA_BLENDING` and requires back-to-front submission order — see
/// [`TransparencyOptions`]: sort with [`sort_by_depth`] (per-instance
/// depths) or [`crate::extraction::sort_by_depth`] (whole [`crate::extraction::FrameUpload`])
/// before uploading, farthest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendMode {
    /// Opaque forward layer (`REPLACE`, default).
    #[default]
    Opaque,
    /// Sorted alpha blend (`ALPHA_BLENDING`, opt-in; back-to-front
    /// submission order — see [`TransparencyOptions`], including the
    /// single-draw order contract).
    Transparent,
}

impl BlendMode {
    /// `true` for [`BlendMode::Transparent`].
    pub fn is_transparent(self) -> bool {
        matches!(self, Self::Transparent)
    }

    /// Blend state of the forward pipeline for this mode.
    pub fn blend_state(self) -> wgpu::BlendState {
        match self {
            Self::Transparent => wgpu::BlendState::ALPHA_BLENDING,
            Self::Opaque => wgpu::BlendState::REPLACE,
        }
    }

    /// Maps a material opacity to a blend mode: finite opacities `>= 1.0`
    /// are opaque, finite opacities below that are transparent.
    ///
    /// # Errors
    ///
    /// Returns [`TransparencyError::NonFiniteOpacity`] for non-finite input.
    pub fn from_opacity(opacity: f32) -> Result<Self, TransparencyError> {
        if !opacity.is_finite() {
            return Err(TransparencyError::NonFiniteOpacity(opacity));
        }
        if opacity >= 1.0 {
            Ok(Self::Opaque)
        } else {
            Ok(Self::Transparent)
        }
    }
}

impl From<bool> for BlendMode {
    /// Legacy `sorted_alpha: bool` polarity.
    fn from(sorted_alpha: bool) -> Self {
        if sorted_alpha {
            Self::Transparent
        } else {
            Self::Opaque
        }
    }
}

impl From<BlendMode> for bool {
    /// Legacy `sorted_alpha: bool` polarity.
    fn from(mode: BlendMode) -> Self {
        mode.is_transparent()
    }
}

/// Rejected transparency input (fallible opacity classification).
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum TransparencyError {
    /// Opacity must be finite to classify into a [`BlendMode`].
    #[error("opacity {0} is not finite")]
    NonFiniteOpacity(f32),
}

/// Opt-in transparency for the forward HDR layer.
///
/// The forward layer is always cleared to transparent black
/// (`ClearTransparent`); [`mode`](Self::mode) only selects the blend state
/// of the forward pipeline (see [`forward_blend_state`]) and whether
/// callers must submit instances back-to-front. With
/// [`BlendMode::Transparent`], sort before uploading: per-instance depths
/// via [`sort_by_depth`], or a whole extracted frame via
/// [`crate::extraction::sort_by_depth`] (both order farthest first,
/// stable). Off by default so the default frame stays golden-pinned.
///
/// Order contract: the current forward submit is a single instanced
/// `draw_indexed` over `0..instance_count`, or over the frame's camera
/// list in ascending slot order when frame culling listed one (see
/// [`render_forward`](Renderer3D::render_forward)), which ignores instance
/// order — sorting is a no-op today and only takes effect with future
/// multi-draw submits (one draw per instance, back-to-front).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransparencyOptions {
    /// Blend mode of the forward pipeline (default [`BlendMode::Opaque`]).
    pub mode: BlendMode,
}

impl TransparencyOptions {
    /// Options for the given [`BlendMode`].
    pub fn new(mode: BlendMode) -> Self {
        Self { mode }
    }

    /// Legacy `sorted_alpha` polarity: `true` when transparent.
    pub fn sorted_alpha(self) -> bool {
        self.mode.is_transparent()
    }
}

impl From<bool> for TransparencyOptions {
    /// Legacy `sorted_alpha: bool` polarity.
    fn from(sorted_alpha: bool) -> Self {
        Self {
            mode: BlendMode::from(sorted_alpha),
        }
    }
}

impl From<BlendMode> for TransparencyOptions {
    /// Wraps the mode into options.
    fn from(mode: BlendMode) -> Self {
        Self { mode }
    }
}

/// Blend state of the forward pipeline for the given transparency
/// options: `REPLACE` by default, `ALPHA_BLENDING` when transparent.
/// Pure (no GPU access) so the default can be pinned without an adapter.
pub fn forward_blend_state(options: TransparencyOptions) -> wgpu::BlendState {
    options.mode.blend_state()
}

/// CPU-side back-to-front draw order for `depths` (view-space depth per
/// instance): indices sorted by descending depth, far first, stable
/// (equal depths keep submission order). `NaN` sorts as farthest
/// (`total_cmp`). Pure helper for the future sorted forward submit: the
/// current single-draw forward pass (one instanced `draw_indexed` in
/// [`render_forward`](Renderer3D::render_forward)) ignores instance order,
/// so sorting is a no-op until multi-draw submits land.
pub fn sort_by_depth(depths: &[f32]) -> Vec<u32> {
    let mut order: Vec<u32> = (0..depths.len() as u32).collect();
    order.sort_by(|&a, &b| depths[b as usize].total_cmp(&depths[a as usize]));
    order
}

/// Forward pass for transparency-friendly objects: draws geometry with full
/// lighting into an HDR layer, testing against the gbuffer's depth.
pub struct ForwardPass {
    /// Lit-forward pipeline (same shading as the lighting pass).
    pipeline: wgpu::RenderPipeline,
    /// [`Self::pipeline`] with the g-buffer's indirect vertex entry, which
    /// reads the camera list bound as group 1 (#233).
    listed_pipeline: wgpu::RenderPipeline,
    /// Bindings for the forward pipeline (layout is stable).
    pub(super) bind_group_layout: wgpu::BindGroupLayout,
    /// Current bind group, rebuilt whenever a storage buffer grows.
    pub(super) bind_group: std::sync::RwLock<wgpu::BindGroup>,
    /// Owned HDR color attachment.
    _color_texture: wgpu::Texture,
    /// View of `_color_texture`.
    pub(super) color_view: wgpu::TextureView,
    /// Owned single-sample resolve texture for the MSAA forward color
    /// layer, `Some` only in MSAA mode (see [`MSAA_SAMPLE_COUNT`]).
    _resolve_texture: Option<wgpu::Texture>,
    /// View of `_resolve_texture`: what the composite pass samples in MSAA
    /// mode. `None` at 1x (the composite samples `color_view` directly).
    pub(super) resolve_view: Option<wgpu::TextureView>,
}

/// Textured-forward pass: the legacy [`ForwardPass`] evaluation plus one
/// bound [`MaterialTextureSet`] per draw (see
/// [`crate::shaders::material_textures`]).
///
/// Built on demand by
/// [`Renderer3D::ensure_textured_forward`](Renderer3D::ensure_textured_forward)
/// (the constructor takes no queue, so upload happens there, not in
/// [`new`](Renderer3D::new)); the legacy passes never reference it, so
/// untextured frames stay pixel-identical by construction. Unbound role
/// slots resolve to neutral 1x1 white fallbacks (`x * 1.0 == x`,
/// IEEE-exact): color roles share one `Rgba8UnormSrgb` fallback (hardware
/// sRGB-decodes to linear white), the data role owns one `Rgba8Unorm`
/// fallback (linear white, so roughness/metallic factors stand alone).
pub struct TexturedForwardPass {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    fallback_color: GpuTexture,
    fallback_data: GpuTexture,
    sampler: wgpu::Sampler,
}

impl Renderer3D {
    // Internal pass constructor: 4 buffers + surface parameters —
    // grouping them into a struct would not improve call readability.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn create_forward_pass(
        device: &wgpu::Device,
        camera_buffer: &wgpu::Buffer,
        per_object_buffer: &wgpu::Buffer,
        material_buffer: &wgpu::Buffer,
        lighting_buffer: &wgpu::Buffer,
        shadow_array_view: &wgpu::TextureView,
        shadow_sampler: &wgpu::Sampler,
        shadow_cube_array_view: &wgpu::TextureView,
        csm_array_view: &wgpu::TextureView,
        ibl: &crate::ibl::IblTargets,
        clusters: &ClusteredLights,
        indices_layout: &wgpu::BindGroupLayout,
        width: u32,
        height: u32,
        sample_count: u32,
        transparency: TransparencyOptions,
        depth_compare: wgpu::CompareFunction,
    ) -> ForwardPass {
        // Same layout as the PBR bind group: entries from the shared table.
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> = shaders::pbr_generated::PBR_RESOURCES
            .iter()
            .map(|r| shaders::bgl_entry(r, false))
            .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("forward bind group layout"),
            entries: &bgl_entries,
        });

        let bind_group = std::sync::RwLock::new(
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("forward bind group"),
                layout: &bind_group_layout,
                entries: &shaders::bind_group_entries(
                    &shaders::pbr_generated::PBR_RESOURCES,
                    |r| match r.name {
                        "camera" => Some(camera_buffer.as_entire_binding()),
                        "per_objects" => Some(per_object_buffer.as_entire_binding()),
                        "materials" => Some(material_buffer.as_entire_binding()),
                        "lighting" => Some(lighting_buffer.as_entire_binding()),
                        "shadow_tex" => Some(wgpu::BindingResource::TextureView(shadow_array_view)),
                        "csm_tex" => Some(wgpu::BindingResource::TextureView(csm_array_view)),
                        "shadow_sampler" => Some(wgpu::BindingResource::Sampler(shadow_sampler)),
                        "shadow_cube_tex" => {
                            Some(wgpu::BindingResource::TextureView(shadow_cube_array_view))
                        }
                        "prefilter_cube" | "irradiance_cube" | "brdf_lut" | "ibl_sampler" => {
                            ibl.binding(r.name)
                        }
                        _ => clusters.entry(r.name),
                    },
                )
                .unwrap_or_default(),
            }),
        );

        let color_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("forward color target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // Single-sample resolve target for the forward HDR color, MSAA mode
        // only: the pass resolves into it and the composite pass samples it.
        let (resolve_texture, resolve_view) = if sample_count > 1 {
            let (texture, view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rgba16Float,
                "forward color resolve",
            );
            (Some(texture), Some(view))
        } else {
            (None, None)
        };

        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("forward vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::pbr_vertex())),
        });

        let fs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("forward fragment"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::pbr_fragment())),
        });

        let pipeline = forward_pipeline(
            device,
            &[Some(&bind_group_layout)],
            (&vs_module, shaders::gbuffer_generated::VS_ENTRY),
            &fs_module,
            (sample_count, transparency, depth_compare),
        );
        let listed_vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("forward listed vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::gbuffer_vertex())),
        });
        let listed_pipeline = forward_pipeline(
            device,
            &[Some(&bind_group_layout), Some(indices_layout)],
            (
                &listed_vs_module,
                shaders::gbuffer_generated::VS_INDIRECT_ENTRY,
            ),
            &fs_module,
            (sample_count, transparency, depth_compare),
        );

        ForwardPass {
            pipeline,
            listed_pipeline,
            bind_group_layout,
            bind_group,
            _color_texture: color_texture,
            color_view,
            _resolve_texture: resolve_texture,
            resolve_view,
        }
    }

    /// Resolves the view sampled for `role`: the cache entry bound in
    /// `textures`, or the neutral fallback (color roles share
    /// `fallback_color`, the data role uses `fallback_data`) when the slot
    /// is unbound or the handle is stale.
    pub(super) fn material_view<'a>(
        textures: &MaterialTextureSet,
        cache: &'a TextureCache,
        fallback_color: &'a wgpu::TextureView,
        fallback_data: &'a wgpu::TextureView,
        role: TextureRole,
    ) -> &'a wgpu::TextureView {
        textures
            .binding(role)
            .and_then(|handle| cache.get(handle))
            .filter(|texture| texture.render_target || texture.role == role)
            .map_or(
                match role {
                    TextureRole::MetallicRoughness
                    | TextureRole::Normal
                    | TextureRole::Occlusion => fallback_data,
                    TextureRole::BaseColor | TextureRole::Emissive => fallback_color,
                },
                |texture| &texture.view,
            )
    }

    /// Build the textured-forward pipeline and its neutral fallback
    /// textures; idempotent (later calls are no-ops).
    ///
    /// The fallbacks are 1x1 white images uploaded through
    /// [`upload_texture`] under their
    /// roles (sRGB for color, linear for data). Their stored sampler is
    /// [`AnisotropyLevel::DEFAULT`] and is not what the pass binds. The
    /// sampler is [`sampler_descriptor_for_role`] at
    /// [`Renderer3D::material_anisotropy`] (the shared `material_sampler`
    /// every textured draw binds). The fragment stage is
    /// [`wgsl_source_textured`](crate::shaders::material_textures::wgsl_source_textured);
    /// everything else (vertex entry, targets, depth, MSAA) mirrors
    /// [`TransparencyOptions`]-aware [`ForwardPass`] construction, so only
    /// textured draws change appearance.
    pub fn ensure_textured_forward(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.textured_forward.is_some() {
            return;
        }
        let Ok(white) = CpuImage::from_rgba8(1, 1, vec![255; 4]) else {
            return;
        };
        let anisotropy = self.material_anisotropy;
        let Ok(fallback_color) = upload_texture(device, queue, &white, TextureRole::BaseColor)
        else {
            return;
        };
        let Ok(fallback_data) =
            upload_texture(device, queue, &white, TextureRole::MetallicRoughness)
        else {
            return;
        };
        let sampler = device.create_sampler(&sampler_descriptor_for_role(
            TextureRole::BaseColor,
            anisotropy,
        ));

        // Same table-driven layout as every other pass: entries from the
        // textured resource table, so WGSL declarations and layout agree.
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> =
            shaders::material_textures::TEXTURED_PBR_RESOURCES
                .iter()
                .map(|r| shaders::bgl_entry(r, false))
                .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textured forward bind group layout"),
            entries: &bgl_entries,
        });

        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("textured forward vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::pbr_vertex())),
        });
        let fs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("textured forward fragment"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(
                shaders::material_textures::wgsl_source_textured(),
            )),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("textured forward pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("textured forward pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vs_module,
                entry_point: Some(shaders::gbuffer_generated::VS_ENTRY),
                buffers: &[Some(Vertex::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fs_module,
                entry_point: Some(shaders::material_textures::TEXTURED_FS_ENTRY),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: Some(forward_blend_state(self.transparency)),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(self.large_world.depth.depth_compare()),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: self.sample_count,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        self.textured_forward = Some(TexturedForwardPass {
            pipeline,
            bind_group_layout,
            fallback_color,
            fallback_data,
            sampler,
        });
    }

    /// Store `level` as the material-sampler level and, when the
    /// textured-forward pass already exists, replace its sampler.
    ///
    /// A raw settings value saturates in [`AnisotropyLevel::new`] before it
    /// reaches this method. A pass that has not been built yet picks the
    /// stored level up in
    /// [`ensure_textured_forward`](Self::ensure_textured_forward); `device`
    /// owns the replacement sampler.
    pub fn set_material_anisotropy(&mut self, device: &wgpu::Device, level: AnisotropyLevel) {
        self.material_anisotropy = level;
        let Some(pass) = self.textured_forward.as_mut() else {
            return;
        };
        pass.sampler =
            device.create_sampler(&sampler_descriptor_for_role(TextureRole::BaseColor, level));
    }

    /// Record the forward pass: draws lit geometry into the HDR `output`
    /// layer, depth-testing against (and optionally clearing) `depth`.
    /// `clear_depth = true` when the forward pass runs standalone; `false`
    /// when it follows the gbuffer pass and must share its depth.
    ///
    /// In MSAA mode `output` must be a multisampled view of matching extent
    /// (the renderer's own forward color view, as
    /// [`render_scene`](Self::render_scene) passes): the pass resolves into
    /// the stored single-sample view. At 1x no resolve is recorded.
    pub fn render_forward(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        output: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        clear_depth: bool,
    ) {
        self.encode_ibl_if_needed(encoder);
        self.dispatch_light_clusters(encoder);
        let depth_ops = wgpu::Operations {
            load: if clear_depth {
                wgpu::LoadOp::Clear(self.scene_clear_depth())
            } else {
                wgpu::LoadOp::Load
            },
            store: wgpu::StoreOp::Store,
        };
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("forward pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: self.forward_pass.resolve_view.as_ref(),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(depth_ops),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        self.draw_forward_batch(&mut rpass, mesh, instance_count);
    }

    /// The shared batch of the forward pass: the g-buffer's camera list of
    /// this frame when there is one, so detail culling drops the same
    /// instances from both layers (#233), else the GPU compaction the
    /// g-buffer drew on the indirect path, else every slot below
    /// `instance_count`. Leaves the plain forward pipeline and group 0
    /// bound for the custom draws.
    fn draw_forward_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        instance_count: u32,
    ) {
        rpass.set_pipeline(&self.forward_pass.pipeline);
        {
            let bind_group = read_lock(&self.forward_pass.bind_group);
            rpass.set_bind_group(0, &*bind_group, &[]);
        }
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        match self.kept_camera_list(instance_count) {
            Some(listed) => self.draw_forward_listed(rpass, mesh, &listed),
            None => self.draw_forward_unlisted(rpass, mesh, instance_count),
        }
    }

    /// The forward batch without a CPU camera list: the early and the late
    /// list when the g-buffer ran the two occlusion phases; on the armed
    /// indirect path, the culler's compacted indices with its indirect args
    /// (the g-buffer recorded the compaction earlier in the frame and bound
    /// [`Self::indirect_indices_bind_group`]), so the GPU frustum, detail
    /// and occlusion tests drop the same instances from both layers (#233);
    /// every slot below `instance_count` otherwise.
    fn draw_forward_unlisted(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        instance_count: u32,
    ) {
        if let Some(lists) = self.occlusion_draws() {
            rpass.set_pipeline(&self.forward_pass.listed_pipeline);
            for list in &lists {
                rpass.set_bind_group(1, &list.indices, &[]);
                rpass.draw_indexed_indirect(&list.args, list.offset);
            }
            rpass.set_pipeline(&self.forward_pass.pipeline);
            return;
        }
        let culler = read_lock(&self.culler);
        let indices = read_lock(&self.indirect_indices_bind_group);
        let batch =
            select_shared_batch(self.indirect_batch_ready(), culler.as_ref(), instance_count);
        match (batch, indices.is_empty()) {
            (BatchDraw::Indirect { culler }, false) => {
                rpass.set_pipeline(&self.forward_pass.listed_pipeline);
                draw_culled_levels(rpass, culler, &indices);
                rpass.set_pipeline(&self.forward_pass.pipeline);
            }
            _ => rpass.draw_indexed(0..mesh.num_indices, 0, 0..instance_count),
        }
    }

    /// Draws `listed` (nothing for an empty list) through the listed
    /// forward pipeline, then rebinds the plain one.
    fn draw_forward_listed(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        listed: &ListedBatch,
    ) {
        let Some(indices) = listed.indices.as_ref() else {
            return;
        };
        rpass.set_pipeline(&self.forward_pass.listed_pipeline);
        rpass.set_bind_group(1, indices, &[]);
        listed.draw(rpass, mesh);
        rpass.set_pipeline(&self.forward_pass.pipeline);
    }

    /// Record the forward pass with per-entity custom draws: the shared
    /// `mesh` batch first, then each [`SkinnedDraw::Cpu`] entry of
    /// `customs` in order — one render pass, cleared once.
    ///
    /// There is no skinned forward pipeline (skinned entries are carried
    /// by the deferred layer), so [`SkinnedDraw::Gpu`] entries are skipped
    /// here — a deliberate gap, not a silent drop: follow-up work is a
    /// skinned forward pipeline or routing transparent skinned materials
    /// through it. With empty `customs` the command stream matches
    /// [`render_forward`](Self::render_forward) exactly.
    ///
    /// In MSAA mode `output` must be a multisampled view of matching extent
    /// (see [`render_forward`](Self::render_forward)).
    #[allow(clippy::too_many_arguments)]
    pub fn render_forward_with_custom(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        output: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        clear_depth: bool,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        self.encode_ibl_if_needed(encoder);
        self.dispatch_light_clusters(encoder);
        let depth_ops = wgpu::Operations {
            load: if clear_depth {
                wgpu::LoadOp::Clear(self.scene_clear_depth())
            } else {
                wgpu::LoadOp::Load
            },
            store: wgpu::StoreOp::Store,
        };
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("forward pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: self.forward_pass.resolve_view.as_ref(),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(depth_ops),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        self.draw_forward_batch(&mut rpass, mesh, instance_count);
        let culled = self.culled_frame(depth.texture());
        for (index, custom) in customs.iter().enumerate() {
            let SkinnedDraw::Cpu = custom.draw else {
                continue;
            };
            rpass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
            let indices = bind_custom_indices(culled.as_deref(), &mut rpass, (index, custom));
            rpass.draw_indexed(
                indices,
                custom.color_level().base_vertex,
                custom.instance_slot..custom.instance_slot + 1,
            );
        }
    }

    /// Record the textured-forward pass: draws lit geometry with one bound
    /// [`MaterialTextureSet`] (resolved against `cache`, unbound slots fall
    /// back to neutral white) into the HDR `output` layer, depth-testing
    /// against (and optionally clearing) `depth`. `clear_depth = true` when
    /// the pass runs standalone; `false` when it follows the gbuffer pass
    /// and must share its depth. Mirrors [`render_forward`](Self::render_forward);
    /// the scalar `is_metallic` switch is untouched by bound textures.
    ///
    /// In MSAA mode `output` must be a multisampled view of matching extent
    /// (see [`render_forward`](Self::render_forward)).
    ///
    /// # Panics
    ///
    /// Panics when [`ensure_textured_forward`](Self::ensure_textured_forward)
    /// was not called yet — the pipeline and fallbacks do not exist until
    /// then (the constructor takes no queue, so they cannot be built there).
    #[allow(clippy::too_many_arguments)]
    pub fn render_forward_textured(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        output: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        clear_depth: bool,
        textures: &MaterialTextureSet,
        cache: &TextureCache,
    ) {
        self.render_forward_textured_range(
            device,
            encoder,
            depth,
            output,
            mesh,
            0,
            instance_count,
            clear_depth,
            false,
            textures,
            cache,
        );
    }

    /// Records a 1x opaque forward layer with disjoint plain and textured draws.
    ///
    /// Clears color and depth once, then loads both for every textured draw.
    /// Draw ranges refer to the same uploaded instance buffer as `customs`.
    /// This does not sort transparent draws or add textured shadow casters.
    ///
    /// # Panics
    /// Panics unless the renderer uses 1x opaque forward pipelines, every
    /// plain custom draw is CPU-layout, and the textured pipeline exists.
    #[allow(clippy::too_many_arguments)]
    // qual:allow(srp, max_parameters=8) reason: "the shared mesh, the custom draws and the textured draws share one depth clear"
    pub fn render_forward_mixed(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        output: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
        textured: &[super::TexturedGbufferDraw<'_>],
    ) {
        assert_eq!(self.sample_count, 1, "mixed forward requires 1x");
        assert!(
            !self.transparency.sorted_alpha(),
            "mixed forward is opaque only"
        );
        assert!(
            self.textured_forward.is_some(),
            "initialize textured forward"
        );
        assert!(
            customs
                .iter()
                .all(|draw| matches!(draw.draw, SkinnedDraw::Cpu)),
            "mixed forward does not support GPU-skinned draws"
        );
        self.render_forward_with_custom(
            encoder,
            depth,
            output,
            mesh,
            instance_count,
            true,
            customs,
        );
        for draw in textured {
            self.render_forward_textured_range(
                device,
                encoder,
                depth,
                output,
                draw.mesh,
                draw.instance_offset,
                draw.instance_count,
                false,
                true,
                draw.textures,
                draw.cache,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    // qual:allow(iosp) reason: "one textured draw binds the material maps and records the pass for that instance range"
    // qual:allow(srp, max_parameters=11) reason: "the encoder, the mesh range and the texture set are one draw"
    fn render_forward_textured_range(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        output: &wgpu::TextureView,
        mesh: &Mesh,
        instance_offset: u32,
        instance_count: u32,
        clear_depth: bool,
        load_color: bool,
        textures: &MaterialTextureSet,
        cache: &TextureCache,
    ) {
        let Some(pass) = self.textured_forward.as_ref() else {
            return;
        };
        self.encode_ibl_if_needed(encoder);
        self.dispatch_light_clusters(encoder);
        // The bind group is rebuilt per frame: the material buffer may have
        // grown and the bound set may have changed. Binding numbers come
        // from the table; only the name → live resource mapping is here.
        let material = read_lock(&self.material_buffer);
        let per_object = read_lock(&self.per_object_buffer);
        let base_color_view = Self::material_view(
            textures,
            cache,
            &pass.fallback_color.view,
            &pass.fallback_data.view,
            TextureRole::BaseColor,
        );
        let data_view = Self::material_view(
            textures,
            cache,
            &pass.fallback_color.view,
            &pass.fallback_data.view,
            TextureRole::MetallicRoughness,
        );
        let emissive_view = Self::material_view(
            textures,
            cache,
            &pass.fallback_color.view,
            &pass.fallback_data.view,
            TextureRole::Emissive,
        );
        let normal_view = Self::material_view(
            textures,
            cache,
            &pass.fallback_color.view,
            &pass.fallback_data.view,
            TextureRole::Normal,
        );
        let occlusion_view = Self::material_view(
            textures,
            cache,
            &pass.fallback_color.view,
            &pass.fallback_data.view,
            TextureRole::Occlusion,
        );
        // A missing or mismatched handle selects the white fallback, so its
        // factor must be neutral too.
        let factors = textures.map_factors(cache);
        let map_factors = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("material map factors"),
            contents: bytemuck::bytes_of(&factors),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("textured forward bind group (frame)"),
            layout: &pass.bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::material_textures::TEXTURED_PBR_RESOURCES,
                |r| match r.name {
                    "camera" => Some(self.camera_buffer.as_entire_binding()),
                    "per_objects" => Some(per_object.as_entire_binding()),
                    "materials" => Some(material.as_entire_binding()),
                    "lighting" => Some(self.lighting_buffer.as_entire_binding()),
                    "shadow_tex" => Some(wgpu::BindingResource::TextureView(
                        self.shadow_sample_view(),
                    )),
                    "csm_tex" => Some(wgpu::BindingResource::TextureView(&self.csm_array_view)),
                    "shadow_sampler" => Some(wgpu::BindingResource::Sampler(&self.shadow_sampler)),
                    "shadow_cube_tex" => Some(wgpu::BindingResource::TextureView(
                        &self.shadow_cube_array_view,
                    )),
                    "prefilter_cube" | "irradiance_cube" | "brdf_lut" | "ibl_sampler" => {
                        self.ibl.binding(r.name)
                    }
                    "base_color_tex" => Some(wgpu::BindingResource::TextureView(base_color_view)),
                    "metallic_roughness_tex" => Some(wgpu::BindingResource::TextureView(data_view)),
                    "emissive_tex" => Some(wgpu::BindingResource::TextureView(emissive_view)),
                    "normal_tex" => Some(wgpu::BindingResource::TextureView(normal_view)),
                    "occlusion_tex" => Some(wgpu::BindingResource::TextureView(occlusion_view)),
                    "map_factors" => Some(map_factors.as_entire_binding()),
                    "material_sampler" => Some(wgpu::BindingResource::Sampler(&pass.sampler)),
                    _ => self.clusters.entry(r.name),
                },
            )
            .unwrap_or_default(),
        });

        let depth_ops = wgpu::Operations {
            load: if clear_depth {
                wgpu::LoadOp::Clear(self.scene_clear_depth())
            } else {
                wgpu::LoadOp::Load
            },
            store: wgpu::StoreOp::Store,
        };
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("textured forward pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                depth_slice: None,
                resolve_target: self.forward_pass.resolve_view.as_ref(),
                ops: wgpu::Operations {
                    load: if load_color {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        })
                    },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(depth_ops),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        rpass.set_pipeline(&pass.pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        rpass.draw_indexed(
            0..mesh.num_indices,
            0,
            instance_offset..instance_offset + instance_count,
        );
    }
}

/// One forward pipeline over `layouts` whose vertex stage is `entry` of
/// `vs_module`: the plain pipeline (`vs_main`, group 0) and the listed one
/// (`vs_main_indirect`, the camera list as group 1) share everything else.
fn forward_pipeline(
    device: &wgpu::Device,
    layouts: &[Option<&wgpu::BindGroupLayout>],
    (vs_module, entry): (&wgpu::ShaderModule, &str),
    fs_module: &wgpu::ShaderModule,
    (sample_count, transparency, depth_compare): (u32, TransparencyOptions, wgpu::CompareFunction),
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("forward pipeline layout"),
        bind_group_layouts: layouts,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("forward pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: vs_module,
            entry_point: Some(entry),
            buffers: &[Some(Vertex::desc())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fs_module,
            entry_point: Some(shaders::pbr_generated::FS_ENTRY),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba16Float,
                blend: Some(forward_blend_state(transparency)),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            // Shared with the triangle culling's back-face test (#235).
            front_face: super::triangle_cull::CUSTOM_FRONT_FACE,
            cull_mode: super::triangle_cull::CUSTOM_CULL_MODE,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(depth_compare),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    #[test]
    fn transparency_defaults_to_replace_and_sorts_far_first() {
        // Default mode is opaque: the forward pipeline blends with REPLACE
        // (golden-pinned); opt-in selects ALPHA_BLENDING.
        assert_eq!(TransparencyOptions::default().mode, BlendMode::Opaque);
        assert!(!TransparencyOptions::default().sorted_alpha());
        assert!(!BlendMode::Opaque.is_transparent());
        assert!(BlendMode::Transparent.is_transparent());
        assert_eq!(
            forward_blend_state(TransparencyOptions::default()),
            wgpu::BlendState::REPLACE
        );
        assert_eq!(
            forward_blend_state(TransparencyOptions::new(BlendMode::Transparent)),
            wgpu::BlendState::ALPHA_BLENDING
        );
        assert_eq!(BlendMode::Opaque.blend_state(), wgpu::BlendState::REPLACE);
        assert_eq!(
            BlendMode::Transparent.blend_state(),
            wgpu::BlendState::ALPHA_BLENDING
        );
        // Legacy bool polarity is preserved.
        assert_eq!(BlendMode::from(false), BlendMode::Opaque);
        assert_eq!(BlendMode::from(true), BlendMode::Transparent);
        assert_eq!(TransparencyOptions::from(false).mode, BlendMode::Opaque);
        // Opacity classification: 1.0+ is opaque, below is transparent,
        // non-finite is rejected.
        assert_eq!(BlendMode::from_opacity(1.0), Ok(BlendMode::Opaque));
        assert_eq!(BlendMode::from_opacity(2.0), Ok(BlendMode::Opaque));
        assert_eq!(BlendMode::from_opacity(HALF), Ok(BlendMode::Transparent));
        assert_eq!(BlendMode::from_opacity(0.0), Ok(BlendMode::Transparent));
        assert!(matches!(
            BlendMode::from_opacity(f32::NAN),
            Err(TransparencyError::NonFiniteOpacity(_))
        ));
        assert!(matches!(
            BlendMode::from_opacity(f32::INFINITY),
            Err(TransparencyError::NonFiniteOpacity(_))
        ));
        // Depth sort: far first, stable on ties, empty stays empty.
        // Transparent mode requires this order before uploading (see
        // `TransparencyOptions`; the whole-frame twin is
        // `crate::extraction::sort_by_depth`).
        assert_eq!(sort_by_depth(&[]), Vec::<u32>::new());
        assert_eq!(sort_by_depth(&[2.0]), vec![0]);
        assert_eq!(sort_by_depth(&[1.0, 5.0, 3.0]), vec![1, 2, 0]);
        assert_eq!(sort_by_depth(&[2.0, 2.0, 1.0]), vec![0, 1, 2]);
    }
}
