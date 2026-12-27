//! Skybox pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-sky`. Background pixels sample the
//! radiance cube; covered pixels keep the lit HDR. Depth is loaded, not
//! attached, so the 1x HDR target can sit beside an MSAA g-buffer.
//! `xtask build-shaders --check` keeps the artifacts in step with the kernel.

use super::{Resource, ResourceKind};
use ornis_render_core::CameraUniform;

/// Vertex entry point of the translated module.
pub const VS_ENTRY: &str = "vs_main";

/// Fragment entry point of the translated module.
pub const FS_ENTRY: &str = "fs_main";

/// Sky intensity uniform (`SkyParams` in the kernel).
pub const SKY_PARAMS_NAME: &str = "SkyParams";

/// Resource layout of the skybox pass.
pub const SKY_RESOURCES: [Resource; 6] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "hdr_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "sky_sampler",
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
        name: "sky_cube",
        kind: ResourceKind::TextureCube,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "sky_params",
        kind: ResourceKind::Uniform(SKY_PARAMS_NAME),
        min_size: Some(16),
    },
];

/// Full WGSL source for the skybox at one sample count.
#[must_use]
pub fn wgsl_source_for_samples(sample_count: u32) -> String {
    if sample_count > 1 {
        include_str!("sky_msaa_generated.wgsl").to_owned()
    } else {
        wgsl_source()
    }
}

/// Full WGSL source of the single-sample pass.
#[must_use]
pub fn wgsl_source() -> String {
    include_str!("sky_generated.wgsl").to_owned()
}

/// The same module serves the vertex stage.
#[must_use]
pub fn wgsl_vertex_source() -> String {
    wgsl_source()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_wgsl(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name} must parse: {e}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
    }

    #[test]
    fn sky_generated_validates_with_naga() {
        assert_valid_wgsl("sky", &wgsl_source());
        assert_valid_wgsl("sky 4x", &wgsl_source_for_samples(4));
    }

    #[test]
    fn sky_4x_declares_a_multisampled_depth_texture() {
        assert!(wgsl_source().contains("texture_depth_2d"));
        assert!(
            wgsl_source_for_samples(4).contains("texture_depth_multisampled_2d"),
            "the 4x pass reads unresolved g-buffer depth"
        );
    }
}
