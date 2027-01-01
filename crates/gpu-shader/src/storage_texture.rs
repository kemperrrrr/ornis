//! Write-only 3D storage textures for compute injection.
//!
//! A storage texture is a zero-sized binding like the sampled texture handles:
//! the group and binding live in the type, and the entry macro fills them from
//! `#[gpu(storage_texture_3d)]`. This first storage-texture shape is the
//! froxel injection contract: `rgba16float` with write-only access. Later
//! passes read the same volume through a sampled `Texture3d` binding at a
//! separate binding index; one translated module cannot alias both kinds.

/// Write-only `texture_storage_3d<rgba16float, write>` at `(G, B)`.
///
/// The host must bind a 3D view of an `Rgba16Float` texture with
/// `STORAGE_BINDING` usage (and `TEXTURE_BINDING` too when a later pass reads
/// it through `Texture3d`). The type deliberately has no load method: a
/// write-only storage binding cannot be read by the shader.
pub struct StorageTexture3d<const G: u32, const B: u32> {
    _binding: core::marker::PhantomData<fn() -> u32>,
}

impl<const G: u32, const B: u32> StorageTexture3d<G, B> {
    /// The `(group, binding)` pair, for diagnostics and tests.
    #[inline(always)]
    pub const fn address() -> (u32, u32) {
        (G, B)
    }

    /// Write one RGBA texel at `(x, y, z)` with `textureStore`.
    ///
    /// The four lanes are separate arguments because the stable Rust to LLVM
    /// IR path passes scalar operands; the translator composes them into the
    /// `vec4<f32>` required by WGSL.
    // qual:allow(srp, max_parameters=7) reason: "one scalar operand per RGBA lane plus the texel coordinate"
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    pub fn store(&self, x: u32, y: u32, z: u32, r: f32, g: f32, b: f32, a: f32) {
        let _ = self;
        #[cfg(target_arch = "wasm32")]
        {
            crate::abi::texture_store_volume(G, B, x, y, z, r, g, b, a)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (x, y, z, r, g, b, a);
            crate::host_unavailable()
        }
    }
}

impl<const G: u32, const B: u32> Clone for StorageTexture3d<G, B> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<const G: u32, const B: u32> Copy for StorageTexture3d<G, B> {}

const _: () = {
    assert!(core::mem::size_of::<StorageTexture3d<0, 0>>() == 0);
};
