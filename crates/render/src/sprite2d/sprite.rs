//! One 2D sprite: an atlas frame drawn as a tinted quad in world space.

use super::atlas::UvRect;

/// How a sprite's fragments combine with the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SpriteBlend {
    /// Straight alpha: `src * src_alpha + dst * (1 - src_alpha)`.
    #[default]
    Alpha,
    /// Additive: `src * src_alpha + dst` (glow, light, particles).
    Additive,
    /// Replace: no blending (opaque backgrounds, masks).
    Opaque,
}

/// One textured, tinted quad in 2D world space.
///
/// `position` is where `anchor` lands: `[0, 0]` is the quad's top-left
/// corner, `[0.5, 0.5]` its centre (the default) and `[1, 1]` its
/// bottom-right. `size` is in world units and may be negative to mirror the
/// quad. `color` is a linear RGBA tint multiplied with the sampled texel;
/// `layer` orders sprites (higher draws later, on top).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sprite {
    /// World position of the anchor point.
    pub position: [f32; 2],
    /// Quad extent in world units.
    pub size: [f32; 2],
    /// Anchor in normalized quad coordinates (top-left origin).
    pub anchor: [f32; 2],
    /// Atlas region to sample.
    pub uv: UvRect,
    /// Linear RGBA multiply of the sampled texel.
    pub color: [f32; 4],
    /// Draw order key: larger layers draw later.
    pub layer: i32,
    /// Blend mode of the quad.
    pub blend: SpriteBlend,
}

// qual:allow(dry, boilerplate) reason: "a fluent builder per sprite property is the API; a derive would hide the per-field semantics"
impl Sprite {
    /// White, centred, alpha-blended sprite of `size` showing `uv`.
    pub fn new(uv: UvRect, size: [f32; 2]) -> Self {
        Self {
            position: [0.0, 0.0],
            size,
            anchor: [0.5, 0.5],
            uv,
            color: [1.0; 4],
            layer: 0,
            blend: SpriteBlend::Alpha,
        }
    }

    /// Moves the anchor point to `position`.
    #[must_use]
    // qual:api — fluent host API, not called inside this crate.
    pub fn at(mut self, position: [f32; 2]) -> Self {
        self.position = position;
        self
    }

    /// Sets the anchor (quad fraction that lands on `position`).
    #[must_use]
    // qual:api — fluent host API, not called inside this crate.
    pub fn anchored(mut self, anchor: [f32; 2]) -> Self {
        self.anchor = anchor;
        self
    }

    /// Sets the linear RGBA tint.
    #[must_use]
    pub fn colored(mut self, color: [f32; 4]) -> Self {
        self.color = color;
        self
    }

    /// Keeps the tint's RGB and replaces alpha with `opacity` clamped to
    /// `0..=1`.
    #[must_use]
    // qual:api — fluent host API, not called inside this crate.
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.color[3] = opacity.clamp(0.0, 1.0);
        self
    }

    /// Sets the draw-order layer.
    #[must_use]
    pub fn on_layer(mut self, layer: i32) -> Self {
        self.layer = layer;
        self
    }

    /// Sets the blend mode.
    #[must_use]
    pub fn blended(mut self, blend: SpriteBlend) -> Self {
        self.blend = blend;
        self
    }

    /// Mirrors the sampled region horizontally and/or vertically.
    #[must_use]
    // qual:api — fluent host API, not called inside this crate.
    pub fn flipped(mut self, flip_x: bool, flip_y: bool) -> Self {
        self.uv = self.uv.flipped(flip_x, flip_y);
        self
    }

    /// Quad corners in world space: top-left, top-right, bottom-left,
    /// bottom-right.
    pub fn corners(&self) -> [[f32; 2]; 4] {
        let left = self.position[0] - self.anchor[0] * self.size[0];
        let top = self.position[1] - self.anchor[1] * self.size[1];
        let right = left + self.size[0];
        let bottom = top + self.size[1];
        [[left, top], [right, top], [left, bottom], [right, bottom]]
    }

    /// UV corner for the `(right, bottom)` corner flags: a flipped
    /// rectangle has `min > max`, so the mapping mirrors for free.
    pub fn uv_at(&self, right: bool, bottom: bool) -> [f32; 2] {
        [
            if right {
                self.uv.max[0]
            } else {
                self.uv.min[0]
            },
            if bottom {
                self.uv.max[1]
            } else {
                self.uv.min[1]
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uv() -> UvRect {
        UvRect::new([0.25, 0.5], [0.75, 1.0])
    }

    #[test]
    fn default_sprite_is_centred_white_alpha() {
        let sprite = Sprite::new(uv(), [16.0, 8.0]);
        assert_eq!(sprite.anchor, [0.5, 0.5]);
        assert_eq!(sprite.color, [1.0; 4]);
        assert_eq!(sprite.layer, 0);
        assert_eq!(sprite.blend, SpriteBlend::Alpha);
        assert_eq!(
            sprite.corners(),
            [[-8.0, -4.0], [8.0, -4.0], [-8.0, 4.0], [8.0, 4.0]]
        );
    }

    #[test]
    fn anchor_moves_the_quad_relative_to_position() {
        let sprite = Sprite::new(uv(), [10.0, 20.0])
            .at([100.0, 50.0])
            .anchored([0.0, 0.0]);
        assert_eq!(sprite.corners()[0], [100.0, 50.0]);
        assert_eq!(sprite.corners()[3], [110.0, 70.0]);
    }

    #[test]
    fn uv_corners_follow_flip_and_orientation() {
        let sprite = Sprite::new(uv(), [1.0, 1.0]);
        assert_eq!(sprite.uv_at(false, false), [0.25, 0.5]);
        assert_eq!(sprite.uv_at(true, true), [0.75, 1.0]);
        let flipped = sprite.flipped(true, false);
        assert_eq!(flipped.uv_at(false, false), [0.75, 0.5]);
        assert_eq!(flipped.uv_at(true, true), [0.25, 1.0]);
    }

    #[test]
    fn opacity_clamps_and_builders_chain() {
        let sprite = Sprite::new(uv(), [1.0, 1.0])
            .with_opacity(2.0)
            .on_layer(-3)
            .blended(SpriteBlend::Additive)
            .colored([0.1, 0.2, 0.3, 0.4]);
        assert_eq!(sprite.color, [0.1, 0.2, 0.3, 0.4]);
        assert_eq!(sprite.layer, -3);
        assert_eq!(sprite.blend, SpriteBlend::Additive);
        assert_eq!(
            Sprite::new(uv(), [1.0, 1.0]).with_opacity(-1.0).color[3],
            0.0
        );
    }
}
