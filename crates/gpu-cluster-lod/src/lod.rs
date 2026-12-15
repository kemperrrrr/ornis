//! The selection test in pure arithmetic: an LOD sphere carried into the
//! world by the instance's model matrix, and how far its projected error
//! lies past the threshold. Nothing here touches a binding, so the unit
//! tests run it on the host.

use ornis_gpu_shader::sqrt;

/// The upper 3×4 of a model matrix, column-major.
#[derive(Clone, Copy)]
pub(crate) struct Model {
    /// First column (`x` axis).
    pub(crate) x: (f32, f32, f32),
    /// Second column.
    pub(crate) y: (f32, f32, f32),
    /// Third column.
    pub(crate) z: (f32, f32, f32),
    /// Translation.
    pub(crate) w: (f32, f32, f32),
}

/// One LOD sphere of a cluster in object space (see
/// `ornis_assets::cluster_dag::LodSphere`).
#[derive(Clone, Copy)]
pub(crate) struct Sphere {
    /// Centre.
    pub(crate) center: (f32, f32, f32),
    /// Radius.
    pub(crate) radius: f32,
    /// Simplification error in object units; negative for the parent of a
    /// root (no group simplified the cluster).
    pub(crate) error: f32,
}

/// The larger of two values.
#[inline(always)]
fn greater(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// `dot(a, b)` of two triples, summed left to right.
#[inline(always)]
fn dot((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> f32 {
    ax * bx + ay * by + az * bz
}

/// The largest column length of `model`: what a length in object space
/// grows to at most in the world.
#[inline(always)]
pub(crate) fn largest_scale(model: Model) -> f32 {
    let squared = greater(
        greater(dot(model.x, model.x), dot(model.y, model.y)),
        dot(model.z, model.z),
    );
    sqrt(squared)
}

/// How far the projected error of `sphere` lies past the threshold, in
/// world units of distance: `error · scale · lod_scale − distance`, where
/// `distance` is the eye's distance from the world sphere (centre
/// `model · c`, radius `r · scale`) and `lod_scale` the pixels one unit
/// covers at distance one over the threshold in pixels. Positive when the
/// error shows (the eye inside the sphere included), zero or negative when
/// it does not. A sphere without error never shows (`−1`), the parent of a
/// root always does (`1`).
///
/// `scale` is [`largest_scale`]: with a non-uniform scale the error grows
/// and the distance shrinks by the largest factor, which errs toward
/// detail. The siblings of a group and the clusters it produced read the
/// same sphere, so they get the same margin on any device: the cut stays
/// watertight whatever the rounding.
#[inline(always)]
pub(crate) fn error_margin(
    model: Model,
    sphere: Sphere,
    (eye, scale, lod_scale): ((f32, f32, f32), f32, f32),
) -> f32 {
    if sphere.error < 0.0 {
        return 1.0;
    }
    if sphere.error > 0.0 {
        let (cx, cy, cz) = sphere.center;
        let offset = (
            model.x.0 * cx + model.y.0 * cy + model.z.0 * cz + model.w.0 - eye.0,
            model.x.1 * cx + model.y.1 * cy + model.z.1 * cz + model.w.1 - eye.1,
            model.x.2 * cx + model.y.2 * cy + model.z.2 * cz + model.w.2 - eye.2,
        );
        let distance = sqrt(dot(offset, offset)) - sphere.radius * scale;
        return sphere.error * scale * lod_scale - distance;
    }
    -1.0
}
