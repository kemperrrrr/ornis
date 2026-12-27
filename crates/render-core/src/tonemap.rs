//! Pure tone-mapping math shared across post-processing and shader tests.

/// ACES filmic tone-mapping curve (Narkowicz approximation), HDR -> LDR.
const ACES_FIT_A: f32 = 2.51;
const ACES_FIT_B: f32 = 0.03;
const ACES_FIT_C: f32 = 2.43;
const ACES_FIT_D: f32 = 0.59;
const ACES_FIT_E: f32 = 0.14;

/// ACES filmic tone-mapping curve (Narkowicz approximation), HDR -> LDR.
#[must_use]
pub fn aces_tonemap(color: glam::Vec3) -> glam::Vec3 {
    color * (ACES_FIT_A * color + ACES_FIT_B)
        / (color * (ACES_FIT_C * color + ACES_FIT_D) + ACES_FIT_E)
}
