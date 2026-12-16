//! The selection of a DAG cut for one view (see the module docs of
//! `cluster_dag`).

use super::{ClusterLod, LodSphere, Point};

/// Lean of [`DagView::may_show`] toward showing, per unit of the
/// magnitudes its margin sums (`2⁻¹⁶`): far above the rounding of
/// [`DagView::projected_error`] in `f32` and of the merged spheres of the
/// hierarchy.
const SHOW_BAND: f64 = 1.0 / 65_536.0;

/// What a cut is selected for, in the mesh's object space.
///
/// Assumes a perspective projection and an instance scaled uniformly:
/// with the eye in object space a uniform scale cancels out (the error and
/// the distance grow alike). With a non-uniform scale, multiply
/// [`Self::pixels_per_unit`] by its largest factor over its smallest to
/// err toward detail; the GPU selection (`ornis-gpu-cluster-lod`) works in
/// the world instead, with the largest factor on both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DagView {
    /// The eye.
    pub eye: [f32; 3],
    /// Pixels one unit covers at distance one: the viewport height over
    /// `2 · tan(fov_y / 2)`. Positive and finite.
    pub pixels_per_unit: f32,
    /// The largest error, in pixels, a drawn cluster may show.
    pub threshold: f32,
}

impl DagView {
    /// The error of `sphere` in pixels, measured at its point nearest the
    /// eye: `0` without error, infinite with the eye inside the sphere or
    /// an infinite error (a root's parent, whatever the view: a root is
    /// always drawn when its own error passes).
    #[must_use]
    pub fn projected_error(&self, sphere: &LodSphere) -> f32 {
        debug_assert!(
            self.pixels_per_unit.is_finite() && self.pixels_per_unit > 0.0,
            "pixels_per_unit {}",
            self.pixels_per_unit
        );
        if sphere.error <= 0.0 {
            return 0.0;
        }
        if sphere.error.is_infinite() {
            return f32::INFINITY;
        }
        let offset: Point = std::array::from_fn(|lane| sphere.center[lane] - self.eye[lane]);
        let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt() - sphere.radius;
        if distance <= 0.0 {
            return f32::INFINITY;
        }
        sphere.error / distance * self.pixels_per_unit
    }

    /// Whether the error of `sphere` may show: `false` only when it surely
    /// does not, so a hierarchy node it bounds can be skipped (see
    /// `cluster_dag::bvh`).
    ///
    /// The test of [`Self::projected_error`] as a margin in `f64`, `error ·
    /// pixels_per_unit − threshold · (distance − radius)`, leaning toward
    /// showing by `SHOW_BAND` (`2⁻¹⁶`) of the magnitudes it sums: any sphere
    /// inside `sphere` with at most its error whose projected error passes
    /// the threshold shows here too, rounding included. An infinite error
    /// always shows, and so does everything under a threshold that is
    /// negative or NaN (no cut to skip toward).
    #[must_use]
    pub fn may_show(&self, sphere: &LodSphere) -> bool {
        let threshold = f64::from(self.threshold);
        if sphere.error.is_infinite() || threshold.is_nan() || threshold < 0.0 {
            return true;
        }
        let wide = |lane: usize| {
            let (center, eye) = (sphere.center[lane], self.eye[lane]);
            let offset = f64::from(center) - f64::from(eye);
            (
                offset * offset,
                f64::from(center.abs()) + f64::from(eye.abs()),
            )
        };
        let lanes = [0, 1, 2].map(wide);
        let length = lanes.iter().map(|(squared, _)| squared).sum::<f64>().sqrt();
        let magnitudes = lanes.iter().map(|(_, magnitude)| magnitude).sum::<f64>();
        let radius = f64::from(sphere.radius);
        let reach = f64::from(sphere.error) * f64::from(self.pixels_per_unit);
        let terms = reach + threshold * (length + radius + magnitudes);
        reach - threshold * (length - radius) + SHOW_BAND * terms > 0.0
    }

    /// Whether the view draws the cluster of `lod`: its own error is within
    /// the threshold and its parent's is not.
    #[must_use]
    pub fn draws(&self, lod: &ClusterLod) -> bool {
        let own = self.projected_error(&lod.own);
        let parent = self.projected_error(&lod.parent);
        own <= self.threshold && parent > self.threshold
    }
}
