//! The LOD test of the kernel's pair test (#385): the verdict of
//! `ornis-gpu-cluster-lod` on a cluster of a DAG for one instance, summed
//! in the same order and leaning toward keeping like it, with a band for
//! the ties.

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::{ClusterLod, LodSphere};

use super::KEEP_BAND;

/// The view an LOD cut is taken for (`LodView` of the kernel).
#[derive(Clone, Copy)]
pub(super) struct LodView {
    /// World-space eye.
    pub(super) eye: Vec3,
    /// The pixels one world unit covers at distance one over the
    /// threshold in pixels.
    pub(super) lod_scale: f32,
}

/// How far the projected error of `sphere` lies past the threshold under
/// `model` for `view`, with the model's largest `scale`, leaning `lean`
/// toward showing (`error_margin` of the kernel): `reach · (1 + lean) −
/// distance + lean · rest`, `rest` the magnitude of every other term the
/// margin sums. The reach leans as a factor so an infinite one (a LOD
/// scale past `f32`) stays infinite instead of turning NaN. The parent of
/// a root (an infinite error, `-1` on the GPU) always shows, a sphere
/// without error never does.
fn margin(model: &Mat4, sphere: &LodSphere, view: LodView, scale: f32, lean: f32) -> f32 {
    let LodView { eye, lod_scale } = view;
    if sphere.error == f32::INFINITY {
        return 1.0;
    }
    if sphere.error.is_nan() || sphere.error <= 0.0 {
        return -1.0;
    }
    let [cx, cy, cz] = sphere.center;
    let row = |axis: usize| {
        let terms = [
            model.x_axis[axis] * cx,
            model.y_axis[axis] * cy,
            model.z_axis[axis] * cz,
            model.w_axis[axis],
        ];
        let size = terms.iter().map(|term| term.abs()).sum::<f32>() + eye[axis].abs();
        // Summed left to right, the eye last, like the kernel.
        (terms.iter().sum::<f32>() - eye[axis], size)
    };
    let ((x, size_x), (y, size_y), (z, size_z)) = (row(0), row(1), row(2));
    // qual:allow(dry, fragment) reason: "the CPU mirror of the kernel's `error_margin`: the same sums in the same order, so the gates compare the verdicts exactly"
    let length = (x * x + y * y + z * z).sqrt();
    let radius = sphere.radius * scale;
    let reach = sphere.error * scale * lod_scale;
    let rest = length + radius + size_x + size_y + size_z;
    reach * (1.0 + lean) - (length - radius) + lean * rest
}

/// Whether the instance placed by `model` draws the cluster of `lod` for
/// `view` (`cut_miss` of the kernel is `0`): its own error does not show,
/// its parent's does. Both tests lean toward keeping by the kernel's
/// [`KEEP_BAND`] plus `band`: a positive `band` moves them further toward
/// keeping (the own error shows later, the parent's earlier), a negative
/// one toward dropping, by that share of the magnitudes each margin sums.
pub(super) fn draws(model: &Mat4, lod: &ClusterLod, view: LodView, band: f32) -> bool {
    let scale = model
        .x_axis
        .truncate()
        .length_squared()
        .max(model.y_axis.truncate().length_squared())
        .max(model.z_axis.truncate().length_squared())
        .sqrt();
    let lean = KEEP_BAND + band;
    let own_shows = margin(model, &lod.own, view, scale, -lean) > 0.0;
    let parent_shows = margin(model, &lod.parent, view, scale, lean) > 0.0;
    !own_shows && parent_shows
}

#[cfg(test)]
mod tests;
