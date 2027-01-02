//! GPU resources as ECS singletons — unified-scheduler design (S6→S7).
//!
//! Goal: `Device`/`Queue`/`Surface`/`SurfaceConfiguration`/`Renderer3D`/`RenderFrame3D`
//! as `World` resources, so `RenderSubmit` (upload), `RenderPresent`
//! (acquire → record) and `RenderFlush` (ordered submit → present) become
//! ordinary `System`s in `Engine::schedule` instead of imperative
//! `GameContext::render_frame`.
//! Passes are already typed (`FramePass` with `Reads`/`Writes`),
//! their levels come from `bitset_level_plan` in `ornis-schedule` (one engine
//! shared with `Schedule`). This module pins the contract for how GPU
//! objects enter the world.
//!
//! # Contract
//! - `GpuDevice`/`GpuQueue` — thin wrappers over `wgpu` objects, `Send+Sync`.
//! - `GpuSurfaceState` — size + format + present mode, mutated on resize.
//! - `GpuSurface` — `wgpu::Surface` behind a `Mutex` (interior mutability as
//!   in `OrbitCamera`). Stored separately from `GpuSurfaceState` so
//!   `RenderSubmit` can read the size without locking the `Surface`.
//! - `GpuFrameState` — `Renderer3D` + `RenderFrame3D` behind a `Mutex`.
//!   Holds the `FrameExecutor` pool slots across frames.
//! - `GpuMesh` — `Mesh` + tessellation cache behind a `Mutex` (X2): a
//!   resource separate from `GpuFrameState`, so rebuilding from the lane
//!   never holds the renderer lock. Lock order: `GpuMesh` before
//!   `GpuFrameState`.
//! - `RenderSubmit` — a `System` reading the `TransformDesc`/`MeshDesc`/
//!   `MaterialDesc` lanes directly (`reads_lane`, X1/Extract-free, S5d canon)
//!   + `OrbitCamera` + `RenderLights` (X3: ambient/directional lights from
//!   the world, not hardcoded), writing `GpuFrameState` (through the
//!   `Mutex`); internally it runs `set_camera`/`upload_*`. The dependency
//!   on lane-writing systems is RaW over lanes; snapshots are gone (X4) —
//!   the `extract_render_data` canon reads lanes directly.
//! - `RenderMesh` — a `System` (X2) writing only `Mutex<GpuMesh>`:
//!   rebuilds the sphere when `max_mesh_params` from the lane (same canon
//!   as `extract_render_data`) differs from the cache.
//! - `RenderPresent` — a `System` reading `GpuSurface`/`GpuSurfaceState`/
//!   `GpuDevice`/`GpuQueue` + lanes (X4: instance count — direct
//!   `extract_render_data`) + `Mutex<GpuMesh>` (X2) and writing
//!   `GpuFrameState` (`&mut RenderFrame3D` for command recording) + both
//!   E2-handover resources. Runs `surface.get_current_texture → create_view →
//!   frame3d.render_to_buffers` (per-pass encoders → `FrameCommandBuffers`,
//!   acquired frame → `FramePresentTarget`). `Outdated`/`Lost` errors
//!   reconfigure the `Surface` in place; `Occluded`/`Timeout`/`Validation`
//!   skip the frame. `Suboptimal` counts as `Success`.
//! - `RenderFlush` — a `System` (E2) draining `FrameCommandBuffers` with one
//!   ordered submit (`FrameCommandBuffers::flush`) and presenting the
//!   acquired frame from `FramePresentTarget`. Ordering after `RenderPresent`
//!   is guaranteed by WaW over both handover resources (registered right
//!   after). After this `GameApp::render_frame` reduces to `GameWorld::frame`
//!   (`run_frame` in the schedule + an off-plan `frame_upload` whose result
//!   the native path discards — the systems read the lanes themselves).

use std::collections::HashMap;
use std::sync::Mutex;

use glam::Vec3;
use ornis_core::{ComponentChanges, Resources, SmartStore, System, SystemAccess};

use crate::ScreenFade;
use crate::antialias::MotionValidity;
use crate::color_grading::ColorGrading;
use crate::extraction::{
    ExtractionStats, FrameUpload, RenderLights, cull_and_cap_decals, extract_render_data,
    extract_render_data_cached, extract_textured_cached, images_have_textures, max_mesh_params,
};
use crate::frame_exec::{BufferRenderContext, RenderFrame3D};
use crate::mesh::Mesh;
use crate::particles::sprite_atlas::{ParticleSpriteBindings, build_particle_sprite_atlas};
use crate::render_targets::{CameraPass, CameraTextureBindings, CameraTextures, ordered};
use crate::renderer::{
    CullDisengaged, CustomGbufferDraw, FrameCulling, InstanceData, InstanceFrame, MaterialIdx,
    Renderer3D, StagedCustomMesh, TexturedGbufferDraw, custom_draw_items,
};
use crate::sky::SkySceneDir;
use ornis_animation::{JointPose, Skeleton, SkinnedMesh};
use ornis_assets::scene::{
    CameraDesc, CameraTextureDesc, MaterialDesc, MeshDesc, RenderTextureId, TransformDesc,
};

/// Wrapper over `wgpu::Device` as an ECS resource.
pub struct GpuDevice(pub wgpu::Device);

/// Wrapper over `wgpu::Queue` as an ECS resource.
pub struct GpuQueue(pub wgpu::Queue);

/// Surface state that changes on resize.
#[derive(Debug, Clone)]
pub struct GpuSurfaceState {
    /// Current surface size.
    pub size: (u32, u32),
    /// Surface format.
    pub format: wgpu::TextureFormat,
    /// Usage the surface was configured with: always a render target, plus
    /// `COPY_SRC` when the platform supports the video recorder's readback
    /// (#493, see [`crate::render_backend::surface_usage`]).
    pub usage: wgpu::TextureUsages,
}

/// GPU surface as an ECS resource.
///
/// Held behind a `Mutex` so `System::run(&Resources)` can call
/// `get_current_texture` and `configure` through interior mutability.
pub struct GpuSurface(pub Mutex<wgpu::Surface<'static>>);

/// Finished per-frame command buffers awaiting submit (stage 1 of the
/// encoder handover into `World`, no encoder doubling).
///
/// The live `wgpu::CommandEncoder` stays frame-local: `RenderPresent`
/// creates it every frame (`device.create_command_encoder`) because an
/// encoder is short-lived unfinished recording state, not a shared
/// singleton. Only the finished product crosses `World` —
/// `Vec<wgpu::CommandBuffer>` behind a `Mutex` (interior mutability,
/// as in `GpuSurface`/`GpuFrameState`).
/// Stage 2 (not here): `RenderPresent` pushes here instead of calling
/// `queue.submit` directly, and a separate system drains the buffers in
/// registration order — so no system owns an encoder outright.
pub use ornis_render_core::FrameCommandBuffers;

/// Acquired swapchain texture of the current frame, handed from the
/// acquiring system (`RenderPresent`) to the submitting one
/// (`RenderFlush`) — the present half of the E2 handover.
///
/// `Mutex<Option<…>>` interior mutability, as with the other GPU
/// resources: systems run against `&Resources`.
#[derive(Debug, Default)]
pub struct FramePresentTarget(pub Mutex<Option<wgpu::SurfaceTexture>>);

#[path = "gpu_resources_window_views.rs"]
mod window_views;

pub use window_views::WindowFrame;
use window_views::{
    WindowBatchRef, WindowViewInputs, draw_window_views_plain, draw_window_views_textured,
    frame_cameras, needs_multi_view, publish_window_frame,
};

/// Registers [`FrameCommandBuffers`] in the engine world (stage 1 handover).
///
/// Call once before the first `run_frame`; a repeat call replaces the
/// resource with an empty one (losing pending buffers only happens on a
/// wrong initialization order, never in steady state).
pub fn install_frame_buffers(engine: &mut ornis_core::Engine) {
    let _ = engine.world_mut().insert(FrameCommandBuffers::default());
}
/// Per-frame GPU state: renderer + frame plan, pooled across frames.
///
/// Stored as a `Mutex<GpuFrameState>` resource so `System::run(&Resources)`
/// can mutate it through interior mutability. The mesh is a separate
/// [`GpuMesh`] resource (X2): rebuilding from the lane never holds the
/// renderer lock.
pub struct GpuFrameState {
    /// Deferred renderer (pipelines + buffers).
    pub renderer: Renderer3D,
    /// Frame plan with the texture pool (`FrameExecutor` inside).
    pub frame3d: RenderFrame3D,
}

/// Per-frame GPU mesh as a separate resource (X2, Extract-free).
///
/// `params` is the tessellation `mesh` was built from; the rebuild
/// criterion is `max_mesh_params` from the `MeshDesc` lane (same canon as
/// `extract_render_data`). The `RenderMesh` system is the only writer of
/// this resource; readers (`RenderPresent`) order after it via RaW. Stored
/// as `Mutex<GpuMesh>` — interior mutability, as in `GpuFrameState`.
pub struct GpuMesh {
    /// Per-frame sphere mesh.
    pub mesh: Mesh,
    /// Tessellation of `mesh` — rebuild-criterion cache.
    pub params: (u32, u32),
}

/// Per-frame staged custom meshes as a separate resource (custom-geometry
/// half of X2, Extract-free).
///
/// `RenderSubmit` rebuilds this every frame from the `custom_meshes` lane
/// of [`extract_render_data`]
/// (see [`Renderer3D::stage_custom_meshes`](crate::renderer::Renderer3D::stage_custom_meshes)):
/// per-entity GPU meshes plus joint palettes, in dense lane order.
/// `RenderPresent` draws it after the shared sphere batch (custom instances
/// were uploaded contiguously above the sphere slots, so slots stay dense).
/// Stored as `Mutex<Vec<…>>` — interior mutability, as in `GpuFrameState`.
/// Rebuilt per frame (correctness fallback — see the caching note on
/// `stage_custom_meshes`); a repeat install replaces the resource (never
/// called in steady state).
#[derive(Default)]
pub struct GpuCustomMeshes(pub Mutex<Vec<StagedCustomMesh>>);

/// Native textured-frame state, installed only by an explicitly opting-in host.
///
/// The cache and its handles live together for the lifetime of the GPU device.
#[derive(Default)]
pub struct GpuTexturedMaterials(pub(crate) Mutex<TexturedMaterials>);

pub(crate) struct TexturedMaterials {
    pub(crate) cache: crate::material_images::MaterialImageCache,
    pub(crate) table: Vec<Option<crate::textures::MaterialTextureSet>>,
    /// Fingerprints of the material images last uploaded into `table`.
    image_keys: Vec<u64>,
    instance_count: u32,
    error: Option<String>,
    /// Last present failure already written to stderr.
    present_error: Option<String>,
    /// Counts from the last frame that was actually prepared.
    counts: TexturedDegradeCounts,
    /// Converted static meshes reused while the scene is unchanged.
    geometry: crate::extraction::TexturedGeometryCache,
    /// Camera output textures by name, bound into material slots.
    cameras: CameraTextures,
    /// Dynamic textures by name, bound into material slots like camera outputs.
    dynamics: crate::textures::NamedDynamicTextures,
    /// Texture-camera passes of the frame, in draw order.
    camera_passes: Vec<CameraPass>,
    /// Main window camera of the frame, restored after the texture passes.
    main_camera: Option<(glam::Mat4, Vec3)>,
    /// Per-object records of the frame (spheres first, customs above), kept
    /// to filter them per camera and to restore the batch after the passes.
    frame_instances: Vec<InstanceData>,
    frame_entities: Vec<ornis_core::Entity>,
    frame_motion: Vec<MotionValidity>,
    /// Layer index of every entity drawn this frame.
    entity_layers: HashMap<ornis_core::Entity, u8>,
    /// Placed fog volumes of the frame, evaluated per texture camera position.
    fog_volumes: Vec<ornis_assets::PlacedFogVolume>,
    /// Frame order of `fog_volumes` by `(priority, stable_id)`, sorted once per frame.
    fog_order: Vec<usize>,
    /// Scene lights of the frame for directional sun inscattering.
    fog_lights: Vec<ornis_assets::scene::LightDesc>,
}

impl Default for TexturedMaterials {
    fn default() -> Self {
        Self {
            cache: crate::material_images::MaterialImageCache::new(),
            table: Vec::new(),
            image_keys: Vec::new(),
            instance_count: 0,
            error: Some("waiting for the first textured frame upload".into()),
            present_error: None,
            counts: TexturedDegradeCounts::default(),
            geometry: crate::extraction::TexturedGeometryCache::default(),
            cameras: CameraTextures::new(),
            dynamics: crate::textures::NamedDynamicTextures::default(),
            camera_passes: Vec::new(),
            main_camera: None,
            frame_instances: Vec::new(),
            frame_entities: Vec::new(),
            frame_motion: Vec::new(),
            entity_layers: HashMap::new(),
            fog_volumes: Vec::new(),
            fog_order: Vec::new(),
            fog_lights: Vec::new(),
        }
    }
}

/// How the last prepared textured frame treated meshes it could not draw textured.
///
/// A host incompatibility skips preparation and leaves the previous counts
/// in place. [`GpuTexturedMaterials::last_error`] is set on that frame, so a
/// caller can tell a skipped frame from a frame that prepared with zeros.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TexturedDegradeCounts {
    /// Tangent views that fell back to the source mesh, by reason.
    pub fallbacks: crate::extraction::TexturedFallbackCounts,
    /// Last tangent-bake failure among [`Self::fallbacks`], if one happened.
    pub bake_error: Option<ornis_assets::mesh_views::TangentBakeError>,
    /// Procedural, skinned, or morph meshes drawn without material maps.
    pub drawn_without_maps: u32,
    /// GPU-skinned meshes left out of textured forward.
    pub omitted_gpu_skinned: u32,
}

impl GpuTexturedMaterials {
    /// Most recent frame preparation error, if any. An erroneous frame is not presented.
    pub fn last_error(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .error
            .clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, TexturedMaterials> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    // qual:api — public renderer API for game code; the dynamic-texture gates are its test
    /// Creates a dynamic texture named `name` in the material texture cache.
    ///
    /// A material samples it like a camera output texture: its
    /// `MaterialImages::render_targets` slot (base color or emissive) names
    /// `name`. The next frame resolves the name again, so the binding
    /// survives eviction and handle renumbering. Only color slots sample it,
    /// so create it with [`crate::textures::TextureRole::BaseColor`] or
    /// [`crate::textures::TextureRole::Emissive`].
    ///
    /// `filter` goes to the texture's own sampler. Material draws sample
    /// every material texture, dynamic ones included, with the renderer's
    /// shared material sampler (linear filtering, `Repeat` wrapping), so a
    /// fragment near one edge of the texture can blend in the opposite
    /// edge.
    ///
    /// # Errors
    ///
    /// [`crate::textures::DynamicTextureError::NameTaken`] when `name` is already registered,
    /// plus the errors of [`crate::textures::TextureCache::create_dynamic`].
    pub fn create_dynamic_texture(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        name: RenderTextureId,
        size: [u32; 2],
        role: crate::textures::TextureRole,
        filter: wgpu::FilterMode,
    ) -> Result<crate::textures::DynamicTexture, crate::textures::DynamicTextureError> {
        let state = &mut *self.lock();
        state.dynamics.ensure_free(&name)?;
        let texture = state
            .cache
            .textures_mut()
            .create_dynamic(device, queue, size, role, filter)?;
        state.dynamics.insert(name, texture);
        Ok(texture)
    }

    // qual:api — public renderer API for game code; the dynamic-texture gates are its test
    /// Uploads `image` into `origin` of the dynamic texture named `name`.
    ///
    /// The change is sampled by the next frame that draws the material.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::UnknownName`] when no texture has `name`, plus
    /// the errors of [`crate::textures::TextureCache::write_dynamic`].
    ///
    /// [`DynamicTextureError::UnknownName`]: crate::textures::DynamicTextureError::UnknownName
    pub fn write_dynamic_texture(
        &self,
        queue: &wgpu::Queue,
        name: &RenderTextureId,
        origin: [u32; 2],
        image: &crate::textures::CpuImage,
    ) -> Result<(), crate::textures::DynamicTextureError> {
        let state = &mut *self.lock();
        let texture = state.dynamics.get(name)?;
        state
            .cache
            .textures_mut()
            .write_dynamic(queue, texture, origin, image)
    }

    // qual:api — public renderer API for game code; the dynamic-texture gates are its test
    /// Uploads `image` over the whole dynamic texture named `name`.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::UnknownName`] when no texture has `name`, plus
    /// the errors of [`crate::textures::TextureCache::write_dynamic_all`].
    ///
    /// [`DynamicTextureError::UnknownName`]: crate::textures::DynamicTextureError::UnknownName
    pub fn write_dynamic_texture_all(
        &self,
        queue: &wgpu::Queue,
        name: &RenderTextureId,
        image: &crate::textures::CpuImage,
    ) -> Result<(), crate::textures::DynamicTextureError> {
        let state = &mut *self.lock();
        let texture = state.dynamics.get(name)?;
        state
            .cache
            .textures_mut()
            .write_dynamic_all(queue, texture, image)
    }

    // qual:api — public renderer API for game code; the dynamic-texture gates are its test
    /// Releases the dynamic texture named `name`.
    ///
    /// Materials that name it fall back to their CPU image or the neutral
    /// fallback from the next frame on.
    ///
    /// # Errors
    ///
    /// [`DynamicTextureError::UnknownName`] when no texture has `name`.
    ///
    /// [`DynamicTextureError::UnknownName`]: crate::textures::DynamicTextureError::UnknownName
    pub fn remove_dynamic_texture(
        &self,
        name: &RenderTextureId,
    ) -> Result<(), crate::textures::DynamicTextureError> {
        let state = &mut *self.lock();
        state.dynamics.remove(state.cache.textures_mut(), name)
    }

    /// Counts from the last textured frame that finished preparation.
    ///
    /// A skipped frame does not change this value.
    pub fn degrade_counts(&self) -> TexturedDegradeCounts {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).counts
    }
}

/// Installs persistent texture state for a host using a textured frame plan.
///
/// The host must create the matching textured plan and initialize its pipeline
/// before installing GPU resources. Deferred accepts `--aa off` and `msaa`
/// (1× or 4×, with the plan and the renderer sharing the sample count).
/// Forward accepts only `--aa off` and is opaque-only. TAA, FXAA and SMAA
/// are rejected. Indirect draws and parallel frame recording are rejected.
/// A textured procedural, skinned or morph mesh draws on the untextured path.
/// Forward has no GPU-skinning pipeline, so a GPU-skinned mesh is omitted
/// and the rest of the frame is presented. A stale or failed tangent view
/// draws that mesh from its source geometry and does not drop the frame.
/// Both textured plans sample emissive maps and scale the material's
/// emission color; zero emission luminance still produces no emission.
/// Both plans include static textured shadow casters. The deferred AO plan
/// multiplies material AO by SSAO/GTAO; textured forward does not support it.
/// The mixed deferred g-buffer clamps and quantizes base color, including
/// the plain draws rendered through that opt-in plan.
/// The material shaders sample base-color RGB but not its alpha channel;
/// glTF transparency and alpha masking are not supported by this host.
/// Material roles use one UV set and a shared renderer sampler; per-texture
/// glTF UV selections and sampler state are not preserved. The device-local
/// image cache retains uploaded content until the host is dropped.
/// The last frame error is exposed via [`GpuTexturedMaterials`].
pub fn install_textured_materials(engine: &mut ornis_core::Engine) {
    let _ = engine.world_mut().insert(GpuTexturedMaterials::default());
}

fn has_material_textures(
    upload: &crate::extraction::FrameUpload,
    index: crate::renderer::MaterialIdx,
) -> bool {
    upload
        .material_images
        .get(index.index())
        .and_then(Option::as_ref)
        .is_some_and(images_have_textures)
}

fn untexture_material(
    upload: &mut crate::extraction::FrameUpload,
    shared: &mut HashMap<MaterialIdx, MaterialIdx>,
    index: MaterialIdx,
) -> MaterialIdx {
    if let Some(&slot) = shared.get(&index) {
        return slot;
    }
    if !has_material_textures(upload, index) {
        return index;
    }
    let Some(material) = upload.materials.get(index.index()).copied() else {
        return index;
    };
    upload.materials.push(material);
    upload.material_images.push(None);
    // Keep the receiver layer: the untextured slot is a new table row, not a
    // new layer, and a decal mask must still see the object's layer.
    let slot = MaterialIdx::with_layer((upload.materials.len() - 1) as u32, index.layer());
    shared.insert(index, slot);
    slot
}

/// Draws unsupported textured entities without maps.
///
/// Meshes that share a material share one untextured slot. A GPU-skinned
/// mesh cannot use textured forward, so that entry is left out and the
/// other draws still run. Fallback reasons are filled in by the caller.
fn degrade_unsupported_textured(
    store: &SmartStore,
    upload: &mut crate::extraction::FrameUpload,
    forward: bool,
) -> TexturedDegradeCounts {
    let mut counts = TexturedDegradeCounts::default();
    let mut shared = HashMap::new();
    let textured_instances: Vec<usize> = upload
        .instances
        .iter()
        .enumerate()
        .filter(|(_, instance)| has_material_textures(upload, instance.material_index))
        .map(|(index, _)| index)
        .collect();
    for index in textured_instances {
        let next = untexture_material(upload, &mut shared, upload.instances[index].material_index);
        upload.instances[index].material_index = next;
        counts.drawn_without_maps += 1;
    }
    let skins = store.read_lane::<SkinnedMesh>();
    let entries = std::mem::take(&mut upload.custom_meshes);
    let mut kept = Vec::with_capacity(entries.len());
    for mut entry in entries {
        let skinned = skins
            .as_ref()
            .is_some_and(|lane| lane.get(entry.entity).is_some());
        if forward && skinned && entry.skinning.is_gpu() {
            counts.omitted_gpu_skinned += 1;
            continue;
        }
        let morph = !entry.morph_targets.is_empty();
        if has_material_textures(upload, entry.instance.material_index) && (skinned || morph) {
            entry.instance.material_index =
                untexture_material(upload, &mut shared, entry.instance.material_index);
            counts.drawn_without_maps += 1;
        }
        kept.push(entry);
    }
    upload.custom_meshes = kept;
    counts
}

fn textured_host_compatible(fs: &GpuFrameState) -> bool {
    let mode = fs.renderer.anti_alias_mode();
    matches!(mode, crate::AntiAliasMode::Off | crate::AntiAliasMode::Msaa)
        && fs.renderer.sample_count() == fs.frame3d.sample_count()
        && (fs.frame3d.technique() != crate::frame_exec::Technique::Forward
            || fs.renderer.sample_count() == crate::renderer::SINGLE_SAMPLE_COUNT)
}

fn refresh_uploaded_images(
    state: &mut TexturedMaterials,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    images: &[Option<ornis_assets::material_images::MaterialImages>],
    camera_textures: &[CameraTextureDesc],
) -> Result<(), String> {
    let TexturedMaterials {
        cache,
        cameras,
        dynamics,
        table: last_table,
        image_keys: last_keys,
        ..
    } = state;
    // Cameras gone from the scene release their textures; survivors age out
    // of the cache through the normal live-set cycle below.
    let before = cameras.len();
    cameras.retain(|id| camera_textures.iter().any(|desc| desc.id == *id));
    // A removed camera must reach `evict_unused` even when no material named
    // it (the key comparison below would not notice), or its cache entry
    // leaks.
    let removed_camera = cameras.len() != before;
    cache.textures_mut().begin_use();
    // Camera textures must exist (and be marked live) before the material
    // table resolves their handles, and after `begin_use` cleared the set.
    for desc in camera_textures {
        let _ = cameras.ensure(device, cache.textures_mut(), desc);
    }
    let mut bindings = cameras.bindings(cache.textures());
    dynamics.bind(cache.textures(), &mut bindings);
    let image_keys = material_image_keys(images, &bindings);
    if image_keys == *last_keys && !removed_camera {
        return Ok(());
    }
    // Eviction renumbers handles only when an image dropped out. The table
    // is resolved again from the keys that survived, which are cache hits.
    let mut table = cache
        .upload_table(device, queue, images, &bindings)
        .map_err(|error| format!("material image upload: {error}"))?;
    if cache.textures_mut().evict_unused() {
        let mut bindings = cameras.bindings(cache.textures());
        dynamics.bind(cache.textures(), &mut bindings);
        table = cache
            .upload_table(device, queue, images, &bindings)
            .map_err(|error| format!("material image upload: {error}"))?;
    }
    for (entry, images) in table.iter_mut().zip(images) {
        if !images.as_ref().is_some_and(images_have_textures) {
            *entry = None;
        }
    }
    *last_table = table;
    *last_keys = image_keys;
    Ok(())
}

fn material_image_keys(
    images: &[Option<ornis_assets::material_images::MaterialImages>],
    targets: &CameraTextureBindings,
) -> Vec<u64> {
    images
        .iter()
        .map(|entry| {
            entry
                .as_ref()
                .map(|images| material_image_key(images, targets))
                .unwrap_or(0)
        })
        .collect()
}

fn material_image_key(
    images: &ornis_assets::material_images::MaterialImages,
    targets: &CameraTextureBindings,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    images.normal_scale.to_bits().hash(&mut hasher);
    images.occlusion_strength.to_bits().hash(&mut hasher);
    images.normal_format.hash(&mut hasher);
    for image in [
        &images.base_color,
        &images.metallic_roughness,
        &images.emissive,
        &images.normal,
        &images.occlusion,
    ] {
        image
            .as_ref()
            .map(ornis_texture::TextureImage::content_id)
            .hash(&mut hasher);
    }
    // The camera link hashes by resolved handle, so a renumber or a resize
    // rebuilds the material table instead of leaving a stale binding.
    for role in [
        ornis_texture::TextureRole::BaseColor,
        ornis_texture::TextureRole::MetallicRoughness,
        ornis_texture::TextureRole::Emissive,
        ornis_texture::TextureRole::Normal,
        ornis_texture::TextureRole::Occlusion,
    ] {
        images
            .render_targets
            .get(role)
            .map(|id| (id.as_str(), targets.handle(id)))
            .hash(&mut hasher);
    }
    hasher.finish()
}

fn note_present_error(state: &mut TexturedMaterials, message: &str) -> bool {
    if state.present_error.as_deref() == Some(message) {
        return false;
    }
    eprintln!("ornis: textured frame skipped: {message}");
    state.present_error = Some(message.to_owned());
    true
}

fn note_textured_counts(
    state: &mut TexturedMaterials,
    new: TexturedDegradeCounts,
) -> Option<String> {
    let previous = state.counts;
    let changed = previous != new;
    state.counts = new;
    let rose = new.fallbacks.total() > previous.fallbacks.total()
        || new.drawn_without_maps > previous.drawn_without_maps
        || new.omitted_gpu_skinned > previous.omitted_gpu_skinned;
    if !changed || !rose {
        return None;
    }
    let bake = new
        .bake_error
        .map(|error| format!(" bake {error:?}"))
        .unwrap_or_default();
    Some(format!(
        "textured frame: stale {}, morph {}, bake {}, {} drawn without maps, {} GPU-skinned omitted{bake}",
        new.fallbacks.stale_view,
        new.fallbacks.morph_mismatch,
        new.fallbacks.bake_failed,
        new.drawn_without_maps,
        new.omitted_gpu_skinned
    ))
}

fn set_textured_error(state: &mut TexturedMaterials, error: Option<String>) {
    if state.error != error {
        if let Some(message) = &error {
            eprintln!("ornis: textured frame skipped: {message}");
        }
        state.error = error;
    }
}

fn mixed_draws<'a>(
    staged: &'a [StagedCustomMesh],
    base_slot: u32,
    state: &'a TexturedMaterials,
    visible: &dyn Fn(ornis_core::Entity) -> bool,
) -> (Vec<CustomGbufferDraw<'a>>, Vec<TexturedGbufferDraw<'a>>) {
    let mut customs = Vec::new();
    let mut textured = Vec::new();
    for (entry, draw) in staged.iter().zip(custom_draw_items(staged, base_slot)) {
        if !visible(entry.entity) {
            continue;
        }
        if let Some(Some(textures)) = state.table.get(entry.instance.material_index.index()) {
            textured.push(TexturedGbufferDraw {
                mesh: &entry.mesh,
                instance_offset: draw.instance_slot,
                instance_count: 1,
                textures,
                cache: state.cache.textures(),
            });
        } else {
            customs.push(draw);
        }
    }
    (customs, textured)
}

/// `Camera` lane entries as `(entity index, description)` in lane order.
fn camera_entries(store: &SmartStore) -> Vec<(u32, CameraDesc)> {
    store
        .read_lane::<CameraDesc>()
        .map(|lane| {
            lane.entities
                .iter()
                .zip(lane.iter())
                .enumerate()
                .map(|(index, (_, desc))| (index as u32, desc.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// Texture-target cameras of the scene, in draw order, plus their distinct
/// output textures in first-use order.
///
/// Window cameras produce no pass here: they draw the presented target
/// directly ([`window_cameras`], #490).
fn texture_cameras(cameras: &[(u32, CameraDesc)]) -> (Vec<CameraPass>, Vec<CameraTextureDesc>) {
    let passes = ordered(
        cameras
            .iter()
            .filter_map(|(index, desc)| CameraPass::from_desc(desc, *index))
            .collect(),
    );
    let mut textures: Vec<CameraTextureDesc> = Vec::new();
    for pass in &passes {
        match textures
            .iter()
            .find(|texture| texture.id == pass.texture.id)
        {
            Some(known)
                if known.width != pass.texture.width
                    || known.height != pass.texture.height
                    || known.format != pass.texture.format =>
            {
                warn_duplicate_camera_output(pass.id());
            }
            Some(_) => {}
            None => textures.push(pass.texture.clone()),
        }
    }
    (passes, textures)
}

/// Warns once that two cameras render into one output name with different
/// descriptors: the first in draw order defines the texture, the later one
/// writes into it at the first one's extent.
fn warn_duplicate_camera_output(id: &crate::render_targets::RenderTextureId) {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        eprintln!(
            "[ornis-render] several cameras share render texture `{id}` with different \
             descriptors; the first in draw order defines it"
        );
    });
}

/// Whether `entity` is on a layer `pass` draws.
fn camera_sees(pass: &CameraPass, state: &TexturedMaterials, entity: ornis_core::Entity) -> bool {
    let layer = state.entity_layers.get(&entity).copied().unwrap_or(0);
    pass.sees(layer)
}

/// Whether a material set binds `handle` in any role.
fn draws_texture(
    textures: &crate::textures::MaterialTextureSet,
    handle: crate::textures::TextureHandle,
) -> bool {
    [
        crate::textures::TextureRole::BaseColor,
        crate::textures::TextureRole::MetallicRoughness,
        crate::textures::TextureRole::Emissive,
        crate::textures::TextureRole::Normal,
        crate::textures::TextureRole::Occlusion,
    ]
    .iter()
    .any(|role| textures.binding(*role) == Some(handle))
}

/// Instance records of the frame visible to `pass` (the sphere prefix of the
/// per-object batch, filtered by the camera's layer mask).
fn camera_instances(pass: &CameraPass, state: &TexturedMaterials) -> Vec<InstanceData> {
    state
        .frame_instances
        .iter()
        .zip(&state.frame_entities)
        .take(state.instance_count as usize)
        .filter(|(_, entity)| camera_sees(pass, state, **entity))
        .map(|(instance, _)| *instance)
        .collect()
}

/// Draw lists of one camera pass: layer-filtered customs and textured draws,
/// without draws sampling the camera's own output (a feedback loop).
fn camera_draws<'a>(
    pass: &CameraPass,
    state: &'a TexturedMaterials,
    customs: &'a [StagedCustomMesh],
    output: crate::textures::TextureHandle,
) -> (Vec<CustomGbufferDraw<'a>>, Vec<TexturedGbufferDraw<'a>>) {
    let (customs, mut textured) = mixed_draws(customs, state.instance_count, state, &|entity| {
        camera_sees(pass, state, entity)
    });
    textured.retain(|draw| !draws_texture(draw.textures, output));
    (customs, textured)
}

/// Records one camera pass into its output texture and submits it.
///
/// The submit is per camera on purpose: the camera uniform is one shared
/// buffer, so the next camera's upload must not land before this pass runs.
// qual:allow(srp, max_parameters=8) reason: "the frame context, the staged batch and the camera one pass records"
#[allow(clippy::too_many_arguments)]
fn record_camera_pass(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    fs: &mut GpuFrameState,
    mesh: &Mesh,
    customs: &[StagedCustomMesh],
    state: &mut TexturedMaterials,
    buffers: &FrameCommandBuffers,
    pass: &CameraPass,
) {
    let Some(handle) = state.cameras.handle(state.cache.textures(), pass.id()) else {
        return;
    };
    let Some(output) = state.cache.textures().get(handle) else {
        return;
    };
    let instances = camera_instances(pass, state);
    let (camera_customs, camera_textured) = camera_draws(pass, state, customs, handle);
    let GpuFrameState { renderer, frame3d } = &mut *fs;
    let gpu_vp = renderer.adapt_world_view_proj(pass.view_proj, pass.eye);
    renderer.set_camera_f64(
        queue,
        &gpu_vp.to_cols_array_2d(),
        [
            f64::from(pass.eye.x),
            f64::from(pass.eye.y),
            f64::from(pass.eye.z),
        ],
    );
    apply_scene_fog_at(
        renderer,
        &state.fog_volumes,
        &state.fog_order,
        &state.fog_lights,
        pass.eye,
    );
    renderer.upload_instances(device, queue, &instances);
    renderer.set_output_format(Some(pass.gpu_format()));
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("camera render target"),
    });
    let result = frame3d.render_textured_camera(
        crate::render_backend::RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: &output.view,
        },
        renderer,
        mesh,
        instances.len() as u32,
        &camera_customs,
        &camera_textured,
    );
    renderer.set_output_format(None);
    match result {
        Ok(()) => {
            buffers
                .0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(encoder.finish());
            buffers.flush(queue);
        }
        Err(error) => eprintln!("ornis: camera pass skipped: {error}"),
    }
}

/// Renders every texture camera into its output texture before the window
/// frame, in [`CameraPass`] order.
///
/// Each pass re-uploads the instance batch filtered by the camera's layer
/// mask, sets its camera uniform, records the frame into the camera texture
/// and submits before the next pass (see [`record_camera_pass`]). The full
/// batch and the main camera are restored afterwards, leaving the window
/// frame unchanged.
// qual:allow(srp, max_parameters=7) reason: "the frame context and the staged batch the cameras record against"
fn render_camera_passes(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    fs: &mut GpuFrameState,
    mesh: &Mesh,
    customs: &[StagedCustomMesh],
    state: &mut TexturedMaterials,
    buffers: &FrameCommandBuffers,
) {
    if state.camera_passes.is_empty() {
        return;
    }
    let passes = std::mem::take(&mut state.camera_passes);
    // Camera-filtered batches carry no entity identities, so their upload
    // clears the per-entity motion history. Keep it aside and put it back
    // before the window batch is uploaded again.
    let history = {
        let GpuFrameState { renderer, .. } = &mut *fs;
        renderer.take_instance_history()
    };
    for pass in &passes {
        record_camera_pass(device, queue, fs, mesh, customs, state, buffers, pass);
    }
    state.camera_passes = passes;
    // Restore the window camera's batch, motion history and view for the
    // main frame.
    let GpuFrameState { renderer, .. } = &mut *fs;
    renderer.restore_instance_history(history);
    if let Some((view_proj, eye)) = state.main_camera {
        let gpu_vp = renderer.adapt_world_view_proj(view_proj, eye);
        renderer.set_camera_f64(
            queue,
            &gpu_vp.to_cols_array_2d(),
            [f64::from(eye.x), f64::from(eye.y), f64::from(eye.z)],
        );
        apply_scene_fog_at(
            renderer,
            &state.fog_volumes,
            &state.fog_order,
            &state.fog_lights,
            eye,
        );
    }
    renderer.upload_instances_with_motion_flags(
        device,
        queue,
        &state.frame_instances,
        &state.frame_motion,
        &state.frame_entities,
    );
}

/// Registers [`GpuMesh`] in the world plus its rebuild system (X2).
///
/// `RenderMesh` reads the lanes (`reads_lane`, S5d canon) and writes only
/// `Mutex<GpuMesh>`; `create_sphere` needs `GpuDevice` in the resources —
/// insert it before the first `run_frame` (`install_gpu_resources` does
/// that itself). A repeat call replaces the resource (never called in
/// steady state).
pub fn install_render_mesh(engine: &mut ornis_core::Engine, mesh: GpuMesh) {
    let _ = engine.world_mut().insert(Mutex::new(mesh));
    engine.schedule_mut().add_system(RenderMesh);
}

/// Registers the GPU resources in `engine`.
///
/// Call after creating `Device`/`Queue`/`Surface`/`Renderer3D`/
/// `RenderFrame3D`/`Mesh` in the shell initialize — before the first `run_frame`.
/// After that `RenderMesh`/`RenderSubmit`/`RenderPresent`/`RenderFlush`
/// in the `schedule` observe the same objects without copying.
///
/// No light rig is published here: worlds start dark. Ambient is
/// `GameWorld::set_ambient` and does
/// not add directional lights. Those arrive from a scene or from
/// `GameWorld::spawn`
/// ([`DirectionalLight`](crate::DirectionalLight),
/// [`StudioLights`](crate::StudioLights)).
/// Viewport lighting for lightless scenes is the editor's job (Blender-style
/// shading modes), not a silent engine default.
pub fn install_gpu_resources(
    engine: &mut ornis_core::Engine,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_state: GpuSurfaceState,
    frame_state: GpuFrameState,
    mesh: GpuMesh,
) {
    install_frame_buffers(engine);
    let _ = engine.world_mut().insert(GpuDevice(device));
    let _ = engine.world_mut().insert(GpuQueue(queue));
    let _ = engine.world_mut().insert(GpuSurface(Mutex::new(surface)));
    let _ = engine.world_mut().insert(surface_state);
    // Immediate-mode debug geometry (#163): one queue as an ECS resource,
    // shared with the renderer that drains it. Off unless `ORNIS_DEBUG_DRAW`
    // asks for it; hosts and systems enable it (and queue lines) through the
    // resource handle.
    let debug_draw = crate::debug_draw::install_debug_draw(engine.world_mut().resources_mut());
    debug_draw.set_enabled(crate::render_backend::debug_draw_from_env());
    frame_state.renderer.set_debug_draw(debug_draw);
    let _ = engine.world_mut().insert(Mutex::new(frame_state));
    let _ = engine
        .world_mut()
        .insert(Mutex::new(ParticleSpriteBindings::default()));
    let _ = engine.world_mut().insert(GpuCustomMeshes::default());
    let _ = engine.world_mut().insert(FramePresentTarget::default());
    let _ = engine.world_mut().insert(WindowFrame::default());
    let _ = engine.world_mut().insert(FogFrameCache::default());
    install_render_mesh(engine, mesh);
    engine.schedule_mut().add_system(RenderSubmit);
    engine.schedule_mut().add_system(RenderPresent);
    engine.schedule_mut().add_system(RenderFlush);
}

/// Mesh rebuild system (X2): tessellation comes from the lane, not a snapshot.
///
/// `max_mesh_params` is the same canon as `extract_render_data`
/// (full entities, floor (32, 24)). Writes only `Mutex<GpuMesh>`;
/// readers (`RenderPresent`) order after it via RaW, with no resources
/// shared with `RenderSubmit`. Lock order: `GpuMesh` before `GpuFrameState`
/// (otherwise — only here, one lock per system).
struct RenderMesh;

impl System for RenderMesh {
    fn name(&self) -> &'static str {
        "render_mesh"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<SmartStore>()
            .reads_lane::<TransformDesc>()
            .reads_lane::<ornis_core::GlobalTransform>()
            .reads_lane::<MeshDesc>()
            .reads_lane::<MaterialDesc>()
            .reads::<GpuDevice>()
            .writes::<Mutex<GpuMesh>>()
    }

    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(device) = resources.get::<GpuDevice>() else {
            return;
        };
        let Some(mesh_resource) = resources.get::<Mutex<GpuMesh>>() else {
            return;
        };
        let params = max_mesh_params(store);
        let mut mesh_state = mesh_resource
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if params != mesh_state.params {
            let chain = crate::mesh::sphere_lod_chain(params);
            mesh_state.mesh = crate::mesh::create_sphere_lods(&device.0, 1.0, &chain);
            mesh_state.params = params;
        }
    }
}

/// Perspective CSM camera `(near, far, forward)`, or `None` when the frame
/// stays on the legacy single-layer path.
fn csm_camera_args(view: &crate::camera::CameraView) -> Option<(f32, f32, [f32; 3])> {
    let forward = view.target - view.eye;
    let len2 = forward.length_squared();
    if !matches!(
        view.projection,
        ornis_assets::scene::CameraProjection::Perspective
    ) || len2 <= f32::EPSILON
    {
        return None;
    }
    let scale = 1.0 / len2.sqrt();
    Some((
        view.near.get(),
        view.far.get(),
        (forward * scale).to_array(),
    ))
}

/// Surfaces the frame culler's host-facing events (#337): each new reason
/// a selected mode left the shared batch unculled (once per reason, review
/// R9) and every audit rebuild.
fn report_frame_cull(renderer: &Renderer3D) {
    report_cull_disengaged(renderer.take_frame_cull_notice());
    report_cull_rebuild(renderer);
}

/// Warns once that texture cameras exist but the host has no textured
/// material state to render and bind their outputs.
fn warn_camera_targets_ignored() {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        eprintln!(
            "[ornis-render] texture cameras are present but this host does not \
             install textured materials; their output is not rendered"
        );
    });
}

/// Warns once that decals exist but the active plan does not draw them.
///
/// The component is extracted from every plan, but only textured deferred
/// lighting reads the g-buffer layers the decal pass writes.
fn warn_decals_ignored() {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        eprintln!(
            "[ornis-render] decals are present but the active plan does not draw them \
             (textured deferred only)"
        );
    });
}

/// Warns once that the decal cap dropped instances.
///
/// The cap keeps the highest priorities, so a decal on the boundary can pop
/// in and out as the camera moves; raising its priority keeps it.
fn warn_decals_capped() {
    static WARNED: std::sync::Once = std::sync::Once::new();
    WARNED.call_once(|| {
        eprintln!(
            "[ornis-render] decals over MAX_DECALS were dropped by priority; \
             a boundary decal can pop while the camera moves"
        );
    });
}

/// One stderr line for a new disengage reason (nothing for `None`, nor
/// for [`CullDisengaged::IndirectPath`]: with culling on by default it is
/// no warning). `IndirectPath` is noted only for a `BatchDraw::Indirect`
/// g-buffer draw, which `select_shared_batch` returns only while
/// `indirect_batch_ready()` holds; that draw consumes the culler's
/// compacted list, so it is culled on the GPU. A batch that is not armed
/// draws `BatchDraw::Direct` and takes the CPU camera list like any other
/// frame (#233 review F7).
fn report_cull_disengaged(reason: Option<CullDisengaged>) {
    let unculled = reason.filter(|&reason| reason != CullDisengaged::IndirectPath);
    if let Some(reason) = unculled {
        eprintln!("[ornis-render] frame culling: shared batch drawn unculled ({reason:?})");
    }
}

/// Surfaces a frame-culling desync (#337 F3): when the upload's periodic
/// audit found the tree stale and rebuilt it from the mirror, one stderr
/// line names the fallback count. Silent while culling is off and on every
/// healthy frame.
fn report_cull_rebuild(renderer: &Renderer3D) {
    if renderer.frame_culling() == FrameCulling::Off {
        return;
    }
    let stats = renderer.frame_cull_stats();
    let fallbacks = stats.sync.map_or(0, |sync| sync.stale_fallbacks);
    if fallbacks > 0 {
        eprintln!(
            "[ornis-render] frame culling: stale BVH rebuilt from the mirror \
             ({fallbacks} fallback(s) over {} slots)",
            stats.slots
        );
    }
}

/// Drop CSM so an orthographic or degenerate camera uses the legacy shadow.
fn clear_csm(renderer: &Renderer3D) {
    renderer.clear_csm_camera();
    renderer.clear_csm_casters();
}

/// Publish one caster AABB, or clear it when the frame has no finite spheres.
fn publish_csm_casters(renderer: &Renderer3D, bounds: Option<([f32; 3], [f32; 3])>) {
    match bounds {
        Some((min, max)) => renderer.set_csm_casters(min, max),
        None => renderer.clear_csm_casters(),
    }
}

/// Enable CSM for a perspective camera and publish the extracted caster
/// AABB. Orthographic cameras stay on the legacy single-layer path: cascade
/// corners are unprojected with the perspective depth formula.
fn submit_csm(
    renderer: &Renderer3D,
    view: &crate::camera::CameraView,
    upload: &crate::extraction::FrameUpload,
) {
    match csm_camera_args(view) {
        Some((near, far, dir)) => {
            renderer.set_csm_camera(near, far, dir);
            publish_csm_casters(renderer, caster_aabb(upload));
        }
        None => clear_csm(renderer),
    }
}

/// Conservative AABB of every extracted instance sphere.
fn caster_aabb(upload: &crate::extraction::FrameUpload) -> Option<([f32; 3], [f32; 3])> {
    let customs = upload.custom_meshes.iter().map(|entry| &entry.instance);
    fold_spheres(
        upload
            .instances
            .iter()
            .chain(customs)
            .map(crate::extraction::instance_sphere),
    )
}

/// Union of finite instance spheres. Non-finite centers and radii are skipped.
fn fold_spheres(spheres: impl Iterator<Item = (Vec3, f32)>) -> Option<([f32; 3], [f32; 3])> {
    let mut min = glam::Vec3::splat(f32::INFINITY);
    let mut max = glam::Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for (center, radius) in spheres {
        if !f32::is_finite(center.x)
            || !f32::is_finite(center.y)
            || !f32::is_finite(center.z)
            || !f32::is_finite(radius)
        {
            continue;
        }
        let extent = glam::Vec3::splat(radius);
        min = min.min(center - extent);
        max = max.max(center + extent);
        any = true;
    }
    any.then_some((min.to_array(), max.to_array()))
}

/// Frame submit system: reads lanes + camera + lights, writes GPU state.
///
/// S7 step 1: runs `set_camera`/`upload_*`. X1 (Extract-free): material and
/// instance data come from direct `TransformDesc`/`MeshDesc`/`MaterialDesc`
/// lane reads (S5d canon) through `extract_render_data`.
/// X2: mesh rebuild moved to `RenderMesh` (the `GpuMesh` resource).
/// X3: lights come from the `RenderLights` resource (scene loader), not
/// hardcoded. Custom geometry (`custom_meshes`, incl. skinned) is staged
/// into the `GpuCustomMeshes` resource
/// ([`Renderer3D::stage_custom_meshes`](crate::renderer::Renderer3D::stage_custom_meshes))
/// with its instances uploaded contiguously above the sphere slots.
/// `frame3d.render_to_buffers` lives in `RenderPresent` (S7 step 2).
/// Visible inside the crate so the indirect-selection test can drive
/// a real submit (sphere + custom lanes) instead of restaging by hand.
pub(crate) struct RenderSubmit;

/// Takes the textured geometry cache out of its state so extraction does
/// not hold the lock.
///
/// `RenderSubmit` stores it back before the record build; it is the only
/// caller and runs on one thread, so a second submit during extraction
/// would just see an empty cache.
fn take_geometry_cache(
    textured: Option<&GpuTexturedMaterials>,
) -> Option<crate::extraction::TexturedGeometryCache> {
    textured.map(|textured| {
        std::mem::take(
            &mut textured
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .geometry,
        )
    })
}

/// Extracts one frame, reusing converted geometry: the textured cache when
/// it exists, else the renderer's plain one.
fn extract_frame(
    store: &SmartStore,
    cache: Option<&mut crate::extraction::TexturedGeometryCache>,
    renderer: &Renderer3D,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    let Some(cache) = cache else {
        return extract_render_data_cached(store, &mut renderer.plain_geometry());
    };
    extract_textured_cached(store, cache)
}

/// Slot index of every per-object record, in upload order.
fn slot_indices(entities: &[ornis_core::Entity]) -> Vec<(ornis_core::Entity, u32)> {
    entities
        .iter()
        .enumerate()
        .map(|(index, entity)| (*entity, index as u32))
        .collect()
}

/// Marks the motion of attached objects invalid in `motion`.
///
/// Attached objects are patched on the GPU after the upload: without an
/// attach-history entry for their entity the previous model is not
/// recoverable, so the motion drops to invalid (the flag never rises here:
/// the palette/instance history of the record still gates it). The staging
/// decided the attach half from slot bookkeeping, no pose readback.
fn invalidate_attach_motion(
    attach_motion: &HashMap<ornis_core::Entity, MotionValidity>,
    entities: &[ornis_core::Entity],
    motion: &mut [MotionValidity],
) {
    for (entity, validity) in entities.iter().zip(motion.iter_mut()) {
        if attach_motion.get(entity) == Some(&MotionValidity::Invalid) {
            *validity = MotionValidity::Invalid;
        }
    }
}

/// Why the textured frame cannot run on this host, if it cannot.
fn textured_compatibility_error(fs: &GpuFrameState) -> Option<String> {
    if !textured_host_compatible(fs) {
        Some(
            "textured frames require matching 1x/4x plans and Off or MSAA, without TAA".to_string(),
        )
    } else if fs.renderer.indirect_draw() {
        Some("indirect drawing is not supported by the native textured host".to_string())
    } else if fs.frame3d.parallel_recording() {
        Some("parallel recording is not supported by the native textured host".to_string())
    } else if fs.frame3d.technique() == crate::frame_exec::Technique::Forward
        && fs.renderer.transparency().sorted_alpha()
    {
        Some("native textured forward supports opaque pipelines only".to_string())
    } else {
        None
    }
}

/// Base-colour view and sampler of the material the particle texture names.
///
/// Resolved through the frame's material table and texture cache (the decal
/// path), so the handles are live after this frame's eviction; the sampler is
/// the one uploaded with the image. An absent index, no textured state or an
/// unbound map leaves the sprite untextured (the renderer's white fallback).
fn resolve_particle_texture(
    index: Option<MaterialIdx>,
    textured: Option<&GpuTexturedMaterials>,
) -> (Option<wgpu::TextureView>, Option<wgpu::Sampler>) {
    let Some(index) = index else {
        return (None, None);
    };
    let Some(textured) = textured else {
        return (None, None);
    };
    let state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
    let set = state.table.get(index.index()).copied().flatten();
    let map = set
        .and_then(|set| set.binding(crate::textures::TextureRole::BaseColor))
        .and_then(|handle| state.cache.textures().get(handle));
    match map {
        Some(texture) => (Some(texture.view.clone()), Some(texture.sampler.clone())),
        None => (None, None),
    }
}

/// Hands the frame's particle emitters, grouped by effective forces, and its
/// analytic colliders to the renderer.
///
/// Forces: an explicit [`ParticleForces`](crate::particles::ParticleForces)
/// resource wins over every effect's, each effect's forces apply to its own
/// emitters, and the physics world's gravity fills the default for emitters
/// without an effect. Emitters with equal effective forces share one
/// simulation group, so a frame with a single force set keeps the same path.
/// Colliders are the bounded set the physics sync-out published (absent
/// without a physics domain), cloned out of its lock before the particle
/// state locks.
fn submit_particles(
    resources: &Resources,
    renderer: &crate::renderer::Renderer3D,
    emitters: &[crate::particles::EmitterInstance],
) {
    let explicit_forces = resources.get::<crate::particles::ParticleForces>().copied();
    let physics_gravity = resources
        .get::<ornis_core::Gravity>()
        .map(|gravity| gravity.get());
    let groups = group_particle_emitters(emitters, explicit_forces, physics_gravity);
    renderer.set_particle_groups(&groups);
    // Always publish: without the resource (or a physics domain) the empty set
    // clears the previous frame's colliders instead of keeping them stale.
    let colliders = resources
        .get::<Mutex<crate::particles::ParticleColliders>>()
        .map(|colliders| colliders.lock().unwrap_or_else(|e| e.into_inner()).clone())
        .unwrap_or_default();
    renderer.set_particle_colliders(&colliders);
}

/// Groups the frame's emitters by their effective force set.
///
/// An explicit [`ParticleForces`](crate::particles::ParticleForces) resource
/// overrides every effect's forces; otherwise each emitter uses its own
/// effect's forces, or the physics gravity default when it has none.
fn group_particle_emitters(
    emitters: &[crate::particles::EmitterInstance],
    explicit_forces: Option<crate::particles::ParticleForces>,
    physics_gravity: Option<Vec3>,
) -> Vec<(
    Vec<crate::particles::EmitterInstance>,
    crate::particles::ParticleForces,
)> {
    let mut groups: Vec<(
        Vec<crate::particles::EmitterInstance>,
        crate::particles::ParticleForces,
    )> = Vec::new();
    for emitter in emitters {
        let forces = crate::particles::ParticleForces::resolved(
            explicit_forces.or(emitter.forces),
            physics_gravity,
        )
        .sanitized();
        if let Some((group, _)) = groups.iter_mut().find(|(_, f)| *f == forces) {
            group.push(emitter.clone());
        } else {
            groups.push((vec![emitter.clone()], forces));
        }
    }
    groups
}

/// Installs the frame-level particle sprite (from the optional
/// [`ParticleTexture`](crate::particles::ParticleTexture) resource) and the
/// per-emitter sprite atlas with session-wide slot bindings.
fn submit_particle_textures(
    resources: &Resources,
    fs: &GpuFrameState,
    emitters: &[crate::particles::EmitterInstance],
    textured: Option<&GpuTexturedMaterials>,
) {
    let particle_texture = resources
        .get::<crate::particles::ParticleTexture>()
        .map(|texture| texture.0);
    let (sprite_view, sprite_sampler) = resolve_particle_texture(particle_texture, textured);
    fs.renderer
        .set_particle_texture(sprite_view, sprite_sampler);
    submit_particle_sprite_atlas(resources, fs, emitters, particle_texture, textured);
}

/// Installs the frame's particle sprite atlas with session-wide slot
/// bindings carried across frames via [`ParticleSpriteBindings`].
fn submit_particle_sprite_atlas(
    resources: &Resources,
    fs: &GpuFrameState,
    emitters: &[crate::particles::EmitterInstance],
    frame_texture: Option<MaterialIdx>,
    textured: Option<&GpuTexturedMaterials>,
) {
    let (Some(device), Some(queue)) = (resources.get::<GpuDevice>(), resources.get::<GpuQueue>())
    else {
        return;
    };
    let bindings_state = resources.get::<Mutex<ParticleSpriteBindings>>();
    let mut local_bindings = ParticleSpriteBindings::default();
    let mut guard;
    let bindings = match &bindings_state {
        Some(state) => {
            guard = state.lock().unwrap_or_else(|e| e.into_inner());
            &mut *guard
        }
        None => &mut local_bindings,
    };
    bindings.begin_frame(fs.renderer.frame_dt_seconds());
    let atlas = build_particle_sprite_atlas(
        &device.0,
        &queue.0,
        emitters,
        frame_texture,
        textured,
        bindings,
        resources.get::<FrameCommandBuffers>(),
    );
    fs.renderer.set_particle_sprite_atlas(atlas);
}

impl System for RenderSubmit {
    fn name(&self) -> &'static str {
        "render_submit"
    }

    fn access(&self) -> SystemAccess {
        let access = SystemAccess::new()
            .reads::<SmartStore>()
            .reads_lane::<TransformDesc>()
            .reads_lane::<ornis_core::GlobalTransform>()
            .reads_lane::<MeshDesc>()
            .reads_lane::<MaterialDesc>()
            .reads_lane::<ornis_core::Surface>()
            .reads_lane::<SkinnedMesh>()
            .reads_lane::<ornis_animation::MorphWeights>()
            .reads_lane::<ornis_animation::MorphTargets>()
            .reads_lane::<ornis_assets::scene::MeshAttributes>()
            .reads_lane::<ornis_assets::material_images::MaterialImages>()
            .reads_lane::<crate::decal::Decal>()
            .reads_lane::<ornis_assets::scene::CameraDesc>()
            .reads_lane::<ornis_assets::scene::SkyDesc>()
            .reads_lane::<ornis_assets::scene::FogDesc>()
            .reads_lane::<ornis_assets::scene::FogVolumeDesc>()
            .reads_lane::<ornis_core::SceneEntityId>()
            .reads_lane::<crate::extraction::RenderLayer>()
            .reads_lane::<crate::extraction::UseMeshAttributes>()
            .reads_lane::<crate::particles::ParticleEmitter>()
            .reads_lane::<crate::particles::ParticleEffect>()
            .reads_lane::<Skeleton>()
            .reads_lane::<JointPose>()
            .reads_lane::<ornis_animation::IkLocalPose>()
            .reads_lane::<ornis_core::Transform>()
            .reads_lane::<ornis_core::ChildOf>()
            .reads::<Mutex<crate::camera::OrbitCamera>>()
            .reads::<RenderLights>()
            .reads::<ColorGrading>()
            .reads::<ScreenFade>()
            .reads::<crate::particles::ParticleForces>()
            .reads::<ornis_core::Gravity>()
            .reads::<crate::particles::ParticleTexture>()
            .reads::<Mutex<crate::particles::ParticleColliders>>()
            .reads::<SkySceneDir>()
            .writes::<Mutex<GpuFrameState>>()
            .writes::<Mutex<ParticleSpriteBindings>>()
            .writes::<FrameCommandBuffers>()
            .writes::<GpuCustomMeshes>()
            .writes::<GpuTexturedMaterials>()
            .writes::<WindowFrame>()
            .reads::<GpuDevice>()
            .reads::<GpuQueue>()
            .reads::<GpuSurfaceState>();
        // The extraction attaches the device pose of a GPU ragdoll chain to
        // its IK entry. Native-only: wgpu handles are `!Send` on wasm, so the
        // lane cannot be declared there (and is never read there either).
        #[cfg(not(target_arch = "wasm32"))]
        let access = access.reads_lane::<crate::ik::RagdollPoseSource>();
        access
    }

    // qual:allow(complexity, max_cognitive=22) reason: "one submit chooses the textured plan or the legacy plan and skips a bad frame"
    // qual:allow(complexity, max_function_lines=244) reason: "the submit orchestrates extract, textured table, uploads and staging in frame order; splitting would hide that order"
    fn run(&self, resources: &Resources) {
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(orbit) = resources
            .get::<Mutex<crate::camera::OrbitCamera>>()
            .map(|m| m.lock().unwrap_or_else(|e| e.into_inner()).clone())
        else {
            return;
        };
        let Some(lights) = resources.get::<RenderLights>() else {
            return;
        };
        let Some(device) = resources.get::<GpuDevice>() else {
            return;
        };
        let Some(queue) = resources.get::<GpuQueue>() else {
            return;
        };
        let Some(surface_state) = resources.get::<GpuSurfaceState>() else {
            return;
        };
        let Some(frame_state) = resources.get::<Mutex<GpuFrameState>>() else {
            return;
        };
        let Some(custom_meshes) = resources.get::<GpuCustomMeshes>() else {
            return;
        };
        let mut fs = frame_state.lock().unwrap_or_else(|e| e.into_inner());

        // Cameras of the frame: texture cameras render first into their
        // textures, window cameras draw the presented target afterwards
        // (#490). The frame view-projection is needed before the upload:
        // decals are culled and capped against it, so an off-screen decal
        // cannot evict a visible one.
        let cameras = frame_cameras(store, &orbit, surface_state.size);
        let view = cameras.orbit;
        let (view_proj, cam_pos) = cameras.main;

        // X1/X4: direct lane read through the shared canon — no snapshot.
        // The change feed rides along: the record build rebuilds only the
        // entities the ECS touched (static frames rebuild nothing).
        let textured = resources.get::<GpuTexturedMaterials>();
        let mut geometry_cache = take_geometry_cache(textured);
        let (mut extracted, mut changes, stats) =
            extract_frame(store, geometry_cache.as_mut(), &fs.renderer);
        // Decals are not part of the per-object records: the decal pass reads
        // them from the renderer after this submit. Only the textured
        // deferred plan draws them; anywhere else the component is ignored,
        // which deserves one warning instead of silent work every frame.
        let mut decals = std::mem::take(&mut extracted.decals);
        let draw_decals = fs.frame3d.draws_decals();
        if draw_decals {
            let stats = cull_and_cap_decals(&mut decals, &view_proj);
            if stats.capped > 0 {
                warn_decals_capped();
            }
        } else if !decals.is_empty() {
            warn_decals_ignored();
        }
        let mut degrade_line = None;
        let mut skip_textured_frame = false;
        if let Some(textured) = textured {
            let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(cache) = geometry_cache.take() {
                state.geometry = cache;
            }
            // Failed frames drain the change feed without updating GPU records.
            // Rebuild all records on recovery, including intervening pose edits.
            changes.exhaustive |= state.error.is_some();
            let compatibility_error = textured_compatibility_error(&fs);
            if compatibility_error.is_none() {
                let mut counts = degrade_unsupported_textured(
                    store,
                    &mut extracted,
                    fs.frame3d.technique() == crate::frame_exec::Technique::Forward,
                );
                counts.fallbacks = stats.fallback_reasons;
                counts.bake_error = stats.bake_error;
                degrade_line = note_textured_counts(&mut state, counts);
            }
            if let Some(error) = compatibility_error {
                set_textured_error(&mut state, Some(error));
                skip_textured_frame = true;
            } else if let Err(error) = refresh_uploaded_images(
                &mut state,
                &device.0,
                &queue.0,
                &extracted.material_images,
                &cameras.textures,
            ) {
                set_textured_error(&mut state, Some(error));
                skip_textured_frame = true;
            } else {
                state.instance_count = extracted.instances.len() as u32;
                set_textured_error(&mut state, None);
            }
            // Decal material handles resolve through the table rebuilt above
            // (after this frame's eviction), so this runs after the refresh.
            if draw_decals && !skip_textured_frame {
                fs.renderer
                    .set_decals_textured(&decals, &state.table, state.cache.textures());
            }
        }
        // No textured material state: draw the decals with the neutral
        // fallbacks.
        if draw_decals && textured.is_none() {
            fs.renderer.set_decals(&decals);
        }
        if let Some(line) = degrade_line {
            eprintln!("ornis: {line}");
        }
        if skip_textured_frame {
            return;
        }
        // S7: the camera math lives in `camera_view_projection` — `run`
        // stays pure orchestration (IOSP). `view`/`view_proj` were computed
        // before extraction (decal culling). GPU uploads use the renderer's
        // large-world convention (reverse-Z, infinite far, camera-relative).
        let size = cameras
            .window
            .iter()
            .find(|pass| pass.primary)
            .map_or(surface_state.size, |pass| pass.size(surface_state.size));
        let (gpu_view_proj, _) = fs.renderer.gpu_view_projection(&view, size);
        fs.renderer.set_camera_f64(
            &queue.0,
            &gpu_view_proj.to_cols_array_2d(),
            [
                f64::from(cam_pos.x),
                f64::from(cam_pos.y),
                f64::from(cam_pos.z),
            ],
        );
        submit_particle_textures(resources, &fs, &extracted.emitters, textured);
        // Particle emitters extracted this frame advance their spawn
        // accounting once per submit; the forces and the bounded physics
        // collider set are optional resources (see [`submit_particles`]).
        submit_particles(resources, &fs.renderer, &extracted.emitters);
        submit_csm(&fs.renderer, &view, &extracted);
        // Typed `Color` / `Lux` stay on the resource. Raw floats exist only
        // in this upload: linear RGB here, renderer exposure inside
        // `set_lights` (the resource multipliers default to the no-op).
        fs.renderer.set_lights(
            &queue.0,
            lights.ambient.to_linear_rgb().as_array(),
            &lights.set_lights_args(),
        );
        // Optional color-grade resource (#164): absent keeps the default
        // disabled settings, so the composite stays on the master path.
        if let Some(grading) = resources.get::<ColorGrading>() {
            fs.renderer.set_color_grading(grading.clone());
        }
        let next_fade = resources
            .get::<ScreenFade>()
            .copied()
            .unwrap_or(ScreenFade::OFF);
        if next_fade.is_active() || fs.renderer.is_screen_fade_active() {
            fs.renderer.set_screen_fade(next_fade);
        }
        // Explicit weight overwrites only `ibl_weight`. `None` leaves the
        // automatic 0/1 that `set_image_based_light` stored. The cube
        // textures and `ibl_max_mip` stay.
        if let Some(weight) = lights.environment_weight {
            fs.renderer
                .set_explicit_environment_weight(&queue.0, weight.get());
        }
        apply_scene_sky(&mut fs.renderer, &device.0, &queue.0, resources);
        let fog_cache = resources.get::<FogFrameCache>();
        let mut fog_scratch =
            fog_cache.map(|cache| cache.0.lock().unwrap_or_else(|e| e.into_inner()));
        let mut fog_local = FogFrameScratch::default();
        let fog = fog_scratch.as_deref_mut().unwrap_or(&mut fog_local);
        collect_fog_volumes_into(store, fog);
        apply_scene_fog_at(
            &fs.renderer,
            &fog.volumes,
            &fog.order,
            &lights.lights,
            cam_pos,
        );
        fs.renderer
            .upload_materials(&device.0, &queue.0, &extracted.materials);
        // Custom geometry (loaded `.glb` / sculpted soups, incl. skinned):
        // stage per-entity meshes + palettes, then upload sphere and custom
        // instances contiguously — spheres occupy `0..n`, customs follow in
        // dense lane order, so `RenderPresent` draws slot ranges.
        // Sphere instances occupy `0..instances.len()`; the GPU-IK node
        // stage resolves attached objects' slots against that prefix plus
        // the staged customs.
        let known_slots = slot_indices(&extracted.instance_entities);
        let custom_base = extracted.instances.len() as u32;
        let mut staged = fs.renderer.stage_custom_meshes_at(
            &device.0,
            &queue.0,
            &extracted.custom_meshes,
            &known_slots,
            custom_base,
        );
        // Entries that may cull through the meshlets (#385) capture
        // their candidates now; the prepare stages them.
        fs.renderer
            .stage_entry_candidates(&extracted.custom_meshes, &staged);
        // Mesh LOD of the static customs (#126): one color level per entry.
        fs.renderer.select_custom_lods(&view_proj, &mut staged);
        let mut instances = Vec::with_capacity(extracted.instances.len() + staged.len());
        instances.extend_from_slice(&extracted.instances);
        instances.extend(staged.iter().map(|entry| entry.instance));
        let mut motion_valid = vec![MotionValidity::Valid; extracted.instances.len()];
        motion_valid.extend(staged.iter().map(|entry| entry.motion_valid));
        let mut instance_entities = extracted.instance_entities;
        instance_entities.extend(staged.iter().map(|entry| entry.entity));
        let attach_motion = fs.renderer.attach_motion();
        invalidate_attach_motion(&attach_motion, &instance_entities, &mut motion_valid);
        // Convert once: the merged records feed the per-object buffer, and
        // the indirect culler reads their sphere prefix in place from there
        // (#127; custom meshes follow it and never indirect).
        fs.renderer.upload_instances_with_changes(
            &device.0,
            &queue.0,
            InstanceFrame::new(&instances, &motion_valid, &instance_entities),
            &changes,
        );
        fs.renderer
            .stage_batch_inputs(gpu_view_proj, extracted.instances.len());
        report_frame_cull(&fs.renderer);
        *custom_meshes
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = staged;
        // The present system re-renders the texture cameras from this batch
        // and restores it afterwards; a frame without texture cameras keeps
        // the batch untouched and takes no extra path.
        publish_window_frame(
            resources.get::<WindowFrame>(),
            &cameras.window,
            WindowBatchRef {
                instances: &instances,
                entities: &instance_entities,
                motion: &motion_valid,
                sphere_count: custom_base,
            },
            store,
        );
        publish_camera_frame(
            textured,
            cameras.texture,
            (view_proj, cam_pos),
            store,
            instances,
            instance_entities,
            motion_valid,
        );
        publish_fog_context(
            textured,
            resources.get::<WindowFrame>(),
            fog,
            &lights.lights,
        );
    }
}

/// Publishes the frame's texture-camera passes and the batch they filter to
/// the present system.
///
/// Called after staging so the stored records are the final per-object batch.
/// Without texture cameras only the pass list is cleared: the batch fields
/// keep their last value and no frame data is copied.
// qual:allow(srp, max_parameters=7) reason: "the textured state, the ordered cameras and the frame batch they filter"
fn publish_camera_frame(
    textured: Option<&GpuTexturedMaterials>,
    camera_passes: Vec<CameraPass>,
    main_camera: (glam::Mat4, Vec3),
    store: &SmartStore,
    instances: Vec<InstanceData>,
    entities: Vec<ornis_core::Entity>,
    motion: Vec<MotionValidity>,
) {
    let Some(textured) = textured else {
        if !camera_passes.is_empty() {
            warn_camera_targets_ignored();
        }
        return;
    };
    let has_cameras = !camera_passes.is_empty();
    let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
    state.camera_passes = camera_passes;
    if !has_cameras {
        state.main_camera = None;
        return;
    }
    state.main_camera = Some(main_camera);
    state.entity_layers.clear();
    if let Some(layers) = store.read_lane::<crate::extraction::RenderLayer>() {
        for entity in &entities {
            state.entity_layers.insert(
                *entity,
                layers.get(*entity).map_or(0, |layer| layer.index()),
            );
        }
    }
    state.frame_instances = instances;
    state.frame_entities = entities;
    state.frame_motion = motion;
}

/// Frame present system: acquire → record (E2: encoder as a frame resource).
///
/// S7 step 2: moves the `Surface` acquire from `GameApp::render_frame`
/// into `Engine::schedule`. E2 (S5e): recording goes through per-pass
/// encoders into `FrameCommandBuffers` (`RenderFrame3D::render_to_buffers`);
/// the acquired frame travels in `FramePresentTarget`; a separate
/// `RenderFlush` system performs submit + present (registered right after —
/// WaW over both handover resources). X2: the mesh is read from the
/// `GpuMesh` resource (RaW after `RenderMesh`). Custom geometry staged by
/// `RenderSubmit` is read from `GpuCustomMeshes` (RaW after `RenderSubmit`)
/// and drawn after the sphere batch through the `*_with_custom` passes.
/// X4: instance count is a
/// direct lane read (`extract_render_data`), not a snapshot. The dependency
/// on `RenderSubmit` derives as WaW over `Mutex<GpuFrameState>`; ordering
/// comes from registering after `RenderSubmit`.
struct RenderPresent;

impl System for RenderPresent {
    fn name(&self) -> &'static str {
        "render_present"
    }

    fn access(&self) -> SystemAccess {
        let access = SystemAccess::new()
            .reads::<GpuDevice>()
            .reads::<GpuQueue>()
            .reads::<GpuSurface>()
            .reads::<GpuSurfaceState>()
            .reads::<SmartStore>()
            .reads_lane::<TransformDesc>()
            .reads_lane::<ornis_core::GlobalTransform>()
            .reads_lane::<MeshDesc>()
            .reads_lane::<MaterialDesc>()
            .reads_lane::<ornis_core::Surface>()
            .reads_lane::<SkinnedMesh>()
            .reads_lane::<ornis_animation::MorphWeights>()
            .reads_lane::<ornis_animation::MorphTargets>()
            .reads_lane::<ornis_assets::scene::MeshAttributes>()
            .reads_lane::<ornis_assets::material_images::MaterialImages>()
            // The shared extraction canon reads these too (same lanes as
            // RenderSubmit): decals, camera layer masks, IK poses and the
            // hierarchy fields.
            .reads_lane::<crate::decal::Decal>()
            .reads_lane::<crate::extraction::RenderLayer>()
            .reads_lane::<ornis_animation::IkLocalPose>()
            .reads_lane::<ornis_core::ChildOf>()
            .reads_lane::<ornis_core::Transform>()
            .reads_lane::<crate::extraction::UseMeshAttributes>()
            .reads_lane::<crate::particles::ParticleEmitter>()
            .reads_lane::<crate::particles::ParticleEffect>()
            .reads_lane::<Skeleton>()
            .reads_lane::<JointPose>()
            .reads::<Mutex<GpuMesh>>()
            .reads::<GpuCustomMeshes>()
            .reads::<GpuTexturedMaterials>()
            .reads::<WindowFrame>()
            .writes::<Mutex<GpuFrameState>>()
            .writes::<FrameCommandBuffers>()
            .writes::<FramePresentTarget>();
        // The extraction attaches the device pose of a GPU ragdoll chain to
        // its IK entry. Native-only: wgpu handles are `!Send` on wasm, so the
        // lane cannot be declared there (and is never read there either).
        #[cfg(not(target_arch = "wasm32"))]
        let access = access.reads_lane::<crate::ik::RagdollPoseSource>();
        access
    }

    fn run(&self, resources: &Resources) {
        let (
            Some(device),
            Some(queue),
            Some(surface_state),
            Some(surface),
            Some(store),
            Some(frame_state),
            Some(mesh_resource),
            Some(custom_meshes),
            Some(buffers),
            Some(present_target),
        ) = (
            resources.get::<GpuDevice>(),
            resources.get::<GpuQueue>(),
            resources.get::<GpuSurfaceState>(),
            resources.get::<GpuSurface>(),
            resources.get::<SmartStore>(),
            resources.get::<Mutex<GpuFrameState>>(),
            resources.get::<Mutex<GpuMesh>>(),
            resources.get::<GpuCustomMeshes>(),
            resources.get::<FrameCommandBuffers>(),
            resources.get::<FramePresentTarget>(),
        )
        else {
            return;
        };
        let textured = resources.get::<GpuTexturedMaterials>();
        if textured.is_some_and(|state| state.last_error().is_some()) {
            return;
        }
        let Some(frame) = acquire_surface_frame(&device.0, surface, surface_state) else {
            return;
        };
        let frame_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        // X4: instance count straight from the lane canon — no snapshot.
        let instance_count = textured.map_or_else(
            || extract_render_data(store).instances.len() as u32,
            |state| {
                state
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .instance_count
            },
        );
        {
            // X2: the mesh is its own resource — lock order mesh before
            // frame state (RenderMesh holds only the mesh lock).
            let mesh_state = mesh_resource
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let customs_state = custom_meshes
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut fs = frame_state.lock().unwrap_or_else(|e| e.into_inner());
            let window_data = resources
                .get::<WindowFrame>()
                .map(|wf| wf.0.lock().unwrap_or_else(|e| e.into_inner()));
            let window_inputs = WindowViewInputs {
                device: &device.0,
                queue: &queue.0,
                target: &frame_view,
                buffers,
                customs: &customs_state,
                mesh: &mesh_state.mesh,
                instance_count,
            };
            if let Some(textured_state) = textured {
                let mut state = textured_state.0.lock().unwrap_or_else(|e| e.into_inner());
                if !present_textured_frame(
                    &mut fs,
                    &mut state,
                    window_data.as_deref(),
                    window_inputs,
                ) {
                    return;
                }
            } else {
                // #385: `RenderMesh` may have rebuilt the shared sphere
                // at new tessellation while the meshlet culling was
                // armed on the previous mesh — the armed DAG then
                // belongs to a mesh the batch no longer draws and
                // every frame falls back to the instance draw
                // (`MeshletDrawStatus::OtherMesh`). Rebind it under
                // the live mesh's params before the batch is prepared
                // (lock order mesh before frame state, as above); a
                // DAG that still refuses disarms the culling instead
                // of retrying the rebuild every frame.
                if fs.renderer.meshlet_culling_enabled()
                    && !fs.renderer.shared_meshlets_match(&mesh_state.mesh)
                    && !fs.renderer.arm_sphere_meshlet_culling(
                        &device.0,
                        &mesh_state.mesh,
                        1.0,
                        mesh_state.params.0,
                        mesh_state.params.1,
                    )
                {
                    fs.renderer.set_meshlet_culling(false);
                    eprintln!(
                        "meshlet culling: the rebuilt sphere's DAG was refused; drawing instances"
                    );
                }
                present_plain_frame(&mut fs, window_data.as_deref(), window_inputs);
            }
            if fs.renderer.is_screen_fade_active() {
                let mut encoder =
                    device
                        .0
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                            label: Some("screen fade encoder"),
                        });
                fs.renderer
                    .record_screen_fade(&device.0, &queue.0, &mut encoder, &frame_view);
                buffers
                    .0
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .push(encoder.finish());
            }
        }
        // Hand the acquired frame over: recording and the ordered
        // submit + present now compose inside one schedule.
        let mut slot = present_target
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *slot = Some(frame);
    }
}

/// Acquires the next swapchain texture, reconfiguring on Outdated/Lost.
fn acquire_surface_frame(
    device: &wgpu::Device,
    surface: &GpuSurface,
    surface_state: &GpuSurfaceState,
) -> Option<wgpu::SurfaceTexture> {
    let guard = surface.0.lock().unwrap_or_else(|e| e.into_inner());
    match guard.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(frame)
        | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => Some(frame),
        wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
            drop(guard);
            // Reconfigure with the last known size/format and default
            // present parameters (matches GameApp::initialize).
            let guard = surface.0.lock().unwrap_or_else(|e| e.into_inner());
            guard.configure(
                device,
                &wgpu::SurfaceConfiguration {
                    usage: surface_state.usage,
                    format: surface_state.format,
                    width: surface_state.size.0.max(1),
                    height: surface_state.size.1.max(1),
                    present_mode: crate::render_backend::surface_present_mode(),
                    alpha_mode: wgpu::CompositeAlphaMode::Auto,
                    view_formats: vec![],
                    desired_maximum_frame_latency: 2,
                    color_space: wgpu::SurfaceColorSpace::Auto,
                },
            );
            None
        }
        wgpu::CurrentSurfaceTexture::Occluded
        | wgpu::CurrentSurfaceTexture::Timeout
        | wgpu::CurrentSurfaceTexture::Validation => None,
    }
}

/// Records the textured frame (texture cameras first, then either multi-view
/// window passes or the single interactive view). Returns `false` if the
/// frame was skipped due to an incompatibility or render error.
fn present_textured_frame(
    fs: &mut GpuFrameState,
    state: &mut TexturedMaterials,
    window_data: Option<&window_views::WindowFrameData>,
    inputs: WindowViewInputs<'_>,
) -> bool {
    if !textured_host_compatible(fs)
        || fs.renderer.indirect_draw()
        || fs.frame3d.parallel_recording()
    {
        note_present_error(
            state,
            "textured frames require Off or MSAA, matching samples, direct draws and sequential recording",
        );
        return false;
    }
    // Texture cameras draw first, each into its own texture; the window
    // camera below samples those textures through the material table, so it
    // must run after them.
    render_camera_passes(
        inputs.device,
        inputs.queue,
        fs,
        inputs.mesh,
        inputs.customs,
        state,
        inputs.buffers,
    );
    if let Some(data) = window_data.filter(|data| needs_multi_view(&data.passes)) {
        draw_window_views_textured(fs, state, data, inputs);
        state.present_error = None;
        return true;
    }
    let (customs, textured_draws) =
        mixed_draws(inputs.customs, inputs.instance_count, state, &|_| true);
    let GpuFrameState { renderer, frame3d } = fs;
    let mut encoder = inputs
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("textured frame"),
        });
    renderer.clear_textured_draw_error();
    let result = frame3d.render_textured(
        crate::render_backend::RenderContext {
            device: inputs.device,
            queue: inputs.queue,
            encoder: &mut encoder,
            target: inputs.target,
        },
        renderer,
        inputs.mesh,
        inputs.instance_count,
        &customs,
        &textured_draws,
    );
    renderer.finish_textured_draw_present();
    if let Err(error) = result {
        note_present_error(state, &error.to_string());
        return false;
    }
    state.present_error = None;
    inputs
        .buffers
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(encoder.finish());
    true
}

/// Records the plain (untextured) frame: either the multi-view window loop
/// or the single interactive view with optional GPU indirect compaction.
fn present_plain_frame(
    fs: &mut GpuFrameState,
    window_data: Option<&window_views::WindowFrameData>,
    inputs: WindowViewInputs<'_>,
) {
    if let Some(data) = window_data.filter(|data| needs_multi_view(&data.passes)) {
        // The indirect batch belongs to the full batch of one view;
        // per-camera filtering invalidates its compacted list.
        fs.renderer.disarm_indirect_batch();
        draw_window_views_plain(fs, data, inputs);
        return;
    }
    let all_customs = custom_draw_items(inputs.customs, inputs.instance_count);
    // renderer + frame3d from the same Mutex<GpuFrameState>.
    // Raw pointers avoid double &mut borrow of disjoint fields through
    // a single MutexGuard (safe: different fields).
    let renderer = &fs.renderer as *const Renderer3D;
    let frame3d = &mut fs.frame3d as *mut RenderFrame3D;
    // SAFETY: both pointers derive from `fs`, whose MutexGuard is
    // held for the whole block; they target disjoint fields
    // (`renderer` is only used through `&`-methods with interior
    // mutability, `frame3d` only written), so no aliasing `&mut`
    // exists, and neither pointer escapes the block.
    unsafe {
        // Slice 2c selection: compact the staged batch when the
        // opt-in flag armed it (a no-op resetting to direct
        // otherwise); the gbuffer node submits the armed batch
        // indirectly, shadows stay direct, and a
        // `CapacityExceeded` compact falls back to direct.
        // The mesh's LOD levels (#126) let the compaction
        // sort the batch by level when a selection is on.
        (*renderer).prepare_indirect_batch(
            inputs.device,
            inputs.queue,
            crate::gpu_culling::LevelRanges::of(inputs.mesh),
            inputs.mesh,
        );
        // E2: encoder context as frame data — per-pass encoders
        // land in FrameCommandBuffers; submit + present live in
        // RenderFlush now.
        let context = BufferRenderContext {
            device: inputs.device,
            queue: inputs.queue,
            target: inputs.target,
            renderer: &*renderer,
            mesh: inputs.mesh,
            instance_count: inputs.instance_count,
            buffers: inputs.buffers,
            customs: &all_customs,
        };
        let _ = (*frame3d).render_to_buffers(context);
    }
}

/// Frame drain system: ordered submit + present (E2).
///
/// A separate system after `RenderPresent`: drains `FrameCommandBuffers`
/// in registration order (single submit) and presents the acquired frame
/// from `FramePresentTarget`. Ordering is guaranteed by WaW over both
/// handover resources when registered right after `RenderPresent`.
struct RenderFlush;

impl System for RenderFlush {
    fn name(&self) -> &'static str {
        "render_flush"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<GpuDevice>()
            .reads::<GpuQueue>()
            .writes::<FrameCommandBuffers>()
            .writes::<FramePresentTarget>()
            // Optional: the present path captures the final image when a
            // host installed a video recorder (#493).
            .writes::<crate::recording::VideoRecorderSlot>()
    }

    fn run(&self, resources: &Resources) {
        let Some(queue) = resources.get::<GpuQueue>() else {
            return;
        };
        let Some(buffers) = resources.get::<FrameCommandBuffers>() else {
            return;
        };
        let Some(present_target) = resources.get::<FramePresentTarget>() else {
            return;
        };
        let frame = present_target
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        let device = resources.get::<GpuDevice>();
        let recorder = resources.get::<crate::recording::VideoRecorderSlot>();
        // #493: record the readback copy of the final image into the same
        // submit as the frame, so capturing adds no extra queue submission.
        if let (Some(device), Some(frame), Some(slot)) = (device, frame.as_ref(), recorder) {
            let mut slot = slot
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(recorder) = slot.as_mut() {
                recorder.record_frame(&device.0, buffers, &frame.texture);
            }
        }
        buffers.flush(&queue.0);
        // Drive the asynchronous maps only after their copies were submitted.
        if let Some(slot) = recorder {
            let mut slot = slot
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(recorder) = slot.as_mut() {
                recorder.poll();
            }
        }
        if let Some(frame) = frame {
            queue.0.present(frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_assets::scene::ShadowCast;
    use ornis_core::Engine;

    fn assert_send_sync<T: Send + Sync>() {}

    /// Per-effect forces split emitters into groups; an explicit
    /// `ParticleForces` resource overrides all of them, and emitters without
    /// an effect follow the physics gravity default.
    #[test]
    fn particle_emitters_group_by_effective_forces() {
        use crate::particles::{EmitterInstance, ParticleEmitter, ParticleForces};
        use ornis_core::Entity;

        let emitter = |id: u32, forces: Option<ParticleForces>| {
            let mut instance = EmitterInstance::placed(
                Entity::new(id),
                ParticleEmitter::default(),
                Vec3::ZERO,
                glam::Quat::IDENTITY,
            );
            instance.forces = forces;
            instance
        };
        let fire = ParticleForces {
            gravity: Vec3::Y * 1.6,
            ..Default::default()
        };
        let rain = ParticleForces {
            gravity: Vec3::NEG_Y * 9.81,
            ..Default::default()
        };
        let emitters = vec![
            emitter(1, Some(fire)),
            emitter(2, None),
            emitter(3, Some(rain)),
            emitter(4, Some(fire)),
        ];
        let groups = group_particle_emitters(&emitters, None, Some(Vec3::NEG_Y * 3.0));
        assert_eq!(groups.len(), 3, "fire, physics gravity and rain");
        assert_eq!(groups[0].1, fire);
        assert_eq!(groups[0].0.len(), 2, "both fire emitters share a group");
        assert_eq!(groups[1].1.gravity, Vec3::NEG_Y * 3.0);
        assert_eq!(groups[2].1, rain);

        let override_forces = ParticleForces {
            gravity: Vec3::X,
            ..Default::default()
        };
        let groups = group_particle_emitters(&emitters, Some(override_forces), None);
        assert_eq!(
            groups.len(),
            1,
            "the explicit resource wins over all effects"
        );
        assert_eq!(groups[0].1, override_forces);
        assert_eq!(groups[0].0.len(), 4);
    }

    /// Surface configuration the headless textured gates render against.
    pub(crate) fn surface_config(size: u32) -> wgpu::SurfaceConfiguration {
        wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: size,
            height: size,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        }
    }

    /// Two cameras naming one output keep the first in draw order: its
    /// descriptor defines the texture (a duplicate is warned about).
    #[test]
    fn texture_cameras_keep_the_first_descriptor_per_id() {
        use ornis_assets::scene::{
            CameraTarget, CameraTextureDesc, RenderTextureFormat, RenderTextureId,
        };
        let mut store = SmartStore::new();
        let desc = |width, height, order| CameraDesc {
            output: CameraTarget::Texture {
                id: RenderTextureId::new("screen").unwrap(),
                width,
                height,
                format: RenderTextureFormat::Rgba8Unorm,
            },
            order,
            ..CameraDesc::default()
        };
        let first = store.create_entity();
        store.insert(first, desc(64, 64, 0));
        let second = store.create_entity();
        store.insert(second, desc(32, 32, 1));
        let (passes, textures) = texture_cameras(&camera_entries(&store));
        assert_eq!(passes.len(), 2);
        assert_eq!(
            textures,
            [CameraTextureDesc {
                id: RenderTextureId::new("screen").unwrap(),
                width: 64,
                height: 64,
                format: RenderTextureFormat::Rgba8Unorm,
            }]
        );
    }

    /// Perspective submit keeps the camera's near, far and view forward.
    /// `-forward` and `far * 0.25` both miss this.
    #[test]
    fn csm_camera_args_keeps_near_far_and_forward() {
        let eye = glam::Vec3::new(0.0, 4.0, 12.0);
        let target = glam::Vec3::ZERO;
        let view = crate::camera::CameraView {
            eye,
            target,
            up: glam::Vec3::Y,
            projection: ornis_assets::scene::CameraProjection::Perspective,
            fov: ornis_core::Degrees::new(60.0),
            near: ornis_core::Meters::new(0.1),
            far: ornis_core::Meters::new(200.0),
        };
        let (near, far, dir) = csm_camera_args(&view).expect("perspective camera");
        let expect = (target - eye).normalize();
        let got = glam::Vec3::from_array(dir);
        assert!((near - view.near.get()).abs() < 1e-5, "near {near}");
        assert!((far - view.far.get()).abs() < 1e-5, "far {far}");
        assert!(
            (got - expect).length() < 1e-5,
            "forward {got:?} != {expect:?}"
        );
    }

    #[test]
    fn frame_command_buffers_are_world_resources() {
        // Compile-time proof of the handover design: finished buffers and
        // the acquired frame are `Send + Sync` (hence `Resources`-
        // compatible), unlike the live encoder which stays frame-local.
        assert_send_sync::<FrameCommandBuffers>();
        assert_send_sync::<wgpu::CommandBuffer>();
        assert_send_sync::<FramePresentTarget>();
        assert_send_sync::<wgpu::SurfaceTexture>();
        assert_send_sync::<GpuCustomMeshes>();

        let mut engine = Engine::new();
        install_frame_buffers(&mut engine);
        let buffers = engine
            .world()
            .resources()
            .get::<FrameCommandBuffers>()
            .expect("frame buffers resource");
        assert!(
            buffers
                .0
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty(),
            "fresh install holds no pending buffers"
        );
    }

    #[test]
    fn install_publish_no_silent_lights() {
        // No silent default rig: a published scene rig must survive the
        // GPU install untouched, and a sceneless runtime stays dark
        // (viewport lighting is the editor's job, not the engine's).
        let mut engine = Engine::new();
        let custom = RenderLights {
            ambient: ornis_core::Color::linear_rgb(0.5, 0.4, 0.3),
            lights: vec![ornis_assets::scene::LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0))
                    .expect("non-zero direction"),
                intensity: 2.0,
                color: [1.0, 0.9, 0.8],
                shadow: ShadowCast::Disabled,
            }],
            ambient_intensity: ornis_core::Lux::new(1.0),
            exposure: ornis_core::Lux::new(1.0),
            environment_weight: None,
        };
        let _ = engine.world_mut().insert(custom);
        install_frame_buffers(&mut engine);
        let kept = engine
            .world()
            .resources()
            .get::<RenderLights>()
            .expect("lights resource");
        assert_eq!(kept.ambient, ornis_core::Color::linear_rgb(0.5, 0.4, 0.3));
        assert_eq!(kept.lights.len(), 1);

        let mut fresh = Engine::new();
        install_frame_buffers(&mut fresh);
        assert!(
            fresh.world().resources().get::<RenderLights>().is_none(),
            "no scene, no lights: the world starts dark"
        );
    }

    #[test]
    fn render_system_accesses_pin_the_dag_contract() {
        use std::any::TypeId;

        // E1–E3/X1–X4 pin: the whole native frame orders through these
        // declarations — no hidden edges. All lane readers declare the
        // full S5d canon; RenderMesh shares nothing with RenderSubmit;
        // RenderPresent follows via RaW on `Mutex<GpuMesh>` plus WaW on
        // `Mutex<GpuFrameState>`; RenderFlush closes via WaW on both
        // handover resources.
        for access in [
            RenderMesh.access(),
            RenderSubmit.access(),
            RenderPresent.access(),
        ] {
            for lane in [
                TypeId::of::<TransformDesc>(),
                TypeId::of::<MeshDesc>(),
                TypeId::of::<MaterialDesc>(),
            ] {
                assert!(
                    access.reads_lanes.contains(&lane),
                    "render systems read the lane canon"
                );
            }
        }

        // RenderMesh writes only the mesh slot (X2).
        let mesh = RenderMesh.access();
        assert_eq!(mesh.writes, vec![TypeId::of::<Mutex<GpuMesh>>()]);
        assert!(mesh.reads.contains(&TypeId::of::<GpuDevice>()));

        // RenderSubmit writes the frame slot, the sprite slot bindings, the
        // frame command buffer handover, the staged custom meshes and the
        // window camera passes (X1/X3: lanes and lights in, no snapshot).
        let submit = RenderSubmit.access();
        assert_eq!(
            submit.writes,
            vec![
                TypeId::of::<Mutex<GpuFrameState>>(),
                TypeId::of::<Mutex<ParticleSpriteBindings>>(),
                TypeId::of::<FrameCommandBuffers>(),
                TypeId::of::<GpuCustomMeshes>(),
                TypeId::of::<GpuTexturedMaterials>(),
                TypeId::of::<WindowFrame>()
            ]
        );
        assert!(submit.reads.contains(&TypeId::of::<RenderLights>()));

        // RenderPresent bridges into both handover resources (E2) and reads
        // the staged custom meshes and window camera passes (RaW after
        // RenderSubmit).
        let present = RenderPresent.access();
        assert!(present.reads.contains(&TypeId::of::<Mutex<GpuMesh>>()));
        assert!(present.reads.contains(&TypeId::of::<GpuCustomMeshes>()));
        assert!(present.reads.contains(&TypeId::of::<WindowFrame>()));
        assert!(
            present
                .writes
                .contains(&TypeId::of::<Mutex<GpuFrameState>>())
        );
        assert!(
            present
                .writes
                .contains(&TypeId::of::<FrameCommandBuffers>())
        );
        assert!(present.writes.contains(&TypeId::of::<FramePresentTarget>()));

        // RenderFlush drains exactly the handover pair (E2) and drives the
        // optional video recorder (#493): the device for the readback maps,
        // the recorder slot when a host installed one.
        let flush = RenderFlush.access();
        assert_eq!(
            flush.reads,
            vec![TypeId::of::<GpuDevice>(), TypeId::of::<GpuQueue>()]
        );
        assert!(flush.writes.contains(&TypeId::of::<FrameCommandBuffers>()));
        assert!(flush.writes.contains(&TypeId::of::<FramePresentTarget>()));
        assert!(
            flush
                .writes
                .contains(&TypeId::of::<crate::recording::VideoRecorderSlot>())
        );
    }

    #[test]
    fn render_systems_level_as_mesh_submit_then_present_then_flush() {
        // Registration order is the execution contract
        // (`install_gpu_resources` registers in this exact order): mesh
        // and submit share level 0, present follows (RaW on the mesh
        // slot, WaW on the frame slot), flush closes (WaW on both
        // handovers). Needs no GPU — levels come from declarations only.
        let mut engine = Engine::new();
        engine.schedule_mut().add_system(RenderMesh);
        engine.schedule_mut().add_system(RenderSubmit);
        engine.schedule_mut().add_system(RenderPresent);
        engine.schedule_mut().add_system(RenderFlush);
        assert_eq!(
            engine.schedule().levels(),
            vec![vec![0, 1], vec![2], vec![3]]
        );
        let mermaid = engine.schedule().mermaid();
        for name in [
            "render_mesh",
            "render_submit",
            "render_present",
            "render_flush",
        ] {
            assert!(mermaid.contains(name), "schedule mentions {name}");
        }
    }
}

/// Applies the scene `Sky` component, if any. Missing or `off` leaves the
/// renderer on the master path.
fn apply_scene_sky(
    renderer: &mut crate::renderer::Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    resources: &Resources,
) {
    let Some(store) = resources.get::<SmartStore>() else {
        return;
    };
    let Some(lights) = resources.get::<RenderLights>() else {
        return;
    };
    let scene_dir = resources
        .get::<SkySceneDir>()
        .and_then(|dir| dir.0.as_deref());
    let desc = first_sky_desc(store);
    let sun = first_sun(lights);
    renderer.set_sky_face_size(desc.face_size);
    // The host names the loaded scene. A missing directory stays missing:
    // guessing `editor/scene.ron` would resolve a relative HDRI beside the
    // wrong file after `load_scene` of another path.
    if renderer.sky_scene_dir() != scene_dir {
        renderer.set_sky_scene_dir(scene_dir.map(std::path::Path::to_path_buf));
    }
    if renderer.sky_desc() == Some(&desc) {
        if let Err(error) = renderer.sync_sky_sun(device, queue, sun) {
            eprintln!("ornis: sky sun update failed: {error}");
        }
        return;
    }
    let source = match crate::sky::source_from_desc_in(
        &desc,
        renderer.sky_scene_dir(),
        renderer.sky_hdri_bytes(&desc.hdri),
    ) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("ornis: sky load failed: {error}");
            return;
        }
    };
    if let Err(error) = renderer.set_sky(device, queue, source, sun) {
        eprintln!("ornis: sky bake failed: {error}");
        return;
    }
    renderer.remember_sky_desc(desc);
}

/// Reusable per-frame fog buffers of the native renderer (N8).
///
/// Kept in a world resource so collecting the volumes, their ids and the
/// `(priority, stable_id)` order reuses allocations across frames.
#[derive(Default)]
pub(crate) struct FogFrameScratch {
    /// Volumes of the frame in collection order.
    pub(crate) volumes: Vec<ornis_assets::PlacedFogVolume>,
    /// Indices into `volumes` sorted by `(priority, stable_id)`.
    pub(crate) order: Vec<usize>,
}

/// World resource holding the [`FogFrameScratch`] of `RenderSubmit`.
#[derive(Default)]
pub(crate) struct FogFrameCache(pub(crate) Mutex<FogFrameScratch>);

/// Collects the store's fog volumes into `scratch` and sorts them once.
fn collect_fog_volumes_into(store: &SmartStore, scratch: &mut FogFrameScratch) {
    ornis_assets::collect_store_fog_volumes_into(store, None, None, &mut scratch.volumes);
    ornis_assets::sort_fog_volume_order(&scratch.volumes, &mut scratch.order);
}

/// Applies the blended fog volumes at `camera_pos`. Missing or disabled leaves
/// the renderer on the master path (zero GPU commands and no lock write when
/// already disabled).
pub(crate) fn apply_scene_fog_at(
    renderer: &crate::renderer::Renderer3D,
    volumes: &[ornis_assets::PlacedFogVolume],
    order: &[usize],
    lights: &[ornis_assets::scene::LightDesc],
    camera_pos: Vec3,
) {
    if volumes.is_empty() {
        if renderer.is_fog_enabled() {
            renderer.set_fog(crate::frame_passes::FogState::Disabled);
        }
        return;
    }
    let desc = ornis_assets::blend_fog_volumes_in_order(volumes, order, camera_pos);
    if !desc.enabled {
        if renderer.is_fog_enabled() {
            renderer.set_fog(crate::frame_passes::FogState::Disabled);
        }
        return;
    }
    renderer.set_fog(crate::fog::fog_state_from_desc(&desc, lights));
}

/// Applies the scene fog volumes at `camera_pos` directly from `resources`.
#[cfg(test)]
pub(crate) fn apply_scene_fog(
    renderer: &crate::renderer::Renderer3D,
    resources: &Resources,
    camera_pos: Vec3,
) {
    let Some(store) = resources.get::<SmartStore>() else {
        apply_scene_fog_at(renderer, &[], &[], &[], camera_pos);
        return;
    };
    let mut scratch = FogFrameScratch::default();
    collect_fog_volumes_into(store, &mut scratch);
    let lights = resources
        .get::<RenderLights>()
        .map(|l| l.lights.as_slice())
        .unwrap_or(&[]);
    apply_scene_fog_at(
        renderer,
        &scratch.volumes,
        &scratch.order,
        lights,
        camera_pos,
    );
}

/// Copies placed volumes into `dst`, reusing the allocations of `dst`.
fn copy_fog_volumes(
    dst: &mut Vec<ornis_assets::PlacedFogVolume>,
    src: &[ornis_assets::PlacedFogVolume],
) {
    for (index, volume) in src.iter().enumerate() {
        if let Some(slot) = dst.get_mut(index) {
            slot.stable_id.clone_from(&volume.stable_id);
            slot.world_pose = volume.world_pose;
            slot.volume = volume.volume.clone();
        } else {
            dst.push(volume.clone());
        }
    }
    dst.truncate(src.len());
}

/// Replaces the published lights with `lights`, keeping the capacity of
/// `dst`. Unlike `clone_from_slice`, this resizes `dst` to any length.
fn copy_fog_lights(
    dst: &mut Vec<ornis_assets::scene::LightDesc>,
    lights: &[ornis_assets::scene::LightDesc],
) {
    dst.clear();
    dst.extend_from_slice(lights);
}

fn publish_fog_context(
    textured: Option<&GpuTexturedMaterials>,
    window_frame: Option<&WindowFrame>,
    fog: &FogFrameScratch,
    lights: &[ornis_assets::scene::LightDesc],
) {
    let lights = if fog.volumes.is_empty() { &[] } else { lights };
    if let Some(window_frame) = window_frame {
        let mut data = window_frame.0.lock().unwrap_or_else(|e| e.into_inner());
        copy_fog_volumes(&mut data.fog_volumes, &fog.volumes);
        data.fog_order.clone_from(&fog.order);
        copy_fog_lights(&mut data.fog_lights, lights);
    }
    if let Some(textured) = textured {
        let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
        copy_fog_volumes(&mut state.fog_volumes, &fog.volumes);
        state.fog_order.clone_from(&fog.order);
        copy_fog_lights(&mut state.fog_lights, lights);
    }
}

/// Effective fog that the native renderer evaluates from `store` at
/// `camera_pos`, exposed so session tests can verify parity with scene/session.
#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
#[must_use]
pub fn scene_fog_at_for_test(store: &SmartStore, camera_pos: Vec3) -> ornis_assets::scene::FogDesc {
    let volumes = ornis_assets::collect_store_fog_volumes(store, None, None);
    ornis_assets::blend_fog_volumes(&volumes, camera_pos)
}

fn first_sky_desc(store: &SmartStore) -> ornis_assets::scene::SkyDesc {
    store
        .read_lane::<ornis_assets::scene::SkyDesc>()
        .and_then(|lane| lane.iter().next().cloned())
        .unwrap_or_default()
}

fn first_sun(lights: &RenderLights) -> ornis_core::units::UnitVec3 {
    lights
        .lights
        .iter()
        .find_map(|light| match light {
            ornis_assets::scene::LightDesc::Directional { direction, .. } => Some(*direction),
            _ => None,
        })
        .unwrap_or(ornis_core::units::UnitVec3::Y)
}

#[cfg(test)]
#[path = "gpu_resources_textured_tests.rs"]
pub(crate) mod textured_tests;

#[cfg(test)]
#[path = "gpu_resources_camera_tests.rs"]
mod camera_tests;

#[cfg(test)]
#[path = "gpu_resources_fog_publish_tests.rs"]
mod fog_publish_tests;

#[cfg(test)]
#[path = "gpu_resources_dynamic_tests.rs"]
mod dynamic_tests;

#[cfg(test)]
#[path = "gpu_resources_window_camera_tests.rs"]
mod window_camera_tests;

#[cfg(test)]
mod fog_wiring_tests {
    use super::*;
    use ornis_assets::scene::{FogDesc, FogOverrides, FogParameter, FogVolumeDesc, FogVolumeMode};

    #[test]
    fn native_fog_tie_break_follows_stable_id_across_recycled_slots() {
        let mut store = SmartStore::new();
        let a = store.create_entity();
        let b = store.create_entity();
        let vol_alpha = FogVolumeDesc {
            mode: FogVolumeMode::Global,
            priority: 1.0,
            weight: 1.0,
            overrides: FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.11),
                ..FogOverrides::default()
            },
        };
        let vol_beta = FogVolumeDesc {
            mode: FogVolumeMode::Global,
            priority: 1.0,
            weight: 1.0,
            overrides: FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.44),
                ..FogOverrides::default()
            },
        };
        store.insert(a, ornis_core::SceneEntityId("temp".to_owned()));
        store.insert(b, ornis_core::SceneEntityId("alpha".to_owned()));
        store.insert(b, vol_alpha);
        store.destroy_entity(a);
        let recycled = store.create_entity();
        assert_eq!(recycled.id(), a.id());
        assert_ne!(recycled.generation(), a.generation());
        // Recycled slot has smaller EntityId than b, but stable id "beta" > "alpha".
        store.insert(recycled, ornis_core::SceneEntityId("beta".to_owned()));
        store.insert(recycled, vol_beta);
        let out = scene_fog_at_for_test(&store, Vec3::ZERO);
        assert!(out.enabled);
        assert!((out.density - 0.44).abs() < 1e-6);
    }

    #[test]
    fn apply_scene_fog_disabled_desc_leaves_renderer_off() {
        let Ok((device, _queue)) = crate::gpu_test::device(wgpu::Features::empty(), false) else {
            return;
        };
        let cfg = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: 32,
            height: 32,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = crate::renderer::Renderer3D::new(&device, &cfg, 1);
        let mut store = SmartStore::new();
        store.insert(
            ornis_core::Entity::new(0),
            FogDesc {
                enabled: false,
                density: 0.3,
                height_falloff: 0.5,
                ..FogDesc::default()
            },
        );
        let mut resources = Resources::new();
        resources.insert(store);
        apply_scene_fog(&renderer, &resources, Vec3::ZERO);
        assert!(!renderer.is_fog_enabled());
        assert_eq!(
            renderer.fog_state(),
            crate::frame_passes::FogState::Disabled
        );
    }
}
