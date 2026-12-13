//! Wiring of the meshlet culling's compute passes (#235): the kernel
//! module and its pipelines, the buffer and layout helpers, and the
//! indirect dispatch of the culling.

use super::args::DISPATCH_BYTES;
use super::records::record_offset;
use super::{PARAMS_BINDING, PARAMS_BYTES, STORAGE_BINDINGS, WRITTEN};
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
/// into `pass` (after the args dispatches there: each dispatch is its own
/// usage scope, so the args written as storage serve as indirect args
/// in the same pass), from record `r`'s args in `dispatches`
/// (`cs_main_meshlet_args` wrote them: `x` over the instances the level
/// lists, `y` over the record's meshlets, which `level_records` chunks to
/// the device's rows). The `x`
/// cap is the instance culler's own: its dispatch covers a region's
/// instances in one dimension at the same 64 per workgroup.
pub(super) fn dispatch(
    (pass, pipeline, group): (
        &mut wgpu::ComputePass<'_>,
        &wgpu::ComputePipeline,
        &wgpu::BindGroup,
    ),
    records: &[MeshletParams],
    stride: u64,
    dispatches: &wgpu::Buffer,
) {
    pass.set_pipeline(pipeline);
    for (index, record) in records.iter().enumerate() {
        if record.meshlets == 0 {
            continue;
        }
        pass.set_bind_group(0, group, &[record_offset(index, stride)]);
        pass.dispatch_workgroups_indirect(dispatches, index as u64 * DISPATCH_BYTES);
    }
}

/// The kernel module (both entries), built once per culling.
pub(super) fn module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("meshlet cull"),
        source: wgpu::ShaderSource::Wgsl(CULL_WGSL.into()),
    })
}

/// The `entry` pipeline of `module` (see [`module`]) over `layout`.
pub(super) fn pipeline(
    device: &wgpu::Device,
    (module, layout): (&wgpu::ShaderModule, &wgpu::BindGroupLayout),
    entry: &str,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("meshlet cull pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout),
        module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// A uniform binding at `binding` of at least `bytes`, at a dynamic offset
/// when `dynamic`.
pub(super) fn uniform_entry(binding: u32, dynamic: bool, bytes: u64) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: std::num::NonZeroU64::new(bytes),
        },
        count: None,
    }
}

/// `current`, or a new buffer labelled `label` with `usage` of at least
/// `bytes` when `current` is shorter.
pub(super) fn grown(
    device: &wgpu::Device,
    (current, bytes): (&wgpu::Buffer, u64),
    (label, usage): (&str, wgpu::BufferUsages),
) -> wgpu::Buffer {
    match current.size() < bytes {
        true => buffer(device, label, bytes, usage),
        false => current.clone(),
    }
}

/// The layout of the culling entry's one group.
pub(super) fn cull_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let mut entries: Vec<_> = STORAGE_BINDINGS
        .into_iter()
        .zip(WRITTEN)
        .map(|(binding, written)| storage_entry(binding, written))
        .collect();
    entries.push(uniform_entry(PARAMS_BINDING, true, PARAMS_BYTES));
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("meshlet cull layout"),
        entries: &entries,
    })
}
