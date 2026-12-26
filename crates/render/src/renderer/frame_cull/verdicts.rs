//! Per-slot verdicts of the culling view and the published shadow views,
//! for the culling debug overlay (#241).
//!
//! The verdicts reuse the predicates the lists are built with — the padded
//! [`Frustum`] of [`FrameCull::list_view`] and the camera's [`DetailView`]
//! — over the mirrored spheres, so the overlay shows what the culler drops
//! (the GPU compaction runs the same tests, pinned by the parity gates).

use glam::{Mat4, Vec3};

use super::{FrameCull, PLANE_ERR_ULPS};
use crate::camera::Frustum;
use crate::detail_cull::DetailView;

/// Why a slot is (or is not) in the camera list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Inside the frustum and kept by the distance and screen-size test.
    Visible,
    /// Outside the frustum.
    Frustum,
    /// Inside the frustum, dropped by the distance or screen-size test.
    Detail,
}

/// Color of a kept slot in the debug overlays.
const VISIBLE_COLOR: [f32; 4] = [0.1, 1.0, 0.2, 1.0];
/// Color of a slot outside the frustum.
const FRUSTUM_COLOR: [f32; 4] = [1.0, 0.15, 0.1, 1.0];
/// Color of a slot dropped by the detail test.
const DETAIL_COLOR: [f32; 4] = [1.0, 0.85, 0.1, 1.0];

impl Verdict {
    /// Linear RGBA of the verdict in the debug overlays (culling spheres
    /// and culled/visible AABBs share it).
    pub(crate) fn color(self) -> [f32; 4] {
        match self {
            Self::Visible => VISIBLE_COLOR,
            Self::Frustum => FRUSTUM_COLOR,
            Self::Detail => DETAIL_COLOR,
        }
    }
}

impl FrameCull {
    /// Calls `each` with the sphere and the [`Verdict`] of every mirrored
    /// shared-batch slot under the camera `view_proj`; nothing while no
    /// mirror covers the live records ([`super::FrameCulling::Off`]).
    ///
    /// The shared batch is the slots the camera views of this upload
    /// listed from; before any camera view (the GPU compaction lists on the
    /// device) every mirrored record counts, custom entries included.
    pub(crate) fn verdicts(&self, view_proj: &Mat4, mut each: impl FnMut((Vec3, f32), Verdict)) {
        if !self.mirrored {
            return;
        }
        let camera = &self.stats.camera;
        let limit = (camera.listed + camera.culled)
            .checked_div(camera.views)
            .unwrap_or(self.spheres.len());
        let frustum = if self.reverse_z {
            Frustum::from_view_proj_reverse_z_padded(view_proj, PLANE_ERR_ULPS)
        } else {
            Frustum::from_view_proj_padded(view_proj, PLANE_ERR_ULPS)
        };
        let detail = DetailView::of(self.detail, view_proj);
        for &(center, radius) in self.spheres.iter().take(limit) {
            each(
                (center, radius),
                verdict(&frustum, detail, (center, radius)),
            );
        }
    }

    /// The shadow views published last: the 2D layers, then the cascades
    /// (point-light cube faces are left out: six per light cover every
    /// direction and would hide the rest of the overlay).
    pub(crate) fn shadow_views(&self) -> Vec<Mat4> {
        let vps = &self.shadow.vps;
        vps.layers.iter().chain(&vps.cascades).copied().collect()
    }
}

/// The verdict of one sphere: the frustum first, then the detail test.
fn verdict(
    frustum: &Frustum,
    detail: Option<DetailView>,
    (center, radius): (Vec3, f32),
) -> Verdict {
    if !frustum.sphere_visible(center, radius) {
        return Verdict::Frustum;
    }
    match detail {
        Some(detail) if !detail.keeps(center, radius) => Verdict::Detail,
        _ => Verdict::Visible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 90° perspective down `-z` from the origin, 0.1–100 m.
    fn camera() -> Mat4 {
        let view = glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective(
            std::f32::consts::FRAC_PI_2,
            1.0,
            0.1,
            100.0,
        );
        proj * view
    }

    #[test]
    fn a_sphere_is_visible_outside_the_frustum_or_dropped_by_detail() {
        let view_proj = camera();
        let frustum = Frustum::from_view_proj_padded(&view_proj, PLANE_ERR_ULPS);
        let detail = DetailView::of(
            crate::detail_cull::DetailCulling {
                max_distance: 50.0,
                min_screen_size: 0.0,
            },
            &view_proj,
        );
        let ahead = (Vec3::new(0.0, 0.0, -10.0), 1.0);
        let behind = (Vec3::new(0.0, 0.0, 10.0), 1.0);
        let far = (Vec3::new(0.0, 0.0, -80.0), 1.0);
        assert_eq!(verdict(&frustum, detail, ahead), Verdict::Visible);
        assert_eq!(verdict(&frustum, detail, behind), Verdict::Frustum);
        assert_eq!(verdict(&frustum, detail, far), Verdict::Detail);
        assert_eq!(verdict(&frustum, None, far), Verdict::Visible);
    }
}
