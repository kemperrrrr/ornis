//! GPU clip, layer and blend-tree sample (issue #636).
//!
//! The CPU reference is `ornis-animation`'s `skel_sample`: it samples
//! keyframes, applies rest weights, crossfades, masked layers,
//! inertialization and the blend tree, then publishes the pre-IK local
//! pose. This crate does the same sample in one compute pass and writes
//! `IkJointLocal` records plus pre-blend `anim_rotations` straight into
//! the buffers `ornis-gpu-ik` and the GPU ABA chain consume.
//!
//! [`layout`] is the shader's copy of the host word layout
//! (`ornis-animation`'s `sample_gpu` tables). [`math`] mirrors glam's
//! quaternion algorithms. [`kernel`] is the entry.
//!
//! One invocation per root record. Admission is the host's
//! `SampleGpuRequest::admit`.

#![no_std]
#![warn(missing_docs)]

pub mod kernel;
pub mod layout;
pub mod math;

pub use kernel::cs_main;
