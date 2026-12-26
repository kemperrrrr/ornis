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
//! one the culler's levels draw with — issuing an indexed indirect draw
//! per meshlet over its triangles, with its instance list as the visible
//! list, instead of one per LOD level over whole instances: all of them in
//! one `multi_draw_indexed_indirect` over every list on a device with
//! [`MESHLET_DRAW_FEATURES`](crate::meshlet_cull::MESHLET_DRAW_FEATURES),
//! else one `draw_indexed_indirect` per meshlet over its own list.
//!
//! Only the finest LOD level goes through the meshlets (`MESHLET_LEVELS`):
//! the coarser ones (a few wide meshlets each, where the per-meshlet draws
//! cost more than the cone test saves) keep their instance draw, one
//! `draw_indexed_indirect` per level over the compacted instances, in the
//! same pass right after the meshlets.
//!
//! On single-sample targets the culling also drops the meshlets that
//! cover no pixel centre of the g-buffer (the kernel's pixel test, under
//! the camera uniform's view-projection, the one the vertex stage draws
//! with): they would produce no fragment, so the image is unchanged.
//!
//! Only the camera's g-buffer pass draws meshlets: the forward pass and
//! the shadow views keep their instance draws (whole visible instances, a
//! superset of the kept meshlets, so the pixels are the same).
//!
//! With the Hi-Z occlusion culling on as well
//! ([`set_occlusion_culling`](Renderer3D::set_occlusion_culling)) the
//! meshlets take its two phases over for the culled levels (see the
//! `occlusion` module): the culling also tests each meshlet's sphere
//! against the previous frame's pyramid and defers the ones it hides, the
//! first g-buffer pass draws the kept meshlets, the pyramid is rebuilt from
//! that depth, a second culling lists the deferred meshlets the new
//! pyramid does not hide, and a second pass (loading every target) draws
//! them through the same draw records. The coarse levels draw the instance
//! test's early and late lists in the same two passes, and the forward
//! pass draws those lists as without meshlets. The stats then count the
//! first pass's meshlets only. Each meshlet's list
//! has room for a whole culler region, so no kept pair is ever dropped; a
//! culler too large for those lists to fit one storage binding keeps the
//! instance draw (see the `meshlet_cull` lists' docs).
//! [`meshlet_draw_status`](Renderer3D::meshlet_draw_status) tells what the
//! last g-buffer pass did, a fallback included.
//!
//! With the triangle stream on as well
//! ([`set_meshlet_triangle_stream`](Renderer3D::set_meshlet_triangle_stream),
//! see the `stream` module) the kept meshlets are culled triangle by
//! triangle and drawn as one stream instead, on the frames without the two
//! Hi-Z phases (about 6 % off the `dense` scene's g-buffer on Apple M1,
//! see the `stream` module).
//!
//! With a cluster DAG uploaded instead
//! ([`set_shared_cluster_dag`](Renderer3D::set_shared_cluster_dag), #385)
//! the meshlets are the DAG's clusters, all in the first level, and the
//! culling also runs the DAG's LOD test per pair: each listed instance
//! draws only the clusters of its LOD cut for the camera — whose
//! simplification error stays under
//! [`CLUSTER_LOD_THRESHOLD`](crate::meshlet_cull::CLUSTER_LOD_THRESHOLD)
//! pixels on the g-buffer and whose parent's does not — through the same
//! lists, draws and triangle stream.
//!
//! It pays off where whole visible instances still draw many back-facing
//! triangles: the frame A/B's `dense` scene (40 000 spheres of ~140
//! meshlets at level 0) draws its g-buffer about 20 % faster on Apple M1.
//! Over low-poly batches (a few wide meshlets per mesh) it costs instead
//! (one draw per meshlet, empty or not), so the culling stays opt-in.

use glam::Mat4;
use ornis_assets::meshlets::MeshletSet;

use super::triangle_cull::{CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE};
use super::{BatchDraw, Renderer3D, read_lock};
use crate::gpu_culling::Culler;
use crate::mesh::{LodLevel, Mesh};
use crate::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, DagWalkMode, MeshletCull, MeshletDraws, MeshletGeometry,
    MeshletOcclusionView, MeshletScreen, MeshletStats, MeshletView, culls_under, meshlet_lod_scale,
};

mod draw;
mod share;
mod stream;

use stream::{StreamBatch, StreamPipelines};

/// Whether every colour pipeline drawing the meshlets (the classic
/// g-buffer pipelines) culls counter-clockwise back faces, so the cone test
/// may drop meshlets facing away.
const BACKFACE: bool = matches!(CUSTOM_CULL_MODE, Some(wgpu::Face::Back))
    && matches!(CUSTOM_FRONT_FACE, wgpu::FrontFace::Ccw);

/// LOD levels drawn through the meshlets, the finest first; the coarser
/// ones keep the instance draw (see the module docs).
const MESHLET_LEVELS: u32 = 1;

/// What the last g-buffer pass did with the meshlet culling (#235, see
/// [`Renderer3D::meshlet_draw_status`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MeshletDrawStatus {
    /// The instance draw, as asked: the culling off, no meshlets uploaded,
    /// no armed indirect batch, or the frame taken by another path (a CPU
    /// list).
    #[default]
    Off,
    /// The kept meshlets were drawn.
    Drawn,
    /// The kept meshlets were drawn, their triangles through the triangle
    /// stream ([`Renderer3D::set_meshlet_triangle_stream`]).
    Streamed,
    /// The instance draw instead: the lists (a culler region's room per
    /// meshlet) pass one storage binding of the device.
    ListsTooLarge,
    /// The instance draw instead: the batch drew another mesh than the one
    /// the meshlets were uploaded for.
    OtherMesh,
    /// The instance draw instead (the mesh's own LOD levels): the
    /// meshlets are a cluster DAG's and the camera gives no LOD scale (an
    /// orthographic projection, a zero-sized target), so their cut is not
    /// guessed.
    NoLodScale,
}

/// The shared batch mesh's meshlets and what identifies that mesh.
struct SharedMeshlets {
    /// The meshlets on the GPU.
    geometry: MeshletGeometry,
    /// The mesh's vertex buffer, which the meshlet indices number.
    vertices: wgpu::Buffer,
    /// The mesh's detail levels, which the meshlet levels follow.
    lods: Vec<LodLevel>,
    /// The meshlets, for the triangle stream's topology.
    set: MeshletSet,
    /// The triangle stream's vertex uniform once the topology was uploaded
    /// with it (`Some(None)`: the meshlets do not fit the stream).
    stream_uniform: Option<Option<wgpu::Buffer>>,
}

impl SharedMeshlets {
    /// Whether the batch's `mesh` is the one the meshlets came from.
    fn of(&self, mesh: &Mesh) -> bool {
        self.vertices == mesh.vertex_buffer && self.lods == mesh.lods
    }
}

/// The opt-in switches, the batch mesh's meshlets and their culling.
#[derive(Default)]
pub(super) struct MeshletDraw {
    /// Whether frames cull and draw meshlets.
    enabled: bool,
    /// Whether the culling reads its kept pairs back
    /// ([`Renderer3D::set_meshlet_stats`]).
    stats: bool,
    /// Whether the culling keeps the meshlets that cover no pixel centre
    /// ([`Renderer3D::set_meshlet_pixel_culling`] off).
    keep_sub_pixel: bool,
    /// How a cluster DAG's culling chooses between walking its hierarchy
    /// and testing every pair ([`Renderer3D::set_meshlet_dag_walk`]).
    dag_walk: DagWalkMode,
    /// The shared batch mesh's meshlets.
    shared: Option<SharedMeshlets>,
    /// The culling, created by the first staged frame, dropped (its lists
    /// freed) when the culling is turned off.
    cull: Option<MeshletCull>,
    /// Whether this frame's culling was staged and not yet recorded.
    armed: bool,
    /// Whether this frame's culling staged the two Hi-Z phases.
    occluded: bool,
    /// What the last g-buffer pass did.
    status: MeshletDrawStatus,
    /// Meshlets the triangle stream holds; `0` keeps it off.
    stream_room: u32,
    /// The triangle stream's pipelines, built by its first frame.
    stream_pipelines: Option<StreamPipelines>,
}

/// What the g-buffer pass draws one frame's kept meshlets with.
pub(super) struct MeshletBatch {
    /// The g-buffer's group 0 over the culler's records.
    source: wgpu::BindGroup,
    /// The lists' groups, the indices and the draw records.
    draws: MeshletDraws,
    /// The levels past the culled ones, drawn whole.
    coarse: CoarseLevels,
    /// The kept meshlets' triangle stream, when the culling recorded one.
    stream: Option<StreamBatch>,
}

impl MeshletBatch {
    /// The first level past the culled ones (drawn whole, or through the
    /// instance Hi-Z lists).
    pub(super) fn coarse_from(&self) -> usize {
        self.coarse.levels.start as usize
    }
}

/// The LOD levels of a meshlet frame that keep the instance draw.
struct CoarseLevels {
    /// The culler's per-level args.
    args: wgpu::Buffer,
    /// The levels: those the culler draws past the culled ones.
    levels: std::ops::Range<u32>,
    /// The culler's indices group of every region, from level 0.
    groups: Vec<wgpu::BindGroup>,
}

/// The groups a meshlet frame draws with: the lists' layout (group 1 of
/// the indirect g-buffer pipelines), the g-buffer's group 0 over the
/// culler's records, and the culler's indices group of every region.
type MeshletGroups<'a> = (
    &'a wgpu::BindGroupLayout,
    wgpu::BindGroup,
    Vec<wgpu::BindGroup>,
);

/// What a meshlet frame is culled under: the camera's view (its LOD scale
/// set for the g-buffer), the Hi-Z pyramid of the two phases, and the
/// pixel test's target.
type MeshletViews = (
    MeshletView,
    Option<MeshletOcclusionView>,
    Option<MeshletScreen>,
);

/// The g-buffer's group-0 layout and sample count, which the triangle
/// stream's pipelines are built for.
type GbufferFormat<'a> = (&'a wgpu::BindGroupLayout, u32);

/// Whether `geometry` can draw `mesh`: as many levels (at least one), and
/// every vertex the meshlets reference inside the mesh.
fn fits_mesh(geometry: &MeshletGeometry, mesh: &Mesh) -> bool {
    let levels = mesh.lods.len().max(1);
    geometry.vertex_span <= mesh.vertex_count && geometry.levels.len() == levels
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
    /// Stages the culling under the `camera` view when it is on, has meshlets and
    /// `culler` exists, arming it, with the two Hi-Z phases against the
    /// pyramid `occlusion` describes when there is one; the status until
    /// the record.
    fn stage(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        (culler, gbuffer): (Option<&Culler>, GbufferFormat<'_>),
        (camera, occlusion, screen): MeshletViews,
    ) -> MeshletDrawStatus {
        let stream = match self.enabled {
            true => self.stage_stream(device, gbuffer),
            false => None,
        };
        let (Some(shared), Some(culler), true) = (self.shared.as_ref(), culler, self.enabled)
        else {
            return MeshletDrawStatus::Off;
        };
        let cull = self.cull.get_or_insert_with(|| MeshletCull::new(device));
        cull.set_stats(self.stats);
        cull.set_triangle_stream(stream);
        cull.set_level_limit(MESHLET_LEVELS);
        cull.set_dag_walk(self.dag_walk);
        if !culls_under(&shared.geometry, &camera) {
            return MeshletDrawStatus::NoLodScale;
        }
        let screen = screen.filter(|_| !self.keep_sub_pixel);
        let view = screen.map_or(camera, |screen| camera.with_screen(screen));
        self.armed = cull.stage((device, queue), culler, &shared.geometry, &view);
        self.occluded = self.armed
            && occlusion.is_some_and(|occlusion| cull.stage_occlusion((device, queue), &occlusion));
        match self.armed {
            true => MeshletDrawStatus::Off,
            false => MeshletDrawStatus::ListsTooLarge,
        }
    }

    /// Records the staged culling after `culler`'s compaction when `mesh`
    /// is the meshlets' mesh; the batch to draw them with (`source`, the
    /// g-buffer's group 0 over the culler's records, the lists' groups
    /// under `lists`, the indirect pipelines' group-1 layout, and the
    /// levels past the culled ones over the culler's indices `groups`), or
    /// the status of the instance draw. With a `pyramid` (the previous
    /// frame's levels) it records the first of the two Hi-Z phases.
    fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (culler, mesh, pyramid): (&Culler, &Mesh, Option<&wgpu::Buffer>),
        (lists, source, groups): MeshletGroups<'_>,
    ) -> Result<MeshletBatch, MeshletDrawStatus> {
        let (Some(shared), Some(cull)) = (self.shared.as_ref(), self.cull.as_mut()) else {
            return Err(MeshletDrawStatus::Off);
        };
        if !shared.of(mesh) {
            return Err(MeshletDrawStatus::OtherMesh);
        }
        let geometry = &shared.geometry;
        let pair = (culler, geometry);
        // The stream records only when staged (on, its inputs uploaded);
        // otherwise the plain culling records the frame.
        let recorded = match pyramid {
            Some(pyramid) => cull.record_early((device, encoder), pair, pyramid),
            None => {
                cull.record_stream((device, &mut *encoder), pair, &shared.vertices)
                    || cull.record((device, encoder), culler, geometry)
            }
        };
        if !recorded {
            return Err(MeshletDrawStatus::Off);
        }
        let stream = cull.stream_draw().and_then(|draw| {
            Self::stream_batch(self.stream_pipelines.as_mut(), shared, (device, draw))
        });
        let draws = cull.draws(device, lists, geometry);
        let coarse = CoarseLevels {
            args: culler.args_buffer.clone(),
            levels: cull.culled_levels()..culler.drawn_levels(),
            groups,
        };
        Ok(MeshletBatch {
            source,
            draws,
            coarse,
            stream,
        })
    }
}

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
        }
    }

    /// Whether the meshlet culling is on (the armed state, whatever
    /// the last frame drew): the present systems rebind a rebuilt
    /// shared mesh only while it holds.
    pub(crate) fn meshlet_culling_enabled(&self) -> bool {
        self.meshlet_state().enabled
    }

    /// Whether the meshlets shared for the batch are `mesh`'s
    /// ([`SharedMeshlets::of`]): a rebuilt shared mesh (new vertex
    /// buffer or levels) makes this false until the meshlets are
    /// shared for it again, and its frames keep the instance draw
    /// ([`MeshletDrawStatus::OtherMesh`]) meanwhile.
    pub(crate) fn shared_meshlets_match(&self, mesh: &Mesh) -> bool {
        self.meshlet_state()
            .shared
            .as_ref()
            .is_some_and(|shared| shared.of(mesh))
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

    /// Uploads `set`, the meshlets of `mesh`, the shared batch's mesh (every
    /// level, the levels' base vertices included — e.g.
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
    pub(super) fn stage_meshlets(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: Mat4,
    ) {
        let occlusion = self.meshlet_occlusion_view(view_proj);
        let screen = self.meshlet_screen();
        let culler = read_lock(&self.culler);
        let camera = MeshletView {
            lod_scale: meshlet_lod_scale(view_proj, self.height, CLUSTER_LOD_THRESHOLD),
            ..MeshletView::of_camera(view_proj, BACKFACE)
        };
        let mut state = self.meshlet_state();
        (state.armed, state.occluded) = (false, false);
        let view = (camera, occlusion, screen);
        let gbuffer = (&self.gbuffer_bind_group_layout, self.sample_count);
        state.status = state.stage((device, queue), (culler.as_ref(), gbuffer), view);
    }

    /// The target of the meshlet culling's pixel test: the g-buffer's size
    /// under the view-projection the vertex stage draws with (the camera
    /// uniform's, jittered when the frame is); [`None`] with multisampled
    /// targets, where a sample off the pixel centre can still be covered.
    fn meshlet_screen(&self) -> Option<MeshletScreen> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        (self.sample_count == 1).then_some(MeshletScreen {
            view_proj,
            size: (self.width, self.height),
        })
    }

    /// Disarms the meshlet draw (a frame without an armed indirect batch).
    pub(super) fn disarm_meshlets(&self) {
        let mut state = self.meshlet_state();
        state.armed = false;
        state.occluded = false;
        state.status = MeshletDrawStatus::Off;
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
        self.record_meshlets_with((device, encoder), batch, (mesh, listed), None)
    }

    /// Whether this frame's meshlet culling is armed with the two Hi-Z
    /// phases (see the module docs).
    pub(super) fn meshlets_occluded(&self) -> bool {
        let state = self.meshlet_state();
        state.armed && state.occluded
    }

    /// [`record_meshlets`](Self::record_meshlets) as the first of the two
    /// Hi-Z phases against `pyramid` (the previous frame's levels): the
    /// meshlets the pyramid hides are deferred to
    /// [`record_meshlets_late`](Self::record_meshlets_late).
    pub(super) fn record_meshlets_early(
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
    pub(super) fn record_meshlets_late(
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
    fn record_meshlets_with(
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
    fn meshlet_state(&self) -> std::sync::MutexGuard<'_, MeshletDraw> {
        self.meshlet_draw
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
