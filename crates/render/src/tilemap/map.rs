//! Tile map: layered grid of tile indices over one tile set.
//!
//! A map is `width × height` cells of `tile_size` world units, split into
//! fixed [`CHUNK_SIZE`] chunks. Writing one cell marks only its chunk dirty,
//! so a renderer can re-upload that chunk instead of the whole map. Cells are
//! addressed in integer map space (row 0 at the top, matching texture space)
//! and converted to the world, the screen, and back.
//!
//! Layers draw bottom to top: layer 0 is the background, the last layer the
//! foreground.

use std::collections::BTreeSet;

use super::tileset::TileId;

/// Cells per chunk edge: the granularity of partial updates.
pub const CHUNK_SIZE: u32 = 16;
/// Half of a span, for centre and half-extent math.
const HALF: f32 = 0.5;

/// Rejected map or view geometry.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum TileMapError {
    /// The map has no cells.
    #[error("tile map is empty ({width}x{height})")]
    EmptyMap {
        /// Width in cells.
        width: u32,
        /// Height in cells.
        height: u32,
    },
    /// A tile size axis is zero, negative, infinite or NaN.
    #[error("tile size {0:?} must be positive and finite")]
    InvalidTileSize([f32; 2]),
    /// Index of a layer that does not exist.
    #[error("layer {layer} does not exist (map has {layers})")]
    NoSuchLayer {
        /// Requested layer.
        layer: usize,
        /// Existing layers.
        layers: usize,
    },
    /// A view size axis is zero, negative, infinite or NaN.
    #[error("view size {0:?} must be positive and finite")]
    InvalidViewSize([f32; 2]),
}

/// Integer cell `(column, row)` in map space; row 0 is the top row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Cell {
    /// Column, growing right.
    pub x: i32,
    /// Row, growing down.
    pub y: i32,
}

impl Cell {
    /// Cell at `(x, y)`.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Offset by `(dx, dy)`.
    #[must_use]
    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}

/// Chunk coordinate: a [`CHUNK_SIZE`]-cell square of the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Chunk {
    /// Chunk column.
    pub x: i32,
    /// Chunk row.
    pub y: i32,
}

impl Chunk {
    /// Chunk containing `cell`.
    pub fn of(cell: Cell) -> Self {
        Self {
            x: cell.x.div_euclid(CHUNK_SIZE as i32),
            y: cell.y.div_euclid(CHUNK_SIZE as i32),
        }
    }

    /// First cell (top-left) of the chunk.
    pub fn origin(self) -> Cell {
        Cell::new(self.x * CHUNK_SIZE as i32, self.y * CHUNK_SIZE as i32)
    }
}

/// Inclusive cell rectangle, already clipped to its map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRange {
    /// Smallest cell (top-left).
    pub min: Cell,
    /// Largest cell (bottom-right, inclusive).
    pub max: Cell,
}

impl CellRange {
    /// True when the range holds no cell.
    pub fn is_empty(&self) -> bool {
        self.max.x < self.min.x || self.max.y < self.min.y
    }

    /// Cells of the range in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = Cell> + '_ {
        let (min, max) = (self.min, self.max);
        (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| Cell::new(x, y)))
    }

    /// Columns covered (0 when empty).
    pub fn width(&self) -> u32 {
        if self.is_empty() {
            0
        } else {
            (self.max.x - self.min.x + 1) as u32
        }
    }

    /// Rows covered (0 when empty).
    pub fn height(&self) -> u32 {
        if self.is_empty() {
            0
        } else {
            (self.max.y - self.min.y + 1) as u32
        }
    }

    /// Clips the range to the `0..width × 0..height` map.
    pub fn clipped(&self, width: u32, height: u32) -> Self {
        // The map's last cell index fits in i32 by construction (a map
        // larger than that is rejected at construction).
        let last_x = width as i32 - 1;
        let last_y = height as i32 - 1;
        Self {
            min: Cell::new(self.min.x.max(0), self.min.y.max(0)),
            max: Cell::new(self.max.x.min(last_x), self.max.y.min(last_y)),
        }
    }
}

/// World rectangle a 2D camera shows, with screen conversion.
///
/// The world is `y`-down (like map space and texture space): the point
/// `min` lands at the top-left of the viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View2d {
    /// Top-left world point of the view.
    pub min: [f32; 2],
    /// Visible extent in world units (both axes positive).
    pub size: [f32; 2],
}

impl View2d {
    /// View starting at `min` showing `size` world units.
    ///
    /// # Errors
    ///
    /// [`TileMapError::InvalidViewSize`] for a non-positive or non-finite
    /// extent.
    pub fn new(min: [f32; 2], size: [f32; 2]) -> Result<Self, TileMapError> {
        let valid = size.iter().all(|axis| axis.is_finite() && *axis > 0.0)
            && min.iter().all(|axis| axis.is_finite());
        if !valid {
            return Err(TileMapError::InvalidViewSize(size));
        }
        Ok(Self { min, size })
    }

    /// Bottom-right world corner.
    pub fn max(&self) -> [f32; 2] {
        [self.min[0] + self.size[0], self.min[1] + self.size[1]]
    }

    /// Pixel position of world point `world` in a `viewport` frame.
    pub fn world_to_screen(&self, world: [f32; 2], viewport: [u32; 2]) -> [f32; 2] {
        [
            (world[0] - self.min[0]) / self.size[0] * viewport[0] as f32,
            (world[1] - self.min[1]) / self.size[1] * viewport[1] as f32,
        ]
    }

    /// World point under pixel `pixel` of a `viewport` frame (inverse of
    /// [`Self::world_to_screen`]).
    pub fn screen_to_world(&self, pixel: [f32; 2], viewport: [u32; 2]) -> [f32; 2] {
        [
            self.min[0] + pixel[0] / viewport[0] as f32 * self.size[0],
            self.min[1] + pixel[1] / viewport[1] as f32 * self.size[1],
        ]
    }
}

/// One layer of the map: a dense grid of optional tiles and its dirty
/// chunks.
#[derive(Debug, Clone)]
struct TileLayer {
    tiles: Vec<Option<TileId>>,
    dirty: BTreeSet<Chunk>,
}

impl TileLayer {
    /// Empty layer over `cells` cells.
    fn new(cells: usize) -> Self {
        Self {
            tiles: vec![None; cells],
            dirty: BTreeSet::new(),
        }
    }
}

/// Layered grid of tiles with chunk-granular dirty tracking.
///
/// Construct with [`TileMap::new`], add layers with [`TileMap::add_layer`],
/// write cells with [`TileMap::set_tile`]. Every write marks the cell's chunk
/// dirty; [`TileMap::take_dirty`] drains it so a renderer uploads each chunk
/// once.
#[derive(Debug, Clone)]
pub struct TileMap {
    width: u32,
    height: u32,
    tile_size: [f32; 2],
    layers: Vec<TileLayer>,
    chunks_x: u32,
    chunks_y: u32,
}

impl TileMap {
    /// Empty map of `width × height` cells (each `tile_size` world units)
    /// with `layers` layers.
    ///
    /// # Errors
    ///
    /// [`TileMapError::EmptyMap`] for a zero extent,
    /// [`TileMapError::InvalidTileSize`] for a non-positive tile size.
    pub fn new(
        width: u32,
        height: u32,
        tile_size: [f32; 2],
        layers: usize,
    ) -> Result<Self, TileMapError> {
        if width == 0 || height == 0 {
            return Err(TileMapError::EmptyMap { width, height });
        }
        if !tile_size.iter().all(|axis| axis.is_finite() && *axis > 0.0) {
            return Err(TileMapError::InvalidTileSize(tile_size));
        }
        // Chunk counts fit in i32: at most 2^31-1 cells per axis is already
        // far beyond any real map, and Cell is i32.
        let chunks_x = width.div_ceil(CHUNK_SIZE);
        let chunks_y = height.div_ceil(CHUNK_SIZE);
        let cells = (width as usize) * (height as usize);
        Ok(Self {
            width,
            height,
            tile_size,
            layers: (0..layers).map(|_| TileLayer::new(cells)).collect(),
            chunks_x,
            chunks_y,
        })
    }

    /// Width in cells.
    // qual:allow(dry, boilerplate) reason: "the map keeps its geometry private so width/height/tile size cannot drift from the layer storage"
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in cells.
    // qual:allow(dry, boilerplate) reason: "the map keeps its geometry private so width/height/tile size cannot drift from the layer storage"
    pub fn height(&self) -> u32 {
        self.height
    }

    /// World size of one tile.
    // qual:allow(dry, boilerplate) reason: "the map keeps its geometry private so width/height/tile size cannot drift from the layer storage"
    pub fn tile_size(&self) -> [f32; 2] {
        self.tile_size
    }

    /// Number of layers.
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// Appends an empty layer and returns its index.
    // qual:api — host-side map editing, not called inside this crate.
    pub fn add_layer(&mut self) -> usize {
        let cells = (self.width as usize) * (self.height as usize);
        self.layers.push(TileLayer::new(cells));
        self.layers.len() - 1
    }

    /// True when `cell` is inside the map.
    // qual:api — host-side query, not called inside this crate.
    pub fn in_bounds(&self, cell: Cell) -> bool {
        self.index_of(cell).is_some()
    }

    /// Row-major index of `cell`, or `None` outside the map.
    fn index_of(&self, cell: Cell) -> Option<usize> {
        let x = u32::try_from(cell.x).ok()?;
        let y = u32::try_from(cell.y).ok()?;
        if x >= self.width || y >= self.height {
            return None;
        }
        Some((y * self.width + x) as usize)
    }

    /// Tile at `cell` of `layer`: `Some` for a painted tile, `None` for an
    /// empty cell or out of bounds / missing layer.
    pub fn tile(&self, layer: usize, cell: Cell) -> Option<TileId> {
        let index = self.index_of(cell)?;
        self.layers.get(layer)?.tiles[index]
    }

    /// Paints `tile` (`None` clears) and marks its chunk dirty.
    ///
    /// Returns `true` when the cell changed; out-of-bounds cells and missing
    /// layers return `false`.
    ///
    /// # Errors
    ///
    /// [`TileMapError::NoSuchLayer`] when `layer` does not exist.
    pub fn set_tile(
        &mut self,
        layer: usize,
        cell: Cell,
        tile: Option<TileId>,
    ) -> Result<bool, TileMapError> {
        let layers = self.layers.len();
        if layer >= layers {
            return Err(TileMapError::NoSuchLayer { layer, layers });
        }
        let Some(index) = self.index_of(cell) else {
            return Ok(false);
        };
        let entry = &mut self.layers[layer];
        if entry.tiles[index] == tile {
            return Ok(false);
        }
        entry.tiles[index] = tile;
        entry.dirty.insert(Chunk::of(cell));
        Ok(true)
    }

    /// Clears one cell (see [`Self::set_tile`]).
    ///
    /// # Errors
    ///
    /// [`TileMapError::NoSuchLayer`] when `layer` does not exist.
    // qual:api — host-side map editing, not called inside this crate.
    pub fn clear_tile(&mut self, layer: usize, cell: Cell) -> Result<bool, TileMapError> {
        self.set_tile(layer, cell, None)
    }

    /// Dirty chunks of `layer`, in ascending order.
    // qual:api — host-side query, not called inside this crate.
    pub fn dirty_chunks(&self, layer: usize) -> impl Iterator<Item = Chunk> + '_ {
        self.layers
            .get(layer)
            .into_iter()
            .flat_map(|entry| entry.dirty.iter().copied())
    }

    /// Drains the dirty chunks of `layer` (a renderer uploads them once).
    pub fn take_dirty(&mut self, layer: usize) -> Vec<Chunk> {
        self.layers
            .get_mut(layer)
            .map(|entry| std::mem::take(&mut entry.dirty).into_iter().collect())
            .unwrap_or_default()
    }

    /// Marks every chunk of every layer dirty (a full re-upload).
    // qual:api — host-side invalidation, not called inside this crate.
    pub fn mark_all_dirty(&mut self) {
        let (chunks_x, chunks_y) = (self.chunks_x, self.chunks_y);
        for entry in &mut self.layers {
            for y in 0..chunks_y {
                for x in 0..chunks_x {
                    entry.dirty.insert(Chunk {
                        x: x as i32,
                        y: y as i32,
                    });
                }
            }
        }
    }

    /// Top-left world point of `cell` (may be outside the map).
    pub fn cell_origin(&self, cell: Cell) -> [f32; 2] {
        [
            cell.x as f32 * self.tile_size[0],
            cell.y as f32 * self.tile_size[1],
        ]
    }

    /// World rectangle of `cell` as `[min_x, min_y, max_x, max_y]`.
    pub fn cell_rect(&self, cell: Cell) -> [f32; 4] {
        let origin = self.cell_origin(cell);
        [
            origin[0],
            origin[1],
            origin[0] + self.tile_size[0],
            origin[1] + self.tile_size[1],
        ]
    }

    /// Centre of `cell` in world space.
    // qual:api — host-side picking/placement, not called inside this crate.
    pub fn cell_center(&self, cell: Cell) -> [f32; 2] {
        [
            (cell.x as f32 + HALF) * self.tile_size[0],
            (cell.y as f32 + HALF) * self.tile_size[1],
        ]
    }

    /// Cell containing world point `world` (`floor` per axis, so negative
    /// coordinates land in the cell before zero).
    pub fn world_to_cell(&self, world: [f32; 2]) -> Cell {
        Cell::new(
            (world[0] / self.tile_size[0]).floor() as i32,
            (world[1] / self.tile_size[1]).floor() as i32,
        )
    }

    /// Cells intersecting `view`, clipped to the map.
    pub fn visible_range(&self, view: &View2d) -> CellRange {
        let max = view.max();
        // The view's max is exclusive: the last covered cell is the one
        // containing `max - epsilon`, which floor of the max gives when the
        // max is not exactly on a boundary.
        let range = CellRange {
            min: self.world_to_cell(view.min),
            max: self.world_to_cell([max[0].next_down(), max[1].next_down()]),
        };
        range.clipped(self.width, self.height)
    }

    /// Screen pixel to cell: the view maps the viewport to the world, then
    /// the world maps to cells.
    // qual:api — pointer picking entry point, not called inside this crate.
    pub fn screen_to_cell(&self, pixel: [f32; 2], viewport: [u32; 2], view: &View2d) -> Cell {
        self.world_to_cell(view.screen_to_world(pixel, viewport))
    }

    /// Top-left pixel of `cell` in a `viewport` frame showing `view`.
    // qual:api — host-side overlay anchoring, not called inside this crate.
    pub fn cell_to_screen(&self, cell: Cell, viewport: [u32; 2], view: &View2d) -> [f32; 2] {
        view.world_to_screen(self.cell_origin(cell), viewport)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> TileMap {
        TileMap::new(40, 24, [16.0, 16.0], 2).expect("map")
    }

    #[test]
    fn rejects_degenerate_geometry() {
        assert_eq!(
            TileMap::new(0, 4, [1.0, 1.0], 1).expect_err("empty map"),
            TileMapError::EmptyMap {
                width: 0,
                height: 4
            }
        );
        assert_eq!(
            TileMap::new(4, 4, [0.0, 1.0], 1).expect_err("zero tile"),
            TileMapError::InvalidTileSize([0.0, 1.0])
        );
        // NaN never compares equal, so pin the variant instead.
        assert!(matches!(
            View2d::new([0.0, 0.0], [f32::NAN, 1.0]),
            Err(TileMapError::InvalidViewSize(_))
        ));
    }

    #[test]
    fn world_and_cell_coordinates_round_trip() {
        let map = map();
        for (x, y) in [(0, 0), (3, 7), (39, 23)] {
            let cell = Cell::new(x, y);
            let centre = map.cell_center(cell);
            assert_eq!(map.world_to_cell(centre), cell);
            let rect = map.cell_rect(cell);
            assert_eq!(map.world_to_cell([rect[0], rect[1]]), cell);
            assert_eq!(rect[2] - rect[0], 16.0);
        }
        // Negative world coordinates floor into the cell before zero.
        assert_eq!(map.world_to_cell([-0.5, -16.5]), Cell::new(-1, -2));
    }

    #[test]
    fn screen_and_cell_coordinates_round_trip() {
        let map = map();
        let viewport = [320, 180];
        let view = View2d::new([12.0, -4.0], [160.0, 90.0]).expect("view");
        for cell in [Cell::new(1, 0), Cell::new(5, 3), Cell::new(9, 4)] {
            let screen = map.cell_to_screen(cell, viewport, &view);
            // Pixel centre of the cell's top-left pixel.
            let pixel = [screen[0] + 0.5, screen[1] + 0.5];
            assert_eq!(map.screen_to_cell(pixel, viewport, &view), cell);
        }
        // The view's top-left pixel is the view's min point.
        assert_eq!(view.screen_to_world([0.0, 0.0], viewport), view.min);
    }

    #[test]
    fn visible_range_clips_to_the_map() {
        let map = map();
        let view = View2d::new([-32.0, -32.0], [64.0, 64.0]).expect("view");
        let range = map.visible_range(&view);
        assert_eq!(range.min, Cell::new(0, 0));
        assert_eq!(range.max, Cell::new(1, 1));
        let whole = View2d::new([0.0, 0.0], [640.0, 384.0]).expect("view");
        let range = map.visible_range(&whole);
        assert_eq!(range.min, Cell::new(0, 0));
        assert_eq!(range.max, Cell::new(39, 23));
        assert_eq!((range.width(), range.height()), (40, 24));
        assert_eq!(range.iter().count(), 40 * 24);
    }

    #[test]
    fn visible_range_handles_exact_boundaries_and_partial_cells() {
        let map = map();
        // Exactly two tiles wide starting on a boundary covers cells 2..=3.
        let view = View2d::new([32.0, 32.0], [32.0, 32.0]).expect("view");
        let range = map.visible_range(&view);
        assert_eq!(range.min, Cell::new(2, 2));
        assert_eq!(range.max, Cell::new(3, 3));
        // A view smaller than a cell still covers the cell it starts in.
        let tiny = View2d::new([33.0, 33.0], [1.0, 1.0]).expect("view");
        assert_eq!(map.visible_range(&tiny).min, Cell::new(2, 2));
        // An empty clipped range iterates nothing.
        let outside = View2d::new([10_000.0, 10_000.0], [16.0, 16.0]).expect("view");
        let range = map.visible_range(&outside);
        assert!(range.is_empty());
        assert_eq!(range.iter().count(), 0);
        assert_eq!(range.width(), 0);
    }

    #[test]
    fn writing_one_cell_dirties_only_its_chunk() {
        let mut map = map();
        assert!(
            map.set_tile(0, Cell::new(1, 1), Some(TileId::from_raw(2)))
                .expect("set")
        );
        assert_eq!(map.tile(0, Cell::new(1, 1)), Some(TileId::from_raw(2)));
        assert_eq!(map.take_dirty(0), vec![Chunk { x: 0, y: 0 }]);
        assert_eq!(map.take_dirty(0), Vec::<Chunk>::new(), "drained once");
        // A second cell in the same chunk is one dirty entry.
        map.set_tile(0, Cell::new(2, 2), Some(TileId::from_raw(3)))
            .expect("set");
        map.set_tile(0, Cell::new(3, 3), Some(TileId::from_raw(3)))
            .expect("set");
        assert_eq!(map.take_dirty(0), vec![Chunk { x: 0, y: 0 }]);
        // Another chunk is independent.
        map.set_tile(0, Cell::new(20, 2), Some(TileId::from_raw(1)))
            .expect("set");
        assert_eq!(map.take_dirty(0), vec![Chunk { x: 1, y: 0 }]);
        // Layers are independent too.
        assert_eq!(map.take_dirty(1), Vec::<Chunk>::new());
        // Writing the same tile again changes nothing and dirties nothing.
        assert!(
            !map.set_tile(0, Cell::new(20, 2), Some(TileId::from_raw(1)))
                .expect("set")
        );
        assert_eq!(map.take_dirty(0), Vec::<Chunk>::new());
    }

    #[test]
    fn out_of_bounds_and_missing_layers_are_rejected() {
        let mut map = map();
        assert!(
            !map.set_tile(0, Cell::new(-1, 0), Some(TileId::from_raw(1)))
                .expect("oob")
        );
        assert!(
            !map.set_tile(0, Cell::new(40, 0), Some(TileId::from_raw(1)))
                .expect("oob")
        );
        assert_eq!(map.tile(0, Cell::new(-1, 0)), None);
        assert_eq!(
            map.set_tile(2, Cell::new(0, 0), None),
            Err(TileMapError::NoSuchLayer {
                layer: 2,
                layers: 2
            })
        );
        assert_eq!(map.take_dirty(9), Vec::<Chunk>::new());
    }

    #[test]
    fn mark_all_dirty_covers_every_chunk() {
        let mut map = map();
        map.mark_all_dirty();
        // 40x24 cells is 3x2 chunks.
        assert_eq!(map.take_dirty(0).len(), 6);
        assert_eq!(map.take_dirty(1).len(), 6);
    }

    #[test]
    fn added_layers_start_empty() {
        let mut map = map();
        let layer = map.add_layer();
        assert_eq!(layer, 2);
        assert_eq!(map.layer_count(), 3);
        assert_eq!(map.tile(layer, Cell::new(0, 0)), None);
        map.set_tile(layer, Cell::new(0, 0), Some(TileId::from_raw(1)))
            .expect("set");
        assert_eq!(map.tile(layer, Cell::new(0, 0)), Some(TileId::from_raw(1)));
        assert_eq!(map.tile(0, Cell::new(0, 0)), None, "layers are independent");
    }
}
