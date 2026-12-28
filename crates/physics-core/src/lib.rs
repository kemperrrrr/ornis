//! Core rigid-body physics types, collision shapes, GJK/distance queries,
//! broadphase backends, joint descriptors, and the [`engine::PhysicsEngine`] trait.
#![warn(missing_docs)]

/// Rigid bodies: [`body::RigidBody`], mass model and body handles/types.
pub mod body;
/// Collision detection: broadphase backends, shapes and distance queries.
pub mod collision;
/// Shared solver thresholds (effective-mass floor, degenerate length, …).
pub mod constants;
/// Core [`engine::PhysicsEngine`] trait, [`engine::Contact`], and [`engine::Manifold`].
pub mod engine;
/// Typed physics failures (thiserror hierarchies).
pub mod errors;
/// Typed replacements for legacy `bool` flags.
pub mod flags;
/// Invariant-preserving newtypes (mass, unit directions, capped manifolds).
pub mod invariants;
/// Persistent equality joint descriptors, limits, and motors.
pub mod joint;
/// Geometric primitives (AABB, Ray, RaycastHit).
pub mod math;
/// Shared solver-migration validation, event state, and joint-remap helpers.
pub mod migration;
/// Trigger overlap and fracture event types.
pub mod trigger;

pub use collision::{broadphase, broadphase_tree, distance, gjk, hull_tool, shape};
pub use shape::Shape;
