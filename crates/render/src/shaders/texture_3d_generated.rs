//! 3D-texture probe: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-volume-probe` (`cs_main_texture_3d`): it
//! samples a filtered `texture_3d<f32>`, loads one texel and reads the three
//! axes.
//!
//! `cargo xtask build-shaders --package ornis-gpu-volume-probe --entry
//! cs_main_texture_3d --artifact crates/render/src/shaders/texture_3d_generated.wgsl`
//! writes the checked-in artifact; `--check` in CI catches drift.

use super::{Resource, ResourceKind};

/// Compute entry point of the translated module.
// qual:test_helper
pub const CS_ENTRY: &str = "cs_main_texture_3d";

/// Resource layout of the probe.
// qual:test_helper
pub const TEXTURE_3D_RESOURCES: [Resource; 3] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "volume",
        kind: ResourceKind::Texture3d,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "volume_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "output",
        kind: ResourceKind::StorageRw("array<f32>"),
        min_size: None,
    },
];

/// Whole WGSL module of the probe.
// qual:test_helper
pub const TEXTURE_3D: &str = include_str!("texture_3d_generated.wgsl");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_probe_parses_and_validates() {
        let module = naga::front::wgsl::parse_str(TEXTURE_3D).expect("the probe must parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("the probe must validate");
    }

    #[test]
    fn the_probe_declares_a_volume_and_its_entry() {
        assert!(TEXTURE_3D.contains("texture_3d<f32>"), "{TEXTURE_3D}");
        assert!(TEXTURE_3D.contains(CS_ENTRY), "{TEXTURE_3D}");
        assert!(
            TEXTURE_3D.contains("textureSampleLevel("),
            "the filtered sample lowers: {TEXTURE_3D}"
        );
        assert!(
            TEXTURE_3D.contains("textureLoad("),
            "the texel load lowers: {TEXTURE_3D}"
        );
    }
}
