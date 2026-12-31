//! 3D storage-texture probe: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-volume-probe` (`cs_main_texture_3d_store`):
//! it writes one texel per invocation into a write-only
//! `texture_storage_3d<rgba16float, write>` — the shape the froxel injection
//! needs — and reports the written values in a storage buffer.
//!
//! `cargo xtask build-shaders --package ornis-gpu-volume-probe --entry
//! cs_main_texture_3d_store --artifact crates/render-shaders/src/texture_3d_store_generated.wgsl`
//! writes the checked-in artifact; `--check` in CI catches drift.

use super::{Resource, ResourceKind};

/// Compute entry point of the translated module.
// qual:test_helper
pub const CS_ENTRY: &str = "cs_main_texture_3d_store";

/// Resource layout of the store probe.
///
/// The volume is written, the axes of the volume arrive read-only (a storage
/// texture cannot be queried for its size), and the written values come back
/// read-write.
// qual:test_helper
pub const TEXTURE_3D_STORE_RESOURCES: [Resource; 3] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "volume",
        kind: ResourceKind::StorageTexture3d,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "dims",
        kind: ResourceKind::StorageReadArray("f32"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "written",
        kind: ResourceKind::StorageRw("array<f32>"),
        min_size: None,
    },
];

/// Whole WGSL module of the store probe.
// qual:test_helper
pub const TEXTURE_3D_STORE: &str = include_str!("texture_3d_store_generated.wgsl");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_probe_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(TEXTURE_3D_STORE).expect("the probe must parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the probe must validate");
    }

    #[test]
    fn the_store_probe_writes_the_volume() {
        assert!(
            TEXTURE_3D_STORE.contains("texture_storage_3d<rgba16float,write>"),
            "{TEXTURE_3D_STORE}"
        );
        assert!(
            TEXTURE_3D_STORE.contains("textureStore("),
            "the store lowers: {TEXTURE_3D_STORE}"
        );
        assert!(TEXTURE_3D_STORE.contains(CS_ENTRY), "{TEXTURE_3D_STORE}");
    }

    /// The artifact declares exactly the table's bindings, with the kinds the
    /// pipeline layout builds: a swapped number or a wrong resource class would
    /// pass a textual count and fail here.
    #[test]
    fn the_store_probe_bindings_match_the_table() {
        crate::binding_table::assert_bindings_match_table(
            TEXTURE_3D_STORE,
            &TEXTURE_3D_STORE_RESOURCES,
            |kind, inner| match kind {
                ResourceKind::StorageTexture3d => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Storage { .. },
                        dim: naga::ImageDimension::D3,
                        ..
                    }
                ),
                ResourceKind::StorageReadArray(_) => {
                    matches!(inner, naga::TypeInner::Array { .. })
                }
                ResourceKind::StorageRw(_) => matches!(inner, naga::TypeInner::Array { .. }),
                _ => false,
            },
        );
    }
}
