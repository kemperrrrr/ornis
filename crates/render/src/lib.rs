//! Ornis render library: deferred [`renderer::Renderer3D`], the
//! frame-plan layer ([`transient_pool`]/[`system`]/[`frame_exec`]/[`frame_passes`]),
//! procedural meshes and the WGSL shader assembly. Scene description types
//! live in `ornis-assets`; this crate only projects them.
#![warn(missing_docs)]
// The wasm bundle (`ornis-wasm`) drives only a subset of this crate through
// `Renderer3D` (mesh, camera, extraction, AA wiring): the
// deferred-renderer, meshlet, occlusion and triangle-cull internals are
// native-only, so under wasm32 they are unreachable and would bury the wasm
// clippy gate in `dead_code`. Native clippy still reports real dead code;
// wasm-only items are rare enough to review by hand.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
/// Anti-aliasing: the mode selection, the temporal jitter and the CPU
/// reference of the resolve kernels (TAA, FXAA, SMAA).
pub mod antialias;
/// Screen-space ambient occlusion (classic SSAO plus GTAO).
pub mod ao;
/// GPU eye adaptation (auto-exposure) from a log-luminance histogram of
/// the lit HDR target: the histogram compute pass, the adapted exposure
/// the composite reads, and the manual/auto [`auto_exposure::ExposureMode`].
pub mod auto_exposure;
/// Client-side orbit camera and backend-neutral input consumer.
pub mod camera;
/// The LOD cut through a cluster DAG on the GPU (#385): per (instance,
/// cluster) the Nanite-style error test of `ornis_assets::cluster_dag`.
pub mod cluster_lod;
/// Color grading of the final HDR image (#164): tonemapper selection, 3D LUT,
/// white balance, lift/gamma/gain, contrast, saturation and vignette.
pub mod color_grading;
/// Final PBR/UI blend pass (legacy path).
pub mod composite;
/// Dynamic CPU bounding-volume hierarchy ([`cull_bvh::CullBvh`]) and shared
/// visibility queries for camera, shadow, and probe culling.
pub mod cull_bvh;
/// Immediate-mode debug geometry (#163): lines, AABBs, spheres and
/// frusta queued from any code and drained once per frame by the renderer.
pub mod debug_draw;
/// Projected decals: oriented boxes painted into the deferred g-buffer.
pub mod decal;
/// Distance and screen-size culling of the camera view (#233), off by
/// default.
pub mod detail_cull;
/// Shared ECS-to-render extraction and logical render-world frame host.
pub mod extraction;
/// Typed replacements for `bool`/`u32` frame-plan flags.
pub mod flags;
/// wgpu executor mapping plan slots to textures and running passes.
pub mod frame_exec;
/// Typed pass implementations wired into the frame plan.
pub mod frame_passes;
/// Shared golden-frame helpers of the in-crate 2D pixel gates.
#[cfg(test)]
mod golden_test;
/// GPU frustum culling with `draw_indexed_indirect` submits (CPU
/// reference compaction, indirect-args layout, compute-shader source,
/// [`gpu_culling::Culler`] buffer owner). The gbuffer pass exposes an
/// indirect entry point (`render_gbuffer_indirect`) selected per frame
/// by the opt-in flag (see `render_backend::RenderBackendConfig`);
/// shadows stay on the direct pre-pass (off-frame casters); without an
/// armed batch the frame draws through the direct `draw_indexed`
/// fallback.
pub mod gpu_culling;
/// GPU resources as ECS singletons for the unified scheduler (S7 design).
/// Native-only: stores wgpu `Device`/`Queue`/`Surface`/`CommandBuffer` as
/// `World` resources (`Send + Sync` bound), but wgpu's web backend types
/// are `!Send`/`!Sync` (Rc, JS callbacks). The wasm path renders through
/// `RenderWorld` extraction + `ornis-wasm`, not through this module.
#[cfg(not(target_arch = "wasm32"))]
pub mod gpu_resources;
/// Shared GPU-test context (cached instance/adapter, serialized device
/// creation) behind the headless test bootstraps and the integration-test /
/// bench harnesses: one `wgpu::Instance`/`wgpu::Adapter` per process and a
/// global lock around every `request_device`.
///
/// `#[doc(hidden)]`: public only so integration-test and bench binaries
/// (separate crate roots that never compile this library under `cfg(test)`)
/// reach it under the `test-util` feature; the package's own dev-dependency
/// on itself enables that feature for every test and bench build. Not a
/// stable API.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
pub mod gpu_test;
/// Split-sum image-based lighting (BRDF LUT, prefilter, irradiance).
pub mod ibl;
/// GPU IK → FK → joint palette compute pass (issue #381).
pub mod ik;
/// Reverse-Z, infinite far planes, and camera-relative matrices (#156).
pub mod large_world;
mod legacy_tangent;
/// Typed directional light spawned into a world light rig.
pub mod light;
/// Mesh LOD selection of the camera view (#126).
pub mod lod;
/// Device-local cache for extracted material images.
pub mod material_images;
/// GPU mesh representation and primitive generation.
pub mod mesh;
/// Upload of `ornis-mesh-editor` mesh data to the GPU.
pub mod mesh_upload;
/// Meshlet culling of the shared mesh batch (#235): per (instance,
/// meshlet) frustum and cone tests on the GPU, compacted into one indexed
/// draw.
pub mod meshlet_cull;
/// Morph targets ("blend shapes"): staging + GPU layout (morphs before skinning).
pub mod morph;
/// Deferred MSAA edge mask (covered samples only; clear normal is not +Z-shaded).
pub mod msaa_edge;
/// Tangent-space normals: MikkTSpace tangents, normal-map decode, occlusion.
pub mod normal_map;
pub mod particles;
/// Opt-in per-node GPU timestamps for the frame plan (#162).
pub mod pass_profiler;
/// Video recording of the final presented image (#493): GPU readback ring,
/// constant-rate pacing and the H.264/MP4 sink.
pub mod recording;
/// Backend-neutral rendering trait plus its factory.
pub mod render_backend;
/// Camera output textures and multi-camera draw order (render to texture).
pub mod render_targets;
/// The deferred [`renderer::Renderer3D`] and its passes.
pub mod renderer;
/// E1 (S5e) bridge: frame passes projected as ordinary core `Schedule`
/// systems (declaration twins; level parity pinned by `scheduler_parity`).
pub mod schedule_bridge;
/// WGSL shader assembly and Rust-side BRDF math kernels.
pub mod shaders;
/// Phase D GPU skinning: joint-palette layout, skinned vertex stage and
/// palette upload bytes (CPU-skinned extraction stays the fallback).
pub mod skinning;
/// Sky and environment maps: HDRI cubes, procedural sky, colour sampling (#157).
pub mod sky;
/// GPU compute bake of the sky cube and split-sum IBL (#157).
pub mod sky_gpu;
mod sky_gpu_io;
mod sky_gpu_read;
mod sky_gpu_upload;
mod sky_preetham;
/// 2D sprite rendering: atlas frames, layer-sorted batching, pixel-art
/// filtering and alpha/additive blending.
pub mod sprite2d;
/// Typed plan systems + single declaration registry (d3).
pub mod system;
/// Compressed-format selection and material mip-chain upload.
pub mod texture_upload;
/// glTF texture image upload (`LoadedImage` → `wgpu` texture + sampler).
pub mod textures;
/// 2D tile maps: layered grids over one tile set with partial updates and
/// streaming visible-window geometry.
pub mod tilemap;
/// Shared inset math of sprite-frame and tile UV rectangles.
mod uv_inset;
/// Shared CPU texture representations used by import and rendering.
pub use ornis_texture::{Ktx2Image, TextureEncoding, TextureImage};
/// Transient pool — the dynamic half of the dissolved frame-plan shell
/// (d2): declaration snapshots compile into shared layouts here.
pub mod transient_pool;

pub use antialias::{
    AaWiring, AntiAliasMode, EdgeFilterSettings, JitterSequence, MotionValidity, TaaSettings,
    halton, jittered_projection, neighbourhood_bounds, taa_resolve, ycocg_decode, ycocg_encode,
};
pub use ao::{
    AoMethod, AoSettings, AoWiring, ao_from_sum, apply_ao_to_ambient, bilateral_blur_center,
    bilateral_weight, gtao_clamp_horizon, gtao_falloff, gtao_sample, half_extent,
    linear_view_depth, ssao_sample,
};
pub use color_grading::{ColorGrading, Lut3d, LutError, Tonemapper, Vignette, WhiteBalance};
pub use recording::{
    CaptureGate, FramePacer, FrameRate, FrameSize, RecordingError, RecordingSettings,
    RecordingSummary, RgbaFrame, VideoSink,
};
#[cfg(not(target_family = "wasm"))]
pub use recording::{VideoRecorder, VideoRecorderSlot};
/// Whether GPU-gated tests and benches must fail instead of skipping on
/// adapter-less hosts: set when `ORNIS_REQUIRE_GPU` is non-empty and not
/// `"0"` (the CI GPU lane exports it, so a missing adapter surfaces as red
/// rather than a silent skip). Public so the criterion bench — a separate
/// crate root that never compiles under `cfg(test)` — shares this one
/// definition with the in-crate tests. `#[doc(hidden)]`: a cross-target
/// implementation detail, not a stable API.
///
/// The contract is [`ornis_gpu_abi::gpu_env`]'s; this wrapper keeps the
/// variable read local so the function stays available on wasm32, where the
/// GPU ABI crate is `no_std`.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
pub fn gpu_required() -> bool {
    ornis_gpu_abi::gpu_required_from(std::env::var("ORNIS_REQUIRE_GPU").ok().as_deref())
}
/// Headless adapter/device pair, or `None` on a host with no wgpu adapter.
/// It requests [`meshlet_cull::MESHLET_DRAW_FEATURES`] where the adapter
/// has them, as the runner and the shell do.
///
/// This is the single bootstrap every GPU-gated test and bench calls, so
/// they share one code path instead of three near-copies. The instance and
/// adapter are cached per process and device creation is serialized by a
/// global lock (see the `gpu_test` module); `WGPU_BACKEND` selects the
/// instance backends, falling back to all of them when it is unset, empty,
/// or names no known backend. When
/// [`gpu_required`] holds (`ORNIS_REQUIRE_GPU` — non-empty, not `"0"`; the
/// CI `test` shard sets `=1`) a missing adapter or device panics instead of
/// returning `None`, so it can never turn a GPU gate into a pass; unset or
/// explicit `"0"` keeps the skip, which is logged here — the shared
/// bootstrap reports every skip, so no caller can skip silently.
///
/// `#[doc(hidden)]`: public only so the criterion bench — a separate crate
/// root that never compiles under `cfg(test)` — reaches it, exactly like
/// [`gpu_required`]. Not a stable API.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
pub fn try_headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    headless_device(
        "try_headless_device",
        meshlet_cull::MESHLET_DRAW_FEATURES,
        false,
    )
}

/// Headless adapter/device pair requesting [`wgpu::Features::TIMESTAMP_QUERY`]
/// (and [`meshlet_cull::MESHLET_DRAW_FEATURES`], as [`try_headless_device`]),
/// or `None` on a host with no wgpu adapter.
///
/// The culling profile bench reads the pass-boundary timestamps of the
/// cull and indirect-draw passes through that feature; the request is
/// intersected with the adapter's features first, so a host without it
/// still gets a device and the bench marks its GPU stages unmeasured
/// instead of failing. Same skip contract as [`try_headless_device`]
/// (`ORNIS_REQUIRE_GPU` panics on a missing adapter or device).
///
/// Unlike [`try_headless_device`], this bootstrap raises
/// `max_storage_buffer_binding_size` to the adapter's own maximum: the
/// 1M-capacity culler binds a 208 MB storage range, past
/// `Limits::default()`. The test bootstrap keeps the production defaults
/// so GPU tests still catch a buffer outgrowing what examples and wasm
/// can bind; only the profile bench opts into the wider binding.
/// `#[doc(hidden)]`: public only so the criterion bench reaches it, like
/// [`gpu_required`] and [`try_headless_device`]. Not a stable API.
// qual:api — external consumer is the culling criterion bench (separate crate root), invisible to the in-crate call graph.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
pub fn try_profile_headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    headless_device(
        "try_profile_headless_device",
        wgpu::Features::TIMESTAMP_QUERY.union(meshlet_cull::MESHLET_DRAW_FEATURES),
        true,
    )
}

/// Single headless request behind [`try_headless_device`] and
/// [`try_profile_headless_device`]: `wanted` is intersected with what the
/// adapter offers, so the device request never asks for a feature the
/// host cannot give, `raise_storage_limit` widens only
/// `max_storage_buffer_binding_size` to the adapter maximum (see
/// [`try_profile_headless_device`]), and `label` names the calling
/// bootstrap in the skip and assert messages (one skip path, reported for
/// every caller).
///
/// The instance/adapter come from the shared `gpu_test` context and the
/// device from its cache, so parallel GPU tests never race the Vulkan
/// loader with concurrent `vkCreateDevice`/`vkDestroyDevice` (issue #143).
#[cfg(any(test, feature = "test-util"))]
fn headless_device(
    label: &str,
    wanted: wgpu::Features,
    raise_storage_limit: bool,
) -> Option<(wgpu::Device, wgpu::Queue)> {
    if let Err(error) = gpu_test::adapter() {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter: {error}"
        );
        eprintln!("SKIPPED ({label}): no wgpu adapter ({error}) — GPU gate skipped");
        return None;
    }
    match gpu_test::device(wanted, raise_storage_limit) {
        Ok(pair) => Some(pair),
        Err(error) => {
            assert!(
                !gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu device: {error}"
            );
            eprintln!("SKIPPED ({label}): no wgpu device ({error}) — GPU gate skipped");
            None
        }
    }
}

/// Copies `bytes` from `src` into a mapping buffer and reads them back
/// (`None` when the headless readback fails — the caller skips instead of
/// failing).
///
/// Shared by every GPU-gated test and bench that needs a buffer readback,
/// so they hold one copy instead of two near-identical ones. `#[doc(hidden)]`:
/// public only so the criterion bench — a separate crate root that never
/// compiles under `cfg(test)` — reaches it, exactly like [`gpu_required`]
/// and [`try_headless_device`]. Not a stable API.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
pub fn read_bytes_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    src: &wgpu::Buffer,
    bytes: u64,
) -> Option<Vec<u8>> {
    let floor = std::mem::size_of::<u32>() as u64;
    let span = bytes.max(floor);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gpu test readback"),
        size: span,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gpu test readback encoder"),
    });
    encoder.copy_buffer_to_buffer(src, 0, &readback, 0, bytes);
    queue.submit(std::iter::once(encoder.finish()));
    let slice = readback.slice(0..span);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return None;
    }
    let Ok(Ok(())) = rx.recv() else {
        return None;
    };
    let Ok(view) = slice.get_mapped_range() else {
        return None;
    };
    let out = view[..bytes as usize].to_vec();
    drop(view);
    readback.unmap();
    Some(out)
}
pub use camera::{
    CameraView, OrbitCamera, PointerDpr, camera_view_projection, install_orbit_camera,
    read_orbit_camera,
};
pub use composite::CompositePass as LegacyCompositePass;
pub use cull_bvh::{
    CsmFrame, CullAabb, CullBvh, CullBvhError, CullBvhShape, CullScratch, CullSyncMode,
    CullSyncStats, CullUpdateOutcome, LightShadowViews, PARALLEL_SCAN_CHUNK, SPHERE_LANES,
    ScanParts, ShadowRig, SphereLanes, VisibilityVolume, probe_views, shadow_views,
};
pub use debug_draw::{
    AABB_EDGES, BOX_CORNERS, DebugDepth, DebugDraw, DebugLifetime, DebugLine, DebugStyle,
    FRUSTUM_EDGES, SPHERE_CIRCLES, SPHERE_SEGMENTS, aabb_edges, frustum_corners,
    frustum_corners_ex, frustum_edges, install_debug_draw, sphere_edges,
};
pub use detail_cull::{DetailCulling, DetailView};
pub use extraction::{
    ExtractionStats, FrameUpload, MeshPose, RenderLights, RenderWorld, SkinInfluences,
    extract_render_data, extract_render_data_with_stats, max_mesh_params, unlit_material,
};
pub use flags::{
    Access as AccessKind, AnisotropyLevel, Bloom, CompositeTechnique, DepthOwnership, PassState,
    ResourceBacking, SamplerKind, ShadowCast,
};
pub use frame_exec::{FrameExecutor, FrameIds, PassViews, RenderFrame3D, Technique};
pub use frame_passes::{
    Ao, AoBlurPass, AoRaw, AoRawPass, FogDensity, FogPass, FogPlacement, FogSettings, FogState,
    FogWiring, LightingAoPass, apply_fog, fog_factor,
};
pub use gpu_culling::{
    CULL_COMPUTE_WGSL, CULL_PARAMS_BYTE_SIZE, CULL_WORKGROUP_SIZE, CullParams, Culler, CullerError,
    DrawIndexedIndirectArgs, FRUSTUM_PLANE_COUNT, INDIRECT_ARGS_WORD_BYTES,
    INDIRECT_ARGS_WORD_COUNT, INSTANCE_COUNT_WORD, compact_visible_indices,
    compact_visible_indices_with_bvh, compact_visible_indices_with_detail, cull_params,
    cull_params_with_detail, cull_workgroup_count, indirect_args_for_visible,
    reset_indirect_instance_count, sync_bvh_with_instances,
};
pub use ibl::{
    BrdfLut, CubeBuildError, CubeFace, EnvironmentCube, SplitSum, bake_brdf_lut,
    convolve_irradiance, convolve_specular, integrate_brdf,
};
pub use large_world::{
    DepthConvention, FarPlane, LargeWorldConfig, WorldOrigin, camera_relative_model,
    camera_relative_model_f64, camera_relative_point, camera_relative_view_proj,
    camera_view_projection_ex, camera_view_projection_ex_f64, linear_view_depth_reverse_z,
    pack_hiz_levels,
};
pub use light::{DirectionalLight, StudioLights};
pub use lod::{
    DEFAULT_LOD_HYSTERESIS, LOD_BOUNDARIES, LodSelection, LodView, MAX_LOD_LEVELS, ShadowLod,
};
pub use mesh::{
    LodLevel, Mesh, SkinnedVertex, Vertex, create_box, create_plane, create_sphere,
    create_sphere_lods, sphere_cluster_dag, sphere_lod_chain, sphere_lod_meshlets, sphere_soup,
};
pub use mesh_upload::{
    ConvertedSoup, SoupCache, SoupHash, UploadCache, UploadError, to_vertices, upload_mesh_data,
};
/// The meshlet LOD cut's scale for a view (#385): a host computing a
/// residency demand ([`DagView`]) derives its `pixels_per_unit` with it.
pub use meshlet_cull::{CLUSTER_LOD_THRESHOLD, meshlet_lod_scale};
pub use msaa_edge::{DeferredSample, SampleCoverage, shade_mask, shade_mask_for};
/// The cluster DAG's residency surface (#385): hosts driving a paged
/// pool (`Renderer3D::arm_sphere_paged_meshlet_culling`) track the
/// frame's demand with it.
pub use ornis_assets::cluster_dag::{ClusterDag, DagView, ResidencyTracker, demand};
pub use ornis_core::{OPENPBR_MATERIAL_SIZE, OPENPBR_MATERIAL_VEC4_COUNT, OpenPBRMaterial};
/// Unified explicit-ordering edge error (Phase A, audit §4.2); the same type
/// `ornis_core` re-exports for systems.
pub use ornis_schedule::OrderError;
pub use pass_profiler::{FrameGpuTimes, PassGpuTime};
pub use render_backend::{
    CULL_DEBUG_ENV, DEBUG_DRAW_ENV, DETAIL_CULLING_ENV, FRAME_CULLING_ENV, LOD_ENV,
    MESHLET_CULLING_ENV, MESHLET_POOL_ENV, NO_VSYNC_ENV, RenderBackend, RenderBackendConfig,
    RenderContext, create_render_backend, cull_debug_for, cull_debug_from_env, debug_draw_for,
    debug_draw_from_env, detail_culling_for, detail_culling_from_env, frame_culling_for,
    frame_culling_from_env, lod_selection_for, lod_selection_from_env, meshlet_culling_for,
    meshlet_culling_from_env, meshlet_pool_for, meshlet_pool_from_env, present_mode_for,
    surface_present_mode,
};
pub use renderer::{
    AoBlurInputs, AoRawInputs, BlendMode, CameraUniform, CompositeInputs, CompositePass,
    CullDisengaged, CustomGbufferDraw, EdgeInputs, FogInputs, ForwardPass, FrameCullStats,
    FrameCulling, GBufferTextures, GbufferTargets, InstanceData, LightingPass,
    MIN_CULLED_TRIANGLES, MSAA_SAMPLE_COUNT, MaterialIdx, MeshletDrawStatus, PerObjectGpu,
    Renderer3D, SINGLE_SAMPLE_COUNT, ShadingDebug, StagedCustomMesh, TaaInputs, TransparencyError,
    TransparencyOptions, TriangleCulling, ViewCullCounts, custom_draw_items, forward_blend_state,
    negotiate_sample_count, normalize_sample_count, sort_by_depth, upload_vertex_rows,
};
pub use sky::{
    DEFAULT_SKY_FACE, IBL_REBAKE_BUDGET_FRAMES, SUN_REBAKE_RADIANS, SkyCache, SkyEnvironment,
    SkyError, SkySceneDir, SkySource, cube_from_equirect, cube_from_procedural, hdri_from_bytes,
    procedural_radiance, resolve_hdri_path, source_from_desc, source_from_desc_in,
};
// The IES profile upload report and atlas capacity (see `set_ies_profiles`).
pub use renderer::{IesProfileStats, MAX_IES_PROFILES};
/// Test-util readbacks of the Hi-Z occlusion pass (#233) and its CPU
/// reference (#160).
#[cfg(feature = "test-util")]
#[doc(hidden)]
pub use renderer::{
    OcclusionCounts, OcclusionSnapshot, hiz_reference_occluded, hiz_reference_pyramid,
    hiz_reference_sphere_occluded,
};
/// Test-util readback of the triangle culling of custom meshes (#235) and
/// its CPU reference.
#[cfg(feature = "test-util")]
#[doc(hidden)]
pub use renderer::{TriangleCullSnapshot, triangle_cull_reference};
pub use schedule_bridge::{ProjectionError, try_project_schedule};
pub use skinning::{
    GBUFFER_SKINNED_RESOURCES, JointPalette, PALETTE_BYTE_SIZE, PaletteHandle, SkinBindError,
    SkinJoint, SkinnedDraw, joint_palette_bytes, palette_upload_bytes, skinned_entry_point,
    wgsl_vertex_source_skinned,
};
pub use system::{
    Access, AccessSet, ClearBlack, ClearTransparent, ClearValue, ClearWhite, Frame, FramePass,
    FrameResource, Read, Resolver, ResourceKind, SystemSet, SystemViews, Write, WriteClear,
};
pub use textures::{
    CpuImage, GpuTexture, MaterialTextureSet, TextureCache, TextureHandle, TextureRole,
    TextureUploadError,
};
pub use transient_pool::{
    Budget, BudgetExceeded, FrameLayout, PassId, PassLayout, PassName, PoolSlot, ResourceId,
    ResourceLayout, ResourceName, SizePolicy, TextureSpec, TransientPool, format_bytes_per_pixel,
};
