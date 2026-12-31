//! G-buffer targets, resolve views, the geometry pipeline, and the geometry pre-pass (`render_gbuffer`) behind `Renderer3D`.
use super::*;
use crate::meshlet_cull::MeshletDraws;
/// G-buffer texture views, fed either from persistent textures (legacy
/// path) or from render-plan pool slots (plan path).
pub struct GbufferTargets<'a> {
    /// Linear base albedo view (`Rgba8Unorm`).
    pub albedo: &'a wgpu::TextureView,
    /// View-space/world normals view.
    pub normal: &'a wgpu::TextureView,
    /// Material identifier view.
    pub material_id: &'a wgpu::TextureView,
    /// World-space XY in legacy frames; emissive-map RG in textured frames.
    pub world_position: &'a wgpu::TextureView,
    /// Material parameters; Z holds emissive-map B in textured frames.
    pub material_params: &'a wgpu::TextureView,
    /// Depth buffer view.
    pub depth: &'a wgpu::TextureView,
    /// Optional motion-vector target (current UV − previous UV), present
    /// only when the temporal plan runs.
    pub motion: Option<&'a wgpu::TextureView>,
    /// Optional R16Uint previous-depth/validity target paired with `motion`.
    pub previous_depth: Option<&'a wgpu::TextureView>,
}

/// Persistent g-buffer textures of the legacy path (plan path draws into
/// pooled slots instead) plus their views.
pub struct GBufferTextures {
    /// Albedo/base color target (Rgba8Unorm).
    pub albedo: wgpu::Texture,
    /// View of [`GBufferTextures::albedo`].
    pub albedo_view: wgpu::TextureView,
    /// World-space normal target (Rg16Float).
    pub normal: wgpu::Texture,
    /// View of [`GBufferTextures::normal`].
    pub normal_view: wgpu::TextureView,
    /// Material id target (`R16Uint`: the 16-bit integer format is the
    /// widest integer format the WebGPU spec guarantees multisampling for —
    /// `R32Uint` has no `MULTISAMPLE_X*` flag without adapter-specific
    /// features, so 4x g-buffer creation would fail on native Metal. Ids
    /// above `u16::MAX` truncate (loudly debug-asserted at upload; the
    /// table holds dozens of entries in practice).
    pub material_id: wgpu::Texture,
    /// View of [`GBufferTextures::material_id`].
    pub material_id_view: wgpu::TextureView,
    /// World-space XY in legacy frames; emissive-map RG in textured frames.
    pub world_position: wgpu::Texture,
    /// View of [`GBufferTextures::world_position`].
    pub world_position_view: wgpu::TextureView,
    /// Material parameters; Z holds emissive-map B in textured frames.
    pub material_params: wgpu::Texture,
    /// View of [`GBufferTextures::material_params`].
    pub material_params_view: wgpu::TextureView,
    /// Depth buffer (Depth32Float), reused by the forward pass.
    pub depth: wgpu::Texture,
    /// View of [`GBufferTextures::depth`].
    pub depth_view: wgpu::TextureView,
    /// Single-sample resolve targets for the float color layers, `Some` only
    /// in MSAA mode ([`MSAA_SAMPLE_COUNT`]): the g-buffer pass resolves into
    /// them and downstream passes sample them. `None` at 1x (no extra
    /// textures, no resolves — the 1x command stream is unchanged).
    pub(super) resolves: Option<GbufferResolves>,
}

/// Single-sample MSAA resolve targets for the g-buffer float color layers
/// (see [`MSAA_SAMPLE_COUNT`]). Depth and the integer material-id layer have
/// no resolve target in `wgpu` and stay multisampled (loaded as sample 0).
pub(super) struct GbufferResolves {
    /// Resolve texture pairing [`GBufferTextures::albedo`].
    _albedo_texture: wgpu::Texture,
    /// View of the albedo resolve texture, sampled downstream.
    pub(super) albedo_view: wgpu::TextureView,
    /// Resolve texture pairing [`GBufferTextures::normal`].
    _normal_texture: wgpu::Texture,
    /// View of the normal resolve texture, sampled downstream.
    pub(super) normal_view: wgpu::TextureView,
    /// Resolve texture pairing [`GBufferTextures::world_position`].
    _world_position_texture: wgpu::Texture,
    /// View of the world-position resolve texture, sampled downstream.
    pub(super) world_position_view: wgpu::TextureView,
    /// Resolve texture pairing [`GBufferTextures::material_params`].
    _material_params_texture: wgpu::Texture,
    /// View of the material-params resolve texture, sampled downstream.
    pub(super) material_params_view: wgpu::TextureView,
    /// Resolve texture for the textured occlusion factor.
    _occlusion_texture: wgpu::Texture,
    /// Single-sample occlusion factor sampled by textured lighting.
    pub(super) occlusion_view: wgpu::TextureView,
}

/// Selector for one MSAA-resolvable g-buffer float color layer (see
/// [`Renderer3D::gbuffer_resolve_target`]). Depth and material-id are not
/// selectable: they have no resolve target in `wgpu`.
#[derive(Debug, Clone, Copy)]
pub(super) enum GbufferResolveSlot {
    /// Albedo/base color layer.
    Albedo,
    /// World-space normal layer.
    Normal,
    /// World-space position layer.
    WorldPosition,
    /// Material parameter layer.
    MaterialParams,
    /// Textured material-occlusion factor.
    Occlusion,
}

/// Build a WGSL shader module for either g-buffer vertex layout.
pub(super) fn gbuffer_shader_module(
    device: &wgpu::Device,
    label: &'static str,
    source: String,
) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(Cow::Owned(source)),
    })
}

/// Float g-buffer output target with replacement blending.
pub(super) fn gbuffer_float_target(format: wgpu::TextureFormat) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState::REPLACE),
        write_mask: wgpu::ColorWrites::ALL,
    })
}

/// Integer g-buffer output target, which must not use blending.
pub(super) fn gbuffer_integer_target(
    format: wgpu::TextureFormat,
) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState {
        format,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    })
}

/// The colour targets of the classic g-buffer pipelines: the five
/// lighting layers, then the two temporal ones when `motion` (else none).
pub(super) fn gbuffer_targets(motion: bool) -> Vec<Option<wgpu::ColorTargetState>> {
    let temporal = motion.then_some((
        gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
        gbuffer_integer_target(wgpu::TextureFormat::R16Uint),
    ));
    let (motion_target, previous_depth) = temporal.unzip();
    vec![
        gbuffer_float_target(wgpu::TextureFormat::Rgba8Unorm),
        gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
        gbuffer_integer_target(wgpu::TextureFormat::R16Uint),
        gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
        gbuffer_float_target(wgpu::TextureFormat::Rgba16Float),
        motion_target.flatten(),
        previous_depth.flatten(),
    ]
}

/// What one classic g-buffer pipeline varies: its label, layout, vertex
/// entry with its vertex buffers, and colour targets.
pub(super) struct GbufferPipeline<'a> {
    /// The pipeline's label.
    pub(super) label: &'static str,
    /// Its layout.
    pub(super) layout: &'a wgpu::PipelineLayout,
    /// The vertex entry and the vertex buffers it reads (none when it
    /// pulls its vertices).
    pub(super) vertex: (&'a str, &'a [Option<wgpu::VertexBufferLayout<'a>>]),
    /// The colour targets (see [`gbuffer_targets`]).
    pub(super) targets: &'a [Option<wgpu::ColorTargetState>],
    /// Scene depth compare (`Less` standard, `Greater` reverse-Z).
    pub(super) depth_compare: wgpu::CompareFunction,
}

/// The classic g-buffer pipeline `desc` describes over the vertex and
/// fragment `modules` at `sample_count`: the shared fragment entry,
/// triangle lists culled as the triangle culling's back-face test assumes,
/// depth-tested and written.
pub(super) fn gbuffer_render_pipeline(
    device: &wgpu::Device,
    (vs_module, fs_module): (&wgpu::ShaderModule, &wgpu::ShaderModule),
    desc: &GbufferPipeline<'_>,
    sample_count: u32,
) -> wgpu::RenderPipeline {
    let (vertex_entry, buffers) = desc.vertex;
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(desc.label),
        layout: Some(desc.layout),
        vertex: wgpu::VertexState {
            module: vs_module,
            entry_point: Some(vertex_entry),
            buffers,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fs_module,
            entry_point: Some(shaders::gbuffer_generated::FS_ENTRY),
            targets: desc.targets,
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
            depth_compare: Some(desc.depth_compare),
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

impl Renderer3D {
    pub(super) fn create_gbuffer(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        sample_count: u32,
    ) -> GBufferTextures {
        let albedo = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer albedo"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let albedo_view = albedo.create_view(&wgpu::TextureViewDescriptor::default());

        let normal = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer normal"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let normal_view = normal.create_view(&wgpu::TextureViewDescriptor::default());

        let material_id = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer material_id"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            // `R16Uint`, not `R32Uint`: the spec-guaranteed multisampleable
            // integer format (see the `material_id` field docs). The WGSL
            // type stays `u32`, so shaders and layouts are unchanged.
            format: wgpu::TextureFormat::R16Uint,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let material_id_view = material_id.create_view(&wgpu::TextureViewDescriptor::default());

        let world_position = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer world_position"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let world_position_view =
            world_position.create_view(&wgpu::TextureViewDescriptor::default());

        let material_params = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer material_params"),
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
        let material_params_view =
            material_params.create_view(&wgpu::TextureViewDescriptor::default());

        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gbuffer depth"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | super::occlusion::DEPTH_READBACK,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());

        // Single-sample resolve targets for the float color layers, MSAA
        // mode only: the pass resolves into them, downstream passes sample
        // them. Depth and the integer id stay multisampled (no resolve
        // target exists for them; they load sample 0).
        let resolves = (sample_count > 1).then(|| {
            let (albedo_texture, albedo_view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rgba8Unorm,
                "gbuffer albedo resolve",
            );
            let (normal_texture, normal_view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rg16Float,
                "gbuffer normal resolve",
            );
            let (world_position_texture, world_position_view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rg16Float,
                "gbuffer world_position resolve",
            );
            let (material_params_texture, material_params_view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rgba16Float,
                "gbuffer material_params resolve",
            );
            let (occlusion_texture, occlusion_view) = Self::create_resolve_target(
                device,
                width,
                height,
                wgpu::TextureFormat::Rg8Unorm,
                "gbuffer occlusion resolve",
            );
            GbufferResolves {
                _albedo_texture: albedo_texture,
                albedo_view,
                _normal_texture: normal_texture,
                normal_view,
                _world_position_texture: world_position_texture,
                world_position_view,
                _material_params_texture: material_params_texture,
                material_params_view,
                _occlusion_texture: occlusion_texture,
                occlusion_view,
            }
        });

        GBufferTextures {
            albedo,
            albedo_view,
            normal,
            normal_view,
            material_id,
            material_id_view,
            world_position,
            world_position_view,
            material_params,
            material_params_view,
            depth,
            depth_view,
            resolves,
        }
    }

    /// Single-sample resolve texture pairing an MSAA color target: same
    /// extent and format, `RENDER_ATTACHMENT` (resolve destination) plus
    /// `TEXTURE_BINDING` (sampled downstream).
    pub(super) fn create_resolve_target(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        label: &str,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: SINGLE_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    pub(super) fn create_gbuffer_pipeline(
        device: &wgpu::Device,
        camera_buffer: &wgpu::Buffer,
        per_object_buffer: &wgpu::Buffer,
        material_buffer: &wgpu::Buffer,
        sample_count: u32,
        depth_compare: wgpu::CompareFunction,
    ) -> (
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::BindGroupLayout,
        wgpu::BindGroupLayout,
        wgpu::BindGroup,
    ) {
        // Layout entries come from the pass resource table.
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> =
            shaders::gbuffer_generated::GBUFFER_RESOURCES
                .iter()
                .map(|r| shaders::bgl_entry(r, sample_count > 1))
                .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gbuffer bind group layout"),
            entries: &bgl_entries,
        });
        let indices_entries: Vec<wgpu::BindGroupLayoutEntry> =
            shaders::gbuffer_generated::GBUFFER_INDICES_RESOURCES
                .iter()
                .map(|r| shaders::bgl_entry(r, sample_count > 1))
                .collect();
        let indices_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("gbuffer indices layout"),
                entries: &indices_entries,
            });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gbuffer bind group"),
            layout: &bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::gbuffer_generated::GBUFFER_RESOURCES,
                |r| match r.name {
                    "camera" => Some(camera_buffer.as_entire_binding()),
                    "per_objects" => Some(per_object_buffer.as_entire_binding()),
                    "materials" => Some(material_buffer.as_entire_binding()),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        });

        let vs_module = gbuffer_shader_module(device, "gbuffer vertex", shaders::gbuffer_vertex());
        let fs_module =
            gbuffer_shader_module(device, "gbuffer fragment", shaders::gbuffer_fragment());

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gbuffer pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let indirect_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("gbuffer indirect pipeline layout"),
                bind_group_layouts: &[Some(&bind_group_layout), Some(&indices_bind_group_layout)],
                immediate_size: 0,
            });

        let modules = (&vs_module, &fs_module);
        let buffers = [Some(Vertex::desc())];
        let create_pipeline = |label: &'static str,
                               motion: bool,
                               layout: &wgpu::PipelineLayout,
                               vertex_entry: &str| {
            let targets = gbuffer_targets(motion);
            let desc = GbufferPipeline {
                label,
                layout,
                vertex: (vertex_entry, &buffers),
                targets: &targets,
                depth_compare,
            };
            gbuffer_render_pipeline(device, modules, &desc, sample_count)
        };
        let pipeline = create_pipeline(
            "gbuffer pipeline",
            false,
            &pipeline_layout,
            shaders::gbuffer_generated::VS_ENTRY,
        );
        let indirect_pipeline = create_pipeline(
            "gbuffer indirect pipeline",
            false,
            &indirect_pipeline_layout,
            shaders::gbuffer_generated::VS_INDIRECT_ENTRY,
        );
        let motion_pipeline = create_pipeline(
            "gbuffer motion pipeline",
            true,
            &pipeline_layout,
            shaders::gbuffer_generated::VS_ENTRY,
        );
        let motion_indirect_pipeline = create_pipeline(
            "gbuffer motion indirect pipeline",
            true,
            &indirect_pipeline_layout,
            shaders::gbuffer_generated::VS_INDIRECT_ENTRY,
        );

        (
            pipeline,
            motion_pipeline,
            indirect_pipeline,
            motion_indirect_pipeline,
            bind_group_layout,
            indices_bind_group_layout,
            bind_group,
        )
    }

    /// Resolve target for one MSAA g-buffer float color layer: the stored
    /// single-sample view in MSAA mode, `None` at 1x (no resolve recorded —
    /// the 1x command stream is unchanged).
    ///
    /// In MSAA mode the `view` side must be a multisampled view of matching
    /// extent and format: the renderer's own g-buffer views (as
    /// [`render_scene`](Self::render_scene) passes) or same-extent custom 4x
    /// views. Depth and material-id never resolve (see [`MSAA_SAMPLE_COUNT`]).
    pub(super) fn gbuffer_resolve_target(
        &self,
        slot: GbufferResolveSlot,
    ) -> Option<&wgpu::TextureView> {
        let resolves = self.gbuffer.resolves.as_ref()?;
        Some(match slot {
            GbufferResolveSlot::Albedo => &resolves.albedo_view,
            GbufferResolveSlot::Normal => &resolves.normal_view,
            GbufferResolveSlot::WorldPosition => &resolves.world_position_view,
            GbufferResolveSlot::MaterialParams => &resolves.material_params_view,
            GbufferResolveSlot::Occlusion => &resolves.occlusion_view,
        })
    }

    /// Record the gbuffer pass: fills the five MRT targets + depth for
    /// `instance_count` uploaded instances of `mesh`.
    ///
    /// In MSAA mode the float layers resolve into the stored single-sample
    /// views; `g` must then be the renderer's own multisampled views (as
    /// [`render_scene`](Self::render_scene) passes). At 1x no resolve is
    /// recorded.
    pub fn render_gbuffer(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        instance_count: u32,
    ) {
        let batch = BatchDraw::Direct { instance_count };
        self.render_gbuffer_batch_with_custom((device, encoder), g, mesh, batch, &[]);
    }

    // qual:api — production entry for the frame wiring slice; in-tree
    // callers are tests until that slice lands.
    /// Record the gbuffer pass drawing the culler's compacted batch with
    /// one
    /// [`draw_indexed_indirect`](wgpu::RenderPass::draw_indexed_indirect):
    /// `culler.src_buffer` binds as `per_objects`, `culler.visible_indices`
    /// binds at group 1, and `culler.args_buffer` carries the draw (prepared
    /// by [`Culler::compact`](crate::gpu_culling::Culler::compact)). The
    /// vertex stage resolves `per_objects[visible_indices[instance]]`. The
    /// CPU fallback is [`render_gbuffer`](Self::render_gbuffer) (direct
    /// `draw_indexed` over the staged range).
    pub fn render_gbuffer_indirect(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        culler: &Culler,
    ) {
        let batch = BatchDraw::Indirect { culler };
        self.render_gbuffer_batch_with_custom((device, encoder), g, mesh, batch, &[]);
    }

    /// Record the gbuffer pass with per-entity custom draws: the shared
    /// `mesh` batch first, then each entry of `customs` in order — one
    /// render pass, cleared once.
    ///
    /// Slice 2c selection: when an indirect batch was armed for this
    /// frame (`prepare_indirect_batch`), the shared batch submits with
    /// one `draw_indexed_indirect` over the compacted records; otherwise — and for every custom entry in
    /// both modes — the classic direct `draw_indexed` records. Customs
    /// stay direct: single-instance draws gain nothing from indirect. A
    /// custom the frame's triangle culling covered (#235) draws the same
    /// count from its culled copy, whose dropped triangles are degenerate.
    ///
    /// [`SkinnedDraw::Cpu`] entries draw through the classic pipeline from
    /// their per-object slot; [`SkinnedDraw::Gpu`] entries draw through
    /// the skinned pipeline with their palette slot bound. A stale handle
    /// (at or past the last staged count) records no commands for that
    /// entry. With empty `customs` and no armed batch the command stream
    /// matches [`render_gbuffer`](Self::render_gbuffer) exactly
    /// (spheres-unchanged by construction).
    ///
    /// In MSAA mode `g` must be the renderer's own multisampled views (see
    /// [`render_gbuffer`](Self::render_gbuffer)).
    pub fn render_gbuffer_with_custom(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let guard = read_lock(&self.culler);
        let batch =
            select_shared_batch(self.indirect_batch_ready(), guard.as_ref(), instance_count);
        self.render_gbuffer_batch_with_custom((device, encoder), g, mesh, batch, customs);
    }

    /// Shared core of the gbuffer entry points: one cleared pass, the
    /// shared mesh batch submitted per [`BatchDraw`], then the custom
    /// entries in order.
    fn render_gbuffer_batch_with_custom(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        batch: BatchDraw<'_>,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let mut color_attachments = vec![
            Some(wgpu::RenderPassColorAttachment {
                view: g.albedo,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::Albedo),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.normal,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::Normal),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.material_id,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.world_position,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::WorldPosition),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.material_params,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::MaterialParams),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
        ];
        let motion = g.motion.is_some() && g.previous_depth.is_some();
        if let (Some(motion), Some(previous_depth)) = (g.motion, g.previous_depth) {
            color_attachments.push(Some(wgpu::RenderPassColorAttachment {
                view: motion,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }));
            color_attachments.push(Some(wgpu::RenderPassColorAttachment {
                view: previous_depth,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }));
        } else {
            // The non-temporal pipeline has trailing `None` targets at
            // locations 5 and 6; both matching attachment slots stay absent.
            color_attachments.push(None);
            color_attachments.push(None);
        }
        if let BatchDraw::Indirect { culler } = batch {
            // The compaction dispatch rides this frame encoder (no
            // extra submit): the draw below consumes the culler's
            // args/visible buffers directly, with no CPU readback.
            culler.record_compact(encoder);
        }
        // CPU frame culling (#337) lists the direct batch's camera slots.
        let listed = match batch {
            BatchDraw::Direct { instance_count } => self.camera_list(device, mesh, instance_count),
            BatchDraw::Indirect { .. } => self.indirect_camera_list(),
        };
        if let BatchDraw::Indirect { culler } = batch
            && let Some(pass) = self.occlusion_pass(device, g.depth, culler)
        {
            let targets = (color_attachments.as_slice(), g.depth, motion);
            // The meshlets take the two phases over for the levels they cull.
            let pyramid = &pass.pyramid.buffer;
            let meshlets = match listed.is_none() && self.meshlets_occluded() {
                true => self.record_meshlets_early((device, encoder), (batch, mesh), pyramid),
                false => None,
            };
            let draws = (mesh, culler, &pass);
            match meshlets {
                Some(meshlets) => {
                    let draws = (draws, &meshlets);
                    self.render_gbuffer_meshlets_occluded(device, encoder, draws, targets, customs);
                }
                None => self.render_gbuffer_occluded(device, encoder, draws, targets, customs),
            }
            return;
        }
        // Meshlet culling (#235): its dispatches follow the compaction.
        let meshlets = self.record_meshlets((device, encoder), batch, (mesh, listed.is_some()));
        // The shared entries' meshlet culling (#385): its dispatches
        // ride the same encoder, before the pass begins.
        let entry_draws = self.record_entry_meshlets((device, encoder), customs);
        let mut rpass = begin_gbuffer_pass(
            encoder,
            &color_attachments,
            g.depth,
            wgpu::LoadOp::Clear(self.scene_clear_depth()),
        );

        match (listed.as_ref(), meshlets.as_ref()) {
            (Some(listed), _) => self.draw_listed_batch(&mut rpass, mesh, listed, motion),
            (None, Some(meshlets)) => self.draw_meshlet_batch(&mut rpass, mesh, meshlets, motion),
            (None, None) => self.draw_shared_batch(device, &mut rpass, mesh, batch, motion),
        }
        self.draw_gbuffer_customs(device, &mut rpass, (customs, g.depth, &entry_draws), motion);
    }

    /// Test-only second shared batch, loading the first batch's colour and
    /// depth. This is a probe, not a production multi-batch frame path.
    #[cfg(test)]
    pub(super) fn append_test_batch(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        indirect: bool,
        require_meshlets: bool,
    ) -> bool {
        assert!(g.motion.is_none() && g.previous_depth.is_none());
        let guard = read_lock(&self.culler);
        let batch = if indirect {
            if !self.indirect_batch_ready() {
                return false;
            }
            let Some(culler) = guard.as_ref() else {
                return false;
            };
            BatchDraw::Indirect { culler }
        } else {
            BatchDraw::Direct { instance_count: 1 }
        };
        if let BatchDraw::Indirect { culler } = batch {
            culler.record_compact(encoder);
        }
        let meshlets = self.record_meshlets((device, encoder), batch, (mesh, false));
        let views = [
            g.albedo,
            g.normal,
            g.material_id,
            g.world_position,
            g.material_params,
        ];
        let mut attachments: Vec<_> = views
            .into_iter()
            .map(|view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })
            })
            .collect();
        attachments.extend([None, None]);
        let mut pass = begin_gbuffer_pass(encoder, &attachments, g.depth, wgpu::LoadOp::Load);
        match (indirect, meshlets.as_ref()) {
            (true, Some(meshlets)) => self.draw_meshlet_batch(&mut pass, mesh, meshlets, false),
            (true, None) if require_meshlets => return false,
            _ => self.draw_shared_batch(device, &mut pass, mesh, batch, false),
        }
        true
    }

    /// The two-phase occlusion variant of the g-buffer pass (#233, see the
    /// `occlusion` module): the first test, the early list and the custom
    /// entries into the cleared targets, the pyramid and the second test,
    /// then the late list into the loaded targets.
    fn render_gbuffer_occluded(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (mesh, culler, pass): (&Mesh, &Culler, &OcclusionPass),
        (color_attachments, depth, motion): GbufferPassTargets<'_, '_>,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let source = self.indirect_source_group(device, culler);
        pass.record_test(encoder, false);
        let entry = self.record_entry_meshlets((device, encoder), customs);
        {
            let cleared = wgpu::LoadOp::Clear(self.scene_clear_depth());
            let mut rpass = begin_gbuffer_pass(encoder, color_attachments, depth, cleared);
            self.draw_occlusion_lists(&mut rpass, (mesh, &source), &pass.early, motion);
            self.draw_gbuffer_customs(device, &mut rpass, (customs, depth, &entry), motion);
        }
        pass.pyramid.record(encoder);
        pass.record_test(encoder, true);
        let loaded: Vec<_> = color_attachments
            .iter()
            .map(|attachment| attachment.as_ref().map(load_attachment))
            .collect();
        let mut rpass = begin_gbuffer_pass(encoder, &loaded, depth, wgpu::LoadOp::Load);
        self.draw_occlusion_lists(&mut rpass, (mesh, &source), &pass.late, motion);
    }

    /// [`Self::render_gbuffer_occluded`] with the meshlets' two phases
    /// (#235, see the `meshlet_draw` module), the first meshlet phase
    /// recorded: the kept meshlets, the early lists of the levels past the
    /// culled ones and the custom entries into the cleared targets, the
    /// pyramid and both second phases, then the meshlets and the late lists
    /// of those levels into the loaded targets.
    fn render_gbuffer_meshlets_occluded(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        ((mesh, culler, pass), meshlets): ((&Mesh, &Culler, &OcclusionPass), &MeshletBatch),
        (color_attachments, depth, motion): GbufferPassTargets<'_, '_>,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let source = self.indirect_source_group(device, culler);
        let coarse = meshlets.coarse_from();
        pass.record_test(encoder, false);
        let entry = self.record_entry_meshlets((device, encoder), customs);
        {
            let cleared = wgpu::LoadOp::Clear(self.scene_clear_depth());
            let mut rpass = begin_gbuffer_pass(encoder, color_attachments, depth, cleared);
            self.draw_kept_meshlets(&mut rpass, mesh, meshlets, motion);
            let early = pass.early.get(coarse..).unwrap_or_default();
            self.draw_occlusion_lists(&mut rpass, (mesh, &source), early, motion);
            self.draw_gbuffer_customs(device, &mut rpass, (customs, depth, &entry), motion);
        }
        pass.pyramid.record(encoder);
        pass.record_test(encoder, true);
        let late = self.record_meshlets_late((device, encoder), &pass.pyramid.buffer);
        let loaded: Vec<_> = color_attachments
            .iter()
            .map(|attachment| attachment.as_ref().map(load_attachment))
            .collect();
        let mut rpass = begin_gbuffer_pass(encoder, &loaded, depth, wgpu::LoadOp::Load);
        if late {
            self.draw_kept_meshlets(&mut rpass, mesh, meshlets, motion);
        }
        let late_lists = pass.late.get(coarse..).unwrap_or_default();
        self.draw_occlusion_lists(&mut rpass, (mesh, &source), late_lists, motion);
    }

    /// Records the custom entries of a g-buffer pass over `depth` in order:
    /// CPU-skinned and static meshes through the classic pipeline (from
    /// their culled copy when the frame culled them, #235), GPU-skinned
    /// ones through the skinned pipeline with their palette slot bound —
    /// or, with recorded meshlet draws in `entry`, through the skinned
    /// indirect pipelines over their kept meshlets (#385).
    fn draw_gbuffer_customs(
        &self,
        device: &wgpu::Device,
        rpass: &mut wgpu::RenderPass<'_>,
        (customs, depth, entry): (
            &[CustomGbufferDraw<'_>],
            &wgpu::TextureView,
            &[Option<MeshletDraws>],
        ),
        motion: bool,
    ) {
        let culled = self.culled_frame(depth.texture());
        // Whether the frame draws the entries' recorded meshlets: a frame
        // A/B arm records the culling and skips only the per-meshlet
        // draws, so the entries fall through to the whole draw below and
        // both arms rasterize the same geometry (#385).
        let kept_drawn = !self.meshlet_state().entry.draws_off;
        for (index, custom) in customs.iter().enumerate() {
            match custom.draw {
                SkinnedDraw::Cpu => {
                    rpass.set_pipeline(if motion {
                        &self.gbuffer_motion_pipeline
                    } else {
                        &self.gbuffer_pipeline
                    });
                    {
                        let bind_group = read_lock(&self.gbuffer_bind_group);
                        rpass.set_bind_group(0, &*bind_group, &[]);
                    }
                    rpass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
                    let indices = bind_custom_indices(culled.as_deref(), rpass, (index, custom));
                    rpass.draw_indexed(
                        indices,
                        custom.color_level().base_vertex,
                        custom.instance_slot..custom.instance_slot + 1,
                    );
                }
                SkinnedDraw::Gpu(handle) => {
                    if handle.index()
                        >= self
                            .palette_count
                            .load(std::sync::atomic::Ordering::Relaxed)
                            as usize
                    {
                        continue;
                    }
                    // The entry's kept meshlets (#385), when the frame
                    // draws them: with the draws switched off (a frame A/B
                    // arm) the entry falls through to the whole draw below,
                    // so both arms rasterize the same geometry and differ
                    // only in the culling's cost.
                    let kept = entry.get(index).and_then(|draw| draw.as_ref());
                    if let Some(draws) = kept.filter(|_| kept_drawn) {
                        self.draw_entry_meshlets(device, rpass, custom, handle, draws, motion);
                        continue;
                    }
                    let palette = read_lock(&self.palette_buffer);
                    let previous_palette = read_lock(&self.previous_palette_buffer);
                    let per_object = read_lock(&self.per_object_buffer);
                    let material = read_lock(&self.material_buffer);
                    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("skinned gbuffer bind group"),
                        layout: &self.skinned_bind_group_layout,
                        entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| {
                            match r.name {
                                "camera" => Some(self.camera_buffer.as_entire_binding()),
                                "per_objects" => Some(per_object.as_entire_binding()),
                                "materials" => Some(material.as_entire_binding()),
                                "palette" => Some(palette_slot(&palette, handle.byte_offset())),
                                "previous_palette" => {
                                    Some(palette_slot(&previous_palette, handle.byte_offset()))
                                }
                                _ => None,
                            }
                        })
                        .unwrap_or_default(),
                    });
                    rpass.set_pipeline(if motion {
                        &self.skinned_motion_pipeline
                    } else {
                        &self.skinned_pipeline
                    });
                    rpass.set_bind_group(0, &bind_group, &[]);
                    rpass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
                    rpass.set_index_buffer(
                        custom.mesh.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    let level = custom.color_level();
                    rpass.draw_indexed(
                        level.indices(),
                        level.base_vertex,
                        custom.instance_slot..custom.instance_slot + 1,
                    );
                }
            }
        }
    }

    /// The indices group (group 1 of the indirect pipelines) over one
    /// compacted index range.
    fn indices_bind_group(
        &self,
        device: &wgpu::Device,
        indices: wgpu::BufferBinding<'_>,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gbuffer indices bind group"),
            layout: &self.gbuffer_indices_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(indices),
            }],
        })
    }

    /// The indices groups of `culler`, one per LOD region (#126), cached
    /// across frames like the source group: the culler's buffers never
    /// move without re-creating it, which clears the cache.
    pub(super) fn culler_indices_groups(
        &self,
        device: &wgpu::Device,
        culler: &Culler,
    ) -> Vec<wgpu::BindGroup> {
        let cached = read_lock(&self.indirect_indices_bind_group).clone();
        if cached.len() == culler.regions() as usize {
            return cached;
        }
        let groups: Vec<_> = (0..culler.regions())
            .map(|level| self.indices_bind_group(device, culler.level_indices(level)))
            .collect();
        *write_lock(&self.indirect_indices_bind_group) = groups.clone();
        groups
    }

    /// Records the camera-listed direct batch (#337): the indirect vertex
    /// entry over the staged per-object buffer, drawing the list's instance
    /// range of the bound list buffer (nothing when the camera sees none).
    fn draw_listed_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        listed: &ListedBatch,
        motion: bool,
    ) {
        let Some(indices) = listed.indices.as_ref() else {
            return;
        };
        rpass.set_pipeline(match motion {
            true => &self.gbuffer_motion_indirect_pipeline,
            false => &self.gbuffer_indirect_pipeline,
        });
        rpass.set_bind_group(0, &*read_lock(&self.gbuffer_bind_group), &[]);
        rpass.set_bind_group(1, indices, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        listed.draw(rpass, mesh);
    }

    /// Records the shared mesh batch: classic `draw_indexed` over the
    /// staged per-object buffer ([`BatchDraw::Direct`]) or one
    /// [`draw_indexed_indirect`](wgpu::RenderPass::draw_indexed_indirect)
    /// per drawn LOD level over the culler's compacted batch
    /// ([`BatchDraw::Indirect`]). The indirect bind groups are cached
    /// across frames (rebuilt after a culler rebuild or a material-table
    /// growth).
    fn draw_shared_batch(
        &self,
        device: &wgpu::Device,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        batch: BatchDraw<'_>,
        motion: bool,
    ) {
        let indirect = matches!(batch, BatchDraw::Indirect { .. });
        rpass.set_pipeline(match (motion, indirect) {
            (true, true) => &self.gbuffer_motion_indirect_pipeline,
            (true, false) => &self.gbuffer_motion_pipeline,
            (false, true) => &self.gbuffer_indirect_pipeline,
            (false, false) => &self.gbuffer_pipeline,
        });
        match batch {
            BatchDraw::Direct { instance_count } => {
                {
                    let bind_group = read_lock(&self.gbuffer_bind_group);
                    rpass.set_bind_group(0, &*bind_group, &[]);
                }
                rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                rpass.draw_indexed(0..mesh.num_indices, 0, 0..instance_count);
            }
            BatchDraw::Indirect { culler } => {
                let source = self.indirect_source_group(device, culler);
                let groups = self.culler_indices_groups(device, culler);
                rpass.set_bind_group(0, &source, &[]);
                rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                draw_culled_levels(rpass, culler, &groups);
            }
        }
    }
}

/// One skinned entry's palette slot at `offset` in `palette`.
fn palette_slot(palette: &wgpu::Buffer, offset: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: palette,
        offset,
        size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
    })
}

impl Renderer3D {
    /// The skinned g-buffer pipelines (whole and indirect) over
    /// `layouts`: the classic and motion fragment targets over the
    /// skinned vertex stage. The caller supplies `layouts` — the
    /// single-group layout for the whole-level draws
    /// ([`create_skinned_pipeline`](Self::create_skinned_pipeline)),
    /// or the two-group layout (the skinned bind-group layout, then
    /// the g-buffer's indices layout) for the meshlet entry draws.
    /// `labels` names the two pipelines.
    pub(super) fn create_skinned_gbuffer_pipelines(
        device: &wgpu::Device,
        layouts: &[Option<&wgpu::BindGroupLayout>],
        sample_count: u32,
        depth_compare: wgpu::CompareFunction,
        labels: (&'static str, &'static str),
    ) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
        let vs_module = gbuffer_shader_module(
            device,
            "skinned gbuffer vertex",
            wgsl_vertex_source_skinned(),
        );
        let fs_module = gbuffer_shader_module(
            device,
            "skinned gbuffer fragment",
            shaders::gbuffer_fragment(),
        );
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinned gbuffer pipeline layout"),
            bind_group_layouts: layouts,
            immediate_size: 0,
        });
        let mut targets = vec![
            gbuffer_float_target(wgpu::TextureFormat::Rgba8Unorm),
            gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            gbuffer_integer_target(wgpu::TextureFormat::R16Uint),
            gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            gbuffer_float_target(wgpu::TextureFormat::Rgba16Float),
            None,
            None,
        ];
        let create_pipeline = |label: &'static str, targets: &[Option<wgpu::ColorTargetState>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &vs_module,
                    entry_point: Some(skinned_entry_point()),
                    buffers: &[Some(SkinnedVertex::desc())],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &fs_module,
                    entry_point: Some(shaders::gbuffer_generated::FS_ENTRY),
                    targets,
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
        };
        let pipeline = create_pipeline(labels.0, &targets);
        targets[5] = gbuffer_float_target(wgpu::TextureFormat::Rg16Float);
        targets[6] = gbuffer_integer_target(wgpu::TextureFormat::R16Uint);
        let motion_pipeline = create_pipeline(labels.1, &targets);
        (pipeline, motion_pipeline)
    }
    /// The indirect variant of [`Self::create_skinned_gbuffer_pipelines`]:
    /// the indices layout rides as group 1 for the kept meshlets' lists.
    pub(crate) fn create_skinned_indirect_pipelines(
        device: &wgpu::Device,
        skinned_layout: &wgpu::BindGroupLayout,
        indices_layout: &wgpu::BindGroupLayout,
        sample_count: u32,
        depth_compare: wgpu::CompareFunction,
    ) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
        Self::create_skinned_gbuffer_pipelines(
            device,
            &[Some(skinned_layout), Some(indices_layout)],
            sample_count,
            depth_compare,
            (
                "skinned indirect gbuffer pipeline",
                "skinned indirect gbuffer motion pipeline",
            ),
        )
    }
}

/// The color attachments, the depth view and the motion switch of a
/// g-buffer pass.
type GbufferPassTargets<'s, 'a> = (
    &'s [Option<wgpu::RenderPassColorAttachment<'a>>],
    &'s wgpu::TextureView,
    bool,
);

/// Begins a g-buffer pass over `color_attachments` and `depth`, whose depth
/// is cleared or loaded per `depth_load`.
fn begin_gbuffer_pass<'e>(
    encoder: &'e mut wgpu::CommandEncoder,
    color_attachments: &[Option<wgpu::RenderPassColorAttachment<'_>>],
    depth: &wgpu::TextureView,
    depth_load: wgpu::LoadOp<f32>,
) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("gbuffer pass"),
        color_attachments,
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: depth_load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// `attachment` with its color loaded instead of cleared: the second
/// occlusion pass keeps what the first one wrote.
fn load_attachment<'a>(
    attachment: &wgpu::RenderPassColorAttachment<'a>,
) -> wgpu::RenderPassColorAttachment<'a> {
    wgpu::RenderPassColorAttachment {
        view: attachment.view,
        depth_slice: attachment.depth_slice,
        resolve_target: attachment.resolve_target,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Load,
            store: attachment.ops.store,
        },
    }
}

/// One textured g-buffer draw: a mesh slice of the uploaded instance buffer
/// and the material textures that draw samples.
///
/// Several draws share one render pass. The pass clears color and depth on
/// entry and then loads, so a later material does not erase an earlier one.
pub struct TexturedGbufferDraw<'a> {
    /// Mesh to rasterize.
    pub mesh: &'a Mesh,
    /// First instance in the buffer uploaded with [`Renderer3D::upload_instances`].
    pub instance_offset: u32,
    /// How many instances to draw from [`Self::instance_offset`].
    pub instance_count: u32,
    /// Role textures for this draw.
    pub textures: &'a crate::textures::MaterialTextureSet,
    /// Cache that owns [`Self::textures`].
    pub cache: &'a crate::textures::TextureCache,
}

/// On-demand g-buffer that samples one material's textures.
///
/// Five role textures per draw, under the WebGPU floor of 16 sampled
/// textures per stage. The untextured pipeline is a different object and
/// is not rebuilt.
pub struct TexturedGbufferPass {
    pipeline: wgpu::RenderPipeline,
    emissive_identity_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    fallback_color: crate::textures::GpuTexture,
    fallback_data: crate::textures::GpuTexture,
    sampler: wgpu::Sampler,
}

/// Pipeline writing white to the three repurposed emissive lanes only.
fn create_emissive_identity_pipeline(
    device: &wgpu::Device,
    fs_module: &wgpu::ShaderModule,
    sample_count: u32,
) -> wgpu::RenderPipeline {
    let quad = gbuffer_shader_module(
        device,
        "emissive identity vertex",
        shaders::lighting_generated::wgsl_vertex_source(),
    );
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("emissive identity layout"),
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    let targets = [
        None,
        None,
        None,
        gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
        Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::Rgba16Float,
            blend: None,
            write_mask: wgpu::ColorWrites::BLUE,
        }),
    ];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("emissive identity"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &quad,
            entry_point: Some(shaders::lighting_generated::VS_ENTRY),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fs_module,
            entry_point: Some(shaders::gbuffer_generated::EMISSIVE_IDENTITY_FS_ENTRY),
            targets: &targets,
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        // The g-buffer it loads is multisampled at 4x: a 1x pipeline would
        // fail render-pass validation.
        multisample: wgpu::MultisampleState {
            count: sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

/// Fill the emissive factors without modifying the other material lanes.
fn render_emissive_identity(
    encoder: &mut wgpu::CommandEncoder,
    g: &GbufferTargets<'_>,
    pipeline: &wgpu::RenderPipeline,
) {
    let load = |view| {
        Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })
    };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("mixed legacy emissive identity"),
        color_attachments: &[
            None,
            None,
            None,
            load(g.world_position),
            load(g.material_params),
        ],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
}

impl Renderer3D {
    /// Record legacy shared/custom geometry and textured draws into one
    /// g-buffer at 1× or 4×. Legacy draws precede textured draws and both use the same
    /// depth buffer with `Less` comparison; equal-depth legacy fragments win.
    /// Shared targets and depth are cleared once, and material AO is cleared
    /// to one before textured fragments overwrite it. Shade the result with
    /// [`Self::render_lighting_textured`], supplying `occlusion` as AO.
    ///
    /// Textured draws use the non-skinned vertex pipeline. The caller must
    /// combine material AO with screen-space AO separately. The textured
    /// lighting path reads quantized g-buffer color even for legacy draws;
    /// use [`Self::render_gbuffer_with_custom`] and [`Self::render_lighting`]
    /// for the unchanged texture-off path.
    /// In this opt-in path `world_position.xy` and `material_params.z` carry
    /// linear emissive-map RGB, including white for legacy geometry. Custom
    /// consumers must reconstruct position from depth and obtain IOR from the
    /// material table.
    ///
    /// # Errors
    /// Returns an error if the textured pipeline was not initialized.
    ///
    /// # Panics
    /// Panics unless `occlusion` is `Rg8Unorm`, multisampled exactly like the
    /// renderer, and renderable. At 4× it resolves into the renderer's
    /// occlusion view. Motion targets remain unsupported: they do not fit
    /// beside the occlusion attachment.
    #[allow(clippy::too_many_arguments)]
    // qual:allow(srp, max_parameters=8) reason: "legacy custom draws and textured draws share one depth target"
    pub fn render_gbuffer_mixed(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        occlusion: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        customs: &[CustomGbufferDraw<'_>],
        textured: &[TexturedGbufferDraw<'_>],
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        self.assert_textured_gbuffer_supported(g);
        self.render_gbuffer_with_custom(device, encoder, g, mesh, instance_count, customs);
        self.render_gbuffer_textured_impl(device, encoder, g, occlusion, textured, true)
    }

    // qual:allow(srp, slm) reason: "the check only reads the renderer sample count and the motion targets"
    fn assert_textured_gbuffer_supported(&self, g: &GbufferTargets<'_>) {
        assert!(
            self.sample_count == 1 || self.sample_count == 4,
            "textured g-buffer supports 1x and 4x"
        );
        assert!(
            g.motion.is_none() && g.previous_depth.is_none(),
            "textured g-buffer does not write motion"
        );
    }

    /// Build the textured g-buffer pipeline and its white fallbacks.
    ///
    /// A second call is a no-op. Unbound roles sample the white fallback;
    /// an unbound normal is shaded at scale `0` (exact geometric normal).
    // qual:allow(complexity, max_function_lines=120) reason: "one pipeline: layouts, targets and the two shader modules"
    pub fn ensure_textured_gbuffer(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.textured_gbuffer.is_some() {
            return;
        }
        let Ok(white) = crate::textures::CpuImage::from_rgba8(1, 1, vec![255; 4]) else {
            return;
        };
        let Ok(fallback_color) =
            crate::textures::upload_texture(device, queue, &white, crate::TextureRole::BaseColor)
        else {
            return;
        };
        let Ok(fallback_data) = crate::textures::upload_texture(
            device,
            queue,
            &white,
            crate::TextureRole::MetallicRoughness,
        ) else {
            return;
        };
        let sampler = device.create_sampler(&crate::textures::sampler_descriptor_for_role(
            crate::TextureRole::BaseColor,
            self.material_anisotropy,
        ));
        let mut resources = Vec::new();
        for resource in shaders::gbuffer_generated::GBUFFER_RESOURCES {
            if resource.name == "camera" || resource.name == "per_objects" {
                resources.push(resource);
            }
        }
        resources.extend_from_slice(&shaders::gbuffer_generated::TEXTURED_GBUFFER_RESOURCES);
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> = resources
            .iter()
            .map(|resource| shaders::bgl_entry(resource, false))
            .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("textured gbuffer layout"),
            entries: &bgl_entries,
        });
        // qual:allow(dry, fragment) reason: "the two shader modules mirror the untextured pipeline's module pair"
        let vs_module = gbuffer_shader_module(
            device,
            "textured gbuffer vertex",
            shaders::gbuffer_generated::wgsl_vertex_source(),
        );
        let fs_module = gbuffer_shader_module(
            device,
            "textured gbuffer fragment",
            shaders::gbuffer_generated::wgsl_source(),
        );
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("textured gbuffer pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let targets = [
            gbuffer_float_target(wgpu::TextureFormat::Rgba8Unorm),
            gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            gbuffer_integer_target(wgpu::TextureFormat::R16Uint),
            gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            gbuffer_float_target(wgpu::TextureFormat::Rgba16Float),
            None,
            None,
            // 26 bytes for the shared targets plus 2 here: 28 of WebGPU's
            // 32-byte budget. Lighting samples red.
            gbuffer_float_target(wgpu::TextureFormat::Rg8Unorm),
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("textured gbuffer pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vs_module,
                entry_point: Some(shaders::gbuffer_generated::VS_ENTRY),
                buffers: &[Some(crate::mesh::Vertex::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fs_module,
                entry_point: Some(shaders::gbuffer_generated::TEXTURED_FS_ENTRY),
                targets: &targets,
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
        let emissive_identity_pipeline =
            create_emissive_identity_pipeline(device, &fs_module, self.sample_count);
        self.textured_gbuffer = Some(TexturedGbufferPass {
            pipeline,
            emissive_identity_pipeline,
            bind_group_layout,
            fallback_color,
            fallback_data,
            sampler,
        });
    }

    /// Draw every entry of `draws` into the g-buffer in one pass.
    ///
    /// The pass clears color and depth once, then each draw loads what the
    /// previous one stored. `occlusion` is `Rg8Unorm`; its red lane is the
    /// occlusion factor. Pass its view as the lighting pass's AO texture to
    /// darken ambient and IBL only. Combining that factor with screen-space
    /// AO is the caller's job ([`crate::normal_map::combine_occlusion`] is the
    /// CPU reference, not a frame pass). Emissive map RGB replaces the
    /// world-position XY and material-params Z lanes, as in mixed frames.
    ///
    /// Requires [`ensure_textured_gbuffer`](Self::ensure_textured_gbuffer),
    /// `sample_count == 1`, and `g.motion` / `g.previous_depth` of `None`.
    /// The entry does not write motion, and the occlusion attachment is not
    /// multisampled, so a 4× target or a TAA history would be a validation
    /// error or a stale vector. An `Rgba16Float` occlusion target does not
    /// fit: the five shared targets already cost 26 of the 32 bytes per
    /// sample in the WebGPU pixel-byte-cost table (`Rgba8Unorm` counts as 8).
    ///
    /// # Errors
    /// Returns an error when the textured pipeline was not initialized.
    ///
    /// # Panics
    /// Panics if multisampling is not 1× or 4×, or either motion target is present.
    // qual:test_helper
    pub fn render_gbuffer_textured(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        occlusion: &wgpu::TextureView,
        draws: &[TexturedGbufferDraw<'_>],
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        self.assert_textured_gbuffer_supported(g);
        self.render_gbuffer_textured_impl(device, encoder, g, occlusion, draws, false)
    }

    #[allow(clippy::too_many_arguments)]
    // qual:allow(complexity, max_function_lines=152) reason: "one pass builds a bind group per material and then the attachments"
    // qual:allow(srp, max_parameters=6) reason: "the device, the encoder, the targets, the occlusion view and the draws"
    fn render_gbuffer_textured_impl(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        occlusion: &wgpu::TextureView,
        draws: &[TexturedGbufferDraw<'_>],
        load_shared: bool,
    ) -> Result<(), crate::frame_exec::TexturedFrameError> {
        let Some(pass) = self.textured_gbuffer.as_ref() else {
            return Err(crate::frame_exec::TexturedFrameError::PipelineNotInitialized);
        };
        if load_shared {
            render_emissive_identity(encoder, g, &pass.emissive_identity_pipeline);
        }
        let material = read_lock(&self.material_buffer);
        let per_object = read_lock(&self.per_object_buffer);
        let mut resources = Vec::new();
        for resource in shaders::gbuffer_generated::GBUFFER_RESOURCES {
            if resource.name == "camera" || resource.name == "per_objects" {
                resources.push(resource);
            }
        }
        resources.extend_from_slice(&shaders::gbuffer_generated::TEXTURED_GBUFFER_RESOURCES);
        let mut bind_groups = Vec::with_capacity(draws.len());
        for draw in draws {
            let view = |role| {
                Self::material_view(
                    draw.textures,
                    draw.cache,
                    &pass.fallback_color.view,
                    &pass.fallback_data.view,
                    role,
                )
            };
            let base_view = view(crate::TextureRole::BaseColor);
            let mr_view = view(crate::TextureRole::MetallicRoughness);
            let emissive_view = view(crate::TextureRole::Emissive);
            let normal_view = view(crate::TextureRole::Normal);
            let occlusion_view = view(crate::TextureRole::Occlusion);
            let factors = draw.textures.map_factors(draw.cache);
            let map_factors = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("gbuffer map factors"),
                contents: bytemuck::bytes_of(&factors),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("textured gbuffer bind group"),
                layout: &pass.bind_group_layout,
                entries: &shaders::bind_group_entries(&resources, |resource| match resource.name {
                    "camera" => Some(self.camera_buffer.as_entire_binding()),
                    "per_objects" => Some(per_object.as_entire_binding()),
                    "materials" => Some(material.as_entire_binding()),
                    "base_color_tex" => Some(wgpu::BindingResource::TextureView(base_view)),
                    "metallic_roughness_tex" => Some(wgpu::BindingResource::TextureView(mr_view)),
                    "emissive_tex" => Some(wgpu::BindingResource::TextureView(emissive_view)),
                    "normal_tex" => Some(wgpu::BindingResource::TextureView(normal_view)),
                    "occlusion_tex" => Some(wgpu::BindingResource::TextureView(occlusion_view)),
                    "material_sampler" => Some(wgpu::BindingResource::Sampler(&pass.sampler)),
                    "map_factors" => Some(map_factors.as_entire_binding()),
                    _ => None,
                })
                .unwrap_or_default(),
            });
            bind_groups.push((
                bind_group,
                map_factors,
                draw.mesh,
                draw.instance_offset,
                draw.instance_count,
            ));
        }
        let attachment = |view, resolve, load| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: resolve,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })
        };
        let shared_load = if load_shared {
            wgpu::LoadOp::Load
        } else {
            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
        };
        let color_attachments = [
            attachment(
                g.albedo,
                self.gbuffer_resolve_target(GbufferResolveSlot::Albedo),
                shared_load,
            ),
            attachment(
                g.normal,
                self.gbuffer_resolve_target(GbufferResolveSlot::Normal),
                shared_load,
            ),
            attachment(g.material_id, None, shared_load),
            attachment(
                g.world_position,
                self.gbuffer_resolve_target(GbufferResolveSlot::WorldPosition),
                shared_load,
            ),
            attachment(
                g.material_params,
                self.gbuffer_resolve_target(GbufferResolveSlot::MaterialParams),
                shared_load,
            ),
            None,
            None,
            attachment(
                occlusion,
                self.gbuffer_resolve_target(GbufferResolveSlot::Occlusion),
                wgpu::LoadOp::Clear(wgpu::Color::WHITE),
            ),
        ];
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("textured gbuffer pass"),
            color_attachments: &color_attachments,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: g.depth,
                depth_ops: Some(wgpu::Operations {
                    load: if load_shared {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(self.scene_clear_depth())
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_pipeline(&pass.pipeline);
        for (bind_group, _factors, mesh, offset, count) in &bind_groups {
            rpass.set_bind_group(0, bind_group, &[]);
            rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
            rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            let end = offset + count;
            rpass.draw_indexed(0..mesh.num_indices, 0, *offset..end);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "gbuffer_mixed_gpu.rs"]
mod mixed_gpu;

#[cfg(test)]
mod textured_gbuffer_tests {
    use super::GbufferTargets;

    #[test]
    fn a_missing_textured_pipeline_is_an_error_not_a_panic() {
        let Some((device, _queue)) = crate::try_headless_device() else {
            return;
        };
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: 4,
            height: 4,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let mut renderer = super::Renderer3D::new(&device, &config, 1);
        renderer.textured_gbuffer = None;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("textured gbuffer probe"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let g = GbufferTargets {
            albedo: &view,
            normal: &view,
            material_id: &view,
            world_position: &view,
            material_params: &view,
            depth: &view,
            motion: None,
            previous_depth: None,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("missing textured gbuffer"),
        });
        let error = renderer
            .render_gbuffer_textured(&device, &mut encoder, &g, &view, &[])
            .expect_err("the pipeline was never initialized");
        assert!(matches!(
            error,
            crate::frame_exec::TexturedFrameError::PipelineNotInitialized
        ));
    }
}
