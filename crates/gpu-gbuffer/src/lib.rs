//! G-buffer pass on the stable Rust → LLVM IR → WGSL path.
//!
//! Three vertex entries transform one mesh instance with its own matrices and
//! write the world-space varyings; `vs_main_indirect` first reads the scene
//! index out of the compacted visibility list, and `vs_main_meshlet` pulls
//! the vertex of a culled meshlet's slot from storage (#235). The fragment stage reads one
//! record of the material table and fills the five lighting targets plus the
//! two temporal ones (motion vector and the quantized previous depth the TAA
//! resolve reads).
//!
//! - [`layout`] holds the record layouts and the camera uniform projection.
//! - [`vertex`] transforms a vertex and writes the stage interface.
//! - [`meshlet`] pulls a meshlet slot's vertex for the same transform.
//! - [`fragment`] fills the seven attachments.
//!
//! `xtask build-shaders --package ornis-gpu-gbuffer --entry all` writes the
//! checked-in artifact; `--entry vs_main` the vertex-only module the
//! forward-PBR pass shares.

#![no_std]
#![warn(missing_docs)]

pub mod fragment;
pub mod layout;
pub mod meshlet;
pub mod vertex;

pub use fragment::fs_main;
pub use fragment::fs_main_textured;
pub use layout::Camera;
pub use meshlet::vs_main_meshlet;
pub use vertex::{vs_main, vs_main_indirect};
