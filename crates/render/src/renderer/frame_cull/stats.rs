//! Report of the frame culler: [`FrameCullStats`] and the reasons culling
//! stays disengaged.

use crate::cull_bvh::CullSyncStats;
use crate::lod::MAX_LOD_LEVELS;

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

/// Visible and dropped shared-batch slots of one kind of view (#241).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewCullCounts {
    /// Views of this kind culled since the upload.
    pub views: usize,
    /// Slots listed across those views.
    pub listed: usize,
    /// Slots dropped across those views.
    pub culled: usize,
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
    /// The camera views among [`Self::views`] (the g-buffer list, which the
    /// forward pass reuses): their `culled` holds the frustum drops plus
    /// [`Self::detail_culled`] (#241).
    pub camera: ViewCullCounts,
    /// The shadow views among [`Self::views`] (2D layers, CSM cascades,
    /// cube faces, atlas tiles), culled by the frustum test alone (#241).
    pub shadow: ViewCullCounts,
    /// Slots of the camera list the distance and screen-size test dropped
    /// after the frustum scan (#233), included in [`Self::culled`].
    pub detail_culled: usize,
    /// Camera-listed slots per mesh level (#126), finest first; all zero
    /// while the camera list is not split
    /// ([`Renderer3D::set_lod_selection`](crate::Renderer3D::set_lod_selection)).
    pub lod_listed: [usize; MAX_LOD_LEVELS],
    /// Caster-listed slots per mesh level across the shadow views (#373),
    /// finest first: the [`ShadowLod`](crate::ShadowLod) level of each
    /// caster's camera level; all zero while the caster lists draw level
    /// 0 ([`Renderer3D::set_shadow_lod`](crate::Renderer3D::set_shadow_lod)).
    pub shadow_lod_listed: [usize; MAX_LOD_LEVELS],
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

/// Adds one view with its `listed` and `culled` slots to the counters
/// `(views, kept, dropped)`.
fn tally(
    (views, kept, dropped): (&mut usize, &mut usize, &mut usize),
    listed: usize,
    culled: usize,
) {
    *views += 1;
    *kept += listed;
    *dropped += culled;
}

impl FrameCullStats {
    /// Counts one listed view, a `camera` view or a shadow view, with its
    /// `listed` and `culled` slots: in the totals and in its kind (#241).
    pub(crate) fn count_view(&mut self, camera: bool, listed: usize, culled: usize) {
        let kind = self.kind_mut(camera);
        tally(
            (&mut kind.views, &mut kind.listed, &mut kind.culled),
            listed,
            culled,
        );
        tally(
            (&mut self.views, &mut self.listed, &mut self.culled),
            listed,
            culled,
        );
    }

    /// The counters of the `camera` views or of the shadow views.
    fn kind_mut(&mut self, camera: bool) -> &mut ViewCullCounts {
        match camera {
            true => &mut self.camera,
            false => &mut self.shadow,
        }
    }
}

/// Adds the per-level `counts` of a split list (#126, #373) to the
/// [`FrameCullStats::lod_listed`] or [`FrameCullStats::shadow_lod_listed`]
/// tally `listed`.
pub(crate) fn count_levels(
    listed: &mut [usize; MAX_LOD_LEVELS],
    counts: Option<[u32; MAX_LOD_LEVELS]>,
) {
    for (listed, count) in listed.iter_mut().zip(counts.unwrap_or_default()) {
        *listed += count as usize;
    }
}
