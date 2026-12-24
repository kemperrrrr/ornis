//! Tile set: one texture holding a uniform grid of square tiles.
//!
//! A tile is addressed by [`TileId`] (row-major index) and comes back as a
//! normalized [`TileUv`] rectangle. Texture space is the renderer's: `u`
//! grows right, `v` grows down, so `min` is the tile's top-left corner.

use crate::textures::TextureHandle;

/// Half of a span: centre and half-extent math.
const HALF: f32 = 0.5;

/// Rejected tile-set geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TileSetError {
    /// The tile or texture size has a zero extent.
    #[error("tile set has a zero extent (texture {texture:?}, tile {tile:?})")]
    ZeroExtent {
        /// Texture size in texels.
        texture: [u32; 2],
        /// Tile size in texels.
        tile: [u32; 2],
    },
    /// The texture cannot hold even one tile plus the margin.
    #[error("texture {texture:?} cannot hold a {tile:?} tile with margin {margin:?}")]
    TooSmall {
        /// Texture size in texels.
        texture: [u32; 2],
        /// Tile size in texels.
        tile: [u32; 2],
        /// Margin around the grid in texels.
        margin: [u32; 2],
    },
}

/// Index of one tile in a [`TileSet`] (row-major).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId(u32);

impl TileId {
    /// Wraps a raw tile index.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Raw tile index.
    // qual:api — host-side conversion, not called inside this crate.
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}

/// Normalized texture rectangle of one tile.
///
/// `min` is the top-left corner and `max` the bottom-right one (`v` down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileUv {
    /// Top-left corner.
    pub min: [f32; 2],
    /// Bottom-right corner.
    pub max: [f32; 2],
}

impl TileUv {
    /// Rectangle from texel rectangle `[x, y, width, height]`.
    ///
    /// The math runs in `u64`, so a far corner past `u32::MAX` texels (only
    /// reachable through inconsistent public fields) does not wrap.
    pub fn from_texels(rect: [u32; 4], texture_size: [u32; 2]) -> Self {
        let scale = |v: u64, total: u32| {
            if total == 0 {
                0.0
            } else {
                v as f32 / total as f32
            }
        };
        let (x, y) = (u64::from(rect[0]), u64::from(rect[1]));
        Self {
            min: [scale(x, texture_size[0]), scale(y, texture_size[1])],
            max: [
                scale(x + u64::from(rect[2]), texture_size[0]),
                scale(y + u64::from(rect[3]), texture_size[1]),
            ],
        }
    }

    /// Width and height in normalized units.
    pub fn size(&self) -> [f32; 2] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1]]
    }

    /// Rectangle shrunk by `inset` per side, clamped to half the extent:
    /// a half-texel inset keeps linear sampling inside the tile.
    pub fn inset(self, inset: [f32; 2]) -> Self {
        let shrink = |lo: f32, hi: f32, amount: f32| {
            let amount = amount.min((hi - lo) * HALF);
            (lo + amount, hi - amount)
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
/// Built through [`TileSet::new`] / [`TileSet::with_padding`]: the derived
/// `columns`/`rows` must stay consistent with the texture, so the fields are
/// read-only by convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileSet {
    /// Texture the tiles live in.
    pub texture: TextureHandle,
    /// Texture size in texels.
    pub texture_size: [u32; 2],
    /// Tile size in texels.
    pub tile_size: [u32; 2],
    /// Margin around the grid in texels.
    pub margin: [u32; 2],
    /// Spacing between tiles in texels.
    pub spacing: [u32; 2],
    /// Tiles per row.
    pub columns: u32,
    /// Rows of tiles.
    pub rows: u32,
}

impl TileSet {
    /// Tight grid (no margin, no spacing) of `tile_size` tiles.
    ///
    /// # Errors
    ///
    /// [`TileSetError::ZeroExtent`] for a zero texture or tile,
    /// [`TileSetError::TooSmall`] when not even one tile fits.
    pub fn new(
        texture: TextureHandle,
        texture_size: [u32; 2],
        tile_size: [u32; 2],
    ) -> Result<Self, TileSetError> {
        Self::with_padding(texture, texture_size, tile_size, [0, 0], [0, 0])
    }

    /// Grid with `margin` around it and `spacing` between tiles.
    ///
    /// # Errors
    ///
    /// [`TileSetError::ZeroExtent`] for a zero texture or tile,
    /// [`TileSetError::TooSmall`] when not even one tile fits.
    pub fn with_padding(
        texture: TextureHandle,
        texture_size: [u32; 2],
        tile_size: [u32; 2],
        margin: [u32; 2],
        spacing: [u32; 2],
    ) -> Result<Self, TileSetError> {
        if texture_size.contains(&0) || tile_size.contains(&0) {
            return Err(TileSetError::ZeroExtent {
                texture: texture_size,
                tile: tile_size,
            });
        }
        let columns = grid_axis(texture_size[0], tile_size[0], margin[0], spacing[0]);
        let rows = grid_axis(texture_size[1], tile_size[1], margin[1], spacing[1]);
        match (columns, rows) {
            (Some(columns), Some(rows)) => Ok(Self {
                texture,
                texture_size,
                tile_size,
                margin,
                spacing,
                columns,
                rows,
            }),
            _ => Err(TileSetError::TooSmall {
                texture: texture_size,
                tile: tile_size,
                margin,
            }),
        }
    }

    /// Number of tiles in the set. Counted in `u64`: two large axes can
    /// exceed `u32::MAX`.
    pub fn tile_count(&self) -> u64 {
        u64::from(self.columns) * u64::from(self.rows)
    }

    /// UV rectangle of `tile`, or `None` past the end.
    pub fn uv(&self, tile: TileId) -> Option<TileUv> {
        if u64::from(tile.0) >= self.tile_count() {
            return None;
        }
        self.uv_xy(tile.0 % self.columns, tile.0 / self.columns)
    }

    /// UV rectangle of the tile at `(column, row)`, or `None` outside the
    /// grid.
    pub fn uv_xy(&self, column: u32, row: u32) -> Option<TileUv> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        let origin = |axis: usize, index: u32| {
            u64::from(self.margin[axis])
                + u64::from(index)
                    * (u64::from(self.tile_size[axis]) + u64::from(self.spacing[axis]))
        };
        // A tile origin beyond `u32::MAX` texels lies outside any texture
        // (reachable only through inconsistent public fields).
        let x = u32::try_from(origin(0, column)).ok()?;
        let y = u32::try_from(origin(1, row)).ok()?;
        Some(TileUv::from_texels(
            [x, y, self.tile_size[0], self.tile_size[1]],
            self.texture_size,
        ))
    }
}

/// Tiles that fit along one axis, or `None` when not even one does.
fn grid_axis(size: u32, tile: u32, margin: u32, spacing: u32) -> Option<u32> {
    // `u64`: twice a large margin overflows `u32`.
    let usable = u64::from(size).checked_sub(2 * u64::from(margin))?;
    let tile = u64::from(tile);
    if usable < tile {
        return None;
    }
    // At most `size` tiles fit, so the count fits in `u32`.
    u32::try_from((usable - tile) / (tile + u64::from(spacing)) + 1).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HANDLE: TextureHandle = TextureHandle::from_raw(0);

    #[test]
    fn grid_counts_tiles_with_margin_and_spacing() {
        let set = TileSet::with_padding(HANDLE, [11, 11], [4, 4], [1, 1], [1, 1]).expect("fits");
        // usable = 9: tiles at 1 and 6 texels.
        assert_eq!((set.columns, set.rows), (2, 2));
        assert_eq!(set.tile_count(), 4);
        assert_eq!(
            set.uv_xy(1, 1).expect("in grid").min,
            [6.0 / 11.0, 6.0 / 11.0]
        );
    }

    #[test]
    fn rejects_zero_and_too_small_sets() {
        assert_eq!(
            TileSet::new(HANDLE, [0, 4], [4, 4]),
            Err(TileSetError::ZeroExtent {
                texture: [0, 4],
                tile: [4, 4]
            })
        );
        assert!(matches!(
            TileSet::new(HANDLE, [3, 4], [4, 4]),
            Err(TileSetError::TooSmall { .. })
        ));
        assert!(matches!(
            TileSet::with_padding(HANDLE, [4, 4], [4, 4], [3, 0], [0, 0]),
            Err(TileSetError::TooSmall { .. })
        ));
    }

    #[test]
    fn tiles_are_row_major_and_bounded() {
        let set = TileSet::new(HANDLE, [8, 8], [4, 4]).expect("fits");
        assert_eq!(set.uv(TileId::from_raw(0)).expect("tile").min, [0.0, 0.0]);
        assert_eq!(set.uv(TileId::from_raw(1)).expect("tile").min, [0.5, 0.0]);
        assert_eq!(set.uv(TileId::from_raw(2)).expect("tile").min, [0.0, 0.5]);
        assert_eq!(set.uv(TileId::from_raw(3)).expect("tile").max, [1.0, 1.0]);
        assert!(set.uv(TileId::from_raw(4)).is_none());
        assert!(set.uv_xy(2, 0).is_none());
    }

    #[test]
    fn inset_shrinks_by_a_half_texel_at_most() {
        let uv = TileUv {
            min: [0.0, 0.0],
            max: [0.5, 0.5],
        };
        assert_eq!(
            uv.inset([0.125, 0.125]),
            TileUv {
                min: [0.125, 0.125],
                max: [0.375, 0.375]
            }
        );
        // Larger insets clamp to the centre instead of inverting.
        assert_eq!(
            uv.inset([1.0, 1.0]),
            TileUv {
                min: [0.25, 0.25],
                max: [0.25, 0.25]
            }
        );
        assert_eq!(uv.size(), [0.5, 0.5]);
    }
}
