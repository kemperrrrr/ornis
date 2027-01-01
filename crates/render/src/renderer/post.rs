//! Post-processing: composite blend, bloom down/upsample chain, and the opt-in distance-fog pass.
use super::*;
use crate::auto_exposure::{ExposureFrame, ExposureMode};
use std::sync::Arc;

/// Final blend pass mixing deferred HDR, forward HDR and bloom into the output.
pub struct CompositePass {
    /// Same pipeline as the surface one with a Depth32Float attachment
    /// state, for the composite+outline pass (the shader itself does not
    /// sample depth).
    pipeline_depth: wgpu::RenderPipeline,
    /// Pipelines per output format, created on first use: camera render
    /// targets ([`crate::render_targets`]) can differ from the surface
    /// format. The surface-format entry is created up front.
    pipelines:
        std::sync::Mutex<std::collections::HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>>,
    /// Bindings: two HDR layers, sampler, bloom view, params buffer.
    bind_group_layout: wgpu::BindGroupLayout,
    /// Layout shared by every per-format pipeline.
    pipeline_layout: wgpu::PipelineLayout,
    /// Vertex stage shared by every per-format pipeline.
    vs_module: wgpu::ShaderModule,
    /// Fragment stage shared by every per-format pipeline.
    fs_module: wgpu::ShaderModule,
}

/// One composite pipeline writing `format`, with the resource-table layout.
// qual:allow(srp, max_parameters=6) reason: "device, shared layout, shader stages, format and the optional depth state of one pipeline"
fn composite_pipeline(
    device: &wgpu::Device,
    pipeline_layout: &wgpu::PipelineLayout,
    (vs_module, fs_module): (&wgpu::ShaderModule, &wgpu::ShaderModule),
    format: wgpu::TextureFormat,
    label: &'static str,
    depth_stencil: Option<wgpu::DepthStencilState>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(pipeline_layout),
        vertex: wgpu::VertexState {
            module: vs_module,
            entry_point: Some(shaders::hdr_composite_generated::VS_ENTRY),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fs_module,
            entry_point: Some(shaders::hdr_composite_generated::FS_ENTRY),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil,
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

impl CompositePass {
    /// Records the fullscreen mix into `pass`, using the pipeline of `format`
    /// (created on first use). `with_depth` picks the outline-compatible
    /// variant, which exists only for the surface format.
    fn draw(
        &self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
        with_depth: bool,
        format: wgpu::TextureFormat,
    ) {
        if with_depth {
            pass.set_pipeline(&self.pipeline_depth);
        } else {
            let mut pipelines = self
                .pipelines
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let pipeline = pipelines.entry(format).or_insert_with(|| {
                composite_pipeline(
                    device,
                    &self.pipeline_layout,
                    (&self.vs_module, &self.fs_module),
                    format,
                    "composite pipeline (camera target)",
                    None,
                )
            });
            pass.set_pipeline(pipeline);
        }
        pass.set_bind_group(0, bind_group, &[]);
        pass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }
}

/// Inputs of the composite pass: the two HDR layers plus the bloom
/// contribution (view + blend intensity). Grouped so the pass signature
/// stays small as the mix gains terms. `mode` selects the blend in the
/// shader: 0 = deferred-only, 1 = forward-only, 2 = hybrid.
#[derive(Clone, Copy)]
pub struct CompositeInputs<'a> {
    /// Output view written by the pass (usually the surface).
    pub target: &'a wgpu::TextureView,
    /// Deferred-lit HDR layer.
    pub hdr: &'a wgpu::TextureView,
    /// Forward-lit HDR layer.
    pub hdr_fwd: &'a wgpu::TextureView,
    /// Bloom contribution texture (may be black when culled).
    pub bloom: &'a wgpu::TextureView,
    /// Multiplier on the bloom contribution (0 disables it).
    pub bloom_intensity: f32,
    /// Layer mix selector in the shader: 0 = deferred-only, 1 = forward-only, 2 = hybrid.
    pub mode: u32,
    /// Opaque depth view of the frame, for the depth-tested half of the
    /// debug draw overlay (#163). `None` records only the over-everything
    /// half; the view must be `Depth32Float` at the target's sample count
    /// (the overlay checks, and skips the tested half under MSAA where no
    /// depth resolve exists).
    pub depth: Option<&'a wgpu::TextureView>,
}

/// Bind-group layout of one pass resource table: the table is the single
/// source of truth for binding numbers and kinds.
fn create_layout(
    device: &wgpu::Device,
    label: &str,
    resources: &[shaders::Resource],
) -> wgpu::BindGroupLayout {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = resources
        .iter()
        .map(|resource| shaders::bgl_entry(resource, false))
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

/// Inputs of the opt-in distance-fog pass: the deferred HDR layer plus the
/// g-buffer depth it linearizes, the fog color/density, and the output view.
/// Grouped so the pass signature stays small (like [`CompositeInputs`]).
/// `density` must be finite and `> 0` — anything else records no commands
/// (exact no-op; see [`Renderer3D::render_fog`]).
pub struct FogInputs<'a> {
    /// Deferred-lit HDR layer (fogged in place conceptually; the pass
    /// writes the mix into [`target`](Self::target)).
    pub hdr: &'a wgpu::TextureView,
    /// G-buffer hardware depth buffer (linearized on the GPU).
    pub depth: &'a wgpu::TextureView,
    /// Output view written by the pass (usually the swapchain target).
    pub target: &'a wgpu::TextureView,
    /// Linear-space base fog color (fallback when `use_sky_color` is on and
    /// no sky is active).
    pub color: [f32; 3],
    /// Base exponential density at `base_height` in 1/m.
    pub density: f32,
    /// Exponential vertical falloff in 1/m (`0.0` = uniform distance fog).
    pub height_falloff: f32,
    /// Reference elevation in meters where density equals `density`.
    pub base_height: f32,
    /// Unit direction toward the directional sun.
    pub sun_direction: [f32; 3],
    /// Linear-space directional sun colour for Henyey–Greenstein inscattering.
    pub sun_color: [f32; 3],
    /// Directional sun inscattering multiplier (`0.0` disables sun scattering).
    pub inscatter_intensity: f32,
    /// Henyey–Greenstein phase asymmetry `g` in `(-1, 1)`.
    pub inscatter_anisotropy: f32,
    /// When `true` and an active sky (#157) is bound, derive base fog colour
    /// from the sky horizon.
    pub use_sky_color: bool,
}

impl<'a> FogInputs<'a> {
    /// Builds [`FogInputs`] from typed [`FogSettings`](crate::frame_passes::FogSettings).
    pub fn from_settings(
        hdr: &'a wgpu::TextureView,
        depth: &'a wgpu::TextureView,
        target: &'a wgpu::TextureView,
        settings: crate::frame_passes::FogSettings,
    ) -> Self {
        Self {
            hdr,
            depth,
            target,
            color: settings.color.as_array(),
            density: settings.density.get(),
            height_falloff: settings.height_falloff,
            base_height: settings.base_height,
            sun_direction: settings.sun_direction,
            sun_color: settings.sun_color.as_array(),
            inscatter_intensity: settings.inscatter_intensity,
            inscatter_anisotropy: settings.inscatter_anisotropy,
            use_sky_color: settings.use_sky_color,
        }
    }
}

/// Finite, non-negative height and inscattering parameters for the fog uniform.
fn sanitized_height_params(inputs: &FogInputs<'_>) -> [f32; 4] {
    let falloff = if inputs.height_falloff.is_finite() {
        inputs.height_falloff.max(0.0)
    } else {
        0.0
    };
    let base = if inputs.base_height.is_finite() {
        inputs.base_height
    } else {
        0.0
    };
    let intensity = if inputs.inscatter_intensity.is_finite() {
        inputs.inscatter_intensity.max(0.0)
    } else {
        0.0
    };
    let anisotropy = if inputs.inscatter_anisotropy.is_finite() {
        inputs
            .inscatter_anisotropy
            .clamp(-crate::fog::MAX_ANISOTROPY, crate::fog::MAX_ANISOTROPY)
    } else {
        0.0
    };
    [falloff, base, intensity, anisotropy]
}

pub(crate) use ornis_render_core::{BloomUniform, FogUniform};

/// Bloom pass pipelines: a downsample (replace-blend, clear) and an upsample
/// (additive blend over a loaded target) sharing one fragment shader.
pub struct BloomPass {
    down_pipeline: wgpu::RenderPipeline,
    up_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    params_buffer: wgpu::Buffer,
}

/// Color-grade uniform and 3D LUT read by the composite (#164).
///
/// The 128-byte `GradeParams` uniform is rewritten every frame (like the bloom
/// params). The LUT volume is created at the loaded cube's edge length and
/// re-uploaded only when the attached [`Arc<Lut3d>`] changes, so a steady
/// setting costs no texture traffic.
pub(crate) struct ColorGradingPass {
    /// `GradeParams` uniform the composite reads at binding 6.
    pub(crate) params_buffer: wgpu::Buffer,
    /// Current LUT texture/view plus the last uploaded LUT.
    lut: std::sync::Mutex<LutState>,
}

/// Uploaded LUT volume and the source it was built from.
struct LutState {
    /// Last LUT written to `texture` (`Arc` identity is the change check).
    uploaded: Option<Arc<crate::color_grading::Lut3d>>,
    /// LUT volume, `size³` `Rgba16Float` texels.
    texture: wgpu::Texture,
    /// View bound by the composite.
    view: wgpu::TextureView,
    /// Edge length of `texture`.
    size: u32,
}

impl ColorGradingPass {
    /// Edge of the placeholder volume bound before any LUT is attached.
    const PLACEHOLDER_SIZE: u32 = 1;

    /// Builds the uniform (neutral grade) and the placeholder LUT.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("color grade params buffer"),
            contents: bytemuck::bytes_of(&crate::color_grading::ColorGrading::default().pack()),
            usage: CPU_UNIFORM_USAGE,
        });
        let (texture, view) = Self::create_lut_texture(device, Self::PLACEHOLDER_SIZE);
        Self {
            params_buffer,
            lut: std::sync::Mutex::new(LutState {
                uploaded: None,
                texture,
                view,
                size: Self::PLACEHOLDER_SIZE,
            }),
        }
    }

    /// One `size³` `Rgba16Float` LUT volume with its default 3D view.
    fn create_lut_texture(device: &wgpu::Device, size: u32) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("color grade LUT"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: size,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Writes the packed uniform and, on a LUT change, the LUT volume.
    /// Returns the view the composite binds.
    // qual:allow(iosp) reason: "one LUT transition: pack the uniform, then keep the identity fast path, the unchanged Arc and the resized volume in one place"
    pub(super) fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        settings: &crate::color_grading::ColorGrading,
    ) -> wgpu::TextureView {
        queue.write_buffer(&self.params_buffer, 0, bytemuck::bytes_of(&settings.pack()));
        let mut state = self
            .lut
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(lut) = settings.lut.as_ref().filter(|_| settings.lut_enabled()) else {
            return state.view.clone();
        };
        if state
            .uploaded
            .as_ref()
            .is_some_and(|previous| Arc::ptr_eq(previous, lut))
        {
            return state.view.clone();
        }
        if state.size != lut.size() {
            let (texture, view) = Self::create_lut_texture(device, lut.size());
            state.texture = texture;
            state.view = view;
            state.size = lut.size();
        }
        let size = lut.size();
        let data = lut_rgba16f(lut);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &state.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size * 8),
                rows_per_image: Some(size),
            },
            wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: size,
            },
        );
        state.uploaded = Some(Arc::clone(lut));
        state.view.clone()
    }
}

/// `Rgba16Float` bytes of a LUT, red fastest (the `.cube` order).
fn lut_rgba16f(lut: &crate::color_grading::Lut3d) -> Vec<u8> {
    /// Four `f16` channels per texel.
    const TEXEL_BYTES: usize = 8;
    let mut bytes = Vec::with_capacity(lut.texels().len() * TEXEL_BYTES);
    for texel in lut.texels() {
        for channel in [texel[0], texel[1], texel[2], 1.0] {
            bytes.extend_from_slice(&crate::ibl::f32_to_f16(channel).to_le_bytes());
        }
    }
    bytes
}

/// Description of one fog fragment stage: its debug label, shader resource
/// bindings, fragment entry point, output format and render-target sample count.
struct FogStageSpec<'a> {
    label: &'static str,
    resources: &'a [shaders::Resource],
    entry: &'static str,
    format: wgpu::TextureFormat,
    sample_count: u32,
}

/// Builds the froxel variant of the HDR pre-pass: the same three-layer mix,
/// but the fog comes from the froxel volume.
///
/// Under MSAA the g-buffer depth has one sample per coverage, so the module
/// is the one with the multisampled depth.
fn build_froxel_fog_pipeline(
    device: &wgpu::Device,
    vertex_module: &wgpu::ShaderModule,
    sample_count: u32,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let froxel_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("froxel fog shader (generated)"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(
            shaders::froxel_integrate_generated::wgsl_source_for_samples(sample_count),
        )),
    });
    build_fog_stage_pipeline(
        device,
        vertex_module,
        &froxel_module,
        FogStageSpec {
            label: "fog froxel",
            resources: &shaders::froxel_integrate_generated::FROXEL_INTEGRATE_RESOURCES,
            entry: shaders::froxel_integrate_generated::FS_ENTRY,
            format: wgpu::TextureFormat::Rgba16Float,
            sample_count,
        },
    )
}

fn build_fog_stage_pipeline(
    device: &wgpu::Device,
    vertex_module: &wgpu::ShaderModule,
    fog_module: &wgpu::ShaderModule,
    spec: FogStageSpec<'_>,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = spec
        .resources
        .iter()
        .map(|r| shaders::bgl_entry_for_samples(r, spec.sample_count))
        .collect();
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(spec.label),
        entries: &entries,
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(spec.label),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(spec.label),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: vertex_module,
            entry_point: Some(shaders::fog_generated::VS_ENTRY),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: fog_module,
            entry_point: Some(spec.entry),
            targets: &[Some(wgpu::ColorTargetState {
                format: spec.format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    });
    (layout, pipeline)
}

fn effective_composite_inputs<'a>(
    inputs: &CompositeInputs<'a>,
    fogged_hdr: Option<&'a wgpu::TextureView>,
) -> CompositeInputs<'a> {
    match fogged_hdr {
        Some(view) => CompositeInputs {
            hdr: view,
            hdr_fwd: view,
            bloom: view,
            bloom_intensity: 0.0,
            mode: crate::flags::CompositeTechnique::Deferred.shader_mode(),
            depth: inputs.depth,
            target: inputs.target,
        },
        None => *inputs,
    }
}

/// Lazily-allocated linear HDR scratch target for the pre-composite fog pass.
struct FogHdrScratch {
    width: u32,
    height: u32,
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
}

/// Inputs of the froxel fog pass: the three HDR layers the pre-pass mixes,
/// the g-buffer depth the view ray is reconstructed from, and the output.
///
/// The mix follows the composite: the deferred layer, the forward layer and
/// the bloom, weighted by the bloom intensity and the composite mode.
pub struct FroxelFogInputs<'a> {
    /// The deferred HDR layer.
    pub deferred: &'a wgpu::TextureView,
    /// The forward HDR layer (the transparent pass).
    pub forward: &'a wgpu::TextureView,
    /// The bloom contribution layer.
    pub bloom: &'a wgpu::TextureView,
    /// The g-buffer hardware depth buffer.
    pub depth: &'a wgpu::TextureView,
    /// The view the fogged image is written into.
    pub target: &'a wgpu::TextureView,
    /// The fog settings. The volumetric flag is ignored: the caller asked for
    /// the froxel fog.
    pub settings: crate::frame_passes::FogSettings,
    /// Multiplier on the bloom contribution in the layer mix.
    pub bloom_intensity: f32,
    /// Layer mix selector: 0 = deferred-only, 1 = forward-only, 2 = hybrid.
    pub composite_mode: u32,
}

/// The inputs of the HDR fog pre-pass: the composite inputs of the frame,
/// the view the fogged image is written into, the g-buffer depth and the fog
/// settings.
struct FogPrepass<'a> {
    /// The composite inputs of the frame.
    inputs: &'a CompositeInputs<'a>,
    /// The view the fogged image is written into.
    scratch: &'a wgpu::TextureView,
    /// The g-buffer depth the view ray is reconstructed from.
    depth: &'a wgpu::TextureView,
    /// The fog settings of the frame.
    settings: crate::frame_passes::FogSettings,
}

/// The fog pass the HDR pre-pass records.
///
/// The volumetric fog replaces the analytic integral where the froxel grid
/// reaches; the analytic fog stays the default. A density that records no
/// commands skips the pass altogether.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FogPass {
    /// Nothing: the density records no commands.
    Skip,
    /// The analytic height fog.
    Analytic,
    /// The froxel volume.
    Volumetric,
}

impl FogPass {
    /// The pass the fog settings ask for.
    fn of(settings: &crate::frame_passes::FogSettings) -> Self {
        if usable_density(settings).is_none() {
            return Self::Skip;
        }
        if settings.volumetric {
            Self::Volumetric
        } else {
            Self::Analytic
        }
    }
}

/// The density of the fog, or `None` when the fog records no commands.
///
/// A non-positive or non-finite density is an exact no-op: the pass records
/// nothing and the frame stays bit-identical to the one without fog.
fn usable_density(settings: &crate::frame_passes::FogSettings) -> Option<f32> {
    let density = settings.density.get();
    (density.is_finite() && density > 0.0).then_some(density)
}

/// Opt-in distance-fog fullscreen pass (see [`crate::shaders::fog_generated`]).
///
/// Reads the deferred HDR layer plus the g-buffer depth buffer, mixes toward
/// the fog color by `1 - exp(-density * depth)` (depth = view-space distance
/// reconstructed from hardware depth), and writes the swapchain target.
/// Disabled state records no commands (exact no-op); only the enabled mix
/// draws.
pub(crate) struct FogPipeline {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    hdr_pipeline: wgpu::RenderPipeline,
    hdr_bind_group_layout: wgpu::BindGroupLayout,
    /// The froxel variant of the HDR pre-pass: the same mix, but the fog
    /// comes from the froxel volume instead of the analytic integral.
    froxel_pipeline: wgpu::RenderPipeline,
    froxel_bind_group_layout: wgpu::BindGroupLayout,
    hdr_scratch: std::sync::Mutex<Option<FogHdrScratch>>,
    hdr_mix_buffer: wgpu::Buffer,
    params_buffer: wgpu::Buffer,
}

/// Shared resources for composite/bloom sampling.
pub struct CompositeResources {
    /// Linear-filtering, clamp-to-edge sampler used by all full-screen passes.
    pub sampler: wgpu::Sampler,
}

impl Renderer3D {
    /// Create the composite pipeline against `surface_format`.
    pub(super) fn create_composite_pass(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
    ) -> CompositePass {
        let vs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite vertex"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::composite_vertex())),
        });

        let fs_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite fragment"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(shaders::composite_fragment())),
        });

        // The composite pass runs the HDR shaders: entries from that table.
        let bind_group_layout = create_layout(
            device,
            "composite bind group layout",
            &shaders::hdr_composite_generated::HDR_RESOURCES,
        );

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("composite pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = composite_pipeline(
            device,
            &pipeline_layout,
            (&vs_module, &fs_module),
            surface_format,
            "composite pipeline",
            None,
        );
        // The composite shader ignores depth; the state only makes the
        // pipeline compatible with the composite+outline pass attachment.
        let pipeline_depth = composite_pipeline(
            device,
            &pipeline_layout,
            (&vs_module, &fs_module),
            surface_format,
            "composite pipeline (outline depth)",
            Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
        );

        CompositePass {
            pipeline_depth,
            pipelines: std::sync::Mutex::new(std::collections::HashMap::from([(
                surface_format,
                pipeline,
            )])),
            bind_group_layout,
            pipeline_layout,
            vs_module,
            fs_module,
        }
    }

    pub(super) fn create_bloom_pass(device: &wgpu::Device) -> BloomPass {
        // Bloom WGSL is now generated from Rust (path 2) — single
        // source of truth `shaders::bloom_generated::wgsl_source()`.
        let bloom_source = shaders::bloom_generated::wgsl_source();
        let bloom_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bloom shader (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(bloom_source)),
        });
        // Vertex and fragment are one module with two entry points `vs_main`/`fs_main`.
        // Two variables point to the same module to preserve the signature
        // `bloom_pipeline(vertex, fragment, ...)`.
        let fs_module = &bloom_module;
        let vs_module = &bloom_module;

        // Layout entries come from the pass resource table.
        let bind_group_layout = create_layout(
            device,
            "bloom bind group layout",
            &shaders::bloom_generated::BLOOM_RESOURCES,
        );

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bloom pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("bloom params buffer"),
            contents: bytemuck::bytes_of(&BloomUniform::default()),
            usage: CPU_UNIFORM_USAGE,
        });

        // Downsample: replace-blend, target is cleared first.
        let down_pipeline =
            Self::bloom_pipeline(device, &pipeline_layout, fs_module, vs_module, None);
        // Upsample: additive blend over the loaded previous level.
        let up_pipeline = Self::bloom_pipeline(
            device,
            &pipeline_layout,
            fs_module,
            vs_module,
            Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
            }),
        );

        BloomPass {
            down_pipeline,
            up_pipeline,
            bind_group_layout,
            params_buffer,
        }
    }

    fn bloom_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        fs_module: &wgpu::ShaderModule,
        vs_module: &wgpu::ShaderModule,
        blend: Option<wgpu::BlendState>,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("bloom pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: vs_module,
                entry_point: Some(shaders::bloom_generated::VS_ENTRY),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: fs_module,
                entry_point: Some(shaders::bloom_generated::FS_ENTRY),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    /// Builds the opt-in distance-fog fullscreen pass for `surface_format`.
    ///
    /// The shader is translated from Rust
    /// ([`crate::shaders::fog_generated`], checked-in artifact — no
    /// handwritten WGSL); the layout comes from its `FOG_RESOURCES` table.
    /// The params buffer starts at a benign enabled-neutral value (black,
    /// zero density is never drawn — [`render_fog`](Self::render_fog)
    /// returns early on non-positive densities, so the disabled pass is an
    /// exact no-op).
    pub(super) fn create_fog_pass(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        sample_count: u32,
    ) -> FogPipeline {
        let fog_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fog shader (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(
                shaders::fog_generated::wgsl_source_for_samples(sample_count),
            )),
        });
        let vertex_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fog vertex (generated)"),
            source: wgpu::ShaderSource::Wgsl(Cow::Owned(
                shaders::fog_generated::wgsl_vertex_source(),
            )),
        });
        let (bind_group_layout, pipeline) = build_fog_stage_pipeline(
            device,
            &vertex_module,
            &fog_module,
            FogStageSpec {
                label: "fog",
                resources: &shaders::fog_generated::FOG_RESOURCES,
                entry: shaders::fog_generated::FS_ENTRY,
                format: surface_format,
                sample_count,
            },
        );
        let (hdr_bind_group_layout, hdr_pipeline) = build_fog_stage_pipeline(
            device,
            &vertex_module,
            &fog_module,
            FogStageSpec {
                label: "fog hdr",
                resources: &shaders::fog_generated::FOG_HDR_RESOURCES,
                entry: shaders::fog_generated::FS_HDR_ENTRY,
                format: wgpu::TextureFormat::Rgba16Float,
                sample_count,
            },
        );
        let (froxel_bind_group_layout, froxel_pipeline) =
            build_froxel_fog_pipeline(device, &vertex_module, sample_count);
        let params_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fog params buffer"),
            contents: bytemuck::bytes_of(&FogUniform::pack([0.0; VEC3_COMPONENTS], 1.0)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let hdr_mix_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fog hdr mix params buffer"),
            contents: bytemuck::bytes_of(&BloomUniform {
                threshold: 0.0,
                intensity: 0.0,
                mode: 0,
                _pad: 0.0,
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        FogPipeline {
            pipeline,
            bind_group_layout,
            hdr_pipeline,
            hdr_bind_group_layout,
            froxel_pipeline,
            froxel_bind_group_layout,
            hdr_scratch: std::sync::Mutex::new(None),
            hdr_mix_buffer,
            params_buffer,
        }
    }

    /// Applies the selected exposure mode by filling the composite's shared
    /// exposure uniform: manual mode uploads the constant multiplier; auto
    /// mode runs the histogram/adapt compute passes against the lit HDR
    /// target. Both write the same uniform the fragment stage reads.
    fn apply_exposure(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: &CompositeInputs<'_>,
        dt_seconds: f32,
    ) {
        match self.exposure_mode() {
            ExposureMode::Manual { multiplier } => {
                self.auto_exposure.write_manual(queue, multiplier);
            }
            ExposureMode::Auto(settings) => self.auto_exposure.encode(
                device,
                queue,
                encoder,
                ExposureFrame {
                    hdr: inputs.hdr,
                    hdr_fwd: inputs.hdr_fwd,
                    mode: inputs.mode,
                    width: self.width,
                    height: self.height,
                    settings,
                    dt_seconds,
                },
            ),
        }
    }

    /// Record the final blend into `inputs.target`: mixes deferred + forward
    /// HDR layers per `inputs.mode` and adds bloom scaled by
    /// `inputs.bloom_intensity` (0 keeps the legacy path pixel-identical).
    ///
    /// `dt_seconds` is the measured frame delta handed to the auto-exposure
    /// smoothing (see [`Renderer3D::set_frame_time`]); it is ignored on the
    /// manual path.
    pub fn render_composite(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: CompositeInputs<'_>,
        dt_seconds: f32,
    ) {
        let bind_group = self.prepare_composite(device, queue, encoder, &inputs, dt_seconds);
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("composite pass"),
            color_attachments: &[Some(self.window_color_attachment(inputs.target))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.confine_to_window_view(&mut rpass);
        let format = self.output_format();
        self.draw_composite(device, &mut rpass, &bind_group, false, format);
        drop(rpass);
        // The cull debug and immediate debug overlays assume the window target
        // and its depth; a camera texture has neither.
        if !self.external_output() {
            self.record_cull_debug(device, encoder, inputs.target);
            self.record_debug_draw(device, encoder, &inputs);
        }
    }

    /// Composite plus the editor outline overlay in one render pass: the
    /// fullscreen mix draws first, the compact selected hulls draw over it
    /// against the existing depth. Sharing the pass avoids a second
    /// full-target load/store on tile-based GPUs.
    pub(crate) fn render_composite_with_outline(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: CompositeInputs<'_>,
        outline: super::outline::OutlineCompositeInputs<'_>,
    ) {
        let bind_group =
            self.prepare_composite(device, queue, encoder, &inputs, outline.dt_seconds);
        self.with_outline(
            device,
            queue,
            super::outline::OutlineFrame {
                flags: outline.flags,
                instance_count: outline.instance_count,
                format: outline.format,
                sample_count: outline.sample_count,
            },
            |prepared| {
                let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("composite + outline pass"),
                    color_attachments: &[Some(self.window_color_attachment(inputs.target))],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: outline.depth,
                        depth_ops: Some(super::outline::outline_depth_ops()),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                self.confine_to_window_view(&mut rpass);
                self.draw_composite(device, &mut rpass, &bind_group, true, self.output_format());
                if let Some(prepared) = prepared {
                    prepared.record(&mut rpass, outline.mesh);
                }
            },
        );
        self.record_cull_debug(device, encoder, inputs.target);
        self.record_debug_draw(device, encoder, &inputs);
    }

    /// Runs the linear HDR-to-HDR fog pre-pass when scene fog is enabled and
    /// depth is available, returning the fogged scratch view to feed into
    /// exposure, colour grading, ACES, and outlines. Returns `None` when fog is
    /// disabled so the disabled path stays untouched and bit-identical to master.
    fn active_fog_for_composite<'a>(
        &self,
        inputs: &CompositeInputs<'a>,
    ) -> Option<(crate::frame_passes::FogSettings, f32, &'a wgpu::TextureView)> {
        if !self.is_fog_enabled() {
            return None;
        }
        let crate::frame_passes::FogState::Enabled(settings) = self.fog_state() else {
            return None;
        };
        let depth = inputs.depth?;
        let density = settings.density.get();
        (density.is_finite() && density > 0.0).then_some((settings, density, depth))
    }

    fn record_hdr_fog_prepass(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: &CompositeInputs<'_>,
    ) -> Option<wgpu::TextureView> {
        let (settings, _density, depth) = self.active_fog_for_composite(inputs)?;
        let size = inputs.hdr.texture().size();
        let scratch_view = self.ensure_fog_hdr_scratch(device, size.width, size.height);
        let pass = FogPrepass {
            inputs,
            scratch: &scratch_view,
            depth,
            settings,
        };
        match FogPass::of(&settings) {
            FogPass::Skip => return None,
            FogPass::Analytic => self.record_analytic_fog(device, queue, encoder, &pass),
            FogPass::Volumetric => self.render_froxel_fog(
                device,
                queue,
                encoder,
                FroxelFogInputs {
                    deferred: inputs.hdr,
                    forward: inputs.hdr_fwd,
                    bloom: inputs.bloom,
                    depth,
                    target: &scratch_view,
                    settings,
                    bloom_intensity: inputs.bloom_intensity,
                    composite_mode: inputs.mode,
                },
            ),
        }
        Some(scratch_view)
    }

    /// Records the analytic fog into the scratch view: the three HDR layers
    /// mixed, then the height fog applied in linear HDR.
    fn record_analytic_fog(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        pass: &FogPrepass<'_>,
    ) {
        let inputs = pass.inputs;
        let density = pass.settings.density.get();
        let fog_inputs =
            FogInputs::from_settings(inputs.hdr, pass.depth, inputs.target, pass.settings);
        let uniform = self.fog_uniform(&fog_inputs, density);
        queue.write_buffer(&self.fog.params_buffer, 0, bytemuck::bytes_of(&uniform));
        queue.write_buffer(
            &self.fog.hdr_mix_buffer,
            0,
            bytemuck::bytes_of(&BloomUniform {
                threshold: 0.0,
                intensity: inputs.bloom_intensity,
                mode: inputs.mode,
                _pad: 0.0,
            }),
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fog hdr bind group"),
            layout: &self.fog.hdr_bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::fog_generated::FOG_HDR_RESOURCES,
                |r| match r.name {
                    "deferred_tex" => Some(wgpu::BindingResource::TextureView(inputs.hdr)),
                    "fog_sampler" => Some(wgpu::BindingResource::Sampler(&self.composite_sampler)),
                    "depth_tex" => Some(wgpu::BindingResource::TextureView(pass.depth)),
                    "camera" => Some(self.camera_buffer.as_entire_binding()),
                    "fog_params" => Some(wgpu::BindingResource::Buffer(
                        self.fog.params_buffer.as_entire_buffer_binding(),
                    )),
                    "forward_tex" => Some(wgpu::BindingResource::TextureView(inputs.hdr_fwd)),
                    "bloom_tex" => Some(wgpu::BindingResource::TextureView(inputs.bloom)),
                    "bloom_params" => Some(wgpu::BindingResource::Buffer(
                        self.fog.hdr_mix_buffer.as_entire_buffer_binding(),
                    )),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        });
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fog hdr pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: pass.scratch,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_pipeline(&self.fog.hdr_pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }

    /// Record the volumetric fog pass (#165, phase 2): the injection fills the
    /// froxel volume with the density and the sun visibility of every cell,
    /// then the integration walks the volume along the view ray and mixes the
    /// fog into the HDR layers.
    ///
    /// Inside the grid the froxel replaces the analytic fog; past the far edge
    /// of the grid the analytic fog continues, and the last slices fade into
    /// it, so the two meet without a seam. The CPU reference of the same walk
    /// is [`crate::froxel::apply_froxel_fog`].
    ///
    /// Non-positive or non-finite `density` records no commands (exact no-op),
    /// like [`render_fog`](Self::render_fog).
    pub fn render_froxel_fog(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: FroxelFogInputs<'_>,
    ) {
        let Some(density) = usable_density(&inputs.settings) else {
            return;
        };
        let fog_inputs = FogInputs::from_settings(
            inputs.deferred,
            inputs.depth,
            inputs.target,
            inputs.settings,
        );
        let uniform = self.fog_uniform(&fog_inputs, density);
        queue.write_buffer(&self.fog.params_buffer, 0, bytemuck::bytes_of(&uniform));
        queue.write_buffer(
            &self.fog.hdr_mix_buffer,
            0,
            bytemuck::bytes_of(&BloomUniform {
                threshold: 0.0,
                intensity: inputs.bloom_intensity,
                mode: inputs.composite_mode,
                _pad: 0.0,
            }),
        );
        let size = inputs.deferred.texture().size();
        let (tiles_x, tiles_y) = crate::froxel::tile_counts(size.width, size.height);
        let volume = self.froxel.inject(
            device,
            queue,
            encoder,
            &self.camera_buffer,
            &self.lighting_buffer,
            &self.csm_array_view,
            &self.shadow_sampler,
            &self.fog.params_buffer,
            self.csm_enabled(),
            tiles_x,
            tiles_y,
        );
        let bind_group = self.froxel_bind_group(device, &inputs, &volume);
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("froxel fog pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: inputs.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_pipeline(&self.fog.froxel_pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }

    /// The bind group of the froxel integration pass: the mixed HDR layers,
    /// the depth, the camera and fog blocks, the injected volume and the grid
    /// parameters.
    fn froxel_bind_group(
        &self,
        device: &wgpu::Device,
        inputs: &FroxelFogInputs<'_>,
        volume: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("froxel fog bind group"),
            layout: &self.fog.froxel_bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::froxel_integrate_generated::FROXEL_INTEGRATE_RESOURCES,
                |r| match r.name {
                    "deferred_tex" => Some(wgpu::BindingResource::TextureView(inputs.deferred)),
                    "fog_sampler" => Some(wgpu::BindingResource::Sampler(&self.composite_sampler)),
                    "depth_tex" => Some(wgpu::BindingResource::TextureView(inputs.depth)),
                    "camera" => Some(self.camera_buffer.as_entire_binding()),
                    "fog_params" => Some(wgpu::BindingResource::Buffer(
                        self.fog.params_buffer.as_entire_buffer_binding(),
                    )),
                    "forward_tex" => Some(wgpu::BindingResource::TextureView(inputs.forward)),
                    "bloom_tex" => Some(wgpu::BindingResource::TextureView(inputs.bloom)),
                    "bloom_params" => Some(wgpu::BindingResource::Buffer(
                        self.fog.hdr_mix_buffer.as_entire_buffer_binding(),
                    )),
                    "volume" => Some(wgpu::BindingResource::TextureView(volume)),
                    "params" => Some(wgpu::BindingResource::Buffer(
                        self.froxel.params_buffer().as_entire_buffer_binding(),
                    )),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        })
    }

    /// Returns a linear `Rgba16Float` scratch view matching `(width, height)`,
    /// creating or resizing it lazily on demand.
    fn ensure_fog_hdr_scratch(
        &self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> wgpu::TextureView {
        let mut guard = self
            .fog
            .hdr_scratch
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(scratch) = guard.as_ref()
            && scratch.width == width
            && scratch.height == height
        {
            return scratch.view.clone();
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fog hdr scratch"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        *guard = Some(FogHdrScratch {
            width,
            height,
            _texture: texture,
            view: view.clone(),
        });
        view
    }

    /// Exposure + bloom params + composite bind group (shared by both
    /// composite entry points).
    fn prepare_composite(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: &CompositeInputs<'_>,
        dt_seconds: f32,
    ) -> wgpu::BindGroup {
        let fogged_hdr = self.record_hdr_fog_prepass(device, queue, encoder, inputs);
        let effective = effective_composite_inputs(inputs, fogged_hdr.as_ref());
        // Auto-exposure runs before the composite samples: manual mode writes
        // the constant multiplier, auto mode builds the histogram of the lit
        // HDR target and adapts the exposure — both into the same uniform the
        // fragment stage reads at binding 5.
        self.apply_exposure(device, queue, encoder, &effective, dt_seconds);
        // The color-grade uniform is refreshed here too; the LUT volume only
        // when the attached settings changed.
        let grade_settings = read_lock(&self.color_grading_settings);
        let lut_view = self.color_grading.prepare(device, queue, &grade_settings);
        drop(grade_settings);
        // The bloom view is bound unconditionally; a zero intensity makes the
        // contribution null, so the legacy path (`render_scene`) stays
        // pixel-identical to the plan path with bloom culled.
        queue.write_buffer(
            &self.bloom_pass.params_buffer,
            0,
            bytemuck::bytes_of(&BloomUniform {
                threshold: 0.0,
                intensity: effective.bloom_intensity,
                mode: effective.mode,
                _pad: 0.0,
            }),
        );
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("composite bind group"),
            layout: &self.composite_pass.bind_group_layout,
            // Binding numbers come from the table; only the name → live
            // resource mapping is written out here.
            entries: &shaders::bind_group_entries(
                &shaders::hdr_composite_generated::HDR_RESOURCES,
                |r| match r.name {
                    "deferred_tex" => Some(wgpu::BindingResource::TextureView(effective.hdr)),
                    "forward_tex" => Some(wgpu::BindingResource::TextureView(effective.hdr_fwd)),
                    "composite_sampler" => {
                        Some(wgpu::BindingResource::Sampler(&self.composite_sampler))
                    }
                    "bloom_tex" => Some(wgpu::BindingResource::TextureView(effective.bloom)),
                    "bloom_params" => Some(wgpu::BindingResource::Buffer(
                        self.bloom_pass.params_buffer.as_entire_buffer_binding(),
                    )),
                    "exposure_params" => Some(wgpu::BindingResource::Buffer(
                        self.auto_exposure
                            .exposure_buffer()
                            .as_entire_buffer_binding(),
                    )),
                    "grade_params" => Some(wgpu::BindingResource::Buffer(
                        self.color_grading.params_buffer.as_entire_buffer_binding(),
                    )),
                    "color_lut" => Some(wgpu::BindingResource::TextureView(&lut_view)),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        })
    }

    /// Bind and draw the fullscreen composite. `with_depth` picks the
    /// pipeline variant compatible with the composite+outline pass.
    fn draw_composite(
        &self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
        with_depth: bool,
        format: wgpu::TextureFormat,
    ) {
        self.composite_pass
            .draw(device, pass, bind_group, with_depth, format);
    }

    /// Format the next composite writes: the camera render target format
    /// while a texture camera renders (see [`Self::set_output_format`]),
    /// the surface format otherwise.
    fn output_format(&self) -> wgpu::TextureFormat {
        read_lock(&self.output_format).unwrap_or(self.format)
    }

    /// Overrides the format of the next composite output, `None` to return
    /// to the surface format.
    ///
    /// Used by multi-camera rendering: a camera texture
    /// ([`crate::render_targets`]) may use another `Rgba8Unorm*`/
    /// `Rgba16Float` format than the window, and the composite pipeline is
    /// created per format on first use. The override is scoped state, not a
    /// frame setting: a render path sets it before recording and resets it
    /// after.
    pub fn set_output_format(&self, format: Option<wgpu::TextureFormat>) {
        *write_lock(&self.output_format) = format;
    }

    /// Whether the next composite writes an external (camera) target.
    ///
    /// Overlays that assume the window's extent or depth (editor outline,
    /// cull debug, immediate debug draw) are skipped while this holds: the
    /// camera texture has its own size and no matching depth attachment.
    pub(crate) fn external_output(&self) -> bool {
        read_lock(&self.output_format).is_some()
    }

    /// Updates the renderer's active atmospheric fog state (#165).
    ///
    /// Default is [`FogState::Disabled`](crate::frame_passes::FogState::Disabled),
    /// which records zero GPU commands.
    pub fn set_fog(&self, state: crate::frame_passes::FogState) {
        let enabled = matches!(state, crate::frame_passes::FogState::Enabled(_));
        *write_lock(&self.fog_state) = state;
        self.fog_enabled
            .store(enabled, std::sync::atomic::Ordering::Release);
    }

    /// Lock-free check for whether scene fog is enabled.
    /// Whether atmospheric fog is currently enabled on this renderer.
    pub fn is_fog_enabled(&self) -> bool {
        self.fog_enabled.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Returns the renderer's active atmospheric fog state.
    pub fn fog_state(&self) -> crate::frame_passes::FogState {
        *read_lock(&self.fog_state)
    }

    /// Packs the fog uniform, substituting the cached sky horizon colour
    /// when the settings ask for it and a sky is bound.
    fn fog_uniform(&self, inputs: &FogInputs<'_>, density: f32) -> FogUniform {
        let color = if inputs.use_sky_color {
            self.cached_sky_horizon_color().unwrap_or(inputs.color)
        } else {
            inputs.color
        };
        FogUniform::pack_height(
            color,
            density,
            sanitized_height_params(inputs),
            inputs.sun_direction,
            inputs.sun_color,
        )
    }

    /// Record the opt-in atmospheric fog pass (#165): mixes `hdr` with
    /// exponential distance/height fog and optional Henyey–Greenstein
    /// directional sun inscattering into `target`, linearizing hardware
    /// `depth` through `Camera::inv_view_proj`.
    ///
    /// Matches [`crate::fog::apply_height_fog`] (and classic
    /// [`crate::frame_passes::apply_fog`] when `height_falloff <= 0` and
    /// `inscatter_intensity <= 0`). Non-positive or non-finite `density`
    /// records no commands (exact no-op).
    pub fn render_fog(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        inputs: FogInputs<'_>,
    ) {
        let density = inputs.density;
        if !density.is_finite() || density <= 0.0 {
            return;
        }
        let uniform = self.fog_uniform(&inputs, density);
        queue.write_buffer(&self.fog.params_buffer, 0, bytemuck::bytes_of(&uniform));
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fog bind group"),
            layout: &self.fog.bind_group_layout,
            entries: &shaders::bind_group_entries(&shaders::fog_generated::FOG_RESOURCES, |r| {
                match r.name {
                    "hdr_tex" => Some(wgpu::BindingResource::TextureView(inputs.hdr)),
                    "fog_sampler" => Some(wgpu::BindingResource::Sampler(&self.composite_sampler)),
                    "depth_tex" => Some(wgpu::BindingResource::TextureView(inputs.depth)),
                    "camera" => Some(self.camera_buffer.as_entire_binding()),
                    "fog_params" => Some(wgpu::BindingResource::Buffer(
                        self.fog.params_buffer.as_entire_buffer_binding(),
                    )),
                    _ => None,
                }
            })
            .unwrap_or_default(),
        });

        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fog pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: inputs.target,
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

        self.confine_to_window_view(&mut rpass);
        rpass.set_pipeline(&self.fog.pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }

    /// Downsample pass of the bloom chain: thresholded for the first level,
    /// plain downsample for deeper levels (`threshold` = 0 passes everything
    /// except pure black). Writes into `dst` with a replace blend.
    pub fn render_bloom_down(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        src: &wgpu::TextureView,
        dst: &wgpu::TextureView,
        threshold: f32,
    ) {
        queue.write_buffer(
            &self.bloom_pass.params_buffer,
            0,
            bytemuck::bytes_of(&BloomUniform {
                threshold,
                intensity: 0.0,
                mode: 0,
                _pad: 0.0,
            }),
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bloom down bind group"),
            layout: &self.bloom_pass.bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::bloom_generated::BLOOM_RESOURCES,
                |r| match r.name {
                    "src_tex" => Some(wgpu::BindingResource::TextureView(src)),
                    "src_sampler" => Some(wgpu::BindingResource::Sampler(&self.composite_sampler)),
                    "bloom_params" => Some(wgpu::BindingResource::Buffer(
                        self.bloom_pass.params_buffer.as_entire_buffer_binding(),
                    )),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        });
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bloom down pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dst,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rpass.set_pipeline(&self.bloom_pass.down_pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }

    /// Upsample pass of the bloom chain: samples `src`, adds the result over
    /// the *loaded* contents of `dst` (additive blend) — the classic
    /// "upsample with add" cascade that recombines the levels.
    pub fn render_bloom_up(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        src: &wgpu::TextureView,
        dst: &wgpu::TextureView,
    ) {
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bloom up bind group"),
            layout: &self.bloom_pass.bind_group_layout,
            entries: &shaders::bind_group_entries(
                &shaders::bloom_generated::BLOOM_RESOURCES,
                |r| match r.name {
                    "src_tex" => Some(wgpu::BindingResource::TextureView(src)),
                    "src_sampler" => Some(wgpu::BindingResource::Sampler(&self.composite_sampler)),
                    "bloom_params" => Some(wgpu::BindingResource::Buffer(
                        self.bloom_pass.params_buffer.as_entire_buffer_binding(),
                    )),
                    _ => None,
                },
            )
            .unwrap_or_default(),
        });
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bloom up pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: dst,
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
        rpass.set_pipeline(&self.bloom_pass.up_pipeline);
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.draw(0..FULLSCREEN_QUAD_VERTS, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::*;
    use super::super::*;
    use super::*;
    #[test]
    fn fog_uniform_layout_matches_wgsl() {
        // Layout gates (precedent: Camera/Lighting via `WgslStruct`):
        // `color: vec3<f32>` at 0, `density: f32` at 12, `height_params` at 16,
        // `sun_dir` at 32, `sun_color` at 48, 64 bytes total.
        assert_eq!(std::mem::size_of::<FogUniform>(), 64);
        assert_eq!(std::mem::offset_of!(FogUniform, color), 0);
        assert_eq!(std::mem::offset_of!(FogUniform, density), 12);
        assert_eq!(std::mem::offset_of!(FogUniform, height_params), 16);
        assert_eq!(std::mem::offset_of!(FogUniform, sun_dir), 32);
        assert_eq!(std::mem::offset_of!(FogUniform, sun_color), 48);
        assert_eq!(
            FogUniform::FIELD_NAMES,
            &["color", "density", "height_params", "sun_dir", "sun_color"]
        );
        assert!(
            FogUniform::WGSL_SOURCE.contains("color: vec3<f32>"),
            "{}",
            FogUniform::WGSL_SOURCE
        );
        assert!(
            FogUniform::WGSL_SOURCE.contains("density: f32"),
            "{}",
            FogUniform::WGSL_SOURCE
        );
        let packed = FogUniform::pack([HALF, 0.6, 0.7], 0.1);
        let bytes = bytemuck::bytes_of(&packed);
        assert_eq!(bytes.len(), 64);
        assert_eq!(
            &bytes[0..12],
            bytemuck::cast_slice::<f32, u8>(&[HALF, 0.6, 0.7])
        );
    }

    /// GPU/CPU parity smoke for the enabled fog mix: a solid HDR layer over
    /// a cleared (far-plane) depth buffer, fogged on the GPU, must land
    /// within tolerance of ACES([`crate::frame_passes::apply_fog`]) fed with
    /// the same view-space distance the shader reconstructs.
    ///
    /// The fresh `Renderer3D` camera is the identity (eye at the origin),
    /// so the reconstruction is exact on paper: NDC `(u*2-1, 1-v*2, 1)`
    /// maps to itself and the distance is its length. Skipped when no
    /// adapter is available.
    #[test]
    fn fog_enabled_gpu_matches_cpu_apply_fog() {
        const W: u32 = 32;
        const H: u32 = 2;
        const BPP: u32 = 4;
        const ROW: u32 = W * BPP; // 128 — under the 256 copy alignment…
        // …so pad rows to 256 bytes for the readback copy.
        const PADDED_ROW: u32 = 256;
        const FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
        const INPUT: [f32; 3] = [0.2, 0.4, 0.6];
        const FOG_COLOR: [f32; 3] = [0.9, 0.1, 0.1];
        const DENSITY: f32 = 3.0;
        // Tolerance covers u8 quantization (1/255) plus f32 exp/MAD
        // ordering between CPU and GPU.
        const TOL: f32 = 0.03;

        fn run_case(density: f32) -> Option<[f32; 3]> {
            let (device, queue) = try_device()?;
            let surface_config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: FMT,
                width: W,
                height: H,
                present_mode: wgpu::PresentMode::AutoNoVsync,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
                color_space: wgpu::SurfaceColorSpace::Auto,
            };
            let renderer = Renderer3D::new(&device, &surface_config, 1);

            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            let input_byte = [byte(INPUT[0]), byte(INPUT[1]), byte(INPUT[2]), 255];
            let extent = wgpu::Extent3d {
                width: W,
                height: H,
                depth_or_array_layers: 1,
            };
            let hdr_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fog parity hdr"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FMT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let mut hdr_data = vec![0u8; (ROW * H) as usize];
            for px in hdr_data.chunks_exact_mut(4) {
                px.copy_from_slice(&input_byte);
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &hdr_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &hdr_data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ROW),
                    rows_per_image: Some(H),
                },
                extent,
            );
            // Far-plane depth: clear-only pass over a depth texture.
            let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fog parity depth"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let target_tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("fog parity target"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FMT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let target = target_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let hdr = hdr_tex.create_view(&wgpu::TextureViewDescriptor::default());

            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("fog parity encoder"),
            });
            // Initialize both attachments first (`render_fog` loads the
            // target instead of clearing it).
            {
                let clear_depth = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
                let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("fog parity init"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &target,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &clear_depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
            renderer.render_fog(
                &device,
                &queue,
                &mut encoder,
                FogInputs::from_settings(
                    &hdr,
                    &depth_view,
                    &target,
                    crate::frame_passes::FogSettings::try_from_raw(FOG_COLOR, density).unwrap(),
                ),
            );
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("fog parity readback"),
                size: (PADDED_ROW * H) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &target_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(PADDED_ROW),
                        rows_per_image: Some(H),
                    },
                },
                extent,
            );
            queue.submit([encoder.finish()]);

            let slice = buffer.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .ok();
            rx.recv().ok()?.ok()?;
            let view = slice.get_mapped_range().unwrap();
            // Center-ish texel (x=16, y=1): deterministic uv, same math
            // the CPU reference uses below.
            let px = (PADDED_ROW + 16 * BPP) as usize;
            let pixel = [
                view[px] as f32 / 255.0,
                view[px + 1] as f32 / 255.0,
                view[px + 2] as f32 / 255.0,
            ];
            Some(pixel)
        }

        // Reconstructed distance for texel (16, 1) under the identity
        // camera: uv = ((16+0.5)/32, (1+0.5)/2), NDC z = 1 (cleared far).
        let u = (16.0 + HALF) / W as f32;
        let v = (1.0 + HALF) / H as f32;
        let dist = ((2.0 * u - 1.0).powi(2) + (1.0 - 2.0 * v).powi(2) + 1.0).sqrt();
        let fog = crate::frame_passes::FogState::Enabled(
            crate::frame_passes::FogSettings::try_from_raw(FOG_COLOR, DENSITY)
                .expect("positive density"),
        );
        let tonemap = |rgb: [f32; 3]| {
            let mapped = crate::shaders::math::aces_tonemap(glam::Vec3::from(rgb));
            [mapped.x, mapped.y, mapped.z]
        };
        // The pass mixes in scene-linear space, then applies the same ACES
        // the composite uses, because fog replaces that present.
        let expected = tonemap(crate::frame_passes::apply_fog(INPUT, dist, fog));
        let tonemapped_input = tonemap(INPUT);
        let tonemapped_fog = tonemap(FOG_COLOR);

        let Some(px) = run_case(DENSITY) else {
            eprintln!("no GPU adapter; skipping");
            return;
        };
        for i in 0..3 {
            assert!(
                (px[i] - expected[i]).abs() <= TOL,
                "channel {i}: gpu={px:?} cpu={expected:?} (dist={dist})"
            );
        }
        // High density visibly moved toward the fog color…
        for i in 0..3 {
            assert!(
                (px[i] - tonemapped_fog[i]).abs() < (tonemapped_input[i] - tonemapped_fog[i]).abs(),
                "no fog movement: {px:?}"
            );
        }
        // …while a near-zero density keeps the tonemapped input.
        let faint = crate::frame_passes::FogState::Enabled(
            crate::frame_passes::FogSettings::try_from_raw(FOG_COLOR, 1.0e-4)
                .expect("positive density"),
        );
        let faint_expected = tonemap(crate::frame_passes::apply_fog(INPUT, dist, faint));
        let Some(faint_px) = run_case(1.0e-4) else {
            eprintln!("no GPU adapter; skipping");
            return;
        };
        for i in 0..3 {
            assert!(
                (faint_px[i] - faint_expected[i]).abs() <= TOL,
                "faint channel {i}: gpu={faint_px:?} cpu={faint_expected:?}"
            );
            assert!(
                (faint_px[i] - tonemapped_input[i]).abs() < 0.02,
                "near-zero density drifted: {faint_px:?}"
            );
        }
    }

    /// Minimal surface configuration for a headless [`Renderer3D`]: the exposure
    /// tests composite into a texture of the same shape, so the renderer's
    /// histogram dispatch (`self.width/self.height`) matches the target.
    fn headless_surface_config(
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> wgpu::SurfaceConfiguration {
        wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        }
    }

    /// An `Rgba8Unorm` render target used as the composite output.
    fn exposure_test_target(device: &wgpu::Device, size: wgpu::Extent3d) -> wgpu::TextureView {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("exposure test target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// An `Rgba16Float` HDR target that is black except for the first
    /// `foreground_texels` texels, which are set to `foreground` (a lit
    /// object on a black background for the auto-exposure e2e test).
    fn exposure_test_hdr_patch(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        extent: wgpu::Extent3d,
        foreground: u16,
        foreground_texels: u32,
    ) -> wgpu::TextureView {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("exposure test hdr patch"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let count = extent.width * extent.height;
        let mut texels = Vec::with_capacity(count as usize * 4);
        for i in 0..count {
            let gray = if i < foreground_texels { foreground } else { 0 };
            texels.extend_from_slice(&[gray, gray, gray, 0x3C00]);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&texels),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(extent.width * 4 * 2),
                rows_per_image: Some(extent.height),
            },
            extent,
        );
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    /// Reads the 16-byte exposure uniform back as an `f32`.
    fn exposure_uniform(renderer: &Renderer3D, device: &wgpu::Device, queue: &wgpu::Queue) -> f32 {
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("exposure test readback"),
            size: 16,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("exposure test readback encoder"),
        });
        encoder.copy_buffer_to_buffer(
            renderer.auto_exposure.exposure_buffer(),
            0,
            &readback,
            0,
            16,
        );
        queue.submit(std::iter::once(encoder.finish()));
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let value = {
            let view = slice.get_mapped_range().expect("mapped range");
            f32::from_le_bytes([view[0], view[1], view[2], view[3]])
        };
        readback.unmap();
        value
    }

    /// End-to-end wiring of the exposure uniform through
    /// [`Renderer3D::render_composite`]: the manual default writes exactly
    /// `1.0`, a manual override writes its multiplier, and auto mode runs the
    /// histogram against the bound HDR target and adapts to the lit object
    /// (a grey patch on a black background — the black background must not
    /// drag the exposure). Skipped when no adapter is available.
    #[test]
    fn composite_exposure_mode_writes_the_shared_uniform() {
        use crate::auto_exposure::{AutoExposureSettings, ExposureMode};

        const W: u32 = 16;
        const H: u32 = 16;

        let Some((device, queue)) = try_device() else {
            eprintln!("SKIPPED (composite exposure): no wgpu adapter");
            return;
        };
        let surface_config = headless_surface_config(W, H, wgpu::TextureFormat::Rgba8Unorm);
        let renderer = Renderer3D::new(&device, &surface_config, 1);
        let extent = wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        };
        let target = exposure_test_target(&device, extent);
        // Lit object (`0.5` in f16) on a black background.
        let scene = exposure_test_hdr_patch(&device, &queue, extent, 0x3800, W * H / 5);
        let composite = |hdr: &wgpu::TextureView| {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("exposure test composite encoder"),
            });
            renderer.render_composite(
                &device,
                &queue,
                &mut encoder,
                CompositeInputs {
                    target: &target,
                    hdr,
                    hdr_fwd: hdr,
                    bloom: hdr,
                    bloom_intensity: 0.0,
                    mode: 0,
                    depth: None,
                },
                1.0 / 60.0,
            );
            queue.submit(std::iter::once(encoder.finish()));
        };

        composite(&scene);
        assert_eq!(exposure_uniform(&renderer, &device, &queue), 1.0);

        renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 2.5 });
        composite(&scene);
        let manual = exposure_uniform(&renderer, &device, &queue);
        assert!((manual - 2.5).abs() < 1e-6, "{manual}");

        renderer.set_exposure_mode(ExposureMode::Auto(AutoExposureSettings::default()));
        for _ in 0..600 {
            composite(&scene);
        }
        let auto = exposure_uniform(&renderer, &device, &queue);
        // `0.5` luminance with a `0.18` key -> exposure `0.36`.
        assert!(
            auto > 0.2 && auto < 0.5,
            "auto exposure should track the object (~0.36): {auto}"
        );

        renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 1.0 });
        composite(&scene);
        assert_eq!(exposure_uniform(&renderer, &device, &queue), 1.0);
    }

    /// The composite applies the mode multiplier exactly once, and the Lux
    /// pre-exposure ([`Renderer3D::set_exposure`]) never reaches it: the two
    /// knobs are independent (pre-exposure is baked into the light colors by
    /// the next light upload, the mode multiplier is applied by the
    /// tone-mapper on the post-exposure HDR). Skipped when no adapter is
    /// available.
    #[test]
    fn composite_manual_multiplier_is_applied_once() {
        use crate::auto_exposure::ExposureMode;
        use crate::shaders::math::aces_tonemap;

        const W: u32 = 8;
        const H: u32 = 8;
        /// Mid-grey in `f16` (`0x3800`), the HDR layer fed to the composite.
        const GREY: f32 = 0.5;
        /// u8 rounding (1/255) plus one guard code for the f32 round trip.
        const TOL: f32 = 2.0 / 255.0;

        let Some((device, queue)) = try_device() else {
            eprintln!("SKIPPED (composite exposure pixels): no wgpu adapter");
            return;
        };
        let surface_config = headless_surface_config(W, H, wgpu::TextureFormat::Rgba8Unorm);
        let mut renderer = Renderer3D::new(&device, &surface_config, 1);
        let extent = wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        };
        let target_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("exposure pixel target"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let target = target_tex.create_view(&wgpu::TextureViewDescriptor::default());
        // Uniform mid-grey layer: the tone-mapper input is `grey * exposure`.
        let scene = exposure_test_hdr_patch(&device, &queue, extent, 0x3800, W * H);

        let composite = |renderer: &Renderer3D| -> [f32; 3] {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("exposure pixel encoder"),
            });
            renderer.render_composite(
                &device,
                &queue,
                &mut encoder,
                CompositeInputs {
                    target: &target,
                    hdr: &scene,
                    hdr_fwd: &scene,
                    bloom: &scene,
                    bloom_intensity: 0.0,
                    mode: 0,
                    depth: None,
                },
                1.0 / 60.0,
            );
            queue.submit(std::iter::once(encoder.finish()));
            let pixels = readback_rgba8(&device, &queue, &target_tex, W, H);
            [
                f32::from(pixels[0]) / 255.0,
                f32::from(pixels[1]) / 255.0,
                f32::from(pixels[2]) / 255.0,
            ]
        };
        let aces = |rgb: [f32; 3]| {
            let mapped = aces_tonemap(glam::Vec3::from(rgb));
            [mapped.x, mapped.y, mapped.z]
        };
        let near = |actual: [f32; 3], expected: [f32; 3]| {
            (0..3).all(|i| (actual[i] - expected[i]).abs() <= TOL)
        };

        renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 1.0 });
        let baseline = composite(&renderer);
        assert!(
            near(baseline, aces([GREY; 3])),
            "identity multiplier must keep aces({GREY}): {baseline:?}"
        );

        // Lux pre-exposure: baked into the light colors on the next light
        // upload — it must not touch the composite's shared uniform.
        renderer.set_exposure(2.0);
        let pre_exposed = composite(&renderer);
        assert_eq!(
            exposure_uniform(&renderer, &device, &queue),
            1.0,
            "Lux pre-exposure must not reach the tone-mapper uniform"
        );
        assert!(
            near(pre_exposed, baseline),
            "pre-exposure moved the composite pixels: {pre_exposed:?} vs {baseline:?}"
        );

        renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 2.0 });
        let doubled = composite(&renderer);
        assert!(
            near(doubled, aces([GREY * 2.0; 3])),
            "2x must tone-map exactly 2*{GREY}: {doubled:?}"
        );
        assert!(
            !near(doubled, aces([GREY * 4.0; 3])),
            "the multiplier was applied twice: {doubled:?}"
        );
    }

    /// Smallest lit scene whose HDR the auto-exposure histogram can meter: one
    /// sphere in front of the camera with a key light and ambient fill (the black
    /// background falls into bin 0 and is excluded). Shared by the plan-level
    /// exposure tests.
    fn plan_probe_scene(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        renderer: &Renderer3D,
    ) -> crate::mesh::Mesh {
        let mesh = crate::mesh::create_sphere(device, 1.0, 16, 12);
        let mut material = crate::OpenPBRMaterial::dielectric();
        material.base.color_rgb([0.8, 0.4, 0.2]);
        material.specular.roughness(0.5);
        renderer.upload_materials(device, queue, &[material]);
        let model = glam::Mat4::from_scale_rotation_translation(
            glam::Vec3::ONE,
            glam::Quat::IDENTITY,
            glam::Vec3::ZERO,
        );
        renderer.upload_instances(
            device,
            queue,
            &[crate::InstanceData {
                model_matrix: model,
                normal_matrix: model.inverse().transpose(),
                material_index: crate::MaterialIdx::from_raw(0),
            }],
        );
        let view = glam::camera::rh::view::look_at_mat4(
            glam::Vec3::new(0.0, 0.0, 3.0),
            glam::Vec3::ZERO,
            glam::Vec3::Y,
        );
        let proj =
            glam::camera::rh::proj::directx::perspective(60.0f32.to_radians(), 1.0, 0.1, 10.0);
        renderer.set_camera(queue, &(proj * view).to_cols_array_2d(), [0.0, 0.0, 3.0]);
        renderer.set_lights(
            queue,
            [0.1, 0.1, 0.1],
            &[crate::renderer::test_util::dir_probe(
                [0.3, -1.0, 0.5],
                ornis_assets::scene::ShadowCast::Disabled,
            )],
        );
        mesh
    }

    /// The frame-plan composite hands [`Renderer3D::frame_dt_seconds`] to the
    /// adapt pass, so the host hook [`Renderer3D::set_frame_time`] really
    /// drives the eye adaptation: identical scenes stepped at `1/30 s` must
    /// move exactly twice as far (in EV) as at `1/60 s`. Also pins the
    /// documented clamp of the measurement and that non-finite input is
    /// ignored. Skipped when no adapter is available.
    #[test]
    fn plan_frame_time_drives_the_adaptation_step() {
        use crate::auto_exposure::{AutoExposureSettings, ExposureMode};
        use crate::frame_exec::RenderFrame3D;
        use crate::render_backend::RenderContext;

        let Some((device, queue)) = try_device() else {
            eprintln!("SKIPPED (plan frame time): no wgpu adapter");
            return;
        };
        const W: u32 = 64;
        const H: u32 = 64;
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let surface_config = headless_surface_config(W, H, format);
        let renderer = Renderer3D::new(&device, &surface_config, 1);

        // A lit sphere on a black background: the histogram sees in-range HDR
        // (an empty frame would hold the exposure and hide the frame time).
        let mesh = plan_probe_scene(&device, &queue, &renderer);

        let (_target, target_view) = offscreen_target(&device, W, H);
        let plan_frame = |renderer: &Renderer3D| {
            let mut plan = RenderFrame3D::new_with(
                format,
                (W, H),
                crate::Technique::Deferred,
                crate::Bloom::Off,
            );
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("plan frame time encoder"),
            });
            plan.render(
                RenderContext {
                    device: &device,
                    queue: &queue,
                    encoder: &mut encoder,
                    target: &target_view,
                },
                renderer,
                &mesh,
                1,
            );
            queue.submit(std::iter::once(encoder.finish()));
        };
        // Warm-up: the first frame may stage one-shot resources (IBL/AO),
        // so every measured frame runs in steady state.
        plan_frame(&renderer);

        // One plan frame from a known (`1.0`) exposure; the uniform then
        // holds the EV step the adaptation took with `dt`.
        let step_ev = |dt: f32| -> f32 {
            renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 1.0 });
            plan_frame(&renderer);
            assert_eq!(
                exposure_uniform(&renderer, &device, &queue),
                1.0,
                "manual mode must reset the shared uniform"
            );
            renderer.set_exposure_mode(ExposureMode::Auto(AutoExposureSettings::default()));
            renderer.set_frame_time(dt);
            plan_frame(&renderer);
            exposure_uniform(&renderer, &device, &queue).log2()
        };
        let slow = step_ev(1.0 / 60.0);
        let fast = step_ev(1.0 / 30.0);
        assert!(slow.abs() > 1.0e-4, "the scene must be off-key: {slow}");
        let ratio = fast / slow;
        assert!(
            (ratio - 2.0).abs() < 0.05,
            "doubling the frame time must double the EV step: {slow} -> {fast} (ratio {ratio})"
        );
    }

    /// GPU/CPU parity of the color-grade chain through the real composite:
    /// a constant HDR forward layer is graded on the GPU and compared with
    /// [`crate::color_grading::ColorGrading::grade_pixel`], one tonemapper
    /// per case. Also pins the LUT fast path (identity == no LUT, bit for
    /// bit) and the monotone vignette.
    #[test]
    // qual:allow(complexity, max_function_lines=225) reason: "one gate: the tonemapper parity loop, the full-grade case, the LUT fast path and the vignette share one device and one render helper"
    fn color_grading_gpu_matches_the_cpu_reference() {
        use crate::color_grading::{ColorGrading, Tonemapper, Vignette, WhiteBalance, srgb_encode};

        const W: u32 = 8;
        const H: u32 = 2;
        const HDR: [f32; 3] = [2.0, 0.5, 0.25];

        let Some((device, queue)) = try_device() else {
            eprintln!("no GPU adapter; skipping color grading");
            return;
        };
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: W,
            height: H,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = Renderer3D::new(&device, &surface_config, 1);

        let extent = wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        };
        let hdr_texture = |value: [f32; 3]| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("grade parity hdr"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let mut data = Vec::new();
            for _ in 0..W * H {
                for channel in [value[0], value[1], value[2], 1.0] {
                    data.extend_from_slice(&crate::ibl::f32_to_f16(channel).to_le_bytes());
                }
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(W * 8),
                    rows_per_image: Some(H),
                },
                extent,
            );
            texture.create_view(&wgpu::TextureViewDescriptor::default())
        };
        let forward = hdr_texture(HDR);
        let deferred = hdr_texture([0.0; 3]);
        let bloom = hdr_texture([0.0; 3]);

        let render_case = |settings: &ColorGrading| -> Vec<u8> {
            renderer.set_color_grading(settings.clone());
            let (target, target_view) = offscreen_target(&device, W, H);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("grade parity encoder"),
            });
            renderer.render_composite(
                &device,
                &queue,
                &mut encoder,
                CompositeInputs {
                    target: &target_view,
                    hdr: &deferred,
                    hdr_fwd: &forward,
                    bloom: &bloom,
                    bloom_intensity: 0.0,
                    mode: 1,
                    depth: None,
                },
                1.0 / 60.0,
            );
            queue.submit([encoder.finish()]);
            readback_rgba8(&device, &queue, &target, W, H)
        };

        // One LSB of the 8-bit target plus the f32 rounding difference
        // between the CPU pow/exp2 and the GPU instructions. AgX (log2, a
        // degree-6 polynomial, pow 2.2) and the LUT (f16 texture, hardware
        // trilinear filtering) get two: Metal, Vulkan and lavapipe differ in
        // the last bit of those instructions.
        const TONEMAP_TOLERANCE: i32 = 1;
        const AGX_TOLERANCE: i32 = 2;
        const LUT_TOLERANCE: i32 = 2;
        let center_uv = [(W / 2) as f32 + 0.5, (H / 2) as f32 + 0.5];
        let center_uv = [center_uv[0] / W as f32, center_uv[1] / H as f32];
        let assert_center = |settings: &ColorGrading, pixels: &[u8], tolerance: i32| {
            let center = ((H / 2 * W + W / 2) * 4) as usize;
            let cpu = settings.grade_pixel(HDR, center_uv);
            for channel in 0..3 {
                let expected = (srgb_encode(cpu[channel].clamp(0.0, 1.0)) * 255.0).round() as i32;
                let actual = i32::from(pixels[center + channel]);
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "{settings:?} channel {channel}: gpu={actual} cpu={expected} (cpu linear {cpu:?})"
                );
            }
        };
        for tonemapper in [
            Tonemapper::Aces,
            Tonemapper::AgX,
            Tonemapper::KhronosNeutral,
            Tonemapper::None,
        ] {
            let settings = ColorGrading {
                enabled: true,
                tonemapper,
                ..ColorGrading::default()
            };
            let pixels = render_case(&settings);
            let tolerance = if tonemapper == Tonemapper::AgX {
                AGX_TOLERANCE
            } else {
                TONEMAP_TOLERANCE
            };
            assert_center(&settings, &pixels, tolerance);
        }

        // Full chain: white balance, lift/gamma/gain, contrast, saturation
        // and vignette against the same CPU reference.
        let full = ColorGrading {
            enabled: true,
            tonemapper: Tonemapper::AgX,
            white_balance: WhiteBalance {
                temperature: 4000.0,
                tint: 0.2,
            },
            contrast: 1.3,
            saturation: 0.7,
            lift: [0.01, -0.02, 0.03],
            gamma: [1.1, 0.9, 1.2],
            gain: [1.1, 0.95, 1.05],
            vignette: Vignette {
                intensity: 0.8,
                softness: 0.7,
            },
            ..ColorGrading::default()
        };
        assert_center(&full, &render_case(&full), AGX_TOLERANCE);

        // Identity LUT: the fast path treats it as absent, so the frame is
        // bit-identical to the no-LUT frame.
        let base = ColorGrading {
            enabled: true,
            tonemapper: Tonemapper::AgX,
            contrast: 1.2,
            saturation: 1.1,
            ..ColorGrading::default()
        };
        let without_lut = render_case(&base);
        let with_identity = render_case(
            &base
                .clone()
                .with_lut(Some(Arc::new(crate::color_grading::Lut3d::identity(32)))),
        );
        assert_eq!(without_lut, with_identity, "identity LUT must be a no-op");

        // A non-identity LUT actually changes the frame and its trilinear
        // lookup matches the CPU reference.
        let inverted = Arc::new(
            crate::color_grading::Lut3d::from_cube(
                "LUT_3D_SIZE 2\n\
                 1 1 1\n0 1 1\n1 0 1\n0 0 1\n\
                 1 1 0\n0 1 0\n1 0 0\n0 0 0\n",
            )
            .expect("inverted LUT"),
        );
        let with_inverted_settings = base.clone().with_lut(Some(inverted));
        let with_inverted = render_case(&with_inverted_settings);
        assert_ne!(without_lut, with_inverted, "a real LUT must apply");
        assert_center(&with_inverted_settings, &with_inverted, LUT_TOLERANCE);

        // A non-unit DOMAIN_MIN/MAX travels in the grade uniform and is
        // applied before the half-texel correction on both sides.
        let domained = Arc::new(
            crate::color_grading::Lut3d::from_cube(
                "LUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 2 2 2\n\
                 1 1 1\n0 1 1\n1 0 1\n0 0 1\n\
                 1 1 0\n0 1 0\n1 0 0\n0 0 0\n",
            )
            .expect("domain LUT"),
        );
        let domained_settings = base.clone().with_lut(Some(domained));
        let domained_pixels = render_case(&domained_settings);
        assert_center(&domained_settings, &domained_pixels, LUT_TOLERANCE);

        // Vignette darkens the corner more than the center.
        let vignetted = render_case(&ColorGrading {
            enabled: true,
            tonemapper: Tonemapper::Aces,
            vignette: Vignette {
                intensity: 1.0,
                softness: 1.0,
            },
            ..ColorGrading::default()
        });
        let center = ((H / 2 * W + W / 2) * 4) as usize;
        let corner = 0usize;
        let center_luma: u32 = (0..3).map(|c| u32::from(vignetted[center + c])).sum();
        let corner_luma: u32 = (0..3).map(|c| u32::from(vignetted[corner + c])).sum();
        assert!(
            corner_luma < center_luma,
            "corner {corner_luma} must be darker than center {center_luma}"
        );
    }
}
