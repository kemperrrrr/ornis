//! HDR composite pass: translated from Rust through LLVM IR.
//!
//! The shader lives in `crates/gpu-hdr-composite`: `#[gpu_entry(vertex)]` draws
//! the shared fullscreen quad, and `#[gpu_entry(fragment)]` mixes the deferred
//! and forward layers by the bloom mode word, adds the bloom layer scaled by its
//! intensity, applies the auto-exposure multiplier, and tone maps with the
//! selected curve (ACES on the master path; #164 adds AgX, Khronos PBR Neutral
//! and none plus the optional color-grade chain).
//! `xtask build-shaders --package ornis-gpu-hdr-composite --entry all`
//! compiles the crate and writes the checked-in `hdr_composite_generated.wgsl`
//! beside this file; `--check` in CI catches drift.
//!
//! The resource table below is still the single source of truth for the bind
//! group layout, and it matches the `#[gpu(...)]` attributes in the kernel.

use super::{Resource, ResourceKind};
use ornis_render_core::BloomUniform;
use ornis_render_postfx::auto_exposure::{EXPOSURE_WGSL_NAME, ExposureParams};
use ornis_render_postfx::color_grading::GradeUniform;

/// Vertex entry point of the translated module.
pub const VS_ENTRY: &str = "vs_main";

/// Fragment entry point of the translated module.
pub const FS_ENTRY: &str = "fs_main";

/// Fragment entry point of the final fullscreen fade overlay, drawn by its own pass.
pub const FADE_FS_ENTRY: &str = "fs_main_fade";

/// Bind group 0 binding of the fade overlay's uniform. The composite pass
/// (`HDR_RESOURCES`) does not use it: the fade has a separate bind group layout.
pub const FADE_UNIFORM_BINDING: u32 = 8;

/// Full WGSL source of the pass: the translated module.
#[must_use]
pub fn wgsl_source() -> String {
    include_str!("hdr_composite_generated.wgsl").to_owned()
}

/// The same module serves the vertex stage: both entries live in it.
#[must_use]
pub fn wgsl_vertex_source() -> String {
    wgsl_source()
}

/// Resource layout of the HDR composite pass (what `create_composite_pass`
/// builds its layout from). The uniform carries the explicit minimum size
/// the handwritten layout spelled.
pub const HDR_RESOURCES: [Resource; 8] = [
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
        name: "forward_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "composite_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "bloom_tex",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "bloom_params",
        kind: ResourceKind::Uniform(BloomUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<BloomUniform>() as u64),
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "exposure_params",
        kind: ResourceKind::Uniform(EXPOSURE_WGSL_NAME),
        min_size: Some(std::mem::size_of::<ExposureParams>() as u64),
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "grade_params",
        kind: ResourceKind::Uniform(GradeUniform::WGSL_NAME),
        min_size: Some(std::mem::size_of::<GradeUniform>() as u64),
    },
    Resource {
        group: 0,
        binding: 7,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "color_lut",
        kind: ResourceKind::Texture3d,
        min_size: None,
    },
];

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
    fn hdr_composite_generated_validates_with_naga() {
        assert_valid_wgsl("hdr_composite_generated", &wgsl_source());
    }

    #[test]
    fn hdr_composite_generated_contains_both_entries() {
        let module = naga::front::wgsl::parse_str(&wgsl_source()).expect("parse");
        assert_eq!(
            super::super::entry_stage(&module, VS_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, FS_ENTRY),
            Some(naga::ShaderStage::Fragment)
        );
        let mut entries: Vec<_> = module
            .entry_points
            .iter()
            .map(|entry| (entry.name.as_str(), entry.stage))
            .collect();
        entries.sort_by_key(|(name, _)| *name);
        assert_eq!(
            entries,
            vec![
                (FS_ENTRY, naga::ShaderStage::Fragment),
                (FADE_FS_ENTRY, naga::ShaderStage::Fragment),
                (VS_ENTRY, naga::ShaderStage::Vertex),
            ]
        );
    }

    /// The mode word, the exposure multiplier and the bloom intensity are read
    /// from their uniforms, and the ACES fit is inline.
    #[test]
    fn hdr_composite_generated_reads_its_uniforms() {
        let src = wgsl_source();
        assert!(src.contains("switch "), "{src}");
        assert!(src.contains("2.51f"), "{src}");
        assert!(src.contains("2.43f"), "{src}");
    }

    /// The module holds two passes: the composite (`HDR_RESOURCES`, bindings
    /// 0..=7) and the final fade overlay (binding 8, separate layout). Each
    /// declared binding belongs to exactly one of them.
    #[test]
    fn hdr_resources_cover_shader_and_layout() {
        let module = naga::front::wgsl::parse_str(&wgsl_source()).expect("parse");
        let mut declared: Vec<_> = module
            .global_variables
            .iter()
            .filter_map(|(_, global)| {
                global
                    .binding
                    .as_ref()
                    .map(|b| (b.group, b.binding, global.name.as_deref().unwrap_or("")))
            })
            .collect();
        declared.sort_unstable();
        assert_eq!(
            declared,
            vec![
                (0, 0, "tex_0_0_"),
                (0, 1, "tex_0_1_"),
                (0, 2, "sampler_0_2_"),
                (0, 3, "tex_0_3_"),
                (0, 4, "uniform_struct_0_4_"),
                (0, 5, "uniform_struct_0_5_"),
                (0, 6, "uniform_struct_0_6_"),
                (0, 7, "tex_0_7_"),
                (0, FADE_UNIFORM_BINDING, "uniform_struct_0_8_"),
            ]
        );
        let composite: Vec<_> = HDR_RESOURCES
            .iter()
            .map(|r| (r.group, r.binding, r.name))
            .collect();
        assert_eq!(
            composite,
            vec![
                (0, 0, "deferred_tex"),
                (0, 1, "forward_tex"),
                (0, 2, "composite_sampler"),
                (0, 3, "bloom_tex"),
                (0, 4, "bloom_params"),
                (0, 5, "exposure_params"),
                (0, 6, "grade_params"),
                (0, 7, "color_lut"),
            ]
        );

        // The fade entry uses only the fade uniform; neither composite entry
        // references it.
        let mut fade_bindings = Vec::new();
        for entry in &module.entry_points {
            let mut used: Vec<u32> = entry
                .function
                .expressions
                .iter()
                .filter_map(|(_, expr)| match expr {
                    naga::Expression::GlobalVariable(handle) => module.global_variables[*handle]
                        .binding
                        .as_ref()
                        .map(|b| b.binding),
                    _ => None,
                })
                .collect();
            used.sort_unstable();
            used.dedup();
            if entry.name == FADE_FS_ENTRY {
                fade_bindings = used;
            } else {
                assert!(
                    !used.contains(&FADE_UNIFORM_BINDING),
                    "{} uses the fade uniform",
                    entry.name
                );
            }
        }
        assert_eq!(fade_bindings, vec![FADE_UNIFORM_BINDING]);
    }
}
