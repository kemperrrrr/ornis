//! Renderer construction: `new` variants plus the legacy core resources (uniform buffers, PBR pipeline, palette store, render target) owned by `Renderer3D`.
use super::ao::ao_white_staging_bytes;
use super::*;
/// Usage of the per-object record buffer (growth keeps it, see
/// `grown_storage_buffer`). `COPY_SRC` feeds the attach motion history: the
/// GPU-IK pass publishes the model it wrote, never reading it back.
const PER_OBJECT_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Axes of a world-space camera eye stored as `[x, y, z]`.
const CAMERA_EYE_AXES: usize = 3;

impl Renderer3D {
    /// Host-filled `COPY_SRC` buffer (IBL and AO white staging).
    fn copy_src_staging(
        device: &wgpu::Device,
        label: &'static str,
        contents: &[u8],
    ) -> wgpu::Buffer {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents,
            usage: wgpu::BufferUsages::COPY_SRC,
        })
    }

    /// Build every pipeline/target for `surface_config`'s format and extent.
    ///
    /// `sample_count` is [`normalize_sample_count`]ed to `{1, 4}` on entry:
    /// pass [`MSAA_SAMPLE_COUNT`] for the native 4x path (after gating it
    /// through [`negotiate_sample_count` against the adapter — `new` only
    /// sees the device, so it cannot capability-gate itself), `1` (or
    /// anything else) for single-sample. The fullscreen lighting output
    /// stays single-sample in all modes (a fullscreen triangle has no edges
    /// for MSAA to smooth; resolving it would be a 4x-cost no-op), while the
    /// g-buffer/forward geometry layers go multisampled with resolve at 4x.
    ///
    /// Capacity starts at 256 instances / 64 materials and grows on
    /// demand: [`upload_instances`](Self::upload_instances) and
    /// [`upload_materials`](Self::upload_materials) reallocate (and rebind)
    /// their buffers when a frame needs more, so scenes are never silently
    /// truncated. Zero-sized extents are clamped to 1 pixel.
    pub fn new(
        device: &wgpu::Device,
        surface_config: &wgpu::SurfaceConfiguration,
        sample_count: u32,
    ) -> Self {
        Self::new_with_large_world(
            device,
            surface_config,
            sample_count,
            crate::large_world::LargeWorldConfig::COMPATIBILITY,
        )
    }

    /// [`Self::new`] with an explicit large-world convention. Compatibility
    /// is the default of [`Self::new`]; [`crate::LargeWorldConfig::LARGE_WORLD`]
    /// enables reverse-Z, infinite perspective far and camera-relative
    /// uploads. Scene pipelines bake the matching depth compare.
    pub fn new_with_large_world(
        device: &wgpu::Device,
        surface_config: &wgpu::SurfaceConfiguration,
        sample_count: u32,
        large_world: crate::large_world::LargeWorldConfig,
    ) -> Self {
        let sample_count = normalize_sample_count(sample_count);
        let max_objects = INITIAL_MAX_OBJECTS;
        let max_materials = INITIAL_MAX_MATERIALS;
        let format = surface_config.format;
        let width = surface_config.width.max(1);
        let height = surface_config.height.max(1);

        let buffers = Self::create_core_buffers(device, max_objects, max_materials);
        // Clustered-light state binds the shared camera buffer, so it is
        // created before every pass bind group that resolves its names.
        let clusters = ClusteredLights::new(device, &buffers.camera);
        let (shadow_maps, shadow_views, shadow_array_view, shadow_vp_buffers, shadow_sampler) =
            Self::create_shadow_targets(device);
        let (shadow_cube_maps, shadow_cube_views, shadow_cube_array_view, shadow_cube_vp_buffers) =
            Self::create_shadow_cube_targets(device);
        let atlas_side = device
            .limits()
            .max_texture_dimension_2d
            .clamp(shadow_atlas::ATLAS_MIN_TILE, shadow_atlas::ATLAS_MAX_SIDE);
        let atlas_clear_pipeline = Self::create_atlas_clear_pipeline(device);
        let atlas_vp_buffers = super::shadows::create_atlas_vp_buffers(device);
        let (csm_maps, csm_views, csm_array_view, csm_vp_buffers) =
            Self::create_csm_targets(device);
        let ibl = crate::ibl::black_targets(device);
        let ibl_staging =
            Self::copy_src_staging(device, "ibl staging", &crate::ibl::initial_staging_bytes());
        let (bind_group_layout, bind_group) = Self::create_pbr_bind_group(
            device,
            &buffers,
            &shadow_array_view,
            &shadow_sampler,
            &shadow_cube_array_view,
            &csm_array_view,
            &ibl,
            &clusters,
        );
        let pipeline = Self::create_pbr_pipeline(
            device,
            surface_config,
            sample_count,
            &bind_group_layout,
            large_world.depth.depth_compare(),
        );
        // The deferred lighting output is a fullscreen triangle: MSAA would
        // resolve four identical samples per pixel at 4x memory cost, so it
        // stays single-sample in all modes (the lighting pipeline's
        // `multisample.count` is 1 to match).
        let (pbr_texture, pbr_texture_view) = Self::create_render_target(
            device,
            width,
            height,
            DEFERRED_HDR_FORMAT,
            SINGLE_SAMPLE_COUNT,
        );

        let gbuffer = Self::create_gbuffer(device, width, height, sample_count);
        let (
            gbuffer_pipeline,
            gbuffer_motion_pipeline,
            gbuffer_indirect_pipeline,
            gbuffer_motion_indirect_pipeline,
            gbuffer_bind_group_layout,
            gbuffer_indices_bind_group_layout,
            gbuffer_bind_group,
        ) = Self::create_gbuffer_pipeline(
            device,
            &buffers.camera,
            &buffers.per_object,
            &buffers.material,
            sample_count,
            large_world.depth.depth_compare(),
        );
        let shadow_pipeline =
            Self::create_shadow_pipeline(device, &gbuffer_bind_group_layout, false);
        let shadow_cube_pipeline =
            Self::create_shadow_pipeline(device, &gbuffer_bind_group_layout, true);
        let palette_buffer = Self::create_palette_buffer(device, 1);
        let previous_palette_buffer = Self::create_palette_buffer(device, 1);
        let palette_history = Self::create_palette_buffer(device, 1);
        let attach_model_history = Self::create_attach_history_buffer(device, max_objects);
        let (skinned_pipeline, skinned_motion_pipeline, skinned_bind_group_layout) =
            Self::create_skinned_pipeline(
                device,
                &buffers.camera,
                &buffers.per_object,
                &buffers.material,
                &palette_buffer,
                &previous_palette_buffer,
                sample_count,
                large_world.depth.depth_compare(),
            );
        let (skinned_indirect_pipeline, skinned_indirect_motion_pipeline) =
            Self::create_skinned_indirect_pipelines(
                device,
                &skinned_bind_group_layout,
                &gbuffer_indices_bind_group_layout,
                sample_count,
                large_world.depth.depth_compare(),
            );
        let skinned_shadow_pipeline =
            Self::create_skinned_shadow_pipeline(device, &skinned_bind_group_layout, false);
        let skinned_shadow_cube_pipeline =
            Self::create_skinned_shadow_pipeline(device, &skinned_bind_group_layout, true);
        let lighting_pass = Self::create_lighting_pass(device, &pbr_texture_view, sample_count);
        let forward_pass = Self::create_forward_pass(
            device,
            &buffers.camera,
            &buffers.per_object,
            &buffers.material,
            &buffers.lighting,
            &shadow_array_view,
            &shadow_sampler,
            &shadow_cube_array_view,
            &csm_array_view,
            &ibl,
            &clusters,
            &gbuffer_indices_bind_group_layout,
            width,
            height,
            sample_count,
            TransparencyOptions::default(),
            large_world.depth.depth_compare(),
        );
        let composite_pass = Self::create_composite_pass(device, format);
        let bloom_pass = Self::create_bloom_pass(device);
        let fog = Self::create_fog_pass(device, format, sample_count);
        let sky = Self::create_sky_pass(device, sample_count, width, height);
        let ao_passes = Self::create_ao_passes(device, sample_count);
        let aa_passes = Self::create_aa_passes(device, format, sample_count);
        let ao_white_staging =
            Self::copy_src_staging(device, "ao white staging", &ao_white_staging_bytes());
        let composite_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("composite sampler"),
            ..crate::flags::SamplerKind::LinearClamp.descriptor()
        });

        Self {
            camera_buffer: buffers.camera,
            per_object_buffer: std::sync::RwLock::new(buffers.per_object),
            previous_instance_models: std::sync::RwLock::new(std::collections::HashMap::new()),
            record_cache: std::sync::RwLock::new(Default::default()),
            material_buffer: std::sync::RwLock::new(buffers.material),
            lighting_buffer: buffers.lighting,
            outline: std::sync::Mutex::new(None),
            _bind_group_layout: bind_group_layout,
            _bind_group: bind_group,
            _pipeline: pipeline,
            pbr_texture,
            pbr_texture_view,
            sample_count,
            exposure: 1.0,
            material_anisotropy: AnisotropyLevel::DEFAULT,
            large_world,
            camera_eye: std::sync::RwLock::new([0.0; CAMERA_EYE_AXES]),
            previous_camera_eye: std::sync::RwLock::new([0.0; CAMERA_EYE_AXES]),
            camera_infinite_far: std::sync::atomic::AtomicBool::new(false),
            textured_draw_error: std::sync::Mutex::new(
                crate::frame_exec::TexturedDrawFault::default(),
            ),
            decal_state: std::sync::RwLock::default(),
            particle_state: std::sync::RwLock::default(),
            transparency: TransparencyOptions::default(),
            max_objects: std::sync::atomic::AtomicU32::new(max_objects),
            max_materials: std::sync::atomic::AtomicU32::new(max_materials),
            format,
            output_format: std::sync::RwLock::new(None),
            window_view: std::sync::RwLock::new(super::window_view::WindowView::default()),
            width,
            height,
            gbuffer,
            gbuffer_pipeline,
            gbuffer_motion_pipeline,
            gbuffer_indirect_pipeline,
            gbuffer_motion_indirect_pipeline,
            gbuffer_bind_group_layout,
            gbuffer_indices_bind_group_layout,
            gbuffer_bind_group: std::sync::RwLock::new(gbuffer_bind_group),
            indirect_bind_group: std::sync::RwLock::new(None),
            indirect_indices_bind_group: std::sync::RwLock::new(Vec::new()),
            skinned_pipeline,
            skinned_motion_pipeline,
            skinned_indirect_pipeline,
            skinned_indirect_motion_pipeline,
            skinned_bind_group_layout,
            skinned_shadow_pipeline,
            skinned_shadow_cube_pipeline,
            palette_buffer: std::sync::RwLock::new(palette_buffer),
            previous_palette_buffer: std::sync::RwLock::new(previous_palette_buffer),
            palette_history: std::sync::RwLock::new(palette_history),
            previous_ik_slots: std::sync::RwLock::new(std::collections::HashMap::new()),
            attach_model_history: std::sync::RwLock::new(attach_model_history),
            previous_attach_slots: std::sync::RwLock::new(std::collections::HashMap::new()),
            previous_attach_palette_slots: std::sync::RwLock::new(std::collections::HashMap::new()),
            history_source: std::sync::RwLock::new(Self::create_history_source_buffer(
                device,
                max_objects,
            )),
            published_history: std::sync::RwLock::new(crate::ik::HistoryAlignment::default()),
            history_generation: std::sync::atomic::AtomicU32::new(1),
            history_slots: std::sync::atomic::AtomicU32::new(0),
            staged_attach_slots: std::sync::RwLock::new(std::collections::HashMap::new()),
            attach_motion: std::sync::RwLock::new(std::collections::HashMap::new()),
            previous_skin_palettes: std::sync::RwLock::new(std::collections::HashMap::new()),
            custom_mesh_cache: std::sync::RwLock::new(super::mesh_cache::CustomMeshCache::default()),
            plain_geometry: std::sync::Mutex::default(),
            morph_compute: crate::morph::MorphCompute::new(device),
            ik_compute: crate::ik::IkCompute::new(device),
            sample_compute: crate::sample::SampleCompute::new(device),
            sample_buffers: std::sync::Mutex::new(None),
            ik_buffer_cache: std::sync::Mutex::new(crate::ik::IkBufferCache::default()),
            max_palettes: std::sync::atomic::AtomicU32::new(1),
            palette_count: std::sync::atomic::AtomicU32::new(0),
            culler: std::sync::RwLock::new(None),
            indirect_draw: std::sync::atomic::AtomicBool::new(false),
            indirect_ready: std::sync::atomic::AtomicBool::new(false),
            staged_batch: std::sync::RwLock::new(None),
            frame_cull: std::sync::Mutex::default(),
            occlusion: std::sync::Mutex::default(),
            triangle_cull: std::sync::Mutex::default(),
            meshlet_draw: std::sync::Mutex::default(),
            entry_cluster_dags: std::sync::RwLock::default(),
            cull_debug: std::sync::Mutex::default(),
            debug_draw: std::sync::Mutex::default(),
            lighting_pass,
            forward_pass,
            textured_forward: None,
            textured_gbuffer: None,
            composite_pass,
            composite_sampler,
            bloom_pass,
            color_grading: ColorGradingPass::new(device),
            color_grading_settings: std::sync::RwLock::new(
                crate::color_grading::ColorGrading::default(),
            ),
            screen_fade: std::sync::RwLock::new(crate::ScreenFade::OFF),
            screen_fade_active: std::sync::atomic::AtomicBool::new(false),
            screen_fade_pass: std::sync::OnceLock::new(),
            auto_exposure: crate::auto_exposure::AutoExposure::new(device),
            exposure_mode: std::sync::RwLock::new(crate::auto_exposure::ExposureMode::default()),
            frame_dt_seconds: std::sync::RwLock::new(
                crate::auto_exposure::DEFAULT_FRAME_DT_SECONDS,
            ),
            fog,
            fog_state: std::sync::RwLock::new(crate::frame_passes::FogState::Disabled),
            fog_enabled: std::sync::atomic::AtomicBool::new(false),
            sky,
            sky_state: super::sky::SkyState::default(),
            ao_passes,
            aa_passes,
            aa_state: AaState::new(),
            ao_white_staging,
            ao_white_uploaded: std::sync::atomic::AtomicBool::new(false),
            shadow_maps,
            shadow_views,
            shadow_array_view,
            shadow_vp_buffers,
            shadow_pipeline,
            shadow_sampler,
            shadow_count: std::sync::atomic::AtomicU32::new(0),
            shadow_fit: std::sync::RwLock::new(None),
            csm_camera: std::sync::RwLock::new(None),
            csm_casters: std::sync::RwLock::new(None),
            camera_cpu: std::sync::RwLock::new(bytemuck::Zeroable::zeroed()),
            csm_maps,
            csm_views,
            csm_array_view,
            csm_vp_buffers,
            csm_count: std::sync::atomic::AtomicU32::new(0),
            last_light_stats: std::sync::RwLock::new(LightUploadStats {
                uploaded: 0,
                dropped_lights: 0,
                dropped_shadows: 0,
            }),
            clusters,
            clustered_enabled: std::sync::atomic::AtomicBool::new(true),
            has_clustered_lights: std::sync::atomic::AtomicBool::new(false),
            last_cluster_stats: std::sync::RwLock::new(ClusterLightStats::default()),
            shadow_cube_maps,
            shadow_cube_views,
            shadow_cube_array_view,
            shadow_cube_vp_buffers,
            shadow_cube_pipeline,
            point_shadow_count: std::sync::atomic::AtomicU32::new(0),
            atlas_enabled: std::sync::atomic::AtomicBool::new(false),
            atlas_latched: std::sync::atomic::AtomicBool::new(false),
            atlas_cache_enabled: std::sync::atomic::AtomicBool::new(false),
            atlas_bound: std::sync::atomic::AtomicBool::new(false),
            atlas_side,
            atlas_memory: std::sync::RwLock::new(shadow_atlas::AtlasMemory::default()),
            atlas_pending: std::sync::RwLock::new(None),
            atlas_stats: std::sync::RwLock::new(shadow_atlas::AtlasStats::default()),
            atlas_images: std::sync::OnceLock::new(),
            atlas_clear_pipeline,
            atlas_initialized: std::sync::atomic::AtomicBool::new(false),
            atlas_vp_buffers,
            atlas_draws: std::sync::RwLock::new(Vec::new()),
            shadow_caster_stamp: std::sync::atomic::AtomicU64::new(0),
            ibl,
            ibl_staging,
            ibl_uploaded: std::sync::atomic::AtomicBool::new(false),
            ibl_weight_bits: std::sync::atomic::AtomicU32::new(0),
            ibl_weight_explicit: std::sync::atomic::AtomicBool::new(false),
            ibl_max_mip_bits: std::sync::atomic::AtomicU32::new(0),
            shading_debug: std::sync::atomic::AtomicU32::new(ShadingDebug::Beauty as u32),
            ies_atlas: ies::IesAtlas::new(device),
            ies_profile_count: std::sync::atomic::AtomicU32::new(0),
            last_ies_stats: std::sync::RwLock::new(IesProfileStats::default()),
        }
    }

    /// Like [`new`](Self::new) with an explicit forward-layer
    /// transparency mode: rebuilds only the forward pipeline with
    /// [`forward_blend_state`] for `transparency`. The default
    /// ([`BlendMode::Opaque`]) builds the same `REPLACE` pipeline as
    /// [`new`](Self::new), so the default frame is unchanged. With
    /// [`BlendMode::Transparent`], submit instances back-to-front
    /// ([`sort_by_depth`] or [`crate::extraction::sort_by_depth`]).
    pub fn new_with_transparency(
        device: &wgpu::Device,
        surface_config: &wgpu::SurfaceConfiguration,
        sample_count: u32,
        transparency: TransparencyOptions,
    ) -> Self {
        let mut this = Self::new(device, surface_config, sample_count);
        this.transparency = transparency;
        {
            let per_object = read_lock(&this.per_object_buffer);
            let material = read_lock(&this.material_buffer);
            this.forward_pass = Self::create_forward_pass(
                device,
                &this.camera_buffer,
                &per_object,
                &material,
                &this.lighting_buffer,
                &this.shadow_array_view,
                &this.shadow_sampler,
                &this.shadow_cube_array_view,
                &this.csm_array_view,
                &this.ibl,
                &this.clusters,
                &this.gbuffer_indices_bind_group_layout,
                this.width,
                this.height,
                this.sample_count,
                transparency,
                this.large_world.depth.depth_compare(),
            );
        }
        this
    }

    fn create_core_buffers(
        device: &wgpu::Device,
        max_objects: u32,
        max_materials: u32,
    ) -> CoreBuffers {
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera buffer"),
            contents: bytemuck::bytes_of(&CameraUniform {
                view_proj: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
                inv_view_proj: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
                camera_pos: [0.0, 0.0, 0.0, 1.0],
                previous_view_proj: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let per_object_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("per-object buffer"),
            size: (std::mem::size_of::<PerObjectGpu>() * max_objects as usize) as u64,
            usage: PER_OBJECT_USAGE,
            mapped_at_creation: false,
        });

        let material_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("material buffer"),
            size: (OPENPBR_MATERIAL_SIZE * max_materials as usize) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let default_lighting = LightingUniform {
            ambient_color: [
                DEFAULT_AMBIENT_RGB[0],
                DEFAULT_AMBIENT_RGB[1],
                DEFAULT_AMBIENT_RGB[2],
                1.0,
            ],
            lights: [GpuLight {
                kind: [LIGHT_KIND_DIRECTIONAL, 0.0, 0.0, 0.0],
                direction: [0.0; VEC4_COMPONENTS],
                position: [0.0; VEC4_COMPONENTS],
                color: [0.0; VEC4_COMPONENTS],
                params: [0.0, 0.0, 0.0, -1.0],
                shadow_vp: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }; MAX_LIGHTS],
            light_count: 0,
            ibl_weight: 0.0,
            ibl_max_mip: 0.0,
            debug_view: 0,
            csm: bytemuck::Zeroable::zeroed(),
        };
        let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("lighting buffer"),
            contents: bytemuck::bytes_of(&default_lighting),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        CoreBuffers {
            camera: camera_buffer,
            per_object: per_object_buffer,
            material: material_buffer,
            lighting: lighting_buffer,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_pbr_bind_group(
        device: &wgpu::Device,
        buffers: &CoreBuffers,
        shadow_array_view: &wgpu::TextureView,
        shadow_sampler: &wgpu::Sampler,
        shadow_cube_array_view: &wgpu::TextureView,
        csm_array_view: &wgpu::TextureView,
        ibl: &crate::ibl::IblTargets,
        clusters: &ClusteredLights,
    ) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
        // Layout entries come from the pass resource table.
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> = shaders::pbr_generated::PBR_RESOURCES
            .iter()
            .map(|r| shaders::bgl_entry(r, false))
            .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pbr bind group layout"),
            entries: &bgl_entries,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("pbr bind group"),
            layout: &bind_group_layout,
            // Binding numbers come from the table; only the name →
            // buffer mapping lives here.
            entries: &shaders::bind_group_entries(&shaders::pbr_generated::PBR_RESOURCES, |r| {
                match r.name {
                    "camera" => Some(buffers.camera.as_entire_binding()),
                    "per_objects" => Some(buffers.per_object.as_entire_binding()),
                    "materials" => Some(buffers.material.as_entire_binding()),
                    "lighting" => Some(buffers.lighting.as_entire_binding()),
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
                }
            })
            .unwrap_or_default(),
        });

        (bind_group_layout, bind_group)
    }

    fn create_pbr_pipeline(
        device: &wgpu::Device,
        surface_config: &wgpu::SurfaceConfiguration,
        sample_count: u32,
        bind_group_layout: &wgpu::BindGroupLayout,
        depth_compare: wgpu::CompareFunction,
    ) -> wgpu::RenderPipeline {
        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pbr vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::pbr_vertex())),
        });

        let fs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pbr fragment"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::pbr_fragment())),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pbr pipeline layout"),
            bind_group_layouts: &[Some(bind_group_layout)],
            immediate_size: 0,
        });

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("pbr render pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &vs_module,
                entry_point: Some(shaders::gbuffer_generated::VS_ENTRY),
                buffers: &[Some(Vertex::desc())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fs_module,
                entry_point: Some(shaders::pbr_generated::FS_ENTRY),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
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

    /// Allocate the joint-palette storage buffer: `slots` packed
    /// [`PALETTE_BYTE_SIZE`] slots, grown by
    /// [`upload_skin_palettes`](Self::upload_skin_palettes). Starts
    /// zeroed; unwritten slots are never indexed (joint indices are
    /// validated `< joint count` before staging).
    fn create_palette_buffer(device: &wgpu::Device, slots: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("skin palette buffer"),
            size: (PALETTE_BYTE_SIZE as u64) * (slots.max(1) as u64),
            // `COPY_SRC` feeds the GPU-IK motion history (a palette that never
            // reaches the host); the other two paths only need the CPU upload.
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    }

    /// One model matrix per per-object slot: the GPU attach history the
    /// motion-vector copies rotate (see `Renderer3D::attach_model_history`).
    /// `COPY_SRC` feeds the record's previous model, `COPY_DST` the next
    /// frame's history, and `STORAGE` lets the history pass rotate every slot
    /// in one dispatch.
    pub(super) fn create_attach_history_buffer(device: &wgpu::Device, slots: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("attach model history buffer"),
            size: crate::ik::MATRIX_BYTES * u64::from(slots.max(1)),
            usage: wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }

    /// The per-object history source block the history pass reads: the header
    /// (slot count, order flag, publication generation) and one mapping word
    /// per slot; [`Renderer3D::upload_records`] rewrites it per frame.
    /// `COPY_SRC` lets a gate read it back.
    pub(super) fn create_history_source_buffer(device: &wgpu::Device, slots: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("per-object history source"),
            size: (u64::from(crate::ik::HISTORY_SOURCE_WORDS) + u64::from(slots))
                * crate::ik::WORD_BYTES,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    }

    fn create_render_target(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        sample_count: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let pbr_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("pbr render target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = pbr_texture.create_view(&wgpu::TextureViewDescriptor::default());
        (pbr_texture, view)
    }
}
