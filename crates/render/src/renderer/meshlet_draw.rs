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

pub(super) use glam::Mat4;
use ornis_assets::meshlets::MeshletSet;

use super::triangle_cull::{CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE};
#[allow(unused_imports)] // Renderer3D for the module doc links
use super::{BatchDraw, Renderer3D};
use crate::gpu_culling::Culler;
use crate::mesh::{LodLevel, Mesh};
use crate::meshlet_cull::{
    DagWalkMode, MeshletCull, MeshletDraws, MeshletGeometry, MeshletOcclusionView, MeshletScreen,
    MeshletView, culls_under,
};

mod control;
mod draw;
mod entry;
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
    /// The paged pool the geometry's indices stream through, when the
    /// meshlets were shared paged (`set_shared_paged_cluster_dag`).
    pool: Option<share::ClusterPool>,
}

impl SharedMeshlets {
    /// Whether the batch's `mesh` is the one the meshlets came from.
    fn of(&self, mesh: &Mesh) -> bool {
        self.vertices == mesh.vertex_buffer && self.lods == mesh.lods
    }
}

/// The opt-in switches, the shared meshes' meshlets and their culling.
#[derive(Default)]
pub(crate) struct MeshletDraw {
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
    /// The shared meshes' meshlets (the multi-mesh batch): several
    /// meshes may be shared at once, matched per mesh by
    /// [`SharedMeshlets::of`]; a re-share replaces the mesh's entry,
    /// a drop removes it. At most one paged entry is expected (the
    /// pool APIs address the first paged entry).
    shared: Vec<SharedMeshlets>,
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
    /// The shared custom entries' per-entry meshlet culling (see the
    /// `entry` module).
    pub(super) entry: entry::EntryState,
}

/// What the g-buffer pass draws one frame's kept meshlets with.
pub(crate) struct MeshletBatch {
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

/// The index of the shared entry for `mesh`, if any.
fn shared_index(shared: &[SharedMeshlets], mesh: &Mesh) -> Option<usize> {
    shared.iter().position(|shared| shared.of(mesh))
}

/// The index of the paged shared entry, if exactly one is shared:
/// the pool APIs address it by position, so a second paged share
/// fails them closed (`None`) instead of addressing the wrong pool.
fn paged_index(shared: &[SharedMeshlets]) -> Option<usize> {
    let mut paged = shared.iter().position(|shared| shared.pool.is_some());
    if paged.is_some() && shared.iter().filter(|shared| shared.pool.is_some()).count() > 1 {
        paged = None;
    }
    paged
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
        (culler, gbuffer, mesh): (Option<&Culler>, GbufferFormat<'_>, &Mesh),
        (camera, occlusion, screen): MeshletViews,
        depth_compare: wgpu::CompareFunction,
    ) -> MeshletDrawStatus {
        // Off or cullerless first: a disabled culling allocates
        // nothing (turning it off freed the buffers) and reports
        // `Off` whatever the registry holds.
        let (Some(culler), true) = (culler, self.enabled) else {
            return MeshletDrawStatus::Off;
        };
        let Some(at) = shared_index(&self.shared, mesh) else {
            // No entry for the drawn mesh: other meshes' shares keep
            // the instance draw (`OtherMesh`, as before the registry);
            // arming lets the record re-derive that status.
            if self.shared.is_empty() {
                return MeshletDrawStatus::Off;
            }
            self.cull.get_or_insert_with(|| MeshletCull::new(device));
            self.armed = true;
            return MeshletDrawStatus::OtherMesh;
        };
        let stream = self.stage_stream(device, gbuffer, depth_compare, at);
        let geometry = &self.shared[at].geometry;
        let cull = self.cull.get_or_insert_with(|| MeshletCull::new(device));
        cull.set_stats(self.stats);
        cull.set_triangle_stream(stream);
        cull.set_level_limit(MESHLET_LEVELS);
        cull.set_dag_walk(self.dag_walk);
        if !culls_under(geometry, &camera) {
            return MeshletDrawStatus::NoLodScale;
        }
        let screen = screen.filter(|_| !self.keep_sub_pixel);
        let view = screen.map_or(camera, |screen| camera.with_screen(screen));
        self.armed = cull.stage((device, queue), culler, geometry, &view);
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
        let Some(cull) = self.cull.as_mut() else {
            return Err(MeshletDrawStatus::Off);
        };
        let Some(at) = shared_index(&self.shared, mesh) else {
            let status = match self.shared.is_empty() {
                true => MeshletDrawStatus::Off,
                false => MeshletDrawStatus::OtherMesh,
            };
            return Err(status);
        };
        let shared = &self.shared[at];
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
