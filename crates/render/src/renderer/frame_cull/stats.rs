//! Report and Auto policy of the frame culler: [`FrameCullStats`], the
//! reasons culling stays disengaged, and the BVH-versus-linear criterion
//! with its hysteresis.

use crate::cull_bvh::CullSyncStats;

/// Fewest slots for which [`FrameCulling::Auto`](super::FrameCulling::Auto)
/// considers the BVH.
pub const AUTO_BVH_MIN_SLOTS: usize = 512;

/// Denominator of the largest moved share [`prefers_bvh`] accepts (`1/4`).
pub const AUTO_MAX_MOVED_SHARE_DEN: usize = 4;

/// Consecutive uploads a new preference must hold before
/// [`FrameCulling::Auto`](super::FrameCulling::Auto) switches between the
/// linear scan and the BVH.
pub const AUTO_SWITCH_FRAMES: u32 = 16;

/// The BVH-versus-linear criterion of
/// [`FrameCulling::Auto`](super::FrameCulling::Auto) (#337).
///
/// PR #335 measured the BVH ahead when at most ~10 % of the slots are
/// visible and little moves, and at parity or behind when everything is
/// visible and many objects teleport (every teleport is a reinsertion).
/// The rule therefore wants at least [`AUTO_BVH_MIN_SLOTS`] slots, at most
/// `1 / AUTO_MAX_MOVED_SHARE_DEN` of them moved by the last upload, and at
/// most half of the camera's candidate slots visible in the last drawn
/// frame (`visible` listed out of `queried`; `0` of `0` counts as sparse).
/// Shadow views do not vote: their caster lists run denser than the
/// camera list and would bias the choice toward the linear scan.
#[must_use]
pub const fn prefers_bvh(slots: usize, moved: usize, visible: usize, queried: usize) -> bool {
    slots >= AUTO_BVH_MIN_SLOTS
        && moved * AUTO_MAX_MOVED_SHARE_DEN <= slots
        && visible * 2 <= queried
}

/// Why a draw of the shared batch drew every slot although a culling mode
/// is selected (see [`FrameCullStats::disengaged`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullDisengaged {
    /// The shared mesh reaches past the unit sphere the instance spheres
    /// bound (`Mesh::bounding_radius > 1`, e.g. `create_sphere(device, 2.0,
    /// ..)`); scale the instances instead of the mesh.
    NonUnitMesh,
    /// The GPU indirect submission drew the batch; it keeps its own camera
    /// culling.
    IndirectPath,
    /// No mirror of the live records covers the batch: no instance upload
    /// since the mode was selected, or more slots drawn than uploaded.
    Uncovered,
    /// The device cannot read the two storage buffers the listed vertex
    /// entry needs (`max_storage_buffers_in_vertex_stage < 2`, e.g. a
    /// WebGL2 or compat adapter); the mode fell back to
    /// [`FrameCulling::Off`](super::FrameCulling::Off).
    NoVertexStorage,
}

/// Per-upload report of the frame culler (see
/// [`Renderer3D::frame_cull_stats`](crate::Renderer3D::frame_cull_stats)).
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
    /// Query volumes the upload's step of the periodic audit compared
    /// against a linear scan (#337 F3); `0` on uploads outside an audit
    /// round. A failed audit shows up in
    /// [`CullSyncStats::stale_fallbacks`] of [`Self::sync`] instead.
    pub audited_volumes: usize,
    /// Why the latest shared-batch draw drew every slot; `None` once a draw
    /// was culled (and before the first draw).
    pub disengaged: Option<CullDisengaged>,
    /// Whether the BVH failed its audit even after a rebuild from the
    /// mirror, so the views fell back to the linear scan until the next
    /// [`Renderer3D::set_frame_culling`](crate::Renderer3D::set_frame_culling).
    pub bvh_quarantined: bool,
}

/// Hysteresis state of [`FrameCulling::Auto`](super::FrameCulling::Auto).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct AutoPolicy {
    /// Current choice.
    pub(super) bvh: bool,
    /// Consecutive uploads that preferred the other choice.
    streak: u32,
}

impl AutoPolicy {
    /// Feeds one upload's preference and returns the (possibly switched)
    /// choice.
    pub(super) fn feed(&mut self, prefer_bvh: bool) -> bool {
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

/// Camera list of the latest drawn frame: the only vote of
/// [`FrameCulling::Auto`](super::FrameCulling::Auto) (see [`prefers_bvh`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CameraSample {
    /// Listed camera slots.
    pub(super) visible: usize,
    /// Candidate camera slots (listed plus dropped).
    pub(super) queried: usize,
}
