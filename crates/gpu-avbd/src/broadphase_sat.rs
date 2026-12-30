//! OBB/OBB SAT and sphere-OBB/sphere-sphere distance queries for GPU broadphase.

use ornis_gpu_shader::{ReadWrite, Storage, length3};

use super::geom::{
    abs_v, feature_distance, norm_or, point_obb_closest, q_apply, q_axis, q_conj, signum, v_add,
    v_cross, v_dot, v_len2, v_neg, v_scale, v_sub,
};
use super::{DEGENERATE_EPS, FACE_AXIS_EPS};

// qual:allow(complexity, magic_numbers) reason: "axis and projection lanes of one SAT axis contribution"
#[allow(clippy::too_many_arguments)]
pub(super) fn sat_axis(
    n: [f32; 3],
    delta: [f32; 3],
    aa0: [f32; 3],
    aa1: [f32; 3],
    aa2: [f32; 3],
    bb0: [f32; 3],
    bb1: [f32; 3],
    bb2: [f32; 3],
    ha: [f32; 3],
    hb: [f32; 3],
    out: &Storage<f32, 0, 6, ReadWrite>,
    base: u32,
) {
    let ea =
        ha[0] * abs_v(v_dot(n, aa0)) + ha[1] * abs_v(v_dot(n, aa1)) + ha[2] * abs_v(v_dot(n, aa2));
    let eb =
        hb[0] * abs_v(v_dot(n, bb0)) + hb[1] * abs_v(v_dot(n, bb1)) + hb[2] * abs_v(v_dot(n, bb2));
    let proj = v_dot(delta, n);
    let gap = abs_v(proj) - ea - eb;
    if gap > out.load(base) {
        let axis = if proj >= 0.0 { n } else { v_neg(n) };
        out.store(base, gap);
        out.store(base + 1u32, axis[0]);
        out.store(base + 2u32, axis[1]);
        out.store(base + 3u32, axis[2]);
    }
}

/// OBB-OBB SAT separating gap (CPU `separating_axis`), or signed gap alone.
#[allow(clippy::too_many_arguments)]
// qual:allow(complexity, magic_numbers) reason: "candidate axis indices and record offsets of the SAT query"
pub(super) fn separating_axis(
    out: &Storage<f32, 0, 6, ReadWrite>,
    base: u32,
    a_pos: [f32; 3],
    a_rot: [f32; 4],
    ha: [f32; 3],
    b_pos: [f32; 3],
    b_rot: [f32; 4],
    hb: [f32; 3],
) -> (f32, [f32; 3]) {
    let aa0 = q_axis(a_rot, 0u32);
    let aa1 = q_axis(a_rot, 1u32);
    let aa2 = q_axis(a_rot, 2u32);
    let bb0 = q_axis(b_rot, 0u32);
    let bb1 = q_axis(b_rot, 1u32);
    let bb2 = q_axis(b_rot, 2u32);
    let delta = v_sub(b_pos, a_pos);
    out.store(base, -3.4e38f32);
    out.store(base + 1u32, 0.0f32);
    out.store(base + 2u32, 1.0f32);
    out.store(base + 3u32, 0.0f32);
    sat_axis(aa0, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    sat_axis(aa1, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    sat_axis(aa2, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    sat_axis(bb0, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    sat_axis(bb1, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    sat_axis(bb2, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
    let mut i = 0u32;
    while i < 3u32 {
        let ai = q_axis(a_rot, i);
        let mut j = 0u32;
        while j < 3u32 {
            let cross = v_cross(ai, q_axis(b_rot, j));
            if v_len2(cross) > DEGENERATE_EPS {
                let n = norm_or(cross, [0.0, 0.0, 0.0]);
                sat_axis(n, delta, aa0, aa1, aa2, bb0, bb1, bb2, ha, hb, out, base);
            }
            j += 1u32;
        }
        i += 1u32;
    }
    (
        out.load(base),
        [
            out.load(base + 1u32),
            out.load(base + 2u32),
            out.load(base + 3u32),
        ],
    )
}

#[allow(clippy::too_many_arguments)]
/// Support face of an OBB in `direction` (CPU `support_face`).
pub(super) fn support_face(
    pos: [f32; 3],
    rot: [f32; 4],
    half: [f32; 3],
    direction: [f32; 3],
) -> ([f32; 3], [f32; 3]) {
    let l = q_apply(q_conj(rot), direction);
    let ax = abs_v(l[0]) > FACE_AXIS_EPS;
    let ay = abs_v(l[1]) > FACE_AXIS_EPS;
    let az = abs_v(l[2]) > FACE_AXIS_EPS;
    let offset = [
        if ax { signum(l[0]) * half[0] } else { 0.0 },
        if ay { signum(l[1]) * half[1] } else { 0.0 },
        if az { signum(l[2]) * half[2] } else { 0.0 },
    ];
    let extent = [
        if ax { 0.0 } else { half[0] },
        if ay { 0.0 } else { half[1] },
        if az { 0.0 } else { half[2] },
    ];
    (v_add(pos, q_apply(rot, offset)), extent)
}

#[allow(clippy::too_many_arguments)]
/// Exact OBB-OBB distance and witnesses from a precomputed SAT result
/// (CPU `boxes::box_box`).
///
/// Every helper is called from one place so the LLVM→WGSL translator never
/// aliases SROA locals of separate inlined copies.
// qual:allow(complexity, magic_numbers) reason: "witness record offsets of the box-box distance query"
pub(super) fn box_box(
    out: &Storage<f32, 0, 6, ReadWrite>,
    base: u32,
    gap: f32,
    normal: [f32; 3],
    a_pos: [f32; 3],
    a_rot: [f32; 4],
    ha: [f32; 3],
    b_pos: [f32; 3],
    b_rot: [f32; 4],
    hb: [f32; 3],
) -> (f32, [f32; 3], [f32; 3]) {
    let mut fa_pos = a_pos;
    let mut fa_half = ha;
    let mut fb_pos = b_pos;
    let mut fb_half = hb;
    if gap <= 0.0 {
        let mut side = 0u32;
        while side < 2u32 {
            let pos = if side == 0u32 { a_pos } else { b_pos };
            let rot = if side == 0u32 { a_rot } else { b_rot };
            let half = if side == 0u32 { ha } else { hb };
            let dir = if side == 0u32 { normal } else { v_neg(normal) };
            let (face_pos, face_half) = support_face(pos, rot, half, dir);
            if side == 0u32 {
                fa_pos = face_pos;
                fa_half = face_half;
            } else {
                fb_pos = face_pos;
                fb_half = face_half;
            }
            side += 1u32;
        }
    }
    let fd = feature_distance(out, base, fa_pos, a_rot, fa_half, fb_pos, b_rot, fb_half);
    let dist = if gap > 0.0 { fd } else { gap };
    out.store(base, dist);
    (
        dist,
        [
            out.load(base + 1u32),
            out.load(base + 2u32),
            out.load(base + 3u32),
        ],
        [
            out.load(base + 4u32),
            out.load(base + 5u32),
            out.load(base + 6u32),
        ],
    )
}

/// Sphere vs OBB distance and witnesses (CPU `sphere_obb`).
pub(super) fn sphere_obb(
    a_pos: [f32; 3],
    r: f32,
    b_pos: [f32; 3],
    b_rot: [f32; 4],
    half: [f32; 3],
) -> (f32, [f32; 3], [f32; 3]) {
    let pb = point_obb_closest(a_pos, b_pos, half, b_rot);
    let d_vec = v_sub(a_pos, pb);
    let core = length3(d_vec[0], d_vec[1], d_vec[2]);
    let local = q_apply(q_conj(b_rot), v_sub(a_pos, b_pos));
    let inside =
        abs_v(local[0]) <= half[0] && abs_v(local[1]) <= half[1] && abs_v(local[2]) <= half[2];
    let n = if inside {
        let cx = half[0] - abs_v(local[0]);
        let cy = half[1] - abs_v(local[1]);
        let cz = half[2] - abs_v(local[2]);
        let axis = if cx <= cy && cx <= cz {
            [signum(local[0]), 0.0, 0.0]
        } else if cy <= cz {
            [0.0, signum(local[1]), 0.0]
        } else {
            [0.0, 0.0, signum(local[2])]
        };
        norm_or(v_sub(pb, a_pos), q_apply(b_rot, axis))
    } else {
        norm_or(d_vec, [1.0, 0.0, 0.0])
    };
    (
        if inside { -core - r } else { core - r },
        v_sub(a_pos, v_scale(n, r)),
        pb,
    )
}

/// Sphere vs sphere distance and witnesses (CPU `sphere_sphere`).
pub(super) fn sphere_sphere(
    a_pos: [f32; 3],
    ra: f32,
    b_pos: [f32; 3],
    rb: f32,
) -> (f32, [f32; 3], [f32; 3]) {
    let d_vec = v_sub(b_pos, a_pos);
    let center_dist = length3(d_vec[0], d_vec[1], d_vec[2]);
    let n = norm_or(d_vec, [1.0, 0.0, 0.0]);
    (
        center_dist - ra - rb,
        v_add(a_pos, v_scale(n, ra)),
        v_sub(b_pos, v_scale(n, rb)),
    )
}
