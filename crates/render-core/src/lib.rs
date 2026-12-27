//! Shared foundational render types, shader resource descriptors, and
//! headless GPU-test bootstrap used across the `ornis-render` crate family.
//!
//! Keeping these leaf definitions in a small dependency-free crate breaks
//! cyclic dependencies so vertical subcrates (particles, sky/IBL, post-FX,
//! etc.) compile in parallel with the rest of `ornis-render`.

#![warn(missing_docs)]

#[cfg(any(test, feature = "test-util"))]
pub mod gpu_test;
pub mod material_idx;
pub mod mesh_slice;
pub mod shader_resource;

pub use material_idx::MaterialIdx;
pub use mesh_slice::{MeshSlice, Vertex};
pub use shader_resource::{
    Resource, ResourceKind, bgl_entry, bgl_entry_for_samples, bind_group_entries, compute_pipeline,
    resource_stays_multisampled,
};

/// Sample count used when MSAA is enabled.
pub const MSAA_SAMPLE_COUNT: u32 = 4;

/// HDR colour target format used by the deferred lighting, sky, decal, and
/// particle passes.
pub const DEFERRED_HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
