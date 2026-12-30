//! Vector, quaternion, OBB and closest-feature primitives for
//! [`super::broadphase`].

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::sqrt;

use super::{BODY_PARAM, BODY_POS, BODY_ROT, BODY_VEL, BODY_WORDS, DEGENERATE_EPS};

/// Vector difference.
pub(super) fn v_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Vector sum.
pub(super) fn v_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Vector negation.
pub(super) fn v_neg(a: [f32; 3]) -> [f32; 3] {
    [-a[0], -a[1], -a[2]]
}

/// Scalar multiply.
pub(super) fn v_scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Dot product.
pub(super) fn v_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Squared length.
pub(super) fn v_len2(a: [f32; 3]) -> f32 {
    v_dot(a, a)
}

/// Cross product.
pub(super) fn v_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `f32::signum`: returns `1.0` for `+0.0`, unlike WGSL `sign`.
pub(super) fn signum(x: f32) -> f32 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// Absolute value of a scalar.
pub(super) fn abs_v(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// Normalize or return `fallback` for a zero-length vector (CPU `normalize_or`).
// qual:allow(complexity, magic_numbers) reason: "x/y/z lanes of the normalized vector and the non-finite guard bound"
pub(super) fn norm_or(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let inv = 1.0 / sqrt(v_len2(v));
    if inv > 0.0 && inv < 3.4e38 {
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        fallback
    }
}

/// Conjugate of a quaternion `xyzw` (CPU `Quat::conjugate`).
pub(super) fn q_conj(q: [f32; 4]) -> [f32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

/// Inverse of a unit quaternion `xyzw` (CPU `glam::Quat::inverse`, which is
/// `self.conjugate()` without renormalizing by the squared norm).
pub(super) fn q_inv(q: [f32; 4]) -> [f32; 4] {
    q_conj(q)
}

/// Rotate `v` by unit quaternion `q` (`xyzw`), matching glam
/// `Quat::mul_vec3` operation-for-operation.
pub(super) fn q_apply(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let b = [q[0], q[1], q[2]];
    let w = q[3];
    let b2 = v_dot(b, b);
    let d = v_dot(v, b) * 2.0;
    let c = v_cross(b, v);
    let s = w * w - b2;
    let t = w * 2.0;
    [
        v[0] * s + b[0] * d + c[0] * t,
        v[1] * s + b[1] * d + c[1] * t,
        v[2] * s + b[2] * d + c[2] * t,
    ]
}

/// Column `i` of `Mat3::from_quat(q)` (CPU `separating_axis`), matching glam's
/// matrix construction operation-for-operation.
pub(super) fn q_axis(q: [f32; 4], i: u32) -> [f32; 3] {
    let x = q[0];
    let y = q[1];
    let z = q[2];
    let w = q[3];
    let x2 = x + x;
    let y2 = y + y;
    let z2 = z + z;
    let xx = x * x2;
    let xy = x * y2;
    let xz = x * z2;
    let yy = y * y2;
    let yz = y * z2;
    let zz = z * z2;
    let wx = w * x2;
    let wy = w * y2;
    let wz = w * z2;
    if i == 0 {
        [1.0 - (yy + zz), xy + wz, xz - wy]
    } else if i == 1 {
        [xy - wz, 1.0 - (xx + zz), yz + wx]
    } else {
        [xz + wy, yz - wx, 1.0 - (xx + yy)]
    }
}

/// Read a boolean flag staged as `f32::from_bits(0x3F800001)`.
///
/// Testing bit 0 (rather than `bits != 0`) keeps LLVM from lowering the
/// comparison to `llvm.is.fpclass.f32`, which the translator rejects.
pub(super) fn body_flag(bodies: &Storage<f32, 0, 2, ReadOnly>, at: u32) -> bool {
    (bodies.load(at).to_bits() & 1u32) == 1u32
}

/// Load a body's world position as a 3-vector.
pub(super) fn body_pos(bodies: &Storage<f32, 0, 2, ReadOnly>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_POS;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

/// Load a body's orientation quaternion `xyzw`.
// qual:allow(complexity, magic_numbers) reason: "quaternion lane and staged word offsets of the body record"
pub(super) fn body_rot(bodies: &Storage<f32, 0, 2, ReadOnly>, body: u32) -> [f32; 4] {
    let at = body * BODY_WORDS + BODY_ROT;
    [
        bodies.load(at),
        bodies.load(at + 1),
        bodies.load(at + 2),
        bodies.load(at + 3),
    ]
}

/// Load a body's linear velocity as a 3-vector.
pub(super) fn body_vel(bodies: &Storage<f32, 0, 2, ReadOnly>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_VEL;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

/// Load a body's shape parameters (sphere radius, or box half-extents).
pub(super) fn body_param(bodies: &Storage<f32, 0, 2, ReadOnly>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_PARAM;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

#[allow(clippy::too_many_arguments)]
/// Closest points between two segments (CPU `seg_seg_closest`).
pub(super) fn seg_seg_closest(
    a0: [f32; 3],
    a1: [f32; 3],
    b0: [f32; 3],
    b1: [f32; 3],
) -> ([f32; 3], [f32; 3]) {
    let d1 = v_sub(a1, a0);
    let d2 = v_sub(b1, b0);
    let r = v_sub(a0, b0);
    let a = v_dot(d1, d1);
    let e = v_dot(d2, d2);
    let f = v_dot(d2, r);
    if a < DEGENERATE_EPS && e < DEGENERATE_EPS {
        return (a0, b0);
    }
    if a < DEGENERATE_EPS {
        let t = clamp(f / e, 0.0, 1.0);
        return (a0, v_add(b0, v_scale(d2, t)));
    }
    let c = v_dot(d1, r);
    if e < DEGENERATE_EPS {
        let t = clamp(-c / a, 0.0, 1.0);
        return (v_add(a0, v_scale(d1, t)), b0);
    }
    let b = v_dot(d1, d2);
    let denom = a * e - b * b;
    let mut s = if abs_v(denom) > DEGENERATE_EPS {
        clamp((b * f - c * e) / denom, 0.0, 1.0)
    } else {
        0.0
    };
    let mut t = if e > DEGENERATE_EPS {
        (b * s + f) / e
    } else {
        0.0
    };
    if !(0.0..=1.0).contains(&t) {
        t = clamp(t, 0.0, 1.0);
        s = clamp((b * t - c) / a, 0.0, 1.0);
    }
    (v_add(a0, v_scale(d1, s)), v_add(b0, v_scale(d2, t)))
}

/// Closest point on an OBB to `p`; interior points snap to the nearest face
/// (CPU `point_obb_closest`).
pub(super) fn point_obb_closest(
    p: [f32; 3],
    pos: [f32; 3],
    half: [f32; 3],
    rot: [f32; 4],
) -> [f32; 3] {
    let l = q_apply(q_inv(rot), v_sub(p, pos));
    let cx = clamp(l[0], -half[0], half[0]);
    let cy = clamp(l[1], -half[1], half[1]);
    let cz = clamp(l[2], -half[2], half[2]);
    let q = if cx == l[0] && cy == l[1] && cz == l[2] {
        let dx = half[0] - abs_v(l[0]);
        let dy = half[1] - abs_v(l[1]);
        let dz = half[2] - abs_v(l[2]);
        if dx <= dy && dx <= dz {
            [signum(l[0]) * half[0], l[1], l[2]]
        } else if dy <= dz {
            [l[0], signum(l[1]) * half[1], l[2]]
        } else {
            [l[0], l[1], signum(l[2]) * half[2]]
        }
    } else {
        [cx, cy, cz]
    };
    v_add(pos, q_apply(rot, q))
}

/// Corner `k` of an OBB (bit2 = X, bit1 = Y, bit0 = Z, 0 = positive side),
/// matching `physics_core::collision::distance::obb_corners` operation-for-operation.
// qual:allow(complexity, magic_numbers) reason: "corner sign pattern and axis lanes of the OBB corner"
pub(super) fn obb_corner(k: u32, pos: [f32; 3], half: [f32; 3], rot: [f32; 4]) -> [f32; 3] {
    let x = q_apply(rot, [half[0], 0.0, 0.0]);
    let y = q_apply(rot, [0.0, half[1], 0.0]);
    let z = q_apply(rot, [0.0, 0.0, half[2]]);
    let sx = if (k & 4) != 0 { -1.0 } else { 1.0 };
    let sy = if (k & 2) != 0 { -1.0 } else { 1.0 };
    let sz = if (k & 1) != 0 { -1.0 } else { 1.0 };
    [
        pos[0] + sx * x[0] + sy * y[0] + sz * z[0],
        pos[1] + sx * x[1] + sy * y[1] + sz * z[1],
        pos[2] + sx * x[2] + sy * y[2] + sz * z[2],
    ]
}

/// Corner `k` in the `physics_avbd::rows::box_corners` iteration order
/// (negative side first on all three axes), used by manifold expansion.
// qual:allow(complexity, magic_numbers) reason: "support direction signs and axis lanes of the box corner"
pub(super) fn support_corner(k: u32, pos: [f32; 3], half: [f32; 3], rot: [f32; 4]) -> [f32; 3] {
    let sx = if (k & 4) != 0 { half[0] } else { -half[0] };
    let sy = if (k & 2) != 0 { half[1] } else { -half[1] };
    let sz = if (k & 1) != 0 { half[2] } else { -half[2] };
    v_add(pos, q_apply(rot, [sx, sy, sz]))
}

/// Endpoint corner indices of OBB edge `e` (CPU `OBB_EDGES`), packed as
/// `a0 << 4 | a1`.
///
/// Derived arithmetically (axis `e / 4`, signs `e % 4`) so LLVM does not turn
/// the nested edge loop into a switch-table lookup, which the translator
/// rejects.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "edge axis and endpoint lanes of the OBB edge segment"
pub(super) fn obb_edge(e: u32) -> u32 {
    let k = e % 4u32;
    let axis = e / 4u32;
    let low = if axis == 0u32 {
        k
    } else if axis == 1u32 {
        ((k & 2u32) << 1u32) | (k & 1u32)
    } else {
        k << 1u32
    };
    let high = low + (1u32 << (2u32 - axis));
    (low << 4u32) | high
}

/// Scratch words per candidate for SAT and feature-distance accumulators.
pub(super) const WITNESS_WORDS: u32 = 7;

/// Update the storage-backed closest feature pair if `y - x` is nearer.
///
/// Keeping the accumulator in storage rather than SSA loop phis prevents LLVM
/// from hoisting loop-exit values across the inlined narrowphase branches.
// qual:allow(complexity, magic_numbers) reason: "feature-type ids and witness record slots of the closest-feature update"
pub(super) fn consider(out: &Storage<f32, 0, 6, ReadWrite>, base: u32, x: [f32; 3], y: [f32; 3]) {
    let sq = v_len2(v_sub(y, x));
    if sq < out.load(base) {
        out.store(base, sq);
        out.store(base + 1u32, x[0]);
        out.store(base + 2u32, x[1]);
        out.store(base + 3u32, x[2]);
        out.store(base + 4u32, y[0]);
        out.store(base + 5u32, y[1]);
        out.store(base + 6u32, y[2]);
    }
}

#[allow(clippy::too_many_arguments)]
/// Exact feature distance between two OBBs (CPU `feature_distance`).
// qual:allow(complexity, magic_numbers) reason: "feature-type ids, endpoint slots and bit masks of the CPU-mirrored feature distance"
pub(super) fn feature_distance(
    out: &Storage<f32, 0, 6, ReadWrite>,
    base: u32,
    a_pos: [f32; 3],
    a_rot: [f32; 4],
    ha: [f32; 3],
    b_pos: [f32; 3],
    b_rot: [f32; 4],
    hb: [f32; 3],
) -> f32 {
    out.store(base, 3.4e38f32);
    out.store(base + 1u32, a_pos[0]);
    out.store(base + 2u32, a_pos[1]);
    out.store(base + 3u32, a_pos[2]);
    out.store(base + 4u32, b_pos[0]);
    out.store(base + 5u32, b_pos[1]);
    out.store(base + 6u32, b_pos[2]);
    let mut k = 0u32;
    while k < 8u32 {
        let ca = obb_corner(k, a_pos, ha, a_rot);
        consider(out, base, ca, point_obb_closest(ca, b_pos, hb, b_rot));
        k += 1u32;
    }
    k = 0u32;
    while k < 8u32 {
        let cb = obb_corner(k, b_pos, hb, b_rot);
        consider(out, base, point_obb_closest(cb, a_pos, ha, a_rot), cb);
        k += 1u32;
    }
    let mut ea = 0u32;
    while ea < 12u32 {
        let edge_a = obb_edge(ea);
        let (a0, a1) = (edge_a >> 4, edge_a & 15u32);
        let ca0 = obb_corner(a0, a_pos, ha, a_rot);
        let ca1 = obb_corner(a1, a_pos, ha, a_rot);
        let mut eb = 0u32;
        while eb < 12u32 {
            let edge_b = obb_edge(eb);
            let (b0, b1) = (edge_b >> 4, edge_b & 15u32);
            let (x, y) = seg_seg_closest(
                ca0,
                ca1,
                obb_corner(b0, b_pos, hb, b_rot),
                obb_corner(b1, b_pos, hb, b_rot),
            );
            consider(out, base, x, y);
            eb += 1u32;
        }
        ea += 1u32;
    }
    sqrt(out.load(base))
}
