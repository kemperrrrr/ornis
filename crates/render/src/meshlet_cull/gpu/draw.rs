//! The draw of the meshlet culling's output (#235, stage 2b): the vertex
//! stage's group over the slot records, the meshlet words and the mesh's
//! vertices, and the one indexed indirect draw over the index blocks.

use super::{MeshletCull, VertexGroupKey, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_SLOT_WORDS, MeshletGeometry};

/// Bindings of the vertex stage's group (the g-buffer's
/// `GBUFFER_MESHLET_RESOURCES`): slot records, meshlet words, vertices.
const VERTEX_BINDINGS: [u32; 3] = [1, 2, 3];

impl MeshletCull {
    /// The group (`layout`, the meshlet vertex entry's group 1) over the
    /// output's slot records, `geometry`'s meshlet words and `vertices`,
    /// cached until one of them changes (the output grows, another mesh).
    pub(crate) fn vertex_group(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        (geometry, vertices): (&MeshletGeometry, &wgpu::Buffer),
    ) -> wgpu::BindGroup {
        let key: VertexGroupKey = [
            self.output.clone(),
            geometry.words.clone(),
            vertices.clone(),
        ];
        if let Some((_, group)) = self
            .vertex_group
            .as_ref()
            .filter(|(cached, _)| *cached == key)
        {
            return group.clone();
        }
        let entries: Vec<wgpu::BindGroupEntry<'_>> = VERTEX_BINDINGS
            .into_iter()
            .zip(&key)
            .map(|(binding, buffer)| wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("meshlet vertex group"),
            layout,
            entries: &entries,
        });
        self.vertex_group = Some((key, group.clone()));
        group
    }

    /// Draws the kept meshlets: the output's index blocks as the index
    /// buffer (they number the vertices `slot · 64 + local`, which the
    /// meshlet vertex entry resolves), one `draw_indexed_indirect` over the
    /// draw record. The pipeline and both groups must be bound.
    pub(crate) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>) {
        let first_index = u64::from(self.capacity) * u64::from(MESHLET_SLOT_WORDS) * WORD_BYTES;
        rpass.set_index_buffer(self.output.slice(first_index..), wgpu::IndexFormat::Uint32);
        rpass.draw_indexed_indirect(&self.draw, 0);
    }
}
