//! GPU particle pass: translated from Rust through LLVM IR.
//!
//! The shaders live in `crates/gpu-particles`. One module holds every entry:
//! the spawn/simulate/subevents/pad/sort/args compute kernels and the
//! billboard, mesh and trail vertex stages plus their shared fragment stage.
//!
//! `xtask build-shaders --package ornis-gpu-particles --entry all --artifact
//! crates/render/src/shaders/particles_generated.wgsl` writes the checked-in
//! artifact; `--multisampled-textures 0:6` writes the 4x variant
//! `particles_msaa_generated.wgsl`. `--check` in CI catches drift of both.

use super::{Resource, ResourceKind};
use crate::particles::ParticleParams;

/// Compute entry point that integrates the live list and appends survivors.
pub const SIMULATE_ENTRY: &str = "cs_main_simulate";
/// Compute entry point that appends the frame's spawns.
pub const SPAWN_ENTRY: &str = "cs_main_spawn";
/// Compute entry point that spawns children from the event ring.
pub const SUBEVENTS_ENTRY: &str = "cs_main_subevents";
/// Compute entry point that pads the list with sort sentinels.
pub const PAD_ENTRY: &str = "cs_main_pad";
/// Compute entry point that zeroes the frame's destination counter.
pub const CLEAR_ENTRY: &str = "cs_main_clear";
/// Compute entry point of one bitonic compare-exchange stage.
pub const SORT_ENTRY: &str = "cs_main_sort";
/// Compute entry point that publishes the draw-indirect record.
pub const ARGS_ENTRY: &str = "cs_main_args";
/// Billboard vertex entry point.
pub const VS_ENTRY: &str = "vs_main";
/// Mesh-particle vertex entry point.
pub const VS_MESH_ENTRY: &str = "vs_main_mesh";
/// Trail-ribbon vertex entry point.
pub const VS_TRAIL_ENTRY: &str = "vs_main_trail";
/// Billboard fragment entry point.
pub const FS_ENTRY: &str = "fs_main";

/// Bytes of the parameter uniform block (one `vec4` per ABI column).
pub const PARAM_BYTES: u64 = ParticleParams::BYTE_SIZE as u64;

/// Bindings of the simulation kernels.
pub const COMPUTE_RESOURCES: [Resource; 8] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "params",
        kind: ResourceKind::Uniform(ParticleParams::WGSL_NAME),
        min_size: Some(PARAM_BYTES),
    },
    Resource {
        group: 0,
        binding: 1,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "src",
        kind: ResourceKind::StorageReadArray("f32"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 2,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "dst",
        kind: ResourceKind::StorageRw("array<f32>"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 3,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "counters",
        kind: ResourceKind::StorageRw("array<atomic<u32>>"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 4,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "args",
        kind: ResourceKind::StorageRw("array<u32>"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 9,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "events",
        kind: ResourceKind::StorageRw("array<f32>"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "depth",
        kind: ResourceKind::TextureDepth,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 10,
        visibility: wgpu::ShaderStages::COMPUTE,
        name: "colliders",
        kind: ResourceKind::StorageReadArray("f32"),
        min_size: None,
    },
];

/// Bindings of the billboard draw.
pub const DRAW_RESOURCES: [Resource; 5] = [
    Resource {
        group: 0,
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        name: "params",
        kind: ResourceKind::Uniform(ParticleParams::WGSL_NAME),
        min_size: Some(PARAM_BYTES),
    },
    Resource {
        group: 0,
        binding: 5,
        visibility: wgpu::ShaderStages::VERTEX,
        name: "particles",
        kind: ResourceKind::StorageReadArray("f32"),
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 6,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "depth",
        kind: ResourceKind::TextureDepth,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 7,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "sprite",
        kind: ResourceKind::TextureFloat,
        min_size: None,
    },
    Resource {
        group: 0,
        binding: 8,
        visibility: wgpu::ShaderStages::FRAGMENT,
        name: "sprite_sampler",
        kind: ResourceKind::Sampler,
        min_size: None,
    },
];

/// The translated particle module.
#[must_use]
pub fn wgsl_source() -> &'static str {
    include_str!("particles_generated.wgsl")
}

/// The translated module for a frame sample count: the 4x build declares the
/// depth texture multisampled, loads the fragment's own sample and has the
/// compute kernels read sample 0.
#[must_use]
pub fn wgsl_source_for_samples(sample_count: u32) -> &'static str {
    if sample_count > 1 {
        include_str!("particles_msaa_generated.wgsl")
    } else {
        wgsl_source()
    }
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
    fn particles_generated_validates_with_naga() {
        assert_valid_wgsl("particles_generated", wgsl_source());
    }

    #[test]
    fn the_msaa_variant_declares_a_multisampled_depth() {
        let source = wgsl_source_for_samples(crate::renderer::MSAA_SAMPLE_COUNT);
        assert_valid_wgsl("particles_msaa_generated", source);
        assert!(source.contains("texture_depth_multisampled_2d"));
        assert!(!wgsl_source().contains("texture_depth_multisampled_2d"));
    }

    #[test]
    fn particles_generated_contains_every_entry() {
        let module = naga::front::wgsl::parse_str(wgsl_source()).expect("parse");
        for entry in [
            SIMULATE_ENTRY,
            SPAWN_ENTRY,
            SUBEVENTS_ENTRY,
            PAD_ENTRY,
            CLEAR_ENTRY,
            SORT_ENTRY,
            ARGS_ENTRY,
        ] {
            assert_eq!(
                super::super::entry_stage(&module, entry),
                Some(naga::ShaderStage::Compute),
                "{entry}"
            );
        }
        assert_eq!(
            super::super::entry_stage(&module, VS_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, VS_MESH_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, VS_TRAIL_ENTRY),
            Some(naga::ShaderStage::Vertex)
        );
        assert_eq!(
            super::super::entry_stage(&module, FS_ENTRY),
            Some(naga::ShaderStage::Fragment)
        );
    }

    #[test]
    fn particle_resources_cover_shader_and_layout() {
        let module = naga::front::wgsl::parse_str(wgsl_source()).expect("parse");
        let bindings = super::super::declared_bindings(&module);
        for resource in COMPUTE_RESOURCES.iter().chain(DRAW_RESOURCES.iter()) {
            assert!(
                bindings.contains(&(resource.group, resource.binding)),
                "missing {}",
                resource.name
            );
        }
    }
}
