//! GPU IK → FK → skin palette compute pass (issue #381).
//!
//! The CPU reference is `ornis-animation`'s `apply_ik_stack` →
//! `compose_model_matrices` → `skinning_matrices`: it solves the local-TRS
//! pose, composes model matrices, and hands the final joint palette to the
//! renderer. This crate does `IK → FK → palette` in one compute pass and
//! writes `SkinJoint` records (matrix plus inverse transpose) straight into
//! the palette storage buffer the skinned vertex stage reads.
//!
//! # Why the whole chain, not just IK
//!
//! Solving IK on the GPU and reading `JointTrs` back to the host would put a
//! readback and a sync between the pass and the draw, eating the win. The
//! pass therefore finishes the pose down to the palette, which is the last
//! GPU-side artifact the CPU would otherwise build.
//!
//! # Contract
//!
//! [`layout`] is the shader's copy of the host word layout
//! (`ornis-animation`'s `ik_gpu` records); [`math`] mirrors glam's
//! quaternion/matrix algorithms operation for operation so the palette
//! matches the reference within the documented tolerance. [`solver`] is the
//! entry and the stages; [`history`] rotates the per-object model history the
//! motion vectors read, so a model the GPU patched never needs a host copy.
//!
//! The pass runs one invocation per root record. Admission (which roots may
//! run here at all) is the host's `IkGpuRequest::admit`; this kernel assumes
//! its guarantees: ordered parents, no CCD, a palette that fits, and a
//! matching pre-IK pose.

#![no_std]
#![warn(missing_docs)]

pub mod history;
pub mod layout;
pub mod math;
pub mod solver;

pub use history::cs_main_history_previous;
pub use history::cs_main_history_publish;
pub use solver::cs_main;
pub use solver::cs_main_attach;
