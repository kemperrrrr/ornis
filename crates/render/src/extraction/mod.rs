//! ECS-backed render extraction shared by native and WASM runtimes.
//!
//! Scene descriptions are deserialized at the serialization boundary and
//! inserted as `TransformDesc`, `MeshDesc` and `MaterialDesc` component
//! lanes; the frame payload is read directly from the lanes on demand
//! ([`extract_render_data`] → [`FrameUpload`], X4/Extract-free — no
//! scheduled snapshot round-trip). The scene-backed world itself lives in
//! `ornis_app::GameWorld` — one type for the authoritative host and the
//! browser replica; this module keeps the extraction canon plus the
//! deprecated `RenderWorld` shim below.
//!
//! GPU resources and cameras remain owned by the platform renderer;
//! lighting is the [`RenderLights`] resource (X3). This module
//! deliberately stops at CPU-side instance/material data. That keeps the
//! server/editor world authoritative while allowing a native or browser
//! client to build its own physical GPU representation.

use glam::Mat4;
use glam::Vec3;
use ornis_animation::IkAttachGpu;
use ornis_animation::IkLocalPose;
use ornis_animation::MorphTarget;
use ornis_animation::SkinnedMesh;
use ornis_animation::SkinningMode;
use ornis_assets::material_images::MaterialImages;
use ornis_assets::scene::MaterialDesc;

/// Determinant floor below which a node matrix has no usable inverse (the
/// same floor the skinning palette uses for degenerate joints).
const DEGENERATE_DETERMINANT: f32 = 1e-12;
use ornis_assets::scene::MeshDesc;
use ornis_assets::scene::Scene;
use ornis_assets::scene::TransformDesc;
use ornis_core::ComponentChanges;
use ornis_core::Engine;
use ornis_core::Entity;
use ornis_core::GlobalTransform;
use ornis_core::OpenPBRMaterial;
use ornis_core::SmartStore;
use ornis_core::units::PositiveF32;

use crate::antialias::MotionValidity;
use crate::decal::Decal;
use crate::decal::DecalInstance;
use crate::mesh_upload::SoupCache;
use crate::mesh_upload::UploadCache;
use crate::particles::EmitterInstance;
use crate::particles::ParticleEffect;
use crate::particles::ParticleEmitter;
use crate::particles::ParticleForces;
use crate::renderer::InstanceData;

mod cull;
mod geometry_cache;
mod lights;
mod materials;
mod skinning;
#[cfg(test)]
mod test_util;
#[cfg(test)]
mod textured_views_tests;

pub use cull::CullStats;
pub use cull::cull_and_cap_decals;
pub use cull::cull_frame_upload;
pub use cull::cull_frame_upload_timed;
pub use cull::decal_sphere;
pub use cull::instance_sphere;
pub use cull::instance_view_depth;
pub use cull::sort_by_depth;
pub use cull::sort_by_depth_timed;
pub use geometry_cache::TexturedGeometryCache;
pub use lights::RenderLights;
pub use materials::unlit_material;
pub use skinning::CustomLod;
pub use skinning::CustomMeshEntry;
pub use skinning::MeshPose;
pub use skinning::SkinInfluences;

/// Opts a static custom mesh into its imported shading attributes.
///
/// Shading data that changes the normal lane is already honored without this
/// marker: an authored `normals` lane, or the splitting `Flat`/`AutoSmooth`
/// normal modes. The marker is for the remaining lanes (authored uvs or
/// tangents on a mesh whose normals are neither authored nor split), which
/// otherwise keep the legacy box-projected/geometric fallbacks. The caller
/// must keep these attributes synchronized with geometry changes; this marker
/// alone does not bind material textures.
#[derive(Debug, Clone, Copy)]
pub struct UseMeshAttributes;

pub(crate) fn images_have_textures(images: &MaterialImages) -> bool {
    images.base_color.is_some()
        || images.metallic_roughness.is_some()
        || images.emissive.is_some()
        || images.normal.is_some()
        || images.occlusion.is_some()
        || !images.render_targets.is_empty()
}

use self::materials::MaterialKey;
use self::materials::deduped_material_index;
mod bind_cache;
mod ik;
mod ik_reuse;

use self::ik::gpu_ik_entry;
use self::skinning::gpu_joint_palette;
use self::skinning::skinned_entry;
use self::skinning::skinned_morph_stage;
use self::skinning::stage_morphs;
use self::skinning::static_morph_targets;

/// Indices per triangle (flat soup alignment).
const TRIANGLE_VERTS: usize = 3;

/// CPU-side render data read from the ECS lanes for one frame (X4
/// Extract-free: a direct-read payload, not a scheduled snapshot —
/// no `Mutex` round-trip).
#[derive(Clone, Debug)]
pub struct FrameUpload {
    /// Maximum sphere tessellation required by the extracted entities.
    pub mesh_params: (u32, u32),
    /// Deduplicated GPU-ready materials: identical [`MaterialDesc`]
    /// values share one entry, and every `instance.material_index`
    /// (both [`Self::instances`] and [`Self::custom_meshes`]) points
    /// into this table.
    pub materials: Vec<OpenPBRMaterial>,
    /// CPU images and map factors parallel to `materials`, indexed by material index.
    /// `None` retains the legacy untextured material path.
    pub material_images: Vec<Option<MaterialImages>>,
    /// Per-entity model/normal matrices and material indices (procedural
    /// meshes only — drawn with the shared unit meshes, size baked into
    /// the model matrix).
    pub instances: Vec<InstanceData>,
    /// Stable entity identity parallel to `instances`, used to look up
    /// previous transforms even when dense lane order changes.
    pub instance_entities: Vec<Entity>,
    /// Per-entity custom geometry (one entry per valid `MeshDesc::Custom`
    /// entity — drawn with its own uploaded mesh, never the sphere).
    pub custom_meshes: Vec<CustomMeshEntry>,
    /// Projected decals of this frame in draw order (ascending priority).
    ///
    /// Not capped here: the submit applies [`cull_and_cap_decals`] once the
    /// frame view-projection is known, so off-screen decals cannot evict
    /// visible ones. Empty when the scene has none, which keeps the decal
    /// pass a no-op.
    pub decals: Vec<DecalInstance>,
    /// Particle emitters of this frame placed in the world, in lane order.
    ///
    /// Empty when the scene has none, which keeps the particle pass a no-op
    /// (the frame stays bit-identical to one without it).
    pub emitters: Vec<EmitterInstance>,
    /// Forces authored by this frame's [`ParticleEffect`]s, if any.
    ///
    /// Frame-level: the simulation reads one force set per frame. With
    /// several effects the first in extraction order wins (deterministic lane
    /// order); an explicit [`ParticleForces`] resource still wins over it.
    pub particle_forces: Option<ParticleForces>,
    /// Packed GPU-sample scene of admitted roots (issue #636). Empty when
    /// every root stays on the CPU sampler.
    pub sample: ornis_animation::SampleScene,
}
/// Tessellation floor when no complete renderable entity asks for more
/// (the `FrameUpload::default` `mesh_params`).
const DEFAULT_MESH_PARAMS: (u32, u32) = (32, 24);

impl Default for FrameUpload {
    fn default() -> Self {
        Self {
            mesh_params: DEFAULT_MESH_PARAMS,
            materials: Vec::new(),
            material_images: Vec::new(),
            instances: Vec::new(),
            instance_entities: Vec::new(),
            custom_meshes: Vec::new(),
            decals: Vec::new(),
            emitters: Vec::new(),
            particle_forces: None,
            sample: ornis_animation::SampleScene::default(),
        }
    }
}
/// Deprecated scene world: use `ornis_app::GameWorld` instead.
///
/// Retained (without the `deprecated` attribute, so the stranded
/// `crates/render/tests` users keep passing `clippy -D warnings`) only
/// until those integration tests migrate to the single world type — new
/// code must construct `GameWorld`. Behavior matches `GameWorld`
/// one-to-one: the same [`Engine`], the same scene lanes, the same
/// extraction canon.
pub struct RenderWorld {
    engine: Engine,
    entities: Vec<Entity>,
}

impl Default for RenderWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderWorld {
    /// Creates an empty render world — the scene-loader host (X4: no
    /// scheduled extraction pass; the frame payload is read directly
    /// via [`extract_render_data`]).
    pub fn new() -> Self {
        Self {
            engine: Engine::new(),
            entities: Vec::new(),
        }
    }

    /// Creates a render world populated from a serialized scene description.
    pub fn from_scene(scene: &Scene) -> Self {
        let mut world = Self::new();
        world.replace_scene(scene);
        world
    }

    /// Returns the logical engine used by this render world.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Returns the logical engine for controlled setup or custom systems.
    ///
    /// Scene replacement and frame execution should normally use
    /// [`Self::replace_scene`] and [`Self::run_frame`] so the entity list and
    /// extraction resource remain consistent.
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Number of render entities currently represented in the ECS.
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Returns the handles of entities populated from the current scene.
    ///
    /// The slice excludes auxiliary entities inserted through
    /// [`Self::engine_mut`], which lets a platform attach hidden runtime
    /// components such as physics bodies without changing the render count.
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// Replaces the renderable ECS entities with `scene.entities` and
    /// publishes the scene lighting as the [`RenderLights`] resource (X3).
    ///
    /// The camera stays frame/view state owned by the caller; lights and
    /// ambient are world state now — `RenderSubmit` reads the resource
    /// instead of a hardcoded rig. The next [`Self::run_frame`] refreshes
    /// the extracted snapshot.
    pub fn replace_scene(&mut self, scene: &Scene) {
        let previous = std::mem::take(&mut self.entities);
        if let Some(store) = self.engine.world().store() {
            for entity in previous {
                if store.is_alive(entity) {
                    store.destroy_entity(entity);
                }
            }
        }
        self.entities = insert_scene_entities(&mut self.engine, scene);
        let _ = self
            .engine
            .world_mut()
            .insert(RenderLights::from_scene(scene));
    }

    /// Publishes time and runs the world schedule for one frame.
    pub fn run_frame(&mut self, delta_seconds: f32) {
        self.engine.run_frame(delta_seconds);
    }

    /// Reads the frame payload directly from the component lanes.
    ///
    /// Equivalent to calling [`extract_render_data`] on this world's
    /// store; provided for callers that own the [`RenderWorld`].
    pub fn frame_upload(&self) -> FrameUpload {
        match self.engine.world().store() {
            Some(store) => extract_render_data(store),
            None => FrameUpload::default(),
        }
    }
}
/// Per-frame honesty counters for [`extract_render_data_with_stats`]:
/// every entity the extraction skips, and every material-table reuse, is
/// counted here instead of dropped silently. All counters start at zero;
/// a clean scene extracts with every counter at zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtractionStats {
    /// Entities skipped for missing mesh or material components
    /// (incomplete lanes — never uploaded, never stubbed).
    pub skipped_incomplete: u32,
    /// `MeshDesc::Custom` entities skipped for an empty soup or a soup
    /// failing validation (no panic, no sphere stub).
    pub skipped_bad_custom: u32,
    /// Textured views that were stale, mismatched, or failed to bake.
    ///
    /// The sum of [`Self::fallback_reasons`]. Those entities still draw
    /// from the source mesh, without the split tangent frame.
    pub textured_fallbacks: u32,
    /// Why each textured view fell back to the source mesh.
    pub fallback_reasons: TexturedFallbackCounts,
    /// Last bake failure seen while counting [`Self::fallback_reasons`].
    pub bake_error: Option<ornis_assets::mesh_views::TangentBakeError>,
    /// `SkinnedMesh` entities skipped for inconsistent skin-lane arrays
    /// (length defects, empty binds, bad indices — see
    /// [`extract_render_data_with_stats`]). Missing skeleton/pose freshness
    /// is the skin system's own counter; extraction only trusts the lane
    /// buffers it can validate here.
    pub skipped_bad_skin: u32,
    /// Entities reaching the match-exhaustiveness fallback for mesh
    /// variants the router does not know. Never fires for the known
    /// variants (`Sphere`, `Box`, `Plane`, `Cylinder`, `Custom`) —
    /// nonzero means the router missed a case.
    pub skipped_unknown_mesh: u32,
    /// Material-table reuses: times an identical [`MaterialDesc`] shared
    /// an existing [`FrameUpload::materials`] entry instead of pushing a
    /// new one.
    pub materials_deduped: u32,
    /// Custom-soup conversion cache hits: identical soups reused without
    /// recomputing normals/UVs (see [`SoupCache`], [`UploadCache::Hit`]).
    pub custom_cache_hits: u32,
    /// Custom-soup conversion cache misses: distinct soups converted
    /// this frame (see [`UploadCache::Miss`]).
    pub custom_cache_misses: u32,
    /// Static custom meshes whose converted geometry was reused from a
    /// previous textured frame (see [`TexturedGeometryCache`]).
    pub geometry_cache_hits: u32,
}
/// Pose-bearing entities in extraction order.
///
/// [`TransformDesc`] lane order comes first, so flat scenes stay stable.
/// [`GlobalTransform`] entities with no [`TransformDesc`] follow: a spawned
/// model subtree carries the world pose without a per-node desc.
fn posed_entities(store: &SmartStore) -> Vec<Entity> {
    let mut order = Vec::new();
    if let Some(transforms) = store.read_lane::<TransformDesc>() {
        order.extend(transforms.entities.iter().copied());
    }
    if let Some(globals) = store.read_lane::<GlobalTransform>() {
        let transforms = store.read_lane::<TransformDesc>();
        for &entity in &globals.entities {
            if transforms
                .as_ref()
                .is_none_or(|lane| lane.get(entity).is_none())
            {
                order.push(entity);
            }
        }
    }
    order
}

/// World TRS for one renderable.
///
/// [`GlobalTransform`] is the hierarchy pose. Entities that have not been
/// propagated still use [`TransformDesc`], which flat scenes store in world
/// space. [`None`] when the entity has neither.
fn world_trs(
    global: Option<&GlobalTransform>,
    desc: Option<&TransformDesc>,
) -> Option<(Vec3, glam::Quat, Vec3)> {
    if let Some(global) = global {
        Some((global.translation, global.rotation.get(), global.scale))
    } else {
        desc.map(|desc| (desc.translation, desc.rotation.get(), desc.scale))
    }
}

/// Places every decal on its entity transform in draw order.
///
/// Draw order is ascending priority: the blend composites in instance
/// order, so the last (highest priority) decal lands on top. Ties keep lane
/// order (stable sort). Non-finite instances are dropped; the cap at
/// [`crate::decal::MAX_DECALS`] is applied after frustum culling, by
/// [`cull_and_cap_decals`](crate::extraction::cull_and_cap_decals).
///
/// A decal entity that also carries a [`MaterialDesc`] and
/// [`MaterialImages`](ornis_assets::material_images::MaterialImages) contributes
/// them to the material table, so the decal samples the entity's maps.
// qual:allow(srp, max_parameters=6) reason: "the store, the two material lanes the shared dedup reads, the upload, the dedup list and the counters"
fn extract_decals<'a>(
    store: &SmartStore,
    materials: Option<&'a ornis_core::ComponentStore<MaterialDesc>>,
    material_images: Option<&'a ornis_core::ComponentStore<MaterialImages>>,
    extracted: &mut FrameUpload,
    seen: &mut Vec<MaterialKey<'a>>,
    stats: &mut ExtractionStats,
) -> Vec<DecalInstance> {
    let Some(decals) = store.read_lane::<Decal>() else {
        return Vec::new();
    };
    let globals = store.read_lane::<GlobalTransform>();
    let transforms = store.read_lane::<TransformDesc>();
    let mut placed: Vec<(i32, DecalInstance)> = decals
        .entities
        .iter()
        .zip(decals.iter())
        .filter_map(|(&entity, decal)| {
            let (translation, rotation, scale) = world_trs(
                globals.as_ref().and_then(|lane| lane.get(entity)),
                transforms.as_ref().and_then(|lane| lane.get(entity)),
            )?;
            let mut instance = DecalInstance::new_scaled(decal, translation, rotation, scale);
            if !instance.is_finite() {
                return None;
            }
            instance.material =
                materials
                    .as_ref()
                    .and_then(|lane| lane.get(entity))
                    .map(|material| {
                        deduped_material_index(
                            extracted,
                            seen,
                            material,
                            None,
                            material_images.as_ref().and_then(|lane| lane.get(entity)),
                            // The decal is not a receiver: its own layer
                            // would only fragment the material table.
                            0,
                            stats,
                        )
                    });
            Some((decal.priority, instance))
        })
        .collect();
    // Ascending priority: the last instance is drawn last and wins the
    // overlap. Stable, so equal priorities keep the lane order.
    placed.sort_by_key(|entry| entry.0);
    placed.into_iter().map(|(_, instance)| instance).collect()
}

/// Places every particle emitter on its entity transform, then expands the
/// emitters of every [`ParticleEffect`] component next to them.
///
/// Disabled emitters stay in the list (the renderer keeps their runtime and
/// pauses it instead of resetting), non-finite transforms are dropped, and a
/// missing transform skips the entity. There is no cap: the renderer sizes the
/// particle list from the summed limits of the frame's emitters.
///
/// With no effect lane the component path is untouched: the list is exactly
/// the one `ParticleEmitter` entities produced before effects existed.
fn extract_emitters(store: &SmartStore, extracted: &mut FrameUpload) {
    let globals = store.read_lane::<GlobalTransform>();
    let transforms = store.read_lane::<TransformDesc>();
    let pose = |entity| {
        world_trs(
            globals.as_ref().and_then(|lane| lane.get(entity)),
            transforms.as_ref().and_then(|lane| lane.get(entity)),
        )
    };
    if let Some(emitters) = store.read_lane::<ParticleEmitter>() {
        extracted
            .emitters
            .extend(emitters.entities.iter().zip(emitters.iter()).filter_map(
                |(&entity, emitter)| {
                    let (translation, rotation, _scale) = pose(entity)?;
                    if !translation.is_finite() {
                        return None;
                    }
                    Some(EmitterInstance::placed(
                        entity,
                        emitter.clone(),
                        translation,
                        rotation,
                    ))
                },
            ));
    }
    let Some(effects) = store.read_lane::<ParticleEffect>() else {
        return;
    };
    for (&entity, effect) in effects.entities.iter().zip(effects.iter()) {
        let Some((translation, rotation, _scale)) = pose(entity) else {
            continue;
        };
        if !translation.is_finite() {
            continue;
        }
        extracted
            .particle_forces
            .get_or_insert_with(|| effect.forces.sanitized());
        effect.extend_instances(entity, translation, rotation, &mut extracted.emitters);
    }
}
fn skin_motion_validity(skinning: SkinningMode) -> MotionValidity {
    match skinning {
        SkinningMode::Gpu => MotionValidity::Valid,
        SkinningMode::Cpu => MotionValidity::Invalid,
    }
}

/// Extracts complete renderable entities from the ECS store.
///
/// Thin wrapper over [`extract_render_data_with_stats`] discarding the
/// honesty counters; use the `_with_stats` variant when skip visibility
/// matters. See there for the extraction canon.
pub fn extract_render_data(store: &SmartStore) -> FrameUpload {
    extract_render_data_with_stats(store).0
}

/// Extracts the frame and returns the ECS change feed the per-object
/// record build consumes.
///
/// The feed is the union of the lanes a record's bytes depend on:
/// [`TransformDesc`] and [`GlobalTransform`] mutations name the entities
/// whose record may be rebuilt (dense lane position is the record index),
/// while any mutation — or the first frame after tracking was enabled —
/// on the composition lanes ([`MeshDesc`], [`MaterialDesc`], [`MaterialImages`],
/// [`Surface`](ornis_core::Surface), [`SkinnedMesh`]) escalates the whole
/// feed to [`ComponentChanges::exhaustive`]: those lanes shift the record
/// list, its order, or the material table every index points into, so the
/// cheap answer there is a full rebuild.
///
/// Tracking is enabled lazily on each lane read here and stays on: stores
/// that never reach a renderer pay nothing, and the first frame after the
/// enable is exhaustive by construction (writes from before it are not
/// logged). Call this at most once per frame — the feed drains on read.
/// `RenderSubmit` itself goes through [`extract_render_data_cached`].
// qual:api — public stateless extraction; in-tree callers are tests since #379.
pub fn extract_render_data_with_changes(store: &SmartStore) -> (FrameUpload, ComponentChanges) {
    let (upload, changes, _) = extract_with_changes(store, false);
    (upload, changes)
}

/// Extracts imported attributes for textured static meshes in the native host.
///
/// The stats count meshes whose tangent view was stale, failed, or could not
/// be remapped. Those meshes are still in the upload, drawn from the source
/// geometry.
#[cfg(test)]
pub(crate) fn extract_textured_with_changes(
    store: &SmartStore,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    let mut cache = TexturedGeometryCache::default();
    extract_textured_cached(store, &mut cache)
}

/// Extracts textured geometry, reusing `cache` for static custom meshes.
///
/// The instance matrix and morph stage are rebuilt every call. Converted
/// vertices are rebuilt when the mesh, its imported attributes, or its morph
/// deltas change.
pub fn extract_textured_cached(
    store: &SmartStore,
    cache: &mut TexturedGeometryCache,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    extract_cached(store, cache, true)
}

/// [`extract_render_data_with_changes`] reusing `cache` for static custom
/// meshes, as [`extract_textured_cached`] does for the textured view.
///
/// A static mesh's [`CustomMeshEntry::vertices`] and
/// [`CustomMeshEntry::indices`] stay the same allocations from frame to
/// frame, so the renderer's per-entity staging recognizes unchanged
/// contents by handle instead of comparing their bytes (#379).
pub fn extract_render_data_cached(
    store: &SmartStore,
    cache: &mut TexturedGeometryCache,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    extract_cached(store, cache, false)
}

/// One frame through `cache`; `textured` chooses the mesh view.
// qual:allow(iosp) reason: "the cache drain and the remaining lane drain are one frame; splitting them would take the mesh log twice"
fn extract_cached(
    store: &SmartStore,
    cache: &mut TexturedGeometryCache,
    textured: bool,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    let geometry_changed = cache.begin_frame(store);
    let (upload, stats) = extract_with_stats(store, textured, Some(cache));
    let mut changes = ComponentChanges {
        ids: Vec::new(),
        exhaustive: false,
    };
    take_pose_changes::<TransformDesc>(store, &mut changes);
    take_pose_changes::<GlobalTransform>(store, &mut changes);
    for lane in [
        content_changed::<MaterialDesc>(store),
        content_changed::<MaterialImages>(store),
        content_changed::<ornis_core::Surface>(store),
        content_changed::<SkinnedMesh>(store),
    ] {
        changes.exhaustive |= lane;
    }
    // Mesh, attributes and the attribute marker were drained by the cache.
    changes.exhaustive |= geometry_changed;
    (upload, changes, stats)
}

// qual:allow(iosp) reason: "one frame drains every lane into a single change feed; splitting the fold would take each log twice"
fn extract_with_changes(
    store: &SmartStore,
    textured: bool,
) -> (FrameUpload, ComponentChanges, ExtractionStats) {
    let (upload, stats) = extract_with_stats(store, textured, None);
    let mut changes = ComponentChanges {
        ids: Vec::new(),
        exhaustive: false,
    };
    take_pose_changes::<TransformDesc>(store, &mut changes);
    take_pose_changes::<GlobalTransform>(store, &mut changes);
    for lane in [
        content_changed::<MeshDesc>(store),
        content_changed::<MaterialDesc>(store),
        content_changed::<MaterialImages>(store),
        content_changed::<ornis_core::Surface>(store),
        content_changed::<SkinnedMesh>(store),
        content_changed::<ornis_assets::scene::MeshAttributes>(store),
        content_changed::<UseMeshAttributes>(store),
    ] {
        changes.exhaustive |= lane;
    }
    (upload, changes, stats)
}

/// Why a textured view was not used and the source mesh was drawn instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexturedFallbackReason {
    /// The generated view no longer matches the source mesh.
    StaleView,
    /// Morph targets could not be remapped onto the split view.
    MorphMismatch,
    /// Tangent generation failed. The payload is the bake error.
    BakeFailed(ornis_assets::mesh_views::TangentBakeError),
}

/// Fallback counts split by [`TexturedFallbackReason`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TexturedFallbackCounts {
    /// Views rejected because the source mesh changed.
    pub stale_view: u32,
    /// Views whose morph targets did not remap.
    pub morph_mismatch: u32,
    /// Views whose tangent bake failed.
    pub bake_failed: u32,
}

impl TexturedFallbackCounts {
    /// Sum of the three reasons.
    pub const fn total(self) -> u32 {
        self.stale_view
            .saturating_add(self.morph_mismatch)
            .saturating_add(self.bake_failed)
    }
}

fn note_textured_fallback(stats: &mut ExtractionStats, reason: TexturedFallbackReason) {
    match reason {
        TexturedFallbackReason::StaleView => stats.fallback_reasons.stale_view += 1,
        TexturedFallbackReason::MorphMismatch => stats.fallback_reasons.morph_mismatch += 1,
        TexturedFallbackReason::BakeFailed(error) => {
            stats.fallback_reasons.bake_failed += 1;
            stats.bake_error = Some(error);
        }
    }
    stats.textured_fallbacks += 1;
}

/// Drains one pose lane's log into `merged`, keeping the entity handles
/// (see [`ComponentChanges`]).
fn take_pose_changes<T: 'static + Send + Sync>(store: &SmartStore, merged: &mut ComponentChanges) {
    let Some(lane) = store.read_lane::<T>() else {
        return;
    };
    lane.enable_change_tracking();
    let changes = lane.take_changes();
    merged.exhaustive |= changes.exhaustive;
    merged.ids.extend(changes.ids);
}

/// Whether one composition lane changed since the previous frame, or is
/// still reporting its enable-time exhaustive snapshot.
fn content_changed<T: 'static + Send + Sync>(store: &SmartStore) -> bool {
    let Some(lane) = store.read_lane::<T>() else {
        return false;
    };
    lane.enable_change_tracking();
    let changes = lane.take_changes();
    changes.exhaustive || !changes.ids.is_empty()
}
/// Layer of an entity's draws (`0..=15`), for masks such as a decal's
/// receiver mask or a camera's visibility mask. Absent means layer 0.
///
/// The layer rides in the material-id word
/// ([`MaterialIdx::with_layer`](crate::renderer::MaterialIdx::with_layer)): the
/// g-buffer stores it, and a pass that wants to exclude receivers (decals over
/// characters, say) tests it against a bitmask. A camera sees an object when
/// its [`CameraLayers`](ornis_assets::scene::CameraLayers) mask contains this
/// layer's bit, which is how a texture camera excludes the screen showing its
/// own output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderLayer(u8);

impl serde::Serialize for RenderLayer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

impl<'de> serde::Deserialize<'de> for RenderLayer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let index = <u8 as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(index).ok_or_else(|| {
            serde::de::Error::custom(format!("render layer {index} out of range (max 15)"))
        })
    }
}

impl RenderLayer {
    /// Highest valid layer index (four bits in the material id).
    pub const MAX: u8 = ornis_render_core::MAX_RENDER_LAYER;

    /// Layer `index`, `None` outside `0..=15`.
    pub const fn new(index: u8) -> Option<Self> {
        if index <= Self::MAX {
            Some(Self(index))
        } else {
            None
        }
    }

    /// Layer index (`0..=15`).
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Bit this layer sets in a receiver mask.
    pub const fn bit(self) -> u16 {
        1 << self.0
    }
}

/// Layer of `entity`, `0` when it carries no [`RenderLayer`].
fn entity_layer(
    layers: Option<&ornis_core::ComponentStore<RenderLayer>>,
    entity: ornis_core::Entity,
) -> u32 {
    layers
        .and_then(|lane| lane.get(entity))
        .map_or(0, |layer| u32::from(layer.index()))
}

/// Where a pending attached object's per-object record will be staged.
#[derive(Clone, Copy)]
enum AttachKind {
    /// Index into [`FrameUpload::instances`].
    Instance(u32),
    /// Index into [`FrameUpload::custom_meshes`].
    Custom(u32),
}

/// One renderable hanging under a node of a GPU-IK root: the root entry and
/// node record it belongs to, the object-local correction from the node down
/// (`inverse(node_global) · instance_model`), and where its instance record
/// lands.
struct PendingAttach {
    root: Entity,
    node: Entity,
    correction: Mat4,
    target: Entity,
    kind: AttachKind,
}

/// Records `entity` as a pending attached object when it hangs under a node
/// of a GPU-IK root. A no-op with no node owner (the common frame) or for an
/// entity that is not attached.
///
/// `instance_model` is the per-object model the extraction would draw; the
/// correction `inverse(node_global) · instance_model` isolates the part below
/// the node, so the GPU places it from the solved node without reading the
/// post-IK pose back.
fn record_pending_attach(
    entity: Entity,
    kind: AttachKind,
    instance_model: Mat4,
    node_owner: &std::collections::HashMap<Entity, Entity>,
    parents: Option<&ornis_core::ComponentStore<ornis_core::ChildOf>>,
    globals: Option<&ornis_core::ComponentStore<GlobalTransform>>,
    out: &mut Vec<PendingAttach>,
) {
    if node_owner.is_empty() {
        return;
    }
    let Some(parents) = parents else {
        return;
    };
    if node_owner.contains_key(&entity) {
        return;
    }
    // First ancestor owned by a GPU-IK root; bounded like every hierarchy
    // walk.
    let mut node = None;
    let mut current = entity;
    let mut steps = 0usize;
    while let Some(link) = parents.get(current) {
        steps += 1;
        if steps > ornis_core::HIERARCHY_WALK_LIMIT {
            return;
        }
        current = link.parent();
        if let Some(&root) = node_owner.get(&current) {
            node = Some((root, current));
            break;
        }
    }
    let Some((root, node)) = node else {
        return;
    };
    let Some(node_global) = globals
        .and_then(|lane| lane.get(node))
        .map(|global| global.to_mat4())
    else {
        return;
    };
    // A degenerate node matrix has no usable inverse: the correction would be
    // non-finite and poison the attached object's per-object record. The
    // object keeps its CPU-staged matrix instead (the CPU reference pose is
    // still correct).
    let determinant = node_global.determinant();
    if !determinant.is_finite() || determinant.abs() < DEGENERATE_DETERMINANT {
        return;
    }
    let correction = node_global.inverse() * instance_model;
    if !correction.is_finite() {
        return;
    }
    out.push(PendingAttach {
        root,
        node,
        correction,
        target: entity,
        kind,
    });
}

/// Extracts complete renderable entities from the ECS store, counting
/// every skip.
///
/// Entities missing mesh, material, or a pose are skipped
/// ([`ExtractionStats::skipped_incomplete`]). A pose is
/// [`GlobalTransform`] when that component is present, otherwise
/// [`TransformDesc`]. Dense [`TransformDesc`] lane order is the
/// deterministic extraction order; [`GlobalTransform`] entities with no
/// desc follow it. Identical [`MaterialDesc`], image and map-factor
/// values share one [`FrameUpload::materials`] entry (see
/// `deduped_material_index`), so `materials.len()` is the number of
/// *distinct* materials, not entities. A [`ornis_core::Surface`] on the
/// entity is applied after that conversion and is part of the dedup key.
///
/// Entities carrying the [`SkinnedMesh`] lane never take the classic paths
/// below: GPU-staged skins land in `custom_meshes` with
/// [`SkinningMode::Gpu`], bind-pose `vertices` plus staged influences
/// ([`MeshPose::Bind`]) and the joint palette (see
/// [`CustomMeshEntry::joint_palette`]); the [`SkinningMode::Cpu`]
/// fallback keeps the skin-system output buffers (`skinned_positions` /
/// `skinned_normals`, world space, [`MeshPose::Skinned`]) on the classic
/// path, and `IDENTITY` matrices either way (design §2.3). Because the
/// previous CPU-skinned vertex positions are not retained, those entries
/// set [`CustomMeshEntry::motion_valid`] to [`MotionValidity::Invalid`] so
/// the resolve skips temporal history for those pixels.
/// Inconsistent lane arrays skip the entity with
/// [`ExtractionStats::skipped_bad_skin`] — even when its classic soup
/// would decode, a claimed skin must not silently render unskinned.
pub fn extract_render_data_with_stats(store: &SmartStore) -> (FrameUpload, ExtractionStats) {
    extract_with_stats(store, false, None)
}

/// Per-root GPU-IK records of one extraction walk, indexed by root slot.
///
/// Each skeleton root is admitted once and shared by every mesh of the root;
/// `entry` is `None` until the first mesh asks for it and `Some(None)` when
/// the root was asked and has no GPU entry. `members` pairs each admitted
/// root with the custom mesh indices that reference it.
#[derive(Default)]
struct IkRootTable {
    slots: Vec<u32>,
    roots: Vec<IkRootState>,
    members: Vec<(u32, u32)>,
}

struct IkRootState {
    root: Entity,
    entry: Option<Option<crate::ik::Shared<crate::ik::IkEntry>>>,
}

impl IkRootTable {
    /// Admission slot of `root`: `None` until a mesh asks for it.
    fn entry(
        &mut self,
        root: Entity,
    ) -> &mut Option<Option<crate::ik::Shared<crate::ik::IkEntry>>> {
        let id = root.entity_id().index();
        if self.slots.len() <= id {
            self.slots.resize(id + 1, u32::MAX);
        }
        let slot = &mut self.slots[id];
        let index = if *slot == u32::MAX || self.roots[*slot as usize].root != root {
            let index = self.roots.len() as u32;
            self.roots.push(IkRootState { root, entry: None });
            *slot = index;
            index
        } else {
            *slot
        };
        &mut self.roots[index as usize].entry
    }

    /// Admitted entry of `root`, once a mesh has asked for it.
    fn computed_mut(
        &mut self,
        root: Entity,
    ) -> Option<&mut Option<crate::ik::Shared<crate::ik::IkEntry>>> {
        let index = *self.slots.get(root.entity_id().index())?;
        let state = self.roots.get_mut(index as usize)?;
        (state.root == root).then_some(state.entry.as_mut())?
    }

    /// Records that custom mesh `member` references `root`'s entry.
    fn add_member(&mut self, root: Entity, member: usize) {
        let id = root.entity_id().index();
        let Some(&index) = self.slots.get(id) else {
            return;
        };
        if index != u32::MAX {
            self.members.push((index, member as u32));
        }
    }
}

/// Joint offsets of the packed sample scene, indexed by entity slot.
///
/// A dense slot lookup keeps the per-mesh query hash- and allocation-free:
/// the scene lists one slice per admitted root in dispatch order.
struct SampleOffsets {
    slots: Vec<Option<(u32, u32)>>,
}

impl SampleOffsets {
    fn from_scene(scene: &ornis_animation::SampleScene) -> Self {
        let max = scene
            .slices
            .iter()
            .map(|slice| slice.root.entity_id().index())
            .max()
            .unwrap_or(0);
        let mut slots = vec![None; max.saturating_add(1)];
        for slice in scene.slices.iter() {
            if let Some(slot) = slots.get_mut(slice.root.entity_id().index()) {
                *slot = Some((slice.root.generation(), slice.joint_offset));
            }
        }
        Self { slots }
    }

    fn get(&self, root: Entity) -> Option<u32> {
        self.slots
            .get(root.entity_id().index())
            .and_then(|slot| *slot)
            .filter(|(generation, _)| *generation == root.generation())
            .map(|(_, offset)| offset)
    }
}

/// Empty morph-target list shared by every mesh without morphs: one
/// allocation for the whole process instead of one per mesh and frame.
fn shared_morph_targets(targets: &[MorphTarget]) -> std::sync::Arc<[MorphTarget]> {
    static EMPTY: std::sync::OnceLock<std::sync::Arc<[MorphTarget]>> = std::sync::OnceLock::new();
    if targets.is_empty() {
        return std::sync::Arc::clone(EMPTY.get_or_init(|| std::sync::Arc::from([])));
    }
    targets.to_vec().into()
}

// qual:allow(iosp) reason: "one walk builds the upload and the skip counts; the textured flag only chooses the mesh view"
// qual:allow(dry, boilerplate) reason: "the upload struct is filled field by field from the entity lanes"
fn extract_with_stats(
    store: &SmartStore,
    textured: bool,
    mut geometry: Option<&mut TexturedGeometryCache>,
) -> (FrameUpload, ExtractionStats) {
    let mut extracted = FrameUpload::default();
    let mut stats = ExtractionStats::default();
    let materials_guard = store.read_lane::<MaterialDesc>();
    let images_guard = store.read_lane::<MaterialImages>();
    let layers_guard = store.read_lane::<RenderLayer>();
    // Parallel to `extracted.materials`: borrowed source data for exact
    // (`PartialEq`) dedup without another copy of image bytes. Linear scan is
    // fine — frames hold tens of distinct materials, not thousands. One list
    // per frame: the decals and the renderable walk below append to the same
    // material table, so a shared list keeps their indices consistent.
    let mut seen = Vec::new();
    // Decals are their own lane: a scene with only decals has no posed
    // renderable, so this must run before the early return below. A decal
    // entity's material images (when present) join the material table.
    extracted.decals = extract_decals(
        store,
        materials_guard.as_deref(),
        images_guard.as_deref(),
        &mut extracted,
        &mut seen,
        &mut stats,
    );
    extract_emitters(store, &mut extracted);
    let order = posed_entities(store);
    if order.is_empty() {
        return end_frame(extracted, stats, geometry);
    }
    let transforms = store.read_lane::<TransformDesc>();
    let globals = store.read_lane::<GlobalTransform>();
    let Some(meshes) = store.read_lane::<MeshDesc>() else {
        return end_frame(extracted, stats, geometry);
    };
    let Some(materials) = materials_guard.as_deref() else {
        return end_frame(extracted, stats, geometry);
    };
    let skinned = store.read_lane::<SkinnedMesh>();
    bind_cache::retain_live(skinned.as_deref());
    let surfaces = store.read_lane::<ornis_core::Surface>();
    let material_images = images_guard.as_deref();
    let mesh_attributes = store.read_lane::<ornis_assets::scene::MeshAttributes>();
    let use_mesh_attributes = store.read_lane::<UseMeshAttributes>();

    // Per-frame Custom soup conversion cache: identical soups convert
    // once (see `mesh_upload::SoupCache`). Staging is reserved once from
    // the lane length (capped): the map grows at most once per frame and
    // `custom_meshes` amortizes its pushes the same way.
    /// Cap on per-frame Custom soup cache entries (amortized staging).
    const SOUP_CACHE_CAP: usize = 4096;
    /// Cap on reserved custom-mesh upload slots per frame: `posed_entities`
    /// includes joints, instances and entities without a mesh.
    const CUSTOM_MESH_RESERVE: usize = 256;
    let lane_len = order.len();
    let mut soup_cache = SoupCache::new();
    let mut soup_reserved = false;
    // One GPU-IK record per skeleton root: every mesh of the root shares it
    // (the pass solves once and writes every mesh's palette slot). The entry
    // is finalized after the walk, when the attached objects' slots are
    // known; the table remembers which custom entries reference it.
    let mut ik_roots = IkRootTable::default();
    // Attached objects under node-bound joints (#532): the node owner map is
    // built from the published GPU-IK poses, the plans are resolved after the
    // walk (custom slots follow every sphere instance).
    let ik_poses = store.read_lane::<IkLocalPose>();
    let node_locals = store.read_lane::<ornis_core::Transform>();
    let hierarchy_parents = store.read_lane::<ornis_core::ChildOf>();
    let mut node_owner: std::collections::HashMap<Entity, Entity> =
        std::collections::HashMap::new();
    if let Some(poses) = ik_poses.as_deref() {
        for (&root, pose) in poses.entities.iter().zip(poses.data.iter()) {
            for track in &pose.nodes {
                if node_locals
                    .as_ref()
                    .is_some_and(|lane| lane.get(track.node).is_some())
                {
                    node_owner.entry(track.node).or_insert(root);
                }
            }
        }
    }
    let mut pending_attaches: Vec<PendingAttach> = Vec::new();
    // Bound the reserve: most posed entities are joints, instances or
    // entities without a custom mesh, and `FrameUpload` is rebuilt each frame.
    extracted
        .custom_meshes
        .reserve(lane_len.min(CUSTOM_MESH_RESERVE));
    // Pack before the mesh walk so each IK entry is marked once, instead of
    // scanning every mesh again after the walk.
    extracted.sample = ornis_animation::pack_sample_scene_for_extract(store);
    let sample_offsets = SampleOffsets::from_scene(&extracted.sample);
    let sampled_lanes = ik_reuse::SampledLanes::read(store);
    sampled_lanes.retain_live();
    for entity in order {
        let Some(mesh) = meshes.get(entity) else {
            stats.skipped_incomplete += 1;
            continue;
        };
        let Some(material) = materials.get(entity) else {
            stats.skipped_incomplete += 1;
            continue;
        };
        // Skin path first: a `SkinnedMesh` lane claims the entity for the
        // pre-skinned world-space payload (any `MeshDesc` variant — the
        // lane's own bind arrays are authoritative, the desc only keeps
        // the completeness triple). Lane defects skip with the skin
        // counter; the classic soup below never runs for claimed entities.
        // Phase D: the joint palette stages alongside (GPU mode) whenever
        // the skeleton validates — otherwise the CPU fallback (same
        // vertices, no palette).
        if let Some(skin) = skinned.as_ref().and_then(|lane| lane.get(entity)) {
            let material_index = deduped_material_index(
                &mut extracted,
                &mut seen,
                material,
                surfaces.as_ref().and_then(|lane| lane.get(entity)).copied(),
                material_images.as_ref().and_then(|lane| lane.get(entity)),
                entity_layer(layers_guard.as_deref(), entity),
                &mut stats,
            );
            let sample_offset = sample_offsets.get(skin.skeleton);
            let ready_skeleton = sampled_lanes.palette_ready(skin);
            let palette_fits = ready_skeleton.is_some();
            let ik_gpu = palette_fits
                && ik_roots
                    .entry(skin.skeleton)
                    .get_or_insert_with(|| {
                        if let Some(offset) = sample_offset
                            && let Some(skeleton) = ready_skeleton
                            && let Some(entry) = ik_reuse::reuse_sampled(
                                &sampled_lanes,
                                skeleton,
                                skin.skeleton,
                                offset,
                            )
                        {
                            return Some(entry);
                        }
                        gpu_ik_entry(store, skin, palette_fits, sample_offset.is_some())
                    })
                    .is_some();
            if ik_gpu
                && let Some(offset) = sample_offset
                && let Some(Some(entry)) = ik_roots.computed_mut(skin.skeleton)
                && (!entry.sample_from_gpu || entry.sample_joint_offset != offset)
            {
                let entry = crate::ik::Shared::make_mut(entry);
                entry.sample_from_gpu = true;
                entry.sample_joint_offset = offset;
                ik_reuse::stamp_sample(skin.skeleton, offset);
            }
            let (skinning, joint_palette) = if ik_gpu {
                // The palette slot is produced by the IK compute pass, so
                // the host stages no joint bytes from `JointPose`.
                (SkinningMode::Gpu, None)
            } else {
                match gpu_joint_palette(store, skin) {
                    Some(palette) => (SkinningMode::Gpu, Some(palette)),
                    None => (SkinningMode::Cpu, None),
                }
            };
            // GPU entries carry bind-pose rows for the skinned vertex
            // stage (one-line switch now that the draw path binds the
            // palette); CPU entries and every fallback keep the
            // pre-skinned rows on the classic path, pixel-identical.
            let (vertices, indices, pose) = match skinning {
                SkinningMode::Gpu => {
                    let Some((vertices, indices, influences)) = bind_cache::bind_pose(entity, skin)
                    else {
                        stats.skipped_bad_skin += 1;
                        continue;
                    };
                    (vertices, indices, MeshPose::Bind(influences))
                }
                SkinningMode::Cpu => {
                    let Some((vertices, indices)) = skinned_entry(skin) else {
                        stats.skipped_bad_skin += 1;
                        continue;
                    };
                    (vertices.into(), indices.into(), MeshPose::Skinned)
                }
            };
            // Morphs run as a compute pre-pass over the **bind pose**, so only
            // an entry whose rows are still un-morphed carries a record. The
            // CPU-blended skin path already had the morphs applied by
            // `skel_skin_cpu` (the skin system reads the same lane), and
            // morphing those world-space rows again would double the delta.
            let morph_targets = shared_morph_targets(&skin.morph_targets);
            let morph_stage =
                skinned_morph_stage(store, entity, &morph_targets, skinning, vertices.len());
            // A GPU-IK entry has no host palette to reproject from: its
            // previous palette lives only on the GPU, so temporal history
            // stays invalid in this version (the pass draws the current pose).
            let motion_valid = if ik_gpu {
                MotionValidity::Invalid
            } else {
                skin_motion_validity(skinning)
            };
            let member = extracted.custom_meshes.len();
            // A skinned mesh attached under a node follows the node's GPU
            // solve through its palette: the correction (identity instance)
            // is the node's GPU-vs-CPU delta, and the attach pass composes it
            // into the skeleton's palette after every solve (#563).
            record_pending_attach(
                entity,
                AttachKind::Custom(member as u32),
                Mat4::IDENTITY,
                &node_owner,
                hierarchy_parents.as_deref(),
                globals.as_deref(),
                &mut pending_attaches,
            );
            extracted.custom_meshes.push(CustomMeshEntry {
                entity,
                vertices,
                indices,
                instance: InstanceData {
                    model_matrix: Mat4::IDENTITY,
                    normal_matrix: Mat4::IDENTITY,
                    material_index,
                },
                motion_valid,
                skinning,
                joint_palette,
                // Filled after the walk, when the root entry is final.
                ik: None,
                pose,
                morph_targets,
                morph_stage,
                lod: CustomLod::Off,
            });
            if ik_gpu {
                ik_roots.add_member(skin.skeleton, member);
            }
            continue;
        }
        let Some((translation, rotation, scale)) = world_trs(
            globals.as_ref().and_then(|lane| lane.get(entity)),
            transforms.as_ref().and_then(|lane| lane.get(entity)),
        ) else {
            stats.skipped_incomplete += 1;
            continue;
        };
        // Per-entity Custom path: CPU-side vertices via the mesh_upload
        // bridge, deduplicated by soup hash within the frame (identical
        // soups convert once). An empty or invalid soup skips the entity —
        // no panic, no sphere stub, no invented collider (same honesty as
        // the physics TriMesh import, which has no sphere proxy).
        // Materials stay in lockstep with both instance lanes because
        // every push below goes through [`deduped_material_index`].
        if let Some((positions, indices)) = mesh.as_custom() {
            if !soup_reserved {
                soup_cache.reserve(lane_len.min(SOUP_CACHE_CAP));
                soup_reserved = true;
            }
            if positions.is_empty() || indices.is_empty() {
                stats.skipped_bad_custom += 1;
                continue;
            }
            let has_images = material_images
                .as_ref()
                .and_then(|lane| lane.get(entity))
                .is_some_and(images_have_textures);
            if let Some(cache) = geometry.as_mut()
                && let Some(soup) = cache.reuse(entity, has_images, &mut stats)
            {
                record_pending_attach(
                    entity,
                    AttachKind::Custom(extracted.custom_meshes.len() as u32),
                    Mat4::from_scale_rotation_translation(scale, rotation, translation),
                    &node_owner,
                    hierarchy_parents.as_deref(),
                    globals.as_deref(),
                    &mut pending_attaches,
                );
                push_static_custom(
                    &mut extracted,
                    &mut seen,
                    &mut stats,
                    store,
                    entity_layer(layers_guard.as_deref(), entity),
                    StaticCustom {
                        entity,
                        material,
                        surface: surfaces.as_ref().and_then(|lane| lane.get(entity)).copied(),
                        images: material_images.as_ref().and_then(|lane| lane.get(entity)),
                        translation,
                        rotation,
                        scale,
                        vertices: soup.vertices,
                        indices: soup.indices,
                        morph_targets: soup.morph_targets,
                    },
                );
                continue;
            }
            let explicitly_enabled = use_mesh_attributes
                .as_ref()
                .and_then(|lane| lane.get(entity))
                .is_some();
            let authored_attributes = mesh_attributes.as_ref().and_then(|lane| lane.get(entity));
            // Authored shading data (a normal lane or a splitting rule) is
            // honored without the opt-in marker: a glTF NORMAL must not be
            // dropped just because no texture asked for attributes. An
            // explicit `Smooth` without normals changes nothing, so it keeps
            // the legacy path (and its box-projected uvs).
            let carries_shading = authored_attributes.is_some_and(|attributes| {
                attributes.normals.is_some()
                    || matches!(
                        attributes.normal_mode,
                        ornis_assets::scene::NormalMode::Flat
                            | ornis_assets::scene::NormalMode::AutoSmooth { .. }
                    )
            });
            let attributes = (explicitly_enabled || (textured && has_images) || carries_shading)
                .then_some(authored_attributes)
                .flatten();
            let mut morph_targets = static_morph_targets(store, entity);
            // Morph deltas are indexed by source vertex while a split normal
            // mode rebuilds the vertex list: morphing entities keep the
            // topology and the topology-preserving rule.
            let normal_mode = attributes.map(|attributes| {
                if !morph_targets.is_empty() && attributes.normal_mode.splits_vertices() {
                    ornis_assets::scene::NormalMode::Imported
                } else {
                    attributes.normal_mode
                }
            });
            let mut fallback = None;
            let mut view_attributes = None;
            let mut selected_positions = positions;
            let mut selected_indices = indices;
            let mut ready = false;
            let validated = if textured
                && has_images
                && let Some(attributes) = attributes
                && let Some(views) = &attributes.mesh_views
            {
                match &views.textured {
                    ornis_assets::mesh_views::TexturedView::NotRequired => None,
                    ornis_assets::mesh_views::TexturedView::Ready(_) => {
                        ready = true;
                        views.validated_textured_view(positions, indices, attributes)
                    }
                    ornis_assets::mesh_views::TexturedView::Failed(error) => {
                        fallback = Some(TexturedFallbackReason::BakeFailed(*error));
                        note_textured_fallback(
                            &mut stats,
                            TexturedFallbackReason::BakeFailed(*error),
                        );
                        None
                    }
                }
            } else {
                None
            };
            if ready && let Some(views) = attributes.and_then(|item| item.mesh_views.as_ref()) {
                // The view supplies topology and tangent seams. A requested
                // rule that changes the normal lane (a splitting mode, or
                // `Smooth` discarding authored normals) still applies to it;
                // the default no-NORMAL `Smooth` keeps the view's resolved
                // normals, which were baked from the source topology.
                let view_mode = match normal_mode {
                    Some(mode) if mode.splits_vertices() => mode,
                    Some(ornis_assets::scene::NormalMode::Smooth)
                        if attributes.is_some_and(|item| item.normals.is_some()) =>
                    {
                        ornis_assets::scene::NormalMode::Smooth
                    }
                    _ => ornis_assets::scene::NormalMode::Imported,
                };
                match validated.as_ref().map(std::borrow::Cow::as_ref) {
                    Some(view) => match remap_textured_morphs(&morph_targets, views, view) {
                        Some(remapped) => {
                            morph_targets = remapped;
                            selected_positions = &view.positions;
                            selected_indices = &view.indices;
                            view_attributes = Some(ornis_assets::scene::MeshAttributes {
                                normal_mode: view_mode,
                                normals: view.normals.clone(),
                                uvs: view.uvs.clone(),
                                tangents: view.tangents.clone(),
                                mesh_views: None,
                                lods: None,
                            });
                        }
                        None => {
                            fallback = Some(TexturedFallbackReason::MorphMismatch);
                            note_textured_fallback(
                                &mut stats,
                                TexturedFallbackReason::MorphMismatch,
                            );
                        }
                    },
                    None => {
                        fallback = Some(TexturedFallbackReason::StaleView);
                        note_textured_fallback(&mut stats, TexturedFallbackReason::StaleView);
                    }
                }
            }
            let converted = match (view_attributes.as_ref(), attributes) {
                // The textured view already carries final per-split-vertex
                // lanes, so its own `Imported` mode is the right rule.
                (Some(view), _) => soup_cache.get_or_convert_with_attributes(
                    selected_positions,
                    selected_indices,
                    view,
                ),
                (None, Some(attributes)) => soup_cache.get_or_convert_with_mode(
                    selected_positions,
                    selected_indices,
                    attributes,
                    normal_mode.unwrap_or(attributes.normal_mode),
                ),
                (None, None) => soup_cache.get_or_convert(selected_positions, selected_indices),
            };
            let Ok(((vertices, soup_indices), outcome)) = converted else {
                stats.skipped_bad_custom += 1;
                continue;
            };
            match outcome {
                UploadCache::Hit => {
                    stats.custom_cache_hits = stats.custom_cache_hits.saturating_add(1);
                }
                UploadCache::Miss => {
                    stats.custom_cache_misses = stats.custom_cache_misses.saturating_add(1);
                }
            }
            let vertices: std::sync::Arc<[crate::mesh::Vertex]> = vertices.into();
            let soup_indices: std::sync::Arc<[u32]> = soup_indices.into();
            let morph_targets: std::sync::Arc<[MorphTarget]> = morph_targets.into();
            if let Some(cache) = geometry.as_mut() {
                cache.store(
                    entity,
                    &geometry_cache::StoredSoup {
                        vertices: &vertices,
                        indices: &soup_indices,
                        morph_targets: &morph_targets,
                        fallback,
                        had_images: has_images,
                    },
                );
            }
            record_pending_attach(
                entity,
                AttachKind::Custom(extracted.custom_meshes.len() as u32),
                Mat4::from_scale_rotation_translation(scale, rotation, translation),
                &node_owner,
                hierarchy_parents.as_deref(),
                globals.as_deref(),
                &mut pending_attaches,
            );
            push_static_custom(
                &mut extracted,
                &mut seen,
                &mut stats,
                store,
                entity_layer(layers_guard.as_deref(), entity),
                StaticCustom {
                    entity,
                    material,
                    surface: surfaces.as_ref().and_then(|lane| lane.get(entity)).copied(),
                    images: material_images.as_ref().and_then(|lane| lane.get(entity)),
                    translation,
                    rotation,
                    scale,
                    vertices,
                    indices: soup_indices,
                    morph_targets,
                },
            );
            continue;
        }
        // Shared procedural batch: every non-Custom primitive lands in
        // `instances` (drawn with its shared unit mesh — the primitive's
        // size is baked into the model scale, exactly like the sphere's
        // radius). Only spheres feed the shared tessellation maximum.
        let size_scale = match mesh {
            MeshDesc::Sphere {
                radius,
                segments,
                rings,
            } => {
                extracted.mesh_params.0 = extracted.mesh_params.0.max(*segments);
                extracted.mesh_params.1 = extracted.mesh_params.1.max(*rings);
                scale * radius.get()
            }
            MeshDesc::Box { size } => scale * Vec3::from_array(size.map(PositiveF32::get)),
            MeshDesc::Plane { size } => {
                Vec3::new(scale[0] * size[0].get(), scale[1], scale[2] * size[1].get())
            }
            MeshDesc::Quad { size } => {
                Vec3::new(scale[0] * size[0].get(), scale[1] * size[1].get(), scale[2])
            }
            MeshDesc::Cylinder { radius, height, .. } => Vec3::new(
                scale[0] * radius.get(),
                scale[1] * height.get(),
                scale[2] * radius.get(),
            ),
            // `as_custom` above handles every `Custom`; this arm is only
            // the match-exhaustiveness fallback (never a stub).
            MeshDesc::Custom { .. } => {
                stats.skipped_unknown_mesh += 1;
                continue;
            }
        };
        let model = Mat4::from_scale_rotation_translation(size_scale, rotation, translation);
        let material_index = deduped_material_index(
            &mut extracted,
            &mut seen,
            material,
            surfaces.as_ref().and_then(|lane| lane.get(entity)).copied(),
            material_images.as_ref().and_then(|lane| lane.get(entity)),
            entity_layer(layers_guard.as_deref(), entity),
            &mut stats,
        );
        record_pending_attach(
            entity,
            AttachKind::Instance(extracted.instances.len() as u32),
            model,
            &node_owner,
            hierarchy_parents.as_deref(),
            globals.as_deref(),
            &mut pending_attaches,
        );
        extracted.instances.push(InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index,
        });
        extracted.instance_entities.push(entity);
    }
    finalize_ik_entries(&mut extracted, &mut ik_roots, &pending_attaches);
    end_frame(extracted, stats, geometry)
}

/// Appends the attached objects' records to every admitted GPU-IK entry and
/// publishes the shared entries to their custom meshes.
///
/// The per-object slots are provisional for custom entries (they follow the
/// sphere instances and the staged custom order); staging patches them before
/// the node buffer is uploaded (see
/// [`IkEntry::attach_targets`](crate::ik::IkEntry::attach_targets)).
fn finalize_ik_entries(
    extracted: &mut FrameUpload,
    ik_roots: &mut IkRootTable,
    attaches: &[PendingAttach],
) {
    use ornis_animation::{
        IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET, IK_NODE_WORDS,
    };
    let custom_base = extracted.instances.len() as u32;
    for state in ik_roots.roots.iter_mut() {
        let root = state.root;
        let Some(Some(shared)) = state.entry.as_mut() else {
            continue;
        };
        if shared.nodes.is_empty() && shared.attach_targets.is_empty() {
            continue;
        }
        let entry = crate::ik::Shared::make_mut(shared);
        let node_offset = entry.roots[crate::ik::META_NODE_OFFSET as usize];
        let node_count = entry.nodes.len() / IK_NODE_WORDS as usize;
        for node in 0..node_count {
            let record = node * IK_NODE_WORDS as usize;
            let first = entry.nodes.len();
            let node_entity = entry.node_entities.get(node).copied();
            for plan in attaches
                .iter()
                .filter(|plan| plan.root == root && Some(plan.node) == node_entity)
            {
                let slot = match plan.kind {
                    AttachKind::Instance(slot) => slot,
                    AttachKind::Custom(index) => custom_base + index,
                };
                let attach = IkAttachGpu {
                    instance_slot: slot,
                    // Palette fields are filled at staging, when the final
                    // palette slot of a skinned target is known.
                    palette_slot: 0,
                    palette_joints: 0,
                    _pad: 0,
                    local: plan.correction.to_cols_array_2d(),
                };
                entry
                    .nodes
                    .extend_from_slice(bytemuck::cast_slice(std::slice::from_ref(&attach)));
                entry.attach_targets.push(plan.target);
            }
            let count = (entry.nodes.len() - first) / IK_ATTACH_WORDS as usize;
            // The node record stores an absolute scratch word offset: the
            // node block starts at `node_offset` in the scratch.
            entry.nodes[record + IK_NODE_ATTACH_OFFSET as usize] = node_offset + first as u32;
            entry.nodes[record + IK_NODE_ATTACH_COUNT as usize] = count as u32;
        }
        entry.roots[crate::ik::META_ATTACH_COUNT as usize] = entry.attach_targets.len() as u32;
        entry.scratch_words =
            entry.roots[crate::ik::META_NODE_OFFSET as usize] + entry.nodes.len() as u32;
    }
    for &(root_index, member) in &ik_roots.members {
        if let Some(Some(shared)) = ik_roots.roots[root_index as usize].entry.as_ref() {
            extracted.custom_meshes[member as usize].ik = Some(crate::ik::Shared::clone(shared));
        }
    }
}

/// One static custom entry: its pose, material key and converted soup.
struct StaticCustom<'a> {
    entity: Entity,
    material: &'a MaterialDesc,
    surface: Option<ornis_core::Surface>,
    images: Option<&'a MaterialImages>,
    translation: Vec3,
    rotation: glam::Quat,
    scale: Vec3,
    vertices: std::sync::Arc<[crate::mesh::Vertex]>,
    indices: std::sync::Arc<[u32]>,
    morph_targets: std::sync::Arc<[MorphTarget]>,
}

/// The authored detail levels of `entity`'s mesh (`MeshAttributes::lods`):
/// a clone of the shared handle, not of the soups.
fn authored_lods(
    store: &SmartStore,
    entity: Entity,
) -> Option<ornis_assets::mesh_lod::AuthoredLods> {
    store
        .read_lane::<ornis_assets::scene::MeshAttributes>()
        .and_then(|lane| {
            lane.get(entity)
                .and_then(|attributes| attributes.lods.clone())
        })
}

// qual:allow(srp, max_parameters=6) reason: "the upload, the dedup list, the counters, the store, the receiver layer and the entity's custom mesh"
fn push_static_custom<'a>(
    extracted: &mut FrameUpload,
    seen: &mut Vec<materials::MaterialKey<'a>>,
    stats: &mut ExtractionStats,
    store: &SmartStore,
    layer: u32,
    custom: StaticCustom<'a>,
) {
    let StaticCustom {
        entity,
        material,
        surface,
        images,
        translation,
        rotation,
        scale,
        vertices,
        indices,
        morph_targets,
    } = custom;
    let model = Mat4::from_scale_rotation_translation(scale, rotation, translation);
    let material_index =
        deduped_material_index(extracted, seen, material, surface, images, layer, stats);
    let morph_stage = stage_morphs(store, entity, &morph_targets, vertices.len());
    // Morphs move the rows the levels would be simplified from: no levels.
    let lod = match authored_lods(store, entity) {
        _ if !morph_targets.is_empty() => CustomLod::Off,
        Some(lods) => CustomLod::Authored(lods),
        None => CustomLod::Generate,
    };
    extracted.custom_meshes.push(CustomMeshEntry {
        entity,
        vertices,
        indices,
        instance: InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index,
        },
        // Static custom geometry can reuse previous transforms.
        motion_valid: MotionValidity::Valid,
        // Classic soup path: bind-pose geometry, never pre-skinned.
        skinning: SkinningMode::Cpu,
        joint_palette: None,
        ik: None,
        pose: MeshPose::Skinned,
        morph_targets,
        morph_stage,
        lod,
    });
}

fn end_frame(
    extracted: FrameUpload,
    stats: ExtractionStats,
    geometry: Option<&mut TexturedGeometryCache>,
) -> (FrameUpload, ExtractionStats) {
    if let Some(cache) = geometry {
        cache.finish_frame();
    }
    (extracted, stats)
}
/// Maximum sphere tessellation over complete renderable entities — the
/// GPU mesh re-create criterion (X2, Extract-free).
///
/// The same canon as [`extract_render_data`]: entities missing mesh,
/// material, or a pose ([`GlobalTransform`] or [`TransformDesc`]) are
/// skipped (even for the maximum), and the result never falls below the
/// `FrameUpload::default` floor (32, 24). Iterator form: the lane walk
/// lives in closures (the sanctioned lenient form, `rustqual.toml`).
pub fn max_mesh_params(store: &SmartStore) -> (u32, u32) {
    let order = posed_entities(store);
    if order.is_empty() {
        return DEFAULT_MESH_PARAMS;
    }
    let Some(meshes) = store.read_lane::<MeshDesc>() else {
        return DEFAULT_MESH_PARAMS;
    };
    let Some(materials) = store.read_lane::<MaterialDesc>() else {
        return DEFAULT_MESH_PARAMS;
    };
    order
        .iter()
        // Complete entities only: pose plus mesh and material.
        .filter(|&&entity| meshes.get(entity).is_some() && materials.get(entity).is_some())
        .filter_map(|&entity| meshes.get(entity))
        .fold(DEFAULT_MESH_PARAMS, |params, mesh| match mesh {
            MeshDesc::Sphere {
                segments, rings, ..
            } => (params.0.max(*segments), params.1.max(*rings)),
            // Custom soups don't feed the shared sphere tessellation.
            MeshDesc::Custom { .. } => params,
            // Other procedural variants don't feed it either.
            MeshDesc::Box { .. }
            | MeshDesc::Plane { .. }
            | MeshDesc::Quad { .. }
            | MeshDesc::Cylinder { .. } => params,
        })
}
fn insert_scene_entities(engine: &mut Engine, scene: &Scene) -> Vec<Entity> {
    let Some(store) = engine.world_mut().store_mut() else {
        return Vec::new();
    };
    // Environment entities (ADR 0002) carry no render data: the lighting
    // comes from the `RenderLights` resource, so they are not spawned here
    // (and must not become default unit spheres). The authored view is the
    // one filter point shared with every other consumer.
    let entities: Vec<_> = scene.scene_entities().collect();
    let mut handles = Vec::with_capacity(entities.len());
    for entity in entities {
        let handle = store.create_entity();
        store.insert(handle, entity.transform.clone());
        store.insert(handle, entity.mesh.clone());
        store.insert(handle, entity.material.clone());
        if let Some(attributes) = &entity.mesh_attributes {
            store.insert(handle, attributes.clone());
        }
        if let Some(images) = &entity.material_images {
            store.insert(handle, images.clone());
        }
        handles.push(handle);
    }
    handles
}
fn remap_textured_morphs(
    current: &[MorphTarget],
    views: &ornis_assets::mesh_views::ImportedMeshViews,
    view: &ornis_assets::mesh_views::ImportedMeshView,
) -> Option<Vec<MorphTarget>> {
    if current.is_empty() {
        return Some(Vec::new());
    }
    if current.len() != views.original.morph_targets.len()
        || !current
            .iter()
            .zip(&views.original.morph_targets)
            .all(|(a, b)| {
                a.positions == b.positions && a.normals == b.normals && a.tangents == b.tangents
            })
    {
        return None;
    }
    Some(
        current
            .iter()
            .zip(&view.morph_targets)
            .map(|(target, mapped)| MorphTarget {
                positions: mapped.positions.clone(),
                normals: mapped.normals.clone(),
                tangents: mapped.tangents.clone(),
                name: target.name.clone(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::test_util::push_test_entity;
    use super::test_util::test_material;
    use super::test_util::test_quad;
    use super::test_util::test_sphere;
    use super::*;
    use ornis_assets::scene::MaterialDesc;
    use ornis_assets::scene::MeshDesc;
    use ornis_assets::scene::TransformDesc;
    use ornis_core::Engine;
    use ornis_core::units::Clamped01;

    /// The change feed: the first call is exhaustive (tracking was just
    /// enabled, writes from before it are not logged), a transform write
    /// after that names exactly its entity, and an idle frame reports
    /// nothing at all.
    #[test]
    fn change_feed_names_transform_writes() {
        let mut engine = Engine::new();
        let entity = {
            let store = engine.world_mut().store_mut().expect("store");
            let entity = store.create_entity();
            store.insert(entity, TransformDesc::IDENTITY);
            store.insert(entity, test_sphere());
            store.insert(entity, test_material());
            entity
        };
        let feed = |engine: &Engine| {
            extract_render_data_with_changes(engine.world().store().expect("store")).1
        };

        let first = feed(&engine);
        assert!(
            first.exhaustive,
            "the first feed after enabling tracking must be exhaustive"
        );

        let idle = feed(&engine);
        assert!(
            !idle.exhaustive && idle.ids.is_empty(),
            "nothing was written"
        );

        engine
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, TransformDesc::from_translation(glam::Vec3::X));
        let moved = feed(&engine);
        assert!(
            !moved.exhaustive,
            "a transform write is a delta, not a rebuild"
        );
        assert_eq!(moved.ids, vec![entity]);
    }

    /// A material write rides a composition lane: the feed goes exhaustive
    /// even though no transform changed, because the material table the
    /// record indices point into may have been reordered.
    #[test]
    fn change_feed_escalates_a_material_write() {
        let mut engine = Engine::new();
        let entity = {
            let store = engine.world_mut().store_mut().expect("store");
            let entity = store.create_entity();
            store.insert(entity, TransformDesc::IDENTITY);
            store.insert(entity, test_sphere());
            store.insert(entity, test_material());
            entity
        };
        let _ = extract_render_data_with_changes(engine.world().store().expect("store"));

        engine.world_mut().store_mut().expect("store").insert(
            entity,
            MaterialDesc::Metal {
                base_color: [0.1, 0.9, 0.3],
                roughness: Clamped01::new(0.2),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(1.0),
            },
        );
        let changed = extract_render_data_with_changes(engine.world().store().expect("store")).1;
        assert!(
            changed.exhaustive,
            "a composition-lane write forces a full record rebuild"
        );
    }

    #[test]
    fn image_change_updates_material_table_and_change_feed() {
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        store.insert(entity, test_sphere());
        store.insert(entity, test_material());
        let (upload, _) = extract_render_data_with_changes(&store);
        assert_eq!(upload.material_images, vec![None]);
        let images = MaterialImages {
            normal_scale: 0.25,
            ..Default::default()
        };
        store.insert(entity, images.clone());
        let (upload, changes) = extract_render_data_with_changes(&store);
        assert!(changes.exhaustive);
        assert_eq!(upload.material_images, vec![Some(images)]);
    }

    #[test]
    fn custom_mesh_reserve_is_capped_for_posed_entities() {
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        store.insert(entity, test_sphere());
        store.insert(entity, test_material());
        for _ in 0..512 {
            let posed = store.create_entity();
            store.insert(posed, TransformDesc::IDENTITY);
        }
        let extracted = extract_render_data(&store);
        assert_eq!(extracted.instances.len(), 1);
        assert!(
            extracted.custom_meshes.capacity() <= 256,
            "the reserve must not scale with posed entities that have no custom mesh"
        );
    }

    #[test]
    fn skin_motion_validity_requires_gpu_history() {
        assert_eq!(
            skin_motion_validity(SkinningMode::Gpu),
            MotionValidity::Valid
        );
        assert_eq!(
            skin_motion_validity(SkinningMode::Cpu),
            MotionValidity::Invalid
        );
    }

    #[test]
    fn extraction_uses_global_transform_not_the_local_desc() {
        use ornis_core::{SmartStore, Transform, propagate_transforms, set_parent};
        let mut store = SmartStore::new();
        let parent = store.create_entity();
        let child = store.create_entity();
        store.insert(
            parent,
            Transform::from_translation(glam::Vec3::new(10.0, 0.0, 0.0)),
        );
        store.insert(child, Transform::from_translation(glam::Vec3::X));
        store.insert(child, TransformDesc::from_translation(glam::Vec3::X));
        store.insert(
            child,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 8,
                rings: 6,
            },
        );
        store.insert(
            child,
            MaterialDesc::Dielectric {
                base_color: [0.8, 0.2, 0.2],
                roughness: Clamped01::new(0.4),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        set_parent(&mut store, child, parent).expect("parent");
        propagate_transforms(&mut store);
        let extracted = extract_render_data(&store);
        assert_eq!(extracted.instances.len(), 1);
        let translation = extracted.instances[0].model_matrix.w_axis.truncate();
        assert!(
            (translation - glam::Vec3::new(11.0, 0.0, 0.0)).length() < 1e-4,
            "model matrix follows the world pose, got {translation:?}"
        );
    }

    #[test]
    fn extraction_draws_global_transform_without_transform_desc() {
        use ornis_core::{GlobalTransform, SmartStore, Transform};
        let mut store = SmartStore::new();
        let flat = store.create_entity();
        store.insert(
            flat,
            TransformDesc::from_translation(glam::Vec3::new(-2.0, 0.0, 0.0)),
        );
        store.insert(
            flat,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 8,
                rings: 6,
            },
        );
        store.insert(
            flat,
            MaterialDesc::Dielectric {
                base_color: [0.2, 0.8, 0.2],
                roughness: Clamped01::new(0.4),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        let posed = store.create_entity();
        store.insert(
            posed,
            GlobalTransform::from_local(Transform::from_translation(glam::Vec3::new(
                4.0, 0.0, 0.0,
            ))),
        );
        store.insert(
            posed,
            MeshDesc::Sphere {
                radius: PositiveF32::expect_valid(1.0),
                segments: 40,
                rings: 30,
            },
        );
        store.insert(
            posed,
            MaterialDesc::Dielectric {
                base_color: [0.8, 0.2, 0.2],
                roughness: Clamped01::new(0.4),
                emission: [0.0, 0.0, 0.0],
                metallic: ornis_core::Metallic::new(0.0),
            },
        );
        let extracted = extract_render_data(&store);
        assert_eq!(extracted.instances.len(), 2);
        let flat_translation = extracted.instances[0].model_matrix.w_axis.truncate();
        let posed_translation = extracted.instances[1].model_matrix.w_axis.truncate();
        assert!(
            (flat_translation - glam::Vec3::new(-2.0, 0.0, 0.0)).length() < 1e-4,
            "desc-only entity still draws, got {flat_translation:?}"
        );
        assert!(
            (posed_translation - glam::Vec3::new(4.0, 0.0, 0.0)).length() < 1e-4,
            "global-only entity draws, got {posed_translation:?}"
        );
        assert_eq!(max_mesh_params(&store), (40, 30));
    }

    #[test]
    fn custom_extraction_keeps_distinct_attributes_on_identical_soups() {
        let mut store = SmartStore::new();
        let mesh = MeshDesc::Custom {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            indices: vec![0, 1, 2],
        };
        for sign in [1.0, -1.0, -1.0] {
            let entity = store.create_entity();
            store.insert(entity, TransformDesc::IDENTITY);
            store.insert(entity, mesh.clone());
            store.insert(entity, test_material());
            store.insert(entity, UseMeshAttributes);
            store.insert(
                entity,
                ornis_assets::scene::MeshAttributes {
                    normal_mode: ornis_assets::scene::NormalMode::Imported,
                    normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
                    uvs: Some(vec![[0.2, 0.3], [0.8, 0.3], [0.2, 0.9]]),
                    tangents: Some(vec![[1.0, 0.0, 0.0, sign]; 3]),
                    mesh_views: None,
                    lods: None,
                },
            );
        }
        let (upload, stats) = extract_render_data_with_stats(&store);
        assert_eq!(upload.custom_meshes.len(), 3);
        assert_eq!((stats.custom_cache_hits, stats.custom_cache_misses), (1, 2));
        for (entry, sign) in upload.custom_meshes.iter().zip([1.0, -1.0, -1.0]) {
            assert_eq!(entry.vertices[0].uv, [0.2, 0.3]);
            assert_eq!(entry.vertices[0].handedness[0], sign);
        }
    }

    #[test]
    fn custom_level_sources_follow_authored_levels_and_morphs() {
        let mut store = SmartStore::new();
        let positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let level = ornis_assets::mesh_lod::AuthoredLod {
            positions: positions.clone(),
            indices: vec![0, 1, 2],
            normals: None,
            uvs: None,
            tangents: None,
        };
        let lods = ornis_assets::mesh_lod::AuthoredLods::new(vec![level]);
        let mut entities = Vec::new();
        for (authored, morphed) in [(false, false), (true, false), (true, true)] {
            let entity = store.create_entity();
            store.insert(entity, TransformDesc::IDENTITY);
            store.insert(
                entity,
                MeshDesc::Custom {
                    positions: positions.clone(),
                    indices: vec![0, 1, 2],
                },
            );
            store.insert(entity, test_material());
            store.insert(
                entity,
                ornis_assets::scene::MeshAttributes {
                    normal_mode: ornis_assets::scene::NormalMode::Imported,
                    normals: None,
                    uvs: None,
                    tangents: None,
                    mesh_views: None,
                    lods: lods.clone().filter(|_| authored),
                },
            );
            if morphed {
                let target = MorphTarget {
                    positions: positions.clone(),
                    normals: None,
                    tangents: None,
                    name: None,
                };
                store.insert_cold(entity, ornis_animation::MorphTargets::new(vec![target]));
            }
            entities.push(entity);
        }
        let upload = extract_render_data(&store);
        let lod = |entity: Entity| {
            let entry = upload
                .custom_meshes
                .iter()
                .find(|entry| entry.entity == entity);
            entry.map(|entry| entry.lod.clone())
        };
        assert_eq!(lod(entities[0]), Some(CustomLod::Generate));
        assert!(matches!(lod(entities[1]), Some(CustomLod::Authored(_))));
        assert_eq!(lod(entities[2]), Some(CustomLod::Off), "morphs: no levels");
    }

    #[test]
    fn imported_attributes_apply_when_they_carry_shading() {
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        store.insert(
            entity,
            MeshDesc::Custom {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                indices: vec![0, 1, 2],
            },
        );
        store.insert(entity, test_material());
        store.insert(
            entity,
            ornis_assets::scene::MeshAttributes {
                normal_mode: ornis_assets::scene::NormalMode::Imported,
                normals: Some(vec![[0.0, 0.0, -1.0]; 3]),
                uvs: Some(vec![[0.2, 0.3]; 3]),
                tangents: Some(vec![[1.0, 0.0, 0.0, -1.0]; 3]),
                mesh_views: None,
                lods: None,
            },
        );
        let upload = extract_render_data(&store);
        let vertex = &upload.custom_meshes[0].vertices[0];
        assert_eq!(vertex.normal, [0.0, 0.0, -1.0], "authored NORMAL is kept");
        assert_eq!(vertex.uv, [0.2, 0.3]);
        assert_eq!(vertex.tangent, [1.0, 0.0, 0.0]);
        assert_eq!(vertex.handedness, [-1.0, 0.0]);
        // An attribute bundle without shading data still needs the opt-in.
        store.insert(
            entity,
            ornis_assets::scene::MeshAttributes {
                uvs: Some(vec![[0.2, 0.3]; 3]),
                ..Default::default()
            },
        );
        let upload = extract_render_data(&store);
        assert_ne!(upload.custom_meshes[0].vertices[0].uv, [0.2, 0.3]);
    }

    #[test]
    fn flat_normal_mode_splits_the_upload() {
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        // Planar quad with a shared diagonal: the two triangles share two
        // corners, so Flat must split them while Smooth keeps them.
        store.insert(
            entity,
            MeshDesc::Custom {
                positions: vec![
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
                indices: vec![0, 1, 2, 0, 2, 3],
            },
        );
        store.insert(entity, test_material());
        let attributes = |mode| ornis_assets::scene::MeshAttributes {
            normal_mode: mode,
            ..Default::default()
        };
        store.insert(entity, attributes(ornis_assets::scene::NormalMode::Flat));
        let flat = extract_render_data(&store);
        assert_eq!(
            flat.custom_meshes[0].vertices.len(),
            6,
            "one vertex per triangle corner"
        );
        store.insert(entity, attributes(ornis_assets::scene::NormalMode::Smooth));
        let smooth = extract_render_data(&store);
        assert_eq!(
            smooth.custom_meshes[0].vertices.len(),
            4,
            "shared corners stay shared"
        );
        for upload in [&flat, &smooth] {
            assert_eq!(upload.custom_meshes[0].indices.len(), 6);
            for vertex in upload.custom_meshes[0].vertices.iter() {
                assert_eq!(vertex.normal, [0.0, 0.0, 1.0]);
            }
        }
    }

    #[test]
    fn textured_extraction_keeps_imported_attributes_across_material_images() {
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, TransformDesc::IDENTITY);
        store.insert(entity, test_quad());
        store.insert(entity, test_material());
        store.insert(
            entity,
            ornis_assets::scene::MeshAttributes {
                normal_mode: ornis_assets::scene::NormalMode::Imported,
                normals: Some(vec![[0.0, 0.0, -1.0]; 4]),
                uvs: Some(vec![[0.2, 0.3]; 4]),
                tangents: Some(vec![[1.0, 0.0, 0.0, -1.0]; 4]),
                mesh_views: None,
                lods: None,
            },
        );
        store.insert(entity, MaterialImages::default());
        // Authored shading data applies with or without bound images; the
        // textured path is not the only way in any more.
        assert_eq!(
            extract_textured_with_changes(&store).0.custom_meshes[0].vertices[0].uv,
            [0.2, 0.3]
        );
        let image = ornis_texture::TextureImage::Rgba8(
            ornis_texture::CpuImage::from_rgba8(1, 1, vec![255; 4]).unwrap(),
        );
        store.insert(
            entity,
            MaterialImages {
                base_color: Some(image),
                ..Default::default()
            },
        );
        assert_eq!(
            extract_render_data(&store).custom_meshes[0].vertices[0].uv,
            [0.2, 0.3]
        );
        let upload = extract_textured_with_changes(&store).0;
        assert_eq!(upload.custom_meshes[0].vertices[0].uv, [0.2, 0.3]);
        assert_eq!(upload.custom_meshes[0].vertices[0].handedness[0], -1.0);
    }

    #[test]
    fn custom_quad_routes_per_entity_and_bad_soups_skip_without_stub() {
        // One sphere + one valid Custom quad + one empty + one invalid:
        // the sphere stays in the shared batch, the quad lands in
        // `custom_meshes` with its own geometry, and both bad soups skip
        // the entity entirely (no sphere stub, no material leak). Both
        // valid entities share one material, so dedup yields one entry.
        let mut engine = Engine::new();
        let mut add = |mesh: MeshDesc| {
            let store = engine.world_mut().store_mut().expect("store");
            let handle = store.create_entity();
            store.insert(handle, TransformDesc::IDENTITY);
            store.insert(handle, mesh);
            store.insert(
                handle,
                MaterialDesc::Dielectric {
                    base_color: [0.8, 0.2, 0.2],
                    roughness: Clamped01::new(0.4),
                    emission: [0.0, 0.0, 0.0],
                    metallic: ornis_core::Metallic::new(0.0),
                },
            );
        };
        add(MeshDesc::Sphere {
            radius: PositiveF32::expect_valid(1.0),
            segments: 16,
            rings: 12,
        });
        add(MeshDesc::Custom {
            positions: vec![
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
        });
        add(MeshDesc::Custom {
            positions: Vec::new(),
            indices: Vec::new(),
        });
        add(MeshDesc::Custom {
            positions: vec![[0.0, 0.0, 0.0]],
            indices: vec![0, 0, 7],
        });

        let extracted = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 1, "sphere batch only");
        assert_eq!(extracted.custom_meshes.len(), 1, "only the valid quad");
        // Both valid entities share one material: dedup yields one entry,
        // no material leak from skips.
        assert_eq!(extracted.materials.len(), 1, "deduped, no leak");
        assert_eq!(
            extracted.instances[0].material_index,
            crate::renderer::MaterialIdx::from_raw(0)
        );
        let entry = &extracted.custom_meshes[0];
        assert_eq!(entry.motion_valid, MotionValidity::Valid);
        assert_eq!(entry.vertices.len(), 4);
        assert_eq!(entry.indices.as_ref(), [0, 1, 2, 0, 2, 3]);
        assert_eq!(
            entry.instance.material_index,
            crate::renderer::MaterialIdx::from_raw(0)
        );
        // Custom geometry never feeds the shared sphere tessellation.
        assert_eq!(extracted.mesh_params, (32, 24));
    }

    #[test]
    fn box_plane_cylinder_route_to_shared_batch_with_baked_size() {
        // One sphere + Box + Plane + Cylinder + two identical Custom
        // quads: all four procedurals land in `instances` (never in
        // `custom_meshes`), the quads land per-entity with equal geometry
        // (frame cache dedups the conversion), and only the sphere feeds
        // the tessellation maximum. All entities share one material, so
        // dedup yields one entry.
        let material = || MaterialDesc::Dielectric {
            base_color: [0.8, 0.2, 0.2],
            roughness: Clamped01::new(0.4),
            emission: [0.0, 0.0, 0.0],
            metallic: ornis_core::Metallic::new(0.0),
        };
        let mut engine = Engine::new();
        let mut add = |mesh: MeshDesc| {
            let store = engine.world_mut().store_mut().expect("store");
            let handle = store.create_entity();
            store.insert(handle, TransformDesc::IDENTITY);
            store.insert(handle, mesh);
            store.insert(handle, material());
        };
        add(MeshDesc::Sphere {
            radius: PositiveF32::expect_valid(1.0),
            segments: 48,
            rings: 32,
        });
        add(MeshDesc::Box {
            size: [
                PositiveF32::expect_valid(2.0),
                PositiveF32::expect_valid(4.0),
                PositiveF32::expect_valid(6.0),
            ],
        });
        add(MeshDesc::Plane {
            size: [
                PositiveF32::expect_valid(3.0),
                PositiveF32::expect_valid(5.0),
            ],
        });
        add(MeshDesc::Cylinder {
            radius: PositiveF32::expect_valid(2.0),
            height: PositiveF32::expect_valid(7.0),
            radial_segments: 64,
        });
        let quad = MeshDesc::Custom {
            positions: vec![
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        add(quad.clone());
        add(quad);

        let extracted = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 4, "all procedurals shared");
        assert_eq!(extracted.custom_meshes.len(), 2, "both quads per-entity");
        assert_eq!(extracted.materials.len(), 1, "deduped");
        // Tessellation max comes from the sphere only: Box/Plane/Cylinder
        // (even radial_segments 64) never feed it.
        assert_eq!(extracted.mesh_params, (48, 32));
        // Size baked into the model scale: axis lengths of each instance.
        let axis_lengths = |model: glam::Mat4| {
            [
                model.x_axis.length(),
                model.y_axis.length(),
                model.z_axis.length(),
            ]
        };
        assert_eq!(
            axis_lengths(extracted.instances[0].model_matrix),
            [1.0, 1.0, 1.0]
        );
        assert_eq!(
            axis_lengths(extracted.instances[1].model_matrix),
            [2.0, 4.0, 6.0]
        );
        assert_eq!(
            axis_lengths(extracted.instances[2].model_matrix),
            [3.0, 1.0, 5.0]
        );
        assert_eq!(
            axis_lengths(extracted.instances[3].model_matrix),
            [2.0, 7.0, 2.0]
        );
        // Identical soups convert once: equal geometry in both entries.
        let (first, second) = (&extracted.custom_meshes[0], &extracted.custom_meshes[1]);
        assert_eq!(first.indices, second.indices);
        assert_eq!(first.vertices.len(), second.vertices.len());
        for (a, b) in first.vertices.iter().zip(second.vertices.iter()) {
            assert_eq!(a.position, b.position);
            assert_eq!(a.normal, b.normal);
        }
    }

    #[test]
    fn incomplete_entities_are_skipped() {
        let mut engine = Engine::new();
        let entity = engine
            .world_mut()
            .store_mut()
            .expect("store")
            .create_entity();
        engine
            .world_mut()
            .store_mut()
            .expect("store")
            .insert(entity, TransformDesc::IDENTITY);
        assert!(
            extract_render_data(engine.world().store().expect("store"))
                .instances
                .is_empty()
        );
    }

    #[test]
    fn stats_count_incomplete_entities() {
        // One complete sphere plus one entity without mesh and one
        // without material: only the sphere extracts, both incomplete
        // entities land in `skipped_incomplete`, nothing else fires.
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_sphere()), Some(test_material()));
        push_test_entity(&mut engine, None, Some(test_material()));
        push_test_entity(&mut engine, Some(test_sphere()), None);

        let (extracted, stats) =
            extract_render_data_with_stats(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 1);
        assert_eq!(
            stats,
            ExtractionStats {
                skipped_incomplete: 2,
                skipped_bad_custom: 0,
                textured_fallbacks: 0,
                fallback_reasons: TexturedFallbackCounts::default(),
                bake_error: None,
                skipped_bad_skin: 0,
                skipped_unknown_mesh: 0,
                materials_deduped: 0,
                custom_cache_hits: 0,
                custom_cache_misses: 0,
                geometry_cache_hits: 0,
            }
        );
    }

    #[test]
    fn stats_count_bad_custom_soups() {
        // One valid quad plus one empty and one invalid soup: only the
        // quad extracts, both bad soups land in `skipped_bad_custom`.
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        push_test_entity(
            &mut engine,
            Some(MeshDesc::Custom {
                positions: Vec::new(),
                indices: Vec::new(),
            }),
            Some(test_material()),
        );
        push_test_entity(
            &mut engine,
            Some(MeshDesc::Custom {
                positions: vec![[0.0, 0.0, 0.0]],
                indices: vec![0, 0, 7],
            }),
            Some(test_material()),
        );

        let (extracted, stats) =
            extract_render_data_with_stats(engine.world().store().expect("store"));
        assert_eq!(extracted.custom_meshes.len(), 1);
        assert_eq!(extracted.instances.len(), 0);
        assert_eq!(stats.skipped_bad_custom, 2);
        assert_eq!(stats.skipped_incomplete, 0);
        assert_eq!(stats.skipped_unknown_mesh, 0);
    }

    #[test]
    fn stats_unknown_mesh_stays_zero_for_known_variants() {
        // Every known mesh variant routes without touching the
        // match-exhaustiveness fallback: the counter pins that invariant.
        let mut engine = Engine::new();
        for mesh in [
            test_sphere(),
            MeshDesc::Box {
                size: [
                    PositiveF32::expect_valid(2.0),
                    PositiveF32::expect_valid(4.0),
                    PositiveF32::expect_valid(6.0),
                ],
            },
            MeshDesc::Plane {
                size: [
                    PositiveF32::expect_valid(3.0),
                    PositiveF32::expect_valid(5.0),
                ],
            },
            MeshDesc::Quad {
                size: [
                    PositiveF32::expect_valid(3.0),
                    PositiveF32::expect_valid(5.0),
                ],
            },
            MeshDesc::Cylinder {
                radius: PositiveF32::expect_valid(2.0),
                height: PositiveF32::expect_valid(7.0),
                radial_segments: 12,
            },
            test_quad(),
        ] {
            push_test_entity(&mut engine, Some(mesh), Some(test_material()));
        }

        let (extracted, stats) =
            extract_render_data_with_stats(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 5);
        assert_eq!(extracted.custom_meshes.len(), 1);
        assert_eq!(stats.skipped_unknown_mesh, 0);
        assert_eq!(stats.skipped_incomplete, 0);
        assert_eq!(stats.skipped_bad_custom, 0);
    }

    #[test]
    fn stats_count_deduped_material_reuses() {
        // Three entities share one material (two reuses) plus one distinct
        // material: the table holds two entries, the counter two reuses.
        let mut engine = Engine::new();
        let other = MaterialDesc::Matte {
            base_color: [0.2, 0.2, 0.2],
            roughness: Clamped01::new(0.8),
            metallic: ornis_core::Metallic::new(0.0),
        };
        for material in [test_material(), test_material(), test_material(), other] {
            push_test_entity(&mut engine, Some(test_sphere()), Some(material));
        }

        let (extracted, stats) =
            extract_render_data_with_stats(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 4);
        assert_eq!(extracted.materials.len(), 2);
        assert_eq!(stats.materials_deduped, 2);
        assert_eq!(stats.skipped_incomplete, 0);
    }

    #[test]
    fn quad_size_scales_the_model_in_xy() {
        // `Quad [3, 5]` bakes width into X and height into Y (like `Plane`
        // bakes into X/Z), leaving the Z axis untouched.
        let mut engine = Engine::new();
        push_test_entity(
            &mut engine,
            Some(MeshDesc::Quad {
                size: [
                    PositiveF32::expect_valid(3.0),
                    PositiveF32::expect_valid(5.0),
                ],
            }),
            Some(test_material()),
        );

        let extracted = extract_render_data(engine.world().store().expect("store"));
        assert_eq!(extracted.instances.len(), 1);
        let model = extracted.instances[0].model_matrix;
        assert_eq!(model.x_axis.length(), 3.0);
        assert_eq!(model.y_axis.length(), 5.0);
        assert_eq!(model.z_axis.length(), 1.0);
        assert_eq!(model.w_axis.truncate(), glam::Vec3::ZERO);
    }

    #[test]
    fn wrapper_matches_with_stats_payload() {
        // The legacy signature stays a thin wrapper: same payload as the
        // `_with_stats` variant on a mixed scene.
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_sphere()), Some(test_material()));
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        push_test_entity(&mut engine, None, Some(test_material()));

        let store = engine.world().store().expect("store");
        let plain = extract_render_data(store);
        let (with_stats, _) = extract_render_data_with_stats(store);
        assert_eq!(plain.instances.len(), with_stats.instances.len());
        assert_eq!(plain.custom_meshes.len(), with_stats.custom_meshes.len());
        assert_eq!(plain.materials.len(), with_stats.materials.len());
        assert_eq!(plain.mesh_params, with_stats.mesh_params);
    }

    #[test]
    fn identical_soups_convert_once_and_count_hits() {
        // Two identical quads plus one distinct triangle: the frame
        // converts two distinct soups (2 misses), the repeated quad is a
        // cache hit, and both quad entries carry equal geometry.
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        push_test_entity(
            &mut engine,
            Some(MeshDesc::Custom {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                indices: vec![0, 1, 2],
            }),
            Some(test_material()),
        );

        let (extracted, stats) =
            extract_render_data_with_stats(engine.world().store().expect("store"));
        assert_eq!(extracted.custom_meshes.len(), 3, "per-entity entries kept");
        assert_eq!(stats.custom_cache_misses, 2, "quad + triangle converted");
        assert_eq!(stats.custom_cache_hits, 1, "repeated quad reused");
        let (first, second) = (&extracted.custom_meshes[0], &extracted.custom_meshes[1]);
        assert_eq!(first.indices, second.indices);
        assert_eq!(first.vertices.len(), second.vertices.len());
    }

    #[test]
    fn decals_are_placed_in_ascending_priority_order() {
        use crate::decal::Decal;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        for (index, priority) in [1, 3, 2].into_iter().enumerate() {
            let handle = store.create_entity();
            let mut transform = TransformDesc::IDENTITY;
            transform.translation = glam::Vec3::new(index as f32, 0.0, 0.0);
            store.insert(handle, transform);
            store.insert(
                handle,
                Decal {
                    priority,
                    ..Default::default()
                },
            );
        }
        let upload = extract_render_data(store);
        let centers: Vec<_> = upload
            .decals
            .iter()
            .map(|decal| decal.model.w_axis.truncate())
            .collect();
        assert_eq!(
            centers,
            vec![
                glam::Vec3::ZERO,
                glam::Vec3::new(2.0, 0.0, 0.0),
                glam::Vec3::new(1.0, 0.0, 0.0),
            ],
            "priority 1, then 2, then 3: the last draw wins the overlap"
        );
    }

    #[test]
    fn decal_scale_grows_the_box() {
        use crate::decal::Decal;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let handle = store.create_entity();
        let mut transform = TransformDesc::IDENTITY;
        transform.scale = glam::Vec3::splat(4.0);
        store.insert(handle, transform);
        store.insert(
            handle,
            Decal {
                half_extents: glam::Vec3::splat(0.5),
                ..Default::default()
            },
        );
        let upload = extract_render_data(store);
        let model = upload.decals[0].model;
        assert!((model.x_axis.length() - 2.0).abs() < 1e-5, "{model:?}");
        assert!((model.y_axis.length() - 2.0).abs() < 1e-5, "{model:?}");
        assert!((model.z_axis.length() - 2.0).abs() < 1e-5, "{model:?}");
    }

    #[test]
    fn emitters_are_placed_on_their_entity_transform() {
        use crate::particles::ParticleEmitter;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let handle = store.create_entity();
        let mut transform = TransformDesc::IDENTITY;
        transform.translation = glam::Vec3::new(1.0, 2.0, 3.0);
        store.insert(handle, transform);
        store.insert(
            handle,
            ParticleEmitter {
                direction: glam::Vec3::Y,
                ..Default::default()
            },
        );
        let upload = extract_render_data(store);
        assert_eq!(upload.emitters.len(), 1, "the emitter reaches the frame");
        assert_eq!(upload.emitters[0].origin, glam::Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(upload.emitters[0].direction, glam::Vec3::Y);
    }

    #[test]
    fn a_global_transform_rotates_the_emitter_direction() {
        use crate::particles::ParticleEmitter;
        use ornis_core::units::UnitQuat;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let handle = store.create_entity();
        store.insert(
            handle,
            GlobalTransform {
                translation: glam::Vec3::new(0.0, 1.0, 0.0),
                rotation: UnitQuat::normalize(glam::Quat::from_rotation_x(
                    std::f32::consts::FRAC_PI_2,
                ))
                .expect("unit"),
                scale: glam::Vec3::ONE,
            },
        );
        store.insert(
            handle,
            ParticleEmitter {
                direction: glam::Vec3::Y,
                ..Default::default()
            },
        );
        let upload = extract_render_data(store);
        assert_eq!(upload.emitters.len(), 1);
        assert_eq!(upload.emitters[0].origin, glam::Vec3::new(0.0, 1.0, 0.0));
        assert!(
            (upload.emitters[0].direction - glam::Vec3::Z).length() < 1.0e-6,
            "a 90° X rotation turns +Y into +Z: {:?}",
            upload.emitters[0].direction
        );
    }

    #[test]
    fn effect_emitters_join_the_component_path() {
        use crate::particles::{
            ParticleEffect, ParticleEffectEmitter, ParticleField, ParticleForces,
        };

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let handle = store.create_entity();
        let mut transform = TransformDesc::IDENTITY;
        transform.translation = glam::Vec3::new(2.0, 0.0, 0.0);
        store.insert(handle, transform);
        store.insert(
            handle,
            ParticleEmitter {
                spawn_rate: 1.0,
                ..Default::default()
            },
        );
        let forces = ParticleForces {
            field: ParticleField::Attractor {
                center: glam::Vec3::ZERO,
                strength: 1.0,
                radius: 1.0,
            },
            ..Default::default()
        };
        store.insert(
            handle,
            ParticleEffect {
                emitters: vec![
                    ParticleEffectEmitter {
                        emitter: ParticleEmitter {
                            spawn_rate: 2.0,
                            ..Default::default()
                        },
                        offset: glam::Vec3::new(0.0, 1.0, 0.0),
                    },
                    ParticleEffectEmitter {
                        emitter: ParticleEmitter {
                            spawn_rate: 3.0,
                            ..Default::default()
                        },
                        offset: glam::Vec3::ZERO,
                    },
                ],
                forces,
            },
        );
        let upload = extract_render_data(store);
        assert_eq!(upload.emitters.len(), 3, "component + two effect emitters");
        assert_eq!(upload.emitters[0].slot, 0, "the component keeps slot 0");
        assert_eq!(upload.emitters[0].origin, glam::Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(upload.emitters[1].slot, 1);
        assert_eq!(upload.emitters[2].slot, 2);
        assert_eq!(
            upload.emitters[1].origin,
            glam::Vec3::new(2.0, 1.0, 0.0),
            "the effect emitter offset follows the entity origin"
        );
        assert_eq!(
            upload.particle_forces,
            Some(forces),
            "the effect's forces reach the frame"
        );
    }

    #[test]
    fn render_layers_are_four_bits() {
        assert_eq!(RenderLayer::new(15).map(RenderLayer::index), Some(15));
        assert_eq!(RenderLayer::new(16), None, "only four bits exist");
        assert_eq!(RenderLayer::new(15).expect("15").bit(), 1 << 15);
        assert_eq!(RenderLayer::default().index(), 0);
    }

    #[test]
    #[should_panic(expected = "material table exceeded")]
    fn the_material_table_limit_is_reported() {
        // The packed id has twelve index bits; one entry past the limit is a
        // loud failure, not a silently wrong material.
        let mut upload = FrameUpload::default();
        let limit = crate::renderer::MaterialIdx::INDEX_MASK as usize;
        upload.materials = (0..=limit)
            .map(|_| ornis_core::OpenPBRMaterial::default())
            .collect();
        upload.material_images = vec![None; limit + 1];
        let mut seen = Vec::new();
        let mut stats = ExtractionStats::default();
        let _ = deduped_material_index(
            &mut upload,
            &mut seen,
            &test_material(),
            None,
            None,
            0,
            &mut stats,
        );
    }

    #[test]
    fn a_render_layer_rides_in_the_material_id() {
        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        let handle = store.create_entity();
        store.insert(handle, TransformDesc::IDENTITY);
        store.insert(handle, test_sphere());
        store.insert(handle, test_material());
        store.insert(handle, RenderLayer::new(3).expect("valid layer"));
        let upload = extract_render_data(store);
        assert_eq!(upload.instances[0].material_index.layer(), 3);
        assert_eq!(
            upload.instances[0].material_index.index(),
            0,
            "the table index is the first material"
        );
    }

    #[test]
    fn a_decal_and_a_mesh_share_one_material() {
        use crate::decal::Decal;

        let mut engine = Engine::new();
        let store = engine.world_mut().store_mut().expect("store");
        // A mesh without images first: it fills table slot 0.
        let first = store.create_entity();
        store.insert(first, TransformDesc::IDENTITY);
        store.insert(first, test_sphere());
        store.insert(first, test_material());
        // The decal's material (with images) is pushed while the walk's dedup
        // list does not exist yet: in the old code it landed in `materials`
        // but not in `seen`.
        let decal = store.create_entity();
        store.insert(decal, TransformDesc::IDENTITY);
        store.insert(decal, Decal::default());
        store.insert(decal, test_material());
        store.insert(
            decal,
            ornis_assets::material_images::MaterialImages::default(),
        );
        // A mesh with the decal's material dedups: its index must be the
        // table entry, not its position in a fresh list.
        let second = store.create_entity();
        store.insert(second, TransformDesc::IDENTITY);
        store.insert(second, test_sphere());
        store.insert(second, test_material());
        store.insert(
            second,
            ornis_assets::material_images::MaterialImages::default(),
        );
        let upload = extract_render_data(store);
        assert_eq!(
            upload.materials.len(),
            2,
            "one entry per distinct material, no duplicate for the decal"
        );
        assert_eq!(
            upload.decals[0].material.map(|index| index.index()),
            Some(0),
            "the decal's material is the first entry (decals extract first)"
        );
        assert_eq!(
            upload.instances[0].material_index.index(),
            1,
            "the first mesh keeps its own material"
        );
        assert_eq!(
            upload.instances[1].material_index.index(),
            0,
            "the second mesh dedups to the decal's entry, not to a shifted index"
        );
    }
}
