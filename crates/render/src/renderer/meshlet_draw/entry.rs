//! Per-entry meshlet culling of shared custom entries (#385): a
//! GPU-skinned custom entry whose mesh is shared with a cluster
//! DAG (never a paged share or plain single-level meshlets), the
//! DAG registered and posed for this frame, draws its kept
//! meshlets through the skinned indirect g-buffer pipelines
//! instead of whole levels.
//!
//! The entry is one instance, so its template is one instance: a
//! capacity-1 culler compacts the entry's instance (its record
//! built from the same `InstanceData` the per-object buffer holds,
//! identical outside camera-relative large-world rendering, which
//! keeps the whole draw), a per-entry `MeshletCull` forced to
//! per-meshlet draws culls the meshlets under it, and the draws
//! issue with `instance_index` 0 over a bind group whose
//! `per_objects` binding is the entry's one-record copy of its
//! slot (a `slot * 208` byte slice of the shared buffer would not
//! meet the storage offset alignment). The
//! culling stages with the shared batch's prepare (the same view)
//! and records with the g-buffer pass's plain path; every miss —
//! no registration, no share, a share the staging refresh did not
//! pose for this frame (plain shares and bind-only DAG shares
//! cull by template bounds, which do not bound a deformed entry),
//! a refused stage — falls back to the whole-level draw.
//!
//! Opt-in and off by default: measured on the frame A/B scene, the
//! entry path wins on lavapipe (gbuffer 191.7 ms vs whole
//! 312.1 ms) but loses badly on Apple Metal (macos-latest runner:
//! gbuffer 272.9 ms vs whole 11.0 ms at equal triangles), where
//! its per-meshlet draws and per-entry bind groups cost far more
//! than the whole draw's multi-draw.

use std::collections::HashMap;

use glam::Mat4;
use ornis_core::Entity;

use super::{BACKFACE, MeshletDraw, SharedMeshlets, shared_index};
use crate::extraction::CustomMeshEntry;
use crate::gpu_culling::Culler;
use crate::mesh::Mesh;
use crate::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, MeshletCull, MeshletDraws, MeshletScreen, MeshletView, culls_under,
    meshlet_lod_scale,
};
use crate::renderer::meshes::RefreshedPose;
use crate::renderer::{
    CustomGbufferDraw, InstanceData, PerObjectGpu, Renderer3D, StagedCustomMesh, read_lock,
};
use crate::skinning::SkinnedDraw;

mod draw;

/// Bytes of one `per_objects` record, the copy buffer's size.
const PER_OBJECT_BYTES: u64 = std::mem::size_of::<PerObjectGpu>() as u64;

/// Whether `shared`'s geometry an entry draw may cull with: a
/// DAG's (every cluster in its first level, the rest empty),
/// resident (never a paged pool, whose clusters load on the host's
/// demand). Plain single-level shares are not eligible: their
/// template bounds and cones would cull the skinned entry by its
/// bind pose, while a DAG's records are refreshed from the entry's
/// current palette at staging (the posed-current filter in
/// `stage_entry_culls`) — the same precondition the shared posed
/// path culls under.
fn entry_eligible(shared: &SharedMeshlets) -> bool {
    shared.pool.is_none() && shared.geometry.tree.is_some()
}

/// One staged custom entry whose meshlet cull may stage this frame:
/// its instance and the mesh identity the sharing matches by.
pub(crate) struct EntryCandidate {
    /// The entry's entity (its culler's key).
    entity: Entity,
    /// The entry's instance, compacted into the template culler.
    instance: InstanceData,
    /// The staged mesh's vertex buffer (the sharing's identity).
    vertices: wgpu::Buffer,
    /// The staged mesh's detail levels (the sharing's identity).
    lods: Vec<crate::mesh::LodLevel>,
    /// The staged mesh's index count, for the template's args.
    num_indices: u32,
    /// The pose inputs this staging would refresh the shared
    /// records from, when the entry has them: the culls stage only
    /// while the shared records stand refreshed from exactly this
    /// pose (see `stage_entry_culls`).
    pose: Option<RefreshedPose>,
}

/// One entry's meshlet culling: a one-instance template culler and
/// its meshlet culling, forced to per-meshlet draws so the skinned
/// vertex stage's `instance_index` is the template's 0.
pub(crate) struct EntryCull {
    /// The template culler over the entry's one instance.
    pub(crate) culler: Culler,
    /// The meshlet culling over the template.
    pub(crate) meshlet: MeshletCull,
    /// Whether this frame's cull staged and was not yet recorded.
    pub(crate) armed: bool,
    /// The entry's one-record copy of its per-object record: the
    /// record copies the custom's slot here and the skinned
    /// indirect draws bind it whole, because a `slot * 208` byte
    /// offset into the shared buffer is not storage-aligned.
    per_object: wgpu::Buffer,
    /// The mesh the template was staged for (its identity): a
    /// record whose custom draws another mesh falls back whole.
    vertices: wgpu::Buffer,
    /// The staged mesh's detail levels (see the `vertices` field).
    lods: Vec<crate::mesh::LodLevel>,
}

impl EntryCull {
    /// Whether the template was staged for `mesh`.
    fn staged_for(&self, mesh: &Mesh) -> bool {
        self.vertices == mesh.vertex_buffer && self.lods == mesh.lods
    }
}

/// The shared custom entries' meshlet culling state: this staging's
/// candidates and draw order, and the per-entry cullers by entity.
#[derive(Default)]
pub(crate) struct EntryState {
    /// This staging's candidates, in staged order.
    pub(super) candidates: Vec<EntryCandidate>,
    /// This staging's entities in draw order (custom `i` is
    /// `order[i]`, the order `custom_draw_items` preserves): the
    /// record's per-custom lookup.
    pub(super) order: Vec<Entity>,
    /// The entries' cullers by entity, dropped with their mesh
    /// cache buffers (a staging that does not stage the entity
    /// prunes its culler, like the registrations).
    pub(crate) culls: HashMap<Entity, EntryCull>,
    /// Entry meshlet draws the last record recorded (test readback).
    #[cfg_attr(not(feature = "test-util"), allow(dead_code))]
    recorded: u32,
    /// Entry meshlets the last record listed, over all entries: the sum
    /// of the culls' list meshlets, which the per-meshlet draw walks (test
    /// readback; the draws the frame A/B's `meshlet` arm issues, listed by
    /// its `cull` arm too, which draws none of them).
    #[cfg_attr(not(feature = "test-util"), allow(dead_code))]
    pub(super) listed: u32,
    /// Entry meshlet draws the last g-buffer pass issued, over all
    /// entries: what the per-meshlet draw actually recorded, `0` for a
    /// frame that lists the meshlets and draws the entries whole (test
    /// readback, the frame A/B's proof its `cull` arm skipped the draws).
    #[cfg_attr(not(feature = "test-util"), allow(dead_code))]
    pub(super) issued: u32,
    /// Whether the g-buffer pass skips the recorded entry meshlets'
    /// draws (`Renderer3D::set_entry_meshlet_draws`): the culling still
    /// stages and records, and the entries are drawn whole instead.
    /// Off by default.
    pub(super) draws_off: bool,
    /// Posed meshlet uploads so far (test readback: the refresh
    /// cache's thrash guard).
    #[cfg_attr(not(feature = "test-util"), allow(dead_code))]
    pub(super) posed_uploads: u32,
}

impl MeshletDraw {
    /// Stages one candidate's culling under `camera` (its template
    /// compacted under `view_proj`), arming its culler on success:
    /// any miss (no share, ineligible geometry, a refused stage)
    /// leaves it unarmed for the whole-level draw.
    fn stage_entry_candidate(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        candidate: &EntryCandidate,
        camera: &MeshletView,
        screen: Option<MeshletScreen>,
        view_proj: &Mat4,
    ) {
        let Some(at) = self.shared.iter().position(|shared| {
            shared.vertices == candidate.vertices && shared.lods == candidate.lods
        }) else {
            return;
        };
        if !entry_eligible(&self.shared[at]) {
            return;
        }
        let walk = self.dag_walk;
        let cull = match self.entry.culls.entry(candidate.entity) {
            std::collections::hash_map::Entry::Occupied(occupied) => occupied.into_mut(),
            std::collections::hash_map::Entry::Vacant(vacant) => {
                let Some(culler) = Culler::try_new(device, 1).ok() else {
                    return;
                };
                let mut meshlet = MeshletCull::new(device);
                meshlet.force_each_draws(device);
                let per_object = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("entry per-object copy"),
                    size: PER_OBJECT_BYTES,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                vacant.insert(EntryCull {
                    culler,
                    meshlet,
                    per_object,
                    armed: false,
                    vertices: candidate.vertices.clone(),
                    lods: candidate.lods.clone(),
                })
            }
        };
        cull.meshlet.set_dag_walk(walk);
        if cull
            .culler
            .compact(
                queue,
                view_proj,
                candidate.num_indices,
                &[candidate.instance],
            )
            .is_err()
        {
            return;
        }
        let geometry = &self.shared[at].geometry;
        if !culls_under(geometry, camera) {
            return;
        }
        let view = screen
            .filter(|_| !self.keep_sub_pixel)
            .map_or(*camera, |screen| camera.with_screen(screen));
        cull.armed = cull
            .meshlet
            .stage((device, queue), &cull.culler, geometry, &view);
        cull.vertices = candidate.vertices.clone();
        cull.lods = candidate.lods.clone();
    }

    /// Records custom `index`'s staged culling into `encoder` after
    /// its template compaction: its kept meshlets' draws when armed
    /// and staged for the custom's mesh, else `None` (the
    /// whole-level draw).
    fn record_entry(
        &mut self,
        custom: &CustomGbufferDraw<'_>,
        index: usize,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        per_object: &wgpu::Buffer,
        layout: &wgpu::BindGroupLayout,
    ) -> Option<MeshletDraws> {
        let &entity = self.entry.order.get(index)?;
        let at = shared_index(&self.shared, custom.mesh)?;
        if !entry_eligible(&self.shared[at]) {
            return None;
        }
        let cull = self.entry.culls.get_mut(&entity)?;
        if !std::mem::take(&mut cull.armed) || !cull.staged_for(custom.mesh) {
            return None;
        }
        // The custom's per-object record into the entry's copy:
        // bound whole at offset 0 by the skinned indirect draws,
        // whose slice of the shared buffer at `slot * 208` bytes
        // would not meet the storage offset alignment.
        encoder.copy_buffer_to_buffer(
            per_object,
            u64::from(custom.instance_slot) * PER_OBJECT_BYTES,
            &cull.per_object,
            0,
            PER_OBJECT_BYTES,
        );
        cull.culler.record_compact(encoder);
        let geometry = &self.shared[at].geometry;
        if !cull
            .meshlet
            .record((device, encoder), &cull.culler, geometry)
        {
            return None;
        }
        let draws = cull.meshlet.draws(device, layout, geometry);
        let per_object = cull.per_object.clone();
        self.entry.listed = self.entry.listed.saturating_add(draws.drawn());
        Some(draws.with_per_object(per_object))
    }
}

impl Renderer3D {
    /// Captures this staging's entry-cull candidates (called after
    /// `stage_custom_meshes_at`, whose refresh settles the
    /// registrations): GPU-skinned entries with a host palette and
    /// a registered DAG, in staged order. Every staging also
    /// disarms the previous culls and prunes the cullers of entries
    /// it did not stage (their mesh-cache buffers were evicted
    /// with them), so an entry that stops qualifying draws whole
    /// from this frame on.
    ///
    /// `#[doc(hidden)]` bench seam: the production capture runs in
    /// the render submit (`gpu_resources.rs`) immediately after
    /// `stage_custom_meshes_at`; the frame A/B bench (another
    /// crate) stages entries itself and needs the same capture.
    // qual:allow(iosp) reason: "one capture pass: ordered candidates, disarm and prune of the previous staging in staging order"
    #[doc(hidden)]
    pub fn stage_entry_candidates(&self, entries: &[CustomMeshEntry], staged: &[StagedCustomMesh]) {
        let by_entity: HashMap<Entity, usize> = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.entity, index))
            .collect();
        let registered: Vec<bool> = staged
            .iter()
            .map(|staged_mesh| self.entry_cluster_dag(staged_mesh.entity).is_some())
            .collect();
        let mut state = self.meshlet_state();
        let entry = &mut state.entry;
        entry.order.clear();
        entry.candidates.clear();
        for cull in entry.culls.values_mut() {
            cull.armed = false;
        }
        for (position, staged_mesh) in staged.iter().enumerate() {
            entry.order.push(staged_mesh.entity);
            let Some(&entry_index) = by_entity.get(&staged_mesh.entity) else {
                continue;
            };
            let custom = &entries[entry_index];
            if !custom.skinning.is_gpu() || custom.joint_palette.is_none() || !registered[position]
            {
                continue;
            }
            entry.candidates.push(EntryCandidate {
                entity: custom.entity,
                instance: custom.instance,
                vertices: staged_mesh.mesh.vertex_buffer.clone(),
                lods: staged_mesh.mesh.lods.clone(),
                num_indices: staged_mesh.mesh.num_indices,
                pose: Self::entry_pose(custom).ok(),
            });
        }
        let keep: std::collections::HashSet<Entity> = entry.order.iter().copied().collect();
        entry.culls.retain(|entity, _| keep.contains(entity));
    }

    /// Stages this frame's entry cullings under the batch's
    /// `view_proj` (called from `prepare_indirect_batch` beside the
    /// shared batch's own staging, under the same view): candidates
    /// with no eligible shared geometry, outside the meshlet
    /// opt-in, or under camera-relative rendering stay unarmed and
    /// draw whole.
    pub(crate) fn stage_entry_culls(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: Mat4,
    ) {
        // The template record is built from the raw instance, the
        // per-object record camera-relative: their bounds agree
        // only outside large-world rendering.
        if self.camera_relative() {
            return;
        }
        let screen = self.meshlet_screen();
        let camera = MeshletView {
            lod_scale: meshlet_lod_scale(view_proj, self.height, CLUSTER_LOD_THRESHOLD),
            ..MeshletView::of_camera_ex(view_proj, BACKFACE, self.large_world.depth.is_reverse())
        };
        let mut state = self.meshlet_state();
        if !state.enabled {
            return;
        }
        let candidates = std::mem::take(&mut state.entry.candidates);
        for candidate in &candidates {
            // Posed-current only: the shared records must stand
            // refreshed from this candidate's pose (the staging
            // refresh ran this pass for a bind, paletted entry);
            // template bounds over a deformed entry would cull
            // visible triangles, so anything else draws whole.
            let posed = candidate
                .pose
                .as_ref()
                .is_some_and(|pose| self.entry_dag_current(candidate.entity, pose));
            if posed {
                state.stage_entry_candidate(
                    (device, queue),
                    candidate,
                    &camera,
                    screen,
                    &view_proj,
                );
            }
        }
    }

    /// Records the staged entry cullings into `encoder` (in the
    /// g-buffer pass's plain path, before its render pass begins):
    /// per custom, its kept meshlets' draws when armed, else `None`
    /// (the whole-level draw).
    pub(crate) fn record_entry_meshlets(
        &self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        customs: &[CustomGbufferDraw<'_>],
    ) -> Vec<Option<MeshletDraws>> {
        let mut draws: Vec<Option<MeshletDraws>> = (0..customs.len()).map(|_| None).collect();
        let mut recorded = 0;
        let per_object = read_lock(&self.per_object_buffer).clone();
        {
            let mut state = self.meshlet_state();
            state.entry.recorded = 0;
            state.entry.listed = 0;
            #[cfg(feature = "test-util")]
            {
                state.entry.issued = 0;
            }
            for (index, custom) in customs.iter().enumerate() {
                if !matches!(custom.draw, SkinnedDraw::Gpu(_)) {
                    continue;
                }
                if let Some(entry_draws) = state.record_entry(
                    custom,
                    index,
                    device,
                    encoder,
                    &per_object,
                    &self.gbuffer_indices_bind_group_layout,
                ) {
                    draws[index] = Some(entry_draws);
                    recorded += 1;
                }
            }
            state.entry.recorded = recorded;
        }
        draws
    }
}
