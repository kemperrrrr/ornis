//! The CPU image of the froxel volume the injection writes on the GPU.

use ornis_render_core::CameraUniform;

use crate::frame_passes::FogSettings;

use super::grid::{FROXEL_SLICES, slice_depth, tile_counts, tile_ndc_x, tile_ndc_y};

/// The largest exponent the density falloff is allowed to reach.
const MAX_EXPONENT: f32 = 80.0;

/// The height-fog density at a world height.
///
/// The same profile the injection writes into the volume, so the froxel
/// density and the analytic density agree where the two meet.
#[must_use]
pub fn fog_density(settings: &FogSettings, height: f32) -> f32 {
    let falloff = settings.height_falloff;
    if falloff <= 0.0 {
        return settings.density.get();
    }
    let exponent = -falloff * (height - settings.base_height);
    settings.density.get() * exponent.clamp(-MAX_EXPONENT, MAX_EXPONENT).exp()
}

/// The CPU mirror of one froxel volume: the density and the sun visibility of
/// every cell.
///
/// The cells are stored in the order the injection writes them: `x` fastest,
/// then `y`, then the slice.
#[derive(Debug, Clone)]
pub struct FroxelVolume {
    tiles_x: u32,
    tiles_y: u32,
    density: Vec<f32>,
    visibility: Vec<f32>,
}

impl FroxelVolume {
    /// An empty volume of `tiles_x` by `tiles_y` tiles.
    #[must_use]
    pub fn new(tiles_x: u32, tiles_y: u32) -> Self {
        let cells = (tiles_x as usize) * (tiles_y as usize) * (FROXEL_SLICES as usize);
        Self {
            tiles_x,
            tiles_y,
            density: vec![0.0; cells],
            visibility: vec![1.0; cells],
        }
    }

    /// The volume of a render target of `width` by `height` pixels.
    // qual:api — public constructor of the volume; the GPU gate of the
    // froxel grid builds its reference this way.
    #[must_use]
    pub fn for_resolution(width: u32, height: u32) -> Self {
        let (tiles_x, tiles_y) = tile_counts(width, height);
        Self::new(tiles_x, tiles_y)
    }

    /// The tile count along x.
    #[must_use]
    pub fn tiles_x(&self) -> u32 {
        self.tiles_x
    }

    /// The tile count along y.
    #[must_use]
    pub fn tiles_y(&self) -> u32 {
        self.tiles_y
    }

    /// The index of the cell `(x, y, slice)`.
    fn index(&self, x: u32, y: u32, slice: u32) -> usize {
        ((slice * self.tiles_y + y) * self.tiles_x + x) as usize
    }

    /// The density of the cell `(x, y, slice)`.
    #[must_use]
    pub fn density_at(&self, x: u32, y: u32, slice: u32) -> f32 {
        self.density[self.index(x, y, slice)]
    }

    /// The sun visibility of the cell `(x, y, slice)`.
    #[must_use]
    pub fn visibility_at(&self, x: u32, y: u32, slice: u32) -> f32 {
        self.visibility[self.index(x, y, slice)]
    }

    /// Fills the density of every cell from the height-fog profile at the
    /// world position of the cell, and the visibility with one.
    ///
    /// The world position of a cell is the centre of its tile at the depth of
    /// its slice — the point the injection samples. The visibility is one
    /// because the CPU reference does not read the shadow atlas; the GPU
    /// matches it while the cascades are off.
    pub fn fill(&mut self, camera: &CameraUniform, settings: &FogSettings) {
        for slice in 0..FROXEL_SLICES {
            let depth = slice_depth(slice);
            for y in 0..self.tiles_y {
                for x in 0..self.tiles_x {
                    let world = super::ray::point_at_depth(
                        camera,
                        tile_ndc_x(x, self.tiles_x),
                        tile_ndc_y(y, self.tiles_y),
                        depth,
                    );
                    let index = self.index(x, y, slice);
                    self.density[index] = fog_density(settings, world.y);
                    self.visibility[index] = 1.0;
                }
            }
        }
    }
}
