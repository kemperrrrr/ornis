//! GPU particle pass: translated from Rust through LLVM IR.
//!
//! The shaders live in `crates/gpu-particles`. One module holds every entry:
//! the spawn/simulate/subevents/pad/sort/args compute kernels and the
//! billboard, mesh and trail vertex stages plus their shared fragment stage.
//!
//! `xtask build-shaders --package ornis-gpu-particles --entry all --artifact
//! crates/render-particles/src/shader/particles_generated.wgsl` writes the checked-in
//! artifact; `--multisampled-textures 0:6` writes the 4x variant
//! `particles_msaa_generated.wgsl`. `--check` in CI catches drift of both.

use crate::ParticleParams;
use ornis_render_core::{Resource, ResourceKind};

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
