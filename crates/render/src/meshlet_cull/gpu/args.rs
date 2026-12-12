//! Indirect dispatch args of the meshlet culling (#235): the kernel's
//! `cs_main_meshlet_args` sizes each record's `cs_main_meshlet` dispatch
//! from its level's listed instance count on the GPU, so a frame
//! dispatches the instances it lists rather than the room its regions
//! hold. It also resets the record's meshlets' instance counts, so the
//! draw template is copied only when the geometry or the draw buffer
//! changes, not every frame.

use std::num::NonZeroU64;

use super::records::record_offset;
use super::{PARAMS_BINDING, PARAMS_BYTES, WORD_BYTES, WORKGROUP, buffer, pipeline, storage_entry};
use crate::meshlet_cull::MeshletParams;

/// Entry point of the args kernel.
const ENTRY: &str = "cs_main_meshlet_args";
/// Binding of the instance culler's indirect args (the listed counts).
const COUNTS_BINDING: u32 = 3;
/// Binding of the draw records whose instance counts it resets.
const DRAW_BINDING: u32 = 6;
/// Binding of the dispatch args `cs_main_meshlet_args` writes.
const DISPATCH_BINDING: u32 = 8;
/// Words of one indirect dispatch: the workgroups along `x`, `y`, `z`.
pub(super) const DISPATCH_WORDS: u64 = 3;
/// Bytes of one indirect dispatch.
pub(super) const DISPATCH_BYTES: u64 = DISPATCH_WORDS * WORD_BYTES;
/// Usage of the dispatch args: `cs_main_meshlet_args` writes them,
/// `cs_main_meshlet` dispatches from them.
const DISPATCH_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::INDIRECT);

/// The buffers of the args group: the culler's args, the records, the
/// draw records, the dispatch args.
type GroupKey = [wgpu::Buffer; 4];

/// Pipeline and dispatch args of `cs_main_meshlet_args`.
pub(super) struct DispatchArgs {
    /// The args kernel's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Layout of its one group.
    layout: wgpu::BindGroupLayout,
    /// One indirect dispatch per record; grows with them.
    dispatches: wgpu::Buffer,
    /// The group and the buffers it binds.
    group: Option<(GroupKey, wgpu::BindGroup)>,
}

/// Bytes of the dispatch args of `count` records (at least one), rounded
/// up to a power of two of records like the record buffer.
fn dispatch_bytes(count: usize) -> u64 {
    DISPATCH_BYTES * (count.max(1) as u64).next_power_of_two()
}

/// Workgroups of `cs_main_meshlet_args` for a record of `meshlets`
/// meshlets: one invocation per meshlet, at least one (its first writes
/// the dispatch).
fn reset_groups(meshlets: u32) -> u32 {
    meshlets.div_ceil(WORKGROUP).max(1)
}

impl DispatchArgs {
    /// Builds the pipeline of the kernel's `module` and room for one
    /// record's dispatch.
    pub(super) fn new(device: &wgpu::Device, module: &wgpu::ShaderModule) -> Self {
        let layout = Self::layout(device);
        Self {
            pipeline: pipeline(device, (module, &layout), ENTRY),
            layout,
            dispatches: buffer(
                device,
                "meshlet dispatches",
                dispatch_bytes(1),
                DISPATCH_USAGE,
            ),
            group: None,
        }
    }

    /// The dispatch args `cs_main_meshlet` dispatches from: record `r`'s at
    /// byte `r · DISPATCH_BYTES`.
    pub(super) fn dispatches(&self) -> &wgpu::Buffer {
        &self.dispatches
    }

    /// Grows the dispatch args to hold `count` records (the group follows
    /// them through its key).
    pub(super) fn fit(&mut self, device: &wgpu::Device, count: usize) {
        let bytes = dispatch_bytes(count);
        if self.dispatches.size() < bytes {
            self.dispatches = buffer(device, "meshlet dispatches", bytes, DISPATCH_USAGE);
        }
    }

    /// Records the `cs_main_meshlet_args` workgroups of every record of
    /// `records` with meshlets into `pass` (the culling's own, ahead of its
    /// dispatches), reading the listed counts from `counts` and each
    /// record from `params` at `stride` bytes apart, and resetting the
    /// counts of the records' meshlets in `draw`.
    pub(super) fn record(
        &mut self,
        (device, pass): (&wgpu::Device, &mut wgpu::ComputePass<'_>),
        (counts, params, draw): (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer),
        records: &[MeshletParams],
        stride: u64,
    ) {
        let group = self.group(device, [counts, params, draw]);
        pass.set_pipeline(&self.pipeline);
        for (index, record) in records.iter().enumerate() {
            if record.meshlets == 0 {
                continue;
            }
            pass.set_bind_group(0, &group, &[record_offset(index, stride)]);
            pass.dispatch_workgroups(reset_groups(record.meshlets), 1, 1);
        }
    }

    /// The group over the culler's args, the records, the draw records
    /// (`buffers`) and the dispatch args; rebuilt when one of them changed.
    fn group(&mut self, device: &wgpu::Device, buffers: [&wgpu::Buffer; 3]) -> wgpu::BindGroup {
        let [counts, params, draw] = buffers;
        let key = [
            counts.clone(),
            params.clone(),
            draw.clone(),
            self.dispatches.clone(),
        ];
        if let Some((_, group)) = self.group.as_ref().filter(|(cached, _)| *cached == key) {
            return group.clone();
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("meshlet dispatch args group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: PARAMS_BINDING,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: params,
                        offset: 0,
                        size: NonZeroU64::new(PARAMS_BYTES),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: COUNTS_BINDING,
                    resource: counts.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: DRAW_BINDING,
                    resource: draw.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: DISPATCH_BINDING,
                    resource: self.dispatches.as_entire_binding(),
                },
            ],
        });
        self.group = Some((key, group.clone()));
        group
    }

    /// The layout of the args kernel's one group.
    fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("meshlet dispatch args layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: PARAMS_BINDING,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: NonZeroU64::new(PARAMS_BYTES),
                    },
                    count: None,
                },
                storage_entry(COUNTS_BINDING, false),
                storage_entry(DRAW_BINDING, true),
                storage_entry(DISPATCH_BINDING, true),
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{DISPATCH_BYTES, WORKGROUP, dispatch_bytes, reset_groups};

    #[test]
    fn the_dispatch_args_round_up_to_a_power_of_two_of_records() {
        assert_eq!(dispatch_bytes(0), DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(1), DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(3), 4 * DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(4), 4 * DISPATCH_BYTES);
    }

    #[test]
    fn the_reset_covers_every_meshlet_of_a_record() {
        assert_eq!(reset_groups(0), 1, "the dispatch is still written");
        assert_eq!(reset_groups(1), 1);
        assert_eq!(reset_groups(WORKGROUP), 1);
        assert_eq!(reset_groups(WORKGROUP + 1), 2);
        assert_eq!(reset_groups(u16::MAX.into()), 1024);
    }
}
