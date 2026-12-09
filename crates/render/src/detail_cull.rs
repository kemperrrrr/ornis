//! Distance and screen-size culling of the camera view (#233).
//!
//! [`DetailCulling`] holds two thresholds: a draw distance and the smallest
//! projected size an instance may have. [`DetailView::of`] turns them into
//! a per-view test using the view-projection the pass rasterizes with.
//! Both camera paths apply the same test:
//!
//! * the CPU frame culler drops slots from the camera list after the
//!   frustum scan
//!   ([`Renderer3D::set_detail_culling`](crate::Renderer3D::set_detail_culling));
//! * the GPU compaction kernel evaluates the same expression in the same
//!   order on the uniform [`cull_params_with_detail`](crate::cull_params_with_detail)
//!   packs.
//!
//! Frustum culling never changes a pixel. These tests remove instances
//! that would still show, so both thresholds are off by default
//! ([`DetailCulling::OFF`]). Shadow views keep every caster: a distant or
//! small instance dropped from the camera image still casts its shadow.
//!
//! The screen-size test follows the usual engine approximation. It uses the
//! eye distance `d` rather than the view depth, so the estimate does not
//! change when the camera turns. A sphere of radius `r` covers about
//! `k · r / d` of the viewport height, where `k` is the vertical projection
//! scale (`1 / tan(fov_y / 2)` for a symmetric perspective). Orthographic
//! and degenerate views have no eye and are never detail-culled.

use glam::{DVec3, Mat4, Vec3};

/// Distance and screen-size thresholds of the camera view (#233). A zero,
/// negative, or non-finite threshold is off; [`Self::OFF`] (the default)
/// keeps every instance.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DetailCulling {
    /// Largest distance from the eye to the surface of an instance's
    /// bounding sphere that is still drawn, in world units.
    pub max_distance: f32,
    /// Smallest projected diameter of an instance's bounding sphere that is
    /// still drawn, as a share of the viewport height (`0.002` is about two
    /// pixels at 1080p).
    pub min_screen_size: f32,
}

impl DetailCulling {
    /// Both thresholds off: every instance is drawn.
    pub const OFF: Self = Self {
        max_distance: 0.0,
        min_screen_size: 0.0,
    };

    /// Whether neither threshold is on.
    #[must_use]
    pub fn is_off(self) -> bool {
        [self.max_distance, self.min_screen_size]
            .map(threshold)
            .iter()
            .all(|&value| value == 0.0)
    }
}

impl DetailCulling {
    /// The thresholds spelled `spec`, as hosts read them from a CLI flag or
    /// [`crate::DETAIL_CULLING_ENV`]: `off`, `DISTANCE`, or
    /// `DISTANCE,SIZE` (`500,0.002`; an empty or `0` part switches its
    /// test off, so `,0.002` is the screen-size test alone). `None` for any
    /// other spelling.
    #[must_use]
    pub fn from_spec(spec: &str) -> Option<Self> {
        let spec = spec.trim();
        match spec.eq_ignore_ascii_case("off") {
            true => Some(Self::OFF),
            false => parse_thresholds(spec),
        }
    }
}

/// `DISTANCE[,SIZE]` of [`DetailCulling::from_spec`].
fn parse_thresholds(spec: &str) -> Option<DetailCulling> {
    let (distance, size) = spec.split_once(',').unwrap_or((spec, ""));
    Some(DetailCulling {
        max_distance: threshold_part(distance)?,
        min_screen_size: threshold_part(size)?,
    })
}

/// One part of a threshold spec: `0` when empty, else the number.
fn threshold_part(text: &str) -> Option<f32> {
    let text = text.trim();
    match text.is_empty() {
        true => Some(0.0),
        false => text.parse().ok(),
    }
}

/// `value` when it switches a threshold on (finite and positive), else `0`.
fn threshold(value: f32) -> f32 {
    match value.is_finite() && value > 0.0 {
        true => value,
        false => 0.0,
    }
}

/// [`DetailCulling`] resolved against one perspective view: the eye and the
/// two limits the sphere test compares the squared eye distance with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetailView {
    /// World-space eye of the view.
    pub(crate) eye: Vec3,
    /// [`DetailCulling::max_distance`], `0` when off.
    pub(crate) max_distance: f32,
    /// Eye distance per unit of radius below which a sphere is still large
    /// enough to draw ([`DetailCulling::min_screen_size`]), `0` when off.
    pub(crate) size_scale: f32,
}

impl DetailView {
    /// The test of `culling` in the perspective `view_proj`. Returns `None`
    /// when no threshold is on (without touching `view_proj`, so the
    /// default costs nothing per view), or when `view_proj` is
    /// orthographic or degenerate and has no eye.
    #[must_use]
    pub fn of(culling: DetailCulling, view_proj: &Mat4) -> Option<Self> {
        (!culling.is_off())
            .then(|| perspective(view_proj))
            .flatten()
            .map(|(eye, scale)| Self {
                eye,
                max_distance: threshold(culling.max_distance),
                size_scale: size_scale(scale, threshold(culling.min_screen_size)),
            })
            .filter(|view| view.max_distance > 0.0 || view.size_scale > 0.0)
    }

    /// Whether the sphere at `center` with `radius` stays drawn. It is
    /// dropped when its surface lies farther than the draw distance
    /// (`d > max_distance + r`) or when it projects smaller than the
    /// minimum screen size (`d > size_scale · r`), with `d` the eye
    /// distance compared squared. A non-finite center or radius, or a
    /// negative radius, is kept, as in
    /// [`Frustum::sphere_visible`](crate::camera::Frustum::sphere_visible).
    ///
    /// The GPU kernel evaluates the same products in the same order.
    #[must_use]
    pub fn keeps(&self, center: Vec3, radius: f32) -> bool {
        if !(center.is_finite() && radius.is_finite() && radius >= 0.0) {
            return true;
        }
        let offset = center - self.eye;
        let squared = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
        let far = self.max_distance + radius;
        let near = self.size_scale * radius;
        let beyond = self.max_distance > 0.0 && squared > far * far;
        let tiny = self.size_scale > 0.0 && squared > near * near;
        !(beyond || tiny)
    }
}

/// `DetailView::size_scale` for the vertical projection scale `scale`
/// and the [`threshold`] `min`; `0` when the threshold is off or the
/// quotient leaves `f32`.
pub(crate) fn size_scale(scale: f64, min: f32) -> f32 {
    let quotient = (scale / f64::from(min)) as f32;
    match min > 0.0 && quotient.is_finite() {
        true => quotient,
        false => 0.0,
    }
}

/// The eye and the vertical projection scale of a perspective `view_proj`,
/// computed in `f64`. Returns `None` for an orthographic view (constant
/// clip `w`) or a degenerate one.
///
/// The eye is the point whose clip `x`, `y`, and `w` are zero, so it maps
/// to `(0, 0, c, 0)`; it is the dehomogenized third column of the inverse.
/// The scale is the clip-`y` row with its component along the clip-`w`
/// row removed (so it ignores TAA jitter), divided by the length of the
/// clip-`w` row (so it ignores scale in the view matrix).
pub(crate) fn perspective(view_proj: &Mat4) -> Option<(Vec3, f64)> {
    /// Homogeneous (clip-w) row of a 4×4 view-projection matrix.
    const CLIP_W_ROW: usize = 3;
    let matrix = view_proj.as_dmat4();
    let homogeneous = matrix.inverse().z_axis;
    let eye = (homogeneous.truncate() / homogeneous.w).as_vec3();
    let w_row: DVec3 = matrix.row(CLIP_W_ROW).truncate();
    let depth = w_row.length();
    let axis = w_row / depth;
    let y_row: DVec3 = matrix.row(1).truncate();
    let scale = (y_row - axis * y_row.dot(axis)).length() / depth;
    let usable = eye.is_finite() && scale.is_finite() && scale > 0.0;
    usable.then_some((eye, scale))
}

#[cfg(test)]
mod tests;
