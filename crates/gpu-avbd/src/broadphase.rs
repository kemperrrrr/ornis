// qual:allow(srp, file_length=1167) reason: "one GPU broadphase+narrowphase kernel chain: the grid, candidate, distance and manifold stages share one word contract; splitting them would scatter the layout"
// qual:allow(srp, max_independent_clusters=15) reason: "the closest-point, SAT, feature-distance and manifold helpers are the stages of one broadphase kernel; they share the same storage and record layout"
//! GPU broadphase and narrowphase pair discovery for the AVBD solver.
//!
//! One submission replaces the host's sweep-and-prune plus per-pair distance
//! query for scenes whose geometry the device narrowphase expresses exactly
//! (spheres and oriented boxes). The host stages body/bounds/pin/existing-pair
//! records once, then the device runs:
//!
//! 1. [`cs_main_bp_init`]: grid origin, widest axis and cell width from the
//!    staged positions (no host round trip between stages).
//! 2. [`cs_main_bp_insert`]: atomic fixed-capacity binning of every body along
//!    that axis.
//! 3. [`cs_main_bp_candidates`]: canonical `(i, j)` candidate pairs from the
//!    overlapping bins, one emission per pair.
//! 4. [`cs_main_bp_narrow`]: exact `discover_pair` filters, distance/witness
//!    queries, contact normal, friction, manifold expansion and wake vote,
//!    compacted into a dense discovered-record buffer.
//! 5. [`cs_main_bp_sort_init`] / [`cs_main_bp_sort`]: bitonic sort of the
//!    `(ia, ib)` keys so the host merges discovered pairs in canonical order.
//!
//! Every capacity overflow sets `COUNTER_OVERFLOW`, which makes the host
//! discard the result and fall back to the CPU discovery with an observable
//! counter. All layout constants here are mirrored by assertions in
//! `ornis-physics-gpu-avbd`.
//!
//! Shared bind group layout (`group = 0`):
//!
//! | binding | type | buffer |
//! |---|---|---|
//! | 0 | uniform | [`BroadphaseParams`] |
//! | 1 | `array<atomic<u32>>` | counters + per-cell occupancy |
//! | 2 | `array<f32>` | staged body records |
//! | 3 | `array<u32>` | grid cell slots (body indices) |
//! | 4 | `array<u32>` | candidate pairs / bitonic sort keys |
//! | 5 | `array<u32>` | sorted pin-joint edges |
//! | 6 | `array<f32>` | sorted existing pairs |
//! | 7 | `array<f32>` | compacted discovered records |

use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::{length3, sqrt};

/// Word count of one staged body record.
pub const BODY_WORDS: u32 = 24;
/// World position `xyz`.
pub const BODY_POS: u32 = 0;
/// Conservative bounding radius (exact for spheres and boxes).
pub const BODY_RADIUS: u32 = 3;
/// Orientation quaternion `xyzw`.
pub const BODY_ROT: u32 = 4;
/// Linear velocity `xyz`.
pub const BODY_VEL: u32 = 8;
/// Shape kind: `0` = sphere, `1` = oriented box.
pub const BODY_SHAPE: u32 = 11;
/// Shape parameters: sphere radius, or box half-extents `xyz`.
pub const BODY_PARAM: u32 = 12;
/// Collision layer bits.
pub const BODY_LAYER: u32 = 15;
/// Collision mask bits.
pub const BODY_MASK: u32 = 16;
/// Nonzero for a trigger body.
pub const BODY_TRIGGER: u32 = 17;
/// Nonzero for a sleeping body.
pub const BODY_ASLEEP: u32 = 18;
/// Primary friction coefficient.
pub const BODY_FRICTION: u32 = 19;
/// Transverse friction coefficient (used when `BODY_FRICTION_DIR` is set).
pub const BODY_FRICTION_TRANSVERSE: u32 = 20;
/// Nonzero when the body has an anisotropic friction direction.
pub const BODY_FRICTION_DIR: u32 = 21;

/// Word count of one staged existing-pair record (stored endpoint order).
pub const EXISTING_WORDS: u32 = 8;
/// First endpoint of an existing pair.
pub const EXISTING_A: u32 = 0;
/// Second endpoint of an existing pair.
pub const EXISTING_B: u32 = 1;
/// Stored pair normal `xyz` (warmstart frame).
pub const EXISTING_N: u32 = 2;

/// Word count of one pin-joint edge record.
pub const PIN_EDGE_WORDS: u32 = 2;

/// Word count of one compacted discovered-pair record.
///
/// Header: `ia, ib, trigger, exists, wake_vote, point_count, mu1, mu2,
/// signed, pad, normal[3], pad[3]` (16 words), followed by up to
/// [`MAX_POINTS`] `(ra_local[3], rb_local[3])` contact levers (48 words).
pub const DISCOVERED_WORDS: u32 = 64;
/// Indices of the discovered header fields.
/// First endpoint index.
pub const D_IA: u32 = 0;
/// Second endpoint index.
pub const D_IB: u32 = 1;
/// Nonzero when the pair is a trigger overlap.
pub const D_TRIGGER: u32 = 2;
/// Nonzero when a persistent pair already exists.
pub const D_EXISTS: u32 = 3;
/// Nonzero when the pair votes to wake sleeping bodies.
pub const D_WAKE: u32 = 4;
/// Number of contact lever records in this discovery.
pub const D_POINTS: u32 = 5;
/// Primary friction coefficient.
pub const D_MU1: u32 = 6;
/// Transverse friction coefficient.
pub const D_MU2: u32 = 7;
/// Signed separation distance (negative on penetration).
pub const D_SIGNED: u32 = 8;
/// Contact normal `xyz` (B to A).
pub const D_NORMAL: u32 = 10;
/// First word of the contact lever records.
pub const D_POINTS_OFF: u32 = 16;

/// Maximum contact levers per discovered pair (CPU `MAX_POINTS`).
pub const MAX_POINTS: u32 = 8;
/// Default per-cell occupancy cap (overflow triggers CPU fallback).
pub const DEFAULT_SLOT_CAP: u32 = 16;
/// Minimum number of spatial bins.
pub const MIN_CELLS: u32 = 64;
/// Sentinel used for sort keys past the live discovered count.
pub const SORT_SENTINEL: u32 = u32::MAX;
/// Maximum body count whose `(ia, ib)` key fits in 16+16 bits.
pub const MAX_BODIES: u32 = 65535;

/// Atomic counter word: number of accepted discovered records.
pub const COUNTER_DISCOVERED: u32 = 0;
/// Atomic counter word: number of candidate pairs emitted.
pub const COUNTER_CANDIDATES: u32 = 1;
/// Atomic counter word: nonzero when any stage exceeded its capacity.
pub const COUNTER_OVERFLOW: u32 = 2;
/// Grid descriptor word: widest axis.
pub const COUNTER_AXIS: u32 = 3;
/// Grid descriptor word: `origin` along that axis (`f32` bits).
pub const COUNTER_ORIGIN: u32 = 4;
/// Grid descriptor word: `cell_width` (`f32` bits).
pub const COUNTER_CELL_WIDTH: u32 = 5;
/// Grid descriptor word: number of cells.
pub const COUNTER_CELLS: u32 = 6;
/// First word of the per-cell atomic occupancy counters.
pub const COUNTER_HEADER: u32 = 16;

/// Scalar discovery constants mirrored from `ornis-physics-avbd::rows`.
const HALF: f32 = 0.5;
const MARGIN: f32 = 0.01;
const GEN_MARGIN: f32 = 0.05;
const EXPAND_SLOP: f32 = 0.005;
const POINT_MATCH_DIST: f32 = 0.03;
const WAKE_IMPACT_SPEED: f32 = HALF;
const WAKE_PENETRATION: f32 = 0.01;
const AXIS_REST_LEN2: f32 = 1e-16;
const DEGENERATE_EPS: f32 = 1e-12;
const FACE_AXIS_EPS: f32 = 1e-6;
const DT_STEP: f32 = 1.0 / 60.0;

/// Broadphase uniform: eight `u32` words (32 B).
///
/// Field 7 packs `k_shift | (j_shift << 8)` for the bitonic sort stages.
pub struct BroadphaseParams;

impl GpuStruct for BroadphaseParams {
    /// The broadphase uniform is struct 3 in this shader module.
    const ID: u32 = 3;
    /// `[bodies, pin_edges, existing_pairs, cells, slot_cap,
    /// candidates_cap, sort_capacity, sort_shifts]`.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; 8];
}

/// Vector difference.
fn v_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Vector sum.
fn v_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Vector negation.
fn v_neg(a: [f32; 3]) -> [f32; 3] {
    [-a[0], -a[1], -a[2]]
}

/// Scalar multiply.
fn v_scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Dot product.
fn v_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Squared length.
fn v_len2(a: [f32; 3]) -> f32 {
    v_dot(a, a)
}

/// Cross product.
fn v_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `f32::signum`: returns `1.0` for `+0.0`, unlike WGSL `sign`.
fn signum(x: f32) -> f32 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// Absolute value of a scalar.
fn abs_v(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// Normalize or return `fallback` for a zero-length vector (CPU `normalize_or`).
// qual:allow(complexity, magic_numbers) reason: "x/y/z lanes of the normalized vector and the non-finite guard bound"
fn norm_or(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let inv = 1.0 / sqrt(v_len2(v));
    if inv > 0.0 && inv < 3.4e38 {
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        fallback
    }
}

/// Conjugate of a quaternion `xyzw` (CPU `Quat::conjugate`).
fn q_conj(q: [f32; 4]) -> [f32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

/// Inverse of a quaternion `xyzw` (CPU `Quat::inverse`, which divides by the
/// squared norm rather than assuming an exactly unit orientation).
fn q_inv(q: [f32; 4]) -> [f32; 4] {
    let inv = 1.0 / (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]);
    [-q[0] * inv, -q[1] * inv, -q[2] * inv, q[3] * inv]
}

/// Rotate `v` by unit quaternion `q` (`xyzw`), matching glam
/// `Quat::mul_vec3` operation-for-operation.
fn q_apply(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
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
fn q_axis(q: [f32; 4], i: u32) -> [f32; 3] {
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
fn body_flag(bodies: &Storage<f32, 0, 2, ReadWrite>, at: u32) -> bool {
    (bodies.load(at).to_bits() & 1u32) == 1u32
}

/// Load a body's world position as a 3-vector.
fn body_pos(bodies: &Storage<f32, 0, 2, ReadWrite>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_POS;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

/// Load a body's orientation quaternion `xyzw`.
// qual:allow(complexity, magic_numbers) reason: "quaternion lane and staged word offsets of the body record"
fn body_rot(bodies: &Storage<f32, 0, 2, ReadWrite>, body: u32) -> [f32; 4] {
    let at = body * BODY_WORDS + BODY_ROT;
    [
        bodies.load(at),
        bodies.load(at + 1),
        bodies.load(at + 2),
        bodies.load(at + 3),
    ]
}

/// Load a body's linear velocity as a 3-vector.
fn body_vel(bodies: &Storage<f32, 0, 2, ReadWrite>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_VEL;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

/// Load a body's shape parameters (sphere radius, or box half-extents).
fn body_param(bodies: &Storage<f32, 0, 2, ReadWrite>, body: u32) -> [f32; 3] {
    let at = body * BODY_WORDS + BODY_PARAM;
    [bodies.load(at), bodies.load(at + 1), bodies.load(at + 2)]
}

#[allow(clippy::too_many_arguments)]
/// Closest points between two segments (CPU `seg_seg_closest`).
fn seg_seg_closest(a0: [f32; 3], a1: [f32; 3], b0: [f32; 3], b1: [f32; 3]) -> ([f32; 3], [f32; 3]) {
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
fn point_obb_closest(p: [f32; 3], pos: [f32; 3], half: [f32; 3], rot: [f32; 4]) -> [f32; 3] {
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
fn obb_corner(k: u32, pos: [f32; 3], half: [f32; 3], rot: [f32; 4]) -> [f32; 3] {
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
fn support_corner(k: u32, pos: [f32; 3], half: [f32; 3], rot: [f32; 4]) -> [f32; 3] {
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
fn obb_edge(e: u32) -> u32 {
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
const WITNESS_WORDS: u32 = 7;

/// Update the storage-backed closest feature pair if `y - x` is nearer.
///
/// Keeping the accumulator in storage rather than SSA loop phis prevents LLVM
/// from hoisting loop-exit values across the inlined narrowphase branches.
// qual:allow(complexity, magic_numbers) reason: "feature-type ids and witness record slots of the closest-feature update"
fn consider(out: &Storage<f32, 0, 7, ReadWrite>, base: u32, x: [f32; 3], y: [f32; 3]) {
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
fn feature_distance(
    out: &Storage<f32, 0, 7, ReadWrite>,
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

/// Contribution of one SAT axis to the OBB separating-axis query.
#[allow(clippy::too_many_arguments)]
// qual:allow(complexity, magic_numbers) reason: "axis and projection lanes of one SAT axis contribution"
fn sat_axis(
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
    out: &Storage<f32, 0, 7, ReadWrite>,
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
fn separating_axis(
    out: &Storage<f32, 0, 7, ReadWrite>,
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
fn support_face(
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
fn box_box(
    out: &Storage<f32, 0, 7, ReadWrite>,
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
    feature_distance(out, base, fa_pos, a_rot, fa_half, fb_pos, b_rot, fb_half);
    out.store(base, gap);
    (
        gap,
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
fn sphere_obb(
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
fn sphere_sphere(a_pos: [f32; 3], ra: f32, b_pos: [f32; 3], rb: f32) -> (f32, [f32; 3], [f32; 3]) {
    let d_vec = v_sub(b_pos, a_pos);
    let center_dist = length3(d_vec[0], d_vec[1], d_vec[2]);
    let n = norm_or(d_vec, [1.0, 0.0, 0.0]);
    (
        center_dist - ra - rb,
        v_add(a_pos, v_scale(n, ra)),
        v_sub(b_pos, v_scale(n, rb)),
    )
}

/// Support plane of a body along `normal` (CPU `support_plane`).
fn support_plane(
    pos: [f32; 3],
    rot: [f32; 4],
    shape: u32,
    half: [f32; 3],
    normal: [f32; 3],
    witness: [f32; 3],
    sign: f32,
) -> f32 {
    if shape == 1u32 {
        let local = q_apply(q_conj(rot), normal);
        let extent =
            abs_v(local[0]) * half[0] + abs_v(local[1]) * half[1] + abs_v(local[2]) * half[2];
        v_dot(normal, pos) - sign * extent
    } else {
        v_dot(normal, witness)
    }
}

/// Append one manifold lever pair to the discovered record if distinct.
///
/// The lever count lives in the discovered record (`D_POINTS`), so no loop
/// phi carries it across the inlined manifold loops.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "manifold slot cap and lever word stride of the contact record"
fn push_point(out: &Storage<f32, 0, 7, ReadWrite>, base: u32, ra_l: [f32; 3], rb_l: [f32; 3]) {
    let count = out.load(base + D_POINTS) as u32;
    if count >= MAX_POINTS {
        return;
    }
    let mut p = 0u32;
    let mut duplicate = 0u32;
    while p < count {
        let at = base + D_POINTS_OFF + p * 6u32;
        let same_a = v_len2(v_sub(
            [out.load(at), out.load(at + 1u32), out.load(at + 2u32)],
            ra_l,
        )) < POINT_MATCH_DIST * POINT_MATCH_DIST;
        let same_b = v_len2(v_sub(
            [
                out.load(at + 3u32),
                out.load(at + 4u32),
                out.load(at + 5u32),
            ],
            rb_l,
        )) < POINT_MATCH_DIST * POINT_MATCH_DIST;
        if same_a && same_b {
            duplicate = 1u32;
        }
        p += 1u32;
    }
    if duplicate == 0u32 {
        let at = base + D_POINTS_OFF + count * 6u32;
        out.store(at, ra_l[0]);
        out.store(at + 1u32, ra_l[1]);
        out.store(at + 2u32, ra_l[2]);
        out.store(at + 3u32, rb_l[0]);
        out.store(at + 4u32, rb_l[1]);
        out.store(at + 5u32, rb_l[2]);
        out.store(base + D_POINTS, (count + 1u32) as f32);
    }
}

/// Append the qualifying support corners of one box side of the contact patch.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
// qual:allow(complexity, magic_numbers) reason: "corner loop bound and lever word stride of the contact patch"
fn append_corners(
    out: &Storage<f32, 0, 7, ReadWrite>,
    base: u32,
    pos_a: [f32; 3],
    rot_a: [f32; 4],
    pos_b: [f32; 3],
    rot_b: [f32; 4],
    shape_side: u32,
    half_side: [f32; 3],
    normal: [f32; 3],
    witness: [f32; 3],
    sign: f32,
    pc: [f32; 3],
    patch: f32,
    slop: f32,
    plane_a: f32,
    plane_b: f32,
) {
    if shape_side != 1u32 {
        return;
    }
    let pos_side = if sign > 0.0 { pos_a } else { pos_b };
    let rot_side = if sign > 0.0 { rot_a } else { rot_b };
    let inv_a = q_inv(rot_a);
    let inv_b = q_inv(rot_b);
    let signed_n = v_scale(normal, sign);
    let mut k = 0u32;
    while k < 8u32 {
        let count = out.load(base + D_POINTS) as u32;
        let world = support_corner(k, pos_side, half_side, rot_side);
        let rel_c = v_sub(world, pc);
        let tang = v_sub(rel_c, v_scale(normal, v_dot(rel_c, normal)));
        let eligible = abs_v(v_dot(v_sub(world, witness), signed_n)) <= slop
            && length3(tang[0], tang[1], tang[2]) <= patch
            && count < MAX_POINTS;
        if eligible {
            let (pa_w, pb_w) = if sign > 0.0 {
                (
                    world,
                    v_add(world, v_scale(normal, plane_b - v_dot(normal, world))),
                )
            } else {
                (
                    v_add(world, v_scale(normal, plane_a - v_dot(normal, world))),
                    world,
                )
            };
            push_point(
                out,
                base,
                q_apply(inv_a, v_sub(pa_w, pos_a)),
                q_apply(inv_b, v_sub(pb_w, pos_b)),
            );
        }
        k += 1u32;
    }
}

#[allow(clippy::too_many_arguments)]
/// Expand the contact patch (CPU `expand_contact_points`), writing levers
/// directly into the reserved discovered record.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "contact patch bounds and lever word stride of the manifold expansion"
fn expand_contact_points(
    out: &Storage<f32, 0, 7, ReadWrite>,
    base: u32,
    pos_a: [f32; 3],
    rot_a: [f32; 4],
    shape_a: u32,
    half_a: [f32; 3],
    ra: f32,
    pos_b: [f32; 3],
    rot_b: [f32; 4],
    shape_b: u32,
    half_b: [f32; 3],
    rb: f32,
    pa: [f32; 3],
    pb: [f32; 3],
    normal: [f32; 3],
    signed: f32,
) {
    let pp = v_scale(v_add(pa, pb), HALF);
    let patch = ra.min(rb) + MARGIN;
    let pa_c = v_sub(pos_a, v_scale(normal, v_dot(v_sub(pos_a, pp), normal)));
    let pb_c = v_sub(pos_b, v_scale(normal, v_dot(v_sub(pos_b, pp), normal)));
    let plane_a = support_plane(pos_a, rot_a, shape_a, half_a, normal, pa, 1.0);
    let plane_b = support_plane(pos_b, rot_b, shape_b, half_b, normal, pb, -1.0);
    let slop = EXPAND_SLOP + (-signed).max(0.0);
    out.store(base + D_POINTS, 0.0f32);
    append_corners(
        out, base, pos_a, rot_a, pos_b, rot_b, shape_a, half_a, normal, pa, 1.0, pa_c, patch, slop,
        plane_a, plane_b,
    );
    append_corners(
        out, base, pos_a, rot_a, pos_b, rot_b, shape_b, half_b, normal, pb, -1.0, pb_c, patch,
        slop, plane_a, plane_b,
    );
    if out.load(base + D_POINTS) >= 2.0f32 && out.load(base + D_POINTS) < MAX_POINTS as f32 {
        let mid = if ra < rb {
            pa_c
        } else if rb < ra {
            pb_c
        } else {
            v_scale(v_add(pa_c, pb_c), HALF)
        };
        let pa_m = v_add(mid, v_scale(normal, plane_a - v_dot(normal, mid)));
        let pb_m = v_add(mid, v_scale(normal, plane_b - v_dot(normal, mid)));
        push_point(
            out,
            base,
            q_apply(q_inv(rot_a), v_sub(pa_m, pos_a)),
            q_apply(q_inv(rot_b), v_sub(pb_m, pos_b)),
        );
    }
    if out.load(base + D_POINTS) < 3.0f32 {
        push_point(
            out,
            base,
            q_apply(q_inv(rot_a), v_sub(pa, pos_a)),
            q_apply(q_inv(rot_b), v_sub(pb, pos_b)),
        );
    }
}

/// Zero the counter header, bin counters, and derive the grid from staged
/// body positions in one lane.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(1)))]
// qual:allow(complexity, magic_numbers) reason: "staged body word offsets and counter slots read by grid init"
pub fn cs_main_bp_init(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
) {
    let cells = params.field_u32::<3>();
    let mut w = 0u32;
    while w < COUNTER_HEADER {
        let old = counters.atomic_add(w, 0u32);
        counters.atomic_add(w, 0u32.wrapping_sub(old));
        w += 1u32;
    }
    w = 0u32;
    while w < cells {
        let old = counters.atomic_add(COUNTER_HEADER + w, 0u32);
        counters.atomic_add(COUNTER_HEADER + w, 0u32.wrapping_sub(old));
        w += 1u32;
    }
    let n = params.field_u32::<0>();
    let mut lo0 = 3.4e38f32;
    let mut lo1 = 3.4e38f32;
    let mut lo2 = 3.4e38f32;
    let mut hi0 = -3.4e38f32;
    let mut hi1 = -3.4e38f32;
    let mut hi2 = -3.4e38f32;
    let mut max_reach = 0.0f32;
    let mut i = 0u32;
    while i < n {
        let at = i * BODY_WORDS + BODY_POS;
        let x = bodies.load(at);
        let y = bodies.load(at + 1u32);
        let z = bodies.load(at + 2u32);
        let reach = bodies.load(i * BODY_WORDS + BODY_RADIUS);
        lo0 = lo0.min(x);
        lo1 = lo1.min(y);
        lo2 = lo2.min(z);
        hi0 = hi0.max(x);
        hi1 = hi1.max(y);
        hi2 = hi2.max(z);
        max_reach = max_reach.max(reach);
        i += 1u32;
    }
    let span0 = hi0 - lo0;
    let span1 = hi1 - lo1;
    let span2 = hi2 - lo2;
    let mut axis = 0u32;
    let mut span = span0;
    let mut lo = lo0;
    if span1 > span {
        axis = 1u32;
        span = span1;
        lo = lo1;
    }
    if span2 > span {
        axis = 2u32;
        span = span2;
        lo = lo2;
    }
    let min_width = 2.0f32 * max_reach + GEN_MARGIN;
    let origin = lo - max_reach - GEN_MARGIN;
    let width = min_width.max((span + 2.0f32 * max_reach + GEN_MARGIN) / (cells as f32));
    counters.atomic_add(COUNTER_AXIS, axis);
    counters.atomic_add(COUNTER_ORIGIN, origin.to_bits());
    counters.atomic_add(COUNTER_CELL_WIDTH, width.to_bits());
    counters.atomic_add(COUNTER_CELLS, cells);
}

/// Cell index of world coordinate `coord`.
fn cell_of(coord: f32, origin: f32, width: f32, cells: u32) -> u32 {
    let raw = floor((coord - origin) / width) as u32;
    raw.min(cells - 1u32)
}

/// Insert every body into its 1D spatial bin with fixed per-bin capacity.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "bin slot stride of the fixed-capacity grid cell"
pub fn cs_main_bp_insert(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] grid: Storage<u32, ReadWrite>,
) {
    let n = params.field_u32::<0>();
    if id >= n {
        return;
    }
    let axis = counters.atomic_add(COUNTER_AXIS, 0u32);
    let origin = f32::from_bits(counters.atomic_add(COUNTER_ORIGIN, 0u32));
    let width = f32::from_bits(counters.atomic_add(COUNTER_CELL_WIDTH, 0u32));
    let cells = counters.atomic_add(COUNTER_CELLS, 0u32);
    let slot_cap = params.field_u32::<4>();
    let p = body_pos(&bodies, id);
    let coord = if axis == 0u32 {
        p[0]
    } else if axis == 1u32 {
        p[1]
    } else {
        p[2]
    };
    let cell = cell_of(coord, origin, width, cells);
    let slot = counters.atomic_add(COUNTER_HEADER + cell, 1u32);
    if slot < slot_cap {
        grid.store(cell * slot_cap + slot, id);
    } else {
        counters.atomic_add(COUNTER_OVERFLOW, 1u32);
    }
}

/// Emit canonical `(i, j)` candidate pairs from overlapping bins.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "neighbour offset and candidate record stride of the grid scan"
pub fn cs_main_bp_candidates(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] grid: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] candidates: Storage<u32, ReadWrite>,
) {
    let n = params.field_u32::<0>();
    if id >= n {
        return;
    }
    let axis = counters.atomic_add(COUNTER_AXIS, 0u32);
    let origin = f32::from_bits(counters.atomic_add(COUNTER_ORIGIN, 0u32));
    let width = f32::from_bits(counters.atomic_add(COUNTER_CELL_WIDTH, 0u32));
    let cells = counters.atomic_add(COUNTER_CELLS, 0u32);
    let slot_cap = params.field_u32::<4>();
    let candidates_cap = params.field_u32::<5>();
    let p = body_pos(&bodies, id);
    let reach = bodies.load(id * BODY_WORDS + BODY_RADIUS);
    let coord = if axis == 0u32 {
        p[0]
    } else if axis == 1u32 {
        p[1]
    } else {
        p[2]
    };
    let lo = coord - reach - GEN_MARGIN * HALF;
    let hi = coord + reach + GEN_MARGIN * HALF;
    let c0 = cell_of(lo - width, origin, width, cells);
    let c1 = cell_of(hi + width, origin, width, cells);
    let mut c = c0;
    while c <= c1 {
        let occupied = counters.atomic_add(COUNTER_HEADER + c, 0u32).min(slot_cap);
        let mut s = 0u32;
        while s < occupied {
            let j = grid.load(c * slot_cap + s);
            if j > id {
                let slot = counters.atomic_add(COUNTER_CANDIDATES, 1u32);
                if slot < candidates_cap {
                    candidates.store(slot * 2u32, id);
                    candidates.store(slot * 2u32 + 1u32, j);
                } else {
                    counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                }
            }
            s += 1u32;
        }
        if c == c1 {
            break;
        }
        c += 1u32;
    }
}

#[allow(clippy::too_many_arguments)]
/// Run exact narrowphase for one candidate and compact accepted discoveries.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "discovered record word offsets and candidate slot bounds"
pub fn cs_main_bp_narrow(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] bodies: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] candidates: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 5)] pin_edges: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 6)] existing: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] discovered: Storage<f32, ReadWrite>,
) {
    let candidate_count = counters
        .atomic_add(COUNTER_CANDIDATES, 0u32)
        .min(params.field_u32::<5>());
    if id < candidate_count {
        let ia = candidates.load(id * 2u32);
        let ib = candidates.load(id * 2u32 + 1u32);
        let at_a = ia * BODY_WORDS;
        let at_b = ib * BODY_WORDS;
        let pos_a = body_pos(&bodies, ia);
        let pos_b = body_pos(&bodies, ib);
        let rot_a = body_rot(&bodies, ia);
        let rot_b = body_rot(&bodies, ib);
        let vel_a = body_vel(&bodies, ia);
        let vel_b = body_vel(&bodies, ib);
        let ra = bodies.load(at_a + BODY_RADIUS);
        let rb = bodies.load(at_b + BODY_RADIUS);
        let shape_a = bodies.load(at_a + BODY_SHAPE).to_bits();
        let shape_b = bodies.load(at_b + BODY_SHAPE).to_bits();
        let half_a = body_param(&bodies, ia);
        let half_b = body_param(&bodies, ib);
        let layer_a = bodies.load(at_a + BODY_LAYER).to_bits();
        let mask_a = bodies.load(at_a + BODY_MASK).to_bits();
        let layer_b = bodies.load(at_b + BODY_LAYER).to_bits();
        let mask_b = bodies.load(at_b + BODY_MASK).to_bits();
        let trigger_a = body_flag(&bodies, at_a + BODY_TRIGGER);
        let trigger_b = body_flag(&bodies, at_b + BODY_TRIGGER);
        let trigger = trigger_a || trigger_b;
        let layers_ok = (layer_a & mask_b) != 0u32 && (layer_b & mask_a) != 0u32;
        let pin_count = params.field_u32::<1>();
        let mut pinned = 0u32;
        let mut p = 0u32;
        while p < pin_count {
            let ea = pin_edges.load(p * PIN_EDGE_WORDS);
            let eb = pin_edges.load(p * PIN_EDGE_WORDS + 1u32);
            if ea == ia && eb == ib {
                pinned = 1u32;
            }
            p += 1u32;
        }
        let delta_center = v_sub(pos_a, pos_b);
        let center_dist = length3(delta_center[0], delta_center[1], delta_center[2]);
        let within_reach = center_dist <= ra + rb + GEN_MARGIN;
        if layers_ok && (trigger || pinned == 0u32) && within_reach {
            let table_words = params.field_u32::<2>();
            let key = ia * (MAX_BODIES + 1u32) + ib;
            let hash = (key.wrapping_mul(0x9E3779B9u32)) ^ (key >> 16u32);
            let mut probe = 0u32;
            let mut existing_idx = u32::MAX;
            while probe < 8u32 {
                let slot = (hash.wrapping_add(probe)) & (table_words - 1u32);
                let at = slot * EXISTING_WORDS;
                let ea = existing.load(at + EXISTING_A).to_bits();
                let eb = existing.load(at + EXISTING_B).to_bits();
                if existing_idx == u32::MAX && ea == ia && eb == ib {
                    existing_idx = slot;
                }
                probe += 1u32;
            }
            let exists = existing_idx != u32::MAX;
            let both_boxes = shape_a == 1u32 && shape_b == 1u32;
            let scratch = params.field_u32::<6>() * DISCOVERED_WORDS + id * WITNESS_WORDS;
            let (box_signed, sat_normal) = separating_axis(
                &discovered,
                scratch,
                pos_a,
                rot_a,
                half_a,
                pos_b,
                rot_b,
                half_b,
            );
            let rel_vel = v_sub(vel_b, vel_a);
            let vel_len = length3(rel_vel[0], rel_vel[1], rel_vel[2]);
            let prefilter_ok =
                !both_boxes || trigger || exists || box_signed <= GEN_MARGIN + vel_len * DT_STEP;
            if prefilter_ok {
                let (dist, pa, pb) = if shape_a == 0u32 && shape_b == 0u32 {
                    sphere_sphere(pos_a, half_a[0], pos_b, half_b[0])
                } else if shape_a == 0u32 && shape_b == 1u32 {
                    sphere_obb(pos_a, half_a[0], pos_b, rot_b, half_b)
                } else if shape_a == 1u32 && shape_b == 0u32 {
                    let (d, x, y) = sphere_obb(pos_b, half_b[0], pos_a, rot_a, half_a);
                    (d, y, x)
                } else {
                    box_box(
                        &discovered,
                        scratch,
                        box_signed,
                        sat_normal,
                        pos_a,
                        rot_a,
                        half_a,
                        pos_b,
                        rot_b,
                        half_b,
                    )
                };
                let signed = if both_boxes { box_signed } else { dist };
                let cap = params.field_u32::<6>();
                if trigger {
                    let normal = [0.0f32, 1.0f32, 0.0f32];
                    let slot = counters.atomic_add(COUNTER_DISCOVERED, 1u32);
                    if slot >= cap {
                        counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                    } else {
                        let base = slot * DISCOVERED_WORDS;
                        discovered.store(base + D_IA, ia as f32);
                        discovered.store(base + D_IB, ib as f32);
                        discovered.store(base + D_TRIGGER, 1.0f32);
                        discovered.store(base + D_EXISTS, 0.0f32);
                        discovered.store(base + D_WAKE, 0.0f32);
                        discovered.store(base + D_POINTS, 0.0f32);
                        discovered.store(base + D_MU1, 0.0f32);
                        discovered.store(base + D_MU2, 0.0f32);
                        discovered.store(base + D_SIGNED, signed);
                        discovered.store(base + D_NORMAL, normal[0]);
                        discovered.store(base + D_NORMAL + 1u32, normal[1]);
                        discovered.store(base + D_NORMAL + 2u32, normal[2]);
                    }
                } else {
                    let mut n = v_sub(pa, pb);
                    if dist < 0.0f32 {
                        n = v_neg(n);
                    }
                    if v_len2(n) < AXIS_REST_LEN2 {
                        n = delta_center;
                    }
                    let mut normal = norm_or(n, [0.0f32, 1.0f32, 0.0f32]);
                    if exists {
                        let at = existing_idx * EXISTING_WORDS + EXISTING_N;
                        let old = [
                            existing.load(at),
                            existing.load(at + 1u32),
                            existing.load(at + 2u32),
                        ];
                        if v_dot(normal, old) < 0.0f32 {
                            normal = v_neg(normal);
                        }
                    } else if v_dot(normal, delta_center) < 0.0f32 {
                        normal = v_neg(normal);
                    }
                    let approach = v_dot(rel_vel, normal).max(0.0f32);
                    let separated = signed > GEN_MARGIN + approach * DT_STEP;
                    if exists || !separated {
                        let dir_a = body_flag(&bodies, at_a + BODY_FRICTION_DIR);
                        let dir_b = body_flag(&bodies, at_b + BODY_FRICTION_DIR);
                        let fa = bodies.load(at_a + BODY_FRICTION);
                        let fa2 = if dir_a {
                            bodies.load(at_a + BODY_FRICTION_TRANSVERSE)
                        } else {
                            bodies.load(at_a + BODY_FRICTION)
                        };
                        let fb = bodies.load(at_b + BODY_FRICTION);
                        let fb2 = if dir_b {
                            bodies.load(at_b + BODY_FRICTION_TRANSVERSE)
                        } else {
                            bodies.load(at_b + BODY_FRICTION)
                        };
                        let mu1 = fa.max(fb).max(0.0f32);
                        let mu2 = fa2.max(fb2).max(0.0f32);
                        let asleep_a = body_flag(&bodies, at_a + BODY_ASLEEP);
                        let asleep_b = body_flag(&bodies, at_b + BODY_ASLEEP);
                        let slot = counters.atomic_add(COUNTER_DISCOVERED, 1u32);
                        if slot >= cap {
                            counters.atomic_add(COUNTER_OVERFLOW, 1u32);
                        } else {
                            let base = slot * DISCOVERED_WORDS;
                            discovered.store(base + D_POINTS, 0.0f32);
                            if !separated {
                                expand_contact_points(
                                    &discovered,
                                    base,
                                    pos_a,
                                    rot_a,
                                    shape_a,
                                    half_a,
                                    ra,
                                    pos_b,
                                    rot_b,
                                    shape_b,
                                    half_b,
                                    rb,
                                    pa,
                                    pb,
                                    normal,
                                    signed,
                                );
                            }
                            let wake = if exists {
                                if (asleep_a || asleep_b) && signed < -WAKE_PENETRATION {
                                    1u32
                                } else {
                                    0u32
                                }
                            } else if signed < -WAKE_PENETRATION {
                                1u32
                            } else {
                                let a_hit = asleep_a && v_dot(rel_vel, normal) > WAKE_IMPACT_SPEED;
                                let b_hit = asleep_b
                                    && v_dot(v_neg(rel_vel), v_neg(normal)) > WAKE_IMPACT_SPEED;
                                if a_hit || b_hit { 1u32 } else { 0u32 }
                            };
                            discovered.store(base + D_IA, ia as f32);
                            discovered.store(base + D_IB, ib as f32);
                            discovered.store(base + D_TRIGGER, 0.0f32);
                            discovered.store(base + D_EXISTS, if exists { 1.0f32 } else { 0.0f32 });
                            discovered.store(base + D_WAKE, wake as f32);
                            discovered.store(base + D_MU1, mu1);
                            discovered.store(base + D_MU2, mu2);
                            discovered.store(base + D_SIGNED, signed);
                            discovered.store(base + D_NORMAL, normal[0]);
                            discovered.store(base + D_NORMAL + 1u32, normal[1]);
                            discovered.store(base + D_NORMAL + 2u32, normal[2]);
                        }
                    }
                }
            }
        }
    }
}

/// Seed the bitonic sort key/origin slots from the compacted discoveries.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "key record stride and sentinel of the sort buffer"
pub fn cs_main_bp_sort_init(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 1)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] keys: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] discovered: Storage<f32, ReadWrite>,
) {
    let cap = params.field_u32::<6>();
    let count = counters.atomic_add(COUNTER_DISCOVERED, 0u32);
    if id >= cap {
        return;
    }
    let (key, origin) = if id < count {
        let base = id * DISCOVERED_WORDS;
        let ia = discovered.load(base + D_IA) as u32;
        let ib = discovered.load(base + D_IB) as u32;
        (ia * (MAX_BODIES + 1u32) + ib, id)
    } else {
        (SORT_SENTINEL, id)
    };
    keys.store(id * 2u32, key);
    keys.store(id * 2u32 + 1u32, origin);
}

/// One bitonic compare-exchange stage over `[key, origin]` slots.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
// qual:allow(complexity, magic_numbers) reason: "bitonic stage bit fields and key/origin word slots"
pub fn cs_main_bp_sort(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<BroadphaseParams>,
    #[gpu(storage_buffer, group = 0, binding = 4)] keys: Storage<u32, ReadWrite>,
) {
    let cap = params.field_u32::<6>();
    let shifts = params.field_u32::<7>();
    let k_shift = shifts & 0xFFu32;
    let j_shift = (shifts >> 8u32) & 0xFFu32;
    let k = 1u32 << k_shift;
    let j = 1u32 << j_shift;
    let half = cap / 2u32;
    if id >= half {
        return;
    }
    let i = ((id >> j_shift) << (j_shift + 1u32)) | (id & (j - 1u32));
    if i >= cap {
        return;
    }
    let partner = i ^ j;
    let first = i * 2u32;
    let second = partner * 2u32;
    let key_first = keys.load(first);
    let key_second = keys.load(second);
    let ascending = (i & k) == 0u32;
    let exchange = if ascending {
        key_first > key_second
    } else {
        key_first < key_second
    };
    if exchange {
        let orig_first = keys.load(first + 1u32);
        let orig_second = keys.load(second + 1u32);
        keys.store(first, key_second);
        keys.store(first + 1u32, orig_second);
        keys.store(second, key_first);
        keys.store(second + 1u32, orig_first);
    }
}
