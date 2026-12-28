//! Frame-graph, camera, world-space precision, offscreen targets, and debug-draw
//! subsystems extracted from `ornis-render`:
//!
//! - [`flags`]: typed replacements for `bool`/`u32` frame-plan flags.
//! - [`transient_pool`]: frame-plan resource aliasing, lifetimes, and parallel level scheduling.
//! - [`camera`]: backend-neutral orbit camera and view-projection helpers.
//! - [`large_world`]: camera-relative coordinates and reverse-Z infinite projections.
//! - [`render_targets`]: offscreen camera output textures shared with materials.
//! - [`debug_draw`]: immediate-mode debug lines, AABBs, spheres, and frusta.

#![warn(missing_docs)]

/// Client-side orbit camera and backend-neutral input consumer.
pub mod camera;

/// Immediate-mode debug geometry: lines, AABBs, spheres, and frusta.
pub mod debug_draw;

/// Typed replacements for `bool`/`u32` frame-plan flags.
pub mod flags;

/// Large-world camera-relative precision and reverse-Z infinite projections.
pub mod large_world;

/// Camera output textures: offscreen render targets shared with materials.
pub mod render_targets;

/// Transient resource pool compiler: aliasing, lifetimes, and pass levels.
pub mod transient_pool;
