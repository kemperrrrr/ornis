//! GPU environment bake: translated from Rust through LLVM IR.
//!
//! The kernels live in `crates/gpu-sky-bake`. Each entry writes interleaved
//! RGB into a storage buffer the host copies into cube faces.
//! `xtask build-shaders --check` keeps the artifact in step with the kernels.

use ornis_render_core::{Resource, ResourceKind};

/// Equirect → cube entry.
pub const CS_EQUIRECT: &str = "cs_main_equirect";
/// Cosine irradiance entry.
pub const CS_IRRADIANCE: &str = "cs_main_irradiance";
/// GGX prefilter entry.
pub const CS_PREFILTER: &str = "cs_main_prefilter";
/// Procedural Preetham cube entry.
pub const CS_PROCEDURAL: &str = "cs_main_procedural";

/// Bake params uniform name used by the host packer.
pub const BAKE_PARAMS_NAME: &str = "BakeParams";
/// Procedural params uniform name used by the host packer.
pub const PROCEDURAL_PARAMS_NAME: &str = "ProceduralParams";

/// Resource layout shared by every bake entry.
pub const BAKE_RESOURCES: [Resource; 6] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "equirect_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "bake_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "bake_params",
        kind: ResourceKind::Uniform(BAKE_PARAMS_NAME),
        min_size: Some(16),
    },
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "bake_dst",
        kind: ResourceKind::StorageRw("f32"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "procedural_params",
        kind: ResourceKind::Uniform(PROCEDURAL_PARAMS_NAME),
        min_size: Some(32),
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "env_cube",
        kind: ResourceKind::TextureCube,
        min_size: None,
    },
];

/// Full WGSL source of the bake module.
#[must_use]
pub fn wgsl_source() -> String {
    include_str!("sky_bake_generated.wgsl").to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_bake_generated_validates_with_naga() {
        let source = wgsl_source();
        let module = naga::front::wgsl::parse_str(&source).expect("parse bake");
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator.validate(&module).expect("validate bake");
        let names: Vec<_> = module
            .entry_points
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert!(names.contains(&CS_EQUIRECT));
        assert!(names.contains(&CS_IRRADIANCE));
        assert!(names.contains(&CS_PREFILTER));
        assert!(names.contains(&CS_PROCEDURAL));
    }
}
