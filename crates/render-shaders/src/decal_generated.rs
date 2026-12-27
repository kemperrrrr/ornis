//! Deferred decal pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-decal`. One instanced fullscreen quad per
//! decal: the fragment reconstructs the world position from depth, maps it
//! into the box and paints the albedo and material-parameter layers. The
//! kernel reads `@builtin(sample_index)` and the depth of that sample, so at
//! 4x every covered sample of an edge pixel is tested against its own surface.
//!
//! `xtask build-shaders --package ornis-gpu-decal --entry all --artifact
//! crates/render/src/shaders/decal_generated.wgsl` writes the checked-in
//! artifact; `--multisampled` writes `decal_msaa_generated.wgsl` for the 4x
//! path. `--check` in CI catches drift.

use super::{Resource, ResourceKind};
use ornis_render_core::CameraUniform;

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
/// Depth and the decal storage are `textureLoad`ed/loaded by index; the three
/// material maps are sampled through one sampler. The camera uniform carries
/// the inverse view-projection the fragment reconstructs from.
pub const DECAL_RESOURCES: [Resource; 8] = [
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
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "base_color_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "metallic_roughness_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "normal_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "material_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 7,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "material_id_tex",
        kind: ResourceKind::TextureUint,
        min_size: None,
    },
];

/// Full WGSL source for the decal pass at a sample count.
///
/// At 4x the depth texture declares the multisampled type and every load uses
/// `@builtin(sample_index)`; at 1x the same kernel reads mip 0 of the single
/// sample.
pub fn wgsl_source_for_samples(sample_count: u32) -> &'static str {
    if sample_count > 1 {
        include_str!("decal_msaa_generated.wgsl")
    } else {
        include_str!("decal_generated.wgsl")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(source: &str, label: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{label} must parse: {e}"));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{label} must validate: {e}"));
    }

    #[test]
    fn the_shader_parses_and_validates_at_both_sample_counts() {
        for sample_count in [1, 4] {
            validate(
                wgsl_source_for_samples(sample_count),
                &format!("{sample_count}x"),
            );
        }
    }

    #[test]
    fn the_4x_artifact_reads_the_sample_it_writes() {
        let source = wgsl_source_for_samples(4);
        assert!(source.contains("texture_depth_multisampled_2d"), "{source}");
        assert!(source.contains("@builtin(sample_index)"), "{source}");
        let loads: Vec<&str> = source
            .lines()
            .filter(|line| line.contains("textureLoad(tex_0_0_"))
            .collect();
        assert!(!loads.is_empty(), "{source}");
        for line in loads {
            assert!(
                line.trim_end().ends_with("sample_index);"),
                "every depth load uses the invocation's sample: {line}"
            );
        }
        let single = wgsl_source_for_samples(1);
        assert!(
            !single.contains("multisampled"),
            "the 1x artifact stays single-sample"
        );
        assert!(
            !single.contains("sample_index"),
            "at 1x the sample index is the constant 0, so no builtin is declared: {single}"
        );
        for line in single
            .lines()
            .filter(|line| line.contains("textureLoad(tex_0_0_"))
        {
            assert!(
                line.trim_end().ends_with("0i);"),
                "the 1x artifact reads mip 0 (a 1x texture has no samples): {line}"
            );
        }
    }
}
