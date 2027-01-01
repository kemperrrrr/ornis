//! The CPU reference of the volumetric fog: the walk along a view ray through
//! the froxel volume that the integration shader performs, and the mix it
//! produces.
//!
//! The reference assumes an unshadowed sun, so it matches the GPU when the
//! cascades are off.

use glam::Vec3;

use ornis_render_core::CameraUniform;

use crate::frame_passes::FogSettings;

use super::grid::{FROXEL_SLICES, band_weight, slice_depth, slice_far, slice_near};
use super::ray::{RaySetup, analytic_beyond, ray_setup};
use super::volume::{FroxelVolume, fog_density};

/// The shortest ray the fog is applied to.
const MIN_RAY_DIST: f32 = 1.0e-5;

/// The channels of a colour.
const RGB_CHANNELS: usize = 3;

/// The optical depth and the mean sun visibility along one view ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FroxelRay {
    /// The optical depth of the fog along the ray.
    pub optical_depth: f32,
    /// The sun visibility of the fog along the ray, weighted by the density.
    pub visibility: f32,
}

/// The walk of one view ray through the froxel volume.
///
/// Mirrors the integration shader: inside the grid the froxel replaces the
/// analytic fog, past the far edge the analytic fog continues, and the last
/// slices fade into it so the two meet without a seam.
// qual:allow(srp, max_parameters=6) reason: "the volume, the camera, the fog and one screen ray: the reference walk reads exactly those"
#[must_use]
pub fn froxel_ray(
    volume: &FroxelVolume,
    camera: &CameraUniform,
    settings: &FogSettings,
    u: f32,
    v: f32,
    depth: f32,
) -> FroxelRay {
    let tiles_x = volume.tiles_x();
    let tiles_y = volume.tiles_y();
    if tiles_x == 0 || tiles_y == 0 {
        return FroxelRay {
            optical_depth: 0.0,
            visibility: 1.0,
        };
    }
    let ray = ray_setup(camera, u, v, depth);
    if ray.dist < MIN_RAY_DIST {
        return FroxelRay {
            optical_depth: 0.0,
            visibility: 1.0,
        };
    }
    // The view depth grows along the ray at this rate per metre.
    let slope = ray.scene_depth / ray.dist;
    let tile_x = ((u * tiles_x as f32) as u32).min(tiles_x - 1);
    let tile_y = ((v * tiles_y as f32) as u32).min(tiles_y - 1);
    let delta = ray.world - ray.eye;
    let mut tau = 0.0;
    let mut sun = 0.0;
    let mut slice = 0u32;
    while slice < FROXEL_SLICES && slice_near(slice) < ray.scene_depth {
        let far = slice_far(slice);
        let reach = if far < ray.scene_depth {
            far
        } else {
            ray.scene_depth
        };
        let segment = (reach - slice_near(slice)) / slope;
        let mut density = volume.density_at(tile_x, tile_y, slice);
        let mut visibility = volume.visibility_at(tile_x, tile_y, slice);
        // The band at the far edge of the grid: the froxel fades into the
        // analytic fog, so the shadows it carries do not stop at the edge.
        let weight = band_weight(far);
        if weight < 1.0 {
            let height = ray.eye.y + delta.y * (slice_depth(slice) / ray.scene_depth);
            let analytic = fog_density(settings, height);
            density = weight * density + (1.0 - weight) * analytic;
            visibility = weight * visibility + (1.0 - weight);
        }
        tau += density * segment;
        sun += visibility * density * segment;
        slice += 1;
    }
    // Past the far edge of the grid the analytic fog continues.
    let beyond = analytic_beyond(&ray, settings);
    let optical_depth = tau + beyond;
    let visibility = if optical_depth > 0.0 {
        (sun + beyond) / optical_depth
    } else {
        1.0
    };
    FroxelRay {
        optical_depth,
        visibility,
    }
}

/// The froxel fog mixed over `color`, in linear HDR.
///
/// Mirrors the integration shader: the fog colour is the base colour plus the
/// Henyey–Greenstein sun inscattering, scaled by the visibility the ray met.
// qual:allow(srp, max_parameters=7) reason: "the HDR colour, the volume, the camera and the fog plus the screen ray: the shader's inputs"
#[must_use]
pub fn apply_froxel_fog(
    color: [f32; 3],
    camera: &CameraUniform,
    volume: &FroxelVolume,
    settings: &FogSettings,
    u: f32,
    v: f32,
    depth: f32,
) -> [f32; 3] {
    let setup = ray_setup(camera, u, v, depth);
    let ray = froxel_ray(volume, camera, settings, u, v, depth);
    let fog = fog_colour(&setup, settings, ray.visibility);
    let factor = fog_factor(setup.dist, ray.optical_depth);
    mix_colour(color, fog, factor)
}

/// The mix factor of the fog at `optical_depth`, or zero for a degenerate ray.
fn fog_factor(dist: f32, optical_depth: f32) -> f32 {
    if dist < MIN_RAY_DIST {
        0.0
    } else {
        1.0 - (-optical_depth).exp()
    }
}

/// The colour of the fog along the ray: the base colour plus the sun
/// inscattering, scaled by the visibility the ray met.
fn fog_colour(setup: &RaySetup, settings: &FogSettings, visibility: f32) -> [f32; 3] {
    let direction = view_direction(setup);
    let phase = sun_phase(direction, settings);
    let scale = sun_scale(phase, settings, visibility);
    scaled_colour(
        settings.color.as_array(),
        settings.sun_color.as_array(),
        scale,
    )
}

/// The unit direction of the view ray, or zero for a degenerate ray.
fn view_direction(setup: &RaySetup) -> Vec3 {
    if setup.dist < MIN_RAY_DIST {
        Vec3::ZERO
    } else {
        (setup.world - setup.eye) / setup.dist
    }
}

/// The Henyey–Greenstein phase of the sun against the view ray.
fn sun_phase(direction: Vec3, settings: &FogSettings) -> f32 {
    let cos_theta = sun_cosine(direction, settings.sun_direction);
    crate::fog::henyey_greenstein_phase(cos_theta, settings.inscatter_anisotropy)
}

/// The cosine of the angle between the view ray and the sun direction.
fn sun_cosine(direction: Vec3, sun_direction: [f32; 3]) -> f32 {
    let sun = Vec3::from_array(sun_direction);
    direction.dot(sun).clamp(-1.0, 1.0)
}

/// The sun inscattering scale at `phase` and `visibility`.
fn sun_scale(phase: f32, settings: &FogSettings, visibility: f32) -> f32 {
    phase * settings.inscatter_intensity * visibility
}

/// The fog colour: the base colour plus the sun colour scaled by `scale`.
fn scaled_colour(base: [f32; 3], sun: [f32; 3], scale: f32) -> [f32; 3] {
    let mut fog = [0.0f32; RGB_CHANNELS];
    for channel in 0..RGB_CHANNELS {
        fog[channel] = base[channel] + sun[channel] * scale;
    }
    fog
}

/// The colour mixed over `color` by the fog.
fn mix_colour(color: [f32; 3], fog: [f32; 3], factor: f32) -> [f32; 3] {
    let mut out = [0.0f32; RGB_CHANNELS];
    for channel in 0..RGB_CHANNELS {
        out[channel] = color[channel] + (fog[channel] - color[channel]) * factor;
    }
    out
}
