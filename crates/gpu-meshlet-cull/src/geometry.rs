//! The meshlet's tests in pure arithmetic: its world sphere against the
//! frustum, its normal cone against the eye. Nothing here touches a
//! binding, so the unit tests run it on the host.

use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::sqrt;

use crate::{CONE_SLACK, MeshletParams, ROUNDING, SPHERE_SLACK};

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

/// A meshlet's bounds in object space.
#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    /// Sphere centre.
    pub(crate) center: (f32, f32, f32),
    /// Sphere radius.
    pub(crate) radius: f32,
    /// Normal cone axis.
    pub(crate) axis: (f32, f32, f32),
    /// Cone cutoff (`1` disables the test).
    pub(crate) cutoff: f32,
}

/// A world-space sphere grown by its rounding bound.
#[derive(Clone, Copy)]
pub(crate) struct Sphere {
    /// Centre `x`.
    pub(crate) x: f32,
    /// Centre `y`.
    pub(crate) y: f32,
    /// Centre `z`.
    pub(crate) z: f32,
    /// Radius plus slack: the distance beyond a plane past which the
    /// sphere surely lies outside.
    pub(crate) reach: f32,
}

/// The larger of two values.
#[inline(always)]
fn greater(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// The smaller of two values.
#[inline(always)]
fn lesser(a: f32, b: f32) -> f32 {
    if b < a { b } else { a }
}

/// `dot(a, b)` of two triples, summed left to right.
#[inline(always)]
fn dot((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> f32 {
    ax * bx + ay * by + az * bz
}

/// `a × b`.
#[inline(always)]
fn cross((ax, ay, az): (f32, f32, f32), (bx, by, bz): (f32, f32, f32)) -> (f32, f32, f32) {
    (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx)
}

/// Row `(rx, ry, rz, rw)` of the model matrix applied to `point`, and the
/// sum of the terms' magnitudes.
#[inline(always)]
fn row_with_bound(
    (rx, ry, rz, rw): (f32, f32, f32, f32),
    (px, py, pz): (f32, f32, f32),
) -> (f32, f32) {
    let (a, b, c) = (rx * px, ry * py, rz * pz);
    (a + b + c + rw, abs(a) + abs(b) + abs(c) + abs(rw))
}

/// The meshlet's sphere in the world: centre `model · c`, radius `r`
/// times the largest column length, grown by [`SPHERE_SLACK`] and by
/// [`ROUNDING`] times the magnitudes of the centre's terms.
#[inline(always)]
pub(crate) fn world_sphere(model: Model, bounds: Bounds) -> Sphere {
    let ((x, size_x), (y, size_y), (z, size_z)) = (
        row_with_bound((model.x.0, model.y.0, model.z.0, model.w.0), bounds.center),
        row_with_bound((model.x.1, model.y.1, model.z.1, model.w.1), bounds.center),
        row_with_bound((model.x.2, model.y.2, model.z.2, model.w.2), bounds.center),
    );
    let scale = greater(
        greater(dot(model.x, model.x), dot(model.y, model.y)),
        dot(model.z, model.z),
    );
    let radius = bounds.radius * sqrt(scale);
    Sphere {
        x,
        y,
        z,
        reach: radius + radius * SPHERE_SLACK + ROUNDING * (size_x + size_y + size_z),
    }
}

/// How far the eye `eye` sees past the meshlet's normal cone: positive when
/// every triangle faces away by more than the margin, never positive for a
/// mirrored or singular model (whose winding the rasterizer sees flipped)
/// nor for a NaN.
///
/// The eye moves into object space through the inverse of the model's
/// upper 3×3 — the cofactor rows over the determinant — where the cone is
/// exact under any affine model.
#[inline(always)]
pub(crate) fn cone_margin(model: Model, bounds: Bounds, eye: (f32, f32, f32)) -> f32 {
    let from = (eye.0 - model.w.0, eye.1 - model.w.1, eye.2 - model.w.2);
    let (row_x, row_y, row_z) = (
        cross(model.y, model.z),
        cross(model.z, model.x),
        cross(model.x, model.y),
    );
    let determinant = dot(model.x, row_x);
    let upright = if determinant > 0.0 { 1.0 } else { 0.0 };
    // A mirrored or singular model scales the eye to the origin: finite
    // values, which the gate below then zeroes.
    let scale = upright / greater(determinant, f32::MIN_POSITIVE);
    let to_centre = (
        bounds.center.0 - dot(row_x, from) * scale,
        bounds.center.1 - dot(row_y, from) * scale,
        bounds.center.2 - dot(row_z, from) * scale,
    );
    let distance = sqrt(dot(to_centre, to_centre));
    let along = dot(to_centre, bounds.axis);
    let needed = bounds.cutoff * distance + bounds.radius;
    let margin = along - needed - CONE_SLACK * (distance + bounds.radius);
    lesser(margin * upright, margin)
}

/// Fields of the six frustum planes, in the host's order.
const LEFT: usize = 0;
/// See [`LEFT`].
const RIGHT: usize = 1;
/// See [`LEFT`].
const BOTTOM: usize = 2;
/// See [`LEFT`].
const TOP: usize = 3;
/// See [`LEFT`].
const NEAR: usize = 4;
/// See [`LEFT`].
const FAR: usize = 5;
/// Lane of a plane's distance term.
const W: usize = 3;

/// Whether the meshlet's world sphere ([`world_sphere`]) lies wholly
/// beyond one of the six planes. Every plane is read unconditionally and
/// the six distances fold into one minimum: no boolean crosses a branch.
#[inline(always)]
pub(crate) fn outside_frustum(
    params: &Uniform<MeshletParams, 0, 0>,
    model: Model,
    bounds: Bounds,
) -> bool {
    let sphere = world_sphere(model, bounds);
    let at = |distance: f32, offset: f32| distance + sphere.reach + ROUNDING * abs(offset);
    let (x, y, z) = (sphere.x, sphere.y, sphere.z);
    let left = at(
        params.plane_distance::<LEFT>(x, y, z),
        params.vec4_lane::<LEFT, W>(),
    );
    let right = at(
        params.plane_distance::<RIGHT>(x, y, z),
        params.vec4_lane::<RIGHT, W>(),
    );
    let bottom = at(
        params.plane_distance::<BOTTOM>(x, y, z),
        params.vec4_lane::<BOTTOM, W>(),
    );
    let top = at(
        params.plane_distance::<TOP>(x, y, z),
        params.vec4_lane::<TOP, W>(),
    );
    let near = at(
        params.plane_distance::<NEAR>(x, y, z),
        params.vec4_lane::<NEAR, W>(),
    );
    let far = at(
        params.plane_distance::<FAR>(x, y, z),
        params.vec4_lane::<FAR, W>(),
    );
    lesser(
        lesser(lesser(left, right), lesser(bottom, top)),
        lesser(near, far),
    ) < 0.0
}
