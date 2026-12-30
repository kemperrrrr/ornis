//! Fullscreen fade overlay applied as a final pass at the end of the frame.
//!
//! When [`ScreenFade::alpha`] is zero ([`ScreenFade::OFF`], the default), the
//! composite shader skips the blend branch completely so the output frame is
//! bit-identical to a frame with no fade. Non-zero values linearly mix the
//! display-referred composite output toward [`ScreenFade::color`] (linear RGB).

use ornis_core::Clamped01;
use serde::{Deserialize, Serialize};

/// Fullscreen fade overlay consumed by the HDR composite pass.
///
/// Insert as an ECS resource on [`ornis_core::World`] (or call
/// `Renderer3D::set_screen_fade`) to drive smooth scene transitions. When
/// absent or [`ScreenFade::OFF`], the composite skips the fade branch so the
/// frame is bit-identical to the unfaded path.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScreenFade {
    /// Target fade color in linear RGB (default: black `[0.0, 0.0, 0.0]`).
    pub color: [f32; 3],
    /// Opacity in `[0.0, 1.0]`: `0.0` disables the fade (no-op), `1.0` covers
    /// the frame with [`Self::color`].
    pub alpha: Clamped01,
}

impl ScreenFade {
    /// Disabled fade (zero opacity, exact no-op in the composite shader).
    pub const OFF: Self = Self {
        color: [0.0, 0.0, 0.0],
        alpha: Clamped01::ZERO,
    };

    /// Builds a fade toward linear RGB `color` with opacity `alpha`.
    #[must_use]
    pub fn new(color: [f32; 3], alpha: Clamped01) -> Self {
        Self {
            color: color.map(|c| {
                if c.is_finite() {
                    c.clamp(0.0, 1.0)
                } else {
                    0.0
                }
            }),
            alpha,
        }
    }

    /// Convenience constructor for a fade to black at `alpha`.
    #[must_use]
    pub fn black(alpha: Clamped01) -> Self {
        Self {
            color: [0.0, 0.0, 0.0],
            alpha,
        }
    }

    /// Whether the fade modifies the rendered frame (`alpha > 0.0`).
    #[must_use]
    pub fn is_active(self) -> bool {
        self.alpha.get() > 0.0
    }

    /// Packs into the `vec4<f32>` slot `[r, g, b, alpha]` read by the shader.
    #[must_use]
    pub fn to_uniform(self) -> [f32; 4] {
        let a = self.alpha.get();
        if a <= 0.0 {
            return [0.0, 0.0, 0.0, 0.0];
        }
        [
            if self.color[0].is_finite() {
                self.color[0].clamp(0.0, 1.0)
            } else {
                0.0
            },
            if self.color[1].is_finite() {
                self.color[1].clamp(0.0, 1.0)
            } else {
                0.0
            },
            if self.color[2].is_finite() {
                self.color[2].clamp(0.0, 1.0)
            } else {
                0.0
            },
            a,
        ]
    }

    /// CPU reference of the linear-light fade blend (`SrcAlpha` / `OneMinusSrcAlpha`).
    ///
    /// Returns `pixel` untouched (bit-identical) when `alpha == 0.0`.
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn apply_pixel(self, pixel: [f32; 3]) -> [f32; 3] {
        let a = self.alpha.get();
        if a <= 0.0 {
            return pixel;
        }
        let u = self.to_uniform();
        let inv = 1.0 - a;
        [
            pixel[0] * inv + u[0] * a,
            pixel[1] * inv + u[1] * a,
            pixel[2] * inv + u[2] * a,
        ]
    }
}

impl Default for ScreenFade {
    fn default() -> Self {
        Self::OFF
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_fade_is_bit_identical_and_zero_uniform() {
        let pixel = [0.123_456_79, 0.5, 0.987_654_3];
        assert_eq!(ScreenFade::OFF.apply_pixel(pixel), pixel);
        assert_eq!(ScreenFade::OFF.to_uniform(), [0.0, 0.0, 0.0, 0.0]);
        assert!(!ScreenFade::OFF.is_active());
    }

    #[test]
    fn black_fade_scales_linearly_to_black() {
        let pixel = [0.8, 0.4, 0.2];
        let half = ScreenFade::black(Clamped01::new(0.5)).apply_pixel(pixel);
        assert!((half[0] - 0.4).abs() < 1e-6);
        assert!((half[1] - 0.2).abs() < 1e-6);
        assert!((half[2] - 0.1).abs() < 1e-6);
        assert_eq!(
            ScreenFade::black(Clamped01::ONE).apply_pixel(pixel),
            [0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn colored_fade_blends_toward_target_color() {
        let fade = ScreenFade::new([1.0, 0.5, 0.25], Clamped01::ONE);
        assert_eq!(fade.apply_pixel([0.2, 0.3, 0.4]), [1.0, 0.5, 0.25]);
    }
}
