// qual:allow(srp, file_length=1870) reason: "one GPU chain kernel: the ABA passes, the ragdoll drive and the pose record share one word contract; splitting them would scatter the layout"
// qual:allow(srp, max_independent_clusters=11) reason: "word I/O, scalar helpers, the drive, the three ABA passes, the tether, resync, integration and the pose record are the stages of one kernel"
//! GPU ragdoll chain tick: hinge drives, the Featherstone ABA passes and
//! semi-implicit integration, one invocation per chain.
//!
//! One invocation owns a whole chain, so links are visited in the host's
//! outward order and every parent value is ready before a child reads it —
//! no cross-invocation ordering is needed. The kernel mirrors
//! `ornis-physics`'s `FeatherstoneEngine` operation for operation (the
//! reduced-coordinate ABA of `crates/physics/src/articulated.rs`) and the
//! ragdoll drive of `crates/app/src/ragdoll_sync.rs`: the servo target is
//! the animated local rotation projected on the hinge axis, computed here
//! from the raw animation rotation instead of on the CPU.
//!
//! Buffers are word-addressed `u32` storage: the host stages `f32` bits,
//! exactly like the AVBD kernels. Layout constants live here and the host
//! module (`ornis-physics`'s `gpu::aba`) asserts its records against them.
//!
//! One invocation is one fixed chain tick: the host dispatches it only in
//! the modes that step the chain (`Physical`/`Blend`; `Animated` never
//! steps, ABA has no sleeping).
//!
//! Slice scope (documented limits of this kernel):
//! - joints: revolute, fixed and a floating root (6-DOF);
//! - external contact impulses ride the state record (`S_EXT_*`) exactly
//!   like the CPU `ext_impulses`: `impulse / dt` in the bias force of one
//!   step, consumed once;
//! - the floating root's servo tether is the CPU `base_tether` (PD pull to
//!   the captured pose, acceleration- or force-based); the target is the one
//!   staged on the constant record, so a host that moves the tether writes
//!   that record (`GpuAbaChain::set_tether_pose`) instead of recapturing;
//! - `resync_coordinates` is repeated at the start of every tick, so a host
//!   teleport of a body pose re-derives the generalized coordinate like the
//!   CPU step;
//! - the pose output (`ABA_POSE`, `POSE_WORDS` per joint) is the §4.1
//!   local pose of every bone in the GPU IK pass's ragdoll record layout:
//!   a plain GPU copy feeds the pass, no readback. `P_POSE_JOINTS == 0`
//!   disables the write.

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::StorageAccess;
use ornis_gpu_shader::acos;
use ornis_gpu_shader::atan2;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::exp;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

// ── Bindings of the entry ─────────────────────────────────────────────

/// Binding 0: dispatch parameters (`P_*` words).
pub const ABA_PARAMS: u32 = 0;
/// Binding 1: per-link constant joint frames (`C_WORDS` each, read-only).
pub const ABA_CONSTANTS: u32 = 1;
/// Binding 2: per-link live state (`S_WORDS` each, read-write).
pub const ABA_STATE: u32 = 2;
/// Binding 3: solver scratch (read-write).
pub const ABA_SCRATCH: u32 = 3;
/// Binding 4: per-joint pose output (`POSE_WORDS` each, read-write) — the
/// ragdoll §4.1 local pose in the GPU IK pass's ragdoll record layout.
pub const ABA_POSE: u32 = 4;

// ── Dispatch parameters ──────────────────────────────────────────────

/// Link count of the chain.
pub const P_LINKS: u32 = 0;
/// Word offset of this chain's scratch region.
pub const P_SCRATCH: u32 = 1;
/// Word offset of the outward link order inside the params buffer.
pub const P_ORDER: u32 = 2;
/// Joint count of the pose output (`0` disables the pose write).
pub const P_POSE_JOINTS: u32 = 3;
/// Gravity `xyz` (m/s²).
pub const P_GRAVITY: u32 = 4;
/// Fixed timestep (s).
pub const P_DT: u32 = 7;
/// Default word offset of the order array (the host may override it).
pub const P_ORDER_BASE: u32 = 8;

/// Joint kind code: welded link (no generalized coordinate).
pub const KIND_FIXED: u32 = 0;
/// Joint kind code: revolute hinge (one generalized coordinate).
pub const KIND_REVOLUTE: u32 = 1;
/// Joint kind code: free 6-DOF root.
pub const KIND_FLOATING: u32 = 2;
/// No parent / absent slot.
pub const NONE: u32 = 0xFFFF_FFFF;

// ── Per-link constant record ────────────────────────────────────────

/// Parent link index (`NONE` at the root).
pub const C_PARENT: u32 = 0;
/// Joint kind (`KIND_*`).
pub const C_KIND: u32 = 1;
/// Hinge axis in the parent frame (unit).
pub const C_AXIS: u32 = 2;
/// Constant parent-to-child rotation at assembly.
pub const C_QOFF: u32 = 5;
/// Joint center in the parent frame.
pub const C_RPJ: u32 = 9;
/// Child-COM offset in the assembly parent frame.
pub const C_S0: u32 = 12;
/// Joint motion subspace, angular part in the child frame.
pub const C_SANG: u32 = 15;
/// Joint motion subspace, linear part.
pub const C_LINEAR: u32 = 18;
/// Twist at assembly (rad).
pub const C_REF: u32 = 21;
/// Viscous damping torque per rad/s.
pub const C_DAMPING: u32 = 22;
/// Smooth Coulomb friction budget.
pub const C_FRICTION: u32 = 23;
/// Travel-window presence (`0`/`1`).
pub const C_LIMIT: u32 = 24;
/// Travel-window lower bound (rad).
pub const C_LIM_LO: u32 = 25;
/// Travel-window upper bound (rad).
pub const C_LIM_HI: u32 = 26;
/// Link mass (kg).
pub const C_MASS: u32 = 27;
/// Principal inertia diagonal.
pub const C_INERTIA: u32 = 29;
/// Assembly motor presence (`0`/`1`).
pub const C_SPEC: u32 = 36;
/// Assembly motor kind (`0` velocity, `1` position, `2` servo).
pub const C_SPEC_KIND: u32 = 37;
/// Assembly motor position target.
pub const C_SPEC_POS: u32 = 38;
/// Assembly motor velocity target.
pub const C_SPEC_TVEL: u32 = 39;
/// Assembly motor stiffness.
pub const C_SPEC_STIFF: u32 = 40;
/// Assembly motor damping.
pub const C_SPEC_DAMP: u32 = 41;
/// Assembly motor force budget.
pub const C_SPEC_MAX: u32 = 42;
/// Assembly motor model (`0` acceleration, `1` force).
pub const C_SPEC_MODEL: u32 = 43;
/// Fixed-joint relative position.
pub const C_REL_P: u32 = 44;
/// Fixed-joint relative rotation `xyzw`.
pub const C_REL_Q: u32 = 47;
/// Floating-root tether position: the pose captured when the servo was set.
pub const C_TETHER_P: u32 = 51;
/// Floating-root tether rotation `xyzw` (captured with the position).
pub const C_TETHER_Q: u32 = 54;
/// Hinge axis of the ragdoll bone in its bind frame (drive projection).
pub const C_DRIVE_AXIS: u32 = 58;
/// Skeleton rest rotation `xyzw` of the bone's joint (drive projection).
pub const C_REST_R: u32 = 61;
/// Servo stiffness of the ragdoll drive (1/s²).
pub const C_DRIVE_STIFF: u32 = 65;
/// Servo damping of the ragdoll drive.
pub const C_MOTOR_DAMP: u32 = 66;
/// Torque budget of the ragdoll drive.
pub const C_MOTOR_MAX: u32 = 67;
/// Parent link of the bone's pose record (`NONE` at the chain root).
pub const C_POSE_PARENT: u32 = 68;
/// Accumulated bind scale of the parent bone (`xyz`): the inverse seam of
/// the pose record divides it out (rigid bodies carry no scale).
pub const C_POSE_SCALE: u32 = 69;
/// Output joint slot of the bone's pose record (`NONE`: no record).
pub const C_POSE_SLOT: u32 = 72;
/// Words per constant record.
pub const C_WORDS: u32 = 73;

// ── Per-link state record ───────────────────────────────────────────

/// Generalized position (revolute: rad from assembly).
pub const S_Q: u32 = 0;
/// Generalized velocity (rad/s).
pub const S_QD: u32 = 1;
/// Body position (COM, world).
pub const S_POS: u32 = 2;
/// Body orientation `xyzw`.
pub const S_QUAT: u32 = 5;
/// Body linear velocity (world).
pub const S_LINVEL: u32 = 9;
/// Body angular velocity (world).
pub const S_ANGVEL: u32 = 12;
/// Consumed body torque (world, cleared by the step).
pub const S_TORQUE: u32 = 15;
/// Servo override presence (`0`/`1`).
pub const S_SERVO: u32 = 18;
/// Servo override kind (`0` velocity, `1` position, `2` servo).
pub const S_SERVO_KIND: u32 = 19;
/// Servo override position target.
pub const S_SERVO_POS: u32 = 20;
/// Servo override velocity target.
pub const S_SERVO_TVEL: u32 = 21;
/// Servo override stiffness.
pub const S_SERVO_STIFF: u32 = 22;
/// Servo override damping.
pub const S_SERVO_DAMP: u32 = 23;
/// Servo override force budget.
pub const S_SERVO_MAX: u32 = 24;
/// Servo override model (`0` acceleration, `1` force).
pub const S_SERVO_MODEL: u32 = 25;
/// Animated local rotation `xyzw` of the bone (drive input, §4.2).
pub const S_ANIM: u32 = 26;
/// Live blend weight of the bone (`1` = physics owns the joint).
pub const S_WEIGHT: u32 = 30;
/// External contact impulse, angular part (world, N·m·s): the pending
/// `ext_impulses` torque, consumed by the next step.
pub const S_EXT_ANG: u32 = 32;
/// External contact impulse, linear part (world, N·s).
pub const S_EXT_LIN: u32 = 35;
/// Words per state record.
pub const S_WORDS: u32 = 38;

// ── Pose output record ─────────────────────────────────────────────

/// Words per pose record: translation `vec4`, rotation `vec4`, weight
/// `vec4` — the `IkRagdollJoint` layout of the GPU IK pass.
pub const POSE_WORDS: u32 = 12;
/// Pose record translation lane (`xyz`, `w` padding).
pub const POSE_T: u32 = 0;
/// Pose record rotation lane (`xyzw`).
pub const POSE_R: u32 = 4;
/// Pose record weight lane (`x` weight, rest padding).
pub const POSE_W: u32 = 8;

// ── Scratch layout ──────────────────────────────────────────────────

/// Plücker transform rotation, three columns.
pub const L_XE: u32 = 0;
/// Plücker transform translation.
pub const L_XR: u32 = 9;
/// Joint motion subspace.
pub const L_S: u32 = 12;
/// Spatial velocity.
pub const L_V: u32 = 18;
/// Joint velocity-product term.
pub const L_CJ: u32 = 24;
/// Articulated inertia (6×6, row-major).
pub const L_IA: u32 = 30;
/// Articulated bias force.
pub const L_PA: u32 = 66;
/// `U = IA·S`.
pub const L_U: u32 = 72;
/// `D = S'·U`.
pub const L_D: u32 = 78;
/// `u = tau − S'·pA`.
pub const L_UU: u32 = 79;
/// Generalized acceleration of the link.
pub const L_ACC: u32 = 80;
/// Spatial acceleration of the link frame.
pub const L_AL: u32 = 86;
/// Words of scratch per link.
pub const L_WORDS: u32 = 92;

/// Chain-level temporary block, after the per-link regions.
/// Six `f32` scratch lanes.
pub const T_SIX: u32 = 0;
/// Six more scratch lanes.
pub const T_SIX_B: u32 = 6;
/// Augmented 6×7 elimination matrix of the floating-root solve.
pub const T_SOLVE: u32 = 12;
/// Words of the chain temporary block.
pub const T_WORDS: u32 = 54;

/// Joint inertia floor (`MIN_JOINT_INERTIA`).
const MIN_JOINT_INERTIA: f32 = 1e-12;
/// Coulomb smoothing scale (rad/s).
const FRICTION_SMOOTH: f32 = 0.02;
/// Pivot floor of the 6×6 solve.
const PIVOT_ABS_FLOOR: f32 = 1e-30;
/// Angular speed below which integration keeps the quaternion.
const ANGULAR_SPEED_FLOOR: f32 = 1e-12;
/// Half-angle factor.
const HALF: f32 = 0.5;
/// Lanes of a 3-vector.
const VEC3_LANES: u32 = 3;
/// Rows of the 6×6 spatial system.
const DOF: u32 = 6;
/// Columns of the augmented 6×7 elimination matrix.
const AUGMENTED: u32 = 7;
/// Finiteness bound (`ornis_gpu_ik`'s `FINITE_BOUND`: exact `f32::MAX` prints
/// one ulp differently across platforms).
const FINITE_BOUND: f32 = 1.0e30;
/// Half-angle below which the tether attitude error is zero (`base_tether`).
const SMALL_HALF_ANGLE: f32 = 1e-6;
/// Floor under `sin(half)` when the tether turns a quaternion delta into an
/// axis-angle.
const SIN_HALF_FLOOR: f32 = 1e-9;

// ── Word I/O ────────────────────────────────────────────────────────

/// Reads an `f32` word.
#[inline(always)]
fn load_f32<const B: u32, A: StorageAccess>(source: &Storage<u32, 0, B, A>, at: u32) -> f32 {
    f32::from_bits(source.load(at))
}

/// Writes an `f32` word.
#[inline(always)]
fn store_f32<const B: u32>(dest: &Storage<u32, 0, B, ReadWrite>, at: u32, value: f32) {
    dest.store(at, value.to_bits());
}

/// Reads three lanes at `at` as one vector (one statement, so the repeated
/// lane run never becomes a DRY fragment).
fn load_vec3<const B: u32, A: StorageAccess>(
    source: &Storage<u32, 0, B, A>,
    at: u32,
) -> ornis_gpu_shader::Vec3 {
    ornis_gpu_shader::Vec3::new(
        load_f32(source, at),
        load_f32(source, at + 1),
        load_f32(source, at + 2),
    )
}

/// Writes three lanes at `at`.
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_vec3<const B: u32>(
    dest: &Storage<u32, 0, B, ReadWrite>,
    at: u32,
    value: ornis_gpu_shader::Vec3,
) {
    let lanes = [value.x, value.y, value.z];
    let mut lane = 0u32;
    while lane < VEC3_LANES {
        store_f32(dest, at + lane, lanes[lane as usize]);
        lane += 1;
    }
}

// ── Scalar helpers ─────────────────────────────────────────────────

/// `a` when `a > b`, else `b`.
fn max_f32(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// `value` clamped to `low..=high`.
fn clamp_f32(value: f32, low: f32, high: f32) -> f32 {
    let mut out = value;
    if out < low {
        out = low;
    }
    if out > high {
        out = high;
    }
    out
}

/// Absolute value.
fn abs_f32(value: f32) -> f32 {
    if value < 0.0 { -value } else { value }
}

/// Whether `value` is finite (`1`) or not (`0`).
fn finite(value: f32) -> u32 {
    let mut out = 0;
    if abs_f32(value) <= FINITE_BOUND {
        out = 1;
    }
    out
}

/// Hyperbolic tangent through [`exp`] (`tanh(x) = 1 − 2/(e^{2x} + 1)`;
/// the CPU `f32::tanh` is libm, so the host and device agree to rounding).
fn tanh_f32(value: f32) -> f32 {
    1.0 - 2.0 / (exp(value * 2.0) + 1.0)
}

/// `q.rotate(v).x` (glam's `mul_vec3`).
// qual:allow(dry, duplicate) reason: "the three lanes of one quaternion rotation are the same formula on x/y/z; a loop would hide the lane math"
// qual:allow(srp, max_parameters=7) reason: "the quaternion lanes plus the vector lanes: one rotation"
fn rotate_x(qx: f32, qy: f32, qz: f32, qw: f32, vx: f32, vy: f32, vz: f32) -> f32 {
    let b2 = qx * qx + qy * qy + qz * qz;
    let vd = vx * qx + vy * qy + vz * qz;
    let cross = qy * vz - qz * vy;
    vx * (qw * qw - b2) + qx * (vd * 2.0) + cross * (qw * 2.0)
}

/// `q.rotate(v).y` (glam's `mul_vec3`).
// qual:allow(dry, duplicate) reason: "the three lanes of one quaternion rotation are the same formula on x/y/z; a loop would hide the lane math"
// qual:allow(srp, max_parameters=7) reason: "the quaternion lanes plus the vector lanes: one rotation"
fn rotate_y(qx: f32, qy: f32, qz: f32, qw: f32, vx: f32, vy: f32, vz: f32) -> f32 {
    let b2 = qx * qx + qy * qy + qz * qz;
    let vd = vx * qx + vy * qy + vz * qz;
    let cross = qz * vx - qx * vz;
    vy * (qw * qw - b2) + qy * (vd * 2.0) + cross * (qw * 2.0)
}

/// `q.rotate(v).z` (glam's `mul_vec3`).
// qual:allow(dry, duplicate) reason: "the three lanes of one quaternion rotation are the same formula on x/y/z; a loop would hide the lane math"
// qual:allow(srp, max_parameters=7) reason: "the quaternion lanes plus the vector lanes: one rotation"
fn rotate_z(qx: f32, qy: f32, qz: f32, qw: f32, vx: f32, vy: f32, vz: f32) -> f32 {
    let b2 = qx * qx + qy * qy + qz * qz;
    let vd = vx * qx + vy * qy + vz * qz;
    let cross = qx * vy - qy * vx;
    vz * (qw * qw - b2) + qz * (vd * 2.0) + cross * (qw * 2.0)
}

/// Stores `Mat3::from_quat(q)` column by column at `at`.
// qual:allow(complexity, magic_numbers) reason: "column and lane indices of the 3×3 layout: the layout is the subject"
// qual:allow(srp, max_parameters=6) reason: "the buffer, the address and the four quaternion lanes"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_mat3_from_quat(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    at: u32,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
) {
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
    store_f32(scratch, at, 1.0 - (yy + zz));
    store_f32(scratch, at + 1, xy + wz);
    store_f32(scratch, at + 2, xz - wy);
    store_f32(scratch, at + 3, xy - wz);
    store_f32(scratch, at + 4, 1.0 - (xx + zz));
    store_f32(scratch, at + 5, yz + wx);
    store_f32(scratch, at + 6, xz + wy);
    store_f32(scratch, at + 7, yz - wx);
    store_f32(scratch, at + 8, 1.0 - (xx + yy));
}

/// Element `(row, col)` of the Plücker motion matrix
/// `X = [[E, 0], [−E·skew(r), E]]` stored at `link`.
// qual:allow(complexity, max_cognitive=54) reason: "the four block cases of the Plücker matrix plus the skew columns: one read, branch for branch"
// qual:allow(complexity, max_nesting_depth=7) reason: "block case → lane case → skew entry: the matrix's own shape"
// qual:allow(complexity, magic_numbers) reason: "3×3 block indices and the 3-lane vector width: the layout is the subject"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn xup_element(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link: u32,
    row: u32,
    col: u32,
) -> f32 {
    let mut value = 0.0;
    if row < 3 {
        if col < 3 {
            value = load_f32(scratch, link + L_XE + col * 3 + row);
        }
    } else if col < 3 {
        let rx = load_f32(scratch, link + L_XR);
        let ry = load_f32(scratch, link + L_XR + 1);
        let rz = load_f32(scratch, link + L_XR + 2);
        let r = row - 3;
        let mut sum = 0.0;
        let mut k = 0u32;
        while k < 3 {
            let mut sk = 0.0;
            if k == 0 {
                if col == 0 {
                    sk = 0.0;
                } else if col == 1 {
                    sk = -rz;
                } else {
                    sk = ry;
                }
            } else if k == 1 {
                if col == 0 {
                    sk = rz;
                } else if col == 1 {
                    sk = 0.0;
                } else {
                    sk = -rx;
                }
            } else if col == 0 {
                sk = -ry;
            } else if col == 1 {
                sk = rx;
            }
            sum += load_f32(scratch, link + L_XE + k * 3 + r) * sk;
            k += 1;
        }
        value = -sum;
    } else {
        value = load_f32(scratch, link + L_XE + (col - 3) * 3 + (row - 3));
    }
    value
}

/// Stores the Plücker transform of `link` (`FeatherstoneEngine::xup`):
/// columns of `E` and the origin shift `r`.
///
/// The joint-type branch writes scalar locals only and stores once at the
/// end: a struct selected across a branch lowers to a `memcpy` the
/// translator rejects.
// qual:allow(complexity, magic_numbers) reason: "spatial lane indices and quaternion lanes: the word layout is the subject"
// qual:allow(dry, fragment) reason: "the seam quaternion and its matrix form are written out: a helper would return an aggregate across a branch"
// qual:allow(srp, max_parameters=6) reason: "the buffers, the link and its two record bases"
fn store_xup(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    link: u32,
    cbase: u32,
    sbase: u32,
) {
    let kind = constants.load(cbase + C_KIND);
    let axis = load_vec3(constants, cbase + C_AXIS);
    let q = load_f32(state, sbase + S_Q);
    // Every branch below assigns the rotation; the shift stays zero on a
    // floating root.
    let ex;
    let ey;
    let ez;
    let ew;
    let mut rx = 0.0;
    let mut ry = 0.0;
    let mut rz = 0.0;
    if kind == KIND_REVOLUTE {
        let half = q * HALF;
        let s = sin(half);
        let c = cos(half);
        let rqx = axis.x * s;
        let rqy = axis.y * s;
        let rqz = axis.z * s;
        let s0x = load_f32(constants, cbase + C_S0);
        let s0y = load_f32(constants, cbase + C_S0 + 1);
        let s0z = load_f32(constants, cbase + C_S0 + 2);
        let b2 = rqx * rqx + rqy * rqy + rqz * rqz;
        let vd = s0x * rqx + s0y * rqy + s0z * rqz;
        let cx = rqy * s0z - rqz * s0y;
        let cy = rqz * s0x - rqx * s0z;
        let cz = rqx * s0y - rqy * s0x;
        let w2 = c * c - b2;
        rx = load_f32(constants, cbase + C_RPJ) + (s0x * w2 + rqx * (vd * 2.0) + cx * (c * 2.0));
        ry =
            load_f32(constants, cbase + C_RPJ + 1) + (s0y * w2 + rqy * (vd * 2.0) + cy * (c * 2.0));
        rz =
            load_f32(constants, cbase + C_RPJ + 2) + (s0z * w2 + rqz * (vd * 2.0) + cz * (c * 2.0));
        let nhalf = -q * HALF;
        let ns = sin(nhalf);
        let nc = cos(nhalf);
        let qox = load_f32(constants, cbase + C_QOFF);
        let qoy = load_f32(constants, cbase + C_QOFF + 1);
        let qoz = load_f32(constants, cbase + C_QOFF + 2);
        let qow = load_f32(constants, cbase + C_QOFF + 3);
        // q_off.conjugate() · from_axis_angle(axis, −q).
        ex = qow * (axis.x * ns) + (-qox) * nc + (-qoy) * (axis.z * ns) - (-qoz) * (axis.y * ns);
        ey = qow * (axis.y * ns) - (-qox) * (axis.z * ns) + (-qoy) * nc + (-qoz) * (axis.x * ns);
        ez = qow * (axis.z * ns) + (-qox) * (axis.y * ns) - (-qoy) * (axis.x * ns) + (-qoz) * nc;
        ew = qow * nc - (-qox) * (axis.x * ns) - (-qoy) * (axis.y * ns) - (-qoz) * (axis.z * ns);
    } else if kind == KIND_FLOATING {
        let bx = load_f32(state, sbase + S_QUAT);
        let by = load_f32(state, sbase + S_QUAT + 1);
        let bz = load_f32(state, sbase + S_QUAT + 2);
        let bw = load_f32(state, sbase + S_QUAT + 3);
        ex = -bx;
        ey = -by;
        ez = -bz;
        ew = bw;
    } else {
        ex = -load_f32(constants, cbase + C_REL_Q);
        ey = -load_f32(constants, cbase + C_REL_Q + 1);
        ez = -load_f32(constants, cbase + C_REL_Q + 2);
        ew = load_f32(constants, cbase + C_REL_Q + 3);
        rx = load_f32(constants, cbase + C_REL_P);
        ry = load_f32(constants, cbase + C_REL_P + 1);
        rz = load_f32(constants, cbase + C_REL_P + 2);
    }
    store_mat3_from_quat(scratch, link + L_XE, ex, ey, ez, ew);
    store_vec3(
        scratch,
        link + L_XR,
        ornis_gpu_shader::Vec3::new(rx, ry, rz),
    );
}

/// Stores the joint motion subspace of `link` (`joint_subspace`).
// qual:allow(complexity, magic_numbers) reason: "angular/linear halves of the joint subspace"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_subspace(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    link: u32,
    cbase: u32,
) {
    let kind = constants.load(cbase + C_KIND);
    let mut k = 0u32;
    while k < DOF {
        let mut value = 0.0;
        if kind == KIND_REVOLUTE {
            if k < 3 {
                value = load_f32(constants, cbase + C_SANG + k);
            } else {
                value = load_f32(constants, cbase + C_LINEAR + (k - 3));
            }
        }
        store_f32(scratch, link + L_S + k, value);
        k += 1;
    }
}

/// Stores `X·v` (the Plücker motion transform applied to `v`) at `out`.
/// `source` is `v`'s word address and `has_source` selects it (`0` reads a
/// zero vector).
// qual:allow(complexity, magic_numbers) reason: "angular/linear halves of a spatial vector: lanes 3 and 6 are the layout"
// qual:allow(dry, fragment) reason: "the three spatial lanes are written one by one: a loop over storage addresses would obscure the layout"
fn apply_motion_store(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link: u32,
    source: u32,
    has_source: u32,
    out: u32,
) {
    let mut w = ornis_gpu_shader::Vec3::new(0.0, 0.0, 0.0);
    let mut l = ornis_gpu_shader::Vec3::new(0.0, 0.0, 0.0);
    if has_source != 0 {
        w = load_vec3(scratch, source);
        l = load_vec3(scratch, source + 3);
    }
    let r = load_vec3(scratch, link + L_XR);
    let (wxr0, wxr1, wxr2) = (
        w.y * r.z - w.z * r.y,
        w.z * r.x - w.x * r.z,
        w.x * r.y - w.y * r.x,
    );
    let mut j = 0u32;
    while j < VEC3_LANES {
        // E·w takes row `j` of E: a tuple keeps the three column reads one
        // statement (a lane-by-lane run would read as a DRY fragment).
        let (e0, e1, e2) = (
            load_f32(scratch, link + L_XE + j),
            load_f32(scratch, link + L_XE + 3 + j),
            load_f32(scratch, link + L_XE + 6 + j),
        );
        store_f32(scratch, out + j, e0 * w.x + e1 * w.y + e2 * w.z);
        store_f32(
            scratch,
            out + 3 + j,
            e0 * (l.x + wxr0) + e1 * (l.y + wxr1) + e2 * (l.z + wxr2),
        );
        j += 1;
    }
}

/// Stores `X'·f` (the transposed transform applied to a force) at `out`.
// qual:allow(complexity, magic_numbers) reason: "moment/force halves of a spatial vector: lane 3 is the layout"
// qual:allow(dry, fragment) reason: "the three spatial lanes are written one by one: a loop over storage addresses would obscure the layout"
fn apply_force_t_store(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link: u32,
    force: u32,
    out: u32,
) {
    let n = load_vec3(scratch, force);
    let f = load_vec3(scratch, force + 3);
    let r = load_vec3(scratch, link + L_XR);
    let mut j = 0u32;
    while j < VEC3_LANES {
        let c = load_vec3(scratch, link + L_XE + j * 3);
        store_f32(scratch, out + 3 + j, c.x * f.x + c.y * f.y + c.z * f.z);
        j += 1;
    }
    let fa = load_vec3(scratch, out + 3);
    let (m0, m1, m2) = (
        r.y * fa.z - r.z * fa.y,
        r.z * fa.x - r.x * fa.z,
        r.x * fa.y - r.y * fa.x,
    );
    let mut k = 0u32;
    while k < VEC3_LANES {
        let c = load_vec3(scratch, link + L_XE + k * 3);
        let n_lane = c.x * n.x + c.y * n.y + c.z * n.z;
        let m = if k == 0 {
            m0
        } else if k == 1 {
            m1
        } else {
            m2
        };
        store_f32(scratch, out + k, n_lane + m);
        k += 1;
    }
}

/// Torque of one hinge (`joint_torque`): damping + smooth friction + the
/// servo override (else the assembly motor).
// qual:allow(complexity, magic_numbers) reason: "motor lane offsets of the shared servo/spec record"
// qual:allow(srp, max_parameters=6) reason: "the constant and state buffers, the two record bases, the joint inertia and the step"
fn joint_torque(
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    cbase: u32,
    sbase: u32,
    d: f32,
    h: f32,
) -> f32 {
    let q = load_f32(state, sbase + S_Q);
    let qd = load_f32(state, sbase + S_QD);
    let damping = load_f32(constants, cbase + C_DAMPING);
    let friction = load_f32(constants, cbase + C_FRICTION);
    let mut tau = -damping * qd - friction * tanh_f32(qd / FRICTION_SMOOTH);
    let servo = state.load(sbase + S_SERVO);
    let mut present = 0u32;
    let mut kind = 0u32;
    let mut target_pos = 0.0;
    let mut tvel = 0.0;
    let mut stiffness = 0.0;
    let mut drive_damping = 0.0;
    let mut max_force = 0.0;
    let mut model = 0u32;
    if servo != 0 {
        present = 1;
        kind = state.load(sbase + S_SERVO_KIND);
        target_pos = load_f32(state, sbase + S_SERVO_POS);
        tvel = load_f32(state, sbase + S_SERVO_TVEL);
        stiffness = load_f32(state, sbase + S_SERVO_STIFF);
        drive_damping = load_f32(state, sbase + S_SERVO_DAMP);
        max_force = load_f32(state, sbase + S_SERVO_MAX);
        model = state.load(sbase + S_SERVO_MODEL);
    } else if constants.load(cbase + C_SPEC) != 0 {
        present = 1;
        kind = constants.load(cbase + C_SPEC_KIND);
        target_pos = load_f32(constants, cbase + C_SPEC_POS);
        tvel = load_f32(constants, cbase + C_SPEC_TVEL);
        stiffness = load_f32(constants, cbase + C_SPEC_STIFF);
        drive_damping = load_f32(constants, cbase + C_SPEC_DAMP);
        max_force = load_f32(constants, cbase + C_SPEC_MAX);
        model = constants.load(cbase + C_SPEC_MODEL);
    }
    if present != 0 {
        let inv_eff = 1.0 / d;
        if kind == 0 {
            if h > 0.0 && max_force > 0.0 && inv_eff > 0.0 {
                let rate_error = tvel - qd;
                let impulse = clamp_f32(rate_error / inv_eff, -max_force * h, max_force * h);
                tau += impulse / h;
            }
        } else {
            let pos_err = target_pos - q;
            let vel_err = tvel - qd;
            let mut k = stiffness;
            let mut c = drive_damping;
            if model == 0 {
                if inv_eff > 0.0 {
                    let mass = 1.0 / inv_eff;
                    k = stiffness * mass;
                    c = drive_damping * mass;
                } else {
                    k = 0.0;
                    c = 0.0;
                }
            }
            tau += clamp_f32(k * pos_err + c * vel_err, -max_force, max_force);
        }
    }
    tau
}

/// Ragdoll drive of one hinge (`ragdoll_sync::step_chain`'s target
/// projection): with weight `1` the servo is cleared, below it the target is
/// the animated local rotation projected on the hinge axis, relative to the
/// skeleton rest, and invalid data leaves the previous servo untouched.
// qual:allow(complexity, magic_numbers) reason: "quaternion lanes and the servo record offsets"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn stage_drive(
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    cbase: u32,
    sbase: u32,
) {
    let weight = load_f32(state, sbase + S_WEIGHT);
    if weight >= 1.0 {
        state.store(sbase + S_SERVO, 0);
    } else {
        let rx = load_f32(constants, cbase + C_REST_R);
        let ry = load_f32(constants, cbase + C_REST_R + 1);
        let rz = load_f32(constants, cbase + C_REST_R + 2);
        let rw = load_f32(constants, cbase + C_REST_R + 3);
        let ax = load_f32(constants, cbase + C_DRIVE_AXIS);
        let ay = load_f32(constants, cbase + C_DRIVE_AXIS + 1);
        let az = load_f32(constants, cbase + C_DRIVE_AXIS + 2);
        let axis_len = sqrt(ax * ax + ay * ay + az * az);
        let mut axn = 0.0;
        let mut ayn = 0.0;
        let mut azn = 0.0;
        if axis_len > 0.0 && finite(axis_len) == 1 {
            axn = ax / axis_len;
            ayn = ay / axis_len;
            azn = az / axis_len;
        }
        // rest.inverse() = conjugate / |rest|².
        let rest_len = rx * rx + ry * ry + rz * rz + rw * rw;
        let ix = -rx / rest_len;
        let iy = -ry / rest_len;
        let iz = -rz / rest_len;
        let iw = rw / rest_len;
        let anx = load_f32(state, sbase + S_ANIM);
        let any = load_f32(state, sbase + S_ANIM + 1);
        let anz = load_f32(state, sbase + S_ANIM + 2);
        let anw = load_f32(state, sbase + S_ANIM + 3);
        let dx = iw * anx + ix * anw + iy * anz - iz * any;
        let dy = iw * any - ix * anz + iy * anw + iz * anx;
        let dz = iw * anz + ix * any - iy * anx + iz * anw;
        let dw = iw * anw - ix * anx - iy * any - iz * anz;
        let projected = dx * axn + dy * ayn + dz * azn;
        let target = 2.0 * atan2(projected, dw);
        if finite(target) == 1 && axn * axn + ayn * ayn + azn * azn > 0.0 {
            state.store(sbase + S_SERVO, 1);
            state.store(sbase + S_SERVO_KIND, 1);
            store_f32(state, sbase + S_SERVO_POS, target);
            store_f32(state, sbase + S_SERVO_TVEL, 0.0);
            store_f32(
                state,
                sbase + S_SERVO_STIFF,
                load_f32(constants, cbase + C_DRIVE_STIFF),
            );
            store_f32(
                state,
                sbase + S_SERVO_DAMP,
                load_f32(constants, cbase + C_MOTOR_DAMP),
            );
            store_f32(
                state,
                sbase + S_SERVO_MAX,
                load_f32(constants, cbase + C_MOTOR_MAX),
            );
            state.store(sbase + S_SERVO_MODEL, 0);
        }
    }
}

/// `value` wrapped to `[-PI, PI]` (CPU `wrap_pi`): `rem_euclid` without an
/// `f32` remainder (the translator has no `frem`), the same reduction for a
/// positive modulus.
fn wrap_pi(value: f32) -> f32 {
    const PI: f32 = core::f32::consts::PI;
    const TAU: f32 = core::f32::consts::TAU;
    value - TAU * floor((value + PI) / TAU)
}

/// Re-derives every revolute generalized coordinate from the live body poses
/// (CPU `resync_coordinates`): raw assembly-relative twist, unwrapped against
/// the previous `q` so continuous spinning survives. Host teleports through
/// the state record take effect here, exactly like `get_body_mut` on the CPU.
// qual:allow(complexity, magic_numbers) reason: "the quaternion lanes of the parent and child orientations"
fn resync_coordinates(
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    link_count: u32,
) {
    let mut i = 0u32;
    while i < link_count {
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        if constants.load(cbase + C_KIND) == KIND_REVOLUTE {
            let parent = constants.load(cbase + C_PARENT);
            if parent != NONE {
                let pbase = parent * S_WORDS;
                let ax = load_f32(constants, cbase + C_AXIS);
                let ay = load_f32(constants, cbase + C_AXIS + 1);
                let az = load_f32(constants, cbase + C_AXIS + 2);
                let qax = load_f32(state, pbase + S_QUAT);
                let qay = load_f32(state, pbase + S_QUAT + 1);
                let qaz = load_f32(state, pbase + S_QUAT + 2);
                let qaw = load_f32(state, pbase + S_QUAT + 3);
                let qbx = load_f32(state, sbase + S_QUAT);
                let qby = load_f32(state, sbase + S_QUAT + 1);
                let qbz = load_f32(state, sbase + S_QUAT + 2);
                let qbw = load_f32(state, sbase + S_QUAT + 3);
                // conj(qa) · qb
                let rx = qaw * qbx - qax * qbw - qay * qbz + qaz * qby;
                let ry = qaw * qby + qax * qbz - qay * qbw - qaz * qbx;
                let rz = qaw * qbz - qax * qby + qay * qbx - qaz * qbw;
                let rw = qaw * qbw + qax * qbx + qay * qby + qaz * qbz;
                let twist = wrap_pi(2.0 * atan2(rx * ax + ry * ay + rz * az, rw));
                let raw = twist - load_f32(constants, cbase + C_REF);
                let prev = load_f32(state, sbase + S_Q);
                store_f32(state, sbase + S_Q, prev + wrap_pi(raw - prev));
            }
        }
        i += 1;
    }
}

/// Writes the link's spatial inertia at the COM: the diagonal (principal
/// inertia then mass) and zeros elsewhere.
// qual:allow(complexity, magic_numbers) reason: "the diagonal lane indices of the 6×6 inertia block"
// qual:allow(srp, max_parameters=6) reason: "the buffer, the link base and the four inertia scalars"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_link_inertia(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link: u32,
    mass: f32,
    inertia_x: f32,
    inertia_y: f32,
    inertia_z: f32,
) {
    let mut r = 0u32;
    while r < DOF {
        let mut c = 0u32;
        while c < DOF {
            store_f32(scratch, link + L_IA + r * DOF + c, 0.0);
            c += 1;
        }
        r += 1;
    }
    store_f32(scratch, link + L_IA, inertia_x);
    store_f32(scratch, link + L_IA + DOF + 1, inertia_y);
    store_f32(scratch, link + L_IA + 2 * DOF + 2, inertia_z);
    store_f32(scratch, link + L_IA + 3 * DOF + 3, mass);
    store_f32(scratch, link + L_IA + 4 * DOF + 4, mass);
    store_f32(scratch, link + L_IA + 5 * DOF + 5, mass);
}

/// Pass 1 of the ABA: outward kinematics and bias forces.
// qual:allow(complexity, max_function_lines=197) reason: "one pass of the ABA over one link: kinematics, joint motion, bias force and inertia are the pass"
// qual:allow(complexity, magic_numbers) reason: "spatial lane indices and the 6×6 block stride"
// qual:allow(srp, max_parameters=7) reason: "the four buffers plus the chain geometry: one pass's whole input"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn pass1_outward(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link_count: u32,
    scratch_base: u32,
    order_base: u32,
) {
    let temp = scratch_base + link_count * L_WORDS;
    let mut slot = 0u32;
    while slot < link_count {
        let i = params.load(order_base + slot);
        let link = scratch_base + i * L_WORDS;
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        store_xup(scratch, constants, state, link, cbase, sbase);
        store_subspace(scratch, constants, link, cbase);
        let parent = constants.load(cbase + C_PARENT);
        let has_parent = if parent == NONE { 0 } else { 1 };
        let source = if has_parent != 0 {
            scratch_base + parent * L_WORDS + L_V
        } else {
            0
        };
        apply_motion_store(scratch, link, source, has_parent, temp + T_SIX);
        let kind = constants.load(cbase + C_KIND);
        let qd = load_f32(state, sbase + S_QD);
        if kind == KIND_FLOATING {
            let qx = load_f32(state, sbase + S_QUAT);
            let qy = load_f32(state, sbase + S_QUAT + 1);
            let qz = load_f32(state, sbase + S_QUAT + 2);
            let qw = load_f32(state, sbase + S_QUAT + 3);
            let wv = load_f32(state, sbase + S_ANGVEL);
            let w0 = load_f32(state, sbase + S_ANGVEL + 1);
            let w1 = load_f32(state, sbase + S_ANGVEL + 2);
            let lv = load_f32(state, sbase + S_LINVEL);
            let l0 = load_f32(state, sbase + S_LINVEL + 1);
            let l1 = load_f32(state, sbase + S_LINVEL + 2);
            let x2 = qx + qx;
            let y2 = qy + qy;
            let z2 = qz + qz;
            let xx = qx * x2;
            let xy = qx * y2;
            let xz = qx * z2;
            let yy = qy * y2;
            let yz = qy * z2;
            let zz = qz * z2;
            let wx = qw * x2;
            let wy = qw * y2;
            let wz = qw * z2;
            let c0 = [1.0 - (yy + zz), xy + wz, xz - wy];
            let c1 = [xy - wz, 1.0 - (xx + zz), yz + wx];
            let c2 = [xz + wy, yz - wx, 1.0 - (xx + yy)];
            // rotᵀ·u = (c0·u, c1·u, c2·u).
            store_f32(scratch, link + L_V, c0[0] * wv + c0[1] * w0 + c0[2] * w1);
            store_f32(
                scratch,
                link + L_V + 1,
                c1[0] * wv + c1[1] * w0 + c1[2] * w1,
            );
            store_f32(
                scratch,
                link + L_V + 2,
                c2[0] * wv + c2[1] * w0 + c2[2] * w1,
            );
            store_f32(
                scratch,
                link + L_V + 3,
                c0[0] * lv + c0[1] * l0 + c0[2] * l1,
            );
            store_f32(
                scratch,
                link + L_V + 4,
                c1[0] * lv + c1[1] * l0 + c1[2] * l1,
            );
            store_f32(
                scratch,
                link + L_V + 5,
                c2[0] * lv + c2[1] * l0 + c2[2] * l1,
            );
        } else {
            let mut k = 0u32;
            while k < DOF {
                let s = load_f32(scratch, link + L_S + k);
                let base = load_f32(scratch, temp + T_SIX + k);
                store_f32(scratch, link + L_V + k, base + s * qd);
                k += 1;
            }
        }
        // vj = S·qd (revolute only), then c_J = v × vj.
        let v0 = load_f32(scratch, link + L_V);
        let v1 = load_f32(scratch, link + L_V + 1);
        let v2 = load_f32(scratch, link + L_V + 2);
        let v3 = load_f32(scratch, link + L_V + 3);
        let v4 = load_f32(scratch, link + L_V + 4);
        let v5 = load_f32(scratch, link + L_V + 5);
        let mut j0 = 0.0;
        let mut j1 = 0.0;
        let mut j2 = 0.0;
        let mut j3 = 0.0;
        let mut j4 = 0.0;
        let mut j5 = 0.0;
        if kind == KIND_REVOLUTE {
            j0 = load_f32(scratch, link + L_S) * qd;
            j1 = load_f32(scratch, link + L_S + 1) * qd;
            j2 = load_f32(scratch, link + L_S + 2) * qd;
            j3 = load_f32(scratch, link + L_S + 3) * qd;
            j4 = load_f32(scratch, link + L_S + 4) * qd;
            j5 = load_f32(scratch, link + L_S + 5) * qd;
        }
        store_f32(scratch, link + L_CJ, v1 * j2 - v2 * j1);
        store_f32(scratch, link + L_CJ + 1, v2 * j0 - v0 * j2);
        store_f32(scratch, link + L_CJ + 2, v0 * j1 - v1 * j0);
        store_f32(
            scratch,
            link + L_CJ + 3,
            v1 * j5 - v2 * j4 + (v4 * j2 - v5 * j1),
        );
        store_f32(
            scratch,
            link + L_CJ + 4,
            v2 * j3 - v0 * j5 + (v5 * j0 - v3 * j2),
        );
        store_f32(
            scratch,
            link + L_CJ + 5,
            v0 * j4 - v1 * j3 + (v3 * j1 - v4 * j0),
        );
        // Bias force p = v ×* (I·v) − f_ext.
        let mass = load_f32(constants, cbase + C_MASS);
        let inertia_x = load_f32(constants, cbase + C_INERTIA);
        let inertia_y = load_f32(constants, cbase + C_INERTIA + 1);
        let inertia_z = load_f32(constants, cbase + C_INERTIA + 2);
        let iv0 = inertia_x * v0;
        let iv1 = inertia_y * v1;
        let iv2 = inertia_z * v2;
        let iv3 = mass * v3;
        let iv4 = mass * v4;
        let iv5 = mass * v5;
        let mut p0 = v1 * iv2 - v2 * iv1 + (v4 * iv5 - v5 * iv4);
        let mut p1 = v2 * iv0 - v0 * iv2 + (v5 * iv3 - v3 * iv5);
        let mut p2 = v0 * iv1 - v1 * iv0 + (v3 * iv4 - v4 * iv3);
        let mut p3 = v1 * iv5 - v2 * iv4;
        let mut p4 = v2 * iv3 - v0 * iv5;
        let mut p5 = v0 * iv4 - v1 * iv3;
        let qx = load_f32(state, sbase + S_QUAT);
        let qy = load_f32(state, sbase + S_QUAT + 1);
        let qz = load_f32(state, sbase + S_QUAT + 2);
        let qw = load_f32(state, sbase + S_QUAT + 3);
        let x2 = qx + qx;
        let y2 = qy + qy;
        let z2 = qz + qz;
        let xx = qx * x2;
        let xy = qx * y2;
        let xz = qx * z2;
        let yy = qy * y2;
        let yz = qy * z2;
        let zz = qz * z2;
        let wx = qw * x2;
        let wy = qw * y2;
        let wz = qw * z2;
        let c0 = [1.0 - (yy + zz), xy + wz, xz - wy];
        let c1 = [xy - wz, 1.0 - (xx + zz), yz + wx];
        let c2 = [xz + wy, yz - wx, 1.0 - (xx + yy)];
        let inv_h = 1.0 / load_f32(params, P_DT);
        // Pending external contact impulses (§10.4) ride the same bias force
        // as `impulse / dt`, world frame rotated into the link frame exactly
        // like the body torque and gravity; the step consumes them
        // (propagate_velocities).
        let tx = load_f32(state, sbase + S_TORQUE) + load_f32(state, sbase + S_EXT_ANG) * inv_h;
        let ty =
            load_f32(state, sbase + S_TORQUE + 1) + load_f32(state, sbase + S_EXT_ANG + 1) * inv_h;
        let tz =
            load_f32(state, sbase + S_TORQUE + 2) + load_f32(state, sbase + S_EXT_ANG + 2) * inv_h;
        let gx = load_f32(params, P_GRAVITY);
        let gy = load_f32(params, P_GRAVITY + 1);
        let gz = load_f32(params, P_GRAVITY + 2);
        let fg0 = mass * gx + load_f32(state, sbase + S_EXT_LIN) * inv_h;
        let fg1 = mass * gy + load_f32(state, sbase + S_EXT_LIN + 1) * inv_h;
        let fg2 = mass * gz + load_f32(state, sbase + S_EXT_LIN + 2) * inv_h;
        p0 -= c0[0] * tx + c0[1] * ty + c0[2] * tz;
        p1 -= c1[0] * tx + c1[1] * ty + c1[2] * tz;
        p2 -= c2[0] * tx + c2[1] * ty + c2[2] * tz;
        p3 -= c0[0] * fg0 + c0[1] * fg1 + c0[2] * fg2;
        p4 -= c1[0] * fg0 + c1[1] * fg1 + c1[2] * fg2;
        p5 -= c2[0] * fg0 + c2[1] * fg1 + c2[2] * fg2;
        store_link_inertia(scratch, link, mass, inertia_x, inertia_y, inertia_z);
        store_f32(scratch, link + L_PA, p0);
        store_f32(scratch, link + L_PA + 1, p1);
        store_f32(scratch, link + L_PA + 2, p2);
        store_f32(scratch, link + L_PA + 3, p3);
        store_f32(scratch, link + L_PA + 4, p4);
        store_f32(scratch, link + L_PA + 5, p5);
        slot += 1;
    }
}

/// Pass 2 of the ABA: inward articulated inertia.
// qual:allow(srp, max_parameters=8) reason: "the four buffers plus the chain geometry and the timestep: one pass's whole input"
// qual:allow(complexity, max_cognitive=56) reason: "the articulated-inertia update, its propagation and the joint elimination: one pass, branch for branch"
// qual:allow(complexity, max_nesting_depth=6) reason: "link → row → column → term: the 6×6 elimination's own shape"
// qual:allow(complexity, max_function_lines=110) reason: "one pass of the ABA: the inertia propagation is the pass"
// qual:allow(complexity, magic_numbers) reason: "spatial lane indices and the 6×6 block stride"
#[allow(clippy::too_many_arguments)]
fn pass2_inward(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link_count: u32,
    scratch_base: u32,
    order_base: u32,
    h: f32,
) {
    let temp = scratch_base + link_count * L_WORDS;
    let mut slot = 0u32;
    while slot < link_count {
        let i = params.load(order_base + (link_count - 1 - slot));
        let link = scratch_base + i * L_WORDS;
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        let kind = constants.load(cbase + C_KIND);
        if kind == KIND_REVOLUTE {
            let mut r = 0u32;
            while r < DOF {
                let mut sum = 0.0;
                let mut c = 0u32;
                while c < DOF {
                    sum += load_f32(scratch, link + L_IA + r * DOF + c)
                        * load_f32(scratch, link + L_S + c);
                    c += 1;
                }
                store_f32(scratch, link + L_U + r, sum);
                r += 1;
            }
            let mut d = 0.0;
            let mut k = 0u32;
            while k < DOF {
                d += load_f32(scratch, link + L_S + k) * load_f32(scratch, link + L_U + k);
                k += 1;
            }
            d = max_f32(d, MIN_JOINT_INERTIA);
            let tau = joint_torque(constants, state, cbase, sbase, d, h);
            let mut sp = 0.0;
            k = 0;
            while k < DOF {
                sp += load_f32(scratch, link + L_S + k) * load_f32(scratch, link + L_PA + k);
                k += 1;
            }
            let uu = tau - sp;
            let mut r = 0u32;
            while r < DOF {
                let mut c = 0u32;
                while c < DOF {
                    let value = load_f32(scratch, link + L_IA + r * DOF + c)
                        - load_f32(scratch, link + L_U + r) * load_f32(scratch, link + L_U + c) / d;
                    store_f32(scratch, link + L_IA + r * DOF + c, value);
                    c += 1;
                }
                r += 1;
            }
            r = 0;
            while r < DOF {
                let mut sum = 0.0;
                let mut c = 0u32;
                while c < DOF {
                    sum += load_f32(scratch, link + L_IA + r * DOF + c)
                        * load_f32(scratch, link + L_CJ + c);
                    c += 1;
                }
                store_f32(scratch, temp + T_SIX + r, sum);
                r += 1;
            }
            k = 0;
            while k < DOF {
                let value = load_f32(scratch, link + L_PA + k)
                    + load_f32(scratch, temp + T_SIX + k)
                    + load_f32(scratch, link + L_U + k) * (uu / d);
                store_f32(scratch, link + L_PA + k, value);
                k += 1;
            }
            store_f32(scratch, link + L_D, d);
            store_f32(scratch, link + L_UU, uu);
        }
        let parent = constants.load(cbase + C_PARENT);
        if parent != NONE {
            let plink = scratch_base + parent * L_WORDS;
            let mut r = 0u32;
            while r < DOF {
                let mut c = 0u32;
                while c < DOF {
                    let mut sum = 0.0;
                    let mut k1 = 0u32;
                    while k1 < DOF {
                        let xkr = xup_element(scratch, link, k1, r);
                        let mut inner = 0.0;
                        let mut k2 = 0u32;
                        while k2 < DOF {
                            inner += load_f32(scratch, link + L_IA + k1 * DOF + k2)
                                * xup_element(scratch, link, k2, c);
                            k2 += 1;
                        }
                        sum += xkr * inner;
                        k1 += 1;
                    }
                    let value = load_f32(scratch, plink + L_IA + r * DOF + c) + sum;
                    store_f32(scratch, plink + L_IA + r * DOF + c, value);
                    c += 1;
                }
                r += 1;
            }
            apply_force_t_store(scratch, link, link + L_PA, temp + T_SIX_B);
            let mut k = 0u32;
            while k < DOF {
                let value =
                    load_f32(scratch, plink + L_PA + k) + load_f32(scratch, temp + T_SIX_B + k);
                store_f32(scratch, plink + L_PA + k, value);
                k += 1;
            }
        }
        slot += 1;
    }
}

/// Solves `IA·x = rhs` by Gaussian elimination with partial pivoting on the
/// augmented matrix, writing the six solution lanes to `out` (`solve6`,
/// fixed elimination order).
// qual:allow(complexity, max_cognitive=33) reason: "pivot search, swap, elimination and back substitution: the reference Gaussian elimination, step for step"
// qual:allow(complexity, max_nesting_depth=5) reason: "column → target row → lane: the elimination's own shape"
// qual:allow(complexity, magic_numbers) reason: "the six rows and the seven-word augmented stride"
fn solve6(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    ia_at: u32,
    rhs_at: u32,
    out: u32,
    solve_at: u32,
) {
    let mut r = 0u32;
    while r < DOF {
        let mut c = 0u32;
        while c < DOF {
            let value = load_f32(scratch, ia_at + r * DOF + c);
            store_f32(scratch, solve_at + r * AUGMENTED + c, value);
            c += 1;
        }
        let rhs = load_f32(scratch, rhs_at + r);
        store_f32(scratch, solve_at + r * AUGMENTED + DOF, rhs);
        r += 1;
    }
    let mut col = 0u32;
    while col < DOF {
        let mut pivot = col;
        let mut best = abs_f32(load_f32(scratch, solve_at + col * AUGMENTED + col));
        let mut row = col + 1;
        while row < DOF {
            let value = abs_f32(load_f32(scratch, solve_at + row * AUGMENTED + col));
            if value > best {
                best = value;
                pivot = row;
            }
            row += 1;
        }
        if pivot != col {
            let mut lane = 0u32;
            while lane < AUGMENTED {
                let a = load_f32(scratch, solve_at + pivot * AUGMENTED + lane);
                let b = load_f32(scratch, solve_at + col * AUGMENTED + lane);
                store_f32(scratch, solve_at + pivot * AUGMENTED + lane, b);
                store_f32(scratch, solve_at + col * AUGMENTED + lane, a);
                lane += 1;
            }
        }
        let d = load_f32(scratch, solve_at + col * AUGMENTED + col);
        if abs_f32(d) >= PIVOT_ABS_FLOOR {
            let mut target = col + 1;
            while target < DOF {
                let f = load_f32(scratch, solve_at + target * AUGMENTED + col) / d;
                if f != 0.0 {
                    let mut lane = col;
                    while lane < AUGMENTED {
                        let value = load_f32(scratch, solve_at + target * AUGMENTED + lane)
                            - f * load_f32(scratch, solve_at + col * AUGMENTED + lane);
                        store_f32(scratch, solve_at + target * AUGMENTED + lane, value);
                        lane += 1;
                    }
                }
                target += 1;
            }
        }
        col += 1;
    }
    let mut step = 0u32;
    while step < DOF {
        let index = DOF - 1 - step;
        let mut sum = load_f32(scratch, solve_at + index * AUGMENTED + DOF);
        let mut k = index + 1;
        while k < DOF {
            sum -= load_f32(scratch, solve_at + index * AUGMENTED + k) * load_f32(scratch, out + k);
            k += 1;
        }
        let d = load_f32(scratch, solve_at + index * AUGMENTED + index);
        let mut value = 0.0;
        if abs_f32(d) >= PIVOT_ABS_FLOOR {
            value = sum / d;
        }
        store_f32(scratch, out + index, value);
        step += 1;
    }
}

/// Stores the floating-root tether wrench (body frame, six lanes at `at`) —
/// the CPU `base_tether`: a PD pull to the pose staged on the constant record
/// (captured when the servo was set, or moved by the host's tether setter).
/// Acceleration-based motors (the default) scale by the root's articulated
/// inertia, force-based ones apply absolute gains; force and torque are each
/// clamped to the budget. Zero without a position/servo override on the link.
// qual:allow(complexity, max_function_lines=154) reason: "one wrench: the attitude error, the two motor models and the two clamps in the CPU order"
// qual:allow(complexity, magic_numbers) reason: "quaternion lanes, spatial lane indices and the 6×6 row stride"
// qual:allow(srp, max_parameters=7) reason: "the three buffers, the three record bases and the output lanes"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_base_tether(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    link: u32,
    cbase: u32,
    sbase: u32,
    at: u32,
) {
    let servo = state.load(sbase + S_SERVO);
    let kind = state.load(sbase + S_SERVO_KIND);
    if servo == 0 || (kind != 1 && kind != 2) {
        let mut k = 0u32;
        while k < DOF {
            store_f32(scratch, at + k, 0.0);
            k += 1;
        }
        return;
    }
    let stiffness = load_f32(state, sbase + S_SERVO_STIFF);
    let damping = load_f32(state, sbase + S_SERVO_DAMP);
    let max_force = load_f32(state, sbase + S_SERVO_MAX);
    let model = state.load(sbase + S_SERVO_MODEL);
    let qx = load_f32(state, sbase + S_QUAT);
    let qy = load_f32(state, sbase + S_QUAT + 1);
    let qz = load_f32(state, sbase + S_QUAT + 2);
    let qw = load_f32(state, sbase + S_QUAT + 3);
    let lin0 = load_f32(constants, cbase + C_TETHER_P) - load_f32(state, sbase + S_POS);
    let lin1 = load_f32(constants, cbase + C_TETHER_P + 1) - load_f32(state, sbase + S_POS + 1);
    let lin2 = load_f32(constants, cbase + C_TETHER_P + 2) - load_f32(state, sbase + S_POS + 2);
    let tqx = load_f32(constants, cbase + C_TETHER_Q);
    let tqy = load_f32(constants, cbase + C_TETHER_Q + 1);
    let tqz = load_f32(constants, cbase + C_TETHER_Q + 2);
    let tqw = load_f32(constants, cbase + C_TETHER_Q + 3);
    // dq = tether⁻¹ · body, flipped to the short arc.
    let mut d0 = tqw * qx - tqx * qw - tqy * qz + tqz * qy;
    let mut d1 = tqw * qy + tqx * qz - tqy * qw - tqz * qx;
    let mut d2 = tqw * qz - tqx * qy + tqy * qx - tqz * qw;
    let mut d3 = tqw * qw + tqx * qx + tqy * qy + tqz * qz;
    if d3 < 0.0 {
        d0 = -d0;
        d1 = -d1;
        d2 = -d2;
        d3 = -d3;
    }
    let half = acos(clamp_f32(d3, -1.0, 1.0));
    let mut le0 = 0.0;
    let mut le1 = 0.0;
    let mut le2 = 0.0;
    if half >= SMALL_HALF_ANGLE {
        let factor = 2.0 * half / max_f32(sin(half), SIN_HALF_FLOOR);
        le0 = d0 * factor;
        le1 = d1 * factor;
        le2 = d2 * factor;
    }
    // The error quaternion lives in the reference frame: express it in world.
    let ae0 = rotate_x(tqx, tqy, tqz, tqw, le0, le1, le2);
    let ae1 = rotate_y(tqx, tqy, tqz, tqw, le0, le1, le2);
    let ae2 = rotate_z(tqx, tqy, tqz, tqw, le0, le1, le2);
    let w0 = load_f32(state, sbase + S_ANGVEL);
    let w1 = load_f32(state, sbase + S_ANGVEL + 1);
    let w2 = load_f32(state, sbase + S_ANGVEL + 2);
    let v0 = load_f32(state, sbase + S_LINVEL);
    let v1 = load_f32(state, sbase + S_LINVEL + 1);
    let v2 = load_f32(state, sbase + S_LINVEL + 2);
    let mut n0 = ae0 * (-stiffness) - w0 * damping;
    let mut n1 = ae1 * (-stiffness) - w1 * damping;
    let mut n2 = ae2 * (-stiffness) - w2 * damping;
    let mut f0 = lin0 * stiffness - v0 * damping;
    let mut f1 = lin1 * stiffness - v1 * damping;
    let mut f2 = lin2 * stiffness - v2 * damping;
    if model == 0 {
        let alpha0 = ae0 * (-stiffness) - w0 * damping;
        let alpha1 = ae1 * (-stiffness) - w1 * damping;
        let alpha2 = ae2 * (-stiffness) - w2 * damping;
        let accel0 = lin0 * stiffness - v0 * damping;
        let accel1 = lin1 * stiffness - v1 * damping;
        let accel2 = lin2 * stiffness - v2 * damping;
        // Body-frame input: rotᵀ·u is the conjugate rotation.
        store_f32(
            scratch,
            at,
            rotate_x(-qx, -qy, -qz, qw, alpha0, alpha1, alpha2),
        );
        store_f32(
            scratch,
            at + 1,
            rotate_y(-qx, -qy, -qz, qw, alpha0, alpha1, alpha2),
        );
        store_f32(
            scratch,
            at + 2,
            rotate_z(-qx, -qy, -qz, qw, alpha0, alpha1, alpha2),
        );
        store_f32(
            scratch,
            at + 3,
            rotate_x(-qx, -qy, -qz, qw, accel0, accel1, accel2),
        );
        store_f32(
            scratch,
            at + 4,
            rotate_y(-qx, -qy, -qz, qw, accel0, accel1, accel2),
        );
        store_f32(
            scratch,
            at + 5,
            rotate_z(-qx, -qy, -qz, qw, accel0, accel1, accel2),
        );
        let mut wr0 = 0.0;
        let mut wr1 = 0.0;
        let mut wr2 = 0.0;
        let mut wr3 = 0.0;
        let mut wr4 = 0.0;
        let mut wr5 = 0.0;
        let mut c = 0u32;
        while c < DOF {
            let input = load_f32(scratch, at + c);
            wr0 += load_f32(scratch, link + L_IA + c) * input;
            wr1 += load_f32(scratch, link + L_IA + DOF + c) * input;
            wr2 += load_f32(scratch, link + L_IA + 2 * DOF + c) * input;
            wr3 += load_f32(scratch, link + L_IA + 3 * DOF + c) * input;
            wr4 += load_f32(scratch, link + L_IA + 4 * DOF + c) * input;
            wr5 += load_f32(scratch, link + L_IA + 5 * DOF + c) * input;
            c += 1;
        }
        n0 = rotate_x(qx, qy, qz, qw, wr0, wr1, wr2);
        n1 = rotate_y(qx, qy, qz, qw, wr0, wr1, wr2);
        n2 = rotate_z(qx, qy, qz, qw, wr0, wr1, wr2);
        f0 = rotate_x(qx, qy, qz, qw, wr3, wr4, wr5);
        f1 = rotate_y(qx, qy, qz, qw, wr3, wr4, wr5);
        f2 = rotate_z(qx, qy, qz, qw, wr3, wr4, wr5);
    }
    let nl = sqrt(n0 * n0 + n1 * n1 + n2 * n2);
    if max_force <= 0.0 {
        n0 = 0.0;
        n1 = 0.0;
        n2 = 0.0;
    } else if nl > max_force && finite(nl) == 1 {
        let scale = max_force / nl;
        n0 *= scale;
        n1 *= scale;
        n2 *= scale;
    }
    let fl = sqrt(f0 * f0 + f1 * f1 + f2 * f2);
    if max_force <= 0.0 {
        f0 = 0.0;
        f1 = 0.0;
        f2 = 0.0;
    } else if fl > max_force && finite(fl) == 1 {
        let scale = max_force / fl;
        f0 *= scale;
        f1 *= scale;
        f2 *= scale;
    }
    store_f32(scratch, at, rotate_x(-qx, -qy, -qz, qw, n0, n1, n2));
    store_f32(scratch, at + 1, rotate_y(-qx, -qy, -qz, qw, n0, n1, n2));
    store_f32(scratch, at + 2, rotate_z(-qx, -qy, -qz, qw, n0, n1, n2));
    store_f32(scratch, at + 3, rotate_x(-qx, -qy, -qz, qw, f0, f1, f2));
    store_f32(scratch, at + 4, rotate_y(-qx, -qy, -qz, qw, f0, f1, f2));
    store_f32(scratch, at + 5, rotate_z(-qx, -qy, -qz, qw, f0, f1, f2));
}

/// Solves the floating root's 6×6 system: the tether wrench, then
/// `u = tether − pA − IA·a_in`, the solve and the spatial acceleration.
// qual:allow(srp, max_parameters=7) reason: "the three buffers, the three record bases and the chain temporary block"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn solve_floating_root(
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    link: u32,
    cbase: u32,
    sbase: u32,
    temp: u32,
) {
    store_base_tether(
        scratch,
        constants,
        state,
        link,
        cbase,
        sbase,
        temp + T_SOLVE,
    );
    let mut k = 0u32;
    while k < DOF {
        let mut sum = 0.0;
        let mut c = 0u32;
        while c < DOF {
            sum +=
                load_f32(scratch, link + L_IA + k * DOF + c) * load_f32(scratch, temp + T_SIX + c);
            c += 1;
        }
        let rhs = load_f32(scratch, temp + T_SOLVE + k) - load_f32(scratch, link + L_PA + k) - sum;
        store_f32(scratch, link + L_ACC + k, rhs);
        k += 1;
    }
    solve6(
        scratch,
        link + L_IA,
        link + L_ACC,
        link + L_ACC,
        temp + T_SOLVE,
    );
    k = 0;
    while k < DOF {
        let value = load_f32(scratch, link + L_ACC + k) + load_f32(scratch, temp + T_SIX + k);
        store_f32(scratch, link + L_AL + k, value);
        k += 1;
    }
}

/// Clears the one-shot bias channels of a link after the step: the consumed
/// body torque and the external contact impulse (the CPU clears
/// `body.torque` and `ext_impulses` at the same point).
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn clear_one_shot(state: &Storage<u32, 0, ABA_STATE, ReadWrite>, sbase: u32) {
    let mut k = 0u32;
    while k < VEC3_LANES {
        store_f32(state, sbase + S_TORQUE + k, 0.0);
        store_f32(state, sbase + S_EXT_ANG + k, 0.0);
        store_f32(state, sbase + S_EXT_LIN + k, 0.0);
        k += 1;
    }
}

/// Pass 3 of the ABA: outward accelerations.
// qual:allow(complexity, max_cognitive=23) reason: "three joint kinds in one pass plus the floating 6×6 solve: the reference branch for branch"
// qual:allow(srp, max_parameters=7) reason: "the four buffers plus the chain geometry"
fn pass3_acceleration(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link_count: u32,
    scratch_base: u32,
    order_base: u32,
) {
    let temp = scratch_base + link_count * L_WORDS;
    let mut slot = 0u32;
    while slot < link_count {
        let i = params.load(order_base + slot);
        let link = scratch_base + i * L_WORDS;
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        let parent = constants.load(cbase + C_PARENT);
        let has_parent = if parent == NONE { 0 } else { 1 };
        let source = if has_parent != 0 {
            scratch_base + parent * L_WORDS + L_AL
        } else {
            0
        };
        apply_motion_store(scratch, link, source, has_parent, temp + T_SIX);
        let kind = constants.load(cbase + C_KIND);
        if kind == KIND_REVOLUTE {
            let mut k = 0u32;
            while k < DOF {
                let value =
                    load_f32(scratch, temp + T_SIX + k) + load_f32(scratch, link + L_CJ + k);
                store_f32(scratch, temp + T_SIX_B + k, value);
                k += 1;
            }
            let mut dot = 0.0;
            let mut k = 0u32;
            while k < DOF {
                dot += load_f32(scratch, link + L_U + k) * load_f32(scratch, temp + T_SIX_B + k);
                k += 1;
            }
            let qdd = (load_f32(scratch, link + L_UU) - dot) / load_f32(scratch, link + L_D);
            store_f32(scratch, link + L_ACC, qdd);
            let mut k = 0u32;
            while k < DOF {
                let value =
                    load_f32(scratch, temp + T_SIX_B + k) + load_f32(scratch, link + L_S + k) * qdd;
                store_f32(scratch, link + L_AL + k, value);
                k += 1;
            }
        } else if kind == KIND_FLOATING {
            solve_floating_root(scratch, constants, state, link, cbase, sbase, temp);
        } else {
            let mut k = 0u32;
            while k < DOF {
                let value = load_f32(scratch, temp + T_SIX + k);
                store_f32(scratch, link + L_AL + k, value);
                store_f32(scratch, link + L_ACC + k, value);
                k += 1;
            }
        }
        slot += 1;
    }
}

/// Semi-implicit integration of `(q, qd)` and the body state
/// (`FeatherstoneEngine::integrate`'s first half), then forward kinematics
/// into the body poses.
// qual:allow(srp, max_parameters=8) reason: "the four buffers plus the chain geometry and the timestep: one stage's whole input"
// qual:allow(complexity, max_cognitive=39) reason: "coordinate integration, the floating base's exponential map, FK and the joint kinds: the reference stage"
// qual:allow(complexity, max_nesting_depth=6) reason: "link → joint kind → base map → FK: the stage's own shape"
// qual:allow(complexity, max_function_lines=201) reason: "one integration stage: coordinates, base pose, forward kinematics"
// qual:allow(complexity, magic_numbers) reason: "spatial lane indices, quaternion lanes and the 6×6 block stride"
#[allow(clippy::too_many_arguments)]
fn integrate(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link_count: u32,
    scratch_base: u32,
    order_base: u32,
    h: f32,
) {
    let mut i = 0u32;
    while i < link_count {
        let link = scratch_base + i * L_WORDS;
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        let kind = constants.load(cbase + C_KIND);
        if kind == KIND_REVOLUTE {
            let mut qd = load_f32(state, sbase + S_QD) + h * load_f32(scratch, link + L_ACC);
            let mut q = load_f32(state, sbase + S_Q) + h * qd;
            if constants.load(cbase + C_LIMIT) != 0 {
                let lo = load_f32(constants, cbase + C_LIM_LO);
                let hi = load_f32(constants, cbase + C_LIM_HI);
                if q < lo {
                    q = lo;
                    if qd < 0.0 {
                        qd = 0.0;
                    }
                } else if q > hi {
                    q = hi;
                    if qd > 0.0 {
                        qd = 0.0;
                    }
                }
            }
            store_f32(state, sbase + S_Q, q);
            store_f32(state, sbase + S_QD, qd);
        } else if kind == KIND_FLOATING {
            let qx = load_f32(state, sbase + S_QUAT);
            let qy = load_f32(state, sbase + S_QUAT + 1);
            let qz = load_f32(state, sbase + S_QUAT + 2);
            let qw = load_f32(state, sbase + S_QUAT + 3);
            let aa0 = load_f32(scratch, link + L_ACC);
            let aa1 = load_f32(scratch, link + L_ACC + 1);
            let aa2 = load_f32(scratch, link + L_ACC + 2);
            let aa3 = load_f32(scratch, link + L_ACC + 3);
            let aa4 = load_f32(scratch, link + L_ACC + 4);
            let aa5 = load_f32(scratch, link + L_ACC + 5);
            let aw0 = rotate_x(qx, qy, qz, qw, aa0, aa1, aa2);
            let aw1 = rotate_y(qx, qy, qz, qw, aa0, aa1, aa2);
            let aw2 = rotate_z(qx, qy, qz, qw, aa0, aa1, aa2);
            let al0 = rotate_x(qx, qy, qz, qw, aa3, aa4, aa5);
            let al1 = rotate_y(qx, qy, qz, qw, aa3, aa4, aa5);
            let al2 = rotate_z(qx, qy, qz, qw, aa3, aa4, aa5);
            let w0 = load_f32(state, sbase + S_ANGVEL) + h * aw0;
            let w1 = load_f32(state, sbase + S_ANGVEL + 1) + h * aw1;
            let w2 = load_f32(state, sbase + S_ANGVEL + 2) + h * aw2;
            let v0 = load_f32(state, sbase + S_LINVEL) + h * al0;
            let v1 = load_f32(state, sbase + S_LINVEL + 1) + h * al1;
            let v2 = load_f32(state, sbase + S_LINVEL + 2) + h * al2;
            store_f32(state, sbase + S_ANGVEL, w0);
            store_f32(state, sbase + S_ANGVEL + 1, w1);
            store_f32(state, sbase + S_ANGVEL + 2, w2);
            store_f32(state, sbase + S_LINVEL, v0);
            store_f32(state, sbase + S_LINVEL + 1, v1);
            store_f32(state, sbase + S_LINVEL + 2, v2);
            store_f32(
                state,
                sbase + S_POS,
                load_f32(state, sbase + S_POS) + h * v0,
            );
            store_f32(
                state,
                sbase + S_POS + 1,
                load_f32(state, sbase + S_POS + 1) + h * v1,
            );
            store_f32(
                state,
                sbase + S_POS + 2,
                load_f32(state, sbase + S_POS + 2) + h * v2,
            );
            // Exact exponential map (`integrate_quat`): scalar locals, one
            // construction at the end.
            let omega = sqrt(w0 * w0 + w1 * w1 + w2 * w2);
            let mut nx = qx;
            let mut ny = qy;
            let mut nz = qz;
            let mut nw = qw;
            if omega >= ANGULAR_SPEED_FLOOR {
                let inv = 1.0 / omega;
                let half = omega * h * HALF;
                let s = sin(half);
                let c = cos(half);
                let dx = w0 * inv * s;
                let dy = w1 * inv * s;
                let dz = w2 * inv * s;
                let dw = c;
                let raw_x = dw * qx + dx * qw + dy * qz - dz * qy;
                let raw_y = dw * qy - dx * qz + dy * qw + dz * qx;
                let raw_z = dw * qz + dx * qy - dy * qx + dz * qw;
                let raw_w = dw * qw - dx * qx - dy * qy - dz * qz;
                let len = sqrt(raw_x * raw_x + raw_y * raw_y + raw_z * raw_z + raw_w * raw_w);
                nx = raw_x / len;
                ny = raw_y / len;
                nz = raw_z / len;
                nw = raw_w / len;
            }
            store_f32(state, sbase + S_QUAT, nx);
            store_f32(state, sbase + S_QUAT + 1, ny);
            store_f32(state, sbase + S_QUAT + 2, nz);
            store_f32(state, sbase + S_QUAT + 3, nw);
        }
        i += 1;
    }
    // Forward kinematics into the body poses, parents before children.
    let mut slot = 0u32;
    while slot < link_count {
        let i = params.load(order_base + slot);
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        let kind = constants.load(cbase + C_KIND);
        let parent = constants.load(cbase + C_PARENT);
        if kind != KIND_FLOATING && parent != NONE {
            let pbase = parent * S_WORDS;
            let px = load_f32(state, pbase + S_POS);
            let py = load_f32(state, pbase + S_POS + 1);
            let pz = load_f32(state, pbase + S_POS + 2);
            let pqx = load_f32(state, pbase + S_QUAT);
            let pqy = load_f32(state, pbase + S_QUAT + 1);
            let pqz = load_f32(state, pbase + S_QUAT + 2);
            let pqw = load_f32(state, pbase + S_QUAT + 3);
            let q = load_f32(state, sbase + S_Q);
            // Both branches assign the local pose.
            let lx;
            let ly;
            let lz;
            let lqx;
            let lqy;
            let lqz;
            let lqw;
            if kind == KIND_REVOLUTE {
                let ax = load_f32(constants, cbase + C_AXIS);
                let ay = load_f32(constants, cbase + C_AXIS + 1);
                let az = load_f32(constants, cbase + C_AXIS + 2);
                let half = q * HALF;
                let s = sin(half);
                let c = cos(half);
                let rqx = ax * s;
                let rqy = ay * s;
                let rqz = az * s;
                let rqw = c;
                let s0x = load_f32(constants, cbase + C_S0);
                let s0y = load_f32(constants, cbase + C_S0 + 1);
                let s0z = load_f32(constants, cbase + C_S0 + 2);
                let b2 = rqx * rqx + rqy * rqy + rqz * rqz;
                let vd = s0x * rqx + s0y * rqy + s0z * rqz;
                let cx = rqy * s0z - rqz * s0y;
                let cy = rqz * s0x - rqx * s0z;
                let cz = rqx * s0y - rqy * s0x;
                let w2 = rqw * rqw - b2;
                lx = load_f32(constants, cbase + C_RPJ)
                    + (s0x * w2 + rqx * (vd * 2.0) + cx * (rqw * 2.0));
                ly = load_f32(constants, cbase + C_RPJ + 1)
                    + (s0y * w2 + rqy * (vd * 2.0) + cy * (rqw * 2.0));
                lz = load_f32(constants, cbase + C_RPJ + 2)
                    + (s0z * w2 + rqz * (vd * 2.0) + cz * (rqw * 2.0));
                let qox = load_f32(constants, cbase + C_QOFF);
                let qoy = load_f32(constants, cbase + C_QOFF + 1);
                let qoz = load_f32(constants, cbase + C_QOFF + 2);
                let qow = load_f32(constants, cbase + C_QOFF + 3);
                lqx = rqw * qox + rqx * qow + rqy * qoz - rqz * qoy;
                lqy = rqw * qoy - rqx * qoz + rqy * qow + rqz * qox;
                lqz = rqw * qoz + rqx * qoy - rqy * qox + rqz * qow;
                lqw = rqw * qow - rqx * qox - rqy * qoy - rqz * qoz;
            } else {
                lx = load_f32(constants, cbase + C_REL_P);
                ly = load_f32(constants, cbase + C_REL_P + 1);
                lz = load_f32(constants, cbase + C_REL_P + 2);
                lqx = load_f32(constants, cbase + C_REL_Q);
                lqy = load_f32(constants, cbase + C_REL_Q + 1);
                lqz = load_f32(constants, cbase + C_REL_Q + 2);
                lqw = load_f32(constants, cbase + C_REL_Q + 3);
            }
            // parent · local
            let wx = pqw * lqx + pqx * lqw + pqy * lqz - pqz * lqy;
            let wy = pqw * lqy - pqx * lqz + pqy * lqw + pqz * lqx;
            let wz = pqw * lqz + pqx * lqy - pqy * lqx + pqz * lqw;
            let ww = pqw * lqw - pqx * lqx - pqy * lqy - pqz * lqz;
            store_f32(
                state,
                sbase + S_POS,
                px + rotate_x(pqx, pqy, pqz, pqw, lx, ly, lz),
            );
            store_f32(
                state,
                sbase + S_POS + 1,
                py + rotate_y(pqx, pqy, pqz, pqw, lx, ly, lz),
            );
            store_f32(
                state,
                sbase + S_POS + 2,
                pz + rotate_z(pqx, pqy, pqz, pqw, lx, ly, lz),
            );
            store_f32(state, sbase + S_QUAT, wx);
            store_f32(state, sbase + S_QUAT + 1, wy);
            store_f32(state, sbase + S_QUAT + 2, wz);
            store_f32(state, sbase + S_QUAT + 3, ww);
        }
        slot += 1;
    }
}

/// Velocity propagation at the new state (`FeatherstoneEngine::integrate`'s
/// last loop) and the consumed-torque clear.
// qual:allow(complexity, max_function_lines=131) reason: "one propagation pass: outward velocities, the world-frame write and the torque clear"
// qual:allow(complexity, magic_numbers) reason: "spatial lane indices and the 6×6 block stride"
// qual:allow(srp, max_parameters=7) reason: "the four buffers plus the chain geometry: one pass's whole input"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn propagate_velocities(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    scratch: &Storage<u32, 0, ABA_SCRATCH, ReadWrite>,
    link_count: u32,
    scratch_base: u32,
    order_base: u32,
) {
    let temp = scratch_base + link_count * L_WORDS;
    let mut slot = 0u32;
    while slot < link_count {
        let i = params.load(order_base + slot);
        let link = scratch_base + i * L_WORDS;
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        // The CPU propagates at the NEW state: xup and the subspace are
        // recomputed from the integrated `q` and body pose.
        store_xup(scratch, constants, state, link, cbase, sbase);
        store_subspace(scratch, constants, link, cbase);
        let parent = constants.load(cbase + C_PARENT);
        let has_parent = if parent == NONE { 0 } else { 1 };
        let source = if has_parent != 0 {
            scratch_base + parent * L_WORDS + L_V
        } else {
            0
        };
        // The parent velocity was written earlier in this order.
        apply_motion_store(scratch, link, source, has_parent, temp + T_SIX);
        let kind = constants.load(cbase + C_KIND);
        let qd = load_f32(state, sbase + S_QD);
        if kind == KIND_FLOATING {
            let qx = load_f32(state, sbase + S_QUAT);
            let qy = load_f32(state, sbase + S_QUAT + 1);
            let qz = load_f32(state, sbase + S_QUAT + 2);
            let qw = load_f32(state, sbase + S_QUAT + 3);
            let wv = load_f32(state, sbase + S_ANGVEL);
            let w0 = load_f32(state, sbase + S_ANGVEL + 1);
            let w1 = load_f32(state, sbase + S_ANGVEL + 2);
            let lv = load_f32(state, sbase + S_LINVEL);
            let l0 = load_f32(state, sbase + S_LINVEL + 1);
            let l1 = load_f32(state, sbase + S_LINVEL + 2);
            let x2 = qx + qx;
            let y2 = qy + qy;
            let z2 = qz + qz;
            let xx = qx * x2;
            let xy = qx * y2;
            let xz = qx * z2;
            let yy = qy * y2;
            let yz = qy * z2;
            let zz = qz * z2;
            let wx = qw * x2;
            let wy = qw * y2;
            let wz = qw * z2;
            let c0 = [1.0 - (yy + zz), xy + wz, xz - wy];
            let c1 = [xy - wz, 1.0 - (xx + zz), yz + wx];
            let c2 = [xz + wy, yz - wx, 1.0 - (xx + yy)];
            store_f32(scratch, link + L_V, c0[0] * wv + c0[1] * w0 + c0[2] * w1);
            store_f32(
                scratch,
                link + L_V + 1,
                c1[0] * wv + c1[1] * w0 + c1[2] * w1,
            );
            store_f32(
                scratch,
                link + L_V + 2,
                c2[0] * wv + c2[1] * w0 + c2[2] * w1,
            );
            store_f32(
                scratch,
                link + L_V + 3,
                c0[0] * lv + c0[1] * l0 + c0[2] * l1,
            );
            store_f32(
                scratch,
                link + L_V + 4,
                c1[0] * lv + c1[1] * l0 + c1[2] * l1,
            );
            store_f32(
                scratch,
                link + L_V + 5,
                c2[0] * lv + c2[1] * l0 + c2[2] * l1,
            );
        } else {
            let mut k = 0u32;
            while k < DOF {
                let s = load_f32(scratch, link + L_S + k);
                let base = load_f32(scratch, temp + T_SIX + k);
                store_f32(scratch, link + L_V + k, base + s * qd);
                k += 1;
            }
        }
        let v0 = load_f32(scratch, link + L_V);
        let v1 = load_f32(scratch, link + L_V + 1);
        let v2 = load_f32(scratch, link + L_V + 2);
        let v3 = load_f32(scratch, link + L_V + 3);
        let v4 = load_f32(scratch, link + L_V + 4);
        let v5 = load_f32(scratch, link + L_V + 5);
        let qx = load_f32(state, sbase + S_QUAT);
        let qy = load_f32(state, sbase + S_QUAT + 1);
        let qz = load_f32(state, sbase + S_QUAT + 2);
        let qw = load_f32(state, sbase + S_QUAT + 3);
        // Body velocities are world-frame: rot·v, lane by lane.
        store_f32(
            state,
            sbase + S_ANGVEL,
            rotate_x(qx, qy, qz, qw, v0, v1, v2),
        );
        store_f32(
            state,
            sbase + S_ANGVEL + 1,
            rotate_y(qx, qy, qz, qw, v0, v1, v2),
        );
        store_f32(
            state,
            sbase + S_ANGVEL + 2,
            rotate_z(qx, qy, qz, qw, v0, v1, v2),
        );
        store_f32(
            state,
            sbase + S_LINVEL,
            rotate_x(qx, qy, qz, qw, v3, v4, v5),
        );
        store_f32(
            state,
            sbase + S_LINVEL + 1,
            rotate_y(qx, qy, qz, qw, v3, v4, v5),
        );
        store_f32(
            state,
            sbase + S_LINVEL + 2,
            rotate_z(qx, qy, qz, qw, v3, v4, v5),
        );
        clear_one_shot(state, sbase);
        slot += 1;
    }
}

/// Clears every pose record to the inert identity (`JointTrs::IDENTITY` at
/// weight zero, the blend's initial value): joints outside the chain never
/// blend stale data.
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn clear_pose_records(pose: &Storage<u32, 0, ABA_POSE, ReadWrite>, joints: u32) {
    let mut joint = 0u32;
    while joint < joints {
        let at = joint * POSE_WORDS;
        let mut lane = 0u32;
        while lane < POSE_WORDS {
            let mut value = 0.0;
            if lane == POSE_R + VEC3_LANES {
                value = 1.0;
            }
            store_f32(pose, at + lane, value);
            lane += 1;
        }
        joint += 1;
    }
}

/// Writes the §4.1 local pose of `link` into its pose record: the body pose
/// against the parent body (rotation `R_p⁻¹·R_c`, translation
/// `R_p⁻¹·(p_c − p_p)` divided by the parent's accumulated bind scale), and
/// the live blend weight clamped to `[0, 1]` (`Clamped01`, like the CPU
/// packing). The root has no parent frame: it writes its pose undivided. A
/// non-finite frame or a degenerate bind scale writes the inert identity
/// record (weight zero) instead: the consumer never blends a broken pose.
// qual:allow(complexity, max_function_lines=100) reason: "one record: the parent-relative seam, its validity checks and the twelve lane writes"
// qual:allow(complexity, magic_numbers) reason: "quaternion lanes and pose record offsets"
// qual:allow(srp, max_parameters=5) reason: "the three buffers and the two record bases"
// qual:allow(dry, fragment) reason: "the twelve record lanes are written one by one, like the tether's wrench lanes; a loop over storage addresses would obscure the layout"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn store_pose_record(
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    pose: &Storage<u32, 0, ABA_POSE, ReadWrite>,
    cbase: u32,
    sbase: u32,
) {
    let at = constants.load(cbase + C_POSE_SLOT) * POSE_WORDS;
    let q = load_vec3(state, sbase + S_QUAT);
    let qw = load_f32(state, sbase + S_QUAT + 3);
    let mut tx = load_f32(state, sbase + S_POS);
    let mut ty = load_f32(state, sbase + S_POS + 1);
    let mut tz = load_f32(state, sbase + S_POS + 2);
    let mut rx = q.x;
    let mut ry = q.y;
    let mut rz = q.z;
    let mut rw = qw;
    let mut ok = 1u32;
    let parent = constants.load(cbase + C_POSE_PARENT);
    if parent != NONE {
        let pbase = parent * S_WORDS;
        let pq = load_vec3(state, pbase + S_QUAT);
        let pqw = load_f32(state, pbase + S_QUAT + 3);
        let ox = tx - load_f32(state, pbase + S_POS);
        let oy = ty - load_f32(state, pbase + S_POS + 1);
        let oz = tz - load_f32(state, pbase + S_POS + 2);
        tx = rotate_x(-pq.x, -pq.y, -pq.z, pqw, ox, oy, oz);
        ty = rotate_y(-pq.x, -pq.y, -pq.z, pqw, ox, oy, oz);
        tz = rotate_z(-pq.x, -pq.y, -pq.z, pqw, ox, oy, oz);
        // conj(parent) · child.
        rx = pqw * q.x - pq.x * qw - pq.y * q.z + pq.z * q.y;
        ry = pqw * q.y + pq.x * q.z - pq.y * qw - pq.z * q.x;
        rz = pqw * q.z - pq.x * q.y + pq.y * q.x - pq.z * qw;
        rw = pqw * qw + pq.x * q.x + pq.y * q.y + pq.z * q.z;
        // The parent's accumulated bind scale is folded into the bind
        // frames, so the seam divides it out again. Only a child has a
        // parent frame: the root keeps its pose as-is, like the CPU seam
        // (`local_against_parent` runs for children only).
        let scale = load_vec3(constants, cbase + C_POSE_SCALE);
        if scale.x != 0.0
            && scale.y != 0.0
            && scale.z != 0.0
            && finite(scale.x) == 1
            && finite(scale.y) == 1
            && finite(scale.z) == 1
        {
            tx /= scale.x;
            ty /= scale.y;
            tz /= scale.z;
        } else {
            ok = 0;
        }
    }
    // The seam fails closed: any non-finite lane writes the inert record
    // instead of a garbage pose.
    let local = [tx, ty, tz, rx, ry, rz, rw];
    let mut k = 0u32;
    while k < 7 {
        if finite(local[k as usize]) == 0 {
            ok = 0;
        }
        k += 1;
    }
    let scaled = [tx, ty, tz];
    k = 0;
    while k < 3 {
        if finite(scaled[k as usize]) == 0 {
            ok = 0;
        }
        k += 1;
    }
    // The IK record's weight is `Clamped01` (CPU `pack_ik_ragdoll`): a raw
    // out-of-range weight would over-blend, a non-finite one is no weight.
    let raw_weight = load_f32(state, sbase + S_WEIGHT);
    let mut weight = 0.0;
    if finite(raw_weight) == 1 {
        weight = clamp_f32(raw_weight, 0.0, 1.0);
    }
    if ok == 0 {
        tx = 0.0;
        ty = 0.0;
        tz = 0.0;
        rx = 0.0;
        ry = 0.0;
        rz = 0.0;
        rw = 1.0;
        weight = 0.0;
    }
    store_f32(pose, at + POSE_T, tx);
    store_f32(pose, at + POSE_T + 1, ty);
    store_f32(pose, at + POSE_T + 2, tz);
    store_f32(pose, at + POSE_R, rx);
    store_f32(pose, at + POSE_R + 1, ry);
    store_f32(pose, at + POSE_R + 2, rz);
    store_f32(pose, at + POSE_R + 3, rw);
    store_f32(pose, at + POSE_W, weight);
}

/// Writes the pose output of one chain: clears the joint records, then fills
/// every bone record from the post-step body poses. Disabled
/// (`P_POSE_JOINTS == 0`) leaves the buffer untouched.
// qual:allow(srp, max_parameters=5) reason: "the four buffers plus the chain length"
// qual:allow(test_quality, untested) reason: "shader helper; the headless device parity gate runs the generated WGSL against the CPU engine"
fn write_pose_records(
    params: &Storage<u32, 0, ABA_PARAMS>,
    constants: &Storage<u32, 0, ABA_CONSTANTS>,
    state: &Storage<u32, 0, ABA_STATE, ReadWrite>,
    pose: &Storage<u32, 0, ABA_POSE, ReadWrite>,
    link_count: u32,
) {
    let joints = params.load(P_POSE_JOINTS);
    if joints == 0 {
        return;
    }
    clear_pose_records(pose, joints);
    let mut i = 0u32;
    while i < link_count {
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        if constants.load(cbase + C_POSE_SLOT) != NONE {
            store_pose_record(constants, state, pose, cbase, sbase);
        }
        i += 1;
    }
}

/// GPU ragdoll chain tick: drives, one ABA step and integration for one
/// chain. `id` past zero is a no-op (one chain per dispatch).
// qual:api — wasm export declared by `#[gpu_entry]`.
// One invocation per dispatch: the chain is sequential, extra lanes would
// only exit.
#[gpu_entry(compute(threads(1)))]
pub fn cs_main_chain(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] params: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] constants: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] state: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] scratch: Storage<u32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] pose: Storage<u32, ReadWrite>,
) {
    if id != 0 {
        return;
    }
    let link_count = params.load(P_LINKS);
    let scratch_base = params.load(P_SCRATCH);
    let order_base = params.load(P_ORDER);
    let h = load_f32(&params, P_DT);
    if link_count == 0 || h <= 0.0 {
        return;
    }
    let mut i = 0u32;
    while i < link_count {
        let cbase = i * C_WORDS;
        let sbase = i * S_WORDS;
        if constants.load(cbase + C_KIND) == KIND_REVOLUTE {
            stage_drive(&constants, &state, cbase, sbase);
        }
        i += 1;
    }
    resync_coordinates(&constants, &state, link_count);
    pass1_outward(
        &params,
        &constants,
        &state,
        &scratch,
        link_count,
        scratch_base,
        order_base,
    );
    pass2_inward(
        &params,
        &constants,
        &state,
        &scratch,
        link_count,
        scratch_base,
        order_base,
        h,
    );
    pass3_acceleration(
        &params,
        &constants,
        &state,
        &scratch,
        link_count,
        scratch_base,
        order_base,
    );
    integrate(
        &params,
        &constants,
        &state,
        &scratch,
        link_count,
        scratch_base,
        order_base,
        h,
    );
    propagate_velocities(
        &params,
        &constants,
        &state,
        &scratch,
        link_count,
        scratch_base,
        order_base,
    );
    write_pose_records(&params, &constants, &state, &pose, link_count);
}

/// ABI invariants the host staging (`ornis-physics`'s `gpu::aba`) relies on:
/// every record field is pinned here, so a layout edit breaks the build
/// instead of silently reading the wrong word.
const _: () = {
    assert!(P_ORDER_BASE == 8);
    assert!(KIND_FIXED == 0);
    assert!(C_REF + 1 == C_DAMPING);
    assert!(C_TETHER_P + 3 == C_TETHER_Q);
    assert!(C_TETHER_Q + 4 == C_DRIVE_AXIS);
    assert!(C_POSE_PARENT + 1 == C_POSE_SCALE);
    assert!(C_POSE_SCALE + 3 == C_POSE_SLOT);
    assert!(C_POSE_SLOT + 1 == C_WORDS);
    assert!(POSE_T == 0);
    assert!(POSE_R + 4 == POSE_W);
    assert!(POSE_W + 4 == POSE_WORDS);
    assert!(POSE_WORDS == 12);
    assert!(S_WEIGHT + 2 == S_EXT_ANG);
    assert!(S_EXT_LIN + 3 == S_WORDS);
    assert!(T_WORDS == T_SOLVE + DOF * AUGMENTED);
};

#[cfg(test)]
mod tests {
    use super::wrap_pi;

    /// The host arm of the wrap is `rem_euclid` to the signed half turn: the
    /// exact form the device evaluates through `floor`.
    #[test]
    fn wrap_pi_maps_to_the_signed_half_turn() {
        let pi = core::f32::consts::PI;
        let tau = core::f32::consts::TAU;
        assert!((wrap_pi(0.3) - 0.3).abs() < 1e-6);
        assert!((wrap_pi(pi + 0.1) - (-pi + 0.1)).abs() < 1e-5);
        assert!((wrap_pi(-pi - 0.1) - (pi - 0.1)).abs() < 1e-5);
        assert!(wrap_pi(tau).abs() < 1e-5);
    }
}
