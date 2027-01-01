//! The froxel injection kernel: one froxel per invocation.
//!
//! Every froxel gets the fog density at its own place in the world and the
//! visibility of the sun there. The volume stores the density in its red
//! channel and the sun visibility in its green one; the sun colour itself
//! comes from the fog block, so the shadowed light is the sun colour scaled
//! by the visibility.
//!
//! The grid geometry lives in `ornis-gpu-froxel-grid`, the shadow lookup in
//! `ornis-gpu-pbr`.

#![no_std]
#![warn(missing_docs)]

mod inject;

pub use inject::cs_main_froxel_inject;
