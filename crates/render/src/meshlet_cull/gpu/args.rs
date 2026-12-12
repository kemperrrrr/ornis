//! Indirect dispatch args of the meshlet culling (#235): the kernel's
//! `cs_main_meshlet_args` sizes each record's `cs_main_meshlet` dispatch from its level's listed
//! instance count on the GPU, so a frame dispatches the instances it lists
//! rather than the room its regions hold.

use std::num::NonZeroU64;

use super::{PARAMS_BINDING, PARAMS_BYTES, WORD_BYTES, buffer, pipeline, storage_entry};
use crate::meshlet_cull::MeshletParams;

/// Entry point of the args kernel.
const ENTRY: &str = "cs_main_meshlet_args";
/// Binding of the instance culler's indirect args (the listed counts).
const COUNTS_BINDING: u32 = 3;
/// Binding of the dispatch args `cs_main_meshlet_args` writes.
const DISPATCH_BINDING: u32 = 8;
/// Words of one indirect dispatch: the workgroups along `x`, `y`, `z`.
pub(super) const DISPATCH_WORDS: u64 = 3;
/// Bytes of one indirect dispatch.
pub(super) const DISPATCH_BYTES: u64 = DISPATCH_WORDS * WORD_BYTES;
/// Usage of the dispatch args: `cs_main_meshlet_args` writes them, `cs_main_meshlet` dispatches
/// from them.
const DISPATCH_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::INDIRECT);

/// The buffers of the args group: the culler's args, the records, the
/// dispatch args.
type GroupKey = [wgpu::Buffer; 3];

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

impl DispatchArgs {
    /// Builds the pipeline and room for one record's dispatch.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let layout = Self::layout(device);
        Self {
            pipeline: pipeline(device, &layout, ENTRY),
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

    /// The dispatch args `cs_main_meshlet` dispatches from: record `r`'s at byte
    /// `r · DISPATCH_BYTES`.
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

    /// Records one `cs_main_meshlet_args` workgroup per record of `records` with
    /// meshlets into `encoder`, in a pass of its own, reading the listed
    /// counts from `counts` and each record from `params` at `stride`
    /// bytes apart.
    pub(super) fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (counts, params): (&wgpu::Buffer, &wgpu::Buffer),
        records: &[MeshletParams],
        stride: u64,
    ) {
        let group = self.group(device, counts, params);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("meshlet dispatch args"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        for (index, record) in records.iter().enumerate() {
            if record.meshlets == 0 {
                continue;
            }
            // Far below `u32::MAX`: see `dispatch`.
            let offset = u32::try_from(index as u64 * stride).unwrap_or(u32::MAX);
            pass.set_bind_group(0, &group, &[offset]);
            pass.dispatch_workgroups(1, 1, 1);
        }
    }

    /// The group over `counts`, `params` and the dispatch args; rebuilt
    /// when one of them changed.
    fn group(
        &mut self,
        device: &wgpu::Device,
        counts: &wgpu::Buffer,
        params: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        let key = [counts.clone(), params.clone(), self.dispatches.clone()];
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
                storage_entry(DISPATCH_BINDING, true),
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{DISPATCH_BYTES, dispatch_bytes};

    #[test]
    fn the_dispatch_args_round_up_to_a_power_of_two_of_records() {
        assert_eq!(dispatch_bytes(0), DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(1), DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(3), 4 * DISPATCH_BYTES);
        assert_eq!(dispatch_bytes(4), 4 * DISPATCH_BYTES);
    }
}
