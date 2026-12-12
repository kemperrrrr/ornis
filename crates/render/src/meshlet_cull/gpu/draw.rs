//! The draw of the meshlet culling's output (#235, stage 2b): per drawn
//! meshlet, the g-buffer indirect vertex entry's group 1 over the
//! meshlet's instance list, and one indexed indirect draw over the
//! meshlet's triangles with the instance count the kernel counted.
//!
//! Every meshlet is drawn, kept pairs or not: the instance count lives on
//! the GPU, and `multi_draw_indexed_indirect_count` (which would skip the
//! empty ones) is not part of WebGPU.
//!
//! The draw records' static words come from the geometry's template,
//! copied in only when the geometry or the draw buffer changes; the args
//! dispatches reset the counts every frame.

use std::num::NonZeroU64;
use std::sync::Arc;

use super::{ListGroupKey, MeshletCull, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_DRAW_WORDS, MeshletGeometry};

/// What one frame draws its kept meshlets with, self-contained so the
/// draw does not depend on the culling's or the geometry's later state.
pub(crate) struct MeshletDraws {
    /// The list group of every meshlet the lists have room for (see
    /// [`MeshletCull::draws`]); the frame draws the first `drawn`.
    groups: Arc<[wgpu::BindGroup]>,
    /// Meshlets of the frame's culled levels.
    drawn: usize,
    /// The geometry's meshlet-ordered indices.
    indices: wgpu::Buffer,
    /// The draw records the frame's culling counted into.
    records: wgpu::Buffer,
}

impl MeshletCull {
    /// The draws of the last [`record`](Self::record) of `geometry`: its
    /// lists' groups (`layout`, group 1 of the indirect g-buffer pipelines:
    /// the visible list at binding 0), one per meshlet the lists have room
    /// for, cached until the lists move (a grown output, another region,
    /// stride or room); a frame culling fewer levels draws a prefix.
    pub(crate) fn draws(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        geometry: &MeshletGeometry,
    ) -> MeshletDraws {
        let key: ListGroupKey = (
            self.output.clone(),
            self.lists.region,
            self.lists.stride,
            self.lists.room,
        );
        let cached = self
            .list_groups
            .as_ref()
            .filter(|(cached, _)| *cached == key);
        let groups = match cached {
            Some((_, groups)) => Arc::clone(groups),
            None => {
                let groups = self.list_groups(device, layout, self.lists.room);
                self.list_groups = Some((key, Arc::clone(&groups)));
                groups
            }
        };
        MeshletDraws {
            drawn: (self.lists.drawn as usize).min(groups.len()),
            groups,
            indices: geometry.indices.clone(),
            records: self.draw.clone(),
        }
    }

    /// Copies `template` (a geometry's draw template) over the draw records
    /// unless the draw buffer already holds it.
    pub(super) fn copy_template(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        template: &wgpu::Buffer,
    ) {
        let key = (template.clone(), self.draw.clone());
        if self.templated.as_ref() != Some(&key) {
            encoder.copy_buffer_to_buffer(template, 0, &self.draw, 0, template.size());
            self.templated = Some(key);
        }
    }

    /// One list group per meshlet of `meshlets` over its list.
    fn list_groups(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        meshlets: u32,
    ) -> Arc<[wgpu::BindGroup]> {
        let stride = u64::from(self.lists.stride) * WORD_BYTES;
        let size = NonZeroU64::new(u64::from(self.lists.region.max(1)) * WORD_BYTES);
        (0..u64::from(meshlets))
            .map(|meshlet| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("meshlet list group"),
                    layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &self.output,
                            offset: meshlet * stride,
                            size,
                        }),
                    }],
                })
            })
            .collect()
    }
}

impl MeshletDraws {
    /// Draws the kept meshlets: the meshlet-ordered indices as the index
    /// buffer, then per drawn meshlet its list group and its
    /// `draw_indexed_indirect`. The indirect pipeline, its group 0 and the
    /// mesh's vertex buffer must be bound.
    pub(crate) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>) {
        rpass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        let record = MESHLET_DRAW_WORDS as u64 * WORD_BYTES;
        for (meshlet, group) in (0..).zip(&self.groups[..self.drawn]) {
            rpass.set_bind_group(1, group, &[]);
            rpass.draw_indexed_indirect(&self.records, meshlet * record);
        }
    }
}
