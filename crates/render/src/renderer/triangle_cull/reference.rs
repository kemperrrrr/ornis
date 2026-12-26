//! CPU reference of the `ornis-gpu-triangle-cull` kernel (#235): the same
//! tests, in the same order and with the same slack and rounding bounds,
//! over one draw's level. The device gate checks the kernel's verdicts
//! against it.

use glam::{Mat4, Vec2, Vec3, Vec4, Vec4Swizzles};

use super::BACKFACE;

/// Slack in pixels of every screen test (`SNAP_SLACK` of the kernel).
pub(super) const SNAP_SLACK: f32 = 0.0625;
/// Rounding bound per unit of the terms' magnitudes (`ROUNDING`).
pub(super) const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Second-order term of the area slack (`CROSS_SLACK` of the kernel).
const CROSS_SLACK: f32 = 8.0;
/// Near-plane slack relative to `|w|` (`DEPTH_SLACK` of the kernel).
pub(super) const DEPTH_SLACK: f32 = 1.0 / 1024.0;
/// `w − error` at or below which the screen tests keep a triangle
/// (`MIN_W`).
pub(super) const MIN_W: f32 = 1.0e-6;
/// One half: NDC to pixels, and the pixel-centre offset.
const HALF: f32 = 0.5;
/// Indices of one triangle.
const TRIANGLE: usize = 3;

/// A projected vertex: its clip position and the bound on its rounding
/// gap (`Clip::error` of the kernel).
#[derive(Clone, Copy)]
struct Projected {
    /// Clip position.
    clip: Vec4,
    /// Rounding bound in clip units.
    error: f32,
}

/// One clip plane of the frustum test: the signed distance of a vertex
/// from it (negative outside) under the guard band.
type Plane = fn(Vec4, Vec2) -> f32;

/// The five planes the kernel tests: left, right, bottom, top, near.
const PLANES: [Plane; 5] = [
    |c, guard| c.x + c.w * guard.x,
    |c, guard| c.w * guard.x - c.x,
    |c, guard| c.y + c.w * guard.y,
    |c, guard| c.w * guard.y - c.y,
    |c, _| c.z + c.w.abs() * DEPTH_SLACK,
];

/// `local` under `model` and `view_proj`, with the kernel's rounding
/// bound: `ROUNDING · (|x| + |y| + |z| + 2·|w|)` of
/// `|view_proj| · (|model| · |local|)`.
fn project(local: Vec3, (model, view_proj): (Mat4, Mat4)) -> Projected {
    let world = model * local.extend(1.0);
    let spread = model.abs() * local.abs().extend(1.0);
    let terms = view_proj.abs() * spread.xyz().extend(1.0);
    Projected {
        clip: view_proj * world.xyz().extend(1.0),
        error: ROUNDING * (terms.x + terms.y + terms.z + 2.0 * terms.w),
    }
}

/// Whether all three vertices lie beyond one plane, each widened by its
/// vertex's rounding bound. Reverse-Z near is `w − z`.
fn outside_frustum(vertices: [Projected; TRIANGLE], guard: Vec2, reverse_z: bool) -> bool {
    let beyond = |plane: Plane| {
        vertices
            .iter()
            .all(|vertex| plane(vertex.clip, guard) + vertex.error < 0.0)
    };
    if PLANES[..4].iter().copied().any(beyond) {
        return true;
    }
    vertices.iter().all(|vertex| {
        let clip = vertex.clip;
        let near = if reverse_z { clip.w - clip.z } else { clip.z };
        near + clip.w.abs() * DEPTH_SLACK + vertex.error < 0.0
    })
}

/// Whether the triangle faces away by more than the per-axis slack
/// `slack` (`back_facing` of the kernel).
fn back_facing([a, b, c]: [Vec2; TRIANGLE], slack: Vec2) -> bool {
    let (ab, ac) = (b - a, c - a);
    let area = ab.x * ac.y - ab.y * ac.x;
    let first =
        2.0 * slack.y * (ab.x.abs() + ac.x.abs()) + 2.0 * slack.x * (ab.y.abs() + ac.y.abs());
    area + first + CROSS_SLACK * slack.x * slack.y < 0.0
}

/// Whether the triangle `indices` with projected vertices `vertices`
/// survives in a `size` target of `samples` samples per pixel — the
/// kernel's verdict.
fn survives(
    indices: [u32; TRIANGLE],
    vertices: [Projected; TRIANGLE],
    (size, samples): ((u32, u32), u32),
    reverse_z: bool,
) -> bool {
    let [i0, i1, i2] = indices;
    if i0 == i1 || i1 == i2 || i0 == i2 {
        return false;
    }
    let size = Vec2::new(size.0 as f32, size.1 as f32);
    let guard = Vec2::ONE + 2.0 * SNAP_SLACK / size;
    if outside_frustum(vertices, guard, reverse_z) {
        return false;
    }
    if vertices
        .iter()
        .any(|vertex| vertex.clip.w - vertex.error <= MIN_W)
    {
        return true;
    }
    let half = size * HALF;
    let pixels = vertices.map(|vertex| {
        let ndc = vertex.clip.xy() / vertex.clip.w;
        let spread = vertex.error / (vertex.clip.w - vertex.error);
        (ndc * half + half, spread * (Vec2::ONE + ndc.abs()) * half)
    });
    let [a, b, c] = pixels.map(|(pixel, _)| pixel);
    let [ea, eb, ec] = pixels.map(|(_, error)| error);
    let slack = Vec2::splat(SNAP_SLACK) + ea.max(eb).max(ec);
    if BACKFACE != 0 && back_facing([a, b, c], slack) {
        return false;
    }
    if samples != 1 {
        return true;
    }
    let low = (a.min(b).min(c) - slack - HALF).ceil();
    let high = (a.max(b).max(c) + slack - HALF).floor();
    !low.cmpgt(high).any()
}

/// The kernel's verdict for every triangle of `indices` (one level's index
/// range, raw indices into `positions` after `base_vertex`): `true` keeps
/// the triangle. `model` and `view_proj` place the draw as the g-buffer
/// does; `target` is the target's size and sample count.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
pub fn triangle_cull_reference(
    (positions, base_vertex): (&[[f32; 3]], u32),
    indices: &[u32],
    transforms: (Mat4, Mat4),
    target: ((u32, u32), u32),
) -> Vec<bool> {
    let vertex = |index: u32| {
        let local = Vec3::from_array(positions[(index + base_vertex) as usize]);
        project(local, transforms)
    };
    indices
        .chunks_exact(TRIANGLE)
        .map(|triangle| {
            let triangle = [triangle[0], triangle[1], triangle[2]];
            survives(triangle, triangle.map(vertex), target, false)
        })
        .collect()
}
