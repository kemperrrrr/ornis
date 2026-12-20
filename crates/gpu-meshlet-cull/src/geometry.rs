//! The meshlet's tests in pure arithmetic: its world sphere against the
//! frustum, its normal cone against the eye, its screen rectangle against
//! the pixel centres. Nothing here touches a binding, so the unit tests
//! run it on the host.

use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::ceil;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::sqrt;

use crate::{CONE_SLACK, HALF, MeshletParams, ROUNDING, SNAP_SLACK, SPHERE_SLACK};

/// Bound on `Σⱼ |mᵢⱼ|` of a model row per unit of its largest column
/// length (`√3 · √3`): a vertex `r` from the centre adds at most that times
/// the world radius to a world lane's magnitude sum.
const ROW_REACH: f32 = 3.0;
/// Lower bound of a clip `w` at or below which a point of the sphere may
/// lie at or behind the eye: the pixel test keeps such a meshlet.
const MIN_W: f32 = 1.0e-6;

/// The upper 3×4 of a model matrix, column-major: the type the LOD test
/// of `ornis-gpu-cluster-lod` takes too.
pub(crate) use ornis_gpu_cluster_lod::Model;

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
    /// Magnitude sums of the centre's `x`, `y` and `z` terms.
    pub(crate) size: (f32, f32, f32),
}

/// What the pixel test projects with: rows `x`, `y` and `w` of the vertex
/// stage's view-projection and the target's half width and height.
#[derive(Clone, Copy)]
pub(crate) struct Screen {
    /// Row of clip `x`.
    pub(crate) x: (f32, f32, f32, f32),
    /// Row of clip `y`.
    pub(crate) y: (f32, f32, f32, f32),
    /// Row of clip `w`.
    pub(crate) w: (f32, f32, f32, f32),
    /// Half the target's width and height in pixels.
    pub(crate) half: (f32, f32),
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

/// The sphere of world radius `radius` about `model · center`, grown by
/// [`SPHERE_SLACK`] and by [`ROUNDING`] times the magnitudes of the
/// centre's terms.
#[inline(always)]
fn sphere_about(model: Model, center: (f32, f32, f32), radius: f32) -> Sphere {
    let ((x, size_x), (y, size_y), (z, size_z)) = (
        row_with_bound((model.x.0, model.y.0, model.z.0, model.w.0), center),
        row_with_bound((model.x.1, model.y.1, model.z.1, model.w.1), center),
        row_with_bound((model.x.2, model.y.2, model.z.2, model.w.2), center),
    );
    Sphere {
        x,
        y,
        z,
        reach: radius + radius * SPHERE_SLACK + ROUNDING * (size_x + size_y + size_z),
        size: (size_x, size_y, size_z),
    }
}

/// The squared lengths of the model's columns.
#[inline(always)]
fn column_squares(model: Model) -> (f32, f32, f32) {
    (
        dot(model.x, model.x),
        dot(model.y, model.y),
        dot(model.z, model.z),
    )
}

/// The meshlet's sphere in the world: [`sphere_about`] `model · c`, radius
/// `r` times the largest column length (the stretch of a model without
/// shear).
#[inline(always)]
pub(crate) fn world_sphere(model: Model, bounds: Bounds) -> Sphere {
    let (xx, yy, zz) = column_squares(model);
    let scale = greater(greater(xx, yy), zz);
    sphere_about(model, bounds.center, bounds.radius * sqrt(scale))
}

/// A bound on the square of the model's largest stretch (its 3×3's largest
/// singular value), shear included: Gershgorin's bound on the largest
/// eigenvalue of the Gram matrix `Mᵀ·M` — each column's squared length
/// plus the magnitudes of its dot products with the other two. With
/// orthogonal columns that is the largest squared column length
/// ([`world_sphere`]'s scale), and it is never less: the magnitudes only
/// add to the same squared lengths.
#[inline(always)]
pub(crate) fn stretch(model: Model) -> f32 {
    let (xx, yy, zz) = column_squares(model);
    let xy = abs(dot(model.x, model.y));
    let xz = abs(dot(model.x, model.z));
    let yz = abs(dot(model.y, model.z));
    greater(greater(xx + xy + xz, yy + xy + yz), zz + xz + yz)
}

/// Clip lane `row` of the sphere's centre, how far the sphere spreads it
/// (`reach · |row.xyz|`), and the magnitude sum of the terms the vertex
/// stage sums for any point of the sphere (each world lane's magnitude
/// grown by [`ROW_REACH`] reaches).
#[inline(always)]
fn clip_lane((r0, r1, r2, r3): (f32, f32, f32, f32), sphere: Sphere) -> (f32, f32, f32) {
    let value = r0 * sphere.x + r1 * sphere.y + r2 * sphere.z + r3;
    let spread = sphere.reach * sqrt(r0 * r0 + r1 * r1 + r2 * r2);
    let grown = ROW_REACH * sphere.reach;
    let terms = abs(r0) * (sphere.size.0 + grown)
        + abs(r1) * (sphere.size.1 + grown)
        + abs(r2) * (sphere.size.2 + grown)
        + abs(r3);
    (value, spread, terms)
}

/// The pixel span `[first, last]` (`y` up) of the clip interval
/// `[low, high]` over the depths `[near, far]`, `near > 0`: the extremes of
/// `x / w` over the rectangle lie at its corners.
#[inline(always)]
fn span((low, high): (f32, f32), (near, far): (f32, f32), half: f32) -> (f32, f32) {
    let first = if low < 0.0 { low / near } else { low / far };
    let last = if high > 0.0 { high / near } else { high / far };
    (first * half + half, last * half + half)
}

/// How many pixel centres `k + 1/2` the span misses by, grown by
/// [`SNAP_SLACK`] and the rounding of its ends: positive when it holds
/// none.
#[inline(always)]
fn centre_gap((first, last): (f32, f32)) -> f32 {
    let slack = SNAP_SLACK + ROUNDING * (abs(first) + abs(last));
    ceil(first - slack - HALF) - floor(last + slack - HALF)
}

/// Positive when the sphere's screen rectangle under `screen` holds no
/// pixel centre on one axis — no point of the sphere, so no triangle of
/// the meshlet, can produce a fragment; never positive when a point of the
/// sphere may lie at or behind the eye, nor for a NaN.
///
/// Every point of the sphere lies within `reach · |row.xyz|` of the
/// centre's clip lane; on top of that each lane widens by the rounding gap
/// between this projection and the vertex stage's — [`ROUNDING`] times the
/// lanes' magnitude sums ([`clip_lane`]), `w`'s twice, as the per-triangle
/// culling bounds it — so the rectangle holds every fragment the vertex
/// stage's positions could reach.
#[inline(always)]
pub(crate) fn pixel_gap(sphere: Sphere, screen: Screen) -> f32 {
    let (x, spread_x, terms_x) = clip_lane(screen.x, sphere);
    let (y, spread_y, terms_y) = clip_lane(screen.y, sphere);
    let (w, spread_w, terms_w) = clip_lane(screen.w, sphere);
    let error = ROUNDING * (terms_x + terms_y + 2.0 * terms_w);
    let (reach_x, reach_y, reach_w) = (spread_x + error, spread_y + error, spread_w + error);
    let depths = (w - reach_w, w + reach_w);
    let columns = centre_gap(span((x - reach_x, x + reach_x), depths, screen.half.0));
    let rows = centre_gap(span((y - reach_y, y + reach_y), depths, screen.half.1));
    let gap = greater(columns, rows);
    if depths.0 > MIN_W { gap } else { 0.0 }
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

/// The world sphere of a hierarchy node's bounds (`center`, `radius` in
/// object space): [`sphere_about`] with the radius scaled by the model's
/// [`stretch`], then grown once more by [`SPHERE_SLACK`] of its reach and
/// [`ROUNDING`] times the magnitudes of its centre's terms.
///
/// A node [`sphere_outside`] drops holds only meshlets [`outside_frustum`]
/// drops, and only meshlets wholly beyond the plane in exact arithmetic:
/// - the bounds hold the sphere of every meshlet below (the assets
///   crate's invariant, checked on real DAGs by `check_bvh` in
///   `ornis-assets`' `cluster_dag/tests/bvh.rs`);
/// - the model moves a meshlet's centre from the node's by at most its
///   stretch times their distance, shear included, and the stretch is at
///   least the meshlet's own scale;
/// - the meshlet's slack covers the rounding of its own centre, and the
///   second growth the node's centre and the device's plane dot (fused
///   or reordered sums) — checked against an `f64` oracle under several
///   summation orders in `tests/node.rs`.
#[inline(always)]
pub(crate) fn node_sphere(model: Model, center: (f32, f32, f32), radius: f32) -> Sphere {
    let sphere = sphere_about(model, center, radius * sqrt(stretch(model)));
    let (size_x, size_y, size_z) = sphere.size;
    Sphere {
        reach: sphere.reach + sphere.reach * SPHERE_SLACK + ROUNDING * (size_x + size_y + size_z),
        ..sphere
    }
}

/// How far `sphere` may reach to the inner side of a plane its centre
/// lies `distance` in front of, `offset` the plane's distance term (its
/// rounding bound): negative when the sphere surely lies wholly beyond.
#[inline(always)]
pub(crate) fn plane_reach(sphere: Sphere, distance: f32, offset: f32) -> f32 {
    distance + sphere.reach + ROUNDING * abs(offset)
}

/// How far `sphere` reaches to the inner side of the nearest of the six
/// planes ([`plane_reach`]): negative when it surely lies wholly beyond
/// one. Every plane is read unconditionally and the six reaches fold into
/// one minimum: no boolean crosses a branch.
#[inline(always)]
pub(crate) fn nearest_reach(params: &Uniform<MeshletParams, 0, 0>, sphere: Sphere) -> f32 {
    let at = |distance: f32, offset: f32| plane_reach(sphere, distance, offset);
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
    )
}

/// Whether `sphere` lies wholly beyond one of the six planes
/// ([`nearest_reach`]).
#[inline(always)]
pub(crate) fn sphere_outside(params: &Uniform<MeshletParams, 0, 0>, sphere: Sphere) -> bool {
    nearest_reach(params, sphere) < 0.0
}

/// Whether the meshlet's world sphere ([`world_sphere`]) lies wholly
/// beyond one of the six planes ([`sphere_outside`]).
#[inline(always)]
pub(crate) fn outside_frustum(
    params: &Uniform<MeshletParams, 0, 0>,
    model: Model,
    bounds: Bounds,
) -> bool {
    sphere_outside(params, world_sphere(model, bounds))
}
