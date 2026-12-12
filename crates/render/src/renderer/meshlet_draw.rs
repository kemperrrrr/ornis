//! Meshlet culling of the shared batch in the g-buffer pass (#235, stage
//! 2b), opt-in through
//! [`set_meshlet_culling`](Renderer3D::set_meshlet_culling).
//!
//! On a frame with the indirect batch armed (the GPU compaction of
//! [`set_indirect_draw`](Renderer3D::set_indirect_draw)) and meshlets
//! uploaded for the batch's mesh
//! ([`set_shared_meshlets`](Renderer3D::set_shared_meshlets)), the
//! prepare stages a [`MeshletCull`] under the batch's view-projection (the
//! eye recovered from it, [`MeshletView::of_camera`]). The g-buffer pass
//! then records its dispatches right after the instance compaction and
//! draws the kept meshlets through the indirect g-buffer pipeline — the
//! one the culler's levels draw with — issuing one `draw_indexed_indirect`
//! per meshlet over its triangles, with its instance list bound as the
//! visible list, instead of one per LOD level over whole instances.
//!
//! Only the camera's g-buffer pass draws meshlets: the forward pass and
//! the shadow views keep their instance draws (whole visible instances, a
//! superset of the kept meshlets, so the pixels are the same), and the
//! two-phase Hi-Z path takes precedence when it is on. Each meshlet's list
//! has room for a whole culler region, so no kept pair is ever dropped; a
//! culler too large for those lists to fit one storage binding keeps the
//! instance draw.

use glam::Mat4;
use ornis_assets::meshlets::MeshletSet;

use super::triangle_cull::{CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE};
use super::{BatchDraw, Renderer3D, read_lock};
use crate::gpu_culling::Culler;
use crate::mesh::Mesh;
use crate::meshlet_cull::{MeshletCull, MeshletGeometry, MeshletStats, MeshletView};

/// Whether every colour pipeline drawing the meshlets (the classic
/// g-buffer pipelines) culls counter-clockwise back faces, so the cone test
/// may drop meshlets facing away.
const BACKFACE: bool = matches!(CUSTOM_CULL_MODE, Some(wgpu::Face::Back))
    && matches!(CUSTOM_FRONT_FACE, wgpu::FrontFace::Ccw);

/// The opt-in switch, the batch mesh's meshlets and their culling.
#[derive(Default)]
pub(super) struct MeshletDraw {
    /// Whether frames cull and draw meshlets.
    enabled: bool,
    /// The shared batch mesh's meshlets.
    geometry: Option<MeshletGeometry>,
    /// The culling, created by the first staged frame.
    cull: Option<MeshletCull>,
    /// Whether this frame's culling was staged and not yet recorded.
    armed: bool,
}

/// What the g-buffer pass draws one frame's kept meshlets with.
pub(super) struct MeshletBatch {
    /// The g-buffer's group 0 over the culler's records.
    source: wgpu::BindGroup,
    /// Group 1 of each drawn meshlet: its instance list.
    groups: Vec<wgpu::BindGroup>,
}

/// Whether `mesh` can be drawn through `geometry`'s meshlets: it holds
/// every vertex they reference.
fn drawable(geometry: &MeshletGeometry, mesh: &Mesh) -> bool {
    geometry.vertex_span <= mesh.vertex_count
}

/// The culler whose compacted `batch` the frame's meshlets cull: only an
/// indirect batch with the culling `armed` and no CPU list (`listed`).
fn meshlet_culler(batch: BatchDraw<'_>, (armed, listed): (bool, bool)) -> Option<&Culler> {
    match (batch, armed, listed) {
        (BatchDraw::Indirect { culler }, true, false) => Some(culler),
        _ => None,
    }
}

impl MeshletDraw {
    /// Stages the culling under `view_proj` when it is on, has meshlets and
    /// `culler` exists; whether it did.
    fn stage(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        culler: Option<&Culler>,
        view_proj: Mat4,
    ) -> bool {
        let (Some(geometry), Some(culler), true) = (self.geometry.as_ref(), culler, self.enabled)
        else {
            return false;
        };
        let cull = self.cull.get_or_insert_with(|| MeshletCull::new(device));
        let view = MeshletView::of_camera(view_proj, BACKFACE);
        cull.stage((device, queue), culler, geometry, &view)
    }

    /// Records the staged culling after `culler`'s compaction when `mesh`
    /// can be drawn through the meshlets; the batch to draw them with
    /// (`source`, the g-buffer's group 0 over the culler's records, and the
    /// lists' groups under `lists`, the indirect pipelines' group-1 layout).
    fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (culler, mesh): (&Culler, &Mesh),
        (lists, source): (&wgpu::BindGroupLayout, wgpu::BindGroup),
    ) -> Option<MeshletBatch> {
        let geometry = self
            .geometry
            .as_ref()
            .filter(|geometry| drawable(geometry, mesh))?;
        let cull = self.cull.as_mut()?;
        cull.record((device, encoder), culler, geometry);
        let groups = cull.list_groups(device, lists);
        Some(MeshletBatch { source, groups })
    }
}

impl Renderer3D {
    /// Opt-in switch for meshlet culling of the shared batch in the
    /// g-buffer pass (#235, see the `meshlet_draw` module): with the
    /// indirect batch armed and meshlets uploaded for its mesh
    /// ([`set_shared_meshlets`](Self::set_shared_meshlets)), the camera's
    /// g-buffer draws only the meshlets inside the frustum and, where the
    /// pipelines cull back faces, facing the eye. Default off (every frame
    /// unchanged).
    // qual:api — public opt-in; the frame A/B (separate crate root) and the pixel gates switch it.
    pub fn set_meshlet_culling(&self, enabled: bool) {
        self.meshlet_state().enabled = enabled;
    }

    /// Uploads `set`, the meshlets of the shared batch's mesh (every level,
    /// the levels' base vertices included — e.g.
    /// [`sphere_lod_meshlets`](crate::sphere_lod_meshlets) for
    /// [`create_sphere_lods`](crate::create_sphere_lods)); whether they
    /// took ([`MeshletGeometry::new`] refuses an empty set). The meshlet
    /// draw needs the mesh to hold every vertex the meshlets reference; a
    /// frame drawing another mesh keeps the instance draw.
    // qual:api — public upload; the frame A/B (separate crate root) and the pixel gates call it.
    pub fn set_shared_meshlets(&self, device: &wgpu::Device, set: &MeshletSet) -> bool {
        let geometry = MeshletGeometry::new(device, set);
        let uploaded = geometry.is_some();
        self.meshlet_state().geometry = geometry;
        uploaded
    }

    /// The last completed readback of the meshlet culling: the pairs one
    /// frame kept and the meshlet draws it issued; [`None`] before the first.
    // qual:api — public readback; the frame A/B (separate crate root) reports it.
    pub fn meshlet_stats(&self) -> Option<MeshletStats> {
        self.meshlet_state()
            .cull
            .as_ref()
            .and_then(MeshletCull::stats)
    }

    /// Stages this frame's meshlet culling of the armed indirect batch
    /// under `view_proj` (a no-op disarming the draw when it is off).
    pub(super) fn stage_meshlets(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: Mat4,
    ) {
        let culler = read_lock(&self.culler);
        let mut state = self.meshlet_state();
        state.armed = state.stage((device, queue), culler.as_ref(), view_proj);
    }

    /// Disarms the meshlet draw (a frame without an armed indirect batch).
    pub(super) fn disarm_meshlets(&self) {
        self.meshlet_state().armed = false;
    }

    /// Records this frame's meshlet culling of `batch` when it is the
    /// culler's compacted batch (its compaction recorded into `encoder`
    /// before) and no CPU list draws it (`listed`); the batch the g-buffer
    /// pass draws the kept meshlets of `mesh` with, or [`None`] for the
    /// instance draw. Disarms the culling either way.
    pub(super) fn record_meshlets(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        batch: BatchDraw<'_>,
        (mesh, listed): (&Mesh, bool),
    ) -> Option<MeshletBatch> {
        let mut state = self.meshlet_state();
        let armed = std::mem::take(&mut state.armed);
        let culler = meshlet_culler(batch, (armed, listed))?;
        let source = self.indirect_source_group(device, culler);
        let lists = (&self.gbuffer_indices_bind_group_layout, source);
        state.record((device, encoder), (culler, mesh), lists)
    }

    /// Draws the kept meshlets of `batch` over `mesh`'s vertices (see
    /// [`record_meshlets`](Self::record_meshlets)) through the indirect
    /// g-buffer pipeline.
    pub(super) fn draw_meshlet_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        batch: &MeshletBatch,
        motion: bool,
    ) {
        rpass.set_pipeline(match motion {
            true => &self.gbuffer_motion_indirect_pipeline,
            false => &self.gbuffer_indirect_pipeline,
        });
        rpass.set_bind_group(0, &batch.source, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        let state = self.meshlet_state();
        if let (Some(cull), Some(geometry)) = (state.cull.as_ref(), state.geometry.as_ref()) {
            cull.draw(rpass, geometry, &batch.groups);
        }
    }

    /// The meshlet draw's state.
    fn meshlet_state(&self) -> std::sync::MutexGuard<'_, MeshletDraw> {
        self.meshlet_draw
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
