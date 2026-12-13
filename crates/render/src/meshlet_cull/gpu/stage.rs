//! One entry of the meshlet culling's extra passes (#235, the Hi-Z phases
//! and the triangle stream): its
//! pipeline, its group's layout, and its group cached over the buffers it
//! binds.

use std::num::NonZeroU64;

use super::wiring::{pipeline, storage_entry, uniform_entry};

/// A bind group over buffers, rebuilt when one of them changes.
#[derive(Default)]
struct CachedGroup(Option<(Vec<wgpu::Buffer>, wgpu::BindGroup)>);

/// One group entry: the binding, the buffer and the size it binds
/// ([`None`]: to the buffer's end).
pub(super) type GroupEntry<'a> = (u32, &'a wgpu::Buffer, Option<NonZeroU64>);

impl CachedGroup {
    /// The group of `entries` under `layout`, cached until a buffer of it
    /// changes.
    fn get(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        entries: &[GroupEntry<'_>],
    ) -> wgpu::BindGroup {
        let key: Vec<wgpu::Buffer> = entries
            .iter()
            .map(|&(_, buffer, _)| buffer.clone())
            .collect();
        if let Some((_, group)) = self.0.as_ref().filter(|(cached, _)| *cached == key) {
            return group.clone();
        }
        let entries: Vec<wgpu::BindGroupEntry<'_>> = entries
            .iter()
            .map(|&(binding, buffer, size)| wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: 0,
                    size,
                }),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("meshlet occlusion group"),
            layout,
            entries: &entries,
        });
        self.0 = Some((key, group.clone()));
        group
    }
}

/// One entry's pipeline, its group's layout and its cached group.
pub(super) struct Stage {
    /// The entry's pipeline.
    pipeline: wgpu::ComputePipeline,
    /// Layout of its one group.
    layout: wgpu::BindGroupLayout,
    /// The group of the last frame.
    group: CachedGroup,
}

/// A storage binding of a [`Stage`]: its index, and whether it is written.
pub(super) type StorageBinding = (u32, bool);
/// A uniform binding of a [`Stage`]: its index, whether it takes a dynamic
/// offset, and its bytes.
pub(super) type UniformBinding = (u32, bool, u64);

impl Stage {
    /// The `entry` pipeline of `module` over a group of `storage` and
    /// `uniforms` buffers.
    pub(super) fn new(
        device: &wgpu::Device,
        (module, entry): (&wgpu::ShaderModule, &str),
        (storage, uniforms): (&[StorageBinding], &[UniformBinding]),
    ) -> Self {
        let entries: Vec<wgpu::BindGroupLayoutEntry> = storage
            .iter()
            .map(|&(binding, written)| storage_entry(binding, written))
            .chain(
                uniforms
                    .iter()
                    .map(|&(binding, dynamic, bytes)| uniform_entry(binding, dynamic, bytes)),
            )
            .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(entry),
            entries: &entries,
        });
        Self {
            pipeline: pipeline(device, (module, &layout), entry),
            layout,
            group: CachedGroup::default(),
        }
    }

    /// The pipeline and the group of `entries`.
    pub(super) fn bind(
        &mut self,
        device: &wgpu::Device,
        entries: &[GroupEntry<'_>],
    ) -> (wgpu::ComputePipeline, wgpu::BindGroup) {
        let group = self.group.get(device, &self.layout, entries);
        (self.pipeline.clone(), group)
    }
}
