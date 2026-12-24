//! Sprite-sheet frame lookup: one texture plus a uniform grid of frames.
//!
//! A sheet is described in texels (texture size, frame size, optional margin
//! around the grid and spacing between frames) and hands out normalized
//! [`UvRect`]s. Texture space is the renderer's: `u` grows right, `v` grows
//! down, so [`UvRect::min`] is the frame's top-left corner.

use crate::textures::TextureHandle;

/// Half of a span: centre and half-extent math.
const HALF: f32 = 0.5;

/// Rejected sprite-sheet geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SheetError {
    /// The frame, margin or texture size has a zero extent.
    #[error("sprite sheet has a zero extent (texture {texture:?}, frame {frame:?})")]
    ZeroExtent {
        /// Texture size in texels.
        texture: [u32; 2],
        /// Frame size in texels.
        frame: [u32; 2],
    },
    /// The texture is too small for even one frame plus the margin.
    #[error("texture {texture:?} cannot hold a {frame:?} frame with margin {margin:?}")]
    TooSmall {
        /// Texture size in texels.
        texture: [u32; 2],
        /// Frame size in texels.
        frame: [u32; 2],
        /// Margin around the grid in texels.
        margin: [u32; 2],
    },
}

/// Normalized texture-coordinate rectangle of one sprite frame.
///
/// `min` is the top-left corner and `max` the bottom-right one in texture
/// space (`v` down). The rectangle is half-open in texel terms: a frame of
/// `n` texels spans exactly `n / texture` of the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvRect {
    /// Top-left corner.
    pub min: [f32; 2],
    /// Bottom-right corner.
    pub max: [f32; 2],
}

impl UvRect {
    /// The whole texture.
    pub const FULL: Self = Self {
        min: [0.0, 0.0],
        max: [1.0, 1.0],
    };

    /// Rectangle from its corners (no normalization: `min` may exceed
    /// `max`, which is how a flip is expressed).
    pub fn new(min: [f32; 2], max: [f32; 2]) -> Self {
        Self { min, max }
    }

    /// Rectangle covering texel rectangle `rect = [x, y, width, height]` of a
    /// `texture_size` texture.
    pub fn from_texels(rect: [u32; 4], texture_size: [u32; 2]) -> Self {
        let [x, y, w, h] = rect;
        let [tw, th] = texture_size;
        // A zero texture cannot be sampled; callers validate sizes through
        // SpriteSheet, so this mirrors the division rather than hiding it.
        // The far edge is summed in `u64`, so a rectangle near `u32::MAX`
        // cannot overflow the addition.
        let scale = |v: u64, total: u32| {
            if total == 0 {
                0.0
            } else {
                v as f32 / total as f32
            }
        };
        Self {
            min: [scale(u64::from(x), tw), scale(u64::from(y), th)],
            max: [
                scale(u64::from(x) + u64::from(w), tw),
                scale(u64::from(y) + u64::from(h), th),
            ],
        }
    }

    /// Width and height in normalized units (non-negative even when flipped).
    pub fn size(&self) -> [f32; 2] {
        [
            (self.max[0] - self.min[0]).abs(),
            (self.max[1] - self.min[1]).abs(),
        ]
    }

    /// Mirrored rectangle: `flip_x` swaps the `u` corners, `flip_y` the `v`
    /// ones.
    pub fn flipped(self, flip_x: bool, flip_y: bool) -> Self {
        let mut min = self.min;
        let mut max = self.max;
        if flip_x {
            core::mem::swap(&mut min[0], &mut max[0]);
        }
        if flip_y {
            core::mem::swap(&mut min[1], &mut max[1]);
        }
        Self { min, max }
    }

    /// Rectangle shrunk by `inset` on every side, clamped to stay
    /// non-inverted: a half-texel inset keeps linear sampling from bleeding
    /// neighbouring frames in. A flipped rectangle keeps its orientation.
    /// A negative `inset` grows the rectangle instead.
    pub fn inset(self, inset: [f32; 2]) -> Self {
        let shrink = |a: f32, b: f32, amount: f32| {
            let flipped = a > b;
            let (lo, hi) = if flipped { (b, a) } else { (a, b) };
            let half = (hi - lo) * HALF;
            let amount = amount.min(half);
            if flipped {
                (hi - amount, lo + amount)
            } else {
                (lo + amount, hi - amount)
            }
        };
        let (x0, x1) = shrink(self.min[0], self.max[0], inset[0]);
        let (y0, y1) = shrink(self.min[1], self.max[1], inset[1]);
        Self {
            min: [x0, y0],
            max: [x1, y1],
        }
    }
}

/// Frames of one texture laid out on a uniform grid.
///
/// The grid is `columns × rows` frames of `frame` texels, starting after
/// `margin` and separated by `spacing`. Fields are the validated constructor
/// inputs plus the derived grid shape: treat them as read-only and build
/// sheets through [`SpriteSheet::new`] / [`SpriteSheet::with_padding`], which
/// keep `columns`/`rows` consistent with the texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpriteSheet {
    /// Texture the frames live in.
    pub texture: TextureHandle,
    /// Texture size in texels.
    pub texture_size: [u32; 2],
    /// Frame size in texels.
    pub frame: [u32; 2],
    /// Margin around the grid in texels.
    pub margin: [u32; 2],
    /// Spacing between frames in texels.
    pub spacing: [u32; 2],
    /// Frames per row.
    pub columns: u32,
    /// Rows of frames.
    pub rows: u32,
}

impl SpriteSheet {
    /// Tight grid (no margin, no spacing) of `frame`-sized frames.
    ///
    /// # Errors
    ///
    /// [`SheetError::ZeroExtent`] for a zero texture or frame,
    /// [`SheetError::TooSmall`] when not even one frame fits.
    pub fn new(
        texture: TextureHandle,
        texture_size: [u32; 2],
        frame: [u32; 2],
    ) -> Result<Self, SheetError> {
        Self::with_padding(texture, texture_size, frame, [0, 0], [0, 0])
    }

    /// Grid with `margin` around it and `spacing` between frames.
    ///
    /// # Errors
    ///
    /// [`SheetError::ZeroExtent`] for a zero texture or frame,
    /// [`SheetError::TooSmall`] when not even one frame fits.
    pub fn with_padding(
        texture: TextureHandle,
        texture_size: [u32; 2],
        frame: [u32; 2],
        margin: [u32; 2],
        spacing: [u32; 2],
    ) -> Result<Self, SheetError> {
        if texture_size.contains(&0) || frame.contains(&0) {
            return Err(SheetError::ZeroExtent {
                texture: texture_size,
                frame,
            });
        }
        let columns = grid_axis(texture_size[0], frame[0], margin[0], spacing[0]);
        let rows = grid_axis(texture_size[1], frame[1], margin[1], spacing[1]);
        match (columns, rows) {
            (Some(columns), Some(rows)) => Ok(Self {
                texture,
                texture_size,
                frame,
                margin,
                spacing,
                columns,
                rows,
            }),
            _ => Err(SheetError::TooSmall {
                texture: texture_size,
                frame,
                margin,
            }),
        }
    }

    /// Number of frames, saturating at [`u32::MAX`] for grids whose product
    /// does not fit.
    pub fn frame_count(&self) -> u32 {
        self.columns.saturating_mul(self.rows)
    }

    /// UV rectangle of frame `index` in row-major order, or `None` when the
    /// index is past [`Self::frame_count`].
    pub fn frame(&self, index: u32) -> Option<UvRect> {
        if index >= self.frame_count() {
            return None;
        }
        self.frame_xy(index % self.columns, index / self.columns)
    }

    /// UV rectangle of the frame at `(column, row)`, or `None` outside the
    /// grid.
    pub fn frame_xy(&self, column: u32, row: u32) -> Option<UvRect> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        // Texel offsets are computed in `u64`: `frame + spacing` and the
        // products cannot overflow for any `u32` input, and a frame that
        // starts past the last addressable texel is reported as absent.
        let offset = |margin: u32, index: u32, frame: u32, spacing: u32| {
            u64::from(margin) + u64::from(index) * (u64::from(frame) + u64::from(spacing))
        };
        let x = offset(self.margin[0], column, self.frame[0], self.spacing[0]);
        let y = offset(self.margin[1], row, self.frame[1], self.spacing[1]);
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return None;
        };
        Some(UvRect::from_texels(
            [x, y, self.frame[0], self.frame[1]],
            self.texture_size,
        ))
    }
}

/// Frames that fit along one axis, or `None` when not even one does.
fn grid_axis(size: u32, frame: u32, margin: u32, spacing: u32) -> Option<u32> {
    let usable = u64::from(size).checked_sub(2 * u64::from(margin))?;
    let usable = u32::try_from(usable).ok()?;
    if usable < frame {
        return None;
    }
    let pitch = u64::from(frame) + u64::from(spacing);
    u32::try_from(u64::from(usable - frame) / pitch + 1).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> SpriteSheet {
        // 2x2 frames of 4x4 texels in a 8x8 texture.
        SpriteSheet::new(TextureHandle::from_raw(0), [8, 8], [4, 4]).expect("sheet fits")
    }

    #[test]
    fn grid_counts_frames_with_margin_and_spacing() {
        let padded =
            SpriteSheet::with_padding(TextureHandle::from_raw(1), [11, 11], [4, 4], [1, 1], [1, 1])
                .expect("sheet fits");
        // usable = 9: frames at 1 and 6 texels.
        assert_eq!((padded.columns, padded.rows), (2, 2));
        assert_eq!(padded.frame_count(), 4);
        assert_eq!(
            padded.frame_xy(1, 1).expect("in grid").min,
            [6.0 / 11.0, 6.0 / 11.0]
        );
    }

    #[test]
    fn rejects_zero_and_too_small_sheets() {
        let h = TextureHandle::from_raw(0);
        assert_eq!(
            SpriteSheet::new(h, [0, 4], [4, 4]),
            Err(SheetError::ZeroExtent {
                texture: [0, 4],
                frame: [4, 4]
            })
        );
        assert!(matches!(
            SpriteSheet::new(h, [3, 4], [4, 4]),
            Err(SheetError::TooSmall { .. })
        ));
        // Margin larger than the texture is a too-small sheet, not an
        // arithmetic underflow.
        assert!(matches!(
            SpriteSheet::with_padding(h, [4, 4], [4, 4], [3, 0], [0, 0]),
            Err(SheetError::TooSmall { .. })
        ));
    }

    #[test]
    fn frames_are_row_major_and_bounded() {
        let sheet = sheet();
        assert_eq!(sheet.frame(0).expect("frame").min, [0.0, 0.0]);
        assert_eq!(sheet.frame(1).expect("frame").min, [0.5, 0.0]);
        assert_eq!(sheet.frame(2).expect("frame").min, [0.0, 0.5]);
        assert_eq!(sheet.frame(3).expect("frame").max, [1.0, 1.0]);
        assert!(sheet.frame(4).is_none());
        assert!(sheet.frame_xy(2, 0).is_none());
    }

    #[test]
    fn flip_swaps_the_requested_corners_only() {
        let uv = UvRect::new([0.25, 0.5], [0.75, 1.0]);
        assert_eq!(
            uv.flipped(true, false),
            UvRect::new([0.75, 0.5], [0.25, 1.0])
        );
        assert_eq!(
            uv.flipped(false, true),
            UvRect::new([0.25, 1.0], [0.75, 0.5])
        );
        assert_eq!(
            uv.flipped(true, true),
            UvRect::new([0.75, 1.0], [0.25, 0.5])
        );
        assert_eq!(uv.size(), [0.5, 0.5]);
        assert_eq!(uv.flipped(true, true).size(), [0.5, 0.5]);
    }

    #[test]
    fn inset_shrinks_and_never_inverts() {
        let uv = UvRect::new([0.0, 0.0], [0.5, 0.5]);
        let half = uv.inset([0.1, 0.1]);
        assert_eq!(half, UvRect::new([0.1, 0.1], [0.4, 0.4]));
        // Insets larger than half the extent clamp to the centre.
        let clamped = uv.inset([1.0, 1.0]);
        assert_eq!(clamped, UvRect::new([0.25, 0.25], [0.25, 0.25]));
        // A flipped rectangle stays flipped and shrinks inward.
        let flipped = UvRect::new([0.5, 0.5], [0.0, 0.0]).inset([0.1, 0.1]);
        assert_eq!(flipped, UvRect::new([0.4, 0.4], [0.1, 0.1]));
    }
}

#[cfg(test)]
mod overflow_tests {
    use super::*;

    #[test]
    fn huge_margin_and_spacing_do_not_overflow() {
        let h = TextureHandle::from_raw(0);
        assert!(matches!(
            SpriteSheet::with_padding(h, [8, 8], [4, 4], [u32::MAX, 0], [0, 0]),
            Err(SheetError::TooSmall { .. })
        ));
        // spacing = u32::MAX leaves room for one frame per axis.
        let sheet = SpriteSheet::with_padding(h, [8, 8], [4, 4], [0, 0], [u32::MAX, u32::MAX])
            .expect("one frame fits");
        assert_eq!((sheet.columns, sheet.rows), (1, 1));
        assert_eq!(sheet.frame(0).expect("frame").max, [0.5, 0.5]);
        assert!(sheet.frame_xy(1, 0).is_none());
    }

    #[test]
    fn texel_rectangle_past_u32_max_keeps_its_far_edge() {
        // `x + w` overflows `u32`; the far edge must stay past the near one
        // (and past the texture edge) instead of wrapping to zero.
        // (f32 cannot separate `x` and `x + 4` at this magnitude, so the
        // check is that the edge did not wrap back to zero.)
        let uv = UvRect::from_texels([u32::MAX - 1, 0, 4, 1], [16, 4]);
        assert!(uv.max[0] >= uv.min[0], "{uv:?}");
        assert!(uv.max[0] > 1.0, "{uv:?}");
    }
}
