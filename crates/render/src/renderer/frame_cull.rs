//! CPU frame culling of the shared instance batch (#337).
//!
//! Every instance upload mirrors the bounding sphere of each per-object
//! record ([`FrameCull::sync_records`]) and, while the BVH is in use,
//! syncs a [`CullBvh`] over the mirror in `O(K log N)` for the `K` records
//! whose sphere changed. Draws then ask for per-view slot lists: the camera
//! list of the g-buffer and one caster list per shadow layer, CSM cascade,
//! cube face, or atlas tile.
//!
//! The lists come from the very matrices the passes rasterize with (the
//! camera uniform and the published shadow view-projections), and a slot
//! is dropped only when its sphere lies fully outside one clip plane, so
//! none of its triangles can reach a pixel of that view: color and depth
//! stay bit-identical to the unculled draw. Custom and skinned entries keep
//! drawing unconditionally (their meshes are not unit-bounded).

mod audit;
mod gpu;
mod lists;
mod shadow;
mod stats;
#[cfg(test)]
mod tests;

use glam::{Mat4, Vec3};

use super::PerObjectGpu;
use crate::camera::Frustum;
use crate::cull_bvh::{CullBvh, CullScratch, CullSyncStats};

pub(crate) use lists::ListedBatch;
use shadow::{ShadowCull, ShadowVps, ordered_vps};
pub(crate) use shadow::{ShadowDraw, ShadowView, ShadowViewSet};
pub use stats::{
    AUTO_BVH_MIN_SLOTS, AUTO_MAX_MOVED_SHARE_DEN, AUTO_SWITCH_FRAMES, CullDisengaged,
    FrameCullStats, prefers_bvh,
};
use stats::{AutoPolicy, CameraSample};

/// CPU culling mode of the shared instance batch (#337); see
/// [`Renderer3D::set_frame_culling`](super::Renderer3D::set_frame_culling).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FrameCulling {
    /// Every pass draws every instance: the historical frame.
    #[default]
    Off,
    /// Per-view lists from a linear scan of the mirrored spheres.
    Linear,
    /// Per-view lists from the shared [`CullBvh`].
    Bvh,
    /// [`Self::Linear`] or [`Self::Bvh`], whichever [`prefers_bvh`] picks;
    /// a preference must hold for [`AUTO_SWITCH_FRAMES`] uploads to switch.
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

/// Draw-side notes of the frame culler that outlive one upload: the Auto
/// vote of the camera, the disengage reason, and the BVH quarantine.
#[derive(Debug, Default)]
struct CullNotes {
    /// Camera list of the latest draw; taken by the next upload.
    camera: Option<CameraSample>,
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

/// Whether this frame queries the BVH under `mode`; Auto feeds
/// `preferred` to `policy` (holding its choice without a vote), and a
/// `quarantined` BVH is never chosen.
fn choose_bvh(
    mode: FrameCulling,
    policy: &mut AutoPolicy,
    preferred: Option<bool>,
    quarantined: bool,
) -> bool {
    let held = policy.bvh;
    let auto = preferred.map_or(held, |prefer| policy.feed(prefer));
    let wanted = match mode {
        FrameCulling::Off | FrameCulling::Linear => false,
        FrameCulling::Bvh => true,
        FrameCulling::Auto => auto,
    };
    wanted && !quarantined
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
    /// Auto-mode hysteresis.
    policy: AutoPolicy,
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
}

impl FrameCull {
    /// Selects `mode`; the next upload re-mirrors densely, the audit phase
    /// restarts, and the disengage reason and quarantine clear.
    pub(crate) fn set_mode(&mut self, mode: FrameCulling) {
        self.mode = mode;
        self.mirrored = false;
        self.bvh_epoch = None;
        self.policy = AutoPolicy::default();
        self.notes = CullNotes::default();
        self.audit.restart();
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

    /// Forgets the mirror, the tree epoch, and the report.
    fn idle(&mut self) {
        self.mirrored = false;
        self.bvh_epoch = None;
        self.stats = FrameCullStats::default();
    }

    /// [`Self::sync_records`] for an active mode. Auto votes with the
    /// camera list of the frame drawn since the previous upload and holds
    /// its choice when no frame was drawn.
    fn sync_active(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) {
        let reshaped = self.mirror(records, dirty);
        let moved = moved_records(reshaped, self.spheres.len(), self.changed.len());
        let vote = self.notes.camera.take();
        let preferred =
            vote.map(|camera| prefers_bvh(records.len(), moved, camera.visible, camera.queried));
        let bvh = choose_bvh(
            self.mode,
            &mut self.policy,
            preferred,
            self.notes.quarantined,
        );
        self.stats = FrameCullStats {
            slots: records.len(),
            moved,
            bvh,
            ..FrameCullStats::default()
        };
        self.stats.sync = self.sync_bvh(bvh, reshaped);
    }

    /// Updates [`Self::spheres`] and [`Self::changed`]; `true` when the
    /// record count changed or no mirror existed (a dense re-mirror).
    fn mirror(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) -> bool {
        self.changed.clear();
        let reshaped = !self.mirrored || self.spheres.len() != records.len();
        self.mirrored = true;
        if reshaped {
            self.spheres.clear();
            self.spheres.extend(records.iter().map(record_sphere));
            return true;
        }
        match dirty {
            Some(dirty) => self.diff(records, dirty.iter().copied()),
            None => self.diff(records, 0..records.len() as u32),
        }
        false
    }

    /// Re-mirrors the records at `slots`, collecting the changed ones.
    fn diff(&mut self, records: &[PerObjectGpu], slots: impl Iterator<Item = u32>) {
        for slot in slots {
            let Some(record) = records.get(slot as usize) else {
                continue;
            };
            let sphere = record_sphere(record);
            if !same_sphere(sphere, self.spheres[slot as usize]) {
                self.spheres[slot as usize] = sphere;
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

    /// Records the camera list of a draw (`visible` of `queried` slots
    /// in `view_proj`) as the next Auto vote and the audit's camera volume.
    pub(crate) fn note_camera(&mut self, view_proj: Mat4, visible: usize, queried: usize) {
        self.notes.camera = Some(CameraSample { visible, queried });
        self.audit.camera = Some(view_proj);
    }

    /// Writes the ascending slots below `limit` visible in `view_proj` into
    /// `out` (BVH or linear scan, identical results) and counts the view.
    pub(crate) fn list_view(&mut self, view_proj: &Mat4, limit: u32, out: &mut Vec<u32>) {
        let frustum = Frustum::from_view_proj_padded(view_proj, PLANE_ERR_ULPS);
        let limit = limit as usize;
        match self.bvh_epoch == Some(self.bvh.epoch()) {
            true => {
                self.bvh
                    .query_frustum_into(&frustum, &mut self.scratch, out);
                out.truncate(out.partition_point(|&slot| (slot as usize) < limit));
            }
            false => {
                out.clear();
                out.extend(
                    self.spheres[..limit]
                        .iter()
                        .enumerate()
                        .filter(|(_, sphere)| frustum.sphere_visible(sphere.0, sphere.1))
                        .map(|(slot, _)| slot as u32),
                );
            }
        }
        self.stats.views += 1;
        self.stats.listed += out.len();
        self.stats.culled += limit - out.len();
    }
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
