//! 2D rendering subsystems extracted from `ornis-render`:
//!
//! - [`sprite2d`]: sprite sheets, layer-sorted batching, orthographic 2D camera, and GPU sprite renderer.
//! - [`tilemap`]: layered chunked tile maps, tilesets, and streaming window mesh builder.

#![warn(missing_docs)]

/// 2D sprite rendering: atlas frames, batching, camera, and GPU pass.
pub mod sprite2d;
/// 2D tile maps: layered grid, tileset UVs, and chunked mesh streaming.
pub mod tilemap;
pub mod uv_inset;
