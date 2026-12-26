//! Pure CPU reference of the debug primitives (#163): AABB edges, frustum
//! corners and edges, and the wire-sphere circles.
//!
//! No GPU and no renderer state: every generator is testable on its own
//! and the renderer reuses them for its built-in visualizations.

use glam::{Mat4, Vec3, Vec4};

/// Line segments of one AABB: four edges on each of its three axes.
pub const AABB_EDGES: usize = 12;
/// Line segments of one frustum: the twelve edges between its corners.
pub const FRUSTUM_EDGES: usize = 12;
/// Corners of a box or frustum.
pub const BOX_CORNERS: usize = 8;
/// Great-circle steps of the default wire sphere.
pub const SPHERE_SEGMENTS: u32 = 32;
/// Great circles of the wire sphere (one per axis plane).
pub const SPHERE_CIRCLES: usize = 3;
/// Fewest steps a wire circle is drawn with.
const MIN_CIRCLE_SEGMENTS: u32 = 3;
/// The `(cos axis, sin axis)` of each wire circle: `xy`, `yz`, `zx`.
const CIRCLE_AXES: [(usize, usize); SPHERE_CIRCLES] = [(0, 1), (1, 2), (2, 0)];

/// Corner bit of the `+x` side.
const X_BIT: usize = 1;
/// Corner bit of the `+y` side.
const Y_BIT: usize = 2;
/// Corner bit of the `+z` side (the far plane of a frustum).
const Z_BIT: usize = 4;

/// The twelve edges of the axis-aligned box `min..max`, each as
/// `[from, to]` between two corners that differ in exactly one axis.
pub fn aabb_edges(min: Vec3, max: Vec3) -> [[Vec3; 2]; AABB_EDGES] {
    let corner_at = |index: usize| {
        Vec3::new(
            if index & X_BIT == 0 { min.x } else { max.x },
            if index & Y_BIT == 0 { min.y } else { max.y },
            if index & Z_BIT == 0 { min.z } else { max.z },
        )
    };
    let mut corners = [Vec3::ZERO; BOX_CORNERS];
    for (index, corner) in corners.iter_mut().enumerate() {
        *corner = corner_at(index);
    }
    box_edges(&corners)
}

/// Draw distance used for the far face of an infinite-far frustum, metres.
const INFINITE_FAR_DRAW: f32 = 1.0e4;
/// `|w|` at or below which an unprojected corner is treated as infinite.
const INFINITE_W: f32 = 1.0e-6;

/// The eight world-space corners of the frustum of `view_proj` (NDC `x`,
/// `y` in `[-1, 1]`, depth in `[0, 1]`); `None` for a singular or
/// non-finite matrix.
pub fn frustum_corners(view_proj: &Mat4) -> Option<[Vec3; BOX_CORNERS]> {
    frustum_corners_ex(view_proj, false, false)
}

/// [`frustum_corners`] for reverse-Z and infinite-far projections.
///
/// Reverse-Z swaps the near and far NDC depths (`1` near, `0` far). An
/// infinite reverse-Z far plane unprojects `ndc.z = 0` with `w = 0`; those
/// corners are placed 10_000 metres along the near-to-eye ray instead of
/// producing `inf`/`NaN`.
pub fn frustum_corners_ex(
    view_proj: &Mat4,
    reverse_z: bool,
    infinite_far: bool,
) -> Option<[Vec3; BOX_CORNERS]> {
    let inverse = view_proj.inverse();
    if !inverse.is_finite() {
        return None;
    }
    let near_z = if reverse_z { 1.0 } else { 0.0 };
    let far_z = if reverse_z { 0.0 } else { 1.0 };
    let unproject = |x: f32, y: f32, z: f32| -> Option<Vec3> {
        let world = inverse * Vec4::new(x, y, z, 1.0);
        (world.is_finite() && world.w.abs() > INFINITE_W).then_some(world.truncate() / world.w)
    };
    let mut corners = [Vec3::ZERO; BOX_CORNERS];
    for (index, corner) in corners.iter_mut().enumerate() {
        let x = if index & X_BIT == 0 { -1.0 } else { 1.0 };
        let y = if index & Y_BIT == 0 { -1.0 } else { 1.0 };
        let far = index & Z_BIT != 0;
        let z = if far { far_z } else { near_z };
        *corner = match unproject(x, y, z) {
            Some(point) => point,
            None if far && infinite_far => {
                let near = unproject(x, y, near_z)?;
                let eye = unproject(0.0, 0.0, near_z).unwrap_or(near);
                let ray = near - eye;
                let dir = if ray.length_squared() > 0.0 {
                    ray.normalize()
                } else {
                    Vec3::NEG_Z
                };
                eye + dir * INFINITE_FAR_DRAW
            }
            None => return None,
        };
    }
    corners
        .iter()
        .all(|corner| corner.is_finite())
        .then_some(corners)
}

/// The twelve edges of a frustum from its eight corners (same corner
/// indexing as [`frustum_corners`]).
pub fn frustum_edges(corners: &[Vec3; BOX_CORNERS]) -> [[Vec3; 2]; FRUSTUM_EDGES] {
    box_edges(corners)
}

/// The line list of a wire sphere: one great circle in each of the `xy`,
/// `yz` and `zx` planes, `segments` steps each (clamped to at least 3).
pub fn sphere_edges(center: Vec3, radius: f32, segments: u32) -> Vec<[Vec3; 2]> {
    let segments = segments.max(MIN_CIRCLE_SEGMENTS);
    (0..SPHERE_CIRCLES)
        .flat_map(|circle| circle_edges(center, radius, circle, segments))
        .collect()
}

/// One wire circle as consecutive line segments.
fn circle_edges(
    center: Vec3,
    radius: f32,
    circle: usize,
    segments: u32,
) -> impl Iterator<Item = [Vec3; 2]> {
    (0..segments).map(move |step| {
        [
            circle_point(center, radius, circle, step, segments),
            circle_point(center, radius, circle, step + 1, segments),
        ]
    })
}

/// Step `step` of the `circle`-th great circle.
fn circle_point(center: Vec3, radius: f32, circle: usize, step: u32, segments: u32) -> Vec3 {
    let angle = std::f32::consts::TAU * step as f32 / segments as f32;
    let (sin, cos) = angle.sin_cos();
    let (cos_axis, sin_axis) = CIRCLE_AXES[circle];
    let mut unit = Vec3::ZERO;
    unit[cos_axis] = cos;
    unit[sin_axis] = sin;
    center + unit * radius
}

/// The twelve edges of a box over [`BOX_CORNERS`]: every pair of corners
/// differing in one bit, indexed `x` bit, `y` bit, `z` bit.
fn box_edges(corners: &[Vec3; BOX_CORNERS]) -> [[Vec3; 2]; AABB_EDGES] {
    let mut edges = [[Vec3::ZERO; 2]; AABB_EDGES];
    let mut next = 0;
    for from in 0..BOX_CORNERS {
        for bit in [X_BIT, Y_BIT, Z_BIT] {
            if from & bit == 0 {
                edges[next] = [corners[from], corners[from | bit]];
                next += 1;
            }
        }
    }
    debug_assert_eq!(next, AABB_EDGES);
    edges
}
