//! The deferred `Renderer3D`: imperative hybrid pipeline of
//! gbuffer (5 MRT) -> lighting -> forward -> composite passes, plus the bloom
//! chain. This is the production implementation behind
//! [`crate::render_backend::RenderBackend`]; see also [`crate::frame_exec`]
//! for the render-graph-driven equivalent.

use crate::extraction::CustomMeshEntry;
use crate::flags::AnisotropyLevel;
use crate::gpu_culling::Culler;
use crate::gpu_culling::lod::level_args_offset;
use crate::mesh::{Mesh, SkinnedVertex, Vertex};
use crate::shaders;
use crate::skinning::{
    GBUFFER_SKINNED_RESOURCES, PALETTE_BYTE_SIZE, PaletteHandle, SkinnedDraw, palette_upload_bytes,
    skinned_entry_point, wgsl_vertex_source_skinned,
};
use crate::textures::{
    CpuImage, GpuTexture, MaterialTextureSet, TextureCache, TextureRole,
    sampler_descriptor_for_role, upload_texture,
};
use glam::Mat4;
use ornis_animation::SkinningMode;
use ornis_assets::scene::LightDesc;
use ornis_core::Entity;
use ornis_core::material::{OPENPBR_MATERIAL_SIZE, OpenPBRMaterial};
use std::borrow::Cow;
use std::collections::HashMap;
use wgpu::util::DeviceExt;

mod aa;
mod ao;
mod buffers;
mod clusters;
mod construct;
mod cull_debug;
mod culling;
mod custom_lod;
mod debug_draw;
mod decal;
mod deferred;
mod fade;
mod forward;
mod frame_cull;
mod froxel_grid;
mod gbuffer;
mod ibl_bind;
mod ies;
mod lights;
mod mesh_cache;
mod meshes;
mod meshlet_draw;
#[cfg(test)]
mod normal_map_gpu;
mod occlusion;
pub(crate) mod outline;
mod post;
use ornis_render_shadows::shadow_atlas;
mod shadows;
mod sky;
mod sky_draw;
#[cfg(test)]
pub(crate) mod test_util;
mod triangle_cull;
mod window_view;

pub(crate) use aa::{AaPipelines, AaState};
/// Anti-aliasing pass inputs (re-exported for pass authors; see
/// [`TaaInputs`]).
pub use aa::{EdgeInputs, TaaInputs};
pub(crate) use ao::AoPipelines;
/// AO pass inputs (re-exported for pass authors; see [`AoRawInputs`]).
pub use ao::{AoBlurInputs, AoRawInputs};
pub use buffers::{InstanceData, MaterialIdx, PerObjectGpu};
pub use clusters::ClusterLightStats;
#[cfg(test)]
pub(crate) use clusters::ClusterSpan;
pub(crate) use clusters::{ClusterParams, ClusteredLights};
// Cluster-assignment reference, heat ramp mirror and readback selector for
// the GPU parity gates (test-only, like the extraction culler's CPU mirror).
#[cfg(test)]
pub(crate) use clusters::{
    CLUSTER_COUNT, ClusterBuffer, ClusterOccupancy, MAX_CLUSTERED_LIGHTS,
    cpu::cpu_assign_lights_to_clusters,
};
// Path-stability re-export: `crate::renderer::staging_capacity_for_instances`
// before the split; no in-crate users outside its module right now.
#[allow(unused_imports)]
pub(crate) use buffers::{InstanceFrame, staging_capacity_for_instances};
pub(crate) use decal::DecalTargets;
pub use deferred::LightingPass;
pub use forward::{
    BlendMode, ForwardPass, TexturedForwardPass, TransparencyError, TransparencyOptions,
    forward_blend_state, sort_by_depth,
};
pub use frame_cull::{CullDisengaged, FrameCullStats, FrameCulling, ViewCullCounts};
pub use gbuffer::{GBufferTextures, GbufferTargets, TexturedGbufferDraw, TexturedGbufferPass};
pub use ies::{IesProfileStats, MAX_IES_PROFILES};
pub use lights::CsmCamera;
pub(crate) use lights::{GpuLight, LIGHT_KIND_DIRECTIONAL, LightingUniform};
pub use lights::{LightUploadStats, MAX_LIGHTS, ShadingDebug, count_light_drops};
pub use meshlet_draw::MeshletDrawStatus;
pub(crate) use occlusion::DEPTH_READBACK;
#[cfg(feature = "test-util")]
pub use occlusion::{
    OcclusionCounts, OcclusionSnapshot, hiz_reference_occluded, hiz_reference_pyramid,
    hiz_reference_sphere_occluded,
};
pub(crate) use triangle_cull::PrepassRole;
use triangle_cull::bind_custom_indices;
pub use triangle_cull::{MIN_CULLED_TRIANGLES, TriangleCulling};
#[cfg(feature = "test-util")]
pub use triangle_cull::{TriangleCullSnapshot, triangle_cull_reference};
// Path-stability re-exports: `crate::renderer::X` before the split; no
// in-crate users outside their module right now.
#[allow(unused_imports)]
pub(crate) use lights::{
    GpuLightKind, LIGHT_KIND_DISK, LIGHT_KIND_POINT, LIGHT_KIND_RECTANGLE, LIGHT_KIND_SPOT,
};
pub use meshes::{
    CustomGbufferDraw, StagedCustomMesh, custom_draw_items, upload_custom_mesh,
    upload_skinned_mesh, upload_vertex_rows,
};
pub(crate) use post::ColorGradingPass;
pub(crate) use post::FogPipeline;
pub use post::{
    BloomPass, CompositeInputs, CompositePass, CompositeResources, FogInputs, FroxelFogInputs,
};
pub use shadows::{
    CSM_CASCADES, CSM_SPLIT_LAMBDA, POINT_SHADOW_CUBES, SHADOW_CUBE_NEAR, SHADOW_CUBE_SIZE,
    SHADOW_LAYERS, SHADOW_ORTHO_HALF, SHADOW_SIZE, shadow_fit_for_bounds,
};

#[cfg(test)]
pub(crate) use lights::csm_cascade_vps;
pub(crate) use lights::csm_cascade_vps_ex;
pub(crate) use shadows::{dir_shadow_vp, dir_shadow_vp_fitted, point_cube_face_vp, spot_shadow_vp};

use frame_cull::{ListedBatch, ShadowDraw, ShadowView, ShadowViewSet};
use meshlet_draw::MeshletBatch;
use occlusion::OcclusionPass;
use shadows::CUBE_FACE_COUNT;

/// Shared read guard that recovers from a poisoned [`std::sync::RwLock`].
pub(crate) fn read_lock<T>(lock: &std::sync::RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(|e| e.into_inner())
}

/// Exclusive write guard that recovers from a poisoned [`std::sync::RwLock`].
pub(crate) fn write_lock<T>(lock: &std::sync::RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(|e| e.into_inner())
}

/// CPU-updated uniform buffer: the host writes it, the shader reads it.
///
/// `BitOr` on wgpu usages is not `const`, so this is `union` (which is).
const CPU_UNIFORM_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);

/// Color target rendered into by one pass and sampled by a later pass.
///
/// `BitOr` on wgpu usages is not `const`, so this is `union` (which is).
const RENDER_TARGET_USAGE: wgpu::TextureUsages =
    wgpu::TextureUsages::RENDER_ATTACHMENT.union(wgpu::TextureUsages::TEXTURE_BINDING);

/// How a pass submits the shared mesh batch of a frame.
#[derive(Clone, Copy)]
pub(crate) enum BatchDraw<'a> {
    /// Classic `draw_indexed` over `0..instance_count` of the staged
    /// per-object buffer.
    Direct {
        /// Uploaded instances of the shared mesh to draw.
        instance_count: u32,
    },
    /// One
    /// [`draw_indexed_indirect`](wgpu::RenderPass::draw_indexed_indirect)
    /// over the culler's compacted batch: `src_buffer` binds as
    /// `per_objects`, `visible_indices` as the group-1 indirection, and
    /// `args_buffer` carries the draw.
    Indirect {
        /// Culler that compacted this frame's batch.
        culler: &'a Culler,
    },
}

/// Selects how the gbuffer node submits the shared batch: the culler's
/// compacted draw only when a batch was armed for the frame *and* the
/// culler is present — every other combination draws the classic
/// direct range (opt-out, missed prepare, and the
/// `CapacityExceeded` fallback all land here).
pub(crate) fn select_shared_batch(
    armed: bool,
    culler: Option<&Culler>,
    instance_count: u32,
) -> BatchDraw<'_> {
    match (armed, culler) {
        (true, Some(culler)) => BatchDraw::Indirect { culler },
        _ => BatchDraw::Direct { instance_count },
    }
}

/// Records the culler's compacted batch: one
/// [`draw_indexed_indirect`](wgpu::RenderPass::draw_indexed_indirect) per
/// LOD level of the staged frame (#126; one without LOD), level `L` over
/// its region's indices group `groups[L]` with its args record. The caller
/// binds the pipeline, the source group, and the mesh buffers.
pub(crate) fn draw_culled_levels(
    rpass: &mut wgpu::RenderPass<'_>,
    culler: &Culler,
    groups: &[wgpu::BindGroup],
) {
    draw_level_args(
        rpass,
        &culler.args_buffer,
        (0..culler.drawn_levels(), groups),
    );
}

/// Records `levels` of a culler's compacted batch from its per-level
/// `args` buffer: level `L` over its region's indices group `groups[L]`
/// (`groups` holds every region's, from level 0). The caller binds the
/// pipeline, the source group, and the mesh buffers.
pub(crate) fn draw_level_args(
    rpass: &mut wgpu::RenderPass<'_>,
    args: &wgpu::Buffer,
    (levels, groups): (std::ops::Range<u32>, &[wgpu::BindGroup]),
) {
    let groups = groups.get(levels.start as usize..).unwrap_or_default();
    for (level, group) in levels.zip(groups) {
        rpass.set_bind_group(1, group, &[]);
        rpass.draw_indexed_indirect(args, level_args_offset(level));
    }
}

pub use ornis_render_core::CameraUniform;

/// Native MSAA sample count: 4x multisampled color/depth with resolve into
/// the presented/observed texture.
///
/// This is the count the native shell passes as `sample_count` (see
/// [`Renderer3D::new`] and
/// [`crate::render_backend::RenderBackendConfig::sample_count`) after gating
/// it through [`negotiate_sample_count`]. Pass policy per target:
///
/// * geometry layers (g-buffer float colors, forward HDR color) render 4x
///   multisampled and resolve into single-sample textures that downstream
///   passes sample — shaders and layouts stay single-sample there;
/// * g-buffer depth and the integer material-id layer have no resolve target
///   in `wgpu`, so they stay multisampled and are loaded as sample 0 (see
///   [`crate::shaders::resource_stays_multisampled`]);
/// * fullscreen passes (lighting output, composite, bloom, fog target) and
///   shadow maps stay single-sample, while the frame-plan pool follows this
///   count for its geometry layers (sampling the single-sample resolves
///   owned here — see [`Renderer3D::forward_resolve_view`]): every
///   pipeline's `multisample.count` matches its attachments.
pub use ornis_render_core::MSAA_SAMPLE_COUNT;

/// Single-sample count: the default everywhere (headless gates, plan pool,
/// shadow maps, fullscreen passes) and the documented fallback when the
/// adapter cannot do [`MSAA_SAMPLE_COUNT`] (see [`negotiate_sample_count`]).
/// The 1x path never allocates resolve targets and records no resolves, so
/// existing pixel-parity gates stay green by construction.
pub const SINGLE_SAMPLE_COUNT: u32 = 1;

/// Scene-linear color of the deferred lighting pass.
///
/// Half-float, not the surface format: an 8-bit sRGB target clamps every
/// channel to 1 before the composite's single ACES, so a grazing highlight
/// becomes a hard white pixel and a walking normal quantizes into a
/// whole-body flicker. The composite still tonemaps once into the
/// swapchain.
pub use ornis_render_core::DEFERRED_HDR_FORMAT;

/// Clamps a requested sample count to the supported set (`{1, 4}`):
/// [`MSAA_SAMPLE_COUNT`] passes through, anything else (including 0, 2, 8)
/// falls back to [`SINGLE_SAMPLE_COUNT`]. Pure, so unit tests pin it without
/// a GPU. [`Renderer3D::new`] applies this; capability gating lives in
/// [`negotiate_sample_count`].
pub fn normalize_sample_count(requested: u32) -> u32 {
    if requested == MSAA_SAMPLE_COUNT {
        MSAA_SAMPLE_COUNT
    } else {
        SINGLE_SAMPLE_COUNT
    }
}

/// Negotiates the MSAA sample count for `requested` against `adapter`:
/// returns [`MSAA_SAMPLE_COUNT`] only when 4x multisampling is available
/// for every texture the MSAA path creates multisampled (g-buffer colors,
/// material id, depth, forward color) plus resolve support for every format
/// it resolves into (the float colors); otherwise returns
/// [`SINGLE_SAMPLE_COUNT`].
///
/// Two halves must both pass. First the WebGPU-guaranteed baseline (what the
/// device enforces for the feature-less device requests used throughout this
/// crate): adapter-specific flags are known to over-claim — native Metal
/// reports `MULTISAMPLE_X4` for `R32Uint`, whose creation then fails, which
/// is why the material-id layer uses `R16Uint` (spec-guaranteed multisample).
/// Second the adapter's own flags, for adapters weaker than the spec
/// (software rasterizers may miss a format). Either half failing falls back
/// to single-sample rendering instead of a validation panic: the lavapipe/CI
/// contract. The function itself never panics. Non-4 requests normalize to
/// 1 without consulting any table.
pub fn negotiate_sample_count(adapter: &wgpu::Adapter, requested: u32) -> u32 {
    use wgpu::TextureFormatFeatureFlags as Flags;
    if normalize_sample_count(requested) != MSAA_SAMPLE_COUNT {
        return SINGLE_SAMPLE_COUNT;
    }
    /// Formats the MSAA path creates multisampled (geometry colors, the
    /// integer material id, depth, forward color).
    const MSAA_STORAGE: [wgpu::TextureFormat; 5] = [
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Rg16Float,
        wgpu::TextureFormat::R16Uint,
        wgpu::TextureFormat::Rgba16Float,
        wgpu::TextureFormat::Depth32Float,
    ];
    /// Formats the MSAA path resolves into (the filterable float colors;
    /// depth and the integer id have no resolve target and stay multisampled).
    const RESOLVE_TARGETS: [wgpu::TextureFormat; 3] = [
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Rg16Float,
        wgpu::TextureFormat::Rgba16Float,
    ];
    // Spec-guaranteed baseline for feature-less devices (see above).
    let guaranteed_ok = MSAA_STORAGE.iter().all(|format| {
        format
            .guaranteed_format_features(wgpu::Features::empty())
            .flags
            .contains(Flags::MULTISAMPLE_X4)
    }) && RESOLVE_TARGETS.iter().all(|format| {
        format
            .guaranteed_format_features(wgpu::Features::empty())
            .flags
            .contains(Flags::MULTISAMPLE_RESOLVE)
    });
    // The adapter must not be weaker than the spec baseline.
    let adapter_ok = MSAA_STORAGE.iter().all(|format| {
        adapter
            .get_texture_format_features(*format)
            .flags
            .contains(Flags::MULTISAMPLE_X4)
    }) && RESOLVE_TARGETS.iter().all(|format| {
        adapter
            .get_texture_format_features(*format)
            .flags
            .contains(Flags::MULTISAMPLE_RESOLVE)
    });
    if guaranteed_ok && adapter_ok {
        MSAA_SAMPLE_COUNT
    } else {
        SINGLE_SAMPLE_COUNT
    }
}

/// Components in an RGB / xyz triple.
const VEC3_COMPONENTS: usize = 3;

/// Midpoint / half-extent scale (used by renderer tests).
#[cfg(test)]
const HALF: f32 = 0.5;

/// Indices per triangle.
const TRIANGLE_VERTS: usize = 3;

/// Components in an RGBA / homogeneous vector.
const VEC4_COMPONENTS: usize = 4;

/// Vertices in a fullscreen triangle-strip quad (`draw(0..4)`).
const FULLSCREEN_QUAD_VERTS: u32 = 4;

/// Initial per-object instance buffer capacity (grows on demand).
const INITIAL_MAX_OBJECTS: u32 = 256;

/// Initial material buffer capacity (grows on demand).
const INITIAL_MAX_MATERIALS: u32 = 64;

/// Default ambient when no scene lighting has been uploaded yet.
const DEFAULT_AMBIENT_RGB: [f32; 3] = [0.03, 0.03, 0.05];

/// The four core GPU buffers (camera / per-object / material / lighting).
struct CoreBuffers {
    camera: wgpu::Buffer,
    per_object: wgpu::Buffer,
    material: wgpu::Buffer,
    lighting: wgpu::Buffer,
}

/// One frame's staged indirect-batch inputs: the projection and the
/// number of shared-batch records at the front of the per-object buffer,
/// which [`prepare_indirect_batch`](Renderer3D::prepare_indirect_batch)
/// compacts in place (#127: the culler uploads no records of its own).
pub(crate) type StagedBatch = (glam::Mat4, u32);

/// The deferred 3D renderer: owns GPU buffers, pipelines and persistent
/// targets; drives the hybrid deferred+forward+bloom frame via its
/// `render_*` methods or the all-in-one [`Renderer3D::render_scene`].
///
/// Interior mutability note: `upload_*` may reallocate growable buffers
/// and rebuild their bind groups, so the buffers live behind an `RwLock`
/// — every other method only reads them, and the parallel command
/// recording path (`Sync`) keeps working. External callers keep the plain
/// `&self` signatures; no `&mut` threading through the schedule systems
/// or the WASM loop was needed.
pub struct Renderer3D {
    camera_buffer: wgpu::Buffer,
    per_object_buffer: std::sync::RwLock<wgpu::Buffer>,
    /// Model transforms from the preceding frame, keyed by stable entity
    /// identity so dense-lane reordering cannot transfer motion to another object.
    previous_instance_models: std::sync::RwLock<HashMap<Entity, glam::Mat4>>,
    /// Records staged by the preceding frame plus the entity list they were
    /// built for: lets an ECS change feed rebuild only the records an entity
    /// mutation invalidated (see
    /// [`stage_instance_records_changed`](Self::stage_instance_records_changed)).
    record_cache: std::sync::RwLock<buffers::RecordCache>,
    material_buffer: std::sync::RwLock<wgpu::Buffer>,
    lighting_buffer: wgpu::Buffer,
    /// Lazily built editor outline pipeline plus its per-instance flag
    /// buffer; only allocated on the first frame with outline flags.
    outline: std::sync::Mutex<Option<outline::OutlineGpu>>,
    _bind_group_layout: wgpu::BindGroupLayout,
    _bind_group: wgpu::BindGroup,
    _pipeline: wgpu::RenderPipeline,
    pbr_texture: wgpu::Texture,
    pbr_texture_view: wgpu::TextureView,
    sample_count: u32,
    /// Exposure multiplier applied by [`set_lights`](Self::set_lights);
    /// `1.0` (default) is the exact no-op. Set from
    /// [`crate::render_backend::RenderBackendConfig::exposure`].
    exposure: f32,
    /// Anisotropic level of the textured-forward material sampler.
    /// [`AnisotropyLevel::DEFAULT`] until
    /// [`set_material_anisotropy`](Self::set_material_anisotropy) runs
    /// (the backend factory forwards
    /// [`crate::render_backend::RenderBackendConfig::material_anisotropy`]).
    material_anisotropy: AnisotropyLevel,
    /// Large-world convention of this renderer. Compatibility (the default)
    /// keeps master depth, clear and matrix uploads.
    large_world: crate::large_world::LargeWorldConfig,
    /// World-space eye of the last [`set_camera`](Self::set_camera), used
    /// to rebuild camera-relative models and lights. Stored in `f64` so a
    /// 1 mm step 20 km from the origin survives the camera-relative subtract.
    camera_eye: std::sync::RwLock<[f64; 3]>,
    /// Eye of the preceding [`set_camera`](Self::set_camera), so previous
    /// models convert into the previous camera-relative frame.
    previous_camera_eye: std::sync::RwLock<[f64; 3]>,
    /// Whether the uploaded scene projection has an infinite far plane.
    /// Orthographic cameras and [`adapt_world_view_proj`](Self::adapt_world_view_proj)
    /// stay finite even when [`LargeWorldConfig::far`] is infinite.
    camera_infinite_far: std::sync::atomic::AtomicBool,
    /// First textured draw skipped in the current present. Cleared at the
    /// start of the next present.
    textured_draw_error: std::sync::Mutex<crate::frame_exec::TexturedDrawFault>,
    /// Deferred decal pipeline, storage buffer and the frame's instances.
    decal_state: std::sync::RwLock<crate::renderer::decal::DecalState>,
    /// GPU particle emitters, their spawn accounting and the simulation lists.
    pub(crate) particle_state: std::sync::RwLock<crate::particles::ParticleState>,
    /// Transparency mode of the forward pipeline (see
    /// [`TransparencyOptions`]); default off (golden-pinned `REPLACE`).
    transparency: TransparencyOptions,
    max_objects: std::sync::atomic::AtomicU32,
    max_materials: std::sync::atomic::AtomicU32,
    format: wgpu::TextureFormat,
    /// Format override of the next composite output (camera render targets,
    /// see [`Renderer3D::set_output_format`]); `None` means [`Self::format`].
    output_format: std::sync::RwLock<Option<wgpu::TextureFormat>>,
    /// Region and load policy of the next presented-target write (several
    /// window cameras per frame, see [`Renderer3D::set_window_view`]);
    /// default is the whole target, cleared.
    window_view: std::sync::RwLock<window_view::WindowView>,
    width: u32,
    height: u32,
    gbuffer: GBufferTextures,
    gbuffer_pipeline: wgpu::RenderPipeline,
    /// Motion-vector variant of the g-buffer pipeline; only runs for TAA
    /// plans, which provide the extra frame-graph attachment.
    gbuffer_motion_pipeline: wgpu::RenderPipeline,
    /// Indirect vertex variants: `per_objects[visible_indices[instance]]`.
    gbuffer_indirect_pipeline: wgpu::RenderPipeline,
    gbuffer_motion_indirect_pipeline: wgpu::RenderPipeline,
    gbuffer_bind_group_layout: wgpu::BindGroupLayout,
    gbuffer_indices_bind_group_layout: wgpu::BindGroupLayout,
    gbuffer_bind_group: std::sync::RwLock<wgpu::BindGroup>,
    /// Cached gbuffer bind group binding the culler's `src_buffer`
    /// as `per_objects` (built by `gbuffer_bind_group_with`): the
    /// culler buffers never move without recreating the culler, so one
    /// cached group serves every indirect draw instead of allocating per
    /// frame. Cleared when the culler is (re)created or the material
    /// table grows (see `rebind_storage_buffers`).
    indirect_bind_group: std::sync::RwLock<Option<wgpu::BindGroup>>,
    /// Group-1 compacted indices for the indirect vertex stage: one group
    /// per LOD region of the culler (#126; one without LOD), empty until
    /// the first indirect draw after a culler (re)creation.
    indirect_indices_bind_group: std::sync::RwLock<Vec<wgpu::BindGroup>>,
    /// Skinned g-buffer pipeline: [`wgsl_vertex_source_skinned`] vertex
    /// stage (palette blend) with the classic fragment stage and the same
    /// five MRT targets. Draws interleaved [`SkinnedVertex`] buffers; bind
    /// groups are built per draw from `skinned_bind_group_layout` (no
    /// cached group — the palette slot differs per entry).
    skinned_pipeline: wgpu::RenderPipeline,
    /// Motion-vector variant of the skinned g-buffer pipeline.
    skinned_motion_pipeline: wgpu::RenderPipeline,
    /// Skinned g-buffer pipeline over the two-group layout (skinned,
    /// then the g-buffer's indices) for the meshlet entry draws (see
    /// the `meshlet_draw::entry` module).
    skinned_indirect_pipeline: wgpu::RenderPipeline,
    /// Motion-vector variant of the skinned indirect pipeline.
    skinned_indirect_motion_pipeline: wgpu::RenderPipeline,
    /// Bind-group layout of the skinned passes (see
    /// [`GBUFFER_SKINNED_RESOURCES`]: camera, per-objects, materials plus
    /// current/previous palettes at bindings 3 and 4).
    skinned_bind_group_layout: wgpu::BindGroupLayout,
    /// Depth-only skinned pipeline for the 2D shadow pre-pass (same vertex
    /// stage, no fragment): skinned entries cast skinned depth, never
    /// bind-pose depth.
    skinned_shadow_pipeline: wgpu::RenderPipeline,
    /// Mirrored (`front_face: Cw`) depth-only skinned pipeline for the
    /// point-shadow cube faces (see [`point_cube_face_vp`]).
    skinned_shadow_cube_pipeline: wgpu::RenderPipeline,
    /// Packed joint-palette storage: one [`PALETTE_BYTE_SIZE`] slot per
    /// staged entry, written by [`upload_skin_palettes`](Self::upload_skin_palettes).
    palette_buffer: std::sync::RwLock<wgpu::Buffer>,
    /// Joint palettes uploaded by the previous frame (used by the skinned
    /// g-buffer vertex stage to write animated motion vectors).
    previous_palette_buffer: std::sync::RwLock<wgpu::Buffer>,
    /// GPU-side copy of the last frame's palette slots: the motion-vector
    /// history of GPU-IK entries, whose palette never reaches the host.
    palette_history: std::sync::RwLock<wgpu::Buffer>,
    /// Palette slot each entity held at the last window staging (GPU-IK
    /// history lookup). Only the window staging writes it: a texture-camera
    /// pass reuses the staged custom draws instead of re-staging, so it
    /// cannot replace the map with its filtered subset, and the window upload
    /// rewrites it with the full set afterwards. Palette growth clears it
    /// (the palette history is recreated empty).
    previous_ik_slots: std::sync::RwLock<HashMap<Entity, u32>>,
    /// GPU-side copy of the last presented frame's model matrix per
    /// per-object slot: the motion-vector history of every record, including
    /// the attach ones the GPU-IK pass patches in place. One compute pass
    /// rotates it for all slots (see [`crate::ik`]); slots reorder between
    /// frames, so the attach lookup is keyed by entity.
    attach_model_history: std::sync::RwLock<wgpu::Buffer>,
    /// Per-object slot each attached object held in the last presented
    /// frame (the attach history lookup).
    previous_attach_slots: std::sync::RwLock<HashMap<Entity, u32>>,
    /// Palette slot of each attached object's target palette in the last
    /// presented frame: the attach pass patches the palette on the GPU, so
    /// the CPU previous palette cannot know its delta and the next frame
    /// reprojects from the GPU history by entity instead.
    previous_attach_palette_slots: std::sync::RwLock<HashMap<Entity, u32>>,
    /// History source words the per-object model history pass reads: the
    /// header (slot count, order flag, publication generation) and the slot
    /// mapping (see [`crate::ik`]). Written once per frame by the record
    /// upload.
    history_source: std::sync::RwLock<wgpu::Buffer>,
    /// Dense entity order the per-object history was last published for:
    /// the slot mapping of an upload is computed against it, and a camera
    /// pre-pass never replaces it (only the window frame publishes).
    published_history: std::sync::RwLock<crate::ik::HistoryAlignment>,
    /// Publication generation of the per-object history: bumped by every
    /// window publish and by every invalidation (buffer growth), so an
    /// upload can only claim alignment with a snapshot of the same
    /// generation.
    history_generation: std::sync::atomic::AtomicU32,
    /// Per-object slots the history pass covers this frame (the record
    /// count of the last upload).
    history_slots: std::sync::atomic::AtomicU32,
    /// Per-object slot each attached object holds in the staged frame.
    staged_attach_slots: std::sync::RwLock<HashMap<Entity, u32>>,
    /// Motion-vector validity of the staged attached objects: valid only
    /// when their entity has a previous slot in the GPU history.
    attach_motion: std::sync::RwLock<HashMap<Entity, crate::antialias::MotionValidity>>,
    /// CPU shadow of the previous frame's palettes keyed by stable entity
    /// identity; palette-slot reordering cannot borrow another skin's pose.
    previous_skin_palettes: std::sync::RwLock<HashMap<Entity, Vec<u8>>>,
    /// Cross-frame per-entity GPU buffers for staged custom / skinned
    /// meshes (see `mesh_cache`).
    custom_mesh_cache: std::sync::RwLock<mesh_cache::CustomMeshCache>,
    /// Converted static custom geometry of the plain (non-textured)
    /// extraction, kept across frames so unchanged meshes come back as the
    /// same allocations (#379; see `plain_geometry`).
    plain_geometry: std::sync::Mutex<crate::extraction::TexturedGeometryCache>,
    /// Morph compute pre-pass (see [`crate::morph`]): morph deltas are applied
    /// once per vertex slot into the staged output buffer, before any pass
    /// reads custom geometry.
    morph_compute: crate::morph::MorphCompute,
    /// IK compute pre-pass (see [`crate::ik`], issue #381): solves the
    /// staged pre-IK pose into the palette slots the skinned vertex stage
    /// reads, before any pass draws them.
    ik_compute: crate::ik::IkCompute,
    /// Per-root GPU buffers of the IK pre-pass, reused across frames.
    ik_buffer_cache: std::sync::Mutex<crate::ik::IkBufferCache>,
    /// Capacity of [`Renderer3D::palette_buffer`] in palette slots; grows
    /// on demand like the per-object buffer.
    max_palettes: std::sync::atomic::AtomicU32,
    /// Slots written by the last [`upload_skin_palettes`](Self::upload_skin_palettes)
    /// call: draw handles at or past this are stale and record no commands
    /// (exact no-op, never an out-of-bounds bind).
    palette_count: std::sync::atomic::AtomicU32,
    /// Culler owning the indirect-batch dispatch buffers, created lazily
    /// by [`prepare_indirect_batch`](Self::prepare_indirect_batch) over
    /// the per-object buffer (resident: it reads the records in place,
    /// #127), grown (doubling) when a frame stages more instances and
    /// dropped when the per-object buffer is replaced.
    culler: std::sync::RwLock<Option<Culler>>,
    /// Opt-in switch for indirect submission of the shared mesh batch
    /// (see [`set_indirect_draw`](Self::set_indirect_draw)); default off.
    indirect_draw: std::sync::atomic::AtomicBool,
    /// Whether the last [`prepare_indirect_batch`](Self::prepare_indirect_batch)
    /// left an indirect batch ready to submit; cleared on opt-out and on
    /// fallback to the direct path.
    indirect_ready: std::sync::atomic::AtomicBool,
    /// Staged shared-batch inputs for a possible indirect submit:
    /// `(view_proj, record count)` set by `RenderSubmit` and taken by
    /// [`prepare_indirect_batch`](Self::prepare_indirect_batch) on the
    /// record path. Never consumed without the opt-in flag.
    staged_batch: std::sync::RwLock<Option<StagedBatch>>,
    /// CPU frame culling of the shared batch (#337): the record sphere
    /// mirror, the BVH, the shadow view-projections, and the listed shadow
    /// pipelines (see [`set_frame_culling`](Self::set_frame_culling)).
    frame_cull: std::sync::Mutex<frame_cull::FrameCull>,
    /// Two-phase Hi-Z occlusion culling of the indirect batch (#233; see
    /// [`set_occlusion_culling`](Self::set_occlusion_culling)).
    occlusion: std::sync::Mutex<occlusion::Occlusion>,
    /// Per-triangle culling of custom meshes in the camera passes (#235;
    /// see [`set_triangle_culling`](Self::set_triangle_culling)).
    triangle_cull: std::sync::Mutex<triangle_cull::TriangleCull>,
    /// Meshlet culling of the shared batch in the g-buffer pass (#235;
    /// see [`set_meshlet_culling`](Self::set_meshlet_culling)).
    meshlet_draw: std::sync::Mutex<meshlet_draw::MeshletDraw>,
    /// Cluster DAGs hosts registered for skinned entries (the
    /// animated stage of #385): staging refreshes the shared
    /// records of a registered entry from its frame palette while
    /// its staged mesh is the shared one.
    entry_cluster_dags: std::sync::RwLock<HashMap<Entity, meshes::RegisteredDag>>,
    /// Culling debug overlay switch and pipelines (#241; see
    /// [`set_cull_debug`](Self::set_cull_debug)).
    cull_debug: std::sync::Mutex<cull_debug::CullDebug>,
    /// Immediate-mode debug geometry queue and its pipelines (#163; see
    /// [`set_debug_draw`](Self::set_debug_draw)).
    debug_draw: std::sync::Mutex<debug_draw::DebugDrawOverlay>,
    lighting_pass: LightingPass,
    forward_pass: ForwardPass,
    /// Textured-forward pipeline plus fallbacks, built on demand by
    /// [`ensure_textured_forward`](Renderer3D::ensure_textured_forward);
    /// `None` until then (legacy flows never build it).
    textured_forward: Option<TexturedForwardPass>,
    /// Textured g-buffer, built on demand. `None` until the first textured
    /// deferred draw, so the untextured pipeline is untouched.
    textured_gbuffer: Option<TexturedGbufferPass>,
    composite_pass: CompositePass,
    /// Linear sampler shared by composite/bloom full-screen passes.
    composite_sampler: wgpu::Sampler,
    /// Bloom chain pipelines and params buffer.
    bloom_pass: BloomPass,
    /// Color-grade uniform + LUT read by the composite (#164; see
    /// [`set_color_grading`](Self::set_color_grading)).
    color_grading: ColorGradingPass,
    /// Current color-grade settings, packed into the uniform on every
    /// composite.
    color_grading_settings: std::sync::RwLock<crate::color_grading::ColorGrading>,
    /// Fullscreen transition fade applied at the very end of the frame (#502).
    screen_fade: std::sync::RwLock<crate::ScreenFade>,
    /// Lock-free fast-path flag: `true` only while `screen_fade.is_active()`.
    screen_fade_active: std::sync::atomic::AtomicBool,
    /// Lazy GPU state for the final fullscreen fade overlay (untouched when off).
    screen_fade_pass: std::sync::OnceLock<fade::ScreenFadePass>,
    /// GPU auto-exposure (histogram + adapt compute) and the shared exposure
    /// uniform the composite reads (see [`crate::auto_exposure`]); the manual
    /// path writes the constant multiplier into the same uniform.
    auto_exposure: crate::auto_exposure::AutoExposure,
    /// Selected exposure mode (manual constant or histogram eye adaptation),
    /// read on the composite record path.
    exposure_mode: std::sync::RwLock<crate::auto_exposure::ExposureMode>,
    /// Frame delta time (seconds) handed to the auto-exposure smoothing.
    /// Written by [`Renderer3D::set_frame_time`]; starts at the documented
    /// [`crate::auto_exposure::DEFAULT_FRAME_DT_SECONDS`] fallback until a
    /// host supplies the measured frame time.
    frame_dt_seconds: std::sync::RwLock<f32>,
    /// Opt-in atmospheric fog pass (disabled by default).
    fog: FogPipeline,
    /// Dynamic per-frame fog state driven by scene `Fog` component or host API.
    fog_state: std::sync::RwLock<crate::frame_passes::FogState>,
    /// Lock-free fast-path flag mirroring `fog_state` so disabled frames avoid
    /// taking the `RwLock`.
    fog_enabled: std::sync::atomic::AtomicBool,
    /// The froxel volume of the volumetric fog (#165, phase 2) and the
    /// injection pass that fills it. Idle while the fog is analytic.
    froxel: froxel_grid::FroxelGrid,
    /// Opt-in skybox pipeline. Idle until [`set_sky`](Self::set_sky).
    sky: sky::SkyPipeline,
    /// Authored sky source and bake cache. Default is off.
    sky_state: sky::SkyState,
    /// Screen-space AO pipelines (raw SSAO/GTAO kernels plus the bilateral
    /// blur) and the white fallback view. Disabled by default: never runs
    /// unless the plan wires [`crate::frame_passes::AoRawPass`].
    ao_passes: AoPipelines,
    /// Anti-aliasing pipelines (the temporal resolve and the edge filter)
    /// plus the history ping-pong. Idle until a plan wires
    /// [`TaaPass`](crate::frame_passes::TaaPass) or
    /// [`EdgeFilterPass`](crate::frame_passes::EdgeFilterPass).
    aa_passes: AaPipelines,
    /// The anti-aliasing state: the active mode, the jitter sequence of
    /// the temporal mode and the camera matrices of the last two frames.
    aa_state: AaState,
    /// White texel uploaded into the AO fallback texture on the first
    /// lighting pass (`new` has no queue — the IBL staging precedent).
    ao_white_staging: wgpu::Buffer,
    /// Set once the AO fallback texture holds white.
    ao_white_uploaded: std::sync::atomic::AtomicBool,
    /// Shadow-map array (one depth layer per light slot) plus per-layer
    /// views, light-space VP uniform buffers, the depth-only pipeline,
    /// and the comparison sampler used by both lighting entries.
    shadow_maps: wgpu::Texture,
    shadow_views: [wgpu::TextureView; SHADOW_LAYERS],
    /// Full-array view for sampling (`texture_depth_2d_array`).
    shadow_array_view: wgpu::TextureView,
    shadow_vp_buffers: [wgpu::Buffer; SHADOW_LAYERS],
    shadow_pipeline: wgpu::RenderPipeline,
    shadow_sampler: wgpu::Sampler,
    /// Shadow-casting lights assigned by the last
    /// [`set_lights`](Self::set_lights) call (layers `0..count`).
    shadow_count: std::sync::atomic::AtomicU32,
    /// Directional-shadow fit: `(center, half-extent)` set via
    /// [`set_shadow_bounds`](Self::set_shadow_bounds) from the scene AABB.
    /// `None` (default) keeps the legacy ±[`SHADOW_ORTHO_HALF`] box around
    /// the origin, so scenes that never set bounds render pixel-identical.
    shadow_fit: std::sync::RwLock<Option<([f32; 3], f32)>>,
    /// CSM camera description from [`set_csm_camera`](Self::set_csm_camera).
    /// `None` (default) keeps CSM off, so scenes that never opt in render
    /// pixel-identical to the legacy rig.
    csm_camera: std::sync::RwLock<Option<CsmCamera>>,
    /// Scene caster AABB for cascade depth (`min`, `max`), from
    /// [`set_csm_casters`](Self::set_csm_casters). `None` falls back to the
    /// legacy [`shadow_fit`](Self::shadow_fit) cube when that is set.
    csm_casters: std::sync::RwLock<Option<([f32; 3], [f32; 3])>>,
    /// Last camera uniform on the CPU (written by [`set_camera`](Self::set_camera)):
    /// cascade fitting reads its inverse view-projection.
    pub(crate) camera_cpu: std::sync::RwLock<CameraUniform>,
    /// CSM depth pool: one layer per cascade with per-layer views, the
    /// sampling array view, and per-layer VP uniforms (separate limit
    /// from [`SHADOW_LAYERS`], see #121). Shares the depth-only
    /// pipelines and the comparison sampler with the legacy pool.
    csm_maps: wgpu::Texture,
    csm_views: [wgpu::TextureView; CSM_CASCADES],
    csm_array_view: wgpu::TextureView,
    csm_vp_buffers: [wgpu::Buffer; CSM_CASCADES],
    /// Active CSM cascade count published by the last
    /// [`set_lights`](Self::set_lights) call (layers `0..count`).
    csm_count: std::sync::atomic::AtomicU32,
    /// Upload report of the last [`set_lights`](Self::set_lights) /
    /// [`set_lights_full`](Self::set_lights_full) call; read via
    /// [`light_upload_stats`](Self::light_upload_stats).
    last_light_stats: std::sync::RwLock<LightUploadStats>,
    /// Clustered-lighting GPU state (#130): the light storage, grid and
    /// index-list buffers plus the assignment compute pass. Bound by
    /// every lit pass; the assignment runs only while
    /// [`clustered_enabled`](Self::clustered_lights_enabled) and
    /// [`has_clustered_lights`](Self::has_clustered_lights) are both set.
    clusters: ClusteredLights,
    /// Switch for clustered point/spot lighting (see
    /// [`set_clustered_lights`](Self::set_clustered_lights)); default on
    /// (#234) — frames with no clustered lights skip the assignment pass
    /// and stay bit-identical to the legacy window loop.
    clustered_enabled: std::sync::atomic::AtomicBool,
    /// Whether the last [`set_lights`](Self::set_lights) call uploaded at
    /// least one clustered light beyond the uniform window. When `false`,
    /// the assignment compute pass and occupancy readback are skipped.
    has_clustered_lights: std::sync::atomic::AtomicBool,
    /// Upload side of the cluster report (`clustered`/`dropped`) of the
    /// last [`set_lights`](Self::set_lights) call; the occupancy fields are
    /// read from the cluster readback. Read via
    /// [`cluster_light_stats`](Self::cluster_light_stats).
    last_cluster_stats: std::sync::RwLock<ClusterLightStats>,
    /// Point-light shadow cubes: one depth cube per slot (6 faces),
    /// per-face views, sampling array view, per-face VP uniforms, and
    /// the active cube count. `params.w` on a point light indexes the
    /// cube slot (a separate index space from the 2D layers above —
    /// the evaluator picks the pool by light kind).
    shadow_cube_maps: wgpu::Texture,
    shadow_cube_views: [wgpu::TextureView; POINT_SHADOW_CUBES * CUBE_FACE_COUNT],
    shadow_cube_array_view: wgpu::TextureView,
    shadow_cube_vp_buffers: [wgpu::Buffer; POINT_SHADOW_CUBES * CUBE_FACE_COUNT],
    /// Mirrored depth-only pipeline for the cube faces (their VPs
    /// mirror NDC y — see [`point_cube_face_vp`] — so winding flips).
    shadow_cube_pipeline: wgpu::RenderPipeline,
    point_shadow_count: std::sync::atomic::AtomicU32,
    /// Requested atlas mode. Applied by the next [`set_lights`](Self::set_lights),
    /// which copies it into [`Self::atlas_latched`]. Off (the default)
    /// leaves the legacy layer array and cube pool in charge.
    atlas_enabled: std::sync::atomic::AtomicBool,
    /// Atlas mode published by the last `set_lights`. Render and the
    /// shadow binding follow this, not [`Self::atlas_enabled`], so a flag
    /// change cannot sample the previous light records from the other texture.
    atlas_latched: std::sync::atomic::AtomicBool,
    /// Skip unchanged tiles. Off by default, so moving casters keep updating.
    atlas_cache_enabled: std::sync::atomic::AtomicBool,
    /// Whether the forward bind group currently samples the atlas.
    atlas_bound: std::sync::atomic::AtomicBool,
    /// Side of the atlas this device can hold, capped at 4096.
    atlas_side: u32,
    /// Sizes and stamps from the last atlas pass that actually ran.
    /// `set_lights` plans against this and stores the result in
    /// [`Self::atlas_pending`]; the pass commits it.
    atlas_memory: std::sync::RwLock<shadow_atlas::AtlasMemory>,
    /// Plan from the latest `set_lights`, waiting for the atlas pass.
    /// Absent until that call, and taken when the pass commits it.
    atlas_pending: std::sync::RwLock<Option<shadow_atlas::AtlasMemory>>,
    /// Fill report of the last plan. Zero while the atlas is off.
    atlas_stats: std::sync::RwLock<shadow_atlas::AtlasStats>,
    /// Depth atlas, created on the first [`set_shadow_atlas`](Self::set_shadow_atlas)
    /// that turns it on. Absent while the feature stays off.
    atlas_images: std::sync::OnceLock<shadows::AtlasImages>,
    /// Writes the clear depth into one tile. A pass clear would wipe the
    /// whole atlas, so a cached tile could not survive the next frame.
    atlas_clear_pipeline: wgpu::RenderPipeline,
    /// Set after the atlas attachment has been cleared once. Later frames
    /// reset only the tiles whose stamp changed.
    atlas_initialized: std::sync::atomic::AtomicBool,
    atlas_vp_buffers: Vec<wgpu::Buffer>,
    atlas_draws: std::sync::RwLock<Vec<shadow_atlas::AtlasGpuDraw>>,
    /// Mixed into each cached view-projection hash. Ignored while the
    /// atlas cache is off, which is the default.
    shadow_caster_stamp: std::sync::atomic::AtomicU64,
    /// Split-sum IBL textures. Default is 1×1 black with weight 0.
    ibl: crate::ibl::IblTargets,
    /// LUT + black-face bytes copied into [`Self::ibl`] on the first pass
    /// that samples it (`new` has no queue).
    ibl_staging: wgpu::Buffer,
    /// Set once the IBL textures hold finite texels.
    ibl_uploaded: std::sync::atomic::AtomicBool,
    /// `f32` bits of the IBL weight, so [`set_lights`](Self::set_lights)
    /// (`&self`) can rewrite the uniform without clearing IBL.
    ibl_weight_bits: std::sync::atomic::AtomicU32,
    /// Set once [`Self::set_explicit_environment_weight`] runs. While set,
    /// cube binds keep this weight instead of the automatic 0/1.
    ibl_weight_explicit: std::sync::atomic::AtomicBool,
    /// `f32` bits of the prefilter's highest mip.
    ibl_max_mip_bits: std::sync::atomic::AtomicU32,
    /// [`ShadingDebug`] discriminant, so [`set_lights`](Self::set_lights)
    /// (`&self`) can rewrite the uniform without clearing the debug view.
    shading_debug: std::sync::atomic::AtomicU32,
    /// IES photometric atlas bound to the deferred lighting entries: slot 0
    /// is the flat-1.0 sentinel, [`set_ies_profiles`](Self::set_ies_profiles)
    /// fills the rest.
    ies_atlas: ies::IesAtlas,
    /// Profiles accepted by the last IES upload; valid light slots are
    /// `1..=count`.
    ies_profile_count: std::sync::atomic::AtomicU32,
    /// Report of the last IES upload, read via
    /// [`ies_profile_stats`](Self::ies_profile_stats).
    last_ies_stats: std::sync::RwLock<IesProfileStats>,
}

impl Renderer3D {
    /// MSAA sample count this renderer was built with (see
    /// [`crate::render_backend::RenderBackendConfig::sample_count`]):
    /// [`SINGLE_SAMPLE_COUNT`] (1) or [`MSAA_SAMPLE_COUNT`] (4) — anything
    /// else passed to [`new`](Self::new) normalizes to 1.
    pub fn sample_count(&self) -> u32 {
        self.sample_count
    }

    /// Records the first skipped textured draw of this present and reports
    /// whether it was announced on stderr.
    pub(crate) fn record_skipped_textured_draw(
        &self,
        result: Result<(), crate::frame_exec::TexturedFrameError>,
    ) -> bool {
        self.textured_draw_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .note(result)
    }

    /// Starts a present. The last logged error stays, so a repeated skip
    /// does not print again.
    pub(crate) fn clear_textured_draw_error(&self) {
        self.textured_draw_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .begin_present();
    }

    /// Drops the logged error when this present skipped nothing.
    pub(crate) fn finish_textured_draw_present(&self) {
        self.textured_draw_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .finish_present();
    }

    /// The textured draw skipped in the current present, if one was.
    // qual:api — public present query; hosts read it outside this crate's call graph.
    pub fn textured_draw_error(&self) -> Option<crate::frame_exec::TexturedFrameError> {
        self.textured_draw_error
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .current()
    }

    /// Single-sample view of the forward HDR resolve target, `Some` only in
    /// MSAA mode (see [`MSAA_SAMPLE_COUNT`]): the frame-plan composite and
    /// bloom bright-pass sample this at 4x, where the pooled forward layer
    /// itself is multisampled. `None` at 1x (sample the pooled view there).
    pub fn forward_resolve_view(&self) -> Option<&wgpu::TextureView> {
        self.forward_pass.resolve_view.as_ref()
    }

    /// Exposure multiplier applied by [`set_lights`](Self::set_lights);
    /// `1.0` (default) is the exact no-op. Set from
    /// [`crate::render_backend::RenderBackendConfig::exposure`].
    pub fn exposure(&self) -> f32 {
        self.exposure
    }

    /// Replace the exposure multiplier applied by future
    /// [`set_lights`](Self::set_lights) calls (default `1.0`). Non-finite
    /// input is ignored.
    ///
    /// This is the **pre-exposure**: the value is folded into the light
    /// colors on CPU by the next light upload, so it changes the HDR the
    /// auto-exposure histogram meters but never the tone-mapper's own
    /// [`ExposureMode`](crate::auto_exposure::ExposureMode) multiplier. The
    /// two therefore never double-apply: under `Manual` the light color
    /// carries `exposure` and the composite carries the manual multiplier;
    /// under `Auto` the adaptation meters the pre-exposed HDR and compensates
    /// for it (the adapted exposure tracks scene brightness, not this bias).
    pub fn set_exposure(&mut self, exposure: f32) {
        if exposure.is_finite() {
            self.exposure = exposure;
        }
    }

    /// Anisotropic level of the textured-forward material sampler.
    pub fn material_anisotropy(&self) -> AnisotropyLevel {
        self.material_anisotropy
    }

    /// Selected post-tone-mapper exposure mode (see
    /// [`crate::auto_exposure::ExposureMode`]); manual `1.0` by default, so
    /// frames are pixel-identical to the pre-auto-exposure renderer.
    pub fn exposure_mode(&self) -> crate::auto_exposure::ExposureMode {
        *read_lock(&self.exposure_mode)
    }

    /// Replace the post-tone-mapper exposure mode applied by future
    /// composites. [`crate::auto_exposure::ExposureMode::Manual`] writes the
    /// constant multiplier; [`crate::auto_exposure::ExposureMode::Auto`] runs
    /// the histogram/adapt compute passes against the lit HDR target.
    ///
    /// Both modes write the same shared uniform, so a switch starts from the
    /// multiplier the previous mode last wrote: the first `Auto` frame
    /// smooths away from the manual multiplier that was on screen, not from
    /// `1.0`.
    ///
    /// `Auto` advances in EV **per second**, so it needs the real frame delta:
    /// hosts must call [`set_frame_time`](Self::set_frame_time) on every frame
    /// while auto mode is active (until then the documented
    /// [`DEFAULT_FRAME_DT_SECONDS`](crate::auto_exposure::DEFAULT_FRAME_DT_SECONDS)
    /// fallback is used, which makes the adaptation frame-rate dependent).
    ///
    /// The multiplier is applied **before** tone mapping (post-lighting,
    /// pre-tonemap) in the composite — `aces(hdr * multiplier)`; it is a
    /// different knob from the Lux pre-exposure of
    /// [`set_exposure`](Self::set_exposure), which is baked into the light
    /// colors on CPU.
    // qual:api — public renderer entry; in-tree callers are the unit tests.
    pub fn set_exposure_mode(&self, mode: crate::auto_exposure::ExposureMode) {
        *write_lock(&self.exposure_mode) = mode;
    }

    /// Color-grade settings the composite applies (#164): tonemapper, 3D
    /// LUT, white balance, lift/gamma/gain, contrast, saturation, vignette,
    /// chromatic aberration and grain.
    ///
    /// The default ([`crate::color_grading::ColorGrading::default`]) is
    /// disabled, which keeps the master ACES path bit-identical. Hosts drive
    /// it from the [`crate::color_grading::ColorGrading`] ECS resource or
    /// [`crate::render_backend::RenderBackendConfig::color_grading`]; the
    /// settings are packed into the composite uniform on the next frame.
    pub fn color_grading(&self) -> crate::color_grading::ColorGrading {
        read_lock(&self.color_grading_settings).clone()
    }

    /// Replace the color-grade settings applied by future composites.
    ///
    /// Non-finite numbers are sanitized when the settings are packed, so a
    /// bad value can never poison the frame. The attached LUT (if any) is
    /// uploaded on the next composite, once per `Arc` identity. The
    /// tonemapper (and every other field) only applies while
    /// [`ColorGrading::enabled`](crate::color_grading::ColorGrading::enabled)
    /// is set: a disabled chain is the master ACES path bit for bit.
    pub fn set_color_grading(&self, settings: crate::color_grading::ColorGrading) {
        *write_lock(&self.color_grading_settings) = settings;
    }

    /// Lock-free check for whether a fullscreen transition fade is active.
    #[must_use]
    pub fn is_screen_fade_active(&self) -> bool {
        self.screen_fade_active
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Current fullscreen transition fade applied at the end of the frame.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn screen_fade(&self) -> crate::ScreenFade {
        *read_lock(&self.screen_fade)
    }

    /// Replace the fullscreen transition fade applied at the end of the frame.
    ///
    /// [`ScreenFade::OFF`](crate::ScreenFade::OFF) skips the fade pass
    /// completely so the rendered frame stays bit-identical at zero GPU cost.
    pub fn set_screen_fade(&self, fade: crate::ScreenFade) {
        *write_lock(&self.screen_fade) = fade;
        self.screen_fade_active
            .store(fade.is_active(), std::sync::atomic::Ordering::Relaxed);
    }

    /// Records the final fullscreen fade overlay onto `target` when active.
    ///
    /// Exact no-op (zero GPU commands, zero pipeline allocation) when
    /// [`ScreenFade::OFF`](crate::ScreenFade::OFF) is set.
    pub fn record_screen_fade(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
    ) {
        if !self.is_screen_fade_active() {
            return;
        }
        let fade = *read_lock(&self.screen_fade);
        if !fade.is_active() {
            return;
        }
        let pass = self
            .screen_fade_pass
            .get_or_init(|| fade::ScreenFadePass::new(device));
        let format = read_lock(&self.output_format).unwrap_or(self.format);
        pass.record(device, queue, encoder, target, format, fade);
    }

    /// Measured frame delta time (seconds) used by the auto-exposure
    /// smoothing. Defaults to
    /// [`DEFAULT_FRAME_DT_SECONDS`](crate::auto_exposure::DEFAULT_FRAME_DT_SECONDS)
    /// until a host supplies the real elapsed time.
    pub(crate) fn frame_dt_seconds(&self) -> f32 {
        *read_lock(&self.frame_dt_seconds)
    }

    /// Sets the frame delta time (seconds) handed to the auto-exposure
    /// smoothing (Bevy's `globals.delta_time`). Hosts should call this every
    /// frame with the measured elapsed time while
    /// [`ExposureMode::Auto`](crate::auto_exposure::ExposureMode::Auto) is
    /// active; the adapt speed is expressed in F-stops per second, so a `dt`
    /// that ignores the real frame time makes the adaptation FPS-dependent.
    /// Values are clamped to
    /// `[MIN_FRAME_DT_SECONDS](crate::auto_exposure::MIN_FRAME_DT_SECONDS),
    /// [MAX_FRAME_DT_SECONDS](crate::auto_exposure::MAX_FRAME_DT_SECONDS)` and
    /// non-finite input is ignored (a stored `NaN` step would black out every
    /// later frame).
    pub fn set_frame_time(&self, dt_seconds: f32) {
        if !dt_seconds.is_finite() {
            return;
        }
        *write_lock(&self.frame_dt_seconds) = dt_seconds.clamp(
            crate::auto_exposure::MIN_FRAME_DT_SECONDS,
            crate::auto_exposure::MAX_FRAME_DT_SECONDS,
        );
    }

    /// Host hook for the frame delta: stores the measured time through
    /// [`set_frame_time`](Self::set_frame_time) only while
    /// [`ExposureMode::Auto`](crate::auto_exposure::ExposureMode::Auto) is
    /// active, because the manual composite never runs the adapt pass and
    /// would only overwrite the value the first Auto frame needs.
    ///
    /// Returns whether the measurement was stored. Hosts call this once per
    /// frame with their measured elapsed time; the clamp and non-finite
    /// contract is [`set_frame_time`](Self::set_frame_time)'s.
    // qual:api
    pub fn set_frame_time_if_auto(&self, dt_seconds: f32) -> bool {
        if !matches!(
            self.exposure_mode(),
            crate::auto_exposure::ExposureMode::Auto(_)
        ) {
            return false;
        }
        self.set_frame_time(dt_seconds);
        true
    }

    /// Deferred lighting debug term. Stored across [`set_lights`](Self::set_lights);
    /// the next light upload writes it into `debug_view`. [`ShadingDebug::Beauty`]
    /// keeps the frame unchanged. Forward draws ignore the selector.
    pub fn set_shading_debug(&self, view: ShadingDebug) {
        self.shading_debug
            .store(view as u32, std::sync::atomic::Ordering::Relaxed);
    }

    /// Transparency mode of the forward pipeline (see
    /// [`TransparencyOptions`]).
    pub fn transparency(&self) -> TransparencyOptions {
        self.transparency
    }

    /// Reallocate all size-dependent textures and re-record dependent
    /// pipelines after the output extent changed. Extents are clamped to >= 1.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        (self.width, self.height) = (width, height);

        self.recreate_pbr_target(device, width, height);

        self.gbuffer = Self::create_gbuffer(device, width, height, self.sample_count);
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
            &self.camera_buffer,
            &read_lock(&self.per_object_buffer),
            &read_lock(&self.material_buffer),
            self.sample_count,
            self.large_world.depth.depth_compare(),
        );
        self.gbuffer_pipeline = gbuffer_pipeline;
        self.gbuffer_motion_pipeline = gbuffer_motion_pipeline;
        self.gbuffer_indirect_pipeline = gbuffer_indirect_pipeline;
        self.gbuffer_motion_indirect_pipeline = gbuffer_motion_indirect_pipeline;
        self.gbuffer_bind_group_layout = gbuffer_bind_group_layout;
        self.gbuffer_indices_bind_group_layout = gbuffer_indices_bind_group_layout;
        *write_lock(&self.gbuffer_bind_group) = gbuffer_bind_group;
        self.forget_listed_shadow_state();
        self.forget_meshlet_stream_pipelines();

        self.lighting_pass =
            Self::create_lighting_pass(device, &self.pbr_texture_view, self.sample_count);

        self.forward_pass = Self::create_forward_pass(
            device,
            &self.camera_buffer,
            &read_lock(&self.per_object_buffer),
            &read_lock(&self.material_buffer),
            &self.lighting_buffer,
            self.shadow_sample_view(),
            &self.shadow_sampler,
            &self.shadow_cube_array_view,
            &self.csm_array_view,
            &self.ibl,
            &self.clusters,
            &self.gbuffer_indices_bind_group_layout,
            width,
            height,
            self.sample_count,
            self.transparency,
            self.large_world.depth.depth_compare(),
        );

        self.composite_pass = Self::create_composite_pass(device, self.format);

        // The temporal history follows the surface size; the old frames do
        // not belong to the new extent, so the history starts empty.
        self.aa_passes.resize_history(device, width, height);
        self.aa_state.invalidate_history();
        self.sky.resize(device, width, height);
    }

    /// Recreate the single-sample HDR lighting target at the new extent.
    fn recreate_pbr_target(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.pbr_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("pbr render target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            // Fullscreen lighting output: single-sample in all modes (see `new`).
            sample_count: SINGLE_SAMPLE_COUNT,
            dimension: wgpu::TextureDimension::D2,
            format: DEFERRED_HDR_FORMAT,
            usage: RENDER_TARGET_USAGE,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.pbr_texture_view = self
            .pbr_texture
            .create_view(&wgpu::TextureViewDescriptor::default());
    }

    /// View of the final lit HDR image produced by the legacy-path lighting pass.
    pub fn pbr_view(&self) -> &wgpu::TextureView {
        &self.pbr_texture_view
    }

    /// Bytes allocated by the persistent renderer textures: the five
    /// g-buffer MRTs plus depth, lighting and forward targets, temporal
    /// history targets (only after the first TAA resolve), shadow-map
    /// arrays/cubes and the CSM pool, the IES photometric atlas, and — when
    /// [`MSAA_SAMPLE_COUNT`] is active — the single-sample resolve targets.
    pub fn texture_budget(&self) -> u64 {
        let bpp = crate::transient_pool::format_bytes_per_pixel;
        let w = self.width as u64;
        let h = self.height as u64;
        let s = self.sample_count as u64;
        let gbuffer = (bpp(wgpu::TextureFormat::Rgba8Unorm)
            + bpp(wgpu::TextureFormat::Rg16Float)
            + bpp(wgpu::TextureFormat::R16Uint)
            + bpp(wgpu::TextureFormat::Rg16Float)
            + bpp(wgpu::TextureFormat::Rgba16Float)
            + bpp(wgpu::TextureFormat::Depth32Float)) as u64
            * w
            * h
            * s;
        let pbr = bpp(DEFERRED_HDR_FORMAT) as u64 * w * h;
        let forward = bpp(wgpu::TextureFormat::Rgba16Float) as u64 * w * h * s;
        // Resolve targets are single-sample (`None` at 1x): four g-buffer
        // float layers plus the forward HDR color, only when MSAA is active.
        let resolves = if self.gbuffer.resolves.is_some() {
            (bpp(wgpu::TextureFormat::Rgba8Unorm)
                + bpp(wgpu::TextureFormat::Rg16Float)
                + bpp(wgpu::TextureFormat::Rg16Float)
                + bpp(wgpu::TextureFormat::Rgba16Float)) as u64
                * w
                * h
        } else {
            0
        } + if self.forward_pass.resolve_view.is_some() {
            bpp(wgpu::TextureFormat::Rgba16Float) as u64 * w * h
        } else {
            0
        };
        let shadow_size = self.shadow_maps.size();
        let shadow = bpp(wgpu::TextureFormat::Depth32Float) as u64
            * shadow_size.width as u64
            * shadow_size.height as u64
            * shadow_size.depth_or_array_layers as u64;
        let cube_size = self.shadow_cube_maps.size();
        let cubes = bpp(wgpu::TextureFormat::Depth32Float) as u64
            * cube_size.width as u64
            * cube_size.height as u64
            * cube_size.depth_or_array_layers as u64;
        let csm_size = self.csm_maps.size();
        let csm = bpp(wgpu::TextureFormat::Depth32Float) as u64
            * csm_size.width as u64
            * csm_size.height as u64
            * csm_size.depth_or_array_layers as u64;
        let atlas = self.atlas_image_bytes();
        let ies = bpp(wgpu::TextureFormat::R32Float) as u64
            * ornis_texture::IES_ATLAS_SIZE as u64
            * ornis_texture::IES_ATLAS_SIZE as u64;
        let history = if self.aa_passes.has_history() {
            2 * bpp(crate::renderer::aa::HISTORY_FORMAT) as u64 * w * h
        } else {
            0
        };
        gbuffer + pbr + forward + resolves + history + shadow + cubes + csm + atlas + ies
    }

    /// Bytes of the atlas depth image, or zero until the first enable.
    fn atlas_image_bytes(&self) -> u64 {
        let Some(images) = self.atlas_images.get() else {
            return 0;
        };
        let size = images.maps.size();
        crate::transient_pool::format_bytes_per_pixel(wgpu::TextureFormat::Depth32Float) as u64
            * size.width as u64
            * size.height as u64
            * size.depth_or_array_layers as u64
    }

    /// Depth the scene passes clear to (`1` standard, `0` reverse-Z).
    pub(crate) fn scene_clear_depth(&self) -> f32 {
        self.large_world.depth.clear_depth()
    }

    /// GPU view-projection of `view` under this renderer's convention.
    ///
    /// Compatibility returns the historical world-space matrix. Reverse-Z
    /// remaps depth; camera-relative drops the view translation.
    pub fn gpu_view_projection(
        &self,
        view: &crate::camera::CameraView,
        surface_size: (u32, u32),
    ) -> (glam::Mat4, glam::Vec3) {
        let (vp, eye) = self.gpu_view_projection_f64(
            view,
            view.eye.as_dvec3(),
            view.target.as_dvec3(),
            surface_size,
        );
        (vp, eye.as_vec3())
    }

    /// [`Self::gpu_view_projection`] from an `f64` look-at, so a 1 mm
    /// camera step 20 km from the origin is not quantized to `f32`.
    pub fn gpu_view_projection_f64(
        &self,
        view: &crate::camera::CameraView,
        eye: glam::DVec3,
        target: glam::DVec3,
        surface_size: (u32, u32),
    ) -> (glam::Mat4, glam::DVec3) {
        let infinite = matches!(self.large_world.far, crate::large_world::FarPlane::Infinite)
            && matches!(
                view.projection,
                ornis_assets::scene::CameraProjection::Perspective
            );
        self.camera_infinite_far
            .store(infinite, std::sync::atomic::Ordering::Relaxed);
        crate::large_world::camera_view_projection_ex_f64(
            view,
            eye,
            target,
            surface_size,
            self.large_world,
        )
    }

    /// Historical world-space `view_proj` remapped to this renderer's GPU
    /// convention. Infinite far cannot be recovered from a finite matrix;
    /// [`Self::gpu_view_projection`] rebuilds that from the camera.
    pub fn adapt_world_view_proj(&self, world_vp: glam::Mat4, eye: glam::Vec3) -> glam::Mat4 {
        self.adapt_world_view_proj_f64(world_vp, eye.as_dvec3())
    }

    /// [`Self::adapt_world_view_proj`] with an `f64` eye.
    pub fn adapt_world_view_proj_f64(&self, world_vp: glam::Mat4, eye: glam::DVec3) -> glam::Mat4 {
        self.camera_infinite_far
            .store(false, std::sync::atomic::Ordering::Relaxed);
        let mut vp = world_vp;
        if self.large_world.depth.is_reverse() {
            vp = crate::large_world::reverse_z_projection(vp);
        }
        if self.camera_relative() {
            vp = crate::large_world::camera_relative_view_proj(vp, eye);
        }
        vp
    }

    /// Upload the camera uniform: view-projection, its inverse (computed here)
    /// and eye position. Call once per frame before rendering.
    ///
    /// `view_proj` is the matrix the shaders will use (already reverse-Z
    /// and camera-relative when those modes are on). `camera_pos` is the
    /// world-space eye: camera-relative uploads store it on the CPU and
    /// write `(0, 0, 0)` to the GPU so shading stays near the origin.
    /// `camera_pos.w` is `1` for standard depth and `0` for reverse-Z.
    ///
    /// In the temporal anti-aliasing mode the projection carries a
    /// sub-pixel jitter (see [`set_anti_alias`](Self::set_anti_alias)): the
    /// frame renders with the jittered matrix and the temporal resolve
    /// reprojects through it. Every other mode uploads the matrix
    /// untouched, so the frame stays pixel-identical.
    pub fn set_camera(&self, queue: &wgpu::Queue, view_proj: &[[f32; 4]; 4], camera_pos: [f32; 3]) {
        self.set_camera_f64(
            queue,
            view_proj,
            [
                f64::from(camera_pos[0]),
                f64::from(camera_pos[1]),
                f64::from(camera_pos[2]),
            ],
        );
    }

    /// [`Self::set_camera`] with an `f64` world eye.
    pub fn set_camera_f64(
        &self,
        queue: &wgpu::Queue,
        view_proj: &[[f32; 4]; 4],
        camera_pos: [f64; 3],
    ) {
        let previous_eye = *read_lock(&self.camera_eye);
        *write_lock(&self.previous_camera_eye) = previous_eye;
        *write_lock(&self.camera_eye) = camera_pos;
        let base = glam::Mat4::from_cols_array_2d(view_proj);
        self.camera_infinite_far.store(
            uploaded_projection_has_infinite_far(base, self.large_world.depth.is_reverse()),
            std::sync::atomic::Ordering::Relaxed,
        );
        let jittered = self.aa_frame_camera(base);
        let frames = self.aa_state.camera_frames();
        let inv_view_proj = jittered.inverse().to_cols_array_2d();
        let previous_view_proj = if self.aa_state.mode().is_temporal() {
            frames.previous_view_proj
        } else {
            jittered
        };
        let gpu_eye = if self.large_world.origin == crate::large_world::WorldOrigin::CameraRelative
        {
            [0.0, 0.0, 0.0]
        } else {
            [
                camera_pos[0] as f32,
                camera_pos[1] as f32,
                camera_pos[2] as f32,
            ]
        };
        let uniform = CameraUniform {
            view_proj: jittered.to_cols_array_2d(),
            inv_view_proj,
            camera_pos: [
                gpu_eye[0],
                gpu_eye[1],
                gpu_eye[2],
                self.large_world.depth.camera_pos_w(),
            ],
            previous_view_proj: previous_view_proj.to_cols_array_2d(),
        };
        *write_lock(&self.camera_cpu) = uniform;
        queue.write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        self.rewind_cull_lists();
        self.rewind_triangle_cull();
    }

    /// World-space eye of the last [`set_camera`](Self::set_camera).
    pub(crate) fn world_camera_eye(&self) -> glam::DVec3 {
        glam::DVec3::from_array(*read_lock(&self.camera_eye))
    }

    /// The camera uniform of the last [`set_camera`](Self::set_camera) call.
    ///
    /// The froxel reference needs the same matrices the GPU reads, so a host
    /// can reproduce a frame on the CPU.
    // qual:api — public renderer query; the froxel GPU gate reads the camera the GPU uses.
    pub fn camera_uniform(&self) -> CameraUniform {
        *read_lock(&self.camera_cpu)
    }

    /// Eye of the preceding [`set_camera`](Self::set_camera).
    pub(crate) fn previous_world_camera_eye(&self) -> glam::DVec3 {
        glam::DVec3::from_array(*read_lock(&self.previous_camera_eye))
    }

    /// Whether the uploaded scene projection has an infinite far plane.
    pub(crate) fn camera_has_infinite_far(&self) -> bool {
        self.camera_infinite_far
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Whether uploads are rebuilt relative to the eye.
    pub(crate) fn camera_relative(&self) -> bool {
        self.large_world.origin == crate::large_world::WorldOrigin::CameraRelative
    }

    /// Model matrix uploaded for `model` under the current origin.
    pub(crate) fn uploaded_model(&self, model: glam::Mat4, previous_frame: bool) -> glam::Mat4 {
        if !self.camera_relative() {
            return model;
        }
        let eye = if previous_frame {
            self.previous_world_camera_eye()
        } else {
            self.world_camera_eye()
        };
        crate::large_world::camera_relative_model(model, eye)
    }

    /// World point uploaded under the current origin.
    pub(crate) fn uploaded_point(&self, point: glam::Vec3) -> glam::Vec3 {
        if self.camera_relative() {
            crate::large_world::camera_relative_point(point, self.world_camera_eye())
        } else {
            point
        }
    }

    /// View-projection uploaded for a shadow or light that expects the
    /// same origin as the instance models.
    pub(crate) fn uploaded_view_proj(&self, view_proj: glam::Mat4) -> glam::Mat4 {
        if self.camera_relative() {
            crate::large_world::camera_relative_view_proj(view_proj, self.world_camera_eye())
        } else {
            view_proj
        }
    }

    /// Opt into cascaded shadows for the next [`set_lights`](Self::set_lights)
    /// calls (#121): `near`/`far` are the camera view depths in meters and
    /// `forward` its world-space view direction. The first shadowed
    /// directional light then renders one snapped depth layer per cascade
    /// into the dedicated CSM pool instead of a single legacy layer.
    /// Call every frame the camera moves (like [`set_camera`](Self::set_camera));
    /// scenes that never call it keep the legacy path exactly. The frame
    /// submit does call it for a perspective camera.
    pub fn set_csm_camera(&self, near: f32, far: f32, forward: [f32; 3]) {
        *write_lock(&self.csm_camera) = Some(CsmCamera { near, far, forward });
    }

    /// Drop the CSM camera so the next [`set_lights`](Self::set_lights)
    /// takes the legacy single-layer path.
    pub fn clear_csm_camera(&self) {
        *write_lock(&self.csm_camera) = None;
    }

    /// Scene caster AABB (`min`, `max`) whose light-space depth every
    /// cascade must cover. Non-finite input is ignored. An inverted box
    /// is swapped into order.
    pub fn set_csm_casters(&self, min: [f32; 3], max: [f32; 3]) {
        if !min.iter().chain(max.iter()).all(|v| v.is_finite()) {
            return;
        }
        let lo = [min[0].min(max[0]), min[1].min(max[1]), min[2].min(max[2])];
        let hi = [min[0].max(max[0]), min[1].max(max[1]), min[2].max(max[2])];
        *write_lock(&self.csm_casters) = Some((lo, hi));
    }

    /// Drop the caster AABB stored by [`set_csm_casters`](Self::set_csm_casters).
    pub fn clear_csm_casters(&self) {
        *write_lock(&self.csm_casters) = None;
    }

    /// Caster AABB stored by the last [`set_csm_casters`](Self::set_csm_casters).
    #[cfg(test)]
    pub(crate) fn csm_casters_for_tests(&self) -> Option<([f32; 3], [f32; 3])> {
        *read_lock(&self.csm_casters)
    }

    /// Active cascade count published by the last [`set_lights`](Self::set_lights).
    /// `0` when CSM is off.
    pub fn csm_cascade_count(&self) -> u32 {
        self.csm_count.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Whether the cascaded shadows are on: without them the sun is
    /// unshadowed, so the froxels carry no shadow.
    pub(crate) fn csm_enabled(&self) -> bool {
        self.csm_count.load(std::sync::atomic::Ordering::Relaxed) > 0
    }

    /// Caster AABB for cascade depth: the explicit box when one was stored,
    /// otherwise the legacy shadow-fit cube.
    fn csm_caster_aabb(&self) -> Option<([f32; 3], [f32; 3])> {
        if let Some(aabb) = *read_lock(&self.csm_casters) {
            return Some(aabb);
        }
        let (center, half) = (*read_lock(&self.shadow_fit))?;
        Some((
            [center[0] - half, center[1] - half, center[2] - half],
            [center[0] + half, center[1] + half, center[2] + half],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_exposure::{
        DEFAULT_FRAME_DT_SECONDS, MAX_FRAME_DT_SECONDS, MIN_FRAME_DT_SECONDS,
    };

    #[test]
    fn msaa_sample_counts_normalize_to_one_or_four() {
        // The native MSAA count and the single-sample default/fallback.
        assert_eq!(MSAA_SAMPLE_COUNT, 4);
        assert_eq!(SINGLE_SAMPLE_COUNT, 1);
        // 4 passes through; everything else (including 0, 2, 8) falls back
        // to single-sample — `new` can never build a 2x/8x renderer.
        assert_eq!(normalize_sample_count(4), 4);
        for requested in [0, 1, 2, 3, 5, 8, 16, u32::MAX] {
            assert_eq!(
                normalize_sample_count(requested),
                1,
                "requested {requested} must fall back to 1x"
            );
        }
    }

    /// [`Renderer3D::set_frame_time`] is the host hook the frame-plan
    /// composite hands to the adapt pass: the measurement is clamped to the
    /// documented window and non-finite input is ignored instead of poisoning
    /// the stored step. [`Renderer3D::set_frame_time_if_auto`] stores it only
    /// while [`ExposureMode::Auto`](crate::auto_exposure::ExposureMode::Auto)
    /// is active, because the manual composite never runs the adapt pass.
    #[test]
    fn set_frame_time_honors_the_window_and_the_auto_gate() {
        let Some((device, queue)) = test_util::try_device() else {
            eprintln!("SKIPPED (set_frame_time clamp): no wgpu adapter");
            return;
        };
        let surface_config = wgpu::SurfaceConfiguration {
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
        let renderer = Renderer3D::new(&device, &surface_config, 1);
        drop(queue);

        // In-window values are stored verbatim (the plan path reads this
        // field on every composite).
        renderer.set_frame_time(1.0 / 30.0);
        assert_eq!(renderer.frame_dt_seconds(), 1.0 / 30.0);
        renderer.set_frame_time(DEFAULT_FRAME_DT_SECONDS);
        assert_eq!(renderer.frame_dt_seconds(), DEFAULT_FRAME_DT_SECONDS);
        // A stalled or bogus measurement never freezes or leaps the step.
        renderer.set_frame_time(0.0);
        assert_eq!(renderer.frame_dt_seconds(), MIN_FRAME_DT_SECONDS);
        renderer.set_frame_time(-1.0);
        assert_eq!(renderer.frame_dt_seconds(), MIN_FRAME_DT_SECONDS);
        renderer.set_frame_time(10.0);
        assert_eq!(renderer.frame_dt_seconds(), MAX_FRAME_DT_SECONDS);
        // Non-finite input keeps the stored value (`NaN` would make every
        // subsequent exposure `NaN`).
        renderer.set_frame_time(f32::NAN);
        assert_eq!(renderer.frame_dt_seconds(), MAX_FRAME_DT_SECONDS);
        renderer.set_frame_time(f32::INFINITY);
        assert_eq!(renderer.frame_dt_seconds(), MAX_FRAME_DT_SECONDS);

        // The host hook stores a measurement only in Auto mode: manual
        // exposure never runs the adapt pass and must not overwrite the value
        // the first Auto frame needs.
        use crate::auto_exposure::{AutoExposureSettings, ExposureMode};
        assert!(!renderer.set_frame_time_if_auto(1.0 / 30.0));
        assert_eq!(renderer.frame_dt_seconds(), MAX_FRAME_DT_SECONDS);
        renderer.set_exposure_mode(ExposureMode::Auto(AutoExposureSettings::default()));
        assert!(renderer.set_frame_time_if_auto(1.0 / 30.0));
        assert_eq!(renderer.frame_dt_seconds(), 1.0 / 30.0);
        // The hook keeps the set_frame_time contract: non-finite is ignored.
        assert!(renderer.set_frame_time_if_auto(f32::NAN));
        assert_eq!(renderer.frame_dt_seconds(), 1.0 / 30.0);
        renderer.set_exposure_mode(ExposureMode::Manual { multiplier: 1.0 });
        assert!(!renderer.set_frame_time_if_auto(1.0 / 60.0));
        assert_eq!(renderer.frame_dt_seconds(), 1.0 / 30.0);
    }

    /// [`Renderer3D::set_exposure`] stores finite multipliers and ignores
    /// non-finite ones, so a bad host value can never poison the light
    /// pre-exposure baked into the next [`set_lights`](Self::set_lights).
    #[test]
    fn set_exposure_ignores_non_finite_values() {
        let Some((device, queue)) = test_util::try_device() else {
            eprintln!("SKIPPED (set_exposure): no wgpu adapter");
            return;
        };
        let surface_config = wgpu::SurfaceConfiguration {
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
        let mut renderer = Renderer3D::new(&device, &surface_config, 1);
        drop(queue);

        renderer.set_exposure(2.0);
        assert_eq!(renderer.exposure(), 2.0);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            renderer.set_exposure(bad);
            assert_eq!(
                renderer.exposure(),
                2.0,
                "set_exposure({bad}) must be ignored"
            );
        }
        // Finite values still land.
        renderer.set_exposure(0.5);
        assert_eq!(renderer.exposure(), 0.5);
    }

    /// Finite far of the large-world classification fixture, metres.
    const LARGE_FINITE_FAR: f32 = 200_000.0;
    /// Near plane of the large-world classification fixture, metres.
    const CLASSIFY_NEAR: f32 = 0.1;
    /// Vertical field of view of the classification fixture, radians (`90°`).
    const CLASSIFY_FOV_Y: f32 = std::f32::consts::FRAC_PI_2;

    #[test]
    fn a_200km_finite_far_is_not_classified_as_infinite() {
        let view = glam::camera::rh::view::look_at_mat4(
            glam::Vec3::new(0.0, 0.0, 5.0),
            glam::Vec3::ZERO,
            glam::Vec3::Y,
        );
        let finite =
            crate::large_world::reverse_z_projection(glam::camera::rh::proj::directx::perspective(
                CLASSIFY_FOV_Y,
                1.0,
                CLASSIFY_NEAR,
                LARGE_FINITE_FAR,
            )) * view;
        let infinite =
            crate::large_world::perspective_infinite_reverse_z(CLASSIFY_FOV_Y, 1.0, CLASSIFY_NEAR)
                * view;
        assert!(
            !uploaded_projection_has_infinite_far(finite, true),
            "finite far {LARGE_FINITE_FAR} m must stay finite"
        );
        assert!(
            uploaded_projection_has_infinite_far(infinite, true),
            "infinite reverse-Z must classify as infinite"
        );
    }
}

#[cfg(test)]
#[path = "../msaa_edge_gpu.rs"]
mod msaa_edge_gpu;

#[cfg(test)]
#[path = "../indirect_draw_gpu.rs"]
mod indirect_draw_gpu;

#[cfg(test)]
#[path = "../indirect_lod_gpu.rs"]
mod indirect_lod_gpu;

#[cfg(test)]
#[path = "../meshlet_dag_gpu.rs"]
mod meshlet_dag_gpu;

#[cfg(test)]
#[path = "../meshlet_dag_posed_gpu.rs"]
mod meshlet_dag_posed_gpu;

#[cfg(test)]
#[path = "../meshlet_dag_animated_gpu.rs"]
mod meshlet_dag_animated_gpu;

#[cfg(test)]
#[path = "../meshlet_dag_entry_gpu.rs"]
mod meshlet_dag_entry_gpu;

#[cfg(test)]
#[path = "../mannequin_dag_gpu.rs"]
mod mannequin_dag_gpu;

#[cfg(test)]
#[path = "../mannequin_joint_gpu.rs"]
mod mannequin_joint_gpu;

#[cfg(test)]
#[path = "../mannequin_lod_gpu.rs"]
mod mannequin_lod_gpu;

#[cfg(test)]
#[path = "../mannequin_calibrate_gpu.rs"]
mod mannequin_calibrate_gpu;

#[cfg(test)]
#[path = "../mannequin_timer_gpu.rs"]
mod mannequin_timer_gpu;

#[cfg(test)]
#[path = "../meshlet_draw_gpu.rs"]
mod meshlet_draw_gpu;

#[cfg(test)]
#[path = "../meshlet_stream_gpu.rs"]
mod meshlet_stream_gpu;

#[cfg(test)]
#[path = "../motion_history_gpu.rs"]
mod motion_history_gpu;

/// `|w|` at or below which an unprojected far corner is treated as infinite.
const INFINITE_FAR_W: f32 = 1.0e-7;

/// Whether unprojecting the far NDC of `view_proj` lands at infinity.
///
/// Reverse-Z far is NDC `0`; standard-Z far is NDC `1`. Orthographic and
/// finite-far perspective matrices unproject to a finite point.
fn uploaded_projection_has_infinite_far(view_proj: Mat4, reverse_z: bool) -> bool {
    let inverse = view_proj.inverse();
    if !inverse.is_finite() {
        return false;
    }
    let far_z = if reverse_z { 0.0 } else { 1.0 };
    let clip = inverse * glam::Vec4::new(0.0, 0.0, far_z, 1.0);
    !clip.is_finite() || clip.w.abs() <= INFINITE_FAR_W
}
