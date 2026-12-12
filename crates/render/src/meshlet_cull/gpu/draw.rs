//! The draw of the meshlet culling's output (#235, stage 2b): per drawn
//! meshlet, the g-buffer indirect vertex entry's group 1 over the
//! meshlet's instance list, and one indexed indirect draw over the
//! meshlet's triangles with the instance count the kernel counted.

use std::num::NonZeroU64;

use super::{ListGroupKey, MeshletCull, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_DRAW_WORDS, MeshletGeometry};

impl MeshletCull {
    /// One group (`layout`, group 1 of the indirect g-buffer pipelines:
    /// the visible list at binding 0) per meshlet of the drawn levels, over
    /// its instance list; cached until the lists move (a grown output,
    /// another region or level count).
    pub(crate) fn list_groups(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
    ) -> Vec<wgpu::BindGroup> {
        let key: ListGroupKey = (self.output.clone(), self.lists);
        if let Some((_, groups)) = self
            .list_groups
            .as_ref()
            .filter(|(cached, _)| *cached == key)
        {
            return groups.clone();
        }
        let stride = u64::from(self.lists.stride) * WORD_BYTES;
        let size = NonZeroU64::new(u64::from(self.lists.region.max(1)) * WORD_BYTES);
        let groups: Vec<wgpu::BindGroup> = (0..u64::from(self.lists.drawn))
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
            .collect();
        self.list_groups = Some((key, groups.clone()));
        groups
    }

    /// Draws the kept meshlets: `geometry`'s meshlet-ordered indices as the
    /// index buffer, then per meshlet its list group (`groups`, see
    /// [`Self::list_groups`]) and its `draw_indexed_indirect`. The indirect
    /// pipeline, its group 0 and the mesh's vertex buffer must be bound.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        geometry: &MeshletGeometry,
        groups: &[wgpu::BindGroup],
    ) {
        rpass.set_index_buffer(geometry.indices.slice(..), wgpu::IndexFormat::Uint32);
        let record = MESHLET_DRAW_WORDS as u64 * WORD_BYTES;
        for (meshlet, group) in (0..).zip(groups) {
            rpass.set_bind_group(1, group, &[]);
            rpass.draw_indexed_indirect(&self.draw, meshlet * record);
        }
    }
}
