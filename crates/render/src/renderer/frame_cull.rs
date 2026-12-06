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
#[cfg(test)]
mod tests;

use glam::{Mat4, Vec3};

use super::PerObjectGpu;
use crate::camera::Frustum;
use crate::cull_bvh::{CullBvh, CullScratch, CullSyncStats};

pub(crate) use gpu::{ListedBatch, ShadowDraw, ShadowView, ShadowViewSet};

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

/// Fewest slots for which [`FrameCulling::Auto`] considers the BVH.
pub const AUTO_BVH_MIN_SLOTS: usize = 512;

/// Denominator of the largest moved share [`prefers_bvh`] accepts (`1/4`).
pub const AUTO_MAX_MOVED_SHARE_DEN: usize = 4;

/// Consecutive uploads a new preference must hold before
/// [`FrameCulling::Auto`] switches between the linear scan and the BVH.
pub const AUTO_SWITCH_FRAMES: u32 = 16;

/// Uploads between full BVH-versus-mirror audits (#337 F3), in every
/// build profile; a mismatch forces a dense resync.
const VERIFY_PERIOD_UPLOADS: u64 = 240;

/// The BVH-versus-linear criterion of [`FrameCulling::Auto`] (#337).
///
/// PR #335 measured the BVH ahead when at most ~10 % of the slots are
/// visible and little moves, and at parity or behind when everything is
/// visible and many objects teleport (every teleport is a reinsertion).
/// The rule therefore wants at least [`AUTO_BVH_MIN_SLOTS`] slots, at most
/// `1 / AUTO_MAX_MOVED_SHARE_DEN` of them moved by the last upload, and at
/// most half of the queried slots visible over the last frame's views
/// (`visible` listed out of `queried` candidates; `0` of `0` counts as
/// sparse).
#[must_use]
pub const fn prefers_bvh(slots: usize, moved: usize, visible: usize, queried: usize) -> bool {
    slots >= AUTO_BVH_MIN_SLOTS
        && moved * AUTO_MAX_MOVED_SHARE_DEN <= slots
        && visible * 2 <= queried
}

/// Per-upload report of the frame culler (see
/// [`Renderer3D::frame_cull_stats`](super::Renderer3D::frame_cull_stats)).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameCullStats {
    /// Records mirrored by the last instance upload.
    pub slots: usize,
    /// Records whose sphere changed in that upload.
    pub moved: usize,
    /// Whether this frame's views query the BVH (else a linear scan).
    pub bvh: bool,
    /// Views culled since the upload (camera plus shadow views).
    pub views: usize,
    /// Slots listed across those views.
    pub listed: usize,
    /// Slots dropped across those views.
    pub culled: usize,
    /// BVH sync of the upload; `None` while the BVH sits idle.
    pub sync: Option<CullSyncStats>,
    /// Query volumes the upload's periodic audit compared against a linear
    /// scan (#337 F3); `0` on every other upload.
    pub audited_volumes: usize,
}

impl FrameCullStats {
    /// Candidate slots the views tested (listed plus dropped).
    const fn queried(&self) -> usize {
        self.listed + self.culled
    }

    /// Dense resyncs the upload's audit forced after finding stale state
    /// (`0` on every healthy frame and while the BVH sits idle).
    #[must_use]
    pub fn stale_fallbacks(&self) -> usize {
        self.sync.map_or(0, |sync| sync.stale_fallbacks)
    }
}

/// Hysteresis state of [`FrameCulling::Auto`].
#[derive(Debug, Clone, Copy, Default)]
struct AutoPolicy {
    /// Current choice.
    bvh: bool,
    /// Consecutive uploads that preferred the other choice.
    streak: u32,
}

impl AutoPolicy {
    /// Feeds one upload's preference and returns the (possibly switched)
    /// choice.
    fn feed(&mut self, prefer_bvh: bool) -> bool {
        self.streak = if prefer_bvh == self.bvh {
            0
        } else {
            self.streak + 1
        };
        if self.streak >= AUTO_SWITCH_FRAMES {
            self.bvh = prefer_bvh;
            self.streak = 0;
        }
        self.bvh
    }
}

/// Whether two spheres are bit-identical.
fn same_sphere(a: (Vec3, f32), b: (Vec3, f32)) -> bool {
    a.0.to_array().map(f32::to_bits) == b.0.to_array().map(f32::to_bits)
        && a.1.to_bits() == b.1.to_bits()
}

/// Relative slack of every culling sphere: covers the float error of the
/// CPU plane extraction against the GPU clipper and the tessellation
/// overshoot of the unit meshes, so a dropped slot never touches a pixel.
const SPHERE_MARGIN: f32 = 1.001;

/// Largest relative axis dot product still treated as orthogonal.
const ORTHOGONAL_DOT: f32 = 1e-4;

/// Conservative bounding sphere of a unit-bounded mesh under a per-object
/// record: the model translation and the spectral norm of the model axes,
/// which is the longest axis for a rotation-scale model and is bounded by
/// the Frobenius norm once a sheared hierarchy makes the axes oblique.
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
    (model.w_axis.truncate(), norm * SPHERE_MARGIN)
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
    /// Uploads since construction, for the periodic full check.
    uploads: u64,
    /// Report of the current frame.
    stats: FrameCullStats,
    /// Published shadow views and the pipelines drawing their lists.
    shadow: ShadowCull,
    /// Lights of the latest upload, for the query audit.
    lights: audit::AuditLights,
}

/// Shadow side of the frame culler: the published view-projections and
/// the listed pipelines that draw their caster lists.
#[derive(Debug, Default)]
pub(crate) struct ShadowCull {
    /// Last published shadow view-projections.
    vps: ShadowVps,
    /// Listed shadow pipelines, built on first use.
    pipelines: Option<gpu::ListedShadowPipelines>,
}

/// CPU copy of the published shadow view-projections, in publish order.
#[derive(Debug, Clone, Default)]
pub(crate) struct ShadowVps {
    /// 2D layers (legacy, fitted, spot), layer `i` ↔ entry `i`.
    pub(crate) layers: Vec<Mat4>,
    /// CSM cascades.
    pub(crate) cascades: Vec<Mat4>,
    /// Point cube faces, slot-major.
    pub(crate) cube_faces: Vec<Mat4>,
}

/// Copies `vps` into `out`, reusing its allocation.
fn mirror_vps(out: &mut Vec<Mat4>, vps: &[[[f32; 4]; 4]]) {
    out.clear();
    out.extend(vps.iter().map(Mat4::from_cols_array_2d));
}

/// The first `count` view-projections of `vps`, each drawn.
fn leading(vps: &[Mat4], count: usize) -> Vec<Option<Mat4>> {
    vps.iter().take(count).copied().map(Some).collect()
}

/// View-projections of `views` in pre-pass order (layers, cascades, cube
/// faces, atlas draws) and the end of each of the first three runs.
fn ordered_vps(
    vps: &ShadowVps,
    views: ShadowViewSet,
    atlas: &[Option<Mat4>],
) -> (Vec<Option<Mat4>>, [usize; 3]) {
    let layers = leading(&vps.layers, views.layers);
    let cascades = leading(&vps.cascades, views.cascades);
    let faces = leading(&vps.cube_faces, views.cube_faces);
    let ends = [
        layers.len(),
        layers.len() + cascades.len(),
        layers.len() + cascades.len() + faces.len(),
    ];
    let mut ordered = layers;
    ordered.extend(cascades.iter().chain(&faces).chain(atlas).copied());
    (ordered, ends)
}

impl ShadowCull {
    /// Records the published 2D-layer and cube-face view-projections.
    pub(crate) fn publish_layer_vps(&mut self, layers: &[[[f32; 4]; 4]], faces: &[[[f32; 4]; 4]]) {
        mirror_vps(&mut self.vps.layers, layers);
        mirror_vps(&mut self.vps.cube_faces, faces);
    }

    /// Records the published CSM cascade view-projections.
    pub(crate) fn publish_cascade_vps(&mut self, cascades: &[[[f32; 4]; 4]]) {
        mirror_vps(&mut self.vps.cascades, cascades);
    }

    /// Drops the listed pipelines (their layouts were replaced) and the
    /// published views: until the next publish every view draws all.
    pub(crate) fn forget(&mut self) {
        self.pipelines = None;
        self.vps = ShadowVps::default();
    }
}

impl FrameCull {
    /// Selects `mode`; the next upload re-mirrors densely.
    pub(crate) fn set_mode(&mut self, mode: FrameCulling) {
        self.mode = mode;
        self.mirrored = false;
        self.bvh_epoch = None;
        self.policy = AutoPolicy::default();
    }

    /// Selected mode.
    pub(crate) const fn mode(&self) -> FrameCulling {
        self.mode
    }

    /// Report of the current frame.
    pub(crate) const fn stats(&self) -> FrameCullStats {
        self.stats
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

    /// [`Self::sync_records`] for an active mode.
    fn sync_active(&mut self, records: &[PerObjectGpu], dirty: Option<&[u32]>) {
        let previous = self.stats;
        let reshaped = self.mirror(records, dirty);
        let moved = self.moved(reshaped);
        let queried = previous.queried();
        let preferred = prefers_bvh(records.len(), moved, previous.listed, queried);
        let bvh = self.choose_bvh(preferred);
        self.stats = FrameCullStats {
            slots: records.len(),
            moved,
            bvh,
            ..FrameCullStats::default()
        };
        self.stats.sync = self.sync_bvh(bvh, reshaped);
    }

    /// Records whose sphere changed in the mirror update.
    fn moved(&self, reshaped: bool) -> usize {
        match reshaped {
            true => self.spheres.len(),
            false => self.changed.len(),
        }
    }

    /// Whether this frame queries the BVH under the selected mode.
    fn choose_bvh(&mut self, preferred: bool) -> bool {
        match self.mode {
            FrameCulling::Off | FrameCulling::Linear => false,
            FrameCulling::Bvh => true,
            FrameCulling::Auto => self.policy.feed(preferred),
        }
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

    /// Syncs the BVH when `bvh` is chosen (idling it otherwise), with the
    /// periodic full audit (#337 F3).
    fn sync_bvh(&mut self, bvh: bool, reshaped: bool) -> Option<CullSyncStats> {
        if !bvh {
            self.bvh_epoch = None;
            return None;
        }
        let fresh = !reshaped && self.bvh_epoch == Some(self.bvh.epoch());
        let mut stats = match fresh {
            true => self.bvh.sync_spheres_changed(&self.spheres, &self.changed),
            false => self.bvh.sync_spheres(&self.spheres),
        };
        self.uploads += 1;
        let audit = self.uploads.is_multiple_of(VERIFY_PERIOD_UPLOADS);
        if audit && !self.audit_passes() {
            stats = CullSyncStats {
                stale_fallbacks: 1,
                ..self.bvh.sync_spheres(&self.spheres)
            };
        }
        self.bvh_epoch = Some(stats.epoch);
        Some(stats)
    }

    /// The periodic audit: the tree mirrors [`Self::spheres`] and answers
    /// every audit volume like a linear scan (see `audit.rs`).
    fn audit_passes(&mut self) -> bool {
        if !self.bvh.matches_spheres(&self.spheres) {
            return false;
        }
        let volumes = audit::audit_volumes(&self.lights, &self.shadow.vps);
        self.stats.audited_volumes = volumes.len();
        audit::queries_match(&self.bvh, &self.spheres, &volumes)
    }

    /// Whether a draw of `instance_count` shared-batch slots can be culled:
    /// an active mode, a mirror of the live records that covers the batch.
    pub(crate) fn covers(&self, instance_count: u32) -> bool {
        self.mode != FrameCulling::Off
            && self.mirrored
            && instance_count as usize <= self.spheres.len()
    }

    /// Writes the ascending slots below `limit` visible in `view_proj` into
    /// `out` (BVH or linear scan, identical results) and counts the view.
    pub(crate) fn list_view(&mut self, view_proj: &Mat4, limit: u32, out: &mut Vec<u32>) {
        let frustum = Frustum::from_view_proj(view_proj);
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
    /// Drops the listed shadow pipelines and published views after the
    /// layouts they were built against were replaced.
    pub(crate) fn forget_listed_shadow_state(&self) {
        self.frame_cull_state().shadow.forget();
    }
}
