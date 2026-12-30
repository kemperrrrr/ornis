//! Fullscreen transition fade of the HDR composite (#502).
//!
//! Kept beside the composite kernel so the entry file stays under the module
//! budget; the translator links every file of the crate into one wasm module.

use ornis_gpu_shader::{Uniform, Vec3};

use crate::GradeParams;

/// Field index of the fullscreen fade slot in [`GradeParams`].
const GRADE_FADE: usize = 8;
/// Lane of the fade opacity in the fade slot.
const FADE_ALPHA_LANE: usize = 3;

/// Mixes `color` toward the fade color stored in the grade uniform.
///
/// A non-positive alpha returns `color` untouched, so a disabled fade
/// leaves the frame bit-identical.
pub(crate) fn apply_screen_fade(color: Vec3, grade_params: &Uniform<GradeParams, 0, 6>) -> Vec3 {
    let alpha = grade_params.vec4_lane::<GRADE_FADE, FADE_ALPHA_LANE>();
    if alpha > 0.0 {
        let one_minus = 1.0 - alpha;
        Vec3::new(
            color.x * one_minus + grade_params.vec4_lane::<GRADE_FADE, 0>() * alpha,
            color.y * one_minus + grade_params.vec4_lane::<GRADE_FADE, 1>() * alpha,
            color.z * one_minus + grade_params.vec4_lane::<GRADE_FADE, 2>() * alpha,
        )
    } else {
        color
    }
}
