//! HDRP-style fog volumes and per-camera blending (#165 / PR #677).
//!
//! A [`FogVolumeDesc`] (ECS component `FogVolume`) mirrors Unity HDRP's
//! `Volume` + `Fog` override:
//! - `mode`: [`FogVolumeMode::Global`] affects every camera;
//!   [`FogVolumeMode::Local`] affects cameras inside its shape (currently
//!   [`FogVolumeShape::Box`]) and fades out over `blend_distance` meters.
//! - `priority`: ascending evaluation order (higher priority blends later and
//!   overrides lower). Equal priorities break ties deterministically by the
//!   entity's stable scene id ([`ornis_core::SceneEntityId`]).
//! - `weight`: overall influence in `[0.0, 1.0]`.
//! - `overrides`: per-parameter [`FogParameter`] flags; only overridden
//!   parameters blend, while non-overridden ones stay at the accumulated
//!   lower-priority or default values.
//!
//! Legacy scenes storing a plain `Fog` ([`crate::scene::FogDesc`]) component
//! are loaded as an equivalent global volume (`priority = 0.0`, `weight = 1.0`,
//! every parameter overridden) so old RON scenes keep working without
//! migration.

use ornis_macros::RegisterComponent;
use serde::{Deserialize, Serialize};

use crate::scene::FogDesc;

pub use crate::fog_volume_blend::{
    PlacedFogVolume, blend_fog_volumes, blend_fog_volumes_in_order, sort_fog_volume_order,
};

#[path = "fog_volume_collect.rs"]
mod collect;
pub use collect::{
    collect_scene_fog_volumes, collect_scene_fog_volumes_into, collect_store_fog_volumes,
    collect_store_fog_volumes_into,
};

#[path = "fog_volume_filter.rs"]
mod filter;
pub use filter::{FogEntityFilter, collect_store_fog_volumes_filtered_into};

#[cfg(test)]
#[path = "fog_volume_tests.rs"]
mod tests;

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
#[serde(default)]
pub struct FogOverrides {
    /// Whether atmospheric fog is active.
    pub enabled: FogParameter<bool>,
    /// Linear-space base fog color.
    pub color: FogParameter<[f32; 3]>,
    /// Base exponential density at `base_height` in 1/m.
    pub density: FogParameter<f32>,
    /// Exponential vertical falloff in 1/m (`0.0` = uniform distance fog).
    pub height_falloff: FogParameter<f32>,
    /// Reference elevation in meters where density equals `density`.
    pub base_height: FogParameter<f32>,
    /// Whether to derive base fog color from the active sky's horizon radiance.
    pub use_sky_color: FogParameter<bool>,
    /// Directional sun inscattering multiplier.
    pub inscatter_intensity: FogParameter<f32>,
    /// Henyey–Greenstein phase asymmetry `g` in `(-1, 1)`.
    pub inscatter_anisotropy: FogParameter<f32>,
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
