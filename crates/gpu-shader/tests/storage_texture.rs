//! The storage-texture binding is a zero-sized, typed GPU entry parameter.
//!
//! Host tests cannot execute a shader binding; they pin the macro expansion
//! and the ZST invariant that lets rustc remove the resource from the entry
//! signature. The import itself is covered by the LLVM IR parity tests.

use ornis_gpu_shader::{StorageTexture3d, gpu_entry};

/// A compute entry that writes one storage-texture texel per invocation.
#[gpu_entry(compute(threads(1)))]
pub fn storage_texture_kernel(
    id: u32,
    #[gpu(storage_texture_3d, group = 0, binding = 1)] volume: StorageTexture3d,
) {
    volume.store(id, 0, 0, 1.0, 0.5, 0.25, 1.0);
}

#[test]
fn storage_texture_binding_is_zero_sized() {
    assert_eq!(core::mem::size_of::<StorageTexture3d<0, 1>>(), 0);
    // The binding address is written once, where the resource is declared:
    // the attribute fills it in and the type carries it.
    assert_eq!(StorageTexture3d::<0, 1>::address(), (0, 1));
}
