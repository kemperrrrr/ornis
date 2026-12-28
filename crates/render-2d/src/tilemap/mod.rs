//! 2D tile maps: a layered grid of tile indices over one tile set, with
//! chunk-granular partial updates and streaming visible-window geometry.
//!
//! The map is plain data ([`TileMap`](map/struct.TileMap.html)): cells, layers, dirty chunks and
//! cell/world/screen conversion. [`tileset`](tileset/index.html) describes the atlas the indices
//! point into, and [`crate::tilemap::mesh`] turns the visible window into one indexed mesh
//! that the existing 3D renderer draws with an orthographic camera (2D as
//! degenerate 3D, per `PLAN.md` § k: no separate 2D renderer).
//!
//! # Example
//!
//! ```
//! use ornis_render_2d::tilemap::{Cell, TileId, TileMap, View2d};
//!
//! let mut map = TileMap::new(64, 32, [16.0, 16.0], 2)?;
//! map.set_tile(0, Cell::new(3, 4), Some(TileId::from_raw(7)))?;
//! assert_eq!(map.tile(0, Cell::new(3, 4)), Some(TileId::from_raw(7)));
//! let view = View2d::new([0.0, 0.0], [320.0, 180.0])?;
//! let range = map.visible_range(&view);
//! assert!(range.iter().any(|cell| cell == Cell::new(3, 4)));
//! // One write dirties exactly one chunk for the renderer to re-upload.
//! assert_eq!(map.take_dirty(0).len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod cell;
pub mod map;
pub mod mesh;
pub mod tileset;

pub use cell::{Cell, CellRange, Chunk};
pub use map::{CHUNK_SIZE, MAX_MAP_CELLS, TileMap, TileMapError, View2d};
pub use mesh::{TilemapMesh, TilemapSync, WindowLayout};
pub use tileset::{TileId, TileSet, TileSetError, TileUv};
