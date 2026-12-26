//! Engagement and draw-side entry points of the frame culler: when the
//! shared batch may be listed (unit mesh, a covering mirror, vertex-stage
//! storage), the camera list of the g-buffer, and the caster lists of the
//! depth pre-pass (see [`super::lists`] for the buffers they live in).

use std::sync::{MutexGuard, PoisonError};

use glam::Mat4;

use super::lists::{ListedBatch, pack_lists};
use super::shadow::{ListedShadowPipelines, ShadowCasterLists, ShadowViewSet};
use super::{CullDisengaged, FrameCull, FrameCullStats, FrameCulling, ordered_vps};
use crate::detail_cull::DetailCulling;
use crate::lod::{LodSelection, ShadowLod};
use crate::mesh::Mesh;
use crate::renderer::{PerObjectGpu, Renderer3D, read_lock};

/// Largest object-space radius of a shared-batch mesh the unit instance
/// spheres bound; a tessellated unit sphere rounds a hair above `1`.
const UNIT_MESH_RADIUS: f32 = 1.000_1;

/// Vertex-stage storage buffers a listed draw binds: the per-object
/// records and the slot list.
const LISTED_VERTEX_STORAGE: u32 = 2;

/// Why culling cannot list `instance_count` slots of `mesh` on `device`
/// this draw (`None`: it can).
fn disengage_reason(
    cull: &FrameCull,
    device: &wgpu::Device,
    mesh: &Mesh,
    instance_count: u32,
) -> Option<CullDisengaged> {
    let storage = device.limits().max_storage_buffers_in_vertex_stage;
    [
        (
            storage < LISTED_VERTEX_STORAGE,
            CullDisengaged::NoVertexStorage,
        ),
        (!cull.covers(instance_count), CullDisengaged::Uncovered),
        (
            mesh.bounding_radius > UNIT_MESH_RADIUS,
            CullDisengaged::NonUnitMesh,
        ),
    ]
    .into_iter()
    .find_map(|(fails, reason)| fails.then_some(reason))
}

impl Renderer3D {
    /// Selects the CPU culling mode of the shared instance batch (#337).
    ///
    /// [`FrameCulling::Off`] (the default) keeps the historical frame. Any
    /// other mode lists, per view, the shared-batch slots whose bounding
    /// sphere touches that view: the g-buffer draws the camera list and the
    /// depth pre-pass one caster list per shadow layer, cascade, cube face,
    /// or atlas tile, all bit-identical to the unculled frame. Culling only
    /// engages for unit-bounded shared meshes (the procedural meshes the
    /// extraction emits) and for the direct submission; the GPU indirect
    /// path keeps its own camera culling. [`FrameCullStats::disengaged`]
    /// names the reason whenever a draw stays unculled. A device without
    /// two vertex-stage storage buffers (WebGL2, some compat adapters)
    /// cannot run the listed draws: the first draw then drops the mode to
    /// [`FrameCulling::Off`] with one stderr line.
    pub fn set_frame_culling(&self, mode: FrameCulling) {
        self.frame_cull_state().set_mode(mode);
    }

    /// Distance and screen-size culling of the camera view (#233), on top
    /// of the frustum test: an instance whose bounding sphere lies beyond
    /// [`DetailCulling::max_distance`] or projects smaller than
    /// [`DetailCulling::min_screen_size`] leaves the g-buffer draw and the
    /// forward pass of the same frame, which draws the g-buffer's camera
    /// list. The shadow views keep every caster.
    /// [`DetailCulling::OFF`] (the default) changes no pixel. The CPU list
    /// needs an active [`FrameCulling`] mode: [`FrameCulling::Off`] draws
    /// every instance. The opt-in GPU compaction
    /// ([`Self::set_indirect_draw`]) applies the same test on the GPU, and
    /// its forward pass draws the same compacted indices.
    pub fn set_detail_culling(&self, detail: DetailCulling) {
        let mut cull = self.frame_cull_state();
        cull.detail = detail;
        cull.lists.forget_camera();
    }

    /// Distance and screen-size culling of the camera view (see
    /// [`Self::set_detail_culling`]).
    pub fn detail_culling(&self) -> DetailCulling {
        self.frame_cull_state().detail
    }

    /// Mesh LOD selection of the camera view (#126): with a shared-batch
    /// mesh that carries coarser levels ([`Mesh::lods`], e.g.
    /// [`create_sphere_lods`](crate::create_sphere_lods)), the camera list
    /// is ordered by level and the g-buffer and the forward pass of the
    /// same frame draw each level's index range over its run of the list.
    /// A level holds while the instance stays inside the hysteresis band
    /// of its boundary. The GPU indirect submission makes the same choice
    /// in its culling pass and draws one indirect range per level (#126),
    /// its occlusion phases included. The caster lists of the shadow views
    /// draw each caster with a level derived from its camera level
    /// ([`Self::set_shadow_lod`], #373); the unlisted direct draws of
    /// [`FrameCulling::Off`] draw level 0. [`LodSelection::OFF`] (the
    /// default) draws every instance with level 0.
    pub fn set_lod_selection(&self, selection: LodSelection) {
        let mut cull = self.frame_cull_state();
        cull.lod.selection = selection;
        cull.lists.forget_camera();
    }

    /// Mesh LOD selection of the camera view (see
    /// [`Self::set_lod_selection`]).
    pub fn lod_selection(&self) -> LodSelection {
        self.frame_cull_state().lod.selection
    }

    /// Mesh level of the shadow views (#373): each caster draws the
    /// [`ShadowLod::level`] of the level the camera selection
    /// ([`Self::set_lod_selection`]) gives it by its distance from the
    /// camera eye, whether the camera frustum holds it or not — the camera
    /// level itself by default ([`ShadowLod::Camera`]). The shared batch's
    /// caster lists are ordered by that level and each view draws one index
    /// range per level; custom meshes with levels draw the same mapping of
    /// their color level ([`CustomGbufferDraw::shadow_level`]). The caster
    /// lists and the camera list share each slot's hysteresis state; under
    /// the GPU indirect submission the camera keeps its own on the GPU, so
    /// inside a hysteresis band the two may differ by one level for a
    /// while. Needs an active [`FrameCulling`] mode for the shared batch,
    /// like the camera split.
    ///
    /// [`CustomGbufferDraw::shadow_level`]: crate::CustomGbufferDraw::shadow_level
    // qual:api — host-facing shadow LOD switch (#373); in-tree callers are
    // the pixel gate and the frame A/B.
    pub fn set_shadow_lod(&self, shadow: ShadowLod) {
        self.frame_cull_state().lod.shadow = shadow;
    }

    /// Mesh level of the shadow views (see [`Self::set_shadow_lod`]).
    pub fn shadow_lod(&self) -> ShadowLod {
        self.frame_cull_state().lod.shadow
    }

    /// Selected CPU culling mode (see [`Self::set_frame_culling`]).
    pub fn frame_culling(&self) -> FrameCulling {
        self.frame_cull_state().mode()
    }

    /// Report of the current frame's CPU culling: slots, moved records,
    /// BVH use and sync, views, listed and dropped slots, and why the
    /// latest draw stayed unculled.
    pub fn frame_cull_stats(&self) -> FrameCullStats {
        self.frame_cull_state().stats()
    }

    /// The uploaded camera view-projection (TAA jitter included).
    fn camera_view_proj(&self) -> Mat4 {
        Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj)
    }

    /// The frame culler, recovering from a poisoned lock.
    pub(crate) fn frame_cull_state(&self) -> MutexGuard<'_, FrameCull> {
        let lock = self.frame_cull.lock();
        lock.unwrap_or_else(PoisonError::into_inner)
    }

    /// Mirrors the records of an instance upload (see
    /// [`FrameCull::sync_records`]) and keeps its queue for the list
    /// buffers; [`FrameCulling::Off`] returns right after the mode check
    /// (#337 review F-09: the mode switch already dropped the mirror).
    pub(crate) fn sync_frame_cull(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        dirty: Option<&[u32]>,
    ) {
        let mut cull = self.frame_cull_state();
        cull.reverse_z = self.large_world.depth.is_reverse();
        match cull.mode() {
            FrameCulling::Off => {}
            _ => {
                // Attached objects are posed on the GPU after this mirror:
                // pin their slots so the CPU lists keep them (no readback).
                let pinned: Vec<u32> = read_lock(&self.staged_attach_slots)
                    .values()
                    .copied()
                    .collect();
                cull.adopt_upload_pinned(queue, records, dirty, &pinned);
            }
        }
    }

    /// Rewinds the list buffer for a new frame's camera (see
    /// [`super::lists::ListBuffers`]).
    pub(crate) fn rewind_cull_lists(&self) {
        self.frame_cull_state().lists.rewind();
    }

    /// Records the published 2D-layer and cube-face view-projections.
    pub(crate) fn publish_cull_layer_vps(&self, layers: &[[[f32; 4]; 4]], faces: &[[[f32; 4]; 4]]) {
        let mut cull = self.frame_cull_state();
        cull.shadow.publish_layer_vps(layers, faces);
    }

    /// Records the published CSM cascade view-projections.
    pub(crate) fn publish_cull_cascade_vps(&self, cascades: &[[[f32; 4]; 4]]) {
        self.frame_cull_state().shadow.publish_cascade_vps(cascades);
    }

    /// The camera list of a shared batch the GPU indirect submission draws:
    /// none (it keeps its own culling), noted as
    /// [`CullDisengaged::IndirectPath`].
    pub(crate) fn indirect_camera_list(&self) -> Option<ListedBatch> {
        let mut cull = self.frame_cull_state();
        cull.engage(Some(CullDisengaged::IndirectPath), true);
        None
    }

    /// A disengage reason the host log has not printed yet (see
    /// `CullNotes::take_new_disengaged`).
    pub(crate) fn take_frame_cull_notice(&self) -> Option<CullDisengaged> {
        self.frame_cull_state().notes.take_new_disengaged()
    }

    /// Whether culling lists `instance_count` slots drawn with `mesh` on
    /// `device`, noting the reason when it does not (see
    /// [`FrameCull::engage`] for `camera`).
    fn cull_engages(
        cull: &mut FrameCull,
        device: &wgpu::Device,
        (mesh, instance_count): (&Mesh, u32),
        camera: bool,
    ) -> bool {
        let reason = disengage_reason(cull, device, mesh, instance_count);
        cull.engage(reason, camera)
    }

    /// The camera list of the g-buffer's shared batch, culled against the
    /// uploaded camera matrix (TAA jitter included); `None` draws all.
    /// [`FrameCulling::Off`] returns right after the mode check (#337
    /// review F-09).
    pub(crate) fn camera_list(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        instance_count: u32,
    ) -> Option<ListedBatch> {
        let mut cull = self.frame_cull_state();
        match cull.mode() {
            FrameCulling::Off => None,
            _ => self.list_camera(&mut cull, device, (mesh, instance_count)),
        }
    }

    /// [`Self::camera_list`] for an active mode; a culled draw notes its
    /// view-projection as the audit's camera volume.
    fn list_camera(
        &self,
        cull: &mut FrameCull,
        device: &wgpu::Device,
        (mesh, instance_count): (&Mesh, u32),
    ) -> Option<ListedBatch> {
        let view_proj = self.camera_view_proj();
        let layout = &self.gbuffer_indices_bind_group_layout;
        let views = [Some(view_proj)];
        cull.lod.mesh_levels = mesh.lods.len();
        let list = Self::cull_engages(cull, device, (mesh, instance_count), true)
            .then(|| pack_lists(cull, device, layout, (&views, instance_count, true)))
            .flatten()
            .and_then(|mut lists| lists.pop());
        list.inspect(|listed| {
            cull.note_camera(view_proj);
            cull.lists.keep_camera(view_proj, instance_count, listed);
        })
    }

    /// The camera list the g-buffer drew this frame's `instance_count`
    /// shared slots with, for the forward pass (#233): `Some` only while
    /// the camera matrix, the instance count, the mode, and the thresholds
    /// are the ones it was listed for and no upload rewound the lists, so
    /// both passes drop the same instances.
    pub(crate) fn kept_camera_list(&self, instance_count: u32) -> Option<ListedBatch> {
        let view_proj = self.camera_view_proj();
        self.frame_cull_state()
            .lists
            .camera(&view_proj, instance_count)
    }

    /// Caster lists for one depth pre-pass over `views`; `None` draws
    /// every caster into every view. [`FrameCulling::Off`] returns right
    /// after the mode check (#337 review F-09).
    pub(crate) fn shadow_caster_lists(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        instance_count: u32,
        views: ShadowViewSet,
    ) -> Option<ShadowCasterLists> {
        let mut cull = self.frame_cull_state();
        match cull.mode() {
            FrameCulling::Off => None,
            _ => self.list_casters(&mut cull, device, (mesh, instance_count), views),
        }
    }

    /// [`Self::shadow_caster_lists`] for an active mode.
    fn list_casters(
        &self,
        cull: &mut FrameCull,
        device: &wgpu::Device,
        (mesh, instance_count): (&Mesh, u32),
        views: ShadowViewSet,
    ) -> Option<ShadowCasterLists> {
        let atlas = self.atlas_cull_vps(views.atlas);
        let camera = self.camera_view_proj();
        cull.lod.prepare_shadows(&camera, mesh.lods.len());
        Self::cull_engages(cull, device, (mesh, instance_count), false)
            .then(|| self.build_caster_lists(cull, device, views, &atlas, instance_count))
            .flatten()
    }

    /// Atlas draw view-projections (none while the atlas is off); tiles
    /// whose stored depth stays valid this frame are `None`.
    fn atlas_cull_vps(&self, atlas: bool) -> Vec<Option<Mat4>> {
        let draws = read_lock(&self.atlas_draws);
        let count = usize::from(atlas) * draws.len().min(self.atlas_vp_buffers.len());
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        let first = !self.atlas_initialized.load(relaxed);
        draws[..count]
            .iter()
            .map(|draw| (first || draw.redraw).then(|| Mat4::from_cols_array_2d(&draw.vp)))
            .collect()
    }

    /// Lists and binds every view of `views`, split per view kind; `None`
    /// without a queue.
    fn build_caster_lists(
        &self,
        cull: &mut FrameCull,
        device: &wgpu::Device,
        views: ShadowViewSet,
        atlas: &[Option<Mat4>],
        limit: u32,
    ) -> Option<ShadowCasterLists> {
        let (vps, [layers_end, cascades_end, faces_end]) =
            ordered_vps(&cull.shadow.vps, views, atlas);
        let layout = &self.gbuffer_indices_bind_group_layout;
        let mut layers = pack_lists(cull, device, layout, (&vps, limit, false))?;
        let pipelines = cull
            .shadow
            .pipelines
            .get_or_insert_with(|| self.listed_shadow_pipelines(device))
            .clone();
        let atlas = layers.split_off(faces_end);
        let cube_faces = layers.split_off(cascades_end);
        let cascades = layers.split_off(layers_end);
        Some(ShadowCasterLists {
            layers,
            cascades,
            cube_faces,
            atlas,
            pipelines,
        })
    }

    /// Builds both listed shadow pipelines.
    fn listed_shadow_pipelines(&self, device: &wgpu::Device) -> ListedShadowPipelines {
        let gbuffer = &self.gbuffer_bind_group_layout;
        let indices = &self.gbuffer_indices_bind_group_layout;
        ListedShadowPipelines {
            plain: Self::create_listed_shadow_pipeline(device, gbuffer, indices, false),
            mirrored: Self::create_listed_shadow_pipeline(device, gbuffer, indices, true),
        }
    }
}
