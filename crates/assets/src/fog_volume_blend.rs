//! Per-camera CPU blending for HDRP-style height-fog volumes.

use glam::Vec3;
use ornis_core::GlobalTransform;

use crate::fog_volume::{FogOverrides, FogVolumeDesc, FogVolumeMode, FogVolumeShape};
use crate::scene::FogDesc;

/// One fog volume placed in world space with its deterministic tie-break key.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedFogVolume {
    /// Stable entity identifier (scene id from [`ornis_core::SceneEntityId`] /
    /// `EntityDesc::id`) used to break equal-priority ties deterministically
    /// across slot reuse.
    pub stable_id: String,
    /// World-space TRS pose of the volume entity (used by [`FogVolumeMode::Local`]).
    pub world_pose: GlobalTransform,
    /// Volume settings and parameter overrides.
    pub volume: FogVolumeDesc,
}

impl PlacedFogVolume {
    /// Effective interpolation weight `t = weight.clamp(0, 1) * local_blend` at `camera_pos`.
    #[must_use]
    pub fn effective_weight(&self, camera_pos: Vec3) -> f32 {
        let weight = if self.volume.weight.is_finite() {
            self.volume.weight.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if weight <= 0.0 {
            return 0.0;
        }
        let local = match self.volume.mode {
            FogVolumeMode::Global => 1.0,
            FogVolumeMode::Local {
                shape,
                blend_distance,
            } => local_shape_blend(shape, blend_distance, self.world_pose, camera_pos),
        };
        weight * local
    }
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
    let mut order: Vec<usize> = (0..volumes.len()).collect();
    sort_fog_volume_order(volumes, &mut order);
    blend_fog_volumes_in_order(volumes, &order, camera_pos)
}

/// Orders `volumes` by `(priority, stable_id)` ascending, writing the
/// permutation into `order`.
///
/// `order` is a reusable scratch buffer: its capacity is kept between calls,
/// so sorting once per frame does not allocate after the first frame. The
/// sort is unstable, which is deterministic because `(priority, stable_id)`
/// is compared in full and equal keys belong to interchangeable entries.
pub fn sort_fog_volume_order(volumes: &[PlacedFogVolume], order: &mut Vec<usize>) {
    order.clear();
    order.extend(0..volumes.len());
    order.sort_unstable_by(|&a, &b| {
        volumes[a]
            .volume
            .priority
            .total_cmp(&volumes[b].volume.priority)
            .then_with(|| volumes[a].stable_id.cmp(&volumes[b].stable_id))
    });
}

/// Blends `volumes` at `camera_pos` in the order given by `order`, as
/// produced by [`sort_fog_volume_order`].
///
/// Lets a frame sort once and blend the same ordering for every camera
/// without allocating or sorting again.
#[must_use]
pub fn blend_fog_volumes_in_order(
    volumes: &[PlacedFogVolume],
    order: &[usize],
    camera_pos: Vec3,
) -> FogDesc {
    let mut result = FogDesc::default();
    for &index in order {
        let placed = &volumes[index];
        let t = placed.effective_weight(camera_pos);
        if t > 0.0 {
            apply_fog_overrides(&mut result, &placed.volume.overrides, t);
        }
    }
    result
}

fn local_shape_blend(
    shape: FogVolumeShape,
    blend_distance: f32,
    world_pose: GlobalTransform,
    camera_pos: Vec3,
) -> f32 {
    let dist_sq = match shape {
        FogVolumeShape::Box { half_extents } => {
            let extents = Vec3::new(
                half_extents[0].max(0.0) * world_pose.scale.x.abs(),
                half_extents[1].max(0.0) * world_pose.scale.y.abs(),
                half_extents[2].max(0.0) * world_pose.scale.z.abs(),
            );
            let local_p =
                world_pose.rotation.get().inverse() * (camera_pos - world_pose.translation);
            (local_p.abs() - extents).max(Vec3::ZERO).length_squared()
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

fn apply_fog_overrides(target: &mut FogDesc, overrides: &FogOverrides, t: f32) {
    let lerp = |a: f32, b: f32| if t >= 1.0 { b } else { a + (b - a) * t };
    if overrides.enabled.override_state {
        target.enabled = overrides.enabled.value;
    }
    if overrides.color.override_state {
        target.color = [
            lerp(target.color[0], overrides.color.value[0]),
            lerp(target.color[1], overrides.color.value[1]),
            lerp(target.color[2], overrides.color.value[2]),
        ];
    }
    if overrides.density.override_state {
        target.density = lerp(target.density, overrides.density.value);
    }
    if overrides.height_falloff.override_state {
        target.height_falloff = lerp(target.height_falloff, overrides.height_falloff.value);
    }
    if overrides.base_height.override_state {
        target.base_height = lerp(target.base_height, overrides.base_height.value);
    }
    if overrides.use_sky_color.override_state {
        target.use_sky_color = overrides.use_sky_color.value;
    }
    if overrides.inscatter_intensity.override_state {
        target.inscatter_intensity = lerp(
            target.inscatter_intensity,
            overrides.inscatter_intensity.value,
        );
    }
    if overrides.inscatter_anisotropy.override_state {
        target.inscatter_anisotropy = lerp(
            target.inscatter_anisotropy,
            overrides.inscatter_anisotropy.value,
        );
    }
}
