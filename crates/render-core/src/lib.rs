//! Shared foundational render types, shader resource descriptors, pass
//! profiler, and headless GPU-test bootstrap used across the `ornis-render`
//! crate family.
//!
//! Keeping these leaf definitions in a small dependency-free crate breaks
//! cyclic dependencies so vertical subcrates (particles, sky/IBL, post-FX,
//! recording, textures, shaders, animation, etc.) compile in parallel with
//! the rest of `ornis-render`.

#![warn(missing_docs)]

pub mod frame_buffers;
#[cfg(any(test, feature = "test-util"))]
pub mod gpu_test;
pub mod material_idx;
pub mod mesh_slice;
pub mod pass_profiler;
pub mod shader_resource;
pub mod texture_types;
pub mod tonemap;
pub mod uniforms;

pub use frame_buffers::FrameCommandBuffers;
pub use material_idx::MaterialIdx;
pub use mesh_slice::{LodLevel, Mesh, MeshSlice, SkinnedVertex, Vertex};
pub use pass_profiler::{FrameGpuTimes, PassGpuTime};
pub use shader_resource::{
    Resource, ResourceKind, bgl_entry, bgl_entry_for_samples, bind_group_entries, compute_pipeline,
    resource_stays_multisampled,
};
pub use texture_types::{AnisotropyLevel, GpuTexture, SamplerKind, TextureHandle};
pub use tonemap::aces_tonemap;
pub use uniforms::{
    AaUniform, AoMethod, AoUniform, BloomUniform, CameraUniform, ClusterParams, ClusterSpan,
    CsmBlock, CsmVp, FogUniform, FroxelUniform, GpuLight, LightingUniform, PerObjectGpu,
};

/// Sample count used when MSAA is enabled.
pub const MSAA_SAMPLE_COUNT: u32 = 4;

/// HDR colour target format used by the deferred lighting, sky, decal, and
/// particle passes.
pub const DEFERRED_HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Highest valid render-layer index (`0..=MAX_RENDER_LAYER`, 16 layers total).
pub const MAX_RENDER_LAYER: u8 = 15;
