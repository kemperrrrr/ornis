//! The froxel injection pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-froxel` (`cs_main_froxel_inject`): one
//! invocation per froxel, writing the fog density and the sun visibility of
//! the cell into a write-only `texture_storage_3d<rgba16float, write>`.
//!
//! `cargo xtask build-shaders --package ornis-gpu-froxel --entry
//! cs_main_froxel_inject --artifact
//! crates/render-shaders/src/froxel_inject_generated.wgsl` writes the
//! checked-in artifact; `--check` in CI catches drift.

use super::{Resource, ResourceKind};
use ornis_render_core::{CameraUniform, FogUniform, FroxelUniform, LightingUniform};

/// Compute entry point of the translated module.
pub const CS_ENTRY: &str = "cs_main_froxel_inject";

/// Resource layout of the injection pass.
///
/// The volume is written; the camera, the lighting block and the fog block
/// are uniforms; the cascades come from the shadow atlas and its comparison
/// sampler.
pub const FROXEL_INJECT_RESOURCES: [Resource; 7] = [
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
        name: "camera",
        kind: ResourceKind::Uniform(CameraUniform::WGSL_NAME),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "lighting",
        kind: ResourceKind::Uniform(LightingUniform::WGSL_NAME),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "csm_tex",
        kind: ResourceKind::TextureDepthArray,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "shadow_sampler",
        kind: ResourceKind::SamplerComparison,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "params",
        kind: ResourceKind::Uniform(FroxelUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<FroxelUniform>() as u64),
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "fog",
        kind: ResourceKind::Uniform(FogUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<FogUniform>() as u64),
    },
];

/// Whole WGSL module of the injection pass.
pub const FROXEL_INJECT: &str = include_str!("froxel_inject_generated.wgsl");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_injection_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(FROXEL_INJECT).expect("the pass must parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the pass must validate");
    }

    #[test]
    fn the_injection_writes_the_volume() {
        assert!(
            FROXEL_INJECT.contains("texture_storage_3d<rgba16float,write>"),
            "{FROXEL_INJECT}"
        );
        assert!(
            FROXEL_INJECT.contains("textureStore("),
            "the store lowers: {FROXEL_INJECT}"
        );
        assert!(FROXEL_INJECT.contains(CS_ENTRY), "{FROXEL_INJECT}");
    }

    /// The artifact declares exactly the table's bindings, with the kinds the
    /// pipeline layout builds.
    #[test]
    fn the_injection_bindings_match_the_table() {
        crate::binding_table::assert_bindings_match_table(
            FROXEL_INJECT,
            &FROXEL_INJECT_RESOURCES,
            |kind, inner| match kind {
                ResourceKind::StorageTexture3d => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Storage { .. },
                        dim: naga::ImageDimension::D3,
                        ..
                    }
                ),
                ResourceKind::TextureDepthArray => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Depth { .. },
                        dim: naga::ImageDimension::D2,
                        arrayed: true,
                        ..
                    }
                ),
                ResourceKind::SamplerComparison => {
                    matches!(inner, naga::TypeInner::Sampler { comparison: true })
                }
                ResourceKind::Uniform(_) => matches!(inner, naga::TypeInner::Struct { .. }),
                _ => false,
            },
        );
    }
}
