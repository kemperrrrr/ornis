//! The selection of a DAG cut for one view (see the module docs of
//! `cluster_dag`).

use super::{ClusterLod, LodSphere, Point};

/// What a cut is selected for, in the mesh's object space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DagView {
    /// The eye.
    pub eye: [f32; 3],
    /// Pixels one object unit covers at distance one: the viewport height
    /// over `2 · tan(fov_y / 2)`, times the instance's scale.
    pub pixels_per_unit: f32,
    /// The largest error, in pixels, a drawn cluster may show.
    pub threshold: f32,
}

impl DagView {
    /// The error of `sphere` in pixels, measured at its point nearest the
    /// eye: `0` without error, infinite with the eye inside the sphere or
    /// an infinite error.
    #[must_use]
    pub fn projected_error(&self, sphere: &LodSphere) -> f32 {
        if sphere.error <= 0.0 {
            return 0.0;
        }
        let offset: Point = std::array::from_fn(|lane| sphere.center[lane] - self.eye[lane]);
        let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt() - sphere.radius;
        if distance <= 0.0 {
            return f32::INFINITY;
        }
        sphere.error / distance * self.pixels_per_unit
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
