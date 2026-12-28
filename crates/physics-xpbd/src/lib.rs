//! XPBD rigid-body and deformable soft-body physics engine.
#![warn(missing_docs)]

/// Deformable bodies: particles, distance/volume constraints, and topologies.
pub mod soft;
/// Render-only tube soup for rope/chain soft bodies.
pub mod soft_render;
/// Particle self-collision for soft bodies.
pub mod soft_self;
/// XPBD rigid-body + soft-body engine behind [`ornis_physics_core::engine::PhysicsEngine`].
pub mod xpbd;

pub use xpbd::XpbdEngine;
