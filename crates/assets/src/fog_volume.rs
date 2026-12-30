//! HDRP-style fog volumes and per-camera blending (#165 / PR #677).
//!
//! A [`FogVolumeDesc`] (ECS component `FogVolume`) mirrors Unity HDRP's
//! `Volume` + `Fog` override:
//! - `mode`: [`FogVolumeMode::Global`] affects every camera;
//!   [`FogVolumeMode::Local`] affects cameras inside its shape (currently
//!   [`FogVolumeShape::Box`]) and fades out over `blend_distance` meters.
//! - `priority`: ascending evaluation order (higher priority blends later and
//!   overrides lower). Equal priorities break ties deterministically by the
//!   entity's stable scene id ([`SceneEntityId`]).
//! - `weight`: overall influence in `[0.0, 1.0]`.
//! - `overrides`: per-parameter [`FogParameter`] flags; only overridden
//!   parameters blend, while non-overridden ones stay at the accumulated
//!   lower-priority or default values.
//!
//! Legacy scenes storing a plain `Fog` ([`FogDesc`]) component are loaded as
//! an equivalent global volume (`priority = 0.0`, `weight = 1.0`, every
//! parameter overridden) so old RON scenes keep working without migration.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use glam::Vec3;
use ornis_core::{
    Entity, GlobalTransform, HIERARCHY_WALK_LIMIT, SceneEntityId, SmartStore, Transform,
};
use ornis_macros::RegisterComponent;
use serde::{Deserialize, Serialize};

use crate::scene::{EntityDesc, FogDesc, Scene, TransformDesc};

/// Default half-extents (meters) of a local box fog volume.
const DEFAULT_BOX_HALF_EXTENTS: [f32; 3] = [5.0, 5.0, 5.0];
/// Default volume influence weight.
const DEFAULT_VOLUME_WEIGHT: f32 = 1.0;

fn default_box_half_extents() -> [f32; 3] {
    DEFAULT_BOX_HALF_EXTENTS
}

fn default_volume_weight() -> f32 {
    DEFAULT_VOLUME_WEIGHT
}

/// One overridable fog parameter, modelled on Unity HDRP's `VolumeParameter<T>`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FogParameter<T> {
    /// When `true`, this volume overrides the parameter; otherwise lower-priority
    /// volumes (or [`FogDesc::default`]) remain untouched.
    #[serde(default)]
    pub override_state: bool,
    /// Parameter value applied when `override_state` is `true`.
    pub value: T,
}

impl<T> FogParameter<T> {
    /// Non-overridden parameter carrying `value`.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            override_state: false,
            value,
        }
    }

    /// Overridden parameter carrying `value`.
    #[must_use]
    pub const fn overridden(value: T) -> Self {
        Self {
            override_state: true,
            value,
        }
    }
}

/// Spatial shape of a local [`FogVolumeDesc`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FogVolumeShape {
    /// Axis-aligned box in the entity's local space, centered at origin,
    /// with half-extents in meters (scaled by the entity's world scale).
    Box {
        /// Half-size along local X, Y, Z axes in meters.
        #[serde(default = "default_box_half_extents")]
        half_extents: [f32; 3],
    },
}

impl Default for FogVolumeShape {
    fn default() -> Self {
        Self::Box {
            half_extents: DEFAULT_BOX_HALF_EXTENTS,
        }
    }
}

/// Spatial extent mode of a [`FogVolumeDesc`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum FogVolumeMode {
    /// Applies to every camera regardless of world position.
    #[default]
    Global,
    /// Applies at full `weight` inside `shape` and fades out over
    /// `blend_distance` meters outside the shape surface.
    Local {
        /// Bounding shape in entity-local space.
        #[serde(default)]
        shape: FogVolumeShape,
        /// Fade distance in meters outside `shape` (`0.0` = hard boundary).
        #[serde(default)]
        blend_distance: f32,
    },
}

/// Per-parameter fog overrides inside a [`FogVolumeDesc`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FogOverrides {
    /// Whether atmospheric fog is active.
    #[serde(default = "default_enabled_param")]
    pub enabled: FogParameter<bool>,
    /// Linear-space base fog color.
    #[serde(default = "default_color_param")]
    pub color: FogParameter<[f32; 3]>,
    /// Base exponential density at `base_height` in 1/m.
    #[serde(default = "default_density_param")]
    pub density: FogParameter<f32>,
    /// Exponential vertical falloff in 1/m (`0.0` = uniform distance fog).
    #[serde(default = "default_height_falloff_param")]
    pub height_falloff: FogParameter<f32>,
    /// Reference elevation in meters where density equals `density`.
    #[serde(default = "default_base_height_param")]
    pub base_height: FogParameter<f32>,
    /// Whether to derive base fog color from the active sky's horizon radiance.
    #[serde(default = "default_use_sky_color_param")]
    pub use_sky_color: FogParameter<bool>,
    /// Directional sun inscattering multiplier.
    #[serde(default = "default_inscatter_intensity_param")]
    pub inscatter_intensity: FogParameter<f32>,
    /// Henyey–Greenstein phase asymmetry `g` in `(-1, 1)`.
    #[serde(default = "default_inscatter_anisotropy_param")]
    pub inscatter_anisotropy: FogParameter<f32>,
}

fn default_enabled_param() -> FogParameter<bool> {
    FogParameter::new(FogDesc::default().enabled)
}

fn default_color_param() -> FogParameter<[f32; 3]> {
    FogParameter::new(FogDesc::default().color)
}

fn default_density_param() -> FogParameter<f32> {
    FogParameter::new(FogDesc::default().density)
}

fn default_height_falloff_param() -> FogParameter<f32> {
    FogParameter::new(FogDesc::default().height_falloff)
}

fn default_base_height_param() -> FogParameter<f32> {
    FogParameter::new(FogDesc::default().base_height)
}

fn default_use_sky_color_param() -> FogParameter<bool> {
    FogParameter::new(FogDesc::default().use_sky_color)
}

fn default_inscatter_intensity_param() -> FogParameter<f32> {
    FogParameter::new(FogDesc::default().inscatter_intensity)
}

fn default_inscatter_anisotropy_param() -> FogParameter<f32> {
    FogParameter::new(FogDesc::default().inscatter_anisotropy)
}

impl Default for FogOverrides {
    fn default() -> Self {
        let base = FogDesc::default();
        Self {
            enabled: FogParameter::new(base.enabled),
            color: FogParameter::new(base.color),
            density: FogParameter::new(base.density),
            height_falloff: FogParameter::new(base.height_falloff),
            base_height: FogParameter::new(base.base_height),
            use_sky_color: FogParameter::new(base.use_sky_color),
            inscatter_intensity: FogParameter::new(base.inscatter_intensity),
            inscatter_anisotropy: FogParameter::new(base.inscatter_anisotropy),
        }
    }
}

impl FogOverrides {
    /// Converts a legacy [`FogDesc`] into overrides with every parameter active.
    #[must_use]
    pub fn from_fog_desc(desc: &FogDesc) -> Self {
        Self {
            enabled: FogParameter::overridden(desc.enabled),
            color: FogParameter::overridden(desc.color),
            density: FogParameter::overridden(desc.density),
            height_falloff: FogParameter::overridden(desc.height_falloff),
            base_height: FogParameter::overridden(desc.base_height),
            use_sky_color: FogParameter::overridden(desc.use_sky_color),
            inscatter_intensity: FogParameter::overridden(desc.inscatter_intensity),
            inscatter_anisotropy: FogParameter::overridden(desc.inscatter_anisotropy),
        }
    }
}

/// Authored fog volume component (Unity HDRP `Volume` + `Fog` override model).
///
/// Multiple volumes in a scene are blended per camera position by
/// [`blend_fog_volumes`]. Default is a global volume with no overrides active,
/// leaving fog disabled and pixel-identical to master.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "FogVolume")]
pub struct FogVolumeDesc {
    /// Global or local spatial mode.
    #[serde(default)]
    pub mode: FogVolumeMode,
    /// Blending priority; volumes are applied in ascending order so higher
    /// priority overrides lower.
    #[serde(default)]
    pub priority: f32,
    /// Overall influence weight in `[0.0, 1.0]`.
    #[serde(default = "default_volume_weight")]
    pub weight: f32,
    /// Per-parameter fog overrides.
    #[serde(default)]
    pub overrides: FogOverrides,
}

impl Default for FogVolumeDesc {
    fn default() -> Self {
        Self {
            mode: FogVolumeMode::Global,
            priority: 0.0,
            weight: DEFAULT_VOLUME_WEIGHT,
            overrides: FogOverrides::default(),
        }
    }
}

impl FogVolumeDesc {
    /// Wraps a legacy `Fog` ([`FogDesc`]) component as a global volume with
    /// `priority = 0.0`, `weight = 1.0` and every parameter overridden.
    #[must_use]
    pub fn from_legacy_fog(desc: &FogDesc) -> Self {
        Self {
            mode: FogVolumeMode::Global,
            priority: 0.0,
            weight: DEFAULT_VOLUME_WEIGHT,
            overrides: FogOverrides::from_fog_desc(desc),
        }
    }
}

/// One fog volume placed in world space with its deterministic tie-break key.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedFogVolume {
    /// Stable entity identifier (scene id from [`SceneEntityId`] / `EntityDesc::id`)
    /// used to break equal-priority ties deterministically across slot reuse.
    pub stable_id: String,
    /// World-space TRS pose of the volume entity (used by [`FogVolumeMode::Local`]).
    pub world_pose: GlobalTransform,
    /// Volume settings and parameter overrides.
    pub volume: FogVolumeDesc,
}

/// Blends all `volumes` at `camera_pos` into one effective [`FogDesc`].
///
/// Mirrors Unity HDRP's `VolumeManager`:
/// 1. Start from [`FogDesc::default`] (disabled).
/// 2. Sort volumes by `priority` ascending; equal priorities break ties by
///    `stable_id` ascending (independent of ECS slot reuse or file order).
/// 3. For each volume, compute `t = weight.clamp(0, 1) * local_blend`.
///    For [`FogVolumeMode::Local`], `local_blend` is `1.0` inside or on the
///    box surface, `0.0` at or beyond `blend_distance`, and smoothly falls
///    off as `1 - distance² / blend_distance²` inside the blend shell.
/// 4. When `t > 0`, interpolate overridden scalar and linear RGB parameters
///    toward the volume's values by `t`, and take the volume's value for
///    overridden `bool` parameters (`enabled`, `use_sky_color`).
#[must_use]
pub fn blend_fog_volumes(volumes: &[PlacedFogVolume], camera_pos: Vec3) -> FogDesc {
    let mut result = FogDesc::default();
    if volumes.is_empty() {
        return result;
    }
    let mut order: Vec<usize> = (0..volumes.len()).collect();
    order.sort_by(|&a, &b| compare_placed(&volumes[a], &volumes[b]));
    for index in order {
        let placed = &volumes[index];
        let t = effective_volume_weight(placed, camera_pos);
        if t > 0.0 {
            apply_fog_overrides(&mut result, &placed.volume.overrides, t);
        }
    }
    result
}

fn compare_placed(a: &PlacedFogVolume, b: &PlacedFogVolume) -> Ordering {
    a.volume
        .priority
        .total_cmp(&b.volume.priority)
        .then_with(|| a.stable_id.cmp(&b.stable_id))
}

fn effective_volume_weight(placed: &PlacedFogVolume, camera_pos: Vec3) -> f32 {
    let weight = sanitize_unit(placed.volume.weight);
    if weight <= 0.0 {
        return 0.0;
    }
    let local = match placed.volume.mode {
        FogVolumeMode::Global => 1.0,
        FogVolumeMode::Local {
            shape,
            blend_distance,
        } => local_shape_blend(shape, blend_distance, placed.world_pose, camera_pos),
    };
    weight * local
}

fn sanitize_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn local_shape_blend(
    shape: FogVolumeShape,
    blend_distance: f32,
    world_pose: GlobalTransform,
    camera_pos: Vec3,
) -> f32 {
    let dist_sq = match shape {
        FogVolumeShape::Box { half_extents } => {
            box_distance_squared(half_extents, world_pose, camera_pos)
        }
    };
    if !dist_sq.is_finite() {
        return 0.0;
    }
    if dist_sq <= 0.0 {
        return 1.0;
    }
    if !blend_distance.is_finite() || blend_distance <= 0.0 {
        return 0.0;
    }
    let blend_sq = blend_distance * blend_distance;
    if dist_sq >= blend_sq {
        return 0.0;
    }
    (1.0 - dist_sq / blend_sq).clamp(0.0, 1.0)
}

fn box_distance_squared(
    half_extents: [f32; 3],
    world_pose: GlobalTransform,
    camera_pos: Vec3,
) -> f32 {
    let extents = Vec3::new(
        half_extents[0].max(0.0) * world_pose.scale.x.abs(),
        half_extents[1].max(0.0) * world_pose.scale.y.abs(),
        half_extents[2].max(0.0) * world_pose.scale.z.abs(),
    );
    let offset = camera_pos - world_pose.translation;
    let local_p = world_pose.rotation.get().inverse() * offset;
    let outside = (local_p.abs() - extents).max(Vec3::ZERO);
    outside.length_squared()
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    if t >= 1.0 { b } else { a + (b - a) * t }
}

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp_f32(a[0], b[0], t),
        lerp_f32(a[1], b[1], t),
        lerp_f32(a[2], b[2], t),
    ]
}

fn apply_fog_overrides(target: &mut FogDesc, overrides: &FogOverrides, t: f32) {
    if overrides.enabled.override_state {
        target.enabled = overrides.enabled.value;
    }
    if overrides.color.override_state {
        target.color = lerp_rgb(target.color, overrides.color.value, t);
    }
    if overrides.density.override_state {
        target.density = lerp_f32(target.density, overrides.density.value, t);
    }
    if overrides.height_falloff.override_state {
        target.height_falloff = lerp_f32(target.height_falloff, overrides.height_falloff.value, t);
    }
    if overrides.base_height.override_state {
        target.base_height = lerp_f32(target.base_height, overrides.base_height.value, t);
    }
    if overrides.use_sky_color.override_state {
        target.use_sky_color = overrides.use_sky_color.value;
    }
    if overrides.inscatter_intensity.override_state {
        target.inscatter_intensity = lerp_f32(
            target.inscatter_intensity,
            overrides.inscatter_intensity.value,
            t,
        );
    }
    if overrides.inscatter_anisotropy.override_state {
        target.inscatter_anisotropy = lerp_f32(
            target.inscatter_anisotropy,
            overrides.inscatter_anisotropy.value,
            t,
        );
    }
}

/// Collects every `FogVolume` (and legacy `Fog`) component from a live
/// [`SmartStore`], using the entity's [`SceneEntityId`] (or `extra_ids`, or a
/// generation-ordered handle key) as `stable_id`.
///
/// Shared by the native renderer (`gpu_resources`) and the editor session so
/// both observe the exact same volume set and tie-breaking keys.
#[must_use]
pub fn collect_store_fog_volumes(
    store: &SmartStore,
    filter: Option<&HashSet<Entity>>,
    extra_ids: Option<&HashMap<Entity, String>>,
) -> Vec<PlacedFogVolume> {
    let volume_lane = store.read_lane::<FogVolumeDesc>();
    let legacy_lane = store.read_lane::<FogDesc>();
    let has_volumes = volume_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    let has_legacy = legacy_lane
        .as_ref()
        .is_some_and(|lane| !lane.entities.is_empty());
    if !has_volumes && !has_legacy {
        return Vec::new();
    }
    let id_lane = store.read_lane::<SceneEntityId>();
    let global_lane = store.read_lane::<GlobalTransform>();
    let local_lane = store.read_lane::<TransformDesc>();

    let mut volumes = Vec::new();
    let mut seen_volumes = HashSet::new();
    if let Some(lane) = volume_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            if !entity_included(entity, filter) {
                continue;
            }
            seen_volumes.insert(entity);
            volumes.push(PlacedFogVolume {
                stable_id: resolve_store_id(entity, id_lane.as_deref(), extra_ids),
                world_pose: resolve_store_pose(
                    entity,
                    global_lane.as_deref(),
                    local_lane.as_deref(),
                ),
                volume: desc.clone(),
            });
        }
    }
    if let Some(lane) = legacy_lane.as_ref() {
        for (&entity, desc) in lane.entities.iter().zip(lane.iter()) {
            if !entity_included(entity, filter) || seen_volumes.contains(&entity) {
                continue;
            }
            volumes.push(PlacedFogVolume {
                stable_id: resolve_store_id(entity, id_lane.as_deref(), extra_ids),
                world_pose: resolve_store_pose(
                    entity,
                    global_lane.as_deref(),
                    local_lane.as_deref(),
                ),
                volume: FogVolumeDesc::from_legacy_fog(desc),
            });
        }
    }
    volumes
}

fn entity_included(entity: Entity, filter: Option<&HashSet<Entity>>) -> bool {
    filter.is_none_or(|set| set.contains(&entity))
}

fn resolve_store_id(
    entity: Entity,
    id_lane: Option<&ornis_core::ComponentStore<SceneEntityId>>,
    extra_ids: Option<&HashMap<Entity, String>>,
) -> String {
    if let Some(id) = id_lane.and_then(|lane| lane.get(entity)) {
        return id.0.clone();
    }
    if let Some(id) = extra_ids.and_then(|map| map.get(&entity)) {
        return id.clone();
    }
    format!("~entity:{:010}:{:010}", entity.generation(), entity.id())
}

fn resolve_store_pose(
    entity: Entity,
    global_lane: Option<&ornis_core::ComponentStore<GlobalTransform>>,
    local_lane: Option<&ornis_core::ComponentStore<TransformDesc>>,
) -> GlobalTransform {
    if let Some(pose) = global_lane.and_then(|lane| lane.get(entity)) {
        return *pose;
    }
    if let Some(local) = local_lane.and_then(|lane| lane.get(entity)) {
        return transform_desc_to_global(local);
    }
    GlobalTransform::IDENTITY
}

fn transform_desc_to_local(desc: &TransformDesc) -> Transform {
    Transform {
        translation: desc.translation,
        rotation: desc.rotation,
        scale: desc.scale,
    }
}

fn transform_desc_to_global(desc: &TransformDesc) -> GlobalTransform {
    GlobalTransform::from_local(transform_desc_to_local(desc))
}

/// Collects every `FogVolume` (and legacy `Fog`) component from a serialized
/// [`Scene`], computing each entity's world pose through its `parent` chain.
#[must_use]
pub fn collect_scene_fog_volumes(scene: &Scene) -> Vec<PlacedFogVolume> {
    let has_any = scene.entities.iter().any(|entity| {
        entity.components.contains_key("FogVolume") || entity.components.contains_key("Fog")
    });
    if !has_any {
        return Vec::new();
    }
    let ids = scene_entity_ids(scene);
    let by_id: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    let mut cache: Vec<Option<GlobalTransform>> = vec![None; scene.entities.len()];

    let mut volumes = Vec::new();
    for (index, (entity, id)) in scene.entities.iter().zip(&ids).enumerate() {
        let Some(volume) = parse_entity_fog_volume(entity) else {
            continue;
        };
        let world_pose = resolve_scene_pose(scene, index, &by_id, &mut cache);
        volumes.push(PlacedFogVolume {
            stable_id: id.clone(),
            world_pose,
            volume,
        });
    }
    volumes
}

fn scene_entity_ids(scene: &Scene) -> Vec<String> {
    if let Ok(ids) = scene.resolved_ids() {
        return ids;
    }
    let mut allocator = crate::scene::IdAllocator::new();
    scene
        .entities
        .iter()
        .map(|entity| match entity.id.as_deref() {
            Some(id) if !id.is_empty() => allocator.claim(id),
            _ => allocator.derive(&entity.name),
        })
        .collect()
}

fn parse_entity_fog_volume(entity: &EntityDesc) -> Option<FogVolumeDesc> {
    if let Some(raw) = entity.components.get("FogVolume")
        && let Ok(volume) = serde_json::from_value::<FogVolumeDesc>(raw.clone())
    {
        return Some(volume);
    }
    if let Some(raw) = entity.components.get("Fog")
        && let Ok(legacy) = serde_json::from_value::<FogDesc>(raw.clone())
    {
        return Some(FogVolumeDesc::from_legacy_fog(&legacy));
    }
    None
}

fn resolve_scene_pose(
    scene: &Scene,
    index: usize,
    by_id: &HashMap<&str, usize>,
    cache: &mut [Option<GlobalTransform>],
) -> GlobalTransform {
    if let Some(pose) = cache[index] {
        return pose;
    }
    let mut chain = Vec::new();
    let mut cursor = Some(index);
    let mut steps = 0usize;
    while let Some(current) = cursor {
        if cache[current].is_some() || steps >= HIERARCHY_WALK_LIMIT {
            break;
        }
        chain.push(current);
        steps += 1;
        cursor = scene.entities[current]
            .parent_id()
            .and_then(|parent_id| by_id.get(parent_id).copied());
    }
    let mut acc = cursor
        .and_then(|idx| cache[idx])
        .unwrap_or(GlobalTransform::IDENTITY);
    for idx in chain.into_iter().rev() {
        let local = transform_desc_to_local(&scene.entities[idx].transform);
        acc = acc.mul_local(local);
        cache[idx] = Some(acc);
    }
    cache[index].unwrap_or(GlobalTransform::IDENTITY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_core::units::UnitQuat;

    fn placed_global(
        id: &str,
        priority: f32,
        weight: f32,
        overrides: FogOverrides,
    ) -> PlacedFogVolume {
        PlacedFogVolume {
            stable_id: id.to_owned(),
            world_pose: GlobalTransform::IDENTITY,
            volume: FogVolumeDesc {
                mode: FogVolumeMode::Global,
                priority,
                weight,
                overrides,
            },
        }
    }

    fn placed_local_box(
        id: &str,
        priority: f32,
        weight: f32,
        pose: GlobalTransform,
        half_extents: [f32; 3],
        blend_distance: f32,
        overrides: FogOverrides,
    ) -> PlacedFogVolume {
        PlacedFogVolume {
            stable_id: id.to_owned(),
            world_pose: pose,
            volume: FogVolumeDesc {
                mode: FogVolumeMode::Local {
                    shape: FogVolumeShape::Box { half_extents },
                    blend_distance,
                },
                priority,
                weight,
                overrides,
            },
        }
    }

    #[test]
    fn priority_order_applies_higher_on_top_of_lower() {
        let low = placed_global(
            "z-low",
            0.0,
            1.0,
            FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.05),
                color: FogParameter::overridden([0.2, 0.4, 0.8]),
                ..FogOverrides::default()
            },
        );
        let high = placed_global(
            "a-high",
            10.0,
            1.0,
            FogOverrides {
                density: FogParameter::overridden(0.3),
                ..FogOverrides::default()
            },
        );
        let blended = blend_fog_volumes(&[high.clone(), low.clone()], Vec3::ZERO);
        assert!(blended.enabled);
        assert!((blended.density - 0.3).abs() < 1e-6);
        assert_eq!(blended.color, [0.2, 0.4, 0.8]);
        assert_eq!(blended, blend_fog_volumes(&[low, high], Vec3::ZERO));
    }

    #[test]
    fn equal_priority_breaks_ties_by_stable_id_not_slice_order() {
        let first = placed_global(
            "alpha",
            5.0,
            1.0,
            FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.1),
                ..FogOverrides::default()
            },
        );
        let second = placed_global(
            "beta",
            5.0,
            1.0,
            FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.9),
                ..FogOverrides::default()
            },
        );
        let ab = blend_fog_volumes(&[first.clone(), second.clone()], Vec3::ZERO);
        let ba = blend_fog_volumes(&[second, first], Vec3::ZERO);
        assert_eq!(ab, ba);
        assert!((ab.density - 0.9).abs() < 1e-6);
    }

    #[test]
    fn local_box_blends_inside_boundary_shell_and_outside() {
        let base = placed_global(
            "base",
            0.0,
            1.0,
            FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.1),
                color: FogParameter::overridden([0.0, 0.0, 0.0]),
                ..FogOverrides::default()
            },
        );
        let local = placed_local_box(
            "cave",
            1.0,
            1.0,
            GlobalTransform {
                translation: Vec3::new(10.0, 0.0, 0.0),
                rotation: UnitQuat::IDENTITY,
                scale: Vec3::ONE,
            },
            [2.0, 2.0, 2.0],
            4.0,
            FogOverrides {
                density: FogParameter::overridden(0.5),
                color: FogParameter::overridden([0.8, 0.4, 0.2]),
                ..FogOverrides::default()
            },
        );
        let vols = [base, local];

        let inside = blend_fog_volumes(&vols, Vec3::new(10.0, 0.0, 0.0));
        let boundary = blend_fog_volumes(&vols, Vec3::new(12.0, 0.0, 0.0));
        assert!((inside.density - 0.5).abs() < 1e-6);
        assert!((boundary.density - 0.5).abs() < 1e-6);
        assert_eq!(inside.color, [0.8, 0.4, 0.2]);

        // x=14 -> distance=2, blend = 1 - (2^2)/(4^2) = 0.75.
        let mid = blend_fog_volumes(&vols, Vec3::new(14.0, 0.0, 0.0));
        assert!((mid.density - 0.4).abs() < 1e-6);
        assert!((mid.color[0] - 0.6).abs() < 1e-6);
        assert!((mid.color[1] - 0.3).abs() < 1e-6);
        assert!((mid.color[2] - 0.15).abs() < 1e-6);

        let edge = blend_fog_volumes(&vols, Vec3::new(16.0, 0.0, 0.0));
        let outside = blend_fog_volumes(&vols, Vec3::new(25.0, 0.0, 0.0));
        assert!((edge.density - 0.1).abs() < 1e-6);
        assert!((outside.density - 0.1).abs() < 1e-6);
        assert_eq!(outside.color, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn override_flags_weights_and_bool_semantics_match_hdrp() {
        let base = placed_global(
            "base",
            0.0,
            1.0,
            FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.2),
                height_falloff: FogParameter::overridden(0.4),
                use_sky_color: FogParameter::overridden(true),
                ..FogOverrides::default()
            },
        );
        let partial = placed_global(
            "partial",
            1.0,
            0.5,
            FogOverrides {
                density: FogParameter::overridden(0.6),
                height_falloff: FogParameter::new(9.0),
                use_sky_color: FogParameter::overridden(false),
                ..FogOverrides::default()
            },
        );
        let zero_weight = placed_global(
            "zero",
            2.0,
            0.0,
            FogOverrides {
                enabled: FogParameter::overridden(false),
                density: FogParameter::overridden(99.0),
                ..FogOverrides::default()
            },
        );
        let out = blend_fog_volumes(&[base, partial, zero_weight], Vec3::ZERO);
        assert!(out.enabled, "zero-weight volume must not flip bool");
        assert!(!out.use_sky_color, "weight>0 volume flips overridden bool");
        assert!((out.density - 0.4).abs() < 1e-6);
        assert!((out.height_falloff - 0.4).abs() < 1e-6);
    }

    #[test]
    fn legacy_fog_scene_loads_as_global_volume_and_ron_round_trips() {
        let legacy_ron = r#"
Scene(
    format: 2,
    name: "legacy-fog",
    entities: [
        (
            id: "env",
            name: "Env",
            components: {
                "Fog": {
                    "enabled": true,
                    "color": [0.3, 0.4, 0.5],
                    "density": 0.15,
                    "height_falloff": 0.2,
                    "base_height": 1.5,
                    "use_sky_color": false,
                    "inscatter_intensity": 0.6,
                    "inscatter_anisotropy": 0.7
                }
            }
        )
    ]
)
"#;
        let Ok(legacy_scene) = Scene::from_ron(legacy_ron) else {
            panic!("legacy scene should parse");
        };
        let legacy_vols = legacy_scene.fog_volumes();
        assert_eq!(legacy_vols.len(), 1);
        assert_eq!(legacy_vols[0].volume.mode, FogVolumeMode::Global);
        assert_eq!(legacy_vols[0].volume.priority, 0.0);
        assert_eq!(legacy_vols[0].volume.weight, 1.0);
        let env_fog = legacy_scene.environment().fog;
        assert!(env_fog.enabled);
        assert!((env_fog.density - 0.15).abs() < 1e-6);
        assert_eq!(env_fog.color, [0.3, 0.4, 0.5]);

        let mut scene = Scene {
            name: "volumes".to_owned(),
            format: crate::SCENE_FORMAT_CURRENT,
            ..Scene::default()
        };
        let global_vol = FogVolumeDesc {
            mode: FogVolumeMode::Global,
            priority: 0.0,
            weight: 1.0,
            overrides: FogOverrides {
                enabled: FogParameter::overridden(true),
                density: FogParameter::overridden(0.05),
                ..FogOverrides::default()
            },
        };
        let local_vol = FogVolumeDesc {
            mode: FogVolumeMode::Local {
                shape: FogVolumeShape::Box {
                    half_extents: [3.0, 3.0, 3.0],
                },
                blend_distance: 2.0,
            },
            priority: 5.0,
            weight: 1.0,
            overrides: FogOverrides {
                density: FogParameter::overridden(0.45),
                ..FogOverrides::default()
            },
        };
        let mut e_global = EntityDesc {
            id: Some("global-fog".to_owned()),
            name: "Global Fog".to_owned(),
            ..EntityDesc::default()
        };
        let Ok(gv_json) = serde_json::to_value(&global_vol) else {
            panic!("global vol serializes");
        };
        e_global.components.insert("FogVolume".to_owned(), gv_json);

        let mut e_local = EntityDesc {
            id: Some("local-fog".to_owned()),
            name: "Local Fog".to_owned(),
            transform: TransformDesc {
                translation: Vec3::new(10.0, 0.0, 0.0),
                ..TransformDesc::IDENTITY
            },
            ..EntityDesc::default()
        };
        let Ok(lv_json) = serde_json::to_value(&local_vol) else {
            panic!("local vol serializes");
        };
        e_local.components.insert("FogVolume".to_owned(), lv_json);
        scene.entities.push(e_global);
        scene.entities.push(e_local);

        let Ok(ron_text) = scene.to_ron() else {
            panic!("scene serializes to RON");
        };
        let Ok(reloaded) = Scene::from_ron(&ron_text) else {
            panic!("scene reloads from RON");
        };
        assert!((reloaded.fog_at(Vec3::ZERO).density - 0.05).abs() < 1e-6);
        assert!((reloaded.fog_at(Vec3::new(10.0, 0.0, 0.0)).density - 0.45).abs() < 1e-6);
    }
}
