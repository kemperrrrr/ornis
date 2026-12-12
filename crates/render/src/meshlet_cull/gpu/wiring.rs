//! Wiring of the meshlet culling's compute passes (#235): the kernel
//! module and its pipelines, the buffer and layout helpers, and the
//! indirect dispatch of the culling.

use super::args::DISPATCH_BYTES;
use crate::meshlet_cull::MeshletParams;

/// Generated from `crates/gpu-meshlet-cull` (`cs_main_meshlet` and
/// `cs_main_meshlet_args`) by `cargo xtask build-shaders`; CI checks it
/// for drift.
const CULL_WGSL: &str = include_str!("../cull_generated.wgsl");

/// A compute buffer binding at `binding`, read-only unless `written`.
pub(super) fn storage_entry(binding: u32, written: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage {
                read_only: !written,
            },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// A buffer of `bytes` labelled `label` with `usage`.
pub(super) fn buffer(
    device: &wgpu::Device,
    label: &str,
    bytes: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage,
        mapped_at_creation: false,
    })
}

/// Records one indirect dispatch per record of `records` with meshlets
/// into `encoder`, from record `r`'s args in `dispatches`
/// (`cs_main_meshlet_args` wrote them: `x` over the instances the level lists, `y` over the record's
/// meshlets, which `level_records` chunks to the device's rows). The `x`
/// cap is the instance culler's own: its dispatch covers a region's
/// instances in one dimension at the same 64 per workgroup.
pub(super) fn dispatch(
    (encoder, pipeline, group): (
        &mut wgpu::CommandEncoder,
        &wgpu::ComputePipeline,
        &wgpu::BindGroup,
    ),
    records: &[MeshletParams],
    stride: u64,
    dispatches: &wgpu::Buffer,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("meshlet cull"),
        timestamp_writes: None,
    });
    pass.set_pipeline(pipeline);
    for (level, record) in records.iter().enumerate() {
        if record.meshlets == 0 {
            continue;
        }
        // `MAX_LOD_LEVELS` records keep every offset far below `u32::MAX`.
        // The record buffer stays far below `u32::MAX` bytes: a chunk per
        // 65 535 meshlets of a level.
        let offset = u32::try_from(level as u64 * stride).unwrap_or(u32::MAX);
        pass.set_bind_group(0, group, &[offset]);
        pass.dispatch_workgroups_indirect(dispatches, level as u64 * DISPATCH_BYTES);
    }
}

/// The kernel module's `entry` pipeline over `layout`.
pub(super) fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    entry: &str,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("meshlet cull pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("meshlet cull"),
        source: wgpu::ShaderSource::Wgsl(CULL_WGSL.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}
