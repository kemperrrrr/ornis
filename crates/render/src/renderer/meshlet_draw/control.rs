//! Control and recording entry points of the meshlet culling: the
//! on/off setters, the stats and snapshot readbacks, and the
//! record/disarm calls the g-buffer pass drives each frame.

use ornis_assets::meshlets::MeshletSet;

use super::super::{BatchDraw, Renderer3D, read_lock};
use super::{BACKFACE, Mat4, MeshletBatch, MeshletDraw, MeshletDrawStatus, meshlet_culler};
use crate::mesh::Mesh;
use crate::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, MeshletCull, MeshletGeometry, MeshletScreen, MeshletStats, MeshletView,
    meshlet_lod_scale,
};

impl Renderer3D {
    /// Opt-in switch for meshlet culling of the shared batch in the
    /// g-buffer pass (#235, see the `meshlet_draw` module): with the
    /// indirect batch armed and meshlets uploaded for its mesh
    /// ([`set_shared_meshlets`](Self::set_shared_meshlets)), the camera's
    /// g-buffer draws only the meshlets inside the frustum and, where the
    /// pipelines cull back faces, facing the eye. Default off (every frame
    /// unchanged). Turning it off frees the culling's buffers (the instance
    /// lists grow with the culler, see the `meshlet_cull` lists' docs) and
    /// its stats.
    // qual:api — public opt-in; the frame A/B (separate crate root) and the pixel gates switch it.
    pub fn set_meshlet_culling(&self, enabled: bool) {
        let mut state = self.meshlet_state();
        state.enabled = enabled;
        if !enabled {
            state.cull = None;
            state.entry.culls.clear();
            state.entry.candidates.clear();
            state.entry.order.clear();
        }
    }

    /// Whether the meshlet culling reads back the pairs it kept for
    /// [`meshlet_stats`](Self::meshlet_stats): a copy of the draw records
    /// on the frames no readback is in flight. Default off (no copy); a
    /// measurement aid.
    // qual:api — public opt-in; the frame A/B (separate crate root) and the pixel gates switch it.
    pub fn set_meshlet_stats(&self, enabled: bool) {
        self.meshlet_state().stats = enabled;
    }

    /// Whether the meshlet culling drops the meshlets that cover no pixel
    /// centre of a single-sample g-buffer (see the `meshlet_cull` module):
    /// they rasterize no fragment, so the image is the same either way.
    /// Default on; off is the in-run reference of the frame A/B.
    // qual:api — public switch; the frame A/B (separate crate root) turns it off for its reference arm.
    pub fn set_meshlet_pixel_culling(&self, enabled: bool) {
        self.meshlet_state().keep_sub_pixel = !enabled;
    }

    /// Uploads `set`, the meshlets of `mesh` (one of the shared
    /// meshes — several may be shared at once, matched per mesh;
    /// every level, the levels' base vertices included — e.g.
    /// [`sphere_lod_meshlets`](crate::sphere_lod_meshlets) for
    /// [`create_sphere_lods`](crate::create_sphere_lods)); whether they
    /// took. They do not when [`MeshletGeometry::new`] refuses `set`, or
    /// when it has another level count than `mesh` or references vertices
    /// past its end, and then the previous meshlets stay shared. A frame
    /// whose batch draws another mesh (another vertex buffer or other
    /// levels) keeps the instance draw
    /// ([`MeshletDrawStatus::OtherMesh`]).
    // qual:api — public upload; the frame A/B (separate crate root) and the pixel gates call it.
    pub fn set_shared_meshlets(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        set: &MeshletSet,
    ) -> bool {
        let uploaded = MeshletGeometry::new(device, set).map(|geometry| (geometry, set.clone()));
        self.share_meshlets(mesh, uploaded)
    }

    /// The last completed readback of the meshlet culling: the pairs one
    /// frame kept and the meshlet draws that frame issued; [`None`] before
    /// the first since the culling was turned on, and without
    /// [`set_meshlet_stats`](Self::set_meshlet_stats).
    // qual:api — public readback; the frame A/B (separate crate root) reports it.
    pub fn meshlet_stats(&self) -> Option<MeshletStats> {
        self.meshlet_state()
            .cull
            .as_ref()
            .and_then(MeshletCull::stats)
    }

    /// What the last g-buffer pass did with the meshlet culling: drew the
    /// kept meshlets, or the instance draw — as asked, or instead
    /// ([`MeshletDrawStatus`]).
    // qual:api — public status; the frame A/B (separate crate root) checks it.
    pub fn meshlet_draw_status(&self) -> MeshletDrawStatus {
        self.meshlet_state().status
    }

    /// Test-only readback of the meshlet culling's last frame: the lists
    /// and draw records (after the second Hi-Z phase when it ran: the
    /// meshlets it listed) and the pairs the first phase deferred;
    /// [`None`] while the culling is off or before its first frame.
    // qual:api — the external consumer is the occlusion parity test (a separate crate root), invisible to the in-crate call graph.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn read_meshlet_snapshot(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<crate::meshlet_cull::MeshletSnapshot> {
        let state = self.meshlet_state();
        state.cull.as_ref()?.snapshot(device, queue)
    }

    /// Stages this frame's meshlet culling of the armed indirect batch
    /// under `view_proj` (a no-op disarming the draw when it is off).
    pub(crate) fn stage_meshlets(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: Mat4,
        mesh: &Mesh,
    ) {
        let occlusion = self.meshlet_occlusion_view(view_proj);
        let screen = self.meshlet_screen();
        let culler = read_lock(&self.culler);
        let camera = MeshletView {
            lod_scale: meshlet_lod_scale(view_proj, self.height, CLUSTER_LOD_THRESHOLD),
            ..MeshletView::of_camera_ex(view_proj, BACKFACE, self.large_world.depth.is_reverse())
        };
        let mut state = self.meshlet_state();
        (state.armed, state.occluded) = (false, false);
        let view = (camera, occlusion, screen);
        let gbuffer = (&self.gbuffer_bind_group_layout, self.sample_count);
        state.status = state.stage(
            (device, queue),
            (culler.as_ref(), gbuffer, mesh),
            view,
            self.large_world.depth.depth_compare(),
        );
    }

    /// The target of the meshlet culling's pixel test: the g-buffer's size
    /// under the view-projection the vertex stage draws with (the camera
    /// uniform's, jittered when the frame is); [`None`] with multisampled
    /// targets, where a sample off the pixel centre can still be covered.
    pub(super) fn meshlet_screen(&self) -> Option<MeshletScreen> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        (self.sample_count == 1).then_some(MeshletScreen {
            view_proj,
            size: (self.width, self.height),
        })
    }

    /// Disarms the meshlet draw (a frame without an armed indirect batch).
    pub(crate) fn disarm_meshlets(&self) {
        let mut state = self.meshlet_state();
        state.armed = false;
        state.occluded = false;
        state.status = MeshletDrawStatus::Off;
        for cull in state.entry.culls.values_mut() {
            cull.armed = false;
        }
    }

    /// Records this frame's meshlet culling of `batch` when it is the
    /// culler's compacted batch (its compaction recorded into `encoder`
    /// before) and no CPU list draws it (`listed`); the batch the g-buffer
    /// pass draws the kept meshlets of `mesh` with, or [`None`] for the
    /// instance draw. Disarms the culling either way.
    pub(crate) fn record_meshlets(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        batch: BatchDraw<'_>,
        (mesh, listed): (&Mesh, bool),
    ) -> Option<MeshletBatch> {
        self.record_meshlets_with((device, encoder), batch, (mesh, listed), None)
    }

    /// Whether this frame's meshlet culling is armed with the two Hi-Z
    /// phases (see the module docs).
    pub(crate) fn meshlets_occluded(&self) -> bool {
        let state = self.meshlet_state();
        state.armed && state.occluded
    }

    /// [`record_meshlets`](Self::record_meshlets) as the first of the two
    /// Hi-Z phases against `pyramid` (the previous frame's levels): the
    /// meshlets the pyramid hides are deferred to
    /// [`record_meshlets_late`](Self::record_meshlets_late).
    pub(crate) fn record_meshlets_early(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (batch, mesh): (BatchDraw<'_>, &Mesh),
        pyramid: &wgpu::Buffer,
    ) -> Option<MeshletBatch> {
        self.record_meshlets_with((device, encoder), batch, (mesh, false), Some(pyramid))
    }

    /// Records the second of the two Hi-Z phases against `pyramid` (rebuilt
    /// from the depth the first pass drew): the deferred meshlets it does
    /// not hide, listed in the same lists and draw records; whether it
    /// recorded.
    pub(crate) fn record_meshlets_late(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        pyramid: &wgpu::Buffer,
    ) -> bool {
        let mut state = self.meshlet_state();
        let cull = state.cull.as_mut();
        cull.is_some_and(|cull| cull.record_late((device, encoder), pyramid))
    }

    /// [`record_meshlets`](Self::record_meshlets), as the first Hi-Z phase
    /// against a `pyramid`.
    pub(super) fn record_meshlets_with(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        batch: BatchDraw<'_>,
        (mesh, listed): (&Mesh, bool),
        pyramid: Option<&wgpu::Buffer>,
    ) -> Option<MeshletBatch> {
        let mut state = self.meshlet_state();
        let armed = std::mem::take(&mut state.armed);
        let culler = meshlet_culler(batch, (armed, listed))?;
        let source = self.indirect_source_group(device, culler);
        let groups = self.culler_indices_groups(device, culler);
        let lists = (&self.gbuffer_indices_bind_group_layout, source, groups);
        let drawn = state.record((device, encoder), (culler, mesh, pyramid), lists);
        state.status = match &drawn {
            Ok(batch) if batch.stream.is_some() => MeshletDrawStatus::Streamed,
            Ok(_) => MeshletDrawStatus::Drawn,
            Err(status) => *status,
        };
        drawn.ok()
    }

    /// The meshlet draw's state.
    pub(crate) fn meshlet_state(&self) -> std::sync::MutexGuard<'_, MeshletDraw> {
        self.meshlet_draw
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
