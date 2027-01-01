//! The froxel integration pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-fog` (`fs_main_froxel_integrate`): it
//! mixes the deferred, forward and bloom layers the way the fog pre-pass
//! does, then walks the froxel volume along the view ray. Inside the grid
//! the froxel replaces the analytic fog; past the far edge of the grid the
//! analytic fog continues.
//!
//! `cargo xtask build-shaders --package ornis-gpu-fog --entry
//! fs_main_froxel_integrate --artifact
//! crates/render-shaders/src/froxel_integrate_generated.wgsl` writes the
//! checked-in artifact; `--check` in CI catches drift.

use super::{Resource, ResourceKind};
use ornis_render_core::{BloomUniform, CameraUniform, FogUniform, FroxelUniform};

/// Fragment entry point of the translated module.
pub const FS_ENTRY: &str = "fs_main_froxel_integrate";

/// Resource layout of the integration pass.
///
/// The fog pre-pass resources, plus the volume the froxels live in and the
/// grid parameters.
pub const FROXEL_INTEGRATE_RESOURCES: [Resource; 10] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "deferred_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "fog_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "depth_tex",
        kind: ResourceKind::TextureDepth,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "camera",
        kind: ResourceKind::Uniform(CameraUniform::WGSL_NAME),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "fog_params",
        kind: ResourceKind::Uniform(FogUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<FogUniform>() as u64),
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "forward_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "bloom_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 7,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "bloom_params",
        kind: ResourceKind::Uniform(BloomUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<BloomUniform>() as u64),
    },
    Resource {
        group: 0,
        binding: 8,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "volume",
        kind: ResourceKind::Texture3d,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 9,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "params",
        kind: ResourceKind::Uniform(FroxelUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<FroxelUniform>() as u64),
    },
];

/// Whole WGSL module of the integration pass.
pub const FROXEL_INTEGRATE: &str = include_str!("froxel_integrate_generated.wgsl");

/// Whole WGSL module of the 4x integration pass.
///
/// The same kernel with the g-buffer depth declared multisampled: under MSAA
/// the depth buffer has one sample per coverage, and the pass reads sample
/// zero of it.
pub const FROXEL_INTEGRATE_MSAA: &str = include_str!("froxel_integrate_msaa_generated.wgsl");

/// The module of the integration pass for a render target of `sample_count`
/// samples.
#[must_use]
pub fn wgsl_source_for_samples(sample_count: u32) -> &'static str {
    if sample_count > 1 {
        FROXEL_INTEGRATE_MSAA
    } else {
        FROXEL_INTEGRATE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_integration_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(FROXEL_INTEGRATE).expect("the pass must parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the pass must validate");
    }

    #[test]
    fn the_integration_reads_the_volume() {
        assert!(
            FROXEL_INTEGRATE.contains("texture_3d<f32>"),
            "{FROXEL_INTEGRATE}"
        );
        assert!(
            FROXEL_INTEGRATE.contains("textureLoad("),
            "the volume is read texel by texel: {FROXEL_INTEGRATE}"
        );
        assert!(FROXEL_INTEGRATE.contains(FS_ENTRY), "{FROXEL_INTEGRATE}");
    }

    /// The artifact declares exactly the table's bindings, with the kinds the
    /// pipeline layout builds.
    #[test]
    fn the_integration_bindings_match_the_table() {
        crate::binding_table::assert_bindings_match_table(
            FROXEL_INTEGRATE,
            &FROXEL_INTEGRATE_RESOURCES,
            |kind, inner| match kind {
                ResourceKind::TextureFloat => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Sampled { .. },
                        dim: naga::ImageDimension::D2,
                        arrayed: false,
                        ..
                    }
                ),
                ResourceKind::TextureDepth => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Depth { .. },
                        dim: naga::ImageDimension::D2,
                        arrayed: false,
                        ..
                    }
                ),
                ResourceKind::Texture3d => matches!(
                    inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Sampled { .. },
                        dim: naga::ImageDimension::D3,
                        arrayed: false,
                        ..
                    }
                ),
                ResourceKind::Sampler => {
                    matches!(inner, naga::TypeInner::Sampler { comparison: false })
                }
                ResourceKind::Uniform(_) => matches!(inner, naga::TypeInner::Struct { .. }),
                _ => false,
            },
        );
    }

    /// The 4x artifact is the same kernel with the depth declared
    /// multisampled: under MSAA the g-buffer depth has one sample per
    /// coverage.
    #[test]
    fn the_msaa_artifact_declares_a_multisampled_depth() {
        assert!(
            FROXEL_INTEGRATE.contains("texture_depth_2d"),
            "{FROXEL_INTEGRATE}"
        );
        assert!(
            FROXEL_INTEGRATE_MSAA.contains("texture_depth_multisampled_2d"),
            "{FROXEL_INTEGRATE_MSAA}"
        );
        assert_eq!(wgsl_source_for_samples(1), FROXEL_INTEGRATE);
        assert_eq!(wgsl_source_for_samples(4), FROXEL_INTEGRATE_MSAA);
    }
}
