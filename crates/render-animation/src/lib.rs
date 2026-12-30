//! GPU inverse kinematics, skeletal skinning, and morph targets for
//! `ornis-render`.

#![warn(missing_docs)]

/// GPU inverse kinematics compute pass and bone-attachment history.
pub mod ik;
/// Morph targets ("blend shapes"): staging + GPU layout (morphs before skinning).
pub mod morph;
/// GPU clip / layer / tree sample compute pass (issue #636).
pub mod sample;
mod sample_upload;
/// Phase D GPU skinning: joint-palette layout, skinned vertex stage, and wasm2gpu harness.
pub mod skinning;
