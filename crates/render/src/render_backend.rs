//! Backend-neutral rendering interface.
//!
//! [`RenderBackend`] abstracts the deferred renderer behind a small trait so
//! callers (and tests) can drive a full frame — camera, lights, uploads, one
//! draw — without touching [`crate::renderer::Renderer3D`] directly. The
//! factory [`create_render_backend`] returns the production implementation.
use crate::detail_cull::DetailCulling;
use crate::flags::AnisotropyLevel;
use crate::lod::LodSelection;
use crate::mesh::Mesh;
use crate::renderer::{FrameCulling, InstanceData};
use crate::textures::{MaterialTextureSet, TextureCache};
use ornis_assets::scene::LightDesc;
use ornis_core::material::OpenPBRMaterial;

use wgpu;

/// Sizing and capacity knobs for backend construction.
#[derive(Debug, Clone)]
pub struct RenderBackendConfig {
    /// Surface format/size/present parameters; must be compatible with the
    /// target surface (or an offscreen texture in tests).
    pub surface_config: wgpu::SurfaceConfiguration,
    /// MSAA sample count for the gbuffer and lighting passes.
    ///
    /// `1` (the default) is single-sample; pass
    /// [`crate::renderer::MSAA_SAMPLE_COUNT`] (4) for the native MSAA path
    /// after gating it through
    /// [`crate::renderer::negotiate_sample_count`] against the adapter
    /// (software adapters fall back to 1 — never a panic). Fullscreen
    /// passes and shadow maps stay single-sample in all modes; the
    /// frame-plan pool follows this count for its geometry layers (see
    /// [`crate::frame_exec::RenderFrame3D::new_with_samples`]).
    pub sample_count: u32,
    /// Exposure multiplier baked into every light color by
    /// `Renderer3D::set_lights_full` (via [`create_render_backend`]);
    /// `1.0` is the exact no-op.
    pub exposure: f32,
    /// Color grading of the HDR composite (#164): tonemapper, 3D LUT and the
    /// display-space grade. The default is disabled, so the composite keeps
    /// the master ACES path bit-identical.
    pub color_grading: crate::color_grading::ColorGrading,
    /// Upper bound on instances per frame (sized into GPU buffers).
    pub max_objects: u32,
    /// Upper bound on materials per frame.
    pub max_materials: u32,
    /// Opt-in indirect submission of the shared mesh batch (slice 2c):
    /// the frame compacts visible instances on the GPU and draws them
    /// with one `draw_indexed_indirect`; `false` (default) keeps the
    /// direct `draw_indexed` path. Shadows always draw directly.
    pub indirect_draw: bool,
    /// Opt-in two-phase Hi-Z occlusion culling of the indirect batch
    /// (#233), applied through
    /// [`crate::renderer::Renderer3D::set_occlusion_culling`]; takes effect
    /// only with [`Self::indirect_draw`]. `false` by default.
    pub occlusion_culling: bool,
    /// Opt-in clustered point/spot lighting (#130): point/spot lights
    /// beyond the uniform window
    /// ([`crate::renderer::MAX_LIGHTS`]) reach pixels through a
    /// per-cluster GPU assignment instead of being dropped;
    /// `false` (default) keeps every frame bit-identical to the legacy
    /// uniform window.
    pub clustered_lights: bool,
    /// CPU culling of the shared instance batch (#337), applied through
    /// [`crate::renderer::Renderer3D::set_frame_culling`];
    /// [`FrameCulling::Auto`] by default (#233), [`FrameCulling::Off`]
    /// restores the unculled frame for debugging and benchmarks. Hosts
    /// read the setting from [`FRAME_CULLING_ENV`] with
    /// [`frame_culling_from_env`].
    pub frame_culling: FrameCulling,
    /// Distance and screen-size culling of the camera view (#233), applied
    /// through [`crate::renderer::Renderer3D::set_detail_culling`];
    /// [`DetailCulling::OFF`] by default, since unlike frustum culling it
    /// drops instances that would still show. Hosts read the setting from
    /// [`DETAIL_CULLING_ENV`] with [`detail_culling_from_env`].
    pub detail_culling: DetailCulling,
    /// Anisotropic level of the textured-forward material sampler.
    ///
    /// [`AnisotropyLevel::DEFAULT`] (16) is the project default. The value
    /// reaches [`crate::renderer::Renderer3D::ensure_textured_forward`]; it
    /// is not part of the texture-cache key, so one image stays one GPU
    /// texture whatever level a caller asks for at upload. Shadow and
    /// post-process samplers stay isotropic.
    pub material_anisotropy: AnisotropyLevel,
}

/// Environment variable that turns vsync off for window surfaces
/// (`1` / `true` / `yes`, case-insensitive). Anything else keeps vsync.
pub const NO_VSYNC_ENV: &str = "ORNIS_NO_VSYNC";

/// Present mode for a given [`NO_VSYNC_ENV`] value: [`wgpu::PresentMode::AutoVsync`]
/// (Fifo-backed, frame rate capped at the display refresh) by default,
/// [`wgpu::PresentMode::AutoNoVsync`] when the opt-out is set.
#[must_use]
pub fn present_mode_for(no_vsync: Option<&str>) -> wgpu::PresentMode {
    if switch_on(no_vsync) {
        wgpu::PresentMode::AutoNoVsync
    } else {
        wgpu::PresentMode::AutoVsync
    }
}

/// Present mode every window-surface (re)configuration uses: vsync on
/// unless [`NO_VSYNC_ENV`] opts out (benchmarking / uncapped FPS).
#[must_use]
pub fn surface_present_mode() -> wgpu::PresentMode {
    present_mode_for(std::env::var(NO_VSYNC_ENV).ok().as_deref())
}

/// Usage of a native window surface: render target plus copy source.
///
/// `COPY_SRC` is what lets the video recorder (#493) read the final image
/// back without an intermediate render target; it is only requested when
/// the platform reports it ([`surface_usage`]), Metal and Vulkan swapchains
/// usually do.
pub fn surface_usage(available: wgpu::TextureUsages) -> wgpu::TextureUsages {
    wgpu::TextureUsages::RENDER_ATTACHMENT | available.intersection(wgpu::TextureUsages::COPY_SRC)
}

/// Environment variable selecting the CPU frame culling of the shared
/// instance batch (#337): `off`, `linear`, `bvh`, or `auto`
/// (case-insensitive). Anything else keeps the default,
/// [`FrameCulling::Auto`] (#233); `off` is the debug and benchmark switch.
pub const FRAME_CULLING_ENV: &str = "ORNIS_FRAME_CULLING";

/// Frame culling for a given [`FRAME_CULLING_ENV`] value:
/// [`FrameCulling::from_name`], the default [`FrameCulling::Auto`] when
/// unset or unknown.
#[must_use]
pub fn frame_culling_for(value: Option<&str>) -> FrameCulling {
    value
        .and_then(|name| FrameCulling::from_name(name.trim()))
        .unwrap_or_default()
}

/// Frame culling every host applies at renderer construction: the
/// [`FRAME_CULLING_ENV`] choice, the default [`FrameCulling::Auto`]
/// otherwise.
#[must_use]
pub fn frame_culling_from_env() -> FrameCulling {
    frame_culling_for(std::env::var(FRAME_CULLING_ENV).ok().as_deref())
}

/// Environment variable opting the shared batch into meshlet culling
/// (#385): `1`, `on` or `true` enables it, `0`, `off` or `false`
/// disables it (case-insensitive). Unset or unknown keeps it off: the
/// culling stays opt-in, because over low-poly batches its
/// per-meshlet draws cost more than the cone test saves.
pub const MESHLET_CULLING_ENV: &str = "ORNIS_MESHLET_CULLING";

/// Meshlet culling for a given [`MESHLET_CULLING_ENV`] value: on for
/// `1`/`on`/`true`, off otherwise (unset or unknown included).
#[must_use]
pub fn meshlet_culling_for(value: Option<&str>) -> bool {
    matches!(
        value
            .map(|spec| spec.trim().to_ascii_lowercase())
            .as_deref(),
        Some("1" | "on" | "true")
    )
}

/// Meshlet culling every host applies: the [`MESHLET_CULLING_ENV`]
/// choice, off otherwise.
#[must_use]
pub fn meshlet_culling_from_env() -> bool {
    meshlet_culling_for(std::env::var(MESHLET_CULLING_ENV).ok().as_deref())
}

/// Environment variable bounding the paged meshlet pool (#385):
/// `ORNIS_MESHLET_POOL_BYTES=<bytes>` arms the sphere's DAG
/// paged (its indices stream through a pool of that many bytes under
/// the host's residency demand) instead of whole. Unset, invalid
/// or `0` keeps the whole upload; only meaningful together with
/// [`MESHLET_CULLING_ENV`].
pub const MESHLET_POOL_ENV: &str = "ORNIS_MESHLET_POOL_BYTES";

/// The paged pool budget for a given [`MESHLET_POOL_ENV`] value: the
/// parsed byte count when positive, [`None`] otherwise (unset,
/// invalid and `0` included).
#[must_use]
pub fn meshlet_pool_for(value: Option<&str>) -> Option<u64> {
    value
        .and_then(|spec| spec.trim().parse().ok())
        .filter(|bytes| *bytes > 0)
}

/// The paged pool budget every host applies: [`MESHLET_POOL_ENV`]'s
/// choice, whole-upload otherwise.
#[must_use]
pub fn meshlet_pool_from_env() -> Option<u64> {
    meshlet_pool_for(std::env::var(MESHLET_POOL_ENV).ok().as_deref())
}

/// Environment variable naming the stream file a paged pool host
/// streams cluster payloads from instead of RAM (the sibling of
/// [`MESHLET_POOL_ENV`]): the flat little-endian `u32` index stream
/// of the armed DAG, written through on first use when absent or
/// stale-sized.
pub const MESHLET_POOL_FILE_ENV: &str = "ORNIS_MESHLET_POOL_FILE";

/// The pool payload file for a given [`MESHLET_POOL_FILE_ENV`]
/// value: the path when set and non-empty, [`None`] (payloads stay
/// resident) otherwise.
#[must_use]
pub fn meshlet_pool_file_for(value: Option<&str>) -> Option<std::path::PathBuf> {
    let path = value?.trim();
    (!path.is_empty()).then(|| std::path::PathBuf::from(path))
}

/// The pool payload file every host applies:
/// [`MESHLET_POOL_FILE_ENV`]'s choice, resident payloads otherwise.
#[must_use]
pub fn meshlet_pool_file_from_env() -> Option<std::path::PathBuf> {
    meshlet_pool_file_for(std::env::var(MESHLET_POOL_FILE_ENV).ok().as_deref())
}

/// Environment variable selecting the distance and screen-size culling of
/// the camera view (#233): `off`, `DISTANCE`, or `DISTANCE,SIZE`
/// ([`DetailCulling::from_spec`]). Unset or unknown keeps
/// [`DetailCulling::OFF`].
pub const DETAIL_CULLING_ENV: &str = "ORNIS_DETAIL_CULLING";

/// Detail culling for a given [`DETAIL_CULLING_ENV`] value:
/// [`DetailCulling::from_spec`], [`DetailCulling::OFF`] when unset or
/// unknown.
#[must_use]
pub fn detail_culling_for(value: Option<&str>) -> DetailCulling {
    value
        .and_then(DetailCulling::from_spec)
        .unwrap_or(DetailCulling::OFF)
}

/// Detail culling every host applies at renderer construction: the
/// [`DETAIL_CULLING_ENV`] choice, [`DetailCulling::OFF`] otherwise.
#[must_use]
pub fn detail_culling_from_env() -> DetailCulling {
    detail_culling_for(std::env::var(DETAIL_CULLING_ENV).ok().as_deref())
}

/// Environment variable selecting the mesh LOD of the camera view (#126):
/// `off`, or up to three descending projected sizes `A,B,C`
/// ([`LodSelection::from_spec`]). Unset or unknown keeps
/// [`LodSelection::OFF`].
pub const LOD_ENV: &str = "ORNIS_LOD";

/// LOD selection for a given [`LOD_ENV`] value:
/// [`LodSelection::from_spec`], [`LodSelection::OFF`] when unset or
/// unknown.
#[must_use]
pub fn lod_selection_for(value: Option<&str>) -> LodSelection {
    value
        .and_then(LodSelection::from_spec)
        .unwrap_or(LodSelection::OFF)
}

/// LOD selection every host applies at renderer construction: the
/// [`LOD_ENV`] choice, [`LodSelection::OFF`] otherwise.
#[must_use]
pub fn lod_selection_from_env() -> LodSelection {
    lod_selection_for(std::env::var(LOD_ENV).ok().as_deref())
}

/// Environment variable that turns the culling debug overlay on (#241;
/// `1` / `true` / `yes`, case-insensitive): see
/// [`crate::renderer::Renderer3D::set_cull_debug`]. Anything else keeps it
/// off.
pub const CULL_DEBUG_ENV: &str = "ORNIS_CULL_DEBUG";

/// Whether a [`CULL_DEBUG_ENV`] value turns the overlay on.
#[must_use]
pub fn cull_debug_for(value: Option<&str>) -> bool {
    switch_on(value)
}

/// Whether a boolean environment value is on: `1`, `true`, or `yes`
/// (trimmed, case-insensitive).
fn switch_on(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| {
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

/// The culling debug overlay every host applies at renderer construction:
/// on when [`CULL_DEBUG_ENV`] asks for it.
#[must_use]
pub fn cull_debug_from_env() -> bool {
    cull_debug_for(std::env::var(CULL_DEBUG_ENV).ok().as_deref())
}

/// Environment variable that turns the immediate-mode debug draw overlay
/// on (#163; `1` / `true` / `yes`, case-insensitive): see
/// [`crate::debug_draw::DebugDraw::set_enabled`]. Anything else keeps it
/// off.
pub const DEBUG_DRAW_ENV: &str = "ORNIS_DEBUG_DRAW";

/// Whether a [`DEBUG_DRAW_ENV`] value turns the debug draw on.
#[must_use]
pub fn debug_draw_for(value: Option<&str>) -> bool {
    switch_on(value)
}

/// The debug draw overlay switch every host applies at renderer
/// installation: on when [`DEBUG_DRAW_ENV`] asks for it.
#[must_use]
pub fn debug_draw_from_env() -> bool {
    debug_draw_for(std::env::var(DEBUG_DRAW_ENV).ok().as_deref())
}

impl Default for RenderBackendConfig {
    fn default() -> Self {
        Self {
            surface_config: wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                width: 800,
                height: 600,
                present_mode: wgpu::PresentMode::AutoNoVsync,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
                color_space: wgpu::SurfaceColorSpace::Auto,
            },
            sample_count: 1,
            exposure: 1.0,
            color_grading: crate::color_grading::ColorGrading::default(),
            max_objects: 256,
            max_materials: 64,
            indirect_draw: false,
            occlusion_culling: false,
            clustered_lights: false,
            frame_culling: FrameCulling::default(),
            detail_culling: DetailCulling::OFF,
            material_anisotropy: AnisotropyLevel::DEFAULT,
        }
    }
}

/// Per-frame resources a [`RenderBackend::render_scene`] call needs.
#[derive(Debug)]
pub struct RenderContext<'a> {
    /// Logical device owning the pipeline/buffers.
    pub device: &'a wgpu::Device,
    /// Upload queue for uniform data.
    pub queue: &'a wgpu::Queue,
    /// Encoder the render pass is recorded onto.
    pub encoder: &'a mut wgpu::CommandEncoder,
    /// View of the frame's final output target.
    pub target: &'a wgpu::TextureView,
}

/// Backend-neutral interface over one deferred renderer instance.
pub trait RenderBackend {
    /// Reallocate size-dependent targets after the output extent changed.
    fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32);

    /// Upload view-projection matrix (column-major `[[f32;4];4]`) and world-space
    /// eye position used by lighting.
    fn set_camera(&mut self, queue: &wgpu::Queue, view_proj: &[[f32; 4]; 4], camera_pos: [f32; 3]);

    /// Opt into cascaded shadows (#121): `near`/`far` are the camera view
    /// depths in meters and `forward` its world-space view direction.
    /// The default is a no-op (legacy single-layer shadows).
    fn set_csm_camera(&mut self, near: f32, far: f32, forward: [f32; 3]);

    /// Upload ambient RGB and scene lights ([`LightDesc`]); the renderer
    /// uploads the first eight of any kind (see
    /// `crate::renderer::MAX_LIGHTS`) and reports drops via
    /// `crate::renderer::Renderer3D::light_upload_stats`.
    fn set_lights(&mut self, queue: &wgpu::Queue, ambient: [f32; 3], lights: &[LightDesc]);

    /// Opt into the budgeted point/spot shadow atlas (#161). The default
    /// is a no-op, which keeps the legacy layer array and cube pool.
    fn set_shadow_atlas(&mut self, _enabled: bool) {}

    /// Skip unchanged atlas tiles. The default is a no-op; the renderer
    /// redraws every tile until this is turned on.
    fn set_shadow_atlas_cache(&mut self, _enabled: bool) {}

    /// Replace the material table; instance data references entries by index.
    /// `device` is needed because oversized frames regrow the buffer.
    fn upload_materials(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        materials: &[OpenPBRMaterial],
    );

    /// Replace per-object instance transforms + material indices for the next draw.
    /// `device` is needed because oversized frames regrow the buffer.
    fn upload_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[InstanceData],
    );

    /// Record the full deferred frame (gbuffer -> lighting -> composite) into
    /// `context`, drawing the first `instance_count` uploaded instances with `mesh`.
    fn render_scene(&self, context: RenderContext<'_>, mesh: &Mesh, instance_count: u32);

    /// Anisotropic level currently stored for the material sampler.
    fn material_anisotropy(&self) -> AnisotropyLevel;

    /// Replace the material-sampler level.
    ///
    /// A raw settings value saturates in [`AnisotropyLevel::new`] before it
    /// is passed here. A textured-forward pass that already exists gets a
    /// new sampler; one that does not is built later at this level. `device`
    /// is the sampler's owner.
    fn set_material_anisotropy(&mut self, device: &wgpu::Device, level: AnisotropyLevel);

    /// Record the textured-forward pass: the material sampler is the one
    /// configured by [`RenderBackendConfig::material_anisotropy`], and
    /// `textures` resolve through `cache` (unbound roles stay neutral white).
    ///
    /// `context.target` must be a single-sample `Rgba16Float` view matching
    /// the renderer's extent; `depth` must be `Depth32Float` of that extent.
    /// Builds the pass on first use.
    fn render_textured_forward(
        &mut self,
        context: RenderContext<'_>,
        depth: &wgpu::TextureView,
        mesh: &Mesh,
        instance_count: u32,
        textures: &MaterialTextureSet,
        cache: &TextureCache,
    );
}

/// Build the production [`RenderBackend`] (the deferred [`crate::renderer::Renderer3D`])
/// from `config`.
pub fn create_render_backend(
    device: &wgpu::Device,
    config: &RenderBackendConfig,
) -> Box<dyn RenderBackend> {
    let mut renderer =
        crate::renderer::Renderer3D::new(device, &config.surface_config, config.sample_count);
    renderer.set_exposure(config.exposure);
    renderer.set_color_grading(config.color_grading.clone());
    renderer.set_indirect_draw(config.indirect_draw);
    renderer.set_occlusion_culling(config.occlusion_culling);
    renderer.set_clustered_lights(config.clustered_lights);
    renderer.set_frame_culling(config.frame_culling);
    renderer.set_detail_culling(config.detail_culling);
    renderer.set_cull_debug(cull_debug_from_env());
    let debug_draw = crate::debug_draw::DebugDraw::new();
    debug_draw.set_enabled(debug_draw_from_env());
    renderer.set_debug_draw(debug_draw);
    renderer.set_material_anisotropy(device, config.material_anisotropy);
    Box::new(renderer)
}

/// Adapter implementing [`RenderBackend`] by delegating to the concrete
/// [`crate::renderer::Renderer3D`]; this is what [`create_render_backend`] hands out.
pub mod renderer3d_backend {
    use super::*;
    use crate::flags::AnisotropyLevel;
    use crate::renderer::Renderer3D;
    use crate::textures::{MaterialTextureSet, TextureCache};

    impl RenderBackend for Renderer3D {
        fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
            Renderer3D::resize(self, device, width, height);
        }

        fn set_camera(
            &mut self,
            queue: &wgpu::Queue,
            view_proj: &[[f32; 4]; 4],
            camera_pos: [f32; 3],
        ) {
            Renderer3D::set_camera(self, queue, view_proj, camera_pos);
        }

        fn set_csm_camera(&mut self, near: f32, far: f32, forward: [f32; 3]) {
            Renderer3D::set_csm_camera(self, near, far, forward);
        }

        fn set_lights(&mut self, queue: &wgpu::Queue, ambient: [f32; 3], lights: &[LightDesc]) {
            Renderer3D::set_lights(self, queue, ambient, lights);
        }

        fn set_shadow_atlas(&mut self, enabled: bool) {
            Renderer3D::set_shadow_atlas(self, enabled);
        }

        fn set_shadow_atlas_cache(&mut self, enabled: bool) {
            Renderer3D::set_shadow_atlas_cache(self, enabled);
        }

        fn upload_materials(
            &mut self,
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            materials: &[OpenPBRMaterial],
        ) {
            Renderer3D::upload_materials(self, device, queue, materials);
        }

        fn upload_instances(
            &mut self,
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            instances: &[InstanceData],
        ) {
            Renderer3D::upload_instances(self, device, queue, instances);
        }

        fn render_scene(&self, context: RenderContext<'_>, mesh: &Mesh, instance_count: u32) {
            Renderer3D::render_scene(
                self,
                context.device,
                context.queue,
                context.encoder,
                context.target,
                mesh,
                instance_count,
            );
        }

        fn material_anisotropy(&self) -> AnisotropyLevel {
            Renderer3D::material_anisotropy(self)
        }

        fn set_material_anisotropy(&mut self, device: &wgpu::Device, level: AnisotropyLevel) {
            Renderer3D::set_material_anisotropy(self, device, level);
        }

        fn render_textured_forward(
            &mut self,
            context: RenderContext<'_>,
            depth: &wgpu::TextureView,
            mesh: &Mesh,
            instance_count: u32,
            textures: &MaterialTextureSet,
            cache: &TextureCache,
        ) {
            self.ensure_textured_forward(context.device, context.queue);
            self.render_forward_textured(
                context.device,
                context.encoder,
                depth,
                context.target,
                mesh,
                instance_count,
                true,
                textures,
                cache,
            );
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
