//! The height-fog profile the froxel kernels read.
//!
//! Both kernels need the density of the fog at a world height: the injection
//! writes it into every froxel, the integration uses it where the froxel grid
//! fades into the analytic fog. The profile lives here so the two agree — and
//! so they agree with the analytic fog, whose falloff this mirrors.

use ornis_gpu_shader::{clamp, exp};

/// The largest exponent the density falloff is allowed to reach.
///
/// Without the clamp the exponential of a steep falloff overflows to infinity
/// and the froxel carries a density no ray can integrate.
const MAX_EXPONENT: f32 = 80.0;

/// The height-fog density at a world height.
///
/// `density` is the base density, `falloff` the steepness of the falloff and
/// `base_height` the height the density is measured at. A falloff of zero means
/// a uniform density.
#[inline(always)]
pub fn fog_density(density: f32, falloff: f32, base_height: f32, height: f32) -> f32 {
    if falloff <= 0.0 {
        return density;
    }
    let exponent = -falloff * (height - base_height);
    density * exp(clamp(exponent, -MAX_EXPONENT, MAX_EXPONENT))
}
