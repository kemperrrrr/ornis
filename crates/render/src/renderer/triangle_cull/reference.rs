//! CPU reference of the `ornis-gpu-triangle-cull` kernel (#235): the same
//! tests, in the same order and with the same slack, over one draw's
//! level. The device gate checks the kernel's verdicts against it.

use glam::{Mat4, Vec2, Vec3, Vec4, Vec4Swizzles};

/// Slack in pixels of every screen test (`SNAP_SLACK` of the kernel).
pub(super) const SNAP_SLACK: f32 = 0.0625;
/// The slack's second-order area term (`AREA_SLACK` of the kernel).
pub(super) const AREA_SLACK: f32 = 4.0 * SNAP_SLACK * SNAP_SLACK;
/// Near-plane slack relative to `|w|` (`DEPTH_SLACK` of the kernel).
pub(super) const DEPTH_SLACK: f32 = 1.0 / 1024.0;
/// `w` at or below which the screen tests keep a triangle (`MIN_W`).
pub(super) const MIN_W: f32 = 1.0e-6;
/// One half: NDC to pixels, and the pixel-centre offset.
const HALF: f32 = 0.5;
/// Indices of one triangle.
const TRIANGLE: usize = 3;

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

/// Whether the triangle `indices` with clip positions `clips` survives in a
/// `size` target of `samples` samples per pixel — the kernel's verdict.
fn survives(
    indices: [u32; TRIANGLE],
    clips: [Vec4; TRIANGLE],
    (size, samples): ((u32, u32), u32),
) -> bool {
    let [i0, i1, i2] = indices;
    if i0 == i1 || i1 == i2 || i0 == i2 {
        return false;
    }
    let size = Vec2::new(size.0 as f32, size.1 as f32);
    let guard = Vec2::ONE + 2.0 * SNAP_SLACK / size;
    let beyond = |plane: Plane| clips.iter().all(|&clip| plane(clip, guard) < 0.0);
    if PLANES.into_iter().any(beyond) {
        return false;
    }
    if clips.iter().any(|clip| clip.w <= MIN_W) {
        return true;
    }
    let half = size * HALF;
    let [a, b, c] = clips.map(|clip| clip.xy() / clip.w * half + half);
    let (ab, ac) = (b - a, c - a);
    let area = ab.x * ac.y - ab.y * ac.x;
    let extent = ab.abs().element_sum() + ac.abs().element_sum();
    if area + 2.0 * SNAP_SLACK * extent + AREA_SLACK < 0.0 {
        return false;
    }
    if samples != 1 {
        return true;
    }
    let low = (a.min(b).min(c) - SNAP_SLACK - HALF).ceil();
    let high = (a.max(b).max(c) + SNAP_SLACK - HALF).floor();
    !low.cmpgt(high).any()
}

/// The kernel's verdict for every triangle of `indices` (one level's index
/// range, raw indices into `positions` after `base_vertex`): `true` keeps
/// the triangle. `model` and `view_proj` place the draw as the g-buffer
/// does; `target` is the target's size and sample count.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
// qual:api — external consumer is the triangle-cull device gate (separate crate root).
#[doc(hidden)]
pub fn triangle_cull_reference(
    (positions, base_vertex): (&[[f32; 3]], u32),
    indices: &[u32],
    (model, view_proj): (Mat4, Mat4),
    target: ((u32, u32), u32),
) -> Vec<bool> {
    let clip = |index: u32| {
        let local = Vec3::from_array(positions[(index + base_vertex) as usize]);
        view_proj * (model * local.extend(1.0))
    };
    indices
        .chunks_exact(TRIANGLE)
        .map(|triangle| {
            let triangle = [triangle[0], triangle[1], triangle[2]];
            survives(triangle, triangle.map(clip), target)
        })
        .collect()
}
