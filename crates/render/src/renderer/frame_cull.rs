//! CPU frame culling of the shared instance batch (#337).
//!
//! Every instance upload mirrors the bounding sphere of each per-object
//! record ([`FrameCull::sync_records`]) into a structure-of-arrays
//! [`SphereLanes`] copy and, while the BVH is in use, syncs a [`CullBvh`]
//! over the mirror in `O(K log N)` for the `K` records whose sphere
//! changed. Draws then ask for per-view slot lists: the camera list of the
//! g-buffer and one caster list per shadow layer, CSM cascade, cube face,
//! or atlas tile. The linear path scans the lanes eight spheres at a time
//! and skips every 256-slot group whose box lies outside a plane (the
//! mirror refits the groups it touched after each upload, #233);
//! #337 review F-04 measured it 7–37× ahead of the BVH query at 100k
//! instances, so the BVH stays an explicit opt-in. [`FrameCulling::Auto`]
//! — the default (#233) — spreads the same scan over the rayon pool once
//! the groups a view keeps hold two scan chunks
//! ([`PARALLEL_SCAN_CHUNK`](crate::cull_bvh::PARALLEL_SCAN_CHUNK)), the
//! way production engines frustum-cull on worker threads;
//! [`FrameCulling::Linear`] keeps it on the calling thread (the
//! single-thread reference of the frame A/B).
//!
//! The lists come from the very matrices the passes rasterize with (the
//! camera uniform and the published shadow view-projections), and a slot
//! is dropped only when its sphere lies fully outside one clip plane, so
//! none of its triangles can reach a pixel of that view: color and depth
//! stay bit-identical to the unculled draw. Custom and skinned entries keep
//! drawing unconditionally (their meshes are not unit-bounded).
use crate::gpu_culling::PINNED_RADIUS;

mod audit;
mod gpu;
mod lists;
mod shadow;
mod stats;
#[cfg(test)]
mod tests;
mod verdicts;

use glam::{Mat4, Vec3};

use super::PerObjectGpu;
use crate::camera::Frustum;
use crate::cull_bvh::{CullBvh, CullScratch, CullSyncStats, ScanParts, SphereLanes};
use crate::detail_cull::{DetailCulling, DetailView};
use crate::lod::{LodSelection, LodView, MAX_LOD_LEVELS, ShadowLod};

pub(crate) use lists::ListedBatch;
use shadow::{ShadowCull, ShadowVps, ordered_vps};
pub(crate) use shadow::{ShadowDraw, ShadowView, ShadowViewSet};
use stats::count_levels;
pub use stats::{CullDisengaged, FrameCullStats, ViewCullCounts};
pub(crate) use verdicts::Verdict;

/// CPU culling mode of the shared instance batch (#337); see
/// [`Renderer3D::set_frame_culling`](super::Renderer3D::set_frame_culling).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FrameCulling {
    /// Every pass draws every instance: the historical frame (a debug and
    /// benchmark switch, `ORNIS_FRAME_CULLING=off`).
    Off,
    /// Per-view lists from the vectorized linear scan of the mirrored
    /// spheres ([`SphereLanes`]), on the calling thread.
    Linear,
    /// Per-view lists from the shared [`CullBvh`] (explicit opt-in: the
    /// query, its sync, and the periodic audit cost more CPU than the
    /// linear scan at every measured scene size and visible share).
    Bvh,
    /// The default (#233): the linear scan of [`Self::Linear`], spread
    /// over the rayon pool for views of at least two scan chunks
    /// ([`SphereLanes::scan_parallel`], the same lists). A future policy
    /// may route views elsewhere only on frame measurements (#337 review
    /// F-04, F-08).
    #[default]
    Auto,
}

impl FrameCulling {
    /// The mode spelled `name` (`off`, `linear`, `bvh`, `auto`,
    /// case-insensitive), as hosts read it from a CLI flag or
    /// [`crate::FRAME_CULLING_ENV`]; `None` for any other spelling.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "linear" => Some(Self::Linear),
            "bvh" => Some(Self::Bvh),
            "auto" => Some(Self::Auto),
            _ => None,
        }
    }
}

/// Uploads between periodic BVH audit rounds (#337 F3), in every build
/// profile; a failed round rebuilds the tree from the mirror.
const VERIFY_PERIOD_UPLOADS: u64 = 240;

/// Whether two spheres are bit-identical.
fn same_sphere(a: (Vec3, f32), b: (Vec3, f32)) -> bool {
    a.0.to_array().map(f32::to_bits) == b.0.to_array().map(f32::to_bits)
        && a.1.to_bits() == b.1.to_bits()
}

/// Bounding sphere of `record` at `slot`, widened to always-visible when the
/// slot is `pinned`: its model is decided on the GPU (the CPU mirror is the
/// reference, not the drawn pose), so the frame culler must not drop it.
fn sphere_of(pinned: &[u32], slot: u32, record: &PerObjectGpu) -> (Vec3, f32) {
    let (center, radius) = record_sphere(record);
    match pinned.binary_search(&slot) {
        Ok(_) => (center, PINNED_RADIUS),
        Err(_) => (center, radius),
    }
}

/// Relative slack of every culling sphere: the tessellation overshoot of
/// the unit meshes and the relative float error of the model axes.
const SPHERE_MARGIN: f32 = 1.001;

/// Units of `f32` roundoff (`EPSILON`) the culler adds per unit of operand
/// magnitude, on both sides of the plane test `n·c + w`: to every sphere
/// radius per unit of `|center|` ([`record_sphere`]) and to every view
/// plane per unit of its distance term
/// ([`Frustum::from_view_proj_padded`] in [`FrameCull::list_view`]). Far from the
/// origin the absolute error of the CPU test and of the GPU vertex
/// transform grows with those magnitudes while a relative radius margin
/// does not (an `r = 0.5` object at `1e4` m has `5e-4` m of relative slack
/// against a `1e-3` m ulp), so the absolute term keeps a dropped slot off
/// every pixel there too.
const PLANE_ERR_ULPS: f32 = 16.0;

/// Largest relative axis dot product still treated as orthogonal.
const ORTHOGONAL_DOT: f32 = 1e-4;

/// Conservative bounding sphere of a unit-bounded mesh under a per-object
/// record: the model translation and the spectral norm of the model axes,
/// which is the longest axis for a rotation-scale model and is bounded by
/// the Frobenius norm once a sheared hierarchy makes the axes oblique. The
/// radius carries the relative [`SPHERE_MARGIN`] plus [`PLANE_ERR_ULPS`]
/// of roundoff per unit of the largest center coordinate.
pub(crate) fn record_sphere(record: &PerObjectGpu) -> (Vec3, f32) {
    let model = Mat4::from_cols_array_2d(&record.model);
    let axes = [model.x_axis, model.y_axis, model.z_axis].map(|axis| axis.truncate());
    let lengths = axes.map(Vec3::length);
    let oblique = [(0, 1), (0, 2), (1, 2)]
        .iter()
        .any(|&(a, b)| axes[a].dot(axes[b]).abs() > ORTHOGONAL_DOT * lengths[a] * lengths[b]);
    let norm = match oblique {
        true => lengths
            .map(|length| length * length)
            .iter()
            .sum::<f32>()
            .sqrt(),
        false => lengths.iter().copied().fold(0.0, f32::max),
    };
    let center = model.w_axis.truncate();
    let roundoff = center.abs().max_element() * f32::EPSILON * PLANE_ERR_ULPS;
    (center, norm * SPHERE_MARGIN + roundoff)
}

/// Draw-side notes of the frame culler that outlive one upload: the
/// disengage reason and the BVH quarantine.
#[derive(Debug, Default)]
struct CullNotes {
    /// Why the latest shared-batch draw drew every slot.
    disengaged: Option<CullDisengaged>,
    /// Last disengage reason handed to the host log.
    reported: Option<CullDisengaged>,
    /// Whether the BVH failed its audit after a rebuild (views go linear).
    quarantined: bool,
}

impl CullNotes {
    /// The disengage reason of the latest draw when the host log has not
    /// seen it yet (each new reason is handed out once).
    pub(crate) fn take_new_disengaged(&mut self) -> Option<CullDisengaged> {
        let fresh = self
            .disengaged
            .filter(|&reason| self.reported != Some(reason));
        self.reported = self.disengaged;
        fresh
    }
}

/// Records whose sphere changed in a mirror update of `spheres` slots
/// with `changed` re-mirrored ones (all of them when `reshaped`).
const fn moved_records(reshaped: bool, spheres: usize, changed: usize) -> usize {
    match reshaped {
        true => spheres,
        false => changed,
    }
}

/// Whether this frame queries the BVH under `mode`: only the explicit
/// [`FrameCulling::Bvh`], and never a `quarantined` tree.
fn uses_bvh(mode: FrameCulling, quarantined: bool) -> bool {
    mode == FrameCulling::Bvh && !quarantined
}

/// How [`FrameCull::list_view`] lists a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewScan {
    /// The synced BVH ([`FrameCulling::Bvh`]).
    Tree,
    /// The linear scan on the calling thread ([`FrameCulling::Linear`],
    /// or a quarantined tree).
    Linear,
    /// The linear scan on the rayon pool ([`FrameCulling::Auto`]): on the
    /// calling thread when the view keeps under two scan chunks, on wasm,
    /// and on a one-thread pool, at the cost of [`Self::Linear`].
    Parallel,
}

/// The scan of a view under `mode`, given whether the BVH mirrors the
/// current upload (`tree_current`).
fn view_scan(mode: FrameCulling, tree_current: bool) -> ViewScan {
    match (tree_current, mode) {
        (true, _) => ViewScan::Tree,
        (false, FrameCulling::Auto) => ViewScan::Parallel,
        (false, _) => ViewScan::Linear,
    }
}

/// Forgets the tree epoch: the views scan the mirror linearly.
fn idle_tree(epoch: &mut Option<u64>) -> Option<CullSyncStats> {
    *epoch = None;
    None
}

/// Reports `volumes` audited by this upload in `stats`.
fn count_audited(
    stats: &mut FrameCullStats,
    synced: CullSyncStats,
    volumes: usize,
) -> CullSyncStats {
    stats.audited_volumes = volumes;
    synced
}

/// Sphere mirror, BVH, and view lists behind [`FrameCulling`]; one per
/// renderer, behind a mutex.
#[derive(Debug, Default)]
pub(crate) struct FrameCull {
    /// Selected mode.
    mode: FrameCulling,
    /// Bounding sphere of every per-object record of the last upload.
    spheres: Vec<(Vec3, f32)>,
    /// Structure-of-arrays copy of [`Self::spheres`] the linear path scans.
    lanes: SphereLanes,
    /// Whether [`Self::spheres`] mirrors the live per-object buffer.
    mirrored: bool,
    /// Ascending records whose sphere changed in the last upload (reused).
    changed: Vec<u32>,
    /// Tree over [`Self::spheres`].
    bvh: CullBvh,
    /// Tree epoch that mirrors [`Self::spheres`]; `None` while idle.
    bvh_epoch: Option<u64>,
    /// Traversal scratch reused by every query.
    scratch: CullScratch,
    /// Scratch of the parallel scan, reused by every view.
    scan_parts: ScanParts,
    /// Report of the current frame.
    stats: FrameCullStats,
    /// Draw-side notes that outlive one upload.
    notes: CullNotes,
    /// Published shadow views and the pipelines drawing their lists.
    shadow: ShadowCull,
    /// Upload counter, lights, and round cursor of the periodic audit.
    audit: audit::Audit,
    /// Persistent GPU list buffers and the queue that fills them.
    lists: lists::ListBuffers,
    /// Distance and screen-size thresholds of the camera list (#233);
    /// set through `Renderer3D::set_detail_culling`.
    pub(crate) detail: DetailCulling,
    /// Mesh LOD selection of the camera list (#126) and its per-slot state.
    pub(crate) lod: LodState,
    /// Slots whose pose is decided on the GPU (attached objects): the host
    /// sphere is a reference the pass may overwrite, so these are kept.
    pinned: Vec<u32>,
    /// Camera view uses reverse-Z planes; shadow views stay standard-Z.
    pub(crate) reverse_z: bool,
}

/// Mesh LOD of the listed views (#126, #373): the selection, the camera
/// level every slot got when it was last listed (the hysteresis state),
/// and the split of the list being listed.
#[derive(Debug, Default)]
pub(crate) struct LodState {
    /// Boundaries of the camera view; set through
    /// `Renderer3D::set_lod_selection`.
    pub(crate) selection: LodSelection,
    /// Shadow level of each camera level (#373); set through
    /// `Renderer3D::set_shadow_lod`.
    pub(crate) shadow: ShadowLod,
    /// Camera view the caster lists of the current depth pre-pass select
    /// levels in (`None`: they draw level 0); set per pre-pass.
    pub(crate) shadow_view: Option<LodView>,
    /// Levels of the mesh the next list draws with (`0` or `1`: nothing to
    /// split).
    pub(crate) mesh_levels: usize,
    /// Camera level of every slot when a camera or caster list last listed
    /// it; `0` for slots never listed. A caster list stores the slot's
    /// camera level, not its shadow level, so the camera and the shadow
    /// views share one hysteresis state ([`LodView::level`] is a fixed
    /// point of itself: listing a slot twice in a frame changes nothing).
    /// A reordered instance list keeps the old slots' levels for a frame,
    /// which only shifts their hysteresis band.
    levels: Vec<u8>,
    /// Per-level slot counts of the latest split list.
    pub(crate) counts: Option<[u32; MAX_LOD_LEVELS]>,
    /// Level of each listed slot, then the reordered list (reused).
    picked: Vec<u8>,
    sorted: Vec<u32>,
}

impl LodState {
    /// Drops the per-slot levels: after a reshape the slots name other
    /// instances, and an idle culler keeps no state.
    fn forget_levels(&mut self) {
        self.levels.clear();
        self.counts = None;
    }

    /// Readies the caster lists of a depth pre-pass drawing a mesh of
    /// `mesh_levels` levels (#373): they select levels in the camera view
    /// `camera` (the uploaded camera matrix), none under
    /// [`ShadowLod::Full`] or without a usable selection.
    pub(crate) fn prepare_shadows(&mut self, camera: &Mat4, mesh_levels: usize) {
        self.mesh_levels = mesh_levels;
        self.shadow_view = (self.shadow != ShadowLod::Full)
            .then(|| LodView::of(self.selection, camera))
            .flatten();
    }

    /// The camera view the list of `view_proj` selects levels in and the
    /// policy mapping a camera level to the drawn one: the camera list's
    /// own view, a caster list the pre-pass's [`Self::shadow_view`].
    fn view_of(&self, view_proj: &Mat4, camera: bool) -> Option<(LodView, ShadowLod)> {
        let camera_view = || LodView::of(self.selection, view_proj);
        if camera {
            camera_view().map(|view| (view, ShadowLod::Camera))
        } else {
            self.shadow_view.map(|view| (view, self.shadow))
        }
    }

    /// Orders the list `out` of the view `view_proj` (the `camera` view or
    /// a shadow view) by drawn level (ascending slots within a level),
    /// updates the camera levels of its slots from their `spheres`, and
    /// keeps the per-level counts in [`Self::counts`]. A caster list draws
    /// the [`ShadowLod::level`] of each camera level (#373). Leaves `out`
    /// and the counts alone when the selection is off, the camera view has
    /// no eye, or the mesh has one level.
    fn split(
        &mut self,
        (view_proj, camera): (&Mat4, bool),
        spheres: &[(Vec3, f32)],
        out: &mut Vec<u32>,
    ) {
        self.counts = None;
        let levels = self.mesh_levels.min(MAX_LOD_LEVELS);
        if levels < 2 {
            return;
        }
        let Some((view, policy)) = self.view_of(view_proj, camera) else {
            return;
        };
        let top = (levels.min(view.levels()) - 1) as u8;
        self.levels.resize(spheres.len(), 0);
        self.picked.clear();
        let mut counts = [0u32; MAX_LOD_LEVELS];
        for &slot in out.iter() {
            let (center, radius) = spheres[slot as usize];
            let state = &mut self.levels[slot as usize];
            *state = view.level(center, radius, *state).min(top);
            let level = policy.level(*state, top);
            counts[usize::from(level)] += 1;
            self.picked.push(level);
        }
        let mut next = [0u32; MAX_LOD_LEVELS];
        let mut running = 0;
        for (start, count) in next.iter_mut().zip(counts) {
            *start = running;
            running += count;
        }
        self.sorted.clear();
        self.sorted.resize(out.len(), 0);
        for (&slot, &level) in out.iter().zip(&self.picked) {
            let at = &mut next[usize::from(level)];
            self.sorted[*at as usize] = slot;
            *at += 1;
        }
        std::mem::swap(out, &mut self.sorted);
        self.counts = Some(counts);
    }
}

impl FrameCull {
    /// Selects `mode`; the next upload re-mirrors densely, the audit phase
    /// restarts, and the report, the disengage reason, and the quarantine
    /// clear.
    pub(crate) fn set_mode(&mut self, mode: FrameCulling) {
        self.mode = mode;
        self.idle();
        self.notes = CullNotes::default();
        self.audit.restart();
        self.lists.forget_camera();
    }

    /// Selected mode.
    pub(crate) const fn mode(&self) -> FrameCulling {
        self.mode
    }

    /// Report of the current frame, with the draw-side notes.
    pub(crate) fn stats(&self) -> FrameCullStats {
        FrameCullStats {
            disengaged: self.notes.disengaged,
            bvh_quarantined: self.notes.quarantined,
            ..self.stats
        }
    }

    /// Mirrors `records` after an upload; `dirty` names the only records
    /// that may differ from the previous upload (`None`: any of them).
    /// [`FrameCulling::Off`] drops the mirror and the report instead.
    pub(crate) fn sync_records(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) {
        match self.mode {
            FrameCulling::Off => self.idle(),
            _ => self.sync_active(records, dirty),
        }
    }

    /// [`Self::sync_records`] with the slots whose pose the GPU writes after
    /// this mirror (`pinned`, the attached objects): their spheres are kept
    /// whatever the host reference says, because the host cannot read the
    /// written matrix back. A changed pin set re-mirrors densely once.
    pub(crate) fn sync_records_pinned(
        &mut self,
        records: &[PerObjectGpu],
        dirty: Option<&[u32]>,
        pinned: &[u32],
    ) {
        let mut pinned = pinned.to_vec();
        pinned.sort_unstable();
        pinned.dedup();
        if pinned != self.pinned {
            self.pinned = pinned;
            // The cached spheres of these slots were tested as ordinary ones.
            self.mirrored = false;
        }
        self.sync_records(records, dirty);
    }

    /// Keeps the queue of an instance upload for the list buffers and
    /// mirrors its records, with the slots whose pose the GPU writes
    /// (`pinned`, the attached objects) kept by the view tests: their sphere
    /// in the mirror is the host reference, not the drawn pose, and the host
    /// cannot read the written matrix back. A changed pin set re-mirrors
    /// densely once.
    pub(crate) fn adopt_upload_pinned(
        &mut self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        dirty: Option<&[u32]>,
        pinned: &[u32],
    ) {
        self.lists.adopt_queue(queue);
        self.sync_records_pinned(records, dirty, pinned);
    }

    /// Forgets the mirror, the tree epoch, and the report.
    fn idle(&mut self) {
        self.mirrored = false;
        self.bvh_epoch = None;
        self.stats = FrameCullStats::default();
        self.lod.forget_levels();
    }

    /// [`Self::sync_records`] for an active mode.
    fn sync_active(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) {
        let reshaped = self.mirror(records, dirty);
        if reshaped {
            self.lod.forget_levels();
        }
        let moved = moved_records(reshaped, self.spheres.len(), self.changed.len());
        let bvh = uses_bvh(self.mode, self.notes.quarantined);
        self.stats = FrameCullStats {
            slots: records.len(),
            moved,
            bvh,
            ..FrameCullStats::default()
        };
        self.stats.sync = self.sync_bvh(bvh, reshaped);
    }

    /// Updates [`Self::spheres`], [`Self::lanes`], and [`Self::changed`];
    /// `true` when the record count changed or no mirror existed (a dense
    /// re-mirror).
    fn mirror(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) -> bool {
        self.changed.clear();
        let reshaped = !self.mirrored || self.spheres.len() != records.len();
        self.mirrored = true;
        if reshaped {
            self.spheres.clear();
            let pinned = &self.pinned;
            self.spheres.extend(
                records
                    .iter()
                    .enumerate()
                    .map(|(slot, record)| sphere_of(pinned, slot as u32, record)),
            );
            self.lanes.rebuild(&self.spheres);
            return true;
        }
        match dirty {
            Some(dirty) => self.diff(records, dirty.iter().copied()),
            None => self.diff(records, 0..records.len() as u32),
        }
        self.lanes.tighten();
        false
    }

    /// Re-mirrors the records at `slots`, collecting the changed ones.
    fn diff(&mut self, records: &[PerObjectGpu], slots: impl Iterator<Item = u32>) {
        let pinned = &self.pinned;
        for slot in slots {
            let Some(record) = records.get(slot as usize) else {
                continue;
            };
            let sphere = sphere_of(pinned, slot, record);
            if !same_sphere(sphere, self.spheres[slot as usize]) {
                self.spheres[slot as usize] = sphere;
                self.lanes.set(slot as usize, sphere);
                self.changed.push(slot);
            }
        }
    }

    /// Syncs the BVH when `bvh` is chosen (idling it otherwise) and runs
    /// this upload's step of the periodic audit (#337 F3).
    fn sync_bvh(&mut self, bvh: bool, reshaped: bool) -> Option<CullSyncStats> {
        match bvh {
            true => Some(self.sync_tree(reshaped)),
            false => idle_tree(&mut self.bvh_epoch),
        }
    }

    /// Syncs the tree with the mirror, audits it, and adopts its epoch.
    fn sync_tree(&mut self, reshaped: bool) -> CullSyncStats {
        let synced = self.sync_tree_spheres(reshaped);
        let audited = self.audit_tree(synced);
        self.adopt_tree(audited)
    }

    /// Incremental sync of the changed spheres while the tree mirrors the
    /// previous upload, else a dense sync.
    fn sync_tree_spheres(&mut self, reshaped: bool) -> CullSyncStats {
        let fresh = !reshaped && self.bvh_epoch == Some(self.bvh.epoch());
        match fresh {
            true => self.bvh.sync_spheres_changed(&self.spheres, &self.changed),
            false => self.bvh.sync_spheres(&self.spheres),
        }
    }

    /// This upload's audit step; a failed step rebuilds the tree (see
    /// [`Self::repair_bvh`]).
    fn audit_tree(&mut self, synced: CullSyncStats) -> CullSyncStats {
        match self.audit.check(&self.bvh, &self.spheres, &self.shadow.vps) {
            audit::Verdict::Skipped => synced,
            audit::Verdict::Passed(volumes) => count_audited(&mut self.stats, synced, volumes),
            audit::Verdict::Failed => self.repair_bvh(),
        }
    }

    /// Lets the views query the tree at `stats.epoch`, unless it is
    /// quarantined (then they scan the mirror).
    fn adopt_tree(&mut self, stats: CullSyncStats) -> CullSyncStats {
        let usable = !self.notes.quarantined;
        self.bvh_epoch = usable.then_some(stats.epoch);
        self.stats.bvh = usable;
        stats
    }

    /// Recovers from a failed audit: a dense upsert cannot fix a structural
    /// fault (a stale fat AABB keeps every slot "unchanged"), so the tree is
    /// cleared and bulk-rebuilt from the mirror, then audited in full at
    /// once. A tree that still fails is quarantined: the views fall back to
    /// the linear scan until the mode is selected again, and one stderr
    /// line says so. The report counts the rebuild in
    /// [`CullSyncStats::stale_fallbacks`].
    fn repair_bvh(&mut self) -> CullSyncStats {
        self.bvh.clear();
        let rebuilt = self.bvh.sync_spheres(&self.spheres);
        let healthy = self
            .audit
            .full_check(&self.bvh, &self.spheres, &self.shadow.vps);
        self.notes.quarantined = !healthy;
        audit::report_quarantine(self.notes.quarantined, self.spheres.len());
        CullSyncStats {
            stale_fallbacks: 1,
            ..rebuilt
        }
    }

    /// Whether a draw of `instance_count` shared-batch slots can be culled:
    /// an active mode, a mirror of the live records that covers the batch.
    pub(crate) fn covers(&self, instance_count: u32) -> bool {
        self.mode != FrameCulling::Off
            && self.mirrored
            && instance_count as usize <= self.spheres.len()
    }

    /// Whether a shared-batch draw is culled, given why it cannot be
    /// (`reason`); notes the reason for the report. Only the camera draw
    /// (`camera`) clears a noted reason, so a culled shadow pass cannot
    /// hide why the g-buffer drew everything. Nothing is noted while
    /// culling is off. A device without vertex-stage storage drops the mode
    /// to [`FrameCulling::Off`] with one stderr line, keeping the reason.
    pub(crate) fn engage(&mut self, reason: Option<CullDisengaged>, camera: bool) -> bool {
        if self.mode == FrameCulling::Off {
            return false;
        }
        if reason == Some(CullDisengaged::NoVertexStorage) {
            self.mode = FrameCulling::Off;
            self.mirrored = false;
            self.bvh_epoch = None;
            self.stats = FrameCullStats::default();
            eprintln!(
                "[ornis-render] frame culling: the device reads fewer than two storage \
                 buffers in the vertex stage; culling falls back to off"
            );
        }
        if camera || reason.is_some() {
            self.notes.disengaged = reason;
        }
        reason.is_none()
    }

    /// Records the camera view-projection of a culled draw as the audit's
    /// camera volume.
    pub(crate) fn note_camera(&mut self, view_proj: Mat4) {
        self.audit.camera = Some(view_proj);
        self.audit.camera_reverse_z = self.reverse_z;
    }

    /// Writes the ascending slots below `limit` visible in `view_proj` into
    /// `out` (BVH query, or the vectorized linear scan on this thread or
    /// the rayon pool: identical results), drops from the `camera` view
    /// the slots [`Self::detail`] rejects (#233), and counts the view.
    pub(crate) fn list_view(
        &mut self,
        (view_proj, camera): (&Mat4, bool),
        limit: u32,
        out: &mut Vec<u32>,
    ) {
        let frustum = if camera && self.reverse_z {
            Frustum::from_view_proj_reverse_z_padded(view_proj, PLANE_ERR_ULPS)
        } else {
            Frustum::from_view_proj_padded(view_proj, PLANE_ERR_ULPS)
        };
        let limit = limit as usize;
        let tree_current = self.bvh_epoch == Some(self.bvh.epoch());
        match view_scan(self.mode, tree_current) {
            ViewScan::Tree => {
                self.bvh
                    .query_frustum_into(&frustum, &mut self.scratch, out);
                out.truncate(out.partition_point(|&slot| (slot as usize) < limit));
            }
            ViewScan::Linear => self.lanes.scan(&frustum, limit, out),
            ViewScan::Parallel => {
                self.lanes
                    .scan_parallel(&frustum, limit, &mut self.scan_parts, out);
            }
        }
        let detail = camera.then(|| DetailView::of(self.detail, view_proj));
        self.stats.detail_culled += drop_details(detail.flatten(), &self.spheres, out);
        self.stats.count_view(camera, out.len(), limit - out.len());
        self.lod.split((view_proj, camera), &self.spheres, out);
        let tally = match camera {
            true => &mut self.stats.lod_listed,
            false => &mut self.stats.shadow_lod_listed,
        };
        count_levels(tally, self.lod.counts);
    }
}

/// Drops from `out` the slots whose sphere in `spheres` fails `detail`
/// ([`DetailView::keeps`]) and returns how many it dropped; nothing without
/// a test (shadow views, thresholds off).
fn drop_details(detail: Option<DetailView>, spheres: &[(Vec3, f32)], out: &mut Vec<u32>) -> usize {
    let listed = out.len();
    if let Some(detail) = detail {
        out.retain(|&slot| {
            let (center, radius) = spheres[slot as usize];
            detail.keeps(center, radius)
        });
    }
    listed - out.len()
}

impl super::Renderer3D {
    /// Drops the listed shadow pipelines, the published views, and the
    /// list buffers' bindings after the layouts they were built against
    /// were replaced.
    pub(crate) fn forget_listed_shadow_state(&self) {
        let mut cull = self.frame_cull_state();
        cull.shadow.forget();
        cull.lists.forget();
    }
}
