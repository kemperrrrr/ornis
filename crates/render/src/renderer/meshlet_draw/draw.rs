//! The g-buffer pass's draw of a recorded [`MeshletBatch`]: its triangle
//! stream (when the culling recorded one), the kept meshlets' lists, then
//! the coarse levels.

use super::MeshletBatch;
use crate::mesh::Mesh;
use crate::renderer::{Renderer3D, draw_level_args};

impl Renderer3D {
    /// Draws the kept meshlets of `batch` over `mesh`'s vertices (see
    /// [`record_meshlets`](Self::record_meshlets)) through the indirect
    /// g-buffer pipeline, then its coarser levels' compacted instances
    /// over `mesh`'s indices.
    pub(in crate::renderer) fn draw_meshlet_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        batch: &MeshletBatch,
        motion: bool,
    ) {
        self.draw_kept_meshlets(rpass, mesh, batch, motion);
        // The coarse levels (none without LOD) draw over the mesh's indices.
        let coarse = &batch.coarse;
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        draw_level_args(rpass, &coarse.args, (coarse.levels.clone(), &coarse.groups));
    }

    /// Draws the kept meshlets of `batch` — its triangle stream first when
    /// it has one — over `mesh`'s vertices through the indirect g-buffer
    /// pipeline (no coarse level): the second Hi-Z pass draws only these.
    pub(in crate::renderer) fn draw_kept_meshlets(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        batch: &MeshletBatch,
        motion: bool,
    ) {
        if let Some(stream) = &batch.stream {
            stream.draw(rpass, &batch.source, motion);
        }
        rpass.set_pipeline(match motion {
            true => &self.gbuffer_motion_indirect_pipeline,
            false => &self.gbuffer_indirect_pipeline,
        });
        rpass.set_bind_group(0, &batch.source, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        batch.draws.draw(rpass);
    }
}
