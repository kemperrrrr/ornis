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
//! draws the kept meshlets with one `draw_indexed_indirect` through the
//! meshlet vertex entry, which pulls each slot's vertices from the mesh's
//! vertex buffer bound as storage — instead of one indirect draw per LOD
//! level over whole instances. The meshlets of every level the culler drew
//! share that one draw.
//!
//! Only the camera's g-buffer pass draws meshlets: the forward pass and
//! the shadow views keep their instance draws (whole visible instances, a
//! superset of the kept meshlets, so the pixels are the same), and the
//! two-phase Hi-Z path takes precedence when it is on. A frame that keeps
//! more pairs than the output holds drops the extra meshlets; the output
//! grows to fit from the readback of a following frame
//! ([`meshlet_stats`](Renderer3D::meshlet_stats)).

use glam::Mat4;
use ornis_assets::meshlets::MeshletSet;

use super::gbuffer::{GbufferStages, gbuffer_render_pipeline, gbuffer_shader_module};
use super::triangle_cull::{CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE};
use super::{BatchDraw, Renderer3D, read_lock};
use crate::gpu_culling::Culler;
use crate::mesh::Mesh;
use crate::meshlet_cull::{MeshletCull, MeshletGeometry, MeshletStats, MeshletView};
use crate::shaders;

/// Output slots of a new culling (about 3 MB); it grows to what the frames
/// keep.
const INITIAL_SLOTS: u32 = 4096;

/// Whether every colour pipeline drawing the meshlets (the classic
/// g-buffer pipelines) culls counter-clockwise back faces, so the cone test
/// may drop meshlets facing away.
const BACKFACE: bool = matches!(CUSTOM_CULL_MODE, Some(wgpu::Face::Back))
    && matches!(CUSTOM_FRONT_FACE, wgpu::FrontFace::Ccw);

/// The opt-in switch, the batch mesh's meshlets, the culling and the
/// pipelines of the meshlet draw.
#[derive(Default)]
pub(super) struct MeshletDraw {
    /// Whether frames cull and draw meshlets.
    enabled: bool,
    /// The shared batch mesh's meshlets.
    geometry: Option<MeshletGeometry>,
    /// The culling, created by the first staged frame.
    cull: Option<MeshletCull>,
    /// The meshlet pipelines, created by the first draw.
    pipelines: Option<MeshletPipelines>,
    /// Whether this frame's culling was staged and not yet recorded.
    armed: bool,
}

/// The meshlet vertex entry's group-1 layout and its two g-buffer
/// pipelines.
struct MeshletPipelines {
    /// Group 1: the slot records, the meshlet words, the vertices.
    layout: wgpu::BindGroupLayout,
    /// Without the temporal targets.
    plain: wgpu::RenderPipeline,
    /// With the motion and previous-depth targets.
    motion: wgpu::RenderPipeline,
}

/// What the g-buffer pass draws one frame's kept meshlets with.
pub(super) struct MeshletBatch {
    /// The pipeline without the temporal targets.
    plain: wgpu::RenderPipeline,
    /// The pipeline with them.
    motion: wgpu::RenderPipeline,
    /// The g-buffer's group 0 over the culler's records.
    source: wgpu::BindGroup,
    /// The vertex stage's group 1.
    group: wgpu::BindGroup,
}

impl MeshletPipelines {
    /// The pipelines over the g-buffer's group-0 layout `group0`, for
    /// targets of `sample_count` samples.
    fn new(device: &wgpu::Device, group0: &wgpu::BindGroupLayout, sample_count: u32) -> Self {
        let entries: Vec<wgpu::BindGroupLayoutEntry> =
            shaders::gbuffer_generated::GBUFFER_MESHLET_RESOURCES
                .iter()
                .map(|resource| shaders::bgl_entry(resource, sample_count > 1))
                .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gbuffer meshlet layout"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gbuffer meshlet pipeline layout"),
            bind_group_layouts: &[Some(group0), Some(&layout)],
            immediate_size: 0,
        });
        let module = gbuffer_shader_module(device, "gbuffer meshlet", shaders::gbuffer_vertex());
        let stages = GbufferStages {
            vertex: &module,
            fragment: &module,
            sample_count,
        };
        // The vertex entry pulls its vertices: no vertex buffer.
        let entry = (shaders::gbuffer_generated::VS_MESHLET_ENTRY, &[][..]);
        let pipeline = |label: &'static str, motion: bool| {
            gbuffer_render_pipeline(device, &stages, (label, &pipeline_layout), entry, motion)
        };
        Self {
            plain: pipeline("gbuffer meshlet pipeline", false),
            motion: pipeline("gbuffer motion meshlet pipeline", true),
            layout,
        }
    }
}

/// Whether `mesh` can be drawn through `geometry`'s meshlets: its vertex
/// buffer binds as storage and holds every vertex they reference.
fn drawable(geometry: &MeshletGeometry, mesh: &Mesh) -> bool {
    mesh.vertex_buffer
        .usage()
        .contains(wgpu::BufferUsages::STORAGE)
        && geometry.vertex_span <= mesh.vertex_count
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
        let cull = self
            .cull
            .get_or_insert_with(|| MeshletCull::new(device, INITIAL_SLOTS));
        let view = MeshletView::of_camera(view_proj, BACKFACE);
        cull.stage((device, queue), culler, geometry, &view);
        true
    }

    /// Records the staged culling after `culler`'s compaction when `mesh`
    /// can be drawn through the meshlets; the batch to draw them with
    /// (`source`, the g-buffer's group 0 over the culler's records).
    fn record(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (culler, mesh): (&Culler, &Mesh),
        (group0, sample_count, source): (&wgpu::BindGroupLayout, u32, wgpu::BindGroup),
    ) -> Option<MeshletBatch> {
        let geometry = self
            .geometry
            .as_ref()
            .filter(|geometry| drawable(geometry, mesh))?;
        let cull = self.cull.as_mut()?;
        cull.record((device, encoder), culler, geometry);
        let pipelines = self
            .pipelines
            .get_or_insert_with(|| MeshletPipelines::new(device, group0, sample_count));
        let group = cull.vertex_group(device, &pipelines.layout, (geometry, &mesh.vertex_buffer));
        Some(MeshletBatch {
            plain: pipelines.plain.clone(),
            motion: pipelines.motion.clone(),
            source,
            group,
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
    /// draw needs the mesh's vertex buffer to bind as storage and to hold
    /// every vertex the meshlets reference; a frame drawing another mesh
    /// keeps the instance draw.
    // qual:api — public upload; the frame A/B (separate crate root) and the pixel gates call it.
    pub fn set_shared_meshlets(&self, device: &wgpu::Device, set: &MeshletSet) -> bool {
        let geometry = MeshletGeometry::new(device, set);
        let uploaded = geometry.is_some();
        self.meshlet_state().geometry = geometry;
        uploaded
    }

    /// The last completed readback of the meshlet culling: the pairs one
    /// frame kept and the output slots it had; [`None`] before the first.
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
        let layout = (&self.gbuffer_bind_group_layout, self.sample_count, source);
        state.record((device, encoder), (culler, mesh), layout)
    }

    /// Draws the kept meshlets of `batch` (see
    /// [`record_meshlets`](Self::record_meshlets)).
    pub(super) fn draw_meshlet_batch(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        batch: &MeshletBatch,
        motion: bool,
    ) {
        rpass.set_pipeline(match motion {
            true => &batch.motion,
            false => &batch.plain,
        });
        rpass.set_bind_group(0, &batch.source, &[]);
        rpass.set_bind_group(1, &batch.group, &[]);
        if let Some(cull) = self.meshlet_state().cull.as_ref() {
            cull.draw(rpass);
        }
    }

    /// The meshlet draw's state.
    fn meshlet_state(&self) -> std::sync::MutexGuard<'_, MeshletDraw> {
        self.meshlet_draw
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
