//! Toy GPU ABI for the Wasm → GPU research path.
//!
//! Binding provenance lives in const generics (`GROUP`, `BINDING`). The only
//! runtime bits in a [`GpuRef`] are a byte offset. Textures are calls, not
//! loads from linear memory. This crate is not the production path — shaders
//! are authored on the typed SDK and translated by `ornis-llvm2gpu`; see
//! `docs/rendering/wasm-segmented-memory.md`.
//!
//! On the host, [`gpu_abi::with_host`] installs a shadow of those bindings so
//! [`GpuRef::read`] / [`GpuRef::write`] can be executed and checked under Miri.
//! On `wasm32` the same methods lower to `ornis_gpu` imports
//! ([`symbols`]). Every `unsafe` block in this crate lives in `gpu_abi::copy`.

#![cfg_attr(target_arch = "wasm32", no_std)]
#![warn(missing_docs)]

mod gpu_ref;
mod layout;
mod macros;
mod shader_io;
mod texture;

/// Layout of the deferred decal instance shared by the host and the shader.
pub mod decal;
pub mod material_id;
/// Layout of the GPU particle records and their parameter uniform.
pub mod particles;

#[cfg(not(target_arch = "wasm32"))]
pub mod entry_meta;
/// Host shadow memory and the only `unsafe` in the SDK.
pub mod gpu_abi;
/// Attribute macros that declare wasm shader entry points.
///
/// `#[shader::compute(workgroup_size = N)]` adds the `extern "C"` export and
/// records the stage and dispatch shape in the
/// [`symbols::ENTRY_SECTION`] custom section.
/// `#[shader::vertex]` and `#[shader::fragment]` do the same for the other
/// stages. The offline translator reads that section instead of hard-coding
/// the entry's workgroup size.
pub mod shader {
    pub use ornis_gpu_abi_macros::compute;
    pub use ornis_gpu_abi_macros::fragment;
    pub use ornis_gpu_abi_macros::vertex;
}
/// Keeping coverage instrumentation out of nested `wasm32` builds.
///
/// Host-only: the shaders themselves never need it, and it spawns processes.
#[cfg(not(target_arch = "wasm32"))]
pub mod coverage;
/// The `ORNIS_REQUIRE_GPU` contract shared by every GPU-gated test and bench.
pub mod gpu_env;
/// Import names the offline translator recognizes.
pub mod symbols;

/// Numerical floors the CPU references and the translated kernels share.
///
/// A gate below which a magnitude is f32 rounding dust. Both sides spell it
/// once here: the kernel crate keeps the literal it lowers (a `const` the
/// translator folds), and the CPU reference reads the same value, so a change
/// on one side cannot leave the other behind.
pub mod thresholds {
    /// Length, length-squared, impulse and `dt²` floor shared by the contact
    /// friction clamp and the AVBD degenerate-timestep gate.
    pub const DEGENERATE: f32 = 1e-12;
    /// Squared friction impulse treated as dust (the angular terms skip it).
    pub const FRICTION_DUST: f32 = 1e-24;
}

#[cfg(not(target_arch = "wasm32"))]
pub use gpu_abi::{HostMemory, with_host};
#[cfg(not(target_arch = "wasm32"))]
pub use gpu_env::gpu_required;
pub use gpu_env::gpu_required_from;
pub use gpu_ref::{GpuRef, Storage, StorageSpace, Uniform, UniformSpace};
#[cfg(not(target_arch = "wasm32"))]
pub use layout::encode_types_section;
pub use layout::{
    F32_ALIGN, F32_SIZE, FieldLayout, GpuSafeLayout, GpuVec2, GpuVec3, GpuVec4, LayoutMismatch,
    TYPE_TAG_ARRAY, TYPE_TAG_F32, TYPE_TAG_I32, TYPE_TAG_NESTED, TYPE_TAG_STRUCT, TYPE_TAG_U32,
    TYPE_TAG_VEC2, TYPE_TAG_VEC3, TYPE_TAG_VEC4, UNIFORM_STRUCT_ALIGN, VEC2_ALIGN, VEC2_SIZE,
    VEC3_ALIGN, VEC3_SIZE, VEC4_ALIGN, VEC4_SIZE, array_layout, place_fields, round_up,
    storage_layout_mismatch, storage_stride, uniform_layout_mismatch, uniform_stride,
};
pub use shader_io::{
    gpu_cross3, gpu_dot3, gpu_length3, gpu_normalize3, storage_at_f32, storage_at_u32,
    storage_atomic_add_u32, storage_barrier, storage_store_f32, storage_store_u32,
    uniform_array_f32, uniform_field_f32, uniform_field_u32, workgroup_atomic_add_u32,
    workgroup_barrier, workgroup_load_u32, workgroup_store_u32,
};
pub use texture::{Sampler, Texture2d};

#[cfg(test)]
mod abi_ptr_tests;
#[cfg(test)]
mod abi_struct_tests;
#[cfg(test)]
mod abi_sync_tests;
#[cfg(test)]
mod abi_tests;
#[cfg(test)]
mod abi_texture_tests;
