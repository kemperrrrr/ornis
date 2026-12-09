//! Deferred decal pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-decal`. One instanced fullscreen quad per
//! decal: the fragment reconstructs the world position from depth, maps it
//! into the box and paints the albedo and material-parameter layers.
//!
//! `xtask build-shaders --package ornis-gpu-decal --entry all --artifact
//! crates/render/src/shaders/decal_generated.wgsl` writes the checked-in
//! artifact; `--multisampled` writes `decal_msaa_generated.wgsl` for the 4x
//! path. `--check` in CI catches drift.

use super::{Resource, ResourceKind};
use crate::renderer::CameraUniform;

/// Vertex entry point of the translated module.
pub const VS_ENTRY: &str = "vs_main";

/// Fragment entry point of the translated module.
pub const FS_ENTRY: &str = "fs_main";

/// Fragment interface location of the quad UV.
pub const UV_LOCATION: u32 = 0;

/// Fragment interface location of the flat decal instance index.
pub const DECAL_LOCATION: u32 = 1;

/// Resource layout of the decal pass.
///
/// Depth and the decal storage are `textureLoad`ed/loaded by index, so no
/// sampler is bound. The camera uniform carries the inverse view-projection
/// the fragment reconstructs from.
pub const DECAL_RESOURCES: [Resource; 3] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "depth_tex",
        kind: ResourceKind::TextureDepth,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "camera",
        kind: ResourceKind::Uniform(CameraUniform::WGSL_NAME),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "decals",
        kind: ResourceKind::StorageReadArray("f32"),
        min_size: None,
    },
];

/// Full WGSL source for the decal pass at a sample count.
///
/// At 4x the depth texture declares the multisampled type and the kernel
/// reads sample 0, like the SSAO kernel.
pub fn wgsl_source_for_samples(sample_count: u32) -> String {
    if sample_count > 1 {
        include_str!("decal_msaa_generated.wgsl").to_string()
    } else {
        include_str!("decal_generated.wgsl").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_parses_and_validates_at_both_sample_counts() {
        for sample_count in [1, 4] {
            let source = wgsl_source_for_samples(sample_count);
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|e| panic!("{sample_count}x must parse: {e}"));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{sample_count}x must validate: {e}"));
        }
    }

    #[test]
    fn the_4x_artifact_declares_multisampled_depth() {
        let source = wgsl_source_for_samples(4);
        assert!(source.contains("texture_depth_multisampled_2d"), "{source}");
        assert!(
            !wgsl_source_for_samples(1).contains("multisampled"),
            "the 1x artifact stays single-sample"
        );
    }
}
