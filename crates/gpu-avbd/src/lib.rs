//! AVBD inertial solver rung 1: the device-side inertial Hessian diagonal and
//! its diagonal LDL solve, translated from stable Rust through LLVM IR.
//!
//! Rung 1 is the part of the AVBD solver that needs no contacts: one
//! invocation per body reads its mass roster entry, assembles the 6-entry
//! lumped Hessian diagonal (`m/dt²` linear, body-frame `I/dt²` angular) and
//! solves that diagonal system against the rhs entry into the delta buffer.
//! The CPU references it must agree with live in `ornis-physics`
//! (`avbd_inertial_hessian_diag`, `avbd_diag_solve_cpu`).
//!
//! Buffers are word-addressed — [`Storage`] of `f32` — because the host uploads
//! `#[repr(C)]` records, exactly as the hand written kernel read them:
//!
//! | binding | words | meaning |
//! |---|---|---|
//! | 0 | `inertia[3]`, `inv_mass` | mass roster, one record per body |
//! | 1 | `velocity[3]`, pad, `angular[3]`, pad | base residual |
//! | 2 | same as 1 | solved delta (read-write) |
//! | 3 | `count` + pad | bodies to solve |
//! | 4 | `dt` + pad | timestep |
//!
//! Statics (`inv_mass <= 0`) and a degenerate timestep assemble a zero Hessian,
//! and the diagonal solve zeroes those lanes instead of dividing — the shader
//! has no `Option`, so "no solution" and "solves to zero" are the same answer on
//! both sides of the comparison.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::acos;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::dot2;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

/// Body count uniform: the count and three pad words.
pub struct BodyCount;

impl GpuStruct for BodyCount {
    /// The count uniform is struct 0.
    const ID: u32 = 0;
    /// One `u32` and the padding the 16-byte uniform block needs.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; 4];
}

/// Timestep uniform: `dt` and three pad words.
pub struct Timestep;

impl GpuStruct for Timestep {
    /// The timestep uniform is struct 1.
    const ID: u32 = 1;
    /// One `f32` and the padding the 16-byte uniform block needs.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_F32; 4];
}

/// Words per mass roster record: `inertia` (`vec3<f32>`) then `inv_mass`.
const MASS_WORDS: u32 = 4;
/// Words per body-state record: velocity, pad, angular, pad.
const STATE_WORDS: u32 = 8;
/// Word of `inv_mass` inside a mass record.
const INV_MASS_WORD: u32 = 3;
/// First word of the angular half of a body-state record.
const ANGULAR_WORD: u32 = 4;
/// Timesteps at or below this magnitude are degenerate.
const DEGENERATE_DT2: f32 = ornis_gpu_abi::thresholds::DEGENERATE;

/// Linear Hessian entry `m/dt²`, or `0.0` for statics and a degenerate `dt`.
#[inline(always)]
fn hessian_lin(inv_mass: f32, dt: f32) -> f32 {
    let mut h = 0.0;
    if inv_mass > 0.0 {
        let dt2 = dt * dt;
        if dt2 > DEGENERATE_DT2 {
            h = 1.0 / (inv_mass * dt2);
        }
    }
    h
}

/// Angular Hessian entry `I_lane/dt²`, or `0.0` for a degenerate `dt`.
#[inline(always)]
fn hessian_ang(inertia: f32, dt: f32) -> f32 {
    let dt2 = dt * dt;
    let mut h = 0.0;
    if dt2 > DEGENERATE_DT2 {
        h = inertia / dt2;
    }
    h
}

/// Diagonal LDL solve of one lane: `r / h`, or `0.0` on a non-positive pivot.
#[inline(always)]
fn diag_solve(h: f32, r: f32) -> f32 {
    let mut x = 0.0;
    if h > DEGENERATE_DT2 {
        x = r / h;
    }
    x
}

/// Scalar AVBD dual params uniform: `beta`, `eps`, `pen_min`, `pen_max`.
pub struct DualParams;

impl GpuStruct for DualParams {
    /// The dual-params uniform is struct 2.
    const ID: u32 = 2;
    /// Four `f32` lanes.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_F32; 4];
}

/// Scalar dual update kernel. `duals`/`out_duals` are `(lambda, pen)` pairs;
/// `violations` carries C; `active` writes `1.0` if `|C| >= eps`.
// qual:api — wasm export declared by `#[gpu_entry]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_dual(
    #[gpu(storage_buffer, group = 0, binding = 0)] duals: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 1)] violations: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] out_duals: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] active: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] count: Uniform<BodyCount>,
    #[gpu(uniform, group = 0, binding = 5)] params: Uniform<DualParams>,
) {
    let index = global_invocation_lane::<0>();
    if index >= count.field_u32::<0>() {
        return;
    }
    let beta = params.field_f32::<0>();
    let eps = params.field_f32::<1>();
    let pen_min = params.field_f32::<2>();
    let pen_max = params.field_f32::<3>();
    let base = index * DUAL_WORDS;
    let lambda = duals.load(base);
    let pen = duals.load(base + 1);
    let violation = violations.load(index);
    let abs_c = if violation < 0.0 {
        -violation
    } else {
        violation
    };
    if abs_c < eps {
        out_duals.store(base, lambda);
        out_duals.store(base + 1, pen);
        active.store(index, 0.0);
    } else {
        let mut next_pen = pen + beta * abs_c;
        if next_pen < pen_min {
            next_pen = pen_min;
        }
        if next_pen > pen_max {
            next_pen = pen_max;
        }
        out_duals.store(base, lambda + pen * violation);
        out_duals.store(base + 1, next_pen);
        active.store(index, 1.0);
    }
}

/// Rung-1 kernel: inertial Hessian diagonal plus diagonal LDL, one body per
/// invocation.
///
/// The DSL version indexed by `workgroup_id`, which left 63 of every 64
/// threads idle and solved only the first `workgroups` bodies; this one uses
/// the global invocation index, so `ceil(count / 64)` workgroups cover the
/// roster.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main")]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main(
    #[gpu(storage_buffer, group = 0, binding = 0)] mass: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 1)] rhs: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] delta: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 3)] count: Uniform<BodyCount>,
    #[gpu(uniform, group = 0, binding = 4)] dt_uniform: Uniform<Timestep>,
) {
    let index = global_invocation_lane::<0>();
    if index >= count.field_u32::<0>() {
        return;
    }
    let mass_base = index * MASS_WORDS;
    let dt = dt_uniform.field_f32::<0>();
    let linear = hessian_lin(mass.load(mass_base + INV_MASS_WORD), dt);
    let state_base = index * STATE_WORDS;
    delta.store(state_base, diag_solve(linear, rhs.load(state_base)));
    delta.store(state_base + 1, diag_solve(linear, rhs.load(state_base + 1)));
    delta.store(state_base + 2, diag_solve(linear, rhs.load(state_base + 2)));
    let ang = hessian_ang(mass.load(mass_base), dt);
    let ang_y = hessian_ang(mass.load(mass_base + 1), dt);
    let ang_z = hessian_ang(mass.load(mass_base + 2), dt);
    let angular = state_base + ANGULAR_WORD;
    delta.store(angular, diag_solve(ang, rhs.load(angular)));
    delta.store(angular + 1, diag_solve(ang_y, rhs.load(angular + 1)));
    delta.store(angular + 2, diag_solve(ang_z, rhs.load(angular + 2)));
}

/// Words per staged system record: mass (4) + body state (8) + contact row (12).
const SYSTEM_WORDS: u32 = 24;
/// Word of `state.velocity.x` inside a system record.
const STATE_WORD: u32 = 4;
/// Word of `row.axis.x` inside a system record.
const ROW_WORD: u32 = 12;
/// Word of `row.pen` inside a system record.
const ROW_PEN_WORD: u32 = ROW_WORD + 3;
/// Word of `row.lever.x` inside a system record.
const ROW_LEVER_WORD: u32 = ROW_WORD + 4;
/// Word of `row.force` inside a system record.
const ROW_FORCE_WORD: u32 = ROW_WORD + 7;
/// Word of `row.sign` inside a system record.
const ROW_SIGN_WORD: u32 = ROW_WORD + 8;
/// Spatial degrees of freedom the system solves for.
const DOF: usize = 6;
/// Linear degrees of freedom: the first half of the 6-vector.
const LINEAR_DOFS: u32 = 3;
/// Offset of the angular block inside the 6-vector.
const ANGULAR_START: u32 = LINEAR_DOFS;
/// Words per `(lambda, pen)` dual pair.
const DUAL_WORDS: u32 = 2;
/// Boundary between an encoded `false` (`0.0`) and `true` (`1.0`).
const FLAG_BIAS: f32 = 0.5;
/// Words per pose record: `position.xyz`, pad, `orientation.xyzw`.
const POSE_STRIDE: u32 = 8;
/// Word of `orientation.x` inside a pose record.
const POSE_ROT_OFFSET: u32 = 4;
/// Orientation lanes in a pose record.
const ROT_LANES: u32 = 4;
/// One half, for the half-angle exponential.
const HALF: f32 = 0.5;
/// Lengths below this are treated as zero (matches the CPU `NEAR_ZERO`).
const VEC_EPS: f32 = 1e-9;
/// `pi/2`, for the `asin` identity over the SDK's `acos`.
const PI_HALF: f32 = 1.570_796_4;
/// Entries in the dense `6×6` system.
const MATRIX_ELEMS: usize = DOF * DOF;
/// Words per scalar row in the rung-3 flattened row buffer.
const ROW_WORDS: u32 = 12;
/// Word of `row.pen` inside a scalar row.
const ROW_PEN_OFFSET: u32 = 3;
/// Word of `row.lever.x` inside a scalar row.
const ROW_LEVER_OFFSET: u32 = 4;
/// Word of `row.force` inside a scalar row.
const ROW_FORCE_OFFSET: u32 = 7;
/// Word of `row.sign` inside a scalar row.
const ROW_SIGN_OFFSET: u32 = 8;
/// Word carrying pure-angular kind in scalar-row padding.
const ROW_KIND_OFFSET: u32 = 9;
/// Words per rung-3 system record: mass (4) + body state (8) + row range (2) +
/// pad (2) + inertial pose (4) + inertial rot (4) + step-start pose (4) +
/// step-start rot (4) = 32 words / 128 bytes.
const MULTI_SYSTEM_WORDS: u32 = 32;
/// Word of `row_start` inside a rung-3 system record.
const ROW_START_WORD: u32 = 12;
/// Word of `row_count` inside a rung-3 system record.
const ROW_COUNT_WORD: u32 = 13;
/// Word of `inertial.x` inside a rung-3 system record (offset 64 bytes).
const INERTIAL_WORD: u32 = 16;
/// Word of `inertial_rot.x` inside a rung-3 system record (offset 80).
const INERTIAL_ROT_WORD: u32 = 20;

/// `h[row * DOF + col]`, the dense row-major accessor both sides spell.
#[inline(always)]
fn at(matrix: &[f32; MATRIX_ELEMS], row: u32, col: u32) -> f32 {
    matrix[(row * DOF as u32 + col) as usize]
}

/// Write `h[row * DOF + col]`.
#[inline(always)]
fn put(matrix: &mut [f32; MATRIX_ELEMS], row: u32, col: u32, value: f32) {
    matrix[(row * DOF as u32 + col) as usize] = value;
}

/// Negate a 6-vector: `solve_body` solves `h · dx = -rhs`, so the residual
/// enters the LDL with the opposite sign.
#[inline(always)]
fn negate6(v: &[f32; DOF]) -> [f32; DOF] {
    let mut out = [0.0f32; DOF];
    let mut i = 0u32;
    while i < DOF as u32 {
        out[i as usize] = -v[i as usize];
        i += 1;
    }
    out
}

/// Apply the rotation increment `exp(v/2) * q` to `q` and renormalize.
///
/// Mirrors the CPU `quat_integrate` (exact exponential, not the first-order
/// chord, which loses ~|w·dt|²/2 of angle per step).
#[inline(always)]
fn quat_integrate(
    vx: f32,
    vy: f32,
    vz: f32,
    q: [f32; ROT_LANES as usize],
) -> [f32; ROT_LANES as usize] {
    let theta = length3(vx, vy, vz);
    if theta < VEC_EPS {
        return q;
    }
    let half = HALF * theta;
    let s = sin(half) / theta;
    let c = cos(half);
    let d = [vx * s, vy * s, vz * s, c];
    let out = [
        d[3] * q[0] + d[0] * q[3] + d[1] * q[2] - d[2] * q[1],
        d[3] * q[1] - d[0] * q[2] + d[1] * q[3] + d[2] * q[0],
        d[3] * q[2] + d[0] * q[1] - d[1] * q[0] + d[2] * q[3],
        d[3] * q[3] - d[0] * q[0] - d[1] * q[1] - d[2] * q[2],
    ];
    let total = sqrt(dot2(out[0], out[0], out[1], out[1]) + dot2(out[2], out[2], out[3], out[3]));
    let mut norm = [0.0f32; ROT_LANES as usize];
    if total > VEC_EPS {
        norm[0] = out[0] / total;
        norm[1] = out[1] / total;
        norm[2] = out[2] / total;
        norm[3] = out[3] / total;
    } else {
        norm[3] = 1.0;
    }
    norm
}

/// Hamilton product `a * b` on raw quaternion components.
#[inline(always)]
fn quat_mul(
    a: [f32; ROT_LANES as usize],
    b: [f32; ROT_LANES as usize],
) -> [f32; ROT_LANES as usize] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// Rotate `v` by unit quaternion `q`.
#[inline(always)]
fn quat_apply(q: [f32; ROT_LANES as usize], v: [f32; 3]) -> [f32; 3] {
    // `v' = v + 2*q.xyz × (q.xyz × v + q.w*v)`
    let qv = [q[0], q[1], q[2]];
    let t = [
        qv[1] * v[2] - qv[2] * v[1] + q[3] * v[0],
        qv[2] * v[0] - qv[0] * v[2] + q[3] * v[1],
        qv[0] * v[1] - qv[1] * v[0] + q[3] * v[2],
    ];
    [
        v[0] + 2.0 * (qv[1] * t[2] - qv[2] * t[1]),
        v[1] + 2.0 * (qv[2] * t[0] - qv[0] * t[2]),
        v[2] + 2.0 * (qv[0] * t[1] - qv[1] * t[0]),
    ]
}

/// Rotation vector of `a * conj(b)`, short path (`2*asin(|xyz|)`).
///
/// `asin(x) = pi/2 - acos(x)` because the SDK exposes `acos`, not `asin`.
#[inline(always)]
fn quat_diff(a: [f32; ROT_LANES as usize], b: [f32; ROT_LANES as usize]) -> [f32; 3] {
    let conj = [-b[0], -b[1], -b[2], b[3]];
    let r = quat_mul(a, conj);
    let mut xyz = [r[0], r[1], r[2]];
    if r[3] < 0.0 {
        xyz = [-xyz[0], -xyz[1], -xyz[2]];
    }
    let s = length3(xyz[0], xyz[1], xyz[2]);
    if s < VEC_EPS {
        return [0.0; 3];
    }
    let clamped = if s > 1.0 { 1.0 } else { s };
    let angle = 2.0 * (PI_HALF - acos(clamped));
    [xyz[0] * angle / s, xyz[1] * angle / s, xyz[2] * angle / s]
}

/// Apply the world inertia tensor `R·diag(I)·Rᵀ` to `v`, without forming the
/// matrix: `R·(I ⊙ (Rᵀ·v))`.
#[inline(always)]
fn world_inertia_apply(inertia: [f32; 3], rot: [f32; ROT_LANES as usize], v: [f32; 3]) -> [f32; 3] {
    let conj = [-rot[0], -rot[1], -rot[2], rot[3]];
    let local = quat_apply(conj, v);
    let scaled = [
        local[0] * inertia[0],
        local[1] * inertia[1],
        local[2] * inertia[2],
    ];
    quat_apply(rot, scaled)
}

/// One contact row stamped into the dense 6×6 system, exactly as
/// `avbd_stamp_row_cpu` does: `nn = sign·axis`, `t = lever × nn`, and the
/// penalty couples each (linear, angular) pair both ways.
#[inline(always)]
fn stamp(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    na: [f32; 3],
    ta: [f32; 3],
    pen: f32,
    force: f32,
) {
    let mut x = 0u32;
    while x < LINEAR_DOFS {
        let mut y = 0u32;
        while y < LINEAR_DOFS {
            let nx = na[x as usize];
            let ny = na[y as usize];
            let tx = ta[x as usize];
            let ty = ta[y as usize];
            put(h, x, y, at(h, x, y) + pen * nx * ny);
            put(
                h,
                ANGULAR_START + x,
                ANGULAR_START + y,
                at(h, ANGULAR_START + x, ANGULAR_START + y) + pen * tx * ty,
            );
            put(
                h,
                x,
                ANGULAR_START + y,
                at(h, x, ANGULAR_START + y) + pen * nx * ty,
            );
            put(
                h,
                ANGULAR_START + x,
                y,
                at(h, ANGULAR_START + x, y) + pen * tx * ny,
            );
            y += 1;
        }
        b[x as usize] += force * na[x as usize];
        b[(ANGULAR_START + x) as usize] += force * ta[x as usize];
        x += 1;
    }
}

/// Pure angular row: no linear term; `h = outer(axis, axis)`, rhs adds `f*axis`.
#[inline(always)]
fn stamp_angular(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    axis: [f32; 3],
    pen: f32,
    force: f32,
) {
    let mut x = 0u32;
    while x < LINEAR_DOFS {
        let mut y = 0u32;
        while y < LINEAR_DOFS {
            let i = ANGULAR_START + x;
            let j = ANGULAR_START + y;
            put(
                h,
                i,
                j,
                at(h, i, j) + pen * axis[x as usize] * axis[y as usize],
            );
            y += 1;
        }
        b[(ANGULAR_START + x) as usize] += force * axis[x as usize];
        x += 1;
    }
}

/// Dense LDLᵀ solve of the stamped system, mirroring `solve_6x6`: no
/// pivoting, and a non-positive pivot reports breakdown instead of producing a
/// usable answer.
///
/// The caller resolves the flag: on breakdown the delta is zeroed, because the
/// partial factorization holds garbage. Division by a non-positive pivot is
/// well-defined `f32` arithmetic here (never a trap), and its result is
/// discarded.
#[inline(always)]
fn solve(h: &[f32; MATRIX_ELEMS], b: &[f32; DOF], out: &mut [f32; DOF]) -> f32 {
    let mut l = [0.0; MATRIX_ELEMS];
    let mut d = [0.0f32; DOF];
    let mut ok = 1.0;
    let mut i = 0u32;
    while i < DOF as u32 {
        let mut j = 0u32;
        while j < DOF as u32 {
            if j <= i {
                let mut s = at(h, i, j);
                let mut k = 0u32;
                while k < DOF as u32 {
                    if k < j {
                        s -= at(&l, i, k) * d[k as usize] * at(&l, j, k);
                    }
                    k += 1;
                }
                if i == j {
                    if s <= DEGENERATE_DT2 {
                        ok = 0.0;
                    }
                    d[i as usize] = s;
                    put(&mut l, i, i, 1.0);
                }
                if i != j {
                    put(&mut l, i, j, s / d[j as usize]);
                }
            }
            j += 1;
        }
        i += 1;
    }
    // Forward substitution `L y = b`, then `D z = y`.
    let mut y = [0.0f32; DOF];
    let mut z = [0.0f32; DOF];
    let mut i = 0u32;
    while i < DOF as u32 {
        let mut s = b[i as usize];
        let mut k = 0u32;
        while k < DOF as u32 {
            if k < i {
                s -= at(&l, i, k) * y[k as usize];
            }
            k += 1;
        }
        y[i as usize] = s;
        z[i as usize] = s / d[i as usize];
        i += 1;
    }
    // Back substitution runs top-down: the translator lowers increasing
    // ranges, so count down through index arithmetic.
    let mut r = 0u32;
    while r < DOF as u32 {
        let i = DOF as u32 - 1 - r;
        let mut s = z[i as usize];
        let mut k = 0u32;
        while k < DOF as u32 {
            if k > i {
                s -= at(&l, k, i) * out[k as usize];
            }
            k += 1;
        }
        out[i as usize] = s;
        r += 1;
    }
    ok
}

/// Rung-3 kernel: inertial Hessian, any number of stamped rows per body and a
/// dense `6×6` LDL per body, one invocation per staged system.
///
/// `systems` carries mass + base residual + `row_start`/`row_count`; `rows`
/// carries all scalar constraint rows flattened in body order. The flag buffer
/// mirrors `cs_main_row`: `1.0` solved, `0.0` breakdown with a zeroed delta.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_multi")]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_multi(
    #[gpu(storage_buffer, group = 0, binding = 0)] systems: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 1)] rows: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] delta: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] ok_flags: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] count: Uniform<BodyCount>,
    #[gpu(uniform, group = 0, binding = 5)] dt_uniform: Uniform<Timestep>,
    #[gpu(storage_buffer, group = 0, binding = 6)] poses: Storage<f32, ReadWrite>,
) {
    let index = global_invocation_lane::<0>();
    if index >= count.field_u32::<0>() {
        return;
    }
    let base = index * MULTI_SYSTEM_WORDS;
    let dt = dt_uniform.field_f32::<0>();
    let linear = hessian_lin(systems.load(base + INV_MASS_WORD), dt);
    let mut h = [0.0f32; MATRIX_ELEMS];
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        // Linear diagonal `m/dt²`, angular diagonal `I_x,y,z/dt²`.
        put(&mut h, lane, lane, linear);
        put(
            &mut h,
            ANGULAR_START + lane,
            ANGULAR_START + lane,
            hessian_ang(systems.load(base + lane), dt),
        );
        lane += 1;
    }
    // Rebuild the residual from the LIVE pose, not from a staged snapshot:
    // `m/dt²·(pos − inertial)` and `I⁻¹/dt²·rotvec(q, q_inertial)`. Without
    // this the second iteration solves the same linearisation again, so ten
    // batched dispatches produce exactly the first iteration's answer.
    let pose_base = index * POSE_STRIDE;
    let pos = [
        poses.load(pose_base),
        poses.load(pose_base + 1),
        poses.load(pose_base + 2),
    ];
    let mut q = [0.0f32; ROT_LANES as usize];
    let mut lane = 0u32;
    while lane < ROT_LANES {
        q[lane as usize] = poses.load(pose_base + POSE_ROT_OFFSET + lane);
        lane += 1;
    }
    let inertial = [
        systems.load(base + INERTIAL_WORD),
        systems.load(base + INERTIAL_WORD + 1),
        systems.load(base + INERTIAL_WORD + 2),
    ];
    let mut q_inertial = [0.0f32; ROT_LANES as usize];
    let mut lane = 0u32;
    while lane < ROT_LANES {
        q_inertial[lane as usize] = systems.load(base + INERTIAL_ROT_WORD + lane);
        lane += 1;
    }
    let mut b = [0.0f32; DOF];
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        b[lane as usize] = linear * (pos[lane as usize] - inertial[lane as usize]);
        lane += 1;
    }
    let spin = quat_diff(q, q_inertial);
    let inertia = [
        systems.load(base),
        systems.load(base + 1),
        systems.load(base + 2),
    ];
    let angular = world_inertia_apply(inertia, q, spin);
    let inv_dt2 = 1.0 / (dt * dt);
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        b[(ANGULAR_START + lane) as usize] = angular[lane as usize] * inv_dt2;
        lane += 1;
    }
    let row_start = systems.load(base + ROW_START_WORD) as u32;
    let row_count = systems.load(base + ROW_COUNT_WORD) as u32;
    let mut row_index = 0u32;
    while row_index < row_count {
        let row_base = (row_start + row_index) * ROW_WORDS;
        let sign = rows.load(row_base + ROW_SIGN_OFFSET);
        let na = [
            rows.load(row_base) * sign,
            rows.load(row_base + 1) * sign,
            rows.load(row_base + 2) * sign,
        ];
        let lever = [
            rows.load(row_base + ROW_LEVER_OFFSET),
            rows.load(row_base + ROW_LEVER_OFFSET + 1),
            rows.load(row_base + ROW_LEVER_OFFSET + 2),
        ];
        let ta = [
            lever[1] * na[2] - lever[2] * na[1],
            lever[2] * na[0] - lever[0] * na[2],
            lever[0] * na[1] - lever[1] * na[0],
        ];
        let pen = rows.load(row_base + ROW_PEN_OFFSET);
        let force = rows.load(row_base + ROW_FORCE_OFFSET);
        let kind = rows.load(row_base + ROW_KIND_OFFSET);
        if kind > FLAG_BIAS {
            stamp_angular(&mut h, &mut b, na, pen, force);
        } else {
            stamp(&mut h, &mut b, na, ta, pen, force);
        }
        row_index += 1;
    }
    let mut x = [0.0f32; DOF];
    // The CPU `solve_body` solves `h · dx = -rhs` (the Newton step against the
    // assembled residual), so the negated residual is what has to go in.
    // Solving `h · dx = +rhs` moves the body the wrong way and diverges.
    let neg = negate6(&b);
    let ok = solve(&h, &neg, &mut x);
    let state = index * STATE_WORDS;
    if ok > FLAG_BIAS {
        delta.store(state, x[0]);
        delta.store(state + 1, x[1]);
        delta.store(state + 2, x[2]);
        delta.store(state + ANGULAR_WORD, x[3]);
        delta.store(state + ANGULAR_WORD + 1, x[4]);
        delta.store(state + ANGULAR_WORD + 2, x[5]);
        ok_flags.store(index, 1.0);
        // Integrate the pose in place: the next sweep reads it, so a device
        // loop runs ITERS sweeps from one submission.
        let p = index * POSE_STRIDE;
        poses.store(p, poses.load(p) + x[0]);
        poses.store(p + 1, poses.load(p + 1) + x[1]);
        poses.store(p + 2, poses.load(p + 2) + x[2]);
        let q = quat_integrate(x[3], x[4], x[5], {
            let mut q = [0.0f32; ROT_LANES as usize];
            let mut lane = 0u32;
            while lane < ROT_LANES {
                q[lane as usize] = poses.load(p + POSE_ROT_OFFSET + lane);
                lane += 1;
            }
            q
        });
        let mut lane = 0u32;
        while lane < ROT_LANES {
            poses.store(p + POSE_ROT_OFFSET + lane, q[lane as usize]);
            lane += 1;
        }
    }
    if ok <= FLAG_BIAS {
        delta.store(state, 0.0);
        delta.store(state + 1, 0.0);
        delta.store(state + 2, 0.0);
        delta.store(state + ANGULAR_WORD, 0.0);
        delta.store(state + ANGULAR_WORD + 1, 0.0);
        delta.store(state + ANGULAR_WORD + 2, 0.0);
        ok_flags.store(index, 0.0);
    }
}

/// Rung-2 kernel: inertial Hessian, one stamped contact row and a dense
/// `6×6` LDL per body, one invocation per staged system.
///
/// The flag buffer carries the breakdown signal (`1.0` solved, `0.0` with a
/// zeroed delta), so the host can mirror the CPU `Option` without reading a
/// sentinel out of the solution.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_row")]`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_row(
    #[gpu(storage_buffer, group = 0, binding = 0)] systems: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 1)] delta: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 2)] ok_flags: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 3)] count: Uniform<BodyCount>,
    #[gpu(uniform, group = 0, binding = 4)] dt_uniform: Uniform<Timestep>,
) {
    let index = global_invocation_lane::<0>();
    if index >= count.field_u32::<0>() {
        return;
    }
    let base = index * SYSTEM_WORDS;
    let dt = dt_uniform.field_f32::<0>();
    let linear = hessian_lin(systems.load(base + INV_MASS_WORD), dt);
    let mut h = [0.0f32; MATRIX_ELEMS];
    put(&mut h, 0, 0, linear);
    put(&mut h, 1, 1, linear);
    put(&mut h, 2, 2, linear);
    put(&mut h, 3, 3, hessian_ang(systems.load(base), dt));
    put(&mut h, 4, 4, hessian_ang(systems.load(base + 1), dt));
    put(&mut h, 5, 5, hessian_ang(systems.load(base + 2), dt));
    let mut b = [0.0f32; DOF];
    b[0] = systems.load(base + STATE_WORD);
    b[1] = systems.load(base + STATE_WORD + 1);
    b[2] = systems.load(base + STATE_WORD + 2);
    b[3] = systems.load(base + STATE_WORD + ANGULAR_WORD);
    b[4] = systems.load(base + STATE_WORD + ANGULAR_WORD + 1);
    b[5] = systems.load(base + STATE_WORD + ANGULAR_WORD + 2);
    // `nn = sign·axis`, `t = lever × nn` — written lane by lane so no helper
    // returns an aggregate.
    let sign = systems.load(base + ROW_SIGN_WORD);
    let na = [
        systems.load(base + ROW_WORD) * sign,
        systems.load(base + ROW_WORD + 1) * sign,
        systems.load(base + ROW_WORD + 2) * sign,
    ];
    let lever = [
        systems.load(base + ROW_LEVER_WORD),
        systems.load(base + ROW_LEVER_WORD + 1),
        systems.load(base + ROW_LEVER_WORD + 2),
    ];
    let ta = [
        lever[1] * na[2] - lever[2] * na[1],
        lever[2] * na[0] - lever[0] * na[2],
        lever[0] * na[1] - lever[1] * na[0],
    ];
    stamp(
        &mut h,
        &mut b,
        na,
        ta,
        systems.load(base + ROW_PEN_WORD),
        systems.load(base + ROW_FORCE_WORD),
    );
    let mut x = [0.0f32; DOF];
    // The CPU `solve_body` solves `h · dx = -rhs` (the Newton step against the
    // assembled residual), so the negated residual is what has to go in.
    // Solving `h · dx = +rhs` moves the body the wrong way and diverges.
    let neg = negate6(&b);
    let ok = solve(&h, &neg, &mut x);
    let state = index * STATE_WORDS;
    if ok > FLAG_BIAS {
        delta.store(state, x[0]);
        delta.store(state + 1, x[1]);
        delta.store(state + 2, x[2]);
        delta.store(state + ANGULAR_WORD, x[3]);
        delta.store(state + ANGULAR_WORD + 1, x[4]);
        delta.store(state + ANGULAR_WORD + 2, x[5]);
        ok_flags.store(index, 1.0);
    }
    if ok <= FLAG_BIAS {
        delta.store(state, 0.0);
        delta.store(state + 1, 0.0);
        delta.store(state + 2, 0.0);
        delta.store(state + ANGULAR_WORD, 0.0);
        delta.store(state + ANGULAR_WORD + 1, 0.0);
        delta.store(state + ANGULAR_WORD + 2, 0.0);
        ok_flags.store(index, 0.0);
    }
}
