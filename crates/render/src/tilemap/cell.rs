//! Cell, chunk and cell-range addresses of a tile map.
//!
//! Integer map space: `x` grows right, row 0 is the top row and `y` grows
//! down (matching texture space). A [`Chunk`] is the `CHUNK_SIZE`-cell
//! square that partial updates are tracked in; a [`CellRange`] is an
//! inclusive rectangle of cells.

use super::map::CHUNK_SIZE;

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
