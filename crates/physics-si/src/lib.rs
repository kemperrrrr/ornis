//! Sequential-impulse rigid-body physics solver for Ornis.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub(crate) use ornis_physics_core::collision::{broadphase, broadphase_tree, distance, shape};
pub(crate) use ornis_physics_core::{
    body, constants, errors, flags, invariants, joint, math, migration, trigger,
};

/// Engine types shim matching the internal paths expected by the SI modules.
pub(crate) mod engine {
    #[cfg(test)]
    pub(crate) use crate::sequential_impulse::SequentialImpulseEngine;
    pub(crate) use crate::sequential_impulse::{ManifoldState, joints};
    pub(crate) use ornis_physics_core::engine::*;
}

/// GPU sequential-impulse accelerator for wide contact batches.
#[cfg(feature = "gpu")]
pub mod gpu;
/// SIMD-wide solver for single-point contact batches.
mod query_pipeline;
/// Sequential-impulse solver internals.
pub mod sequential_impulse;
pub mod wide;

pub use sequential_impulse::{
    ContactHooks, ContactView, ContinuousHit, KinematicMover, ManifoldState, MoverHandle,
    PairFilterContext, SatCache, SatCacheEntry, SequentialImpulseEngine, SiRawJoint, SiRawSnapshot,
    SiRawTuning, SolverFlags, WarmCache, WarmPoint,
};
