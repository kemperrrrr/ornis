//! Linear RGB color of a fullscreen screen transition.

/// Linear RGB color used by a fullscreen [`crate::scene::Transition::Fade`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeColor([f32; 3]);

impl FadeColor {
    /// Solid black (`[0.0, 0.0, 0.0]`), the default transition color.
    pub const BLACK: Self = Self([0.0, 0.0, 0.0]);
    /// Solid white (`[1.0, 1.0, 1.0]`).
    pub const WHITE: Self = Self([1.0, 1.0, 1.0]);

    /// Builds a fade color from linear RGB channels, clamping to `[0.0, 1.0]`.
    /// Non-finite channels are replaced with `0.0`.
    #[must_use]
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        let sanitize = |c: f32| {
            if c.is_finite() {
                c.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        Self([sanitize(r), sanitize(g), sanitize(b)])
    }

    /// Raw linear RGB array `[r, g, b]` in `[0.0, 1.0]`.
    #[must_use]
    pub const fn to_array(self) -> [f32; 3] {
        self.0
    }
}

impl Default for FadeColor {
    fn default() -> Self {
        Self::BLACK
    }
}
