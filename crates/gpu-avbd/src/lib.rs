//! GPU AVBD kernels: the device-side solves of the AVBD solver, translated
//! from stable Rust through LLVM IR (`ornis-llvm2gpu`) into the checked-in
//! `*_generated.wgsl` artifacts in `crates/physics/src/gpu/`.
//!
//! The crate holds the whole ladder of kernels, not just the inertial rung:
//!
//! - [`cs_main`] (rung 1): the inertial Hessian diagonal and its diagonal LDL
//!   solve, one invocation per body, no contacts. The CPU references it must
//!   agree with live in `ornis-physics` (`avbd_inertial_hessian_diag`,
//!   `avbd_diag_solve_cpu`).
//! - [`cs_main_row`] (rung 2): inertial Hessian, one stamped contact row and
//!   a dense `6×6` LDL per body, with a breakdown flag.
//! - [`cs_main_multi`] (rung 3): per-body dense `6×6` LDL (the top-left `3×3`
//!   for deformable particles, selected by `dof_kind`) over any number of
//!   rows rebuilt from live poses and the packed device scene: contacts
//!   (push-only normal, anisotropic friction, rolling/torsion couples,
//!   weighted particle sides), every AVBD joint kind, and deformable
//!   elements (membrane, bending, tet, edge). It also integrates poses,
//!   honours the per-dispatch solve gate and walks the colour index list.
//! - [`cs_main_scene_dual`] (rung 3): the device dual update for packed
//!   contact pairs (isotropic or anisotropic friction, rolling/torsion) and
//!   joint records in one dispatch over `max(pairs, joints)` lanes.
//! - [`cs_main_dual`] (rung 3): the scalar dual update (`duals`,
//!   `violations`, `active`).
//! - [`aba::cs_main_chain`]: one GPU ragdoll chain tick — hinge drives, the
//!   Featherstone ABA passes and semi-implicit integration, one invocation
//!   per chain.
//!
//! Shared pure helpers keep the CPU sweep and the device kernel on one
//! implementation: [`membrane_vertex`], [`bend_vertex`], [`tet_vertex`],
//! [`edge_vertex_terms`] (`element` module, #348/#350) and the dense `3×3`
//! kernels of the `math` module ([`solve_3x3`], [`psd_project_3`]).
//!
//! The engine-side GPU path is opt-in and off by default: it attaches through
//! `AvbdEngine::set_gpu_multi_solver` behind the `gpu` feature of
//! `ornis-physics`, and the authoritative CPU sweep stays the fallback.
//!
//! Buffers of the AVBD kernels are word-addressed — [`Storage`] of `f32` —
//! because the host uploads `#[repr(C)]` records, exactly as the hand written
//! kernels read them. The rung-1 [`cs_main`] bindings are:
//!
//! | binding | words | meaning |
//! |---|---|---|
//! | 0 | `inertia[3]`, `inv_mass` | mass roster, one record per body |
//! | 1 | `velocity[3]`, pad, `angular[3]`, pad | base residual |
//! | 2 | same as 1 | solved delta (read-write) |
//! | 3 | `count` + pad | bodies to solve |
//! | 4 | `dt` + pad | timestep |
//!
//! In the rung-1 diagonal solve, statics (`inv_mass <= 0`) and a degenerate
//! timestep assemble a zero Hessian, and the solve zeroes those lanes instead
//! of dividing — the shader has no `Option`, so "no solution" and "solves to
//! zero" are the same answer on both sides of the comparison.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::StorageAccess;
use ornis_gpu_shader::TYPE_TAG_F32;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::atan2;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::dot2;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::global_invocation_lane;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

mod element;
mod math;

pub use element::{
    AXES, ELEMENT_PAYLOAD_WORDS, J_MIN, MAX_ELEMENT_VERTICES, bend_energy, bend_vertex, dihedral,
    edge_vertex, element_kind_ported, element_kind_vertices, element_rows, element_vertex,
    membrane_energy, membrane_vertex, stamp_lower_3, tet_energy, tet_vertex,
};
pub use math::{
    clamp_psd_2, det_3, frobenius_sq, identity_3, invert_3, mat_mul_3, psd_project_3, transpose_3,
};
pub mod aba;
pub mod broadphase;

/// Body count uniform: the count and three pad words.
pub struct BodyCount;

impl GpuStruct for BodyCount {
    /// The count uniform is struct 0.
    const ID: u32 = 0;
    /// `[body_count, joints, points_off, joints_off, elements_off, elements,
    /// pad, pad]` (8 u32, 32 B). Every region offset is a word index into the
    /// scene buffer; the joint count and offsets keep slots 1 and 3 so the
    /// pre-element ABI is a strict prefix. Slots 4/5 carry the element region
    /// (#350), empty when no body has elements.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32; 8];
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
///
/// Shared with the host reference sweep (`avbd_deform_reference_sweep`) so the
/// CPU mirror of the kernel cannot drift.
#[inline(always)]
pub fn hessian_lin(inv_mass: f32, dt: f32) -> f32 {
    let mut h = 0.0;
    if inv_mass > 0.0 {
        let dt2 = dt * dt;
        if dt2 > DEGENERATE_DT2 {
            h = 1.0 / (inv_mass * dt2);
        }
    }
    h
}

/// Implicit mass-proportional (Rayleigh) damping rate `c/h` of a deformable
/// particle: `damping / dt` for a positive rate, `0.0` otherwise.
///
/// Shared by the CPU deform sweep (`DeformableBody::solve_sweep_inner`),
/// [`stamp_particle_damping`] and the colour-ordered reference so the sign and
/// zero-rate rule cannot diverge between CPU and device.
#[inline(always)]
pub fn particle_damping_over_h(damping: f32, dt: f32) -> f32 {
    if damping > 0.0 { damping / dt } else { 0.0 }
}

/// Stamp implicit mass-proportional damping of one particle into the top-left
/// `3×3` of the assembled `6×6` (`h`) and the linear residual (`b`).
///
/// Mass-proportional damping is a property of the vertex's body, not of an
/// element: it enters once per particle as `c/h` on the three linear diagonal
/// entries and `c/h·(x − prev_x)` in the residual, where `prev_x` is the
/// step-start position (`pos0` of the staged particle record). Constant
/// indices keep `h` in registers for the backend.
#[inline(always)]
pub fn stamp_particle_damping(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    damping: f32,
    dt: f32,
    pos: [f32; LINEAR],
    prev_pos: [f32; LINEAR],
) {
    let damp_over_h = particle_damping_over_h(damping, dt);
    h[0] += damp_over_h;
    h[7] += damp_over_h;
    h[14] += damp_over_h;
    b[0] += damp_over_h * (pos[0] - prev_pos[0]);
    b[1] += damp_over_h * (pos[1] - prev_pos[1]);
    b[2] += damp_over_h * (pos[2] - prev_pos[2]);
}

/// Hessian entry `value/dt²` (one angular diagonal or world-block entry), or
/// `0.0` for a degenerate `dt`.
#[inline(always)]
fn hessian_ang(value: f32, dt: f32) -> f32 {
    let dt2 = dt * dt;
    let mut h = 0.0;
    if dt2 > DEGENERATE_DT2 {
        h = value / dt2;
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
/// [`LINEAR_DOFS`] as an array length / index.
const LINEAR: usize = LINEAR_DOFS as usize;
/// Entries of the dense linear block (`LINEAR × LINEAR`).
const LINEAR_ENTRIES: usize = LINEAR * LINEAR;
/// Offset of the angular block inside the 6-vector.
const ANGULAR_START: u32 = LINEAR_DOFS;
/// Words per `(lambda, pen)` dual pair.
const DUAL_WORDS: u32 = 2;
/// Boundary between an encoded `false` (`0.0`) and `true` (`1.0`).
const FLAG_BIAS: f32 = 0.5;
/// Words per pose record: `position.xyz`, pad, `orientation.xyzw`.
const POSE_STRIDE: u32 = 8;
/// Bind-group slot of the pose buffer in the unified kernel.
const POSE_BINDING: u32 = 6;
/// Word of `orientation.x` inside a pose record.
const POSE_ROT_OFFSET: u32 = 4;
/// Orientation lanes in a pose record.
const ROT_LANES: u32 = 4;
const QUAT_W: u32 = 3;
/// One half, for the half-angle exponential.
const HALF: f32 = 0.5;
/// Lengths below this are treated as zero (matches the CPU `NEAR_ZERO`).
const VEC_EPS: f32 = 1e-9;
/// Full turn split, for the angle wrap (CPU `wrap_pi` uses `PI`/`TAU`).
const PI: f32 = core::f32::consts::PI;
/// One full turn, twice [`PI`].
const TAU: f32 = core::f32::consts::TAU;
/// Reference-axis dot below which the joint tangent frame picks X instead of Y
/// (mirrors the CPU `TANGENT_REF_AXIS_DOT`).
pub const TANGENT_REF_DOT: f32 = 0.9;

/// Contact rows with `|C|` below this carry no fresh violation.
pub const C_EPS: f32 = 1e-7;
/// Stabilization: only `(1 - ALPHA)` of the step-start violation enters `C`.
pub const ALPHA: f32 = 0.99;
/// Speculative contact margin folded into the normal `C0`.
pub const MARGIN: f32 = 0.01;
/// Contact penalty cap (CPU `PENALTY_MAX`).
pub const PENALTY_MAX: f32 = 1.0e10;
/// Linear contact penalty growth per unit violation (CPU `BETA`).
pub const DUAL_BETA: f32 = 10000.0;
/// Static-friction residual threshold (CPU `STICK_THRESH`).
pub const STICK_THRESH: f32 = 0.00001;
/// Fixed penalty of the rolling/torsion rows (CPU `ROLL_PEN`): no dual ramp,
/// the torque cap shapes the resistance.
pub const ROLL_PEN: f32 = 100.0;
/// Angular joint penalty growth per unit violation (CPU `BETA_ANG`).
pub const JOINT_DUAL_BETA_ANG: f32 = 100.0;
/// Invocations along X in one `cs_main_multi` workgroup.
///
/// `gpu_entry` requires a literal thread count; the generated-WGSL regression
/// test keeps its `threads(64)` attribute tied to this host-dispatch constant.
pub const MULTI_WORKGROUP: u32 = 64;
/// Uniform slot carrying the packed joint-region word offset.
const DUAL_JOINTS_OFF_SLOT: usize = 3;
/// Uniform slot carrying the packed contact side-list word offset.
const DUAL_SIDES_OFF_SLOT: usize = 6;

/// Words per packed joint record.
///
/// The gear extension (referenced joints, ratio and step-start phase memory)
/// is the tail of the record, so every pre-gear lane keeps its offset.
pub const SCENE_JOINT_WORDS: u32 = 88;
/// Joint body A index.
pub const SCENE_JOINT_A: u32 = 0;
/// Joint body B index.
pub const SCENE_JOINT_B: u32 = 1;
/// Joint kind: see [`JOINT_KIND_BALL`] and friends.
pub const SCENE_JOINT_KIND: u32 = 2;
/// Local anchor on body A.
pub const SCENE_JOINT_LA: u32 = 4;
/// Local anchor on body B.
pub const SCENE_JOINT_LB: u32 = 7;
/// Fixed assembly anchor separation in A's local frame.
pub const SCENE_JOINT_DREF: u32 = 10;
/// Fixed assembly relative quaternion `qa⁻¹qb` (`xyzw`).
pub const SCENE_JOINT_QREF: u32 = 13;
/// Linear dual multipliers (limit slot 2 for a prismatic joint).
pub const SCENE_JOINT_LAM_L: u32 = 17;
/// Linear penalties (limit slot 2 for a prismatic joint).
pub const SCENE_JOINT_PEN_L: u32 = 20;
/// Angular dual multipliers (limit slot 2 for a revolute joint).
pub const SCENE_JOINT_LAM_A: u32 = 23;
/// Angular penalties (limit slot 2 for a revolute joint).
pub const SCENE_JOINT_PEN_A: u32 = 26;
/// Travel reference: revolute reference twist (rad), prismatic/distance/spring
/// reference length (m), rope maximum length (m); unused by ball/fixed.
pub const SCENE_JOINT_REF: u32 = 29;
/// Limit window lower bound (revolute rad / prismatic m).
pub const SCENE_JOINT_LIM_LO: u32 = 30;
/// Limit window upper bound; `lo > hi` encodes "no limit".
pub const SCENE_JOINT_LIM_HI: u32 = 31;
/// Hinge/slide axis on body A, in A's local frame.
pub const SCENE_JOINT_AX_A: u32 = 32;
/// Hinge/slide axis on body B, in B's local frame.
pub const SCENE_JOINT_AX_B: u32 = 35;
/// Motor target speed (rad/s or m/s). Host-only metadata: the deadbeat motor
/// impulse runs on the host before the sweep, so the kernel never reads it;
/// it is packed so the host can validate a downloaded record against the live
/// joint.
pub const SCENE_JOINT_MOT_TARGET: u32 = 38;
/// Motor maximum force/torque. Host-only metadata, see
/// [`SCENE_JOINT_MOT_TARGET`].
pub const SCENE_JOINT_MOT_MAX: u32 = 39;
/// Linear equality row count of this joint kind. Host-only metadata: the
/// kernel branches on [`SCENE_JOINT_KIND`], which implies the counts; packed
/// for low-level consumers and layout validation.
pub const SCENE_JOINT_LIN_ROWS: u32 = 40;
/// Angular equality row count of this joint kind. Host-only metadata, see
/// [`SCENE_JOINT_LIN_ROWS`].
pub const SCENE_JOINT_ANG_ROWS: u32 = 41;
/// One-sided limit accumulator: revolute `acc_lim` or prismatic `lim_dual`.
pub const SCENE_JOINT_LIMIT_DUAL: u32 = 42;
/// Spring stiffness (force/length or 1/s², see [`SCENE_JOINT_SPRING_MODEL`]).
pub const SCENE_JOINT_SPRING_STIFFNESS: u32 = 44;
/// Spring damping coefficient (same model split as the stiffness).
pub const SCENE_JOINT_SPRING_DAMPING: u32 = 45;
/// Spring model: `0` = force-based, `1` = acceleration-based (the CPU
/// `MotorModel` split).
pub const SCENE_JOINT_SPRING_MODEL: u32 = 46;
/// Wheel axle on body A, in A's local frame.
pub const SCENE_JOINT_BX_A: u32 = 47;
/// Wheel axle on body B, in B's local frame.
pub const SCENE_JOINT_BX_B: u32 = 50;
/// Wheel suspension spring frequency (Hz); `<= 0` degrades to a rigid row.
pub const SCENE_JOINT_SUSP_FREQ: u32 = 53;
/// Wheel suspension damping ratio.
pub const SCENE_JOINT_SUSP_DAMPING: u32 = 54;
/// SixDof linear axis config codes (`0` free, `1` locked, `2` limited).
pub const SCENE_JOINT_SIX_LIN_CODE: u32 = 55;
/// SixDof linear limit minima (meaningful for limited axes).
pub const SCENE_JOINT_SIX_LIN_MIN: u32 = 58;
/// SixDof linear limit maxima (meaningful for limited axes).
pub const SCENE_JOINT_SIX_LIN_MAX: u32 = 61;
/// SixDof angular axis config codes.
pub const SCENE_JOINT_SIX_ANG_CODE: u32 = 64;
/// SixDof angular limit minima.
pub const SCENE_JOINT_SIX_ANG_MIN: u32 = 67;
/// SixDof angular limit maxima.
pub const SCENE_JOINT_SIX_ANG_MAX: u32 = 70;
/// SixDof one-sided limit forces: slots 0..3 linear XYZ, 3..6 angular XYZ.
pub const SCENE_JOINT_SACC: u32 = 73;
/// Gear only: indices of the two coordinated joint records.
pub const SCENE_JOINT_GB: u32 = 80;
/// Gear only: transmission ratio of `coord_a + ratio * coord_b = const`.
pub const SCENE_JOINT_RATIO: u32 = 82;
/// Gear only: step-start raw side coordinates, the unwrap reference.
pub const SCENE_JOINT_PHASE_RAW: u32 = 83;
/// Gear only: step-start continuous side coordinates (multi-turn aware).
pub const SCENE_JOINT_PHASE_CONT: u32 = 85;

/// Joint kind code for a ball joint (three linear anchor rows).
pub const JOINT_KIND_BALL: u32 = 0;
/// Joint kind code for a fixed joint (three linear + three angular rows).
pub const JOINT_KIND_FIXED: u32 = 1;
/// Joint kind code for a revolute/hinge joint (three linear + two angular
/// rows, plus a one-sided angular limit row when limited).
pub const JOINT_KIND_REVOLUTE: u32 = 2;
/// Joint kind code for a prismatic/slider joint (two linear + two angular
/// rows, plus a one-sided linear limit row when limited).
pub const JOINT_KIND_PRISMATIC: u32 = 3;
/// Joint kind code for a distance rod (one linear row along the anchor
/// delta, equality).
pub const JOINT_KIND_DISTANCE: u32 = 4;
/// Joint kind code for a rope (one one-sided linear row along the anchor
/// delta, pulls only past the maximum).
pub const JOINT_KIND_ROPE: u32 = 5;
/// Joint kind code for a spring (one fixed-penalty linear row about the rest
/// length, no dual state).
pub const JOINT_KIND_SPRING: u32 = 6;
/// Joint kind code for a free 6-DOF motor (no position rows; its deadbeat
/// velocity impulse runs on the host before the sweep).
pub const JOINT_KIND_MOTOR: u32 = 7;
/// Joint kind code for a wheel (two perpendicular linear rows, two axle
/// angular rows and a suspension spring or rigid slide row).
pub const JOINT_KIND_WHEEL: u32 = 8;
/// Joint kind code for a six-DOF joint (per-axis free/locked/limited rows in
/// body A's assembly frame).
pub const JOINT_KIND_SIXDOF: u32 = 9;
/// Joint kind code for a gear: one shared row coupling the coordinates of two
/// other revolute/prismatic joint records.
pub const JOINT_KIND_GEAR: u32 = 10;

/// SixDof axis config code for a free axis.
pub const SIX_AXIS_FREE: u32 = 0;
/// SixDof axis config code for a locked axis.
pub const SIX_AXIS_LOCKED: u32 = 1;
/// SixDof axis config code for a limited axis (one-sided window).
pub const SIX_AXIS_LIMITED: u32 = 2;

/// Spring model code for force-based stiffness/damping.
pub const SPRING_MODEL_FORCE: u32 = 0;
/// Spring model code for acceleration-based stiffness/damping.
pub const SPRING_MODEL_ACCEL: u32 = 1;

/// Angular travel slop of a revolute limit (CPU `LIMIT_SLOP_ANG`).
pub const LIMIT_SLOP_ANG: f32 = 0.005;
/// Slide travel slop of a prismatic limit (CPU `LIMIT_SLOP_LIN`).
pub const LIMIT_SLOP_LIN: f32 = 0.002;
/// Cap on limit-row penalties (CPU `LIM_PEN_MAX`): a limit holds a
/// persistent bias, so an uncapped ramp would cross explicit stability.
pub const LIMIT_PEN_MAX: f32 = 1.0e4;

// System-record words the row builder needs.
/// Word of `pos0.x` inside a rung-3 system record.
const SYS_POS0_WORD: u32 = 24;
/// Word of `rot0.x` inside a rung-3 system record.
const SYS_ROT0_WORD: u32 = 28;
/// Word of `shape.is_sphere` inside a rung-3 system record.
const SYS_SHAPE_WORD: u32 = 14;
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
/// Words per rung-3 system record: mass/state (12), row range/shape (4),
/// inertial/step-start poses (16), pair range (2), solve flag/pad (2),
/// joint range (2), pad (2).
const MULTI_SYSTEM_WORDS: u32 = 40;
/// Word of `row_start` inside a rung-3 system record.
///
/// For a rigid body this is the first scalar row in the flattened row buffer.
/// For a particle it is the first entry of the particle's element CSR range in
/// the scene's element incidence list (a particle never stages host rows).
const ROW_START_WORD: u32 = 12;
/// Word of `row_count` inside a rung-3 system record (element CSR count for a
/// particle, see [`ROW_START_WORD`]).
const ROW_COUNT_WORD: u32 = 13;
/// Word of `pair_start` inside a rung-3 system record (offset 128).
const PAIR_START_WORD: u32 = 32;
/// Word of `pair_count` inside a rung-3 system record.
const PAIR_COUNT_WORD: u32 = 33;
/// Word of the independent per-dispatch solve gate.
const SOLVE_ENABLED_WORD: u32 = 34;
/// Word of this body's first entry in the joint incidence list.
const JOINT_START_WORD: u32 = 36;
/// Word of this body's incident joint count.
const JOINT_COUNT_WORD: u32 = 37;
/// Word of `dof_kind` inside a rung-3 system record (`pad[0]`).
///
/// The 40-word record keeps its size: the particle kind reinterprets the two
/// trailing pad words instead of growing every record (20 % more staging on
/// every body, rigid ones included, for naming clarity only).
pub const MULTI_DOF_KIND_WORD: u32 = 38;
/// `dof_kind` of a rigid body: 6 DOF, full `6×6` solve and pose integration.
pub const DOF_KIND_RIGID: u32 = 0;
/// `dof_kind` of a deformable particle: 3 DOF, `3×3` linear solve and
/// position-only integration (orientation stays identity).
pub const DOF_KIND_PARTICLE: u32 = 1;
/// Word of the particle mass-proportional damping rate inside a rung-3 system
/// record (`pad[1]`).
///
/// The second trailing pad word of the 40-word record: `0.0` for rigid bodies
/// (which already carry their own joint/drive damping), `c` in 1/s for a
/// particle vertex. `pos0.xyz` of the same record is the particle's step-start
/// position `prev_x`, so no extra position staging is needed.
pub const MULTI_PARTICLE_DAMPING_WORD: u32 = 39;

/// Words per packed element record (#350 scene ABI).
///
/// Elements are appended after the joint incidence list and read through a
/// per-particle CSR. The record is `[kind, v0..v3, vertex_count, extra_start,
/// extra_count, payload[16], lam[4], pen[4]]`; every kind (membrane, bending,
/// tet, edge) is staged since M3.
pub const SCENE_ELEMENT_WORDS: u32 = 32;
/// Vertex slots in an element record (`v0..v3`).
pub const SCENE_ELEMENT_VERTEX_SLOTS: u32 = 4;
/// Most vertices one element record may reference (the four slots).
pub const SCENE_ELEMENT_MAX_VERTICES: u32 = SCENE_ELEMENT_VERTEX_SLOTS;
/// Payload words in an element record (per-kind meaning).
pub const SCENE_ELEMENT_PAYLOAD_WORDS: u32 = 16;
/// Dual slots in an element record (`lam` and `pen` each).
pub const SCENE_ELEMENT_DUAL_SLOTS: u32 = 4;
/// Word 0 of an element record: the element kind (see
/// [`ELEMENT_KIND_MEMBRANE`]).
pub const SCENE_ELEMENT_KIND: u32 = 0;
/// Words 1..4 of an element record: vertex indices (only the first
/// `vertex_count` are meaningful).
pub const SCENE_ELEMENT_V0: u32 = 1;
/// Second vertex slot of an element record.
pub const SCENE_ELEMENT_V1: u32 = 2;
/// Word 5: vertices this element actually references (2..4). Words 6/7 are
/// the variadic extra-vertex `(start, count)`, zero for an edge.
pub const SCENE_ELEMENT_VERTEX_COUNT: u32 = 5;
/// Words 8..23: per-kind rest data and material parameters.
pub const SCENE_ELEMENT_PAYLOAD: u32 = 8;
/// Words 24..27: reserved ALM multipliers, one per row slot (zero through
/// M2: element rows are primal-only).
pub const SCENE_ELEMENT_LAM: u32 = 24;
/// Words 28..31: penalty stiffness, one per row slot (filled for
/// penalty-row kinds, zero for energy kinds).
pub const SCENE_ELEMENT_PEN: u32 = 28;

/// Element kind code of a StVK cloth membrane triangle: one block per
/// vertex from the clamped material tangent (payload in
/// [`ELEMENT_MEMBRANE_DM_INV`]..).
///
/// The `Element` enum order in `ornis-physics` is the ABI: membrane `0`,
/// bending `1`, tet `2`, edge `3`. Codes are pinned by a layout test.
pub const ELEMENT_KIND_MEMBRANE: u32 = 0;
/// Element kind code of a dihedral bending hinge over four vertices: the
/// Gauss-Newton block `k g gᵀ` per vertex (payload in
/// [`ELEMENT_BEND_REST_ANGLE`]..).
pub const ELEMENT_KIND_BEND: u32 = 1;
/// Element kind code of a Neo-Hookean tetrahedron: one PSD-projected
/// per-vertex block from the shared Neo-Hookean tangent (payload in
/// [`ELEMENT_TET_DM_INV`]..).
pub const ELEMENT_KIND_TET: u32 = 2;
/// Element kind code of a distance (edge) element: one primal row
/// `C = |x1 - x0| - rest` at the record's penalty stiffness.
pub const ELEMENT_KIND_EDGE: u32 = 3;

/// First membrane payload word: the four `Dm^-1` entries in row-major order
/// (`[0][0], [0][1], [1][0], [1][1]`).
pub const ELEMENT_MEMBRANE_DM_INV: u32 = 0;
/// Membrane payload word: rest area (m^2).
pub const ELEMENT_MEMBRANE_REST_AREA: u32 = 4;
/// Membrane payload word: surface shear modulus (N/m).
pub const ELEMENT_MEMBRANE_MU: u32 = 5;
/// Membrane payload word: surface first Lamé parameter (N/m).
pub const ELEMENT_MEMBRANE_LAMBDA: u32 = 6;
/// Membrane payload word: reserved per-element damping slot (`0` — body
/// mass-proportional damping is staged per vertex in
/// [`MULTI_PARTICLE_DAMPING_WORD`], not per incident element).
pub const ELEMENT_MEMBRANE_DAMPING: u32 = 7;
/// Last of the four membrane `Dm^-1` payload words (`dm_inv[1][1]`).
pub const ELEMENT_MEMBRANE_DM_INV_LAST: u32 = ELEMENT_MEMBRANE_DM_INV + 3;

/// First tet payload word: the nine `Dm^-1` entries in row-major order.
pub const ELEMENT_TET_DM_INV: u32 = 0;
/// Tet payload word: rest volume (m^3).
pub const ELEMENT_TET_REST_VOLUME: u32 = 9;
/// Tet payload word: shear modulus.
pub const ELEMENT_TET_MU: u32 = 10;
/// Tet payload word: first Lamé parameter.
pub const ELEMENT_TET_LAMBDA: u32 = 11;
/// Tet payload word: reserved per-element damping slot (`0` — body
/// mass-proportional damping is staged per vertex in
/// [`MULTI_PARTICLE_DAMPING_WORD`], not per incident tet).
pub const ELEMENT_TET_DAMPING: u32 = 12;

/// Bend payload word: rest dihedral angle (rad).
pub const ELEMENT_BEND_REST_ANGLE: u32 = 0;
/// Bend payload word: angular stiffness (N m/rad).
pub const ELEMENT_BEND_STIFFNESS: u32 = 1;
/// Bend payload word: reserved per-element damping slot (`0` — body damping
/// lives in [`MULTI_PARTICLE_DAMPING_WORD`]).
pub const ELEMENT_BEND_DAMPING: u32 = 2;

/// Edge payload word: rest length (m), relative to [`SCENE_ELEMENT_PAYLOAD`].
pub const ELEMENT_EDGE_REST: u32 = 0;
/// Edge payload word: penalty stiffness (N/m).
pub const ELEMENT_EDGE_STIFFNESS: u32 = 1;
/// Edge payload word: reserved per-element damping slot (`0` — body damping
/// lives in [`MULTI_PARTICLE_DAMPING_WORD`]).
pub const ELEMENT_EDGE_DAMPING: u32 = 2;

// Contact scene layout: the host reuses these constants for packing.
/// Words per packed contact pair.
///
/// Words 0..15 are the M0 layout; words 16..19 are the M4 weighted-side
/// reference (#350). Keeping the legacy fields first means every pre-M4 lane
/// reads the same offset.
pub const SCENE_PAIR_WORDS: u32 = 20;
/// Word of body A's index inside a packed pair.
pub const SCENE_PAIR_A: u32 = 0;
/// Word of body B's index inside a packed pair.
pub const SCENE_PAIR_B: u32 = 1;
/// First word of the pair normal.
pub const SCENE_PAIR_N: u32 = 2;
/// First word of the two friction coefficients.
pub const SCENE_PAIR_MU: u32 = 5;
/// Word of the signed contact gap.
pub const SCENE_PAIR_GAP: u32 = 7;
/// Word of the pair's first point index.
pub const SCENE_PAIR_POINT_START: u32 = 8;
/// Word of the pair's point count.
pub const SCENE_PAIR_POINT_COUNT: u32 = 9;
/// Word marking the one directed pair record that owns dual writes for its point range.
pub const SCENE_PAIR_DUAL_OWNER: u32 = 10;
/// First word of the friction frame's primary tangent `t1` (unit, `⊥ n`).
///
/// The host projects the same body-A-wins axis the CPU `friction_frame` uses,
/// so `[t1, t1 × n]` is exactly `tangent_basis(n)` for an isotropic pair.
///
/// Approximation: the frame is packed once per scene upload, so it stays
/// frozen across the device-resident iteration loop, while the CPU recomputes
/// it from live orientations before every body solve. That is a slow rotation
/// of the tangent plane over one step's iterations (second-order in the
/// friction residual), not a dropped constraint. The kernel trusts the lanes:
/// a non-unit or non-perpendicular `t1` yields a non-orthonormal basis.
pub const SCENE_PAIR_T1: u32 = 11;
/// Rolling-resistance coefficient of the pair (`max` over both bodies).
pub const SCENE_PAIR_MU_ROLL: u32 = 14;
/// Torsional-resistance coefficient of the pair (`max` over both bodies).
pub const SCENE_PAIR_MU_SPIN: u32 = 15;
/// First word of the side-A weighted participant range (#350 M4): a start
/// index into the scene's side list. Both counts zero means the legacy
/// two-endpoint form (`a`/`b` plus anchors) is authoritative.
pub const SCENE_PAIR_SIDE_A: u32 = 16;
/// Word of the side-A participant count.
pub const SCENE_PAIR_SIDE_A_COUNT: u32 = 17;
/// First word of the side-B weighted participant range.
pub const SCENE_PAIR_SIDE_B: u32 = 18;
/// Word of the side-B participant count.
pub const SCENE_PAIR_SIDE_B_COUNT: u32 = 19;
/// Words per weighted participant entry: `[vertex, weight]`.
pub const SCENE_SIDE_WORDS: u32 = 2;
/// Word of the participant's unified vertex index.
pub const SCENE_SIDE_VERTEX: u32 = 0;
/// Word of the participant's row weight (barycentric coordinate, edge
/// parameter or 1).
pub const SCENE_SIDE_WEIGHT: u32 = 1;
/// Words per packed contact point.
pub const SCENE_POINT_WORDS: u32 = 16;
/// First word of body A's material anchor.
pub const SCENE_POINT_RA: u32 = 0;
/// First word of body B's material anchor.
pub const SCENE_POINT_RB: u32 = 3;
/// First word of the normal/friction multipliers.
pub const SCENE_POINT_LAM: u32 = 6;
/// First word of the per-axis penalties.
pub const SCENE_POINT_PEN: u32 = 9;
/// Reserved word of the static-grip flag for device-side dual updates.
pub const SCENE_POINT_STUCK: u32 = 12;
/// First reserved word of rolling/torsion multipliers for device-side dual updates.
pub const SCENE_POINT_ROLL_LAM: u32 = 13;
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

// qual:allow(test_quality, untested) reason: "generic Storage reads are exercised end-to-end by GPU parity tests on real device scenes"
#[inline(always)]
fn load_vec3<const G: u32, const B: u32, A: StorageAccess>(
    storage: &Storage<f32, G, B, A>,
    base: u32,
) -> [f32; 3] {
    [
        storage.load(base),
        storage.load(base + 1),
        storage.load(base + 2),
    ]
}

// qual:allow(test_quality, untested) reason: "generic Storage reads are exercised end-to-end by GPU parity tests on real device scenes"
#[inline(always)]
fn load_quat<const G: u32, const B: u32, A: StorageAccess>(
    storage: &Storage<f32, G, B, A>,
    base: u32,
) -> [f32; ROT_LANES as usize] {
    [
        storage.load(base),
        storage.load(base + 1),
        storage.load(base + 2),
        storage.load(base + QUAT_W),
    ]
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

/// Squared length of a two-lane vector using the SDK's operand order.
#[inline(always)]
fn length2_squared(x: f32, y: f32) -> f32 {
    dot2(x, y, x, y)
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
    let total = sqrt(length2_squared(out[0], out[1]) + length2_squared(out[2], out[3]));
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
pub fn quat_apply(q: [f32; ROT_LANES as usize], v: [f32; 3]) -> [f32; 3] {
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
/// `asin(s) = atan2(s, |w|)` for a quaternion (`s² + w² = 1`): the SDK exposes
/// `atan2`, and the identity avoids the `pi/2 - acos(s)` cancellation that
/// loses most of the mantissa for small rotation angles.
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
        return [0.0; LINEAR_DOFS as usize];
    }
    let w = abs(r[3]);
    let angle = 2.0 * atan2(s, w);
    [xyz[0] * angle / s, xyz[1] * angle / s, xyz[2] * angle / s]
}

/// Cross product of two 3-vectors.
// qual:allow(dry, duplicate) reason: "three-line cross product is the direct form; the CPU mirror is intentionally identical"
#[inline(always)]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Normalize `v`, returning `fallback` when its length is numerically zero.
#[inline(always)]
fn normalize_or(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let len = length3(v[0], v[1], v[2]);
    if len > VEC_EPS {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        fallback
    }
}

/// Wrap an angle to `[-PI, PI]` (CPU `wrap_pi`).
///
/// `rem_euclid` without an `f32` remainder (the translator has no `frem`):
/// `x - TAU·floor((x + PI)/TAU)` is the same reduction for a positive modulus.
#[inline(always)]
fn wrap_pi(x: f32) -> f32 {
    x - TAU * floor((x + PI) / TAU)
}

/// Twist component of a relative rotation about a local axis (CPU
/// `quat_twist`): `2·atan2(q.xyz·axis, q.w)`, wrapped to `[-PI, PI]`.
#[inline(always)]
fn quat_twist(q: [f32; ROT_LANES as usize], axis: [f32; 3]) -> f32 {
    let t = 2.0 * atan2(dot3(q[0], q[1], q[2], axis[0], axis[1], axis[2]), q[3]);
    wrap_pi(t)
}

/// Twist of B relative to A about A's hinge axis (CPU `hinge_twist`).
#[inline(always)]
fn hinge_twist(
    qa: [f32; ROT_LANES as usize],
    qb: [f32; ROT_LANES as usize],
    axis: [f32; 3],
) -> f32 {
    let conj = [-qa[0], -qa[1], -qa[2], qa[3]];
    quat_twist(quat_mul(conj, qb), axis)
}

/// Which travel bound a joint violates: `0` = free, `1` = lower, `2` = upper
/// (CPU `limit_state`).
#[inline(always)]
fn limit_state(value: f32, lo: f32, hi: f32, slop: f32) -> u32 {
    if value <= lo + slop {
        1
    } else if value >= hi - slop {
        2
    } else {
        0
    }
}

/// A projected inequality stays active while its multiplier unwinds, even
/// after the pose re-enters the window (CPU `warm_limit_state`).
#[inline(always)]
fn warm_limit_state(value: f32, lo: f32, hi: f32, slop: f32, force: f32) -> u32 {
    let state = limit_state(value, lo, hi, slop);
    if state != 0 {
        return state;
    }
    if force < 0.0 {
        1
    } else if force > 0.0 {
        2
    } else {
        0
    }
}

/// Relax only pre-existing penetration, not free travel inside a limit
/// (CPU `regularized_limit`).
#[inline(always)]
fn regularized_limit(value: f32, initial: f32, bound: f32, lower: bool) -> f32 {
    let old = initial - bound;
    let violation = if lower { old.min(0.0) } else { old.max(0.0) };
    value - bound - ALPHA * violation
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

/// Apply `I_world⁻¹` to a world vector: `R·(I⁻¹ ⊙ (Rᵀ·v))`.
///
/// A non-positive diagonal entry contributes `0` on that body axis, matching
/// a static or degenerate inertia lane.
#[inline(always)]
fn world_inertia_inverse_apply(
    inertia: [f32; 3],
    rot: [f32; ROT_LANES as usize],
    v: [f32; 3],
) -> [f32; 3] {
    let conj = [-rot[0], -rot[1], -rot[2], rot[3]];
    let local = quat_apply(conj, v);
    let mut scaled = [0.0f32; LINEAR_DOFS as usize];
    if inertia[0] > 0.0 {
        scaled[0] = local[0] / inertia[0];
    }
    if inertia[1] > 0.0 {
        scaled[1] = local[1] / inertia[1];
    }
    if inertia[2] > 0.0 {
        scaled[2] = local[2] / inertia[2];
    }
    quat_apply(rot, scaled)
}

/// Inverse effective mass of a rigid body along `n` at world lever `r`:
/// `inv_m + n · ((I⁻¹ (r × n)) × r)`.
///
/// Shared by the device weighted separated damper and the CPU colour-ordered
/// reference so both match `SoftContact::damper_penalty`. Static and kinematic
/// bodies (`inv_mass <= 0`) are infinitely heavy and contribute `0`.
#[inline(always)]
pub fn rigid_inverse_mass(
    inv_mass: f32,
    inertia: [f32; 3],
    rot: [f32; ROT_LANES as usize],
    n: [f32; 3],
    r: [f32; 3],
) -> f32 {
    if inv_mass <= 0.0 {
        return 0.0;
    }
    let torque = cross3(r, n);
    let angular = world_inertia_inverse_apply(inertia, rot, torque);
    let spin = cross3(angular, r);
    inv_mass + dot3(n[0], n[1], n[2], spin[0], spin[1], spin[2])
}

/// Stamp the angular inertial block `R·diag(I)·Rᵀ/dt²` into `h`.
///
/// The full world tensor, not the body-frame diagonal: a rotated
/// non-isotropic body couples the angular axes, and the residual already
/// uses the world tensor. Mirrors the CPU `world_inertia`: column `k` of `R`
/// is `q` applied to the k-th basis axis, and entry `(a, b)` is
/// `Σ_k R[a][k]·I_k·R[b][k]` in the same association order.
#[inline(always)]
fn stamp_world_inertia(
    h: &mut [f32; MATRIX_ELEMS],
    inertia: [f32; 3],
    rot: [f32; ROT_LANES as usize],
    dt: f32,
) {
    let cols = [
        quat_apply(rot, [1.0, 0.0, 0.0]),
        quat_apply(rot, [0.0, 1.0, 0.0]),
        quat_apply(rot, [0.0, 0.0, 1.0]),
    ];
    let mut a = 0u32;
    while a < LINEAR_DOFS {
        let ca = [
            cols[0][a as usize],
            cols[1][a as usize],
            cols[2][a as usize],
        ];
        let mut b = 0u32;
        while b < LINEAR_DOFS {
            let cb = [
                cols[0][b as usize],
                cols[1][b as usize],
                cols[2][b as usize],
            ];
            put(
                h,
                ANGULAR_START + a,
                ANGULAR_START + b,
                hessian_ang(
                    ca[0] * inertia[0] * cb[0]
                        + ca[1] * inertia[1] * cb[1]
                        + ca[2] * inertia[2] * cb[2],
                    dt,
                ),
            );
            b += 1;
        }
        a += 1;
    }
}

/// World-space contact lever for one body side.
///
/// Material anchor rotated by the live orientation, except a sphere, whose
/// normal force acts at the geometric pole. With the canonical normal pointing
/// B → A, that is `-n·radius` on side A and `+n·radius` on side B. Mirrors the
/// CPU `contact_levers`.
#[inline(always)]
fn contact_lever(
    is_a: bool,
    is_sphere: bool,
    radius: f32,
    n: [f32; 3],
    r_local: [f32; 3],
    q: [f32; ROT_LANES as usize],
) -> [f32; 3] {
    if is_sphere {
        let sign = if is_a { -1.0 } else { 1.0 };
        return [
            n[0] * radius * sign,
            n[1] * radius * sign,
            n[2] * radius * sign,
        ];
    }
    quat_apply(q, r_local)
}

/// Coincident friction levers: the contact pair with its normal-direction
/// separation removed.
///
/// Normal rows keep the material anchors (per-point depth is the normal
/// signal), but friction rows must not see the depth offset as a torque arm —
/// `stamp` builds `t = r × nn`, so a `d·n` offset becomes a phantom torque
/// that grows with penetration. Mirrors the CPU `friction_levers`.
#[inline(always)]
fn friction_levers(
    ra: [f32; 3],
    rb: [f32; 3],
    pos_a: [f32; 3],
    pos_b: [f32; 3],
    n: [f32; 3],
) -> [[f32; 3]; 2] {
    let sep = dot3(
        pos_a[0] + ra[0] - (pos_b[0] + rb[0]),
        pos_a[1] + ra[1] - (pos_b[1] + rb[1]),
        pos_a[2] + ra[2] - (pos_b[2] + rb[2]),
        n[0],
        n[1],
        n[2],
    );
    let shift = sep * HALF;
    [
        [
            ra[0] - n[0] * shift,
            ra[1] - n[1] * shift,
            ra[2] - n[2] * shift,
        ],
        [
            rb[0] + n[0] * shift,
            rb[1] + n[1] * shift,
            rb[2] + n[2] * shift,
        ],
    ]
}

/// Add one entry to the lower triangle of the dense `6×6` Hessian.
///
/// The LDL solve only ever reads `h[row][col]` with `col <= row`, so the
/// mirrored upper entries are dead. Callers pass literal indices: the
/// unrolled rows are what lets the backend scalarize the array into
/// registers instead of thread-local memory.
#[inline(always)]
fn h_add(h: &mut [f32; MATRIX_ELEMS], row: u32, col: u32, value: f32) {
    h[(row * DOF as u32 + col) as usize] += value;
}

/// Add one row's force term to the residual: `f·linear` then `f·angular`.
#[inline(always)]
fn add_force(b: &mut [f32; DOF], force: f32, linear: [f32; 3], angular: [f32; 3]) {
    b[0] += force * linear[0];
    b[1] += force * linear[1];
    b[2] += force * linear[2];
    add_angular_force(b, force, angular);
}

/// Add a pure couple's force term to the angular half of the residual.
#[inline(always)]
fn add_angular_force(b: &mut [f32; DOF], force: f32, axis: [f32; 3]) {
    b[ANGULAR_START as usize] += force * axis[0];
    b[ANGULAR_START as usize + 1] += force * axis[1];
    b[ANGULAR_START as usize + 2] += force * axis[2];
}

/// Copy the lower triangle of the `6×6` system, entry by entry with literal
/// indices.
///
/// Used to move a hot path's accumulator in and out of the dense array while
/// keeping every access constant-indexed (see the contact scratch in
/// `cs_main_multi`). The upper triangle is never read by the LDL solve and is
/// not copied.
#[inline(always)]
fn copy_lower(dst: &mut [f32; MATRIX_ELEMS], src: &[f32; MATRIX_ELEMS]) {
    put(dst, 0, 0, at(src, 0, 0));
    put(dst, 1, 0, at(src, 1, 0));
    put(dst, 1, 1, at(src, 1, 1));
    put(dst, 2, 0, at(src, 2, 0));
    put(dst, 2, 1, at(src, 2, 1));
    put(dst, 2, 2, at(src, 2, 2));
    put(dst, ANGULAR_START, 0, at(src, ANGULAR_START, 0));
    put(dst, ANGULAR_START, 1, at(src, ANGULAR_START, 1));
    put(dst, ANGULAR_START, 2, at(src, ANGULAR_START, 2));
    put(
        dst,
        ANGULAR_START,
        ANGULAR_START,
        at(src, ANGULAR_START, ANGULAR_START),
    );
    put(dst, ANGULAR_START + 1, 0, at(src, ANGULAR_START + 1, 0));
    put(dst, ANGULAR_START + 1, 1, at(src, ANGULAR_START + 1, 1));
    put(dst, ANGULAR_START + 1, 2, at(src, ANGULAR_START + 1, 2));
    put(
        dst,
        ANGULAR_START + 1,
        ANGULAR_START,
        at(src, ANGULAR_START + 1, ANGULAR_START),
    );
    put(
        dst,
        ANGULAR_START + 1,
        ANGULAR_START + 1,
        at(src, ANGULAR_START + 1, ANGULAR_START + 1),
    );
    put(dst, ANGULAR_START + 2, 0, at(src, ANGULAR_START + 2, 0));
    put(dst, ANGULAR_START + 2, 1, at(src, ANGULAR_START + 2, 1));
    put(dst, ANGULAR_START + 2, 2, at(src, ANGULAR_START + 2, 2));
    put(
        dst,
        ANGULAR_START + 2,
        ANGULAR_START,
        at(src, ANGULAR_START + 2, ANGULAR_START),
    );
    put(
        dst,
        ANGULAR_START + 2,
        ANGULAR_START + 1,
        at(src, ANGULAR_START + 2, ANGULAR_START + 1),
    );
    put(
        dst,
        ANGULAR_START + 2,
        ANGULAR_START + 2,
        at(src, ANGULAR_START + 2, ANGULAR_START + 2),
    );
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
    // h is symmetric and the LDL solve reads only its lower triangle, so
    // only h[x][y] (x >= y), h[3+x][3+y] (x >= y) and h[3+x][y] are stored.
    // Rows are unrolled: every index below is a constant.
    let (n0, n1, n2) = (na[0], na[1], na[2]);
    let (t0, t1, t2) = (ta[0], ta[1], ta[2]);
    stamp_angular_outer(h, ta, pen);
    h_add(h, 0, 0, pen * n0 * n0);
    h_add(h, ANGULAR_START, 0, pen * t0 * n0);
    h_add(h, ANGULAR_START, 1, pen * t0 * n1);
    h_add(h, ANGULAR_START, 2, pen * t0 * n2);
    h_add(h, 1, 0, pen * n1 * n0);
    h_add(h, 1, 1, pen * n1 * n1);
    h_add(h, ANGULAR_START + 1, 0, pen * t1 * n0);
    h_add(h, ANGULAR_START + 1, 1, pen * t1 * n1);
    h_add(h, ANGULAR_START + 1, 2, pen * t1 * n2);
    h_add(h, 2, 0, pen * n2 * n0);
    h_add(h, 2, 1, pen * n2 * n1);
    h_add(h, 2, 2, pen * n2 * n2);
    h_add(h, ANGULAR_START + 2, 0, pen * t2 * n0);
    h_add(h, ANGULAR_START + 2, 1, pen * t2 * n1);
    h_add(h, ANGULAR_START + 2, 2, pen * t2 * n2);
    add_force(b, force, na, ta);
}

/// Add `pen · outer(v, v)` to the lower triangle of the angular block.
#[inline(always)]
fn stamp_angular_outer(h: &mut [f32; MATRIX_ELEMS], v: [f32; 3], pen: f32) {
    h_add(h, ANGULAR_START, ANGULAR_START, pen * v[0] * v[0]);
    h_add(h, ANGULAR_START + 1, ANGULAR_START, pen * v[1] * v[0]);
    h_add(h, ANGULAR_START + 1, ANGULAR_START + 1, pen * v[1] * v[1]);
    h_add(h, ANGULAR_START + 2, ANGULAR_START, pen * v[2] * v[0]);
    h_add(h, ANGULAR_START + 2, ANGULAR_START + 1, pen * v[2] * v[1]);
    h_add(h, ANGULAR_START + 2, ANGULAR_START + 2, pen * v[2] * v[2]);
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
    stamp_angular_outer(h, axis, pen);
    add_angular_force(b, force, axis);
}

/// One rolling/torsion couple row: axis, coefficient, relative spin, warm
/// dual, the fresh normal force that caps it and the endpoint sign.
#[derive(Clone, Copy)]
struct RollCouple {
    axis: [f32; 3],
    coefficient: f32,
    wrel: [f32; 3],
    roll_lam: f32,
    normal_force: f32,
    sign: f32,
}

/// One rolling/torsion row: a pure couple opposing relative spin, capped by
/// `mu × |normal force|`. Mirrors the CPU contact rolling block, including the
/// fixed [`ROLL_PEN`] stiffness and the `sign` that flips the couple between
/// endpoints (the Hessian `outer(g, g)` is sign-invariant).
// qual:allow(test_quality, untested) reason: "stamped rows are covered end-to-end by the device contact parity tests against the CPU sweep"
#[inline(always)]
fn stamp_rolling_row(h: &mut [f32; MATRIX_ELEMS], b: &mut [f32; DOF], row: RollCouple) {
    if row.coefficient <= 0.0 {
        return;
    }
    let c = dot3(
        row.wrel[0],
        row.wrel[1],
        row.wrel[2],
        row.axis[0],
        row.axis[1],
        row.axis[2],
    );
    let cap = row.coefficient * abs(row.normal_force);
    let fr = (ROLL_PEN * c + row.roll_lam).max(-cap).min(cap);
    let g = [
        row.axis[0] * row.sign,
        row.axis[1] * row.sign,
        row.axis[2] * row.sign,
    ];
    stamp_angular(h, b, g, ROLL_PEN, fr);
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

/// LDLᵀ factorization of the top-left `3×3`: multiplier `L` and diagonal `D`,
/// plus the breakdown signal (`1.0` when every pivot is positive).
#[inline(always)]
fn factor_3x3(h: &[f32; MATRIX_ELEMS]) -> ([f32; LINEAR_ENTRIES], [f32; LINEAR], f32) {
    let mut l = [0.0f32; LINEAR_ENTRIES];
    let mut d = [0.0f32; LINEAR];
    let mut ok = 1.0;
    let mut i = 0u32;
    while i < LINEAR_DOFS {
        let mut j = 0u32;
        while j <= i {
            let mut s = at(h, i, j);
            let mut k = 0u32;
            while k < j {
                s -= l[i as usize * LINEAR + k as usize]
                    * d[k as usize]
                    * l[j as usize * LINEAR + k as usize];
                k += 1;
            }
            if i == j {
                d[i as usize] = s;
                l[i as usize * LINEAR + i as usize] = 1.0;
                if s <= DEGENERATE_DT2 {
                    ok = 0.0;
                }
            } else {
                l[i as usize * LINEAR + j as usize] = s / d[j as usize];
            }
            j += 1;
        }
        i += 1;
    }
    (l, d, ok)
}

/// Solve `L D Lᵀ x = b` from a [`factor_3x3`] factorization: forward
/// substitution `L y = b`, then `D z = y`, then back substitution
/// `Lᵀ x = z`.
#[inline(always)]
fn substitute_3x3(
    l: &[f32; LINEAR_ENTRIES],
    d: &[f32; LINEAR],
    b: &[f32; LINEAR],
    out: &mut [f32; LINEAR],
) {
    let mut y = [0.0f32; LINEAR];
    let mut z = [0.0f32; LINEAR];
    let mut i = 0u32;
    while i < LINEAR_DOFS {
        let mut s = b[i as usize];
        let mut k = 0u32;
        while k < i {
            s -= l[i as usize * LINEAR + k as usize] * y[k as usize];
            k += 1;
        }
        y[i as usize] = s;
        z[i as usize] = s / d[i as usize];
        i += 1;
    }
    let mut r = 0u32;
    while r < LINEAR_DOFS {
        let i = LINEAR_DOFS - 1 - r;
        let mut s = z[i as usize];
        let mut k = i + 1;
        while k < LINEAR_DOFS {
            s -= l[k as usize * LINEAR + i as usize] * out[k as usize];
            k += 1;
        }
        out[i as usize] = s;
        r += 1;
    }
}

/// Dense LDLᵀ solve of the assembled particle block: the top-left `3×3` of
/// the unified `6×6`.
///
/// A particle has no angular DOF and every row that touches it is linear-only
/// (contact normal/friction, attachment, element gradient), so its exact block
/// is `h[0..3][0..3]` of the same assembled system the rigid path solves. The
/// caller reuses the whole row assembly and differs only here. Same pivot
/// threshold and breakdown signal as the dense 6×6 solve: a non-positive
/// pivot reports `0.0` and the partial factorization is discarded.
#[inline(always)]
pub fn solve_3x3(h: &[f32; MATRIX_ELEMS], b: &[f32; LINEAR], out: &mut [f32; LINEAR]) -> f32 {
    let (l, d, ok) = factor_3x3(h);
    substitute_3x3(&l, &d, b, out);
    ok
}

/// One vertex of a distance (edge) element resolved for stamping.
#[derive(Clone, Copy)]
pub struct EdgeVertex {
    /// Position of the first endpoint.
    pub x0: [f32; LINEAR],
    /// Position of the second endpoint.
    pub x1: [f32; LINEAR],
    /// Rest length (m).
    pub rest_length: f32,
    /// Penalty stiffness (N/m).
    pub pen: f32,
    /// Row multiplier (N); M1 edge staging passes zero.
    pub lambda: f32,
    /// Which endpoint this block belongs to (`0` or `1`).
    pub local: u32,
}

/// Gradient and Hessian block of one vertex of a distance (edge) element.
///
/// The element is the single row `C = |x1 - x0| - rest` with row force
/// `pen·C + λ` acting along the unit direction `n = (x1 - x0)/|x1 - x0|`
/// (pulling the endpoints together when stretched). [`EdgeVertex::local`]
/// `0` is the first endpoint (`-force·n`), `1` the second (`+force·n`).
///
/// The Hessian is the Gauss-Newton block `pen·n nᵀ`: exact for the linearised
/// row, PSD by construction, so a vertex block solve never sees an indefinite
/// element (the geometric term is dropped, like the bending hinge's GN block).
/// A zero-length edge contributes no direction and therefore no rows.
///
/// Shared by the CPU deform sweep (`Edge::vertex_terms` in `ornis-physics`)
/// and the device kernel so the two implementations cannot drift.
#[inline(always)]
pub fn edge_vertex_terms(
    edge: EdgeVertex,
    grad: &mut [f32; LINEAR],
    hess: &mut [[f32; LINEAR]; LINEAR],
) {
    let d = [
        edge.x1[0] - edge.x0[0],
        edge.x1[1] - edge.x0[1],
        edge.x1[2] - edge.x0[2],
    ];
    let len = length3(d[0], d[1], d[2]);
    let mut n = [0.0f32; LINEAR];
    if len > VEC_EPS {
        n = [d[0] / len, d[1] / len, d[2] / len];
    }
    let force = edge.pen * (len - edge.rest_length) + edge.lambda;
    let sign = if edge.local == 0 { -1.0 } else { 1.0 };
    let mut i = 0u32;
    while i < LINEAR_DOFS {
        grad[i as usize] = sign * force * n[i as usize];
        let mut j = 0u32;
        while j < LINEAR_DOFS {
            hess[i as usize][j as usize] = edge.pen * n[i as usize] * n[j as usize];
            j += 1;
        }
        i += 1;
    }
}

/// One particle lane of `cs_main_multi`: solve the top-left `3×3` and integrate
/// position only.
///
/// The orientation quaternion of a particle is identity and is never touched,
/// so the angular delta stays zero. Writes the delta, the ok flag and the pose
/// in place, exactly the contract of the rigid tail.
#[inline(always)]
// qual:allow(srp, max_parameters=6) reason: "one lane of the unified kernel: the assembled system and residual, the three storage handles it writes, and the lane index"
// qual:allow(test_quality, untested) reason: "shader lane; the device parity tests run it through cs_main_multi, rustqual cannot call it on the host"
fn solve_particle_lane(
    h: &[f32; MATRIX_ELEMS],
    b: &[f32; DOF],
    poses: &Storage<f32, 0, 6, ReadWrite>,
    delta: &Storage<f32, 0, 2, ReadWrite>,
    ok_flags: &Storage<f32, 0, 3, ReadWrite>,
    index: u32,
) {
    let mut x = [0.0f32; LINEAR];
    let neg = [-b[0], -b[1], -b[2]];
    let ok = solve_3x3(h, &neg, &mut x);
    let state = index * STATE_WORDS;
    if ok > FLAG_BIAS {
        delta.store(state, x[0]);
        delta.store(state + 1, x[1]);
        delta.store(state + 2, x[2]);
        delta.store(state + ANGULAR_WORD, 0.0);
        delta.store(state + ANGULAR_WORD + 1, 0.0);
        delta.store(state + ANGULAR_WORD + 2, 0.0);
        ok_flags.store(index, 1.0);
        let p = index * POSE_STRIDE;
        poses.store(p, poses.load(p) + x[0]);
        poses.store(p + 1, poses.load(p + 1) + x[1]);
        poses.store(p + 2, poses.load(p + 2) + x[2]);
    } else {
        delta.store(state, 0.0);
        delta.store(state + 1, 0.0);
        delta.store(state + 2, 0.0);
        delta.store(state + ANGULAR_WORD, 0.0);
        delta.store(state + ANGULAR_WORD + 1, 0.0);
        delta.store(state + ANGULAR_WORD + 2, 0.0);
        ok_flags.store(index, 0.0);
    }
}

/// Friction basis `[t1, t2]` from the packed primary tangent: `t2 = t1 × n`.
///
/// The host packs `t1` with the CPU `friction_frame` rule, so an isotropic
/// pair reproduces `tangent_basis(n)` exactly.
// qual:allow(test_quality, untested) reason: "the basis feeds both device contact kernels, whose parity tests cover it end-to-end"
#[inline(always)]
fn friction_basis(n: [f32; 3], t1: [f32; 3]) -> [[f32; 3]; 2] {
    [
        t1,
        [
            t1[1] * n[2] - t1[2] * n[1],
            t1[2] * n[0] - t1[0] * n[2],
            t1[0] * n[1] - t1[1] * n[0],
        ],
    ]
}

/// Tangent frame for a joint axis: the pair `(t1, t2)` spanning the plane
/// perpendicular to it. Mirrors the CPU `tangent_basis`.
#[inline(always)]
fn tangent_basis(n: [f32; 3]) -> [[f32; 3]; 2] {
    // Pick the axis least aligned with `n`, then orthonormalize.
    let axis = if abs(n[0]) < TANGENT_REF_DOT {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let cross = cross3(n, axis);
    let len = length3(cross[0], cross[1], cross[2]);
    let mut t1 = [0.0, 0.0, 1.0];
    if len > VEC_EPS {
        t1 = [cross[0] / len, cross[1] / len, cross[2] / len];
    }
    [t1, cross3(t1, n)]
}

/// Clamped contact force triple: push-only normal plus the elliptical Coulomb
/// cone on the tangents.
///
/// Same formulation as the CPU `contact_force`: a zero-`mu` axis is a
/// degenerate ellipse (that axis locks to zero, the live one clamps to its own
/// bound), and outside the ellipse the pair scales uniformly.
#[doc(hidden)]
// qual:api — public CPU counterpart used by cross-crate parity tests.
#[inline(always)]
pub fn contact_force(
    cn: f32,
    pens: [f32; 3],
    lam: [f32; 3],
    ct: [f32; 2],
    mu: [f32; 2],
) -> [f32; 3] {
    let mut fn_c = pens[0] * cn + lam[0];
    if fn_c > 0.0 {
        fn_c = 0.0;
    }
    let ft_raw = [pens[1] * ct[0] + lam[1], pens[2] * ct[1] + lam[2]];
    let b1 = abs(fn_c) * mu[0];
    let b2 = abs(fn_c) * mu[1];
    if b1 <= 0.0 || b2 <= 0.0 {
        let mut t1 = 0.0;
        if b1 > 0.0 {
            t1 = ft_raw[0].max(-b1).min(b1);
        }
        let mut t2 = 0.0;
        if b2 > 0.0 {
            t2 = ft_raw[1].max(-b2).min(b2);
        }
        return [fn_c, t1, t2];
    }
    let u = ft_raw[0] / b1;
    let v = ft_raw[1] / b2;
    let s = u * u + v * v;
    let mut k = 1.0;
    if s > 1.0 {
        k = 1.0 / sqrt(s);
    }
    [fn_c, ft_raw[0] * k, ft_raw[1] * k]
}

/// Whether a row carries a live violation or a live warm force.
#[inline(always)]
fn row_live(c: f32, f: f32) -> bool {
    abs(c) >= C_EPS || f != 0.0
}

#[derive(Clone, Copy)]
struct SeparatedContact {
    gap: f32,
    n: [f32; 3],
    vel_a: [f32; 3],
    vel_b: [f32; 3],
    dt: f32,
    point_count: u32,
    inv_mass_sum: f32,
}

#[inline(always)]
fn separated_damper(contact: SeparatedContact, cn: f32) -> (bool, f32, f32) {
    let dv = [
        contact.vel_b[0] - contact.vel_a[0],
        contact.vel_b[1] - contact.vel_a[1],
        contact.vel_b[2] - contact.vel_a[2],
    ];
    let approach = {
        let d = dot3(
            dv[0],
            dv[1],
            dv[2],
            contact.n[0],
            contact.n[1],
            contact.n[2],
        );
        if d > 0.0 { d } else { 0.0 }
    };
    if contact.gap - approach * contact.dt > 0.0 || abs(cn) < C_EPS {
        return (false, 0.0, 0.0);
    }
    if contact.inv_mass_sum <= VEC_EPS {
        return (false, 0.0, 0.0);
    }
    let m_red = 1.0 / contact.inv_mass_sum;
    let mut npts = contact.point_count as f32;
    if npts < 1.0 {
        npts = 1.0;
    }
    let mut pen = 2.0 * m_red / (contact.dt * contact.dt) / npts;
    if pen > PENALTY_MAX {
        pen = PENALTY_MAX;
    }
    let mut force = pen * cn;
    if force > 0.0 {
        force = 0.0;
    }
    (true, pen, force)
}

/// Axis displacement of one particle side of a weighted contact:
/// `Σ w · u·(pos - pos0)` over its participant vertices (#350 M4).
///
/// Mirrors the CPU `SoftContact::residuals` particle side sum (zero lever,
/// zero spin). A rigid endpoint on side B is not listed in the side array; it
/// has `b_count == 0` and enters through `weighted_side_b_delta` (#629).
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "three shader resources plus the side range and axis"
// qual:allow(test_quality, untested) reason: "shader helper; the device vertex-triangle and mixed pole parity tests run it through cs_main_multi"
fn side_axis_delta<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    start: u32,
    count: u32,
    u: [f32; LINEAR],
) -> f32 {
    let mut delta = 0.0;
    let mut entry = 0u32;
    while entry < count {
        let base = sides_off + (start + entry) * SCENE_SIDE_WORDS;
        let vertex = scene.load(base + SCENE_SIDE_VERTEX) as u32;
        let weight = scene.load(base + SCENE_SIDE_WEIGHT);
        let pos = load_vec3(poses, vertex * POSE_STRIDE);
        let pos0 = load_vec3(systems, vertex * MULTI_SYSTEM_WORDS + SYS_POS0_WORD);
        delta += weight
            * dot3(
                u[0],
                u[1],
                u[2],
                pos[0] - pos0[0],
                pos[1] - pos0[1],
                pos[2] - pos0[2],
            );
        entry += 1;
    }
    delta
}

/// Weight of `vertex` on one weighted side, or `0` when it does not participate.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the device vertex-triangle and mixed pole parity tests run it through cs_main_multi"
fn side_weight<S: StorageAccess>(
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    start: u32,
    count: u32,
    vertex: u32,
) -> f32 {
    let mut weight = 0.0;
    let mut entry = 0u32;
    while entry < count {
        let base = sides_off + (start + entry) * SCENE_SIDE_WORDS;
        if scene.load(base + SCENE_SIDE_VERTEX) as u32 == vertex {
            weight = scene.load(base + SCENE_SIDE_WEIGHT);
        }
        entry += 1;
    }
    weight
}

/// Weighted inverse mass of one side: `Σ w² · inv_mass`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the device vertex-triangle and mixed pole parity tests run it through cs_main_multi"
fn side_inv_mass<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    start: u32,
    count: u32,
) -> f32 {
    let mut inv = 0.0;
    let mut entry = 0u32;
    while entry < count {
        let base = sides_off + (start + entry) * SCENE_SIDE_WORDS;
        let vertex = scene.load(base + SCENE_SIDE_VERTEX) as u32;
        let weight = scene.load(base + SCENE_SIDE_WEIGHT);
        inv += weight * weight * systems.load(vertex * MULTI_SYSTEM_WORDS + INV_MASS_WORD);
        entry += 1;
    }
    inv
}

/// Weighted velocity of one side: `Σ w · velocity`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the device vertex-triangle and mixed pole parity tests run it through cs_main_multi"
fn side_velocity<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    start: u32,
    count: u32,
) -> [f32; LINEAR] {
    let mut velocity = [0.0f32; LINEAR];
    let mut entry = 0u32;
    while entry < count {
        let base = sides_off + (start + entry) * SCENE_SIDE_WORDS;
        let vertex = scene.load(base + SCENE_SIDE_VERTEX) as u32;
        let weight = scene.load(base + SCENE_SIDE_WEIGHT);
        let word = vertex * MULTI_SYSTEM_WORDS + STATE_WORD;
        velocity[0] += weight * systems.load(word);
        velocity[1] += weight * systems.load(word + 1);
        velocity[2] += weight * systems.load(word + 2);
        entry += 1;
    }
    velocity
}

/// Stamp one weighted participant's row into its 3×3 block: the PSD term
/// `pen (w·sign)² u uᵀ` plus the gradient `f w·sign u`.
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "the row axis, its force/penalty and the participant weight/sign"
// qual:allow(test_quality, untested) reason: "shader helper; the device vertex-triangle and mixed pole parity tests run it through cs_main_multi"
fn stamp_weighted_row(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    u: [f32; LINEAR],
    pen: f32,
    force: f32,
    weight: f32,
    sign: f32,
) {
    let scale = weight * sign;
    let na = [u[0] * scale, u[1] * scale, u[2] * scale];
    h_add(h, 0, 0, pen * na[0] * na[0]);
    h_add(h, 1, 0, pen * na[1] * na[0]);
    h_add(h, 1, 1, pen * na[1] * na[1]);
    h_add(h, 2, 0, pen * na[2] * na[0]);
    h_add(h, 2, 1, pen * na[2] * na[1]);
    h_add(h, 2, 2, pen * na[2] * na[2]);
    add_force(b, force, na, [0.0; LINEAR]);
}

/// One weighted contact pair as the kernel reads it: participant ranges, the
/// single point it owns and the frozen normal frame (#350 M4, #629).
#[derive(Clone, Copy)]
struct WeightedPair {
    a_start: u32,
    a_count: u32,
    b_start: u32,
    b_count: u32,
    /// Vertex index of rigid body B when side B is a rigid endpoint
    /// (`b_count == 0` on a weighted pair, #629).
    b_body: u32,
    point_start: u32,
    point_count: u32,
    n: [f32; LINEAR],
    t1: [f32; LINEAR],
    mu: [f32; 2],
    /// Exact step-start residual `c0` (positive when separated).
    gap: f32,
}

/// Axis displacement of a rigid body's material anchor along `u`:
/// `u · ((pos + q·anchor) − (pos0 + q0·anchor))` (#629).
///
/// Same exact-anchor displacement as the CPU `SoftContact::residuals` rigid
/// branch (`db = now − start`), not the rigid pair's first-order spin Taylor.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the device weighted-rigid parity tests run it through cs_main_multi and cs_main_scene_dual"
fn rigid_anchor_axis_delta<A: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    body: u32,
    rb_local: [f32; 3],
    u: [f32; 3],
) -> f32 {
    let system = body * MULTI_SYSTEM_WORDS;
    let pose = body * POSE_STRIDE;
    let pos = load_vec3(poses, pose);
    let q = load_quat(poses, pose + POSE_ROT_OFFSET);
    let pos0 = load_vec3(systems, system + SYS_POS0_WORD);
    let q0 = load_quat(systems, system + SYS_ROT0_WORD);
    let ra_now = quat_apply(q, rb_local);
    let ra0 = quat_apply(q0, rb_local);
    let now = [pos[0] + ra_now[0], pos[1] + ra_now[1], pos[2] + ra_now[2]];
    let start = [pos0[0] + ra0[0], pos0[1] + ra0[1], pos0[2] + ra0[2]];
    dot3(
        u[0],
        u[1],
        u[2],
        now[0] - start[0],
        now[1] - start[1],
        now[2] - start[2],
    )
}

/// Axis displacement of side B of a weighted pair: the particle side sum or,
/// when `b_count == 0`, the rigid endpoint's material-anchor delta (#629).
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "three shader resources, side range, pair context, rigid anchor and axis"
// qual:allow(test_quality, untested) reason: "shader helper; the device weighted-rigid parity tests run it through cs_main_multi and cs_main_scene_dual"
fn weighted_side_b_delta<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    pair: WeightedPair,
    rb_local: [f32; 3],
    u: [f32; 3],
) -> f32 {
    if pair.b_count == 0 {
        rigid_anchor_axis_delta(systems, poses, pair.b_body, rb_local, u)
    } else {
        side_axis_delta(
            systems,
            poses,
            scene,
            sides_off,
            pair.b_start,
            pair.b_count,
            u,
        )
    }
}

/// Axis residual `(A − B)` along `u` of a weighted pair (#629).
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "three shader resources, side range, pair context, rigid anchor and axis"
// qual:allow(test_quality, untested) reason: "shader helper; the device weighted-rigid parity tests run it through cs_main_multi and cs_main_scene_dual"
fn weighted_axis_sum<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    sides_off: u32,
    pair: WeightedPair,
    rb_local: [f32; 3],
    u: [f32; 3],
) -> f32 {
    side_axis_delta(
        systems,
        poses,
        scene,
        sides_off,
        pair.a_start,
        pair.a_count,
        u,
    ) - weighted_side_b_delta(systems, poses, scene, sides_off, pair, rb_local, u)
}

/// Velocity of a rigid material anchor point `v + ω × r` (#629).
#[inline(always)]
fn rigid_point_velocity<A: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    body: u32,
    rb_local: [f32; 3],
) -> [f32; 3] {
    let system = body * MULTI_SYSTEM_WORDS;
    let q = load_quat(poses, body * POSE_STRIDE + POSE_ROT_OFFSET);
    let lever = quat_apply(q, rb_local);
    let velocity = load_vec3(systems, system + STATE_WORD);
    let omega = load_vec3(systems, system + STATE_WORD + ANGULAR_WORD);
    let spin = cross3(omega, lever);
    [
        velocity[0] + spin[0],
        velocity[1] + spin[1],
        velocity[2] + spin[2],
    ]
}

/// Stamp one row of a weighted pair into the sweeping vertex: a 3×3 block for
/// a particle participant (`w·sign`) or the 6×6 lever row for rigid side B (#629).
#[inline(always)]
// qual:allow(srp, max_parameters=9) reason: "row axis, force/penalty, participant weight/sign and the rigid lever triple"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader row stamper; the device weighted-rigid dual and sweep parity tests exercise it end-to-end"
fn stamp_weighted_axis(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    axis: [f32; 3],
    pen: f32,
    force: f32,
    weight: f32,
    sign: f32,
    is_rigid: bool,
    lever: [f32; 3],
) {
    if is_rigid {
        stamp_contact_row(h, b, axis, lever, sign, pen, force);
    } else {
        stamp_weighted_row(h, b, axis, pen, force, weight, sign);
    }
}

/// Separated-contact damper of a weighted pair (#350 M4, rigid side B in #629).
///
/// The reduced inverse mass is `Σ w² inv_mass` of the particle sides plus, when
/// `b_count == 0`, [`rigid_inverse_mass`] of the rigid endpoint at the live
/// material anchor. That matches the CPU `SoftContact::damper_penalty`.
#[inline(always)]
// qual:allow(srp, max_parameters=15) reason: "three shader resources, block/residual, pair/side context, normal residual, participant form and timestep"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader separated-row stamper; the device weighted-rigid parity tests exercise it end-to-end"
fn stamp_weighted_separated<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    pair: WeightedPair,
    sides_off: u32,
    rb_local: [f32; 3],
    cn: f32,
    weight: f32,
    sign: f32,
    is_rigid: bool,
    lever: [f32; 3],
    dt: f32,
) {
    let mut inv_mass_sum = side_inv_mass(systems, scene, sides_off, pair.a_start, pair.a_count)
        + side_inv_mass(systems, scene, sides_off, pair.b_start, pair.b_count);
    if pair.b_count == 0 {
        // CPU `damper_penalty` uses `rigid_inverse_mass`: linear `inv_m` plus
        // the lever inertia `n · ((I⁻¹ (r × n)) × r)`, not `inv_m` alone.
        let body = pair.b_body;
        let base = body * MULTI_SYSTEM_WORDS;
        let q = load_quat(poses, body * POSE_STRIDE + POSE_ROT_OFFSET);
        let r = quat_apply(q, rb_local);
        inv_mass_sum += rigid_inverse_mass(
            systems.load(base + INV_MASS_WORD),
            [
                systems.load(base),
                systems.load(base + 1),
                systems.load(base + 2),
            ],
            q,
            pair.n,
            r,
        );
    }
    let va = side_velocity(systems, scene, sides_off, pair.a_start, pair.a_count);
    let vb = if pair.b_count == 0 {
        rigid_point_velocity(systems, poses, pair.b_body, rb_local)
    } else {
        side_velocity(systems, scene, sides_off, pair.b_start, pair.b_count)
    };
    let approach = dot3(
        vb[0] - va[0],
        vb[1] - va[1],
        vb[2] - va[2],
        pair.n[0],
        pair.n[1],
        pair.n[2],
    )
    .max(0.0);
    if pair.gap - approach * dt <= 0.0 && abs(cn) >= C_EPS && inv_mass_sum > VEC_EPS {
        let mut npts = pair.point_count as f32;
        if npts < 1.0 {
            npts = 1.0;
        }
        let mut pen_d = 2.0 * (1.0 / inv_mass_sum) / (dt * dt) / npts;
        if pen_d > PENALTY_MAX {
            pen_d = PENALTY_MAX;
        }
        let f_d = (pen_d * cn).min(0.0);
        stamp_weighted_axis(h, b, pair.n, pen_d, f_d, weight, sign, is_rigid, lever);
    }
}

/// Stamp the weighted contact rows of one participant (#350 M4, #629).
///
/// The residual is the weighted side sum minus side B (particle sum or rigid
/// material-anchor delta), exactly like the CPU `SoftContact::residuals`. A
/// particle participant gets `pen·(w·sign)² u uᵀ` and `f·w·sign·u` in its 3×3
/// block; a rigid endpoint participant (`b_count == 0`, `index == b_body`) gets
/// the 6×6 lever row with world lever `q·anchor` and sign `-1`, matching the CPU
/// `stamp_soft_contact_rows`. In a weighted pair `b_count == 0` always means a
/// rigid side B: the host projection refuses an empty particle side otherwise.
#[inline(always)]
// qual:allow(srp, max_parameters=10) reason: "three shader resources, the assembled block/residual, the pair context and the timestep"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the weighted rigid contact parity tests run it through cs_main_multi"
fn stamp_weighted_contact<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    pair: WeightedPair,
    sides_off: u32,
    index: u32,
    dt: f32,
    points_off: u32,
) {
    let is_rigid = pair.b_count == 0 && index == pair.b_body;
    let mut weight = if is_rigid {
        1.0
    } else {
        side_weight(scene, sides_off, pair.a_start, pair.a_count, index)
    };
    // Side B moves along `-n` (normal points from B toward A), #629. Written as
    // statement `if` rather than an `if`-expression: statement form keeps LLVM
    // `select` lowering off a path that inverted the force sign here.
    let mut sign = 1.0;
    if is_rigid {
        sign = -1.0;
    }
    if !is_rigid && weight == 0.0 {
        weight = side_weight(scene, sides_off, pair.b_start, pair.b_count, index);
        sign = -1.0;
    }
    if weight == 0.0 {
        return;
    }
    let point_base = points_off + pair.point_start * SCENE_POINT_WORDS;
    let rb_local = load_vec3(scene, point_base + SCENE_POINT_RB);
    let lever = quat_apply(
        load_quat(poses, index * POSE_STRIDE + POSE_ROT_OFFSET),
        rb_local,
    );
    let lam = load_vec3(scene, point_base + SCENE_POINT_LAM);
    let pen = load_vec3(scene, point_base + SCENE_POINT_PEN);
    let n = pair.n;
    let touching = pair.gap <= 0.0;
    let delta_n = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, n);
    let cn = if touching {
        pair.gap * (1.0 - ALPHA) + delta_n
    } else {
        delta_n
    };
    if !touching {
        stamp_weighted_separated(
            systems, poses, scene, h, b, pair, sides_off, rb_local, cn, weight, sign, is_rigid,
            lever, dt,
        );
        return;
    }
    let basis = friction_basis(n, pair.t1);
    let t1 = basis[0];
    let t2 = basis[1];
    let ct1 = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, t1);
    let ct2 = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, t2);
    let f = contact_force(cn, pen, lam, [ct1, ct2], pair.mu);
    if row_live(cn, f[0]) {
        stamp_weighted_axis(h, b, n, pen[0], f[0], weight, sign, is_rigid, lever);
    }
    if row_live(ct1, f[1]) {
        stamp_weighted_axis(h, b, t1, pen[1], f[1], weight, sign, is_rigid, lever);
    }
    if row_live(ct2, f[2]) {
        stamp_weighted_axis(h, b, t2, pen[2], f[2], weight, sign, is_rigid, lever);
    }
}

/// Stamp one contact row: `nn = sign·axis`, `t = r × nn`, outer-product
/// Hessian plus the force term. Same ops the CPU `stamp_row` performs.
#[inline(always)]
fn stamp_contact_row(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    axis: [f32; 3],
    lever: [f32; 3],
    sign: f32,
    pen: f32,
    force: f32,
) {
    let na = [axis[0] * sign, axis[1] * sign, axis[2] * sign];
    let ta = [
        lever[1] * na[2] - lever[2] * na[1],
        lever[2] * na[0] - lever[0] * na[2],
        lever[0] * na[1] - lever[1] * na[0],
    ];
    stamp(h, b, na, ta, pen, force);
}

#[derive(Clone, Copy)]
struct RowSide {
    pos: [f32; 3],
    pos0: [f32; 3],
    spin: [f32; 3],
}

impl RowSide {
    #[inline(always)]
    fn new(
        pos: [f32; 3],
        pos0: [f32; 3],
        q: [f32; ROT_LANES as usize],
        q0: [f32; ROT_LANES as usize],
    ) -> Self {
        let spin = quat_diff(q, q0);
        Self { pos, pos0, spin }
    }
}

/// Row violation `C` at the step-start linearisation point, for direction `u`.
///
/// Mirrors the CPU `row_c_levers`: pose delta from `pos0` plus the lever
/// rotation term `u·((r×u)·rotvec(q, q0))`, blended with `(1-ALPHA)·c0`.
#[inline(always)]
fn row_c(a: RowSide, b: RowSide, u: [f32; 3], ra_w: [f32; 3], rb_w: [f32; 3], c0: f32) -> f32 {
    let spin_a = a.spin;
    let spin_b = b.spin;
    let ra_cross = [
        ra_w[1] * u[2] - ra_w[2] * u[1],
        ra_w[2] * u[0] - ra_w[0] * u[2],
        ra_w[0] * u[1] - ra_w[1] * u[0],
    ];
    let rb_cross = [
        rb_w[1] * u[2] - rb_w[2] * u[1],
        rb_w[2] * u[0] - rb_w[0] * u[2],
        rb_w[0] * u[1] - rb_w[1] * u[0],
    ];
    let term_a = dot3(
        ra_cross[0],
        ra_cross[1],
        ra_cross[2],
        spin_a[0],
        spin_a[1],
        spin_a[2],
    );
    let term_b = dot3(
        rb_cross[0],
        rb_cross[1],
        rb_cross[2],
        spin_b[0],
        spin_b[1],
        spin_b[2],
    );
    let d_a = [
        a.pos[0] - a.pos0[0] + u[0] * term_a,
        a.pos[1] - a.pos0[1] + u[1] * term_a,
        a.pos[2] - a.pos0[2] + u[2] * term_a,
    ];
    let d_b = [
        b.pos[0] - b.pos0[0] + u[0] * term_b,
        b.pos[1] - b.pos0[1] + u[1] * term_b,
        b.pos[2] - b.pos0[2] + u[2] * term_b,
    ];
    c0 * (1.0 - ALPHA)
        + dot3(
            u[0],
            u[1],
            u[2],
            d_a[0] - d_b[0],
            d_a[1] - d_b[1],
            d_a[2] - d_b[2],
        )
}

#[derive(Clone, Copy)]
struct ContactDualBody {
    side: RowSide,
    q: [f32; ROT_LANES as usize],
    q0: [f32; ROT_LANES as usize],
    is_sphere: bool,
    radius: f32,
}

impl ContactDualBody {
    #[inline(always)]
    fn load<A: StorageAccess>(
        systems: &Storage<f32, 0, 0, A>,
        poses: &Storage<f32, 0, 6, ReadWrite>,
        body: u32,
    ) -> Self {
        let system = body * MULTI_SYSTEM_WORDS;
        let pose = body * POSE_STRIDE;
        let pos = load_vec3(poses, pose);
        let pos0 = load_vec3(systems, system + SYS_POS0_WORD);
        let q = load_quat(poses, pose + POSE_ROT_OFFSET);
        let q0 = load_quat(systems, system + SYS_ROT0_WORD);
        Self {
            side: RowSide::new(pos, pos0, q, q0),
            q,
            q0,
            is_sphere: systems.load(system + SYS_SHAPE_WORD) > FLAG_BIAS,
            radius: systems.load(system + SYS_SHAPE_WORD + 1),
        }
    }

    #[inline(always)]
    fn lever(&self, is_a: bool, n: [f32; 3], local: [f32; 3]) -> [f32; 3] {
        contact_lever(is_a, self.is_sphere, self.radius, n, local, self.q)
    }
}

#[derive(Clone, Copy)]
struct ContactDual {
    a: ContactDualBody,
    b: ContactDualBody,
    n: [f32; 3],
    mu: [f32; 2],
    mu_roll: f32,
    mu_spin: f32,
    gap: f32,
    basis: [[f32; 3]; 2],
}

/// One rolling/torsion dual lane: capped pure-couple multiplier from the
/// relative spin and the fresh normal multiplier. Mirrors the CPU roll dual.
// qual:allow(test_quality, untested) reason: "the dual lane is compared with the CPU roll dual by the device contact-dual parity test"
#[inline(always)]
fn rolling_dual(
    axis: [f32; 3],
    coefficient: f32,
    wrel: [f32; 3],
    roll_lam: f32,
    normal_lambda: f32,
) -> f32 {
    if coefficient <= 0.0 {
        return roll_lam;
    }
    let c = dot3(wrel[0], wrel[1], wrel[2], axis[0], axis[1], axis[2]);
    let cap = coefficient * normal_lambda;
    let fr = ROLL_PEN * c + roll_lam;
    fr.max(-cap).min(cap)
}

impl ContactDual {
    #[inline(always)]
    fn initial_violation(&self, ra_local: [f32; 3], rb_local: [f32; 3]) -> f32 {
        if self.gap > 0.0 {
            return 0.0;
        }
        if self.a.is_sphere || self.b.is_sphere {
            return self.gap + MARGIN;
        }
        let ra0 = quat_apply(self.a.q0, ra_local);
        let rb0 = quat_apply(self.b.q0, rb_local);
        dot3(
            self.n[0],
            self.n[1],
            self.n[2],
            self.a.side.pos0[0] + ra0[0] - self.b.side.pos0[0] - rb0[0],
            self.a.side.pos0[1] + ra0[1] - self.b.side.pos0[1] - rb0[1],
            self.a.side.pos0[2] + ra0[2] - self.b.side.pos0[2] - rb0[2],
        ) + MARGIN
    }

    #[inline(always)]
    fn update_point(&self, scene: &Storage<f32, 0, 7, ReadWrite>, point_base: u32) {
        let ra_local = load_vec3(scene, point_base + SCENE_POINT_RA);
        let rb_local = load_vec3(scene, point_base + SCENE_POINT_RB);
        let mut lam = load_vec3(scene, point_base + SCENE_POINT_LAM);
        let mut pen = load_vec3(scene, point_base + SCENE_POINT_PEN);
        let ra_w = self.a.lever(true, self.n, ra_local);
        let rb_w = self.b.lever(false, self.n, rb_local);
        let c0 = self.initial_violation(ra_local, rb_local);
        let cn = row_c(self.a.side, self.b.side, self.n, ra_w, rb_w, c0);
        let fl = friction_levers(ra_w, rb_w, self.a.side.pos, self.b.side.pos, self.n);
        let ct1 = row_c(self.a.side, self.b.side, self.basis[0], fl[0], fl[1], 0.0);
        let ct2 = row_c(self.a.side, self.b.side, self.basis[1], fl[0], fl[1], 0.0);
        commit_linear_point(
            scene,
            point_base,
            &mut lam,
            &mut pen,
            cn,
            ct1,
            ct2,
            self.mu,
            self.gap <= 0.0,
        );
        // Rolling/torsion dual: same rows, torque cap from the fresh normal
        // multiplier. No ramp, no deadband (slow rolling needs small-C
        // response). Mirrors the CPU roll dual exactly.
        if self.gap <= 0.0 && (self.mu_roll > 0.0 || self.mu_spin > 0.0) {
            let mut roll = load_vec3(scene, point_base + SCENE_POINT_ROLL_LAM);
            let wrel = [
                self.a.side.spin[0] - self.b.side.spin[0],
                self.a.side.spin[1] - self.b.side.spin[1],
                self.a.side.spin[2] - self.b.side.spin[2],
            ];
            let normal_lambda = abs(lam[0]);
            roll[0] = rolling_dual(self.basis[0], self.mu_roll, wrel, roll[0], normal_lambda);
            roll[1] = rolling_dual(self.basis[1], self.mu_roll, wrel, roll[1], normal_lambda);
            roll[2] = rolling_dual(self.n, self.mu_spin, wrel, roll[2], normal_lambda);
            let mut lane = 0u32;
            while lane < LINEAR_DOFS {
                scene.store(
                    point_base + SCENE_POINT_ROLL_LAM + lane,
                    roll[lane as usize],
                );
                lane += 1;
            }
        }
    }

    /// Dual update of one weighted contact point (#350 M4, #629): the same
    /// force projection and cone commit, with the weighted side sums (and the
    /// rigid anchor delta when `b_count == 0`) as its residual. Weighted
    /// contacts carry no rolling/torsion rows.
    #[inline(always)]
    // qual:allow(srp, max_parameters=6) reason: "the scene, systems, poses, side offset, pair context and point"
    // qual:allow(test_quality, untested) reason: "shader helper; the weighted rigid contact dual tests run it through cs_main_scene_dual"
    #[allow(clippy::too_many_arguments)]
    fn update_weighted_point<A: StorageAccess>(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        systems: &Storage<f32, 0, 0, A>,
        poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
        sides_off: u32,
        pair: WeightedPair,
        point_base: u32,
    ) {
        let mut lam = load_vec3(scene, point_base + SCENE_POINT_LAM);
        let mut pen = load_vec3(scene, point_base + SCENE_POINT_PEN);
        let rb_local = load_vec3(scene, point_base + SCENE_POINT_RB);
        let delta_n = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, pair.n);
        let cn = if pair.gap <= 0.0 {
            pair.gap * (1.0 - ALPHA) + delta_n
        } else {
            delta_n
        };
        let t1 = self.basis[0];
        let t2 = self.basis[1];
        let ct1 = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, t1);
        let ct2 = weighted_axis_sum(systems, poses, scene, sides_off, pair, rb_local, t2);
        commit_linear_point(
            scene,
            point_base,
            &mut lam,
            &mut pen,
            cn,
            ct1,
            ct2,
            self.mu,
            pair.gap <= 0.0,
        );
    }
}

/// Commit one linear contact point's multipliers and penalties: the static-grip
/// flag, the normal ramp, and the elliptical-cone tangential ramp shared by the
/// legacy and weighted contact forms.
#[inline(always)]
// qual:allow(srp, max_parameters=9) reason: "the scene, point, both dual lanes, the three residuals, friction and the touch gate"
#[allow(clippy::too_many_arguments)]
// qual:allow(test_quality, untested) reason: "shader helper; the device contact-dual parity tests run it through cs_main_scene_dual"
fn commit_linear_point(
    scene: &Storage<f32, 0, 7, ReadWrite>,
    point_base: u32,
    lam: &mut [f32; LINEAR],
    pen: &mut [f32; LINEAR],
    cn: f32,
    ct1: f32,
    ct2: f32,
    mu: [f32; 2],
    touching: bool,
) {
    let f = contact_force(cn, *pen, *lam, [ct1, ct2], mu);
    let ft_u = [pen[1] * ct1 + lam[1], pen[2] * ct2 + lam[2]];
    let mu_max = mu[0].max(mu[1]);
    let stuck = sqrt(length2_squared(ft_u[0], ft_u[1])) <= abs(f[0]) * mu_max
        && sqrt(length2_squared(ct1, ct2)) < STICK_THRESH;
    scene.store(
        point_base + SCENE_POINT_STUCK,
        if stuck { 1.0 } else { 0.0 },
    );
    if touching && abs(cn) >= C_EPS {
        lam[0] = f[0];
        if f[0] < 0.0 {
            pen[0] = (pen[0] + DUAL_BETA * abs(cn)).min(PENALTY_MAX);
        }
    }
    let b1 = abs(f[0]) * mu[0];
    let b2 = abs(f[0]) * mu[1];
    let within_cone = b1 > 0.0 && b2 > 0.0 && length2_squared(ft_u[0] / b1, ft_u[1] / b2) <= 1.0;
    if touching {
        lam[1] = f[1];
        lam[2] = f[2];
        if within_cone {
            if abs(ct1) >= C_EPS {
                pen[1] = (pen[1] + DUAL_BETA * abs(ct1)).min(PENALTY_MAX);
            }
            if abs(ct2) >= C_EPS {
                pen[2] = (pen[2] + DUAL_BETA * abs(ct2)).min(PENALTY_MAX);
            }
        }
    }
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        scene.store(point_base + SCENE_POINT_LAM + lane, lam[lane as usize]);
        scene.store(point_base + SCENE_POINT_PEN + lane, pen[lane as usize]);
        lane += 1;
    }
}

/// Device contact dual update for touching and separated contacts: isotropic
/// or anisotropic friction, rolling/torsion couples, and the static-grip flag.
///
/// One invocation owns one directed pair record, but only the record marked by
/// `SCENE_PAIR_DUAL_OWNER` writes the shared point range. This prevents the two
/// endpoint-adjacency records from accumulating the same dual state twice.
// qual:allow(test_quality, untested) reason: "the lane is compared with the real CPU dual_update by the device contact-dual parity tests"
// qual:allow(srp, max_parameters=6) reason: "systems, poses, scene, lane, point offset and side-list offset are the kernel's full input set"
fn contact_dual_lane<A: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, POSE_BINDING, ReadWrite>,
    scene: &Storage<f32, 0, 7, ReadWrite>,
    index: u32,
    points_off: u32,
    sides_off: u32,
) {
    let pair_base = index * SCENE_PAIR_WORDS;
    if scene.load(pair_base + SCENE_PAIR_DUAL_OWNER) <= FLAG_BIAS {
        return;
    }
    let a_body = scene.load(pair_base + SCENE_PAIR_A) as u32;
    let b_body = scene.load(pair_base + SCENE_PAIR_B) as u32;
    let n = load_vec3(scene, pair_base + SCENE_PAIR_N);
    let t1 = load_vec3(scene, pair_base + SCENE_PAIR_T1);
    let mu = [
        scene.load(pair_base + SCENE_PAIR_MU),
        scene.load(pair_base + SCENE_PAIR_MU + 1),
    ];
    let dual = ContactDual {
        a: ContactDualBody::load(systems, poses, a_body),
        b: ContactDualBody::load(systems, poses, b_body),
        n,
        mu,
        mu_roll: scene.load(pair_base + SCENE_PAIR_MU_ROLL),
        mu_spin: scene.load(pair_base + SCENE_PAIR_MU_SPIN),
        gap: scene.load(pair_base + SCENE_PAIR_GAP),
        basis: friction_basis(n, t1),
    };
    let (point_start, point_count) = (
        scene.load(pair_base + SCENE_PAIR_POINT_START) as u32,
        scene.load(pair_base + SCENE_PAIR_POINT_COUNT) as u32,
    );
    let (side_a_start, side_a_count) = (
        scene.load(pair_base + SCENE_PAIR_SIDE_A) as u32,
        scene.load(pair_base + SCENE_PAIR_SIDE_A_COUNT) as u32,
    );
    let (side_b_start, side_b_count) = (
        scene.load(pair_base + SCENE_PAIR_SIDE_B) as u32,
        scene.load(pair_base + SCENE_PAIR_SIDE_B_COUNT) as u32,
    );
    let pair = WeightedPair {
        a_start: side_a_start,
        a_count: side_a_count,
        b_start: side_b_start,
        b_count: side_b_count,
        b_body,
        point_start,
        point_count,
        n,
        t1,
        mu,
        gap: dual.gap,
    };
    let mut point_index = 0u32;
    while point_index < point_count {
        let point_base = points_off + (point_start + point_index) * SCENE_POINT_WORDS;
        if side_a_count + side_b_count > 0 {
            dual.update_weighted_point(scene, systems, poses, sides_off, pair, point_base);
        } else {
            dual.update_point(scene, point_base);
        }
        point_index += 1;
    }
}

#[derive(Clone, Copy)]
struct PairSweep {
    index: u32,
    base: u32,
    pos: [f32; 3],
    q: [f32; ROT_LANES as usize],
    dt: f32,
    points_off: u32,
    /// Word offset of the weighted participant side list (#350 M4).
    sides_off: u32,
}

/// Load a weighted pair context from one packed pair record (#629).
#[inline(always)]
// qual:allow(test_quality, untested) reason: "generic Storage reader; the device weighted-rigid parity tests load pair records through it on the GPU"
fn load_weighted_pair<S: StorageAccess>(
    scene: &Storage<f32, 0, 7, S>,
    pair_base: u32,
) -> WeightedPair {
    WeightedPair {
        a_start: scene.load(pair_base + SCENE_PAIR_SIDE_A) as u32,
        a_count: scene.load(pair_base + SCENE_PAIR_SIDE_A_COUNT) as u32,
        b_start: scene.load(pair_base + SCENE_PAIR_SIDE_B) as u32,
        b_count: scene.load(pair_base + SCENE_PAIR_SIDE_B_COUNT) as u32,
        b_body: scene.load(pair_base + SCENE_PAIR_B) as u32,
        point_start: scene.load(pair_base + SCENE_PAIR_POINT_START) as u32,
        point_count: scene.load(pair_base + SCENE_PAIR_POINT_COUNT) as u32,
        n: load_vec3(scene, pair_base + SCENE_PAIR_N),
        t1: load_vec3(scene, pair_base + SCENE_PAIR_T1),
        mu: [
            scene.load(pair_base + SCENE_PAIR_MU),
            scene.load(pair_base + SCENE_PAIR_MU + 1),
        ],
        gap: scene.load(pair_base + SCENE_PAIR_GAP),
    }
}

/// Stamp all contact rows for one body's CSR pair range from live poses.
// qual:allow(complexity, max_cyclomatic=28) reason: "measured pair → point → separated/touching → friction/rolling row branching after extraction from cs_main_multi"
// qual:allow(complexity, max_cognitive=88) reason: "measured pair → point → separated/touching → friction/rolling row branching after extraction from cs_main_multi"
// qual:allow(complexity, max_nesting_depth=5) reason: "measured physical nesting is pair → point → branch → row gate"
// qual:allow(complexity, max_function_lines=236) reason: "measured full contact-pair assembly (friction frame plus rolling/torsion couples), extracted verbatim from the shader entry"
// qual:allow(srp, max_parameters=6) reason: "three shader resources, the assembled system/residual and the live body sweep context"
// qual:allow(test_quality, untested) reason: "the extracted body is exercised end-to-end by device scene parity tests on Metal and lavapipe"
#[inline(always)]
fn stamp_pair_contacts<A: StorageAccess, S: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: PairSweep,
) {
    let PairSweep {
        index,
        base,
        pos,
        q,
        dt,
        points_off: scene_points_off,
        sides_off,
    } = sweep;
    let pair_start = systems.load(base + PAIR_START_WORD) as u32;
    let pair_count = systems.load(base + PAIR_COUNT_WORD) as u32;
    let is_sphere = systems.load(base + SYS_SHAPE_WORD) > FLAG_BIAS;
    let radius = systems.load(base + SYS_SHAPE_WORD + 1);
    let pos0 = load_vec3(systems, base + SYS_POS0_WORD);
    let q0 = load_quat(systems, base + SYS_ROT0_WORD);
    let my_vel = load_vec3(systems, base + STATE_WORD);
    let inv_mass = systems.load(base + INV_MASS_WORD);
    let mut pair_index = 0u32;
    while pair_index < pair_count {
        let pair_base = (pair_start + pair_index) * SCENE_PAIR_WORDS;
        let side_a_count = scene.load(pair_base + SCENE_PAIR_SIDE_A_COUNT) as u32;
        let side_b_count = scene.load(pair_base + SCENE_PAIR_SIDE_B_COUNT) as u32;
        if side_a_count + side_b_count > 0 {
            // Weighted contact (#350 M4): the CPU soft-contact form with
            // barycentric/edge weights, staged as one pair plus its side list.
            // Each participant owns its own record copy, so the visit stamps
            // exactly one side of the row.
            stamp_weighted_contact(
                systems,
                poses,
                scene,
                h,
                b,
                load_weighted_pair(scene, pair_base),
                sides_off,
                index,
                dt,
                scene_points_off,
            );
            pair_index += 1;
            continue;
        }
        let a_body = scene.load(pair_base + SCENE_PAIR_A) as u32;
        let b_body = scene.load(pair_base + SCENE_PAIR_B) as u32;
        let is_a = a_body == index;
        let is_b = b_body == index;
        if is_a || is_b {
            let sign = if is_a { 1.0 } else { -1.0 };
            let n = load_vec3(scene, pair_base + SCENE_PAIR_N);
            let mu = [
                scene.load(pair_base + SCENE_PAIR_MU),
                scene.load(pair_base + SCENE_PAIR_MU + 1),
            ];
            let mu_roll = scene.load(pair_base + SCENE_PAIR_MU_ROLL);
            let mu_spin = scene.load(pair_base + SCENE_PAIR_MU_SPIN);
            let gap = scene.load(pair_base + SCENE_PAIR_GAP);
            let point_start = scene.load(pair_base + SCENE_PAIR_POINT_START) as u32;
            let point_count = scene.load(pair_base + SCENE_PAIR_POINT_COUNT) as u32;
            // Both endpoints read the *other* body's live pose: the row is a
            // function of the pair, so the two sides must agree on it.
            let other = if is_a { b_body } else { a_body };
            let other_base = other * MULTI_SYSTEM_WORDS;
            let other_pose = other * POSE_STRIDE;
            let other_pos = load_vec3(poses, other_pose);
            let other_q = load_quat(poses, other_pose + POSE_ROT_OFFSET);
            let other_pos0 = load_vec3(systems, other_base + SYS_POS0_WORD);
            let other_q0 = load_quat(systems, other_base + SYS_ROT0_WORD);
            let (pos_a, pos_b) = if is_a {
                (pos, other_pos)
            } else {
                (other_pos, pos)
            };
            let (q_a, q_b) = if is_a { (q, other_q) } else { (other_q, q) };
            let (pos0_a, pos0_b) = if is_a {
                (pos0, other_pos0)
            } else {
                (other_pos0, pos0)
            };
            let (q0_a, q0_b) = if is_a { (q0, other_q0) } else { (other_q0, q0) };
            let side_a = RowSide::new(pos_a, pos0_a, q_a, q0_a);
            let side_b = RowSide::new(pos_b, pos0_b, q_b, q0_b);
            let touching = gap <= 0.0;
            let other_is_sphere = systems.load(other_base + SYS_SHAPE_WORD) > FLAG_BIAS;
            let other_radius = systems.load(other_base + SYS_SHAPE_WORD + 1);
            let other_vel = load_vec3(systems, other_base + STATE_WORD);
            let (vel_a, vel_b) = if is_a {
                (my_vel, other_vel)
            } else {
                (other_vel, my_vel)
            };
            let separated = SeparatedContact {
                gap,
                n,
                vel_a,
                vel_b,
                dt,
                point_count,
                inv_mass_sum: inv_mass + systems.load(other_base + INV_MASS_WORD),
            };
            let basis = friction_basis(n, load_vec3(scene, pair_base + SCENE_PAIR_T1));
            let mut point_index = 0u32;
            while point_index < point_count {
                let point_base = scene_points_off + (point_start + point_index) * SCENE_POINT_WORDS;
                let ra_local = load_vec3(scene, point_base + SCENE_POINT_RA);
                let rb_local = load_vec3(scene, point_base + SCENE_POINT_RB);
                let lam = load_vec3(scene, point_base + SCENE_POINT_LAM);
                let pen = load_vec3(scene, point_base + SCENE_POINT_PEN);
                // Levers: this body's material anchor on its own side, the
                // other body's on the other side (`contact_levers`).
                let my_local = if is_a { ra_local } else { rb_local };
                let other_world = contact_lever(
                    !is_a,
                    other_is_sphere,
                    other_radius,
                    n,
                    if other == a_body { ra_local } else { rb_local },
                    other_q,
                );
                let my_world = contact_lever(is_a, is_sphere, radius, n, my_local, q);
                let (ra_w, rb_w) = if is_a {
                    (my_world, other_world)
                } else {
                    (other_world, my_world)
                };
                // `C` at the step-start linearisation point.
                let c0 = if touching {
                    if is_sphere || other_is_sphere {
                        gap + MARGIN
                    } else {
                        let ra0 = quat_apply(q0_a, ra_local);
                        let rb0 = quat_apply(q0_b, rb_local);
                        dot3(
                            n[0],
                            n[1],
                            n[2],
                            pos0_a[0] + ra0[0] - pos0_b[0] - rb0[0],
                            pos0_a[1] + ra0[1] - pos0_b[1] - rb0[1],
                            pos0_a[2] + ra0[2] - pos0_b[2] - rb0[2],
                        ) + MARGIN
                    }
                } else {
                    0.0
                };
                let r_side = if is_a { ra_w } else { rb_w };
                let cn = row_c(side_a, side_b, n, ra_w, rb_w, c0);
                if !touching {
                    // Separated damper with the imminence gate: fire only when
                    // the pair will touch down within this step.
                    let (live, pen_d, f_d) = separated_damper(separated, cn);
                    if live {
                        stamp_contact_row(h, b, n, r_side, sign, pen_d, f_d);
                    }
                } else {
                    // Touching: normal + two friction rows, with the force
                    // projection and the elliptical cone gate.
                    let t1 = basis[0];
                    let t2 = basis[1];
                    let fl = friction_levers(ra_w, rb_w, pos_a, pos_b, n);
                    let ra_f = fl[0];
                    let rb_f = fl[1];
                    let r_side_f = if is_a { ra_f } else { rb_f };
                    let ct1 = row_c(side_a, side_b, t1, ra_f, rb_f, 0.0);
                    let ct2 = row_c(side_a, side_b, t2, ra_f, rb_f, 0.0);
                    let f = contact_force(cn, pen, lam, [ct1, ct2], mu);
                    if row_live(cn, f[0]) {
                        stamp_contact_row(h, b, n, r_side, sign, pen[0], f[0]);
                    }
                    if row_live(ct1, f[1]) {
                        stamp_contact_row(h, b, t1, r_side_f, sign, pen[1], f[1]);
                    }
                    if row_live(ct2, f[2]) {
                        stamp_contact_row(h, b, t2, r_side_f, sign, pen[2], f[2]);
                    }
                    // Rolling + torsional resistance (MuJoCo triple): pure
                    // couples opposing relative spin, capped by mu x normal
                    // force. Zero coefficients skip everything.
                    if mu_roll > 0.0 || mu_spin > 0.0 {
                        let roll_lam = load_vec3(scene, point_base + SCENE_POINT_ROLL_LAM);
                        let wrel = [
                            side_a.spin[0] - side_b.spin[0],
                            side_a.spin[1] - side_b.spin[1],
                            side_a.spin[2] - side_b.spin[2],
                        ];
                        let base = RollCouple {
                            axis: t1,
                            coefficient: mu_roll,
                            wrel,
                            roll_lam: roll_lam[0],
                            normal_force: f[0],
                            sign,
                        };
                        stamp_rolling_row(h, b, base);
                        stamp_rolling_row(
                            h,
                            b,
                            RollCouple {
                                axis: t2,
                                roll_lam: roll_lam[1],
                                ..base
                            },
                        );
                        stamp_rolling_row(
                            h,
                            b,
                            RollCouple {
                                axis: n,
                                coefficient: mu_spin,
                                roll_lam: roll_lam[2],
                                ..base
                            },
                        );
                    }
                }
                point_index += 1;
            }
        }
        pair_index += 1;
    }
}
#[derive(Clone, Copy)]
struct JointBody {
    side: RowSide,
    q: [f32; ROT_LANES as usize],
    q0: [f32; ROT_LANES as usize],
}

impl JointBody {
    #[inline(always)]
    fn load<A: StorageAccess>(
        systems: &Storage<f32, 0, 0, A>,
        poses: &Storage<f32, 0, 6, ReadWrite>,
        body: u32,
    ) -> Self {
        let system = body * MULTI_SYSTEM_WORDS;
        let pose = body * POSE_STRIDE;
        let pos = load_vec3(poses, pose);
        let pos0 = load_vec3(systems, system + SYS_POS0_WORD);
        let q = load_quat(poses, pose + POSE_ROT_OFFSET);
        let q0 = load_quat(systems, system + SYS_ROT0_WORD);
        Self {
            side: RowSide::new(pos, pos0, q, q0),
            q,
            q0,
        }
    }
}

/// One side of a gear row: the coordinated joint's bodies, world axis, anchor
/// levers and its continuous coordinate.
///
/// The gear record references the coordinated joint by index; poses and
/// anchors are resolved from that record exactly like the CPU `gear_sides`.
#[derive(Clone, Copy)]
struct GearSide {
    a: u32,
    b: u32,
    /// `1` for a revolute side (angular coordinate), `0` for prismatic.
    angular: u32,
    axis: [f32; 3],
    ra: [f32; 3],
    rb: [f32; 3],
    /// Raw coordinate measured from the coordinated record (no phase unwrap).
    raw: f32,
    /// Continuous coordinate unwrapped against the step-start phase memory.
    coord: f32,
}

impl GearSide {
    /// Neutral side for records that are not gears.
    const NEUTRAL: Self = Self {
        a: 0,
        b: 0,
        angular: 0,
        axis: [0.0; 3],
        ra: [0.0; 3],
        rb: [0.0; 3],
        raw: 0.0,
        coord: 0.0,
    };

    /// Resolve side `k` of the gear record at `gear_base`.
    ///
    /// Mirrors the CPU `joint_coordinate` + `gear_sides` unwrap: the raw
    /// coordinate comes from the referenced record (hinge twist minus its
    /// reference, or slider anchor separation along A's axis minus its
    /// reference), and an angular side is unwrapped against the gear's
    /// step-start phase memory so a multi-turn hinge never jumps by `2*PI`.
    #[inline(always)]
    fn load<P: StorageAccess, S: StorageAccess>(
        poses: &Storage<f32, 0, 6, P>,
        scene: &Storage<f32, 0, 7, S>,
        joints_off: u32,
        gear_base: u32,
        k: u32,
    ) -> Self {
        // Every joint record has a valid record 0 next to it, so the neutral
        // (non-gear) record's zero reference cannot read out of bounds; its
        // resolved side is simply never consulted.
        let referenced = scene.load(gear_base + SCENE_JOINT_GB + k) as u32;
        let base = joints_off + referenced * SCENE_JOINT_WORDS;
        let a = scene.load(base + SCENE_JOINT_A) as u32;
        let b = scene.load(base + SCENE_JOINT_B) as u32;
        // Revolute sides unwrap their twist; prismatic sides measure meters.
        let angular = if scene.load(base + SCENE_JOINT_KIND) as u32 == JOINT_KIND_REVOLUTE {
            1
        } else {
            0
        };
        let axis_local = load_vec3(scene, base + SCENE_JOINT_AX_A);
        let la = load_vec3(scene, base + SCENE_JOINT_LA);
        let lb = load_vec3(scene, base + SCENE_JOINT_LB);
        let ref_val = scene.load(base + SCENE_JOINT_REF);
        let qa = load_quat(poses, a * POSE_STRIDE + POSE_ROT_OFFSET);
        let qb = load_quat(poses, b * POSE_STRIDE + POSE_ROT_OFFSET);
        let pa = load_vec3(poses, a * POSE_STRIDE);
        let pb = load_vec3(poses, b * POSE_STRIDE);
        let axis = normalize_or(quat_apply(qa, axis_local), [0.0, 0.0, 1.0]);
        let ra = quat_apply(qa, la);
        let rb = quat_apply(qb, lb);
        let raw = if angular != 0 {
            hinge_twist(qa, qb, axis_local) - ref_val
        } else {
            dot3(
                axis[0],
                axis[1],
                axis[2],
                pb[0] + rb[0] - pa[0] - ra[0],
                pb[1] + rb[1] - pa[1] - ra[1],
                pb[2] + rb[2] - pa[2] - ra[2],
            ) - ref_val
        };
        let prev_raw = scene.load(gear_base + SCENE_JOINT_PHASE_RAW + k);
        let prev_cont = scene.load(gear_base + SCENE_JOINT_PHASE_CONT + k);
        let coord = if angular != 0 {
            prev_cont + wrap_pi(raw - prev_raw)
        } else {
            raw
        };
        Self {
            a,
            b,
            angular,
            axis,
            ra,
            rb,
            raw,
            coord,
        }
    }
}

/// One gear side's stamp payload: the resolved side, its ratio coefficient and
/// the shared row's penalty and force.
#[derive(Clone, Copy)]
struct GearStamp {
    side: GearSide,
    coef: f32,
    pen: f32,
    force: f32,
}

/// The gear half of one joint record: both coordinated sides and the ratio.
///
/// Kept as one field of [`JointDual`] so the joint record's ordinary ABI lanes
/// and the gear coordination tail stay separate responsibilities.
#[derive(Clone, Copy)]
struct GearRow {
    a: GearSide,
    b: GearSide,
    ratio: f32,
}

impl GearRow {
    /// Neutral tail for records that are not gears: no coordinated sides are
    /// resolved, so a non-gear joint pays no extra scene loads on the hot path.
    const NEUTRAL: Self = Self {
        a: GearSide::NEUTRAL,
        b: GearSide::NEUTRAL,
        ratio: 0.0,
    };
}

/// SixDof per-axis config plus the dual-owned one-sided limit state.
#[derive(Clone, Copy)]
struct SixAxes {
    lin_code: [u32; 3],
    lin_min: [f32; 3],
    lin_max: [f32; 3],
    ang_code: [u32; 3],
    ang_min: [f32; 3],
    ang_max: [f32; 3],
    sacc: [f32; 6],
}

#[derive(Clone, Copy)]
struct JointDual {
    a: JointBody,
    b: JointBody,
    a_body: u32,
    b_body: u32,
    la: [f32; 3],
    lb: [f32; 3],
    dref: [f32; 3],
    q_ref: [f32; ROT_LANES as usize],
    kind: u32,
    ax_a: [f32; 3],
    ax_b: [f32; 3],
    ref_val: f32,
    lim_lo: f32,
    lim_hi: f32,
    limit_dual: f32,
    spring_stiffness: f32,
    spring_damping: f32,
    spring_model: u32,
    inv_mass_a: f32,
    inv_mass_b: f32,
    bx_a: [f32; 3],
    bx_b: [f32; 3],
    susp_freq: f32,
    susp_damping: f32,
    six: SixAxes,
    /// Gear half of the record (neutral for every other kind).
    gear: GearRow,
}

/// Rotated anchors and offsets shared by every joint row domain.
///
/// The primal and dual passes evaluate the same six `quat_apply` products for
/// one joint. Computing them once here keeps that cost per joint instead of per
/// row domain.
#[derive(Clone, Copy)]
struct JointFrames {
    ra: [f32; 3],
    rb: [f32; 3],
    ra0: [f32; 3],
    rb0: [f32; 3],
    dra: [f32; 3],
    dra0: [f32; 3],
    offset: [f32; LINEAR_DOFS as usize],
    offset0: [f32; LINEAR_DOFS as usize],
}

// qual:allow(dry, fragment) reason: "the nine writes are the direct matrix form of the CPU geometric stiffness; a loop would obscure the lane mapping"
fn geometric_stiffness_ball_socket(k: usize, v: [f32; 3]) -> [[f32; 3]; 3] {
    let mut m = [[0.0f32; 3]; 3];
    m[0][0] = -v[k];
    m[1][1] = -v[k];
    m[2][2] = -v[k];
    m[0][k] += v[0];
    m[1][k] += v[1];
    m[2][k] += v[2];
    m
}

fn diagonalize(m: [[f32; 3]; 3]) -> [f32; 3] {
    [
        length3(m[0][0], m[1][0], m[2][0]),
        length3(m[0][1], m[1][1], m[2][1]),
        length3(m[0][2], m[1][2], m[2][2]),
    ]
}

// qual:allow(test_quality, untested) reason: "basis rows are covered by the fused Ball/Fixed primal and dual oracle"
fn unit_axis(k: usize) -> [f32; 3] {
    let mut axis = [0.0f32; 3];
    axis[k] = 1.0;
    axis
}

impl JointDual {
    /// Whether this is a fixed joint (assembly anchor offset + angular
    /// quaternion rows).
    #[inline(always)]
    fn is_fixed(&self) -> bool {
        self.kind == JOINT_KIND_FIXED
    }

    /// Whether a travel window is attached (`lo > hi` encodes "none").
    // qual:allow(test_quality, untested) reason: "shader helper; device joint limit parity tests run the generated WGSL"
    #[inline(always)]
    fn has_limit(&self) -> bool {
        self.lim_lo <= self.lim_hi
    }

    /// Read one packed joint record and both endpoint poses.
    // qual:allow(complexity, magic_numbers) reason: "record lane offsets are the packed ABI layout; naming each would duplicate the constants"
    #[inline(always)]
    fn load<A: StorageAccess, S: StorageAccess>(
        systems: &Storage<f32, 0, 0, A>,
        poses: &Storage<f32, 0, 6, ReadWrite>,
        scene: &Storage<f32, 0, 7, S>,
        joints_off: u32,
        base: u32,
    ) -> Self {
        let a_body = scene.load(base + SCENE_JOINT_A) as u32;
        let b_body = scene.load(base + SCENE_JOINT_B) as u32;
        let kind = scene.load(base + SCENE_JOINT_KIND) as u32;
        // Only a gear resolves the two coordinated records: every other kind
        // keeps the neutral tail without touching the scene again.
        let gear = if kind == JOINT_KIND_GEAR {
            GearRow {
                a: GearSide::load(poses, scene, joints_off, base, 0),
                b: GearSide::load(poses, scene, joints_off, base, 1),
                ratio: scene.load(base + SCENE_JOINT_RATIO),
            }
        } else {
            GearRow::NEUTRAL
        };
        Self {
            a: JointBody::load(systems, poses, a_body),
            b: JointBody::load(systems, poses, b_body),
            a_body,
            b_body,
            la: load_vec3(scene, base + SCENE_JOINT_LA),
            lb: load_vec3(scene, base + SCENE_JOINT_LB),
            dref: load_vec3(scene, base + SCENE_JOINT_DREF),
            q_ref: load_quat(scene, base + SCENE_JOINT_QREF),
            kind,
            ax_a: load_vec3(scene, base + SCENE_JOINT_AX_A),
            ax_b: load_vec3(scene, base + SCENE_JOINT_AX_B),
            ref_val: scene.load(base + SCENE_JOINT_REF),
            lim_lo: scene.load(base + SCENE_JOINT_LIM_LO),
            lim_hi: scene.load(base + SCENE_JOINT_LIM_HI),
            limit_dual: scene.load(base + SCENE_JOINT_LIMIT_DUAL),
            spring_stiffness: scene.load(base + SCENE_JOINT_SPRING_STIFFNESS),
            spring_damping: scene.load(base + SCENE_JOINT_SPRING_DAMPING),
            spring_model: scene.load(base + SCENE_JOINT_SPRING_MODEL) as u32,
            inv_mass_a: systems.load(a_body * MULTI_SYSTEM_WORDS + INV_MASS_WORD),
            inv_mass_b: systems.load(b_body * MULTI_SYSTEM_WORDS + INV_MASS_WORD),
            bx_a: load_vec3(scene, base + SCENE_JOINT_BX_A),
            bx_b: load_vec3(scene, base + SCENE_JOINT_BX_B),
            susp_freq: scene.load(base + SCENE_JOINT_SUSP_FREQ),
            susp_damping: scene.load(base + SCENE_JOINT_SUSP_DAMPING),
            six: SixAxes {
                lin_code: [
                    scene.load(base + SCENE_JOINT_SIX_LIN_CODE) as u32,
                    scene.load(base + SCENE_JOINT_SIX_LIN_CODE + 1) as u32,
                    scene.load(base + SCENE_JOINT_SIX_LIN_CODE + 2) as u32,
                ],
                lin_min: load_vec3(scene, base + SCENE_JOINT_SIX_LIN_MIN),
                lin_max: load_vec3(scene, base + SCENE_JOINT_SIX_LIN_MAX),
                ang_code: [
                    scene.load(base + SCENE_JOINT_SIX_ANG_CODE) as u32,
                    scene.load(base + SCENE_JOINT_SIX_ANG_CODE + 1) as u32,
                    scene.load(base + SCENE_JOINT_SIX_ANG_CODE + 2) as u32,
                ],
                ang_min: load_vec3(scene, base + SCENE_JOINT_SIX_ANG_MIN),
                ang_max: load_vec3(scene, base + SCENE_JOINT_SIX_ANG_MAX),
                sacc: [
                    scene.load(base + SCENE_JOINT_SACC),
                    scene.load(base + SCENE_JOINT_SACC + 1),
                    scene.load(base + SCENE_JOINT_SACC + 2),
                    scene.load(base + SCENE_JOINT_SACC + 3),
                    scene.load(base + SCENE_JOINT_SACC + 4),
                    scene.load(base + SCENE_JOINT_SACC + 5),
                ],
            },
            gear,
        }
    }

    /// World slide/hinge axis from body A's live orientation (CPU `wa`).
    // qual:allow(test_quality, untested) reason: "shader helper; device joint parity tests run the generated WGSL"
    #[inline(always)]
    fn world_axis_a(&self) -> [f32; 3] {
        normalize_or(quat_apply(self.a.q, self.ax_a), [0.0, 0.0, 1.0])
    }

    /// World slide/hinge axis from body A's step-start orientation.
    // qual:allow(test_quality, untested) reason: "shader helper; device joint parity tests run the generated WGSL"
    #[inline(always)]
    fn world_axis_a0(&self) -> [f32; 3] {
        normalize_or(quat_apply(self.a.q0, self.ax_a), [0.0, 0.0, 1.0])
    }

    /// Rotate both bodies' anchors in the live and step-start frames once.
    ///
    /// Fixed joints also carry the assembly anchor offset, so the two offsets
    /// are folded here instead of recomputed per row domain.
    #[inline(always)]
    fn frames(&self) -> JointFrames {
        // qual:allow(dry, fragment) reason: "live and step-start anchors are the same rotation twice; naming each would hide the pairing"
        let ra = quat_apply(self.a.q, self.la);
        let rb = quat_apply(self.b.q, self.lb);
        let ra0 = quat_apply(self.a.q0, self.la);
        let rb0 = quat_apply(self.b.q0, self.lb);
        let dra = quat_apply(self.a.q, self.dref);
        let dra0 = quat_apply(self.a.q0, self.dref);
        let zero = [0.0; LINEAR_DOFS as usize];
        JointFrames {
            ra,
            rb,
            ra0,
            rb0,
            dra,
            dra0,
            offset: if self.is_fixed() { dra } else { zero },
            offset0: if self.is_fixed() { dra0 } else { zero },
        }
    }

    // qual:allow(test_quality, untested) reason: "Ball/Fixed/Revolute/Prismatic linear rows are compared with the real CPU dual_update in the device joint oracle"
    // qual:allow(complexity, max_cognitive=32) reason: "one branch per linear joint family (anchor, slider/wheel tangent, rod/rope, wheel spring) mirrors the CPU match"
    // qual:allow(complexity, max_cyclomatic=21) reason: "each family's guard is a branch of the same CPU match"
    // qual:allow(complexity, max_function_lines=149) reason: "the families share the lam/pen load-store prologue; splitting would duplicate it"
    #[inline(always)]
    fn update_linear(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        frames: &JointFrames,
    ) {
        let mut lam = load_vec3(scene, base + SCENE_JOINT_LAM_L);
        let mut pen = load_vec3(scene, base + SCENE_JOINT_PEN_L);
        if self.kind == JOINT_KIND_SPRING {
            // Fixed-penalty spring: no dual state (CPU `Spring`).
            return;
        }
        if self.kind == JOINT_KIND_MOTOR {
            // No dual state: the free drive is a host-side impulse.
            return;
        }
        if self.kind == JOINT_KIND_DISTANCE || self.kind == JOINT_KIND_ROPE {
            let live = [
                self.a.side.pos[0] + frames.ra[0] - self.b.side.pos[0] - frames.rb[0],
                self.a.side.pos[1] + frames.ra[1] - self.b.side.pos[1] - frames.rb[1],
                self.a.side.pos[2] + frames.ra[2] - self.b.side.pos[2] - frames.rb[2],
            ];
            let initial = [
                self.a.side.pos0[0] + frames.ra0[0] - self.b.side.pos0[0] - frames.rb0[0],
                self.a.side.pos0[1] + frames.ra0[1] - self.b.side.pos0[1] - frames.rb0[1],
                self.a.side.pos0[2] + frames.ra0[2] - self.b.side.pos0[2] - frames.rb0[2],
            ];
            let len = length3(live[0], live[1], live[2]);
            let len0 = length3(initial[0], initial[1], initial[2]);
            if self.kind == JOINT_KIND_ROPE && len <= self.ref_val {
                // Slack rope carries no compression memory (CPU zeroes lam).
                scene.store(base + SCENE_JOINT_LAM_L, 0.0);
                return;
            }
            let c = (len - self.ref_val) - ALPHA * (len0 - self.ref_val);
            if abs(c) >= C_EPS {
                if self.kind == JOINT_KIND_ROPE {
                    lam[0] = (lam[0] + pen[0] * c).max(0.0);
                    pen[0] = (pen[0] + DUAL_BETA * abs(c)).min(LIMIT_PEN_MAX);
                } else {
                    lam[0] += pen[0] * c;
                    pen[0] = (pen[0] + DUAL_BETA * abs(c)).min(PENALTY_MAX);
                }
            }
            scene.store(base + SCENE_JOINT_LAM_L, lam[0]);
            scene.store(base + SCENE_JOINT_PEN_L, pen[0]);
            return;
        }
        if self.kind == JOINT_KIND_PRISMATIC || self.kind == JOINT_KIND_WHEEL {
            // Two rows perpendicular to the live axis (CPU `Prismatic | Wheel`).
            let wa = self.world_axis_a();
            let basis = tangent_basis(wa);
            let mut lane = 0u32;
            while lane < 2 {
                let ax = if lane == 0 { basis[0] } else { basis[1] };
                // Anchor delta, not centre delta: the rows constrain the
                // joint anchors (CPU `live`/`c0v` are `pa - pb`).
                let c = dot3(
                    ax[0],
                    ax[1],
                    ax[2],
                    self.a.side.pos[0] + frames.ra[0]
                        - self.b.side.pos[0]
                        - frames.rb[0]
                        - ALPHA
                            * (self.a.side.pos0[0] + frames.ra0[0]
                                - self.b.side.pos0[0]
                                - frames.rb0[0]),
                    self.a.side.pos[1] + frames.ra[1]
                        - self.b.side.pos[1]
                        - frames.rb[1]
                        - ALPHA
                            * (self.a.side.pos0[1] + frames.ra0[1]
                                - self.b.side.pos0[1]
                                - frames.rb0[1]),
                    self.a.side.pos[2] + frames.ra[2]
                        - self.b.side.pos[2]
                        - frames.rb[2]
                        - ALPHA
                            * (self.a.side.pos0[2] + frames.ra0[2]
                                - self.b.side.pos0[2]
                                - frames.rb0[2]),
                );
                let i = lane as usize;
                if abs(c) >= C_EPS {
                    lam[i] += pen[i] * c;
                    pen[i] = (pen[i] + DUAL_BETA * abs(c)).min(PENALTY_MAX);
                }
                scene.store(base + SCENE_JOINT_LAM_L + lane, lam[i]);
                scene.store(base + SCENE_JOINT_PEN_L + lane, pen[i]);
                lane += 1;
            }
            if self.kind == JOINT_KIND_PRISMATIC {
                return;
            }
            // Wheel rigid-slide degrade: slot 2 carries the equality row when
            // the suspension frequency is zero (CPU `Wheel`).
            if self.susp_freq <= 0.0 {
                let wa = self.world_axis_a();
                let ra = quat_apply(self.a.q, self.la);
                let rb = quat_apply(self.b.q, self.lb);
                let s = dot3(
                    wa[0],
                    wa[1],
                    wa[2],
                    self.b.side.pos[0] + rb[0] - self.a.side.pos[0] - ra[0],
                    self.b.side.pos[1] + rb[1] - self.a.side.pos[1] - ra[1],
                    self.b.side.pos[2] + rb[2] - self.a.side.pos[2] - ra[2],
                ) - self.ref_val;
                let wa0 = self.world_axis_a0();
                let ra0 = quat_apply(self.a.q0, self.la);
                let rb0 = quat_apply(self.b.q0, self.lb);
                let s0 = dot3(
                    wa0[0],
                    wa0[1],
                    wa0[2],
                    self.b.side.pos0[0] + rb0[0] - self.a.side.pos0[0] - ra0[0],
                    self.b.side.pos0[1] + rb0[1] - self.a.side.pos0[1] - ra0[1],
                    self.b.side.pos0[2] + rb0[2] - self.a.side.pos0[2] - ra0[2],
                ) - self.ref_val;
                let c = s - ALPHA * s0;
                if abs(c) >= C_EPS {
                    lam[2] += pen[2] * c;
                    pen[2] = (pen[2] + DUAL_BETA * abs(c)).min(LIMIT_PEN_MAX);
                }
                scene.store(base + SCENE_JOINT_LAM_L + 2, lam[2]);
                scene.store(base + SCENE_JOINT_PEN_L + 2, pen[2]);
            }
            return;
        }
        if self.kind == JOINT_KIND_SIXDOF {
            // Per-axis duals are owned by `update_sixdof`; the anchor rows do
            // not apply.
            return;
        }
        let mut lane = 0u32;
        while lane < LINEAR_DOFS {
            let i = lane as usize;
            let live = self.a.side.pos[i] + frames.ra[i] - self.b.side.pos[i] - frames.rb[i];
            let initial = self.a.side.pos0[i] + frames.ra0[i] - self.b.side.pos0[i] - frames.rb0[i];
            let c = if self.is_fixed() {
                live + frames.dra[i] - ALPHA * (initial + frames.dra0[i])
            } else {
                live - ALPHA * initial
            };
            if abs(c) >= C_EPS {
                lam[i] += pen[i] * c;
                pen[i] = (pen[i] + DUAL_BETA * abs(c)).min(PENALTY_MAX);
            }
            scene.store(base + SCENE_JOINT_LAM_L + lane, lam[i]);
            scene.store(base + SCENE_JOINT_PEN_L + lane, pen[i]);
            lane += 1;
        }
    }

    // qual:allow(test_quality, untested) reason: "Fixed angular rows are compared with the real CPU dual_update in the device joint oracle"
    #[inline(always)]
    fn update_fixed_angular(&self, scene: &Storage<f32, 0, 7, ReadWrite>, base: u32) {
        // qual:allow(dry, fragment) reason: "dual and primal paths deliberately evaluate the same relative quaternion sequence"
        if !self.is_fixed() {
            return;
        }
        let conj_a = [-self.a.q[0], -self.a.q[1], -self.a.q[2], self.a.q[3]];
        let conj_a0 = [-self.a.q0[0], -self.a.q0[1], -self.a.q0[2], self.a.q0[3]];
        let qrel = quat_mul(conj_a, self.b.q);
        let qrel0 = quat_mul(conj_a0, self.b.q0);
        let diff = quat_diff(qrel, self.q_ref);
        let diff0 = quat_diff(qrel0, self.q_ref);
        let mut lam = load_vec3(scene, base + SCENE_JOINT_LAM_A);
        let mut pen = load_vec3(scene, base + SCENE_JOINT_PEN_A);
        let mut lane = 0u32;
        while lane < LINEAR_DOFS {
            let i = lane as usize;
            let c = diff[i] - ALPHA * diff0[i];
            if abs(c) >= C_EPS {
                lam[i] += pen[i] * c;
                pen[i] = (pen[i] + JOINT_DUAL_BETA_ANG * abs(c)).min(PENALTY_MAX);
            }
            scene.store(base + SCENE_JOINT_LAM_A + lane, lam[i]);
            scene.store(base + SCENE_JOINT_PEN_A + lane, pen[i]);
            lane += 1;
        }
    }

    /// Hinge/slide angular equality rows: two rows in the plane
    /// perpendicular to A's step-start axis (CPU `Revolute | Prismatic`).
    // qual:allow(test_quality, untested) reason: "Revolute/Prismatic angular rows are compared with the real CPU dual_update in the device joint oracle"
    // qual:allow(dry, fragment) reason: "the live and step-start dot products are the C and C0 of one row; naming a helper for each would obscure the sign"
    #[inline(always)]
    fn update_tangent_angular(&self, scene: &Storage<f32, 0, 7, ReadWrite>, base: u32) {
        let (axis_a, axis_b) =
            if self.kind == JOINT_KIND_REVOLUTE || self.kind == JOINT_KIND_PRISMATIC {
                (self.ax_a, self.ax_b)
            } else if self.kind == JOINT_KIND_WHEEL {
                (self.bx_a, self.bx_b)
            } else {
                return;
            };
        let axa = quat_apply(self.a.q, axis_a);
        let axb = quat_apply(self.b.q, axis_b);
        let axa0 = quat_apply(self.a.q0, axis_a);
        let axb0 = quat_apply(self.b.q0, axis_b);
        let basis = tangent_basis(axa0);
        let mut lam = load_vec3(scene, base + SCENE_JOINT_LAM_A);
        let mut pen = load_vec3(scene, base + SCENE_JOINT_PEN_A);
        let mut lane = 0u32;
        while lane < 2 {
            let t = if lane == 0 { basis[0] } else { basis[1] };
            let c = dot3(
                t[0],
                t[1],
                t[2],
                axa[0] - axb[0],
                axa[1] - axb[1],
                axa[2] - axb[2],
            ) - ALPHA
                * dot3(
                    t[0],
                    t[1],
                    t[2],
                    axa0[0] - axb0[0],
                    axa0[1] - axb0[1],
                    axa0[2] - axb0[2],
                );
            if abs(c) >= C_EPS {
                let i = lane as usize;
                let f = pen[i] * c + lam[i];
                lam[i] = f;
                pen[i] = (pen[i] + JOINT_DUAL_BETA_ANG * abs(c)).min(PENALTY_MAX);
            }
            let i = lane as usize;
            scene.store(base + SCENE_JOINT_LAM_A + lane, lam[i]);
            scene.store(base + SCENE_JOINT_PEN_A + lane, pen[i]);
            lane += 1;
        }
    }

    /// One-sided limit accumulator (CPU `acc_lim` for a hinge, `lim_dual`
    /// for a slider): clamped one-sided, penalty ramp capped at
    /// [`LIMIT_PEN_MAX`], zeroed while the window is clear.
    // qual:allow(test_quality, untested) reason: "limit rows are compared with the real CPU dual_update in the device joint oracle"
    // qual:allow(complexity, max_cognitive=26) reason: "hinge and slider limit branches mirror the two CPU accumulators (acc_lim / lim_dual) side by side"
    #[inline(always)]
    fn update_limit(&self, scene: &Storage<f32, 0, 7, ReadWrite>, base: u32) {
        if !self.has_limit() {
            return;
        }
        if self.kind == JOINT_KIND_REVOLUTE {
            let angle = wrap_pi(hinge_twist(self.a.q, self.b.q, self.ax_a) - self.ref_val);
            let state = warm_limit_state(
                angle,
                self.lim_lo,
                self.lim_hi,
                LIMIT_SLOP_ANG,
                self.limit_dual,
            );
            if state == 0 {
                scene.store(base + SCENE_JOINT_LIMIT_DUAL, 0.0);
                return;
            }
            let lower = state == 1;
            let initial = wrap_pi(hinge_twist(self.a.q0, self.b.q0, self.ax_a) - self.ref_val);
            let bound = if lower { self.lim_lo } else { self.lim_hi };
            let c = regularized_limit(angle, initial, bound, lower);
            if abs(c) >= C_EPS {
                let pen = scene.load(base + SCENE_JOINT_PEN_A + 2);
                let f = pen * c + self.limit_dual;
                let dual = if lower { f.min(0.0) } else { f.max(0.0) };
                scene.store(base + SCENE_JOINT_LIMIT_DUAL, dual);
                scene.store(
                    base + SCENE_JOINT_PEN_A + 2,
                    (pen + JOINT_DUAL_BETA_ANG * abs(c)).min(LIMIT_PEN_MAX),
                );
            }
        } else if self.kind == JOINT_KIND_PRISMATIC {
            let wa = self.world_axis_a();
            let ra = quat_apply(self.a.q, self.la);
            let rb = quat_apply(self.b.q, self.lb);
            let s = dot3(
                wa[0],
                wa[1],
                wa[2],
                self.b.side.pos[0] + rb[0] - self.a.side.pos[0] - ra[0],
                self.b.side.pos[1] + rb[1] - self.a.side.pos[1] - ra[1],
                self.b.side.pos[2] + rb[2] - self.a.side.pos[2] - ra[2],
            ) - self.ref_val;
            let state =
                warm_limit_state(s, self.lim_lo, self.lim_hi, LIMIT_SLOP_LIN, self.limit_dual);
            if state == 0 {
                scene.store(base + SCENE_JOINT_LIMIT_DUAL, 0.0);
                return;
            }
            let lower = state == 1;
            let axis0 = self.world_axis_a0();
            let ra0 = quat_apply(self.a.q0, self.la);
            let rb0 = quat_apply(self.b.q0, self.lb);
            let initial = dot3(
                axis0[0],
                axis0[1],
                axis0[2],
                self.b.side.pos0[0] + rb0[0] - self.a.side.pos0[0] - ra0[0],
                self.b.side.pos0[1] + rb0[1] - self.a.side.pos0[1] - ra0[1],
                self.b.side.pos0[2] + rb0[2] - self.a.side.pos0[2] - ra0[2],
            ) - self.ref_val;
            let bound = if lower { self.lim_lo } else { self.lim_hi };
            let c = regularized_limit(s, initial, bound, lower);
            if abs(c) >= C_EPS {
                let pen = scene.load(base + SCENE_JOINT_PEN_L + 2);
                let f_raw = pen * c + self.limit_dual;
                let dual = if lower {
                    f_raw.min(0.0)
                } else {
                    f_raw.max(0.0)
                };
                scene.store(base + SCENE_JOINT_LIMIT_DUAL, dual);
                scene.store(
                    base + SCENE_JOINT_PEN_L + 2,
                    (pen + DUAL_BETA * abs(c)).min(LIMIT_PEN_MAX),
                );
            }
        }
    }

    /// SixDof duals: locked axes accumulate in `lam_l`/`lam_a`, limited axes
    /// commit into the dual-owned `sacc` slots (zeroed when clear), penalties
    /// capped at [`LIMIT_PEN_MAX`] for limited and [`PENALTY_MAX`] for locked
    /// (CPU `SixDof`).
    // qual:allow(test_quality, untested) reason: "shader helper; the committed six-DOF device dual oracle compares it with the real CPU dual_update"
    // qual:allow(complexity, max_cognitive=59) reason: "six axes (linear and angular) each branch free/locked/limited like the CPU match"
    // qual:allow(complexity, max_nesting_depth=6) reason: "axis -> code -> limit state -> bound is the physical nesting of one SixDof update"
    // qual:allow(complexity, max_function_lines=114) reason: "the linear and angular halves mirror the CPU's two matches and share the frame helpers"
    #[inline(always)]
    fn update_sixdof(&self, scene: &Storage<f32, 0, 7, ReadWrite>, base: u32) {
        if self.kind != JOINT_KIND_SIXDOF {
            return;
        }
        let mut lam = load_vec3(scene, base + SCENE_JOINT_LAM_L);
        let mut pen = load_vec3(scene, base + SCENE_JOINT_PEN_L);
        let mut i = 0usize;
        while i < LINEAR_DOFS as usize {
            let e = unit_axis(i);
            let dir = normalize_or(quat_apply(self.a.q, e), e);
            let ra = quat_apply(self.a.q, self.la);
            let rb = quat_apply(self.b.q, self.lb);
            let d = quat_apply(self.a.q, self.dref);
            let evec = [
                self.b.side.pos[0] + rb[0] - self.a.side.pos[0] - ra[0] - d[0],
                self.b.side.pos[1] + rb[1] - self.a.side.pos[1] - ra[1] - d[1],
                self.b.side.pos[2] + rb[2] - self.a.side.pos[2] - ra[2] - d[2],
            ];
            let sep = dot3(dir[0], dir[1], dir[2], evec[0], evec[1], evec[2]);
            if self.six.lin_code[i] == SIX_AXIS_LOCKED {
                if abs(sep) >= C_EPS {
                    lam[i] += pen[i] * sep;
                    pen[i] = (pen[i] + DUAL_BETA * abs(sep)).min(PENALTY_MAX);
                    scene.store(base + SCENE_JOINT_LAM_L + i as u32, lam[i]);
                    scene.store(base + SCENE_JOINT_PEN_L + i as u32, pen[i]);
                }
            } else if self.six.lin_code[i] == SIX_AXIS_LIMITED {
                let state = warm_limit_state(
                    sep,
                    self.six.lin_min[i],
                    self.six.lin_max[i],
                    LIMIT_SLOP_LIN,
                    self.six.sacc[i],
                );
                if state == 0 {
                    scene.store(base + SCENE_JOINT_SACC + i as u32, 0.0);
                } else {
                    let lower = state == 1;
                    let axis0 = normalize_or(quat_apply(self.a.q0, e), e);
                    let ra0 = quat_apply(self.a.q0, self.la);
                    let rb0 = quat_apply(self.b.q0, self.lb);
                    let d0 = quat_apply(self.a.q0, self.dref);
                    let initial = dot3(
                        axis0[0],
                        axis0[1],
                        axis0[2],
                        self.b.side.pos0[0] + rb0[0] - self.a.side.pos0[0] - ra0[0] - d0[0],
                        self.b.side.pos0[1] + rb0[1] - self.a.side.pos0[1] - ra0[1] - d0[1],
                        self.b.side.pos0[2] + rb0[2] - self.a.side.pos0[2] - ra0[2] - d0[2],
                    );
                    let bound = if lower {
                        self.six.lin_min[i]
                    } else {
                        self.six.lin_max[i]
                    };
                    let c = regularized_limit(sep, initial, bound, lower);
                    if abs(c) >= C_EPS {
                        let f = pen[i] * c + self.six.sacc[i];
                        let dual = if lower { f.min(0.0) } else { f.max(0.0) };
                        scene.store(base + SCENE_JOINT_SACC + i as u32, dual);
                        pen[i] = (pen[i] + DUAL_BETA * abs(c)).min(LIMIT_PEN_MAX);
                        scene.store(base + SCENE_JOINT_PEN_L + i as u32, pen[i]);
                    }
                }
            }
            i += 1;
        }
        let mut lam_a = load_vec3(scene, base + SCENE_JOINT_LAM_A);
        let mut pen_a = load_vec3(scene, base + SCENE_JOINT_PEN_A);
        let conj_a = [-self.a.q[0], -self.a.q[1], -self.a.q[2], self.a.q[3]];
        let diff = quat_diff(quat_mul(conj_a, self.b.q), self.q_ref);
        let mut i = 0usize;
        while i < LINEAR_DOFS as usize {
            let e = unit_axis(i);
            if self.six.ang_code[i] == SIX_AXIS_LOCKED {
                let c = dot3(diff[0], diff[1], diff[2], e[0], e[1], e[2]);
                if abs(c) >= C_EPS {
                    lam_a[i] += pen_a[i] * c;
                    pen_a[i] = (pen_a[i] + JOINT_DUAL_BETA_ANG * abs(c)).min(PENALTY_MAX);
                    scene.store(base + SCENE_JOINT_LAM_A + i as u32, lam_a[i]);
                    scene.store(base + SCENE_JOINT_PEN_A + i as u32, pen_a[i]);
                }
            } else if self.six.ang_code[i] == SIX_AXIS_LIMITED {
                let travel = hinge_twist(self.a.q, self.b.q, e) - quat_twist(self.q_ref, e);
                let state = warm_limit_state(
                    travel,
                    self.six.ang_min[i],
                    self.six.ang_max[i],
                    LIMIT_SLOP_ANG,
                    self.six.sacc[LINEAR_DOFS as usize + i],
                );
                if state == 0 {
                    scene.store(base + SCENE_JOINT_SACC + LINEAR_DOFS + i as u32, 0.0);
                } else {
                    let lower = state == 1;
                    let initial = hinge_twist(self.a.q0, self.b.q0, e) - quat_twist(self.q_ref, e);
                    let bound = if lower {
                        self.six.ang_min[i]
                    } else {
                        self.six.ang_max[i]
                    };
                    let c = regularized_limit(travel, initial, bound, lower);
                    if abs(c) >= C_EPS {
                        let f = pen_a[i] * c + self.six.sacc[LINEAR_DOFS as usize + i];
                        let dual = if lower { f.min(0.0) } else { f.max(0.0) };
                        scene.store(base + SCENE_JOINT_SACC + LINEAR_DOFS + i as u32, dual);
                        pen_a[i] = (pen_a[i] + JOINT_DUAL_BETA_ANG * abs(c)).min(LIMIT_PEN_MAX);
                        scene.store(base + SCENE_JOINT_PEN_A + i as u32, pen_a[i]);
                    }
                }
            }
            i += 1;
        }
    }

    /// Every dual domain of one joint record.
    // qual:allow(test_quality, untested) reason: "shader helper; the device joint dual oracle covers every domain it dispatches"
    #[inline(always)]
    fn update_all(&self, scene: &Storage<f32, 0, 7, ReadWrite>, base: u32, frames: &JointFrames) {
        if self.kind == JOINT_KIND_GEAR {
            // The shared gear row owns lam_l[0]/pen_l[0] and reads the
            // coordinated records; the per-joint domains do not apply.
            let c = self.gear.a.coord + self.gear.ratio * self.gear.b.coord - self.ref_val;
            if abs(c) >= C_EPS {
                let lam = scene.load(base + SCENE_JOINT_LAM_L);
                let pen = scene.load(base + SCENE_JOINT_PEN_L);
                scene.store(base + SCENE_JOINT_LAM_L, lam + pen * c);
                scene.store(
                    base + SCENE_JOINT_PEN_L,
                    (pen + DUAL_BETA * abs(c)).min(LIMIT_PEN_MAX),
                );
            }
            return;
        }
        self.update_linear(scene, base, frames);
        self.update_fixed_angular(scene, base);
        self.update_tangent_angular(scene, base);
        self.update_limit(scene, base);
        self.update_sixdof(scene, base);
    }

    /// One gear side on the body it owns: the shared row scaled by the side's
    /// coefficient (CPU gear stamp, linear sign `-1` on side A and `+1` on
    /// side B, angular gradient `-axis` on A and `+axis` on B).
    #[inline(always)]
    fn stamp_gear_side(
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
        stamp: GearStamp,
    ) {
        let pen_c = stamp.pen * stamp.coef * stamp.coef;
        let f_c = stamp.force * stamp.coef;
        if stamp.side.angular != 0 {
            if index == stamp.side.a {
                stamp_angular(
                    h,
                    b,
                    [
                        -stamp.side.axis[0],
                        -stamp.side.axis[1],
                        -stamp.side.axis[2],
                    ],
                    pen_c,
                    f_c,
                );
            } else if index == stamp.side.b {
                stamp_angular(h, b, stamp.side.axis, pen_c, f_c);
            }
        } else if index == stamp.side.a {
            stamp_contact_row(h, b, stamp.side.axis, stamp.side.ra, -1.0, pen_c, f_c);
        } else if index == stamp.side.b {
            stamp_contact_row(h, b, stamp.side.axis, stamp.side.rb, 1.0, pen_c, f_c);
        }
    }

    // qual:allow(test_quality, untested) reason: "device joint primal/dual parity is exercised by the fused Ball/Fixed scene test"
    // qual:allow(srp, max_parameters=7) reason: "row assembly needs the packed scene, joint base, solving body, shared matrix/residual, precomputed frames and the timestep of the wheel spring"
    // qual:allow(complexity, max_function_lines=267) reason: "anchor rows for ball/hinge/weld, the tangent rows of a slider/wheel, the wheel spring, the rod/rope row and the six-DOF axes share one frame setup"
    // qual:allow(complexity, max_cognitive=79) reason: "one branch per linear joint family mirrors the CPU match"
    // qual:allow(complexity, max_cyclomatic=34) reason: "each family's guards are the branches of the same CPU match"
    // qual:allow(complexity, max_nesting_depth=5) reason: "family -> axis -> side is the physical nesting of one row stamp"
    #[allow(clippy::too_many_arguments)]
    fn stamp_linear_rows(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
        frames: &JointFrames,
        dt: f32,
    ) -> [f32; 3] {
        let lam = load_vec3(scene, base + SCENE_JOINT_LAM_L);
        let pen = load_vec3(scene, base + SCENE_JOINT_PEN_L);
        let mut fl = [0.0f32; LINEAR_DOFS as usize];
        if self.kind == JOINT_KIND_DISTANCE || self.kind == JOINT_KIND_ROPE {
            let live = [
                self.a.side.pos[0] + frames.ra[0] - self.b.side.pos[0] - frames.rb[0],
                self.a.side.pos[1] + frames.ra[1] - self.b.side.pos[1] - frames.rb[1],
                self.a.side.pos[2] + frames.ra[2] - self.b.side.pos[2] - frames.rb[2],
            ];
            let initial = [
                self.a.side.pos0[0] + frames.ra0[0] - self.b.side.pos0[0] - frames.rb0[0],
                self.a.side.pos0[1] + frames.ra0[1] - self.b.side.pos0[1] - frames.rb0[1],
                self.a.side.pos0[2] + frames.ra0[2] - self.b.side.pos0[2] - frames.rb0[2],
            ];
            let len = length3(live[0], live[1], live[2]);
            let len0 = length3(initial[0], initial[1], initial[2]);
            // A slack rope never pushes (CPU gates the row on `len > max`).
            if self.kind == JOINT_KIND_ROPE && len <= self.ref_val {
                return fl;
            }
            let dir = if len > VEC_EPS {
                [live[0] / len, live[1] / len, live[2] / len]
            } else {
                [0.0, 1.0, 0.0]
            };
            let c = (len - self.ref_val) - ALPHA * (len0 - self.ref_val);
            let f = pen[0] * c + lam[0];
            if row_live(c, f) {
                let (sign, r_side) = if self.a_body == index {
                    (1.0, frames.ra)
                } else {
                    (-1.0, frames.rb)
                };
                stamp_contact_row(h, b, dir, r_side, sign, pen[0], f);
                fl[0] = dir[0] * f;
                fl[1] = dir[1] * f;
                fl[2] = dir[2] * f;
            }
            return fl;
        }
        if self.kind == JOINT_KIND_PRISMATIC || self.kind == JOINT_KIND_WHEEL {
            // Two rows perpendicular to the live axis; the axis itself is
            // free. A slider uses the live slide axis, a wheel the suspension
            // axis. C is the projection of the anchor delta (CPU
            // `Prismatic | Wheel`).
            let basis = tangent_basis(self.world_axis_a());
            let mut lane = 0u32;
            while lane < 2 {
                let i = lane as usize;
                let ax = if lane == 0 { basis[0] } else { basis[1] };
                // Anchor delta, not centre delta.
                let c = dot3(
                    ax[0],
                    ax[1],
                    ax[2],
                    self.a.side.pos[0] + frames.ra[0]
                        - self.b.side.pos[0]
                        - frames.rb[0]
                        - ALPHA
                            * (self.a.side.pos0[0] + frames.ra0[0]
                                - self.b.side.pos0[0]
                                - frames.rb0[0]),
                    self.a.side.pos[1] + frames.ra[1]
                        - self.b.side.pos[1]
                        - frames.rb[1]
                        - ALPHA
                            * (self.a.side.pos0[1] + frames.ra0[1]
                                - self.b.side.pos0[1]
                                - frames.rb0[1]),
                    self.a.side.pos[2] + frames.ra[2]
                        - self.b.side.pos[2]
                        - frames.rb[2]
                        - ALPHA
                            * (self.a.side.pos0[2] + frames.ra0[2]
                                - self.b.side.pos0[2]
                                - frames.rb0[2]),
                );
                let f = pen[i] * c + lam[i];
                if row_live(c, f) {
                    fl[0] += ax[0] * f;
                    fl[1] += ax[1] * f;
                    fl[2] += ax[2] * f;
                    let (sign, r_side) = if self.a_body == index {
                        (1.0, frames.ra)
                    } else {
                        (-1.0, frames.rb)
                    };
                    stamp_contact_row(h, b, ax, r_side, sign, pen[i], f);
                }
                lane += 1;
            }
            if self.kind == JOINT_KIND_PRISMATIC {
                return fl;
            }
            // Wheel suspension: position-level spring along the suspension
            // axis (fixed penalty from frequency/damping), or a rigid
            // equality row when the frequency is zero (CPU `Wheel`).
            let wa = self.world_axis_a();
            let ra = quat_apply(self.a.q, self.la);
            let rb = quat_apply(self.b.q, self.lb);
            let s = dot3(
                wa[0],
                wa[1],
                wa[2],
                self.b.side.pos[0] + rb[0] - self.a.side.pos[0] - ra[0],
                self.b.side.pos[1] + rb[1] - self.a.side.pos[1] - ra[1],
                self.b.side.pos[2] + rb[2] - self.a.side.pos[2] - ra[2],
            ) - self.ref_val;
            let wa0 = self.world_axis_a0();
            let ra0 = quat_apply(self.a.q0, self.la);
            let rb0 = quat_apply(self.b.q0, self.lb);
            let s0 = dot3(
                wa0[0],
                wa0[1],
                wa0[2],
                self.b.side.pos0[0] + rb0[0] - self.a.side.pos0[0] - ra0[0],
                self.b.side.pos0[1] + rb0[1] - self.a.side.pos0[1] - ra0[1],
                self.b.side.pos0[2] + rb0[2] - self.a.side.pos0[2] - ra0[2],
            ) - self.ref_val;
            // C = (B-A)·axis: gradients flip vs anchor rows.
            let (sign, r_side) = if self.a_body == index {
                (-1.0, ra)
            } else {
                (1.0, rb)
            };
            if self.susp_freq > 0.0 {
                let m = if self.inv_mass_a + self.inv_mass_b > VEC_EPS {
                    1.0 / (self.inv_mass_a + self.inv_mass_b)
                } else {
                    0.0
                };
                if m > 0.0 {
                    let omega = TAU * self.susp_freq;
                    let stiff = m * omega * omega;
                    let dampc = 2.0 * m * self.susp_damping * omega;
                    let f = stiff * s + dampc * (s - s0) / dt;
                    stamp_contact_row(h, b, wa, r_side, sign, stiff, f);
                }
            } else {
                let c = s - ALPHA * s0;
                let f = pen[2] * c + lam[2];
                if row_live(c, f) {
                    stamp_contact_row(h, b, wa, r_side, sign, pen[2], f);
                }
            }
            return fl;
        }
        if self.kind == JOINT_KIND_MOTOR {
            // No position rows: the free drive is a host-side impulse.
            return fl;
        }
        if self.kind == JOINT_KIND_SIXDOF {
            // Per-axis rows in body A's live assembly frame (CPU `SixDof`).
            let mut i = 0usize;
            while i < LINEAR_DOFS as usize {
                let e = unit_axis(i);
                let dir = normalize_or(quat_apply(self.a.q, e), e);
                let code = self.six.lin_code[i];
                if code == SIX_AXIS_LOCKED || code == SIX_AXIS_LIMITED {
                    let d = quat_apply(self.a.q, self.dref);
                    let evec = [
                        self.b.side.pos[0] + frames.rb[0]
                            - self.a.side.pos[0]
                            - frames.ra[0]
                            - d[0],
                        self.b.side.pos[1] + frames.rb[1]
                            - self.a.side.pos[1]
                            - frames.ra[1]
                            - d[1],
                        self.b.side.pos[2] + frames.rb[2]
                            - self.a.side.pos[2]
                            - frames.ra[2]
                            - d[2],
                    ];
                    let sep = dot3(dir[0], dir[1], dir[2], evec[0], evec[1], evec[2]);
                    let mut c = sep;
                    let mut force = pen[i] * sep + lam[i];
                    let live;
                    if code == SIX_AXIS_LIMITED {
                        let state = warm_limit_state(
                            sep,
                            self.six.lin_min[i],
                            self.six.lin_max[i],
                            LIMIT_SLOP_LIN,
                            self.six.sacc[i],
                        );
                        if state == 0 {
                            i += 1;
                            continue;
                        }
                        let lower = state == 1;
                        let axis0 = normalize_or(quat_apply(self.a.q0, e), e);
                        let d0 = quat_apply(self.a.q0, self.dref);
                        let initial = dot3(
                            axis0[0],
                            axis0[1],
                            axis0[2],
                            self.b.side.pos0[0] + frames.rb0[0]
                                - self.a.side.pos0[0]
                                - frames.ra0[0]
                                - d0[0],
                            self.b.side.pos0[1] + frames.rb0[1]
                                - self.a.side.pos0[1]
                                - frames.ra0[1]
                                - d0[1],
                            self.b.side.pos0[2] + frames.rb0[2]
                                - self.a.side.pos0[2]
                                - frames.ra0[2]
                                - d0[2],
                        );
                        let bound = if lower {
                            self.six.lin_min[i]
                        } else {
                            self.six.lin_max[i]
                        };
                        c = regularized_limit(sep, initial, bound, lower);
                        let f_raw = pen[i] * c + self.six.sacc[i];
                        force = if lower {
                            f_raw.min(0.0)
                        } else {
                            f_raw.max(0.0)
                        };
                        live = row_live(c, force);
                    } else {
                        live = row_live(c, force);
                    }
                    if live {
                        let (sign, r_side) = if self.a_body == index {
                            (-1.0, quat_apply(self.a.q, self.la))
                        } else {
                            (1.0, quat_apply(self.b.q, self.lb))
                        };
                        stamp_contact_row(h, b, dir, r_side, sign, pen[i], force);
                    }
                }
                i += 1;
            }
            return fl;
        }
        let mut lane = 0u32;
        while lane < LINEAR_DOFS {
            let i = lane as usize;
            let live = self.a.side.pos[i] + frames.ra[i] - self.b.side.pos[i] - frames.rb[i];
            let initial = self.a.side.pos0[i] + frames.ra0[i] - self.b.side.pos0[i] - frames.rb0[i];
            let c = live + frames.offset[i] - ALPHA * (initial + frames.offset0[i]);
            let f = pen[i] * c + lam[i];
            if row_live(c, f) {
                fl[i] = f;
                let (sign, r_side) = if self.a_body == index {
                    (
                        1.0,
                        [
                            frames.ra[0] + frames.offset[0],
                            frames.ra[1] + frames.offset[1],
                            frames.ra[2] + frames.offset[2],
                        ],
                    )
                } else {
                    (-1.0, frames.rb)
                };
                stamp_contact_row(h, b, unit_axis(i), r_side, sign, pen[i], f);
            }
            lane += 1;
        }
        fl
    }

    // qual:allow(test_quality, untested) reason: "geometric ball-socket stiffness is covered by the fused joint trajectory test"
    fn stamp_geometric_rows(
        &self,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
        fl: [f32; 3],
        frames: &JointFrames,
    ) {
        let r_a = [
            frames.ra[0] + frames.offset[0],
            frames.ra[1] + frames.offset[1],
            frames.ra[2] + frames.offset[2],
        ];
        let r_b = [-frames.rb[0], -frames.rb[1], -frames.rb[2]];
        let mut owner = 0u32;
        while owner < 2 {
            let is_a = owner == 0;
            if (is_a && self.a_body != index) || (!is_a && self.b_body != index) {
                owner += 1;
                continue;
            }
            let r = if is_a { r_a } else { r_b };
            let mut h_mat = [[0.0f32; LINEAR_DOFS as usize]; LINEAR_DOFS as usize];
            let mut k = 0usize;
            while k < LINEAR_DOFS as usize {
                let g = geometric_stiffness_ball_socket(k, r);
                for x in 0..LINEAR_DOFS as usize {
                    for y in 0..LINEAR_DOFS as usize {
                        h_mat[x][y] += g[x][y] * fl[k];
                    }
                }
                k += 1;
            }
            let hd = diagonalize(h_mat);
            let mut axis = 0usize;
            while axis < LINEAR_DOFS as usize {
                if hd[axis] != 0.0 {
                    stamp_angular(h, b, unit_axis(axis), hd[axis], 0.0);
                }
                axis += 1;
            }
            owner += 1;
        }
    }

    // qual:allow(test_quality, untested) reason: "Fixed angular primal rows are covered by the fused Fixed trajectory test"
    fn stamp_fixed_angular_rows(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
    ) {
        // qual:allow(dry, fragment) reason: "relative quaternion construction intentionally mirrors the angular dual update"
        if !self.is_fixed() {
            return;
        }
        let conj_a = [-self.a.q[0], -self.a.q[1], -self.a.q[2], self.a.q[3]];
        let conj_a0 = [-self.a.q0[0], -self.a.q0[1], -self.a.q0[2], self.a.q0[3]];
        let qrel = quat_mul(conj_a, self.b.q);
        let qrel0 = quat_mul(conj_a0, self.b.q0);
        let diff = quat_diff(qrel, self.q_ref);
        let diff0 = quat_diff(qrel0, self.q_ref);
        // The angular lever of each lane is one column of `R(q_a)`; rotate the
        // three basis axes once instead of once per live lane.
        let ax = quat_apply(self.a.q, unit_axis(0));
        let ay = quat_apply(self.a.q, unit_axis(1));
        let az = quat_apply(self.a.q, unit_axis(2));
        let lam = load_vec3(scene, base + SCENE_JOINT_LAM_A);
        let pen = load_vec3(scene, base + SCENE_JOINT_PEN_A);
        let mut lane = 0u32;
        while lane < LINEAR_DOFS {
            let i = lane as usize;
            let c = diff[i] - ALPHA * diff0[i];
            let f = pen[i] * c + lam[i];
            if row_live(c, f) {
                let dir = if i == 0 {
                    ax
                } else if i == 1 {
                    ay
                } else {
                    az
                };
                let g = if self.a_body == index {
                    [-dir[0], -dir[1], -dir[2]]
                } else {
                    dir
                };
                stamp_angular(h, b, g, pen[i], f);
            }
            lane += 1;
        }
    }

    /// Hinge/slide/wheel angular equality rows: two rows in the plane
    /// perpendicular to A's step-start axis (CPU `Revolute | Prismatic |
    /// Wheel`), plus the per-axis six-DOF angular rows.
    // qual:allow(test_quality, untested) reason: "hinge/slider/wheel angular primal rows are covered by the fused joint trajectory oracle"
    // qual:allow(complexity, max_cognitive=45) reason: "four axis sources (hinge, slider, wheel, six-DOF) mirror the CPU match in one frame helper"
    // qual:allow(complexity, max_nesting_depth=5) reason: "kind -> axis -> row is the physical nesting of one angular stamp"
    // qual:allow(complexity, max_function_lines=109) reason: "the shared tangent loop plus the six-DOF per-axis block stay together"
    fn stamp_tangent_angular_rows(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
    ) {
        let lam = load_vec3(scene, base + SCENE_JOINT_LAM_A);
        let pen = load_vec3(scene, base + SCENE_JOINT_PEN_A);
        if self.kind == JOINT_KIND_SIXDOF {
            // Per-axis angular rows in body A's assembly frame (CPU
            // `SixDof`): locked axes accumulate, limited axes are one-sided.
            let conj_a = [-self.a.q[0], -self.a.q[1], -self.a.q[2], self.a.q[3]];
            let diff = quat_diff(quat_mul(conj_a, self.b.q), self.q_ref);
            let mut i = 0usize;
            while i < LINEAR_DOFS as usize {
                let e = unit_axis(i);
                let dir = normalize_or(quat_apply(self.a.q, e), e);
                let code = self.six.ang_code[i];
                if code == SIX_AXIS_LOCKED || code == SIX_AXIS_LIMITED {
                    let mut c = dot3(diff[0], diff[1], diff[2], e[0], e[1], e[2]);
                    let mut f = pen[i] * c + lam[i];
                    let live;
                    if code == SIX_AXIS_LIMITED {
                        let travel = hinge_twist(self.a.q, self.b.q, e) - quat_twist(self.q_ref, e);
                        let state = warm_limit_state(
                            travel,
                            self.six.ang_min[i],
                            self.six.ang_max[i],
                            LIMIT_SLOP_ANG,
                            self.six.sacc[LINEAR_DOFS as usize + i],
                        );
                        if state == 0 {
                            i += 1;
                            continue;
                        }
                        let lower = state == 1;
                        let initial =
                            hinge_twist(self.a.q0, self.b.q0, e) - quat_twist(self.q_ref, e);
                        let bound = if lower {
                            self.six.ang_min[i]
                        } else {
                            self.six.ang_max[i]
                        };
                        c = regularized_limit(travel, initial, bound, lower);
                        let f_raw = pen[i] * c + self.six.sacc[LINEAR_DOFS as usize + i];
                        f = if lower {
                            f_raw.min(0.0)
                        } else {
                            f_raw.max(0.0)
                        };
                        live = row_live(c, f);
                    } else {
                        live = row_live(c, f);
                    }
                    if live {
                        let g = if self.a_body == index {
                            [-dir[0], -dir[1], -dir[2]]
                        } else {
                            dir
                        };
                        stamp_angular(h, b, g, pen[i], f);
                    }
                }
                i += 1;
            }
            return;
        }
        let (axis_a, axis_b) =
            if self.kind == JOINT_KIND_REVOLUTE || self.kind == JOINT_KIND_PRISMATIC {
                (self.ax_a, self.ax_b)
            } else if self.kind == JOINT_KIND_WHEEL {
                (self.bx_a, self.bx_b)
            } else {
                return;
            };
        let axa = quat_apply(self.a.q, axis_a);
        let axb = quat_apply(self.b.q, axis_b);
        let axa0 = quat_apply(self.a.q0, axis_a);
        let axb0 = quat_apply(self.b.q0, axis_b);
        let basis = tangent_basis(axa0);
        let mut lane = 0u32;
        while lane < 2 {
            let t = if lane == 0 { basis[0] } else { basis[1] };
            let c = dot3(
                t[0],
                t[1],
                t[2],
                axa[0] - axb[0],
                axa[1] - axb[1],
                axa[2] - axb[2],
            ) - ALPHA
                * dot3(
                    t[0],
                    t[1],
                    t[2],
                    axa0[0] - axb0[0],
                    axa0[1] - axb0[1],
                    axa0[2] - axb0[2],
                );
            let i = lane as usize;
            let f = pen[i] * c + lam[i];
            if row_live(c, f) {
                // Torque arm of a rotation-only row (CPU `g_ang`).
                let g = if self.a_body == index {
                    cross3(axa, t)
                } else {
                    let arm = cross3(axb, t);
                    [-arm[0], -arm[1], -arm[2]]
                };
                stamp_angular(h, b, g, pen[i], f);
            }
            lane += 1;
        }
    }

    /// One-sided limit row: angular for a hinge, linear for a slider (CPU
    /// order: after the angular equality rows, warm-started from the dual).
    // qual:allow(test_quality, untested) reason: "limit primal rows are covered by the fused joint trajectory oracle"
    // qual:allow(complexity, max_cognitive=31) reason: "hinge and slider limit rows mirror the two CPU accumulators side by side"
    // qual:allow(complexity, max_function_lines=84) reason: "both limit domains share the warm/regularize/project sequence and stay readable in one place"
    fn stamp_limit_row(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
    ) {
        if !self.has_limit() {
            return;
        }
        if self.kind == JOINT_KIND_REVOLUTE {
            let wa = self.world_axis_a();
            let angle = wrap_pi(hinge_twist(self.a.q, self.b.q, self.ax_a) - self.ref_val);
            let state = warm_limit_state(
                angle,
                self.lim_lo,
                self.lim_hi,
                LIMIT_SLOP_ANG,
                self.limit_dual,
            );
            if state == 0 {
                return;
            }
            let lower = state == 1;
            let initial = wrap_pi(hinge_twist(self.a.q0, self.b.q0, self.ax_a) - self.ref_val);
            let bound = if lower { self.lim_lo } else { self.lim_hi };
            let c = regularized_limit(angle, initial, bound, lower);
            let pen = scene.load(base + SCENE_JOINT_PEN_A + 2);
            let f_raw = pen * c + self.limit_dual;
            let f = if lower {
                f_raw.min(0.0)
            } else {
                f_raw.max(0.0)
            };
            if row_live(c, f) {
                let g = if self.a_body == index {
                    [-wa[0], -wa[1], -wa[2]]
                } else {
                    wa
                };
                stamp_angular(h, b, g, pen, f);
            }
        } else if self.kind == JOINT_KIND_PRISMATIC {
            let wa = self.world_axis_a();
            let ra = quat_apply(self.a.q, self.la);
            let rb = quat_apply(self.b.q, self.lb);
            let s = dot3(
                wa[0],
                wa[1],
                wa[2],
                self.b.side.pos[0] + rb[0] - self.a.side.pos[0] - ra[0],
                self.b.side.pos[1] + rb[1] - self.a.side.pos[1] - ra[1],
                self.b.side.pos[2] + rb[2] - self.a.side.pos[2] - ra[2],
            ) - self.ref_val;
            let state =
                warm_limit_state(s, self.lim_lo, self.lim_hi, LIMIT_SLOP_LIN, self.limit_dual);
            if state == 0 {
                return;
            }
            let lower = state == 1;
            let axis0 = self.world_axis_a0();
            let ra0 = quat_apply(self.a.q0, self.la);
            let rb0 = quat_apply(self.b.q0, self.lb);
            let initial = dot3(
                axis0[0],
                axis0[1],
                axis0[2],
                self.b.side.pos0[0] + rb0[0] - self.a.side.pos0[0] - ra0[0],
                self.b.side.pos0[1] + rb0[1] - self.a.side.pos0[1] - ra0[1],
                self.b.side.pos0[2] + rb0[2] - self.a.side.pos0[2] - ra0[2],
            ) - self.ref_val;
            let bound = if lower { self.lim_lo } else { self.lim_hi };
            let c = regularized_limit(s, initial, bound, lower);
            let pen = scene.load(base + SCENE_JOINT_PEN_L + 2);
            let f_raw = pen * c + self.limit_dual;
            let f = if lower {
                f_raw.min(0.0)
            } else {
                f_raw.max(0.0)
            };
            if row_live(c, f) {
                let (sign, r_side) = if self.a_body == index {
                    (-1.0, quat_apply(self.a.q, self.la))
                } else {
                    (1.0, quat_apply(self.b.q, self.lb))
                };
                stamp_contact_row(h, b, wa, r_side, sign, pen, f);
            }
        }
    }

    /// Position-level spring row about the rest length: fixed penalty from
    /// the stiffness, velocity damping from the step delta, no dual state
    /// (CPU `Spring`). Returns the linear force for the geometric block.
    // qual:allow(test_quality, untested) reason: "spring primal rows are covered by the fused joint trajectory oracle"
    fn stamp_spring_row(
        &self,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
        dt: f32,
    ) -> [f32; 3] {
        // qual:allow(dry, fragment) reason: "live and step-start anchors are the same rotation twice; naming each would hide the pairing"
        let mut fl = [0.0f32; LINEAR_DOFS as usize];
        let la = quat_apply(self.a.q, self.la);
        let lb = quat_apply(self.b.q, self.lb);
        let la0 = quat_apply(self.a.q0, self.la);
        let lb0 = quat_apply(self.b.q0, self.lb);
        let live = [
            self.a.side.pos[0] + la[0] - self.b.side.pos[0] - lb[0],
            self.a.side.pos[1] + la[1] - self.b.side.pos[1] - lb[1],
            self.a.side.pos[2] + la[2] - self.b.side.pos[2] - lb[2],
        ];
        let initial = [
            self.a.side.pos0[0] + la0[0] - self.b.side.pos0[0] - lb0[0],
            self.a.side.pos0[1] + la0[1] - self.b.side.pos0[1] - lb0[1],
            self.a.side.pos0[2] + la0[2] - self.b.side.pos0[2] - lb0[2],
        ];
        let len = length3(live[0], live[1], live[2]);
        let len0 = length3(initial[0], initial[1], initial[2]);
        // Branchless unit direction: divide by a safe length, then replace
        // the degenerate result (keeps the divisions out of an `if` arm).
        let safe_len = if len > VEC_EPS { len } else { 1.0 };
        let raw = [live[0] / safe_len, live[1] / safe_len, live[2] / safe_len];
        let dir = if len > VEC_EPS { raw } else { [0.0, 1.0, 0.0] };
        let rest = self.ref_val;
        let s = len - rest;
        let s0 = len0 - rest;
        let ka = self.inv_mass_a;
        let kb = self.inv_mass_b;
        // Reduced linear mass (CPU wheel parity: lever terms ride the
        // stamped gradient, not the penalty).
        let m = if ka + kb > VEC_EPS {
            1.0 / (ka + kb)
        } else {
            0.0
        };
        if m <= 0.0 {
            return fl;
        }
        let (stiff, dampc) = if self.spring_model == SPRING_MODEL_ACCEL {
            (self.spring_stiffness * m, self.spring_damping * m)
        } else {
            (self.spring_stiffness, self.spring_damping)
        };
        if stiff <= 0.0 && dampc <= 0.0 {
            return fl;
        }
        let (sign, r_side) = if self.a_body == index {
            (1.0, la)
        } else {
            (-1.0, lb)
        };
        // Violation form: positive `f` pushes along +dir, against +C.
        if stiff > 0.0 {
            let f = stiff * s + dampc * (s - s0) / dt;
            stamp_contact_row(h, b, dir, r_side, sign, stiff, f);
            fl[0] = dir[0] * f;
            fl[1] = dir[1] * f;
            fl[2] = dir[2] * f;
        } else {
            // Pure damper: viscous row only (explicit-Euler bound, CPU).
            let pen_v = dampc / dt;
            let f = dampc * (s - s0) / dt;
            stamp_contact_row(h, b, dir, r_side, sign, pen_v, f);
            fl[0] = dir[0] * f;
            fl[1] = dir[1] * f;
            fl[2] = dir[2] * f;
        }
        fl
    }

    // qual:allow(test_quality, untested) reason: "complete device joint row assembly is compared with the CPU primal/dual sweep"
    // qual:allow(srp, max_parameters=6) reason: "row assembly adds the timestep the spring damping needs to the five joint/frame inputs"
    // qual:allow(iosp) reason: "one row-domain sequence per joint record; the gear dispatches to its shared-row stamp first"
    fn stamp_primal_rows(
        &self,
        scene: &Storage<f32, 0, 7, ReadWrite>,
        base: u32,
        index: u32,
        h: &mut [f32; MATRIX_ELEMS],
        b: &mut [f32; DOF],
        dt: f32,
    ) {
        if self.kind == JOINT_KIND_GEAR {
            // One shared row spanning both domains; the coordinated joints
            // supply the coordinate of each side.
            let pen = scene.load(base + SCENE_JOINT_PEN_L);
            let lam = scene.load(base + SCENE_JOINT_LAM_L);
            let c = self.gear.a.coord + self.gear.ratio * self.gear.b.coord - self.ref_val;
            let f = pen * c + lam;
            if row_live(c, f) {
                let first = GearStamp {
                    side: self.gear.a,
                    coef: 1.0,
                    pen,
                    force: f,
                };
                Self::stamp_gear_side(index, h, b, first);
                Self::stamp_gear_side(
                    index,
                    h,
                    b,
                    GearStamp {
                        side: self.gear.b,
                        coef: self.gear.ratio,
                        ..first
                    },
                );
            }
            return;
        }
        let frames = self.frames();
        let fl = if self.kind == JOINT_KIND_SPRING {
            self.stamp_spring_row(index, h, b, dt)
        } else {
            self.stamp_linear_rows(scene, base, index, h, b, &frames, dt)
        };
        self.stamp_geometric_rows(index, h, b, fl, &frames);
        self.stamp_fixed_angular_rows(scene, base, index, h, b);
        self.stamp_tangent_angular_rows(scene, base, index, h, b);
        self.stamp_limit_row(scene, base, index, h, b);
    }
}

/// Device dual update for every supported joint record.
// qual:allow(test_quality, untested) reason: "the lane is compared with the real CPU dual_update by the device joint-dual oracles"
fn joint_dual_lane<A: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, ReadWrite>,
    index: u32,
    joints_off: u32,
) {
    let base = joints_off + index * SCENE_JOINT_WORDS;
    let dual = JointDual::load(systems, poses, scene, joints_off, base);
    let frames = dual.frames();
    dual.update_all(scene, base, &frames);
}

/// Device dual update for every domain of one packed scene.
///
/// Lane `i` runs the contact-pair update while `i < pairs` and the joint
/// update while `i < joints`, so one dispatch over the larger count replaces
/// two ordered dispatches. The domains mutate disjoint scene regions (contact
/// point ranges and joint records) and share only read-only inputs (systems,
/// poses), so they need no ordering between them; within each domain the
/// ownership and one-record-per-joint invariants are unchanged. Element
/// records are primal-only in M1 (#350): they carry no dual state the device
/// updates, so they take no lanes.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`.
pub fn cs_main_scene_dual(
    #[gpu(storage_buffer, group = 0, binding = 0)] systems: Storage<f32>,
    #[gpu(uniform, group = 0, binding = 4)] count: Uniform<BodyCount>,
    #[gpu(storage_buffer, group = 0, binding = 6)] poses: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 7)] scene: Storage<f32, ReadWrite>,
) {
    let lane = global_invocation_lane::<0>();
    if lane < count.field_u32::<0>() {
        contact_dual_lane(
            &systems,
            &poses,
            &scene,
            lane,
            count.field_u32::<2>(),
            count.field_u32::<DUAL_SIDES_OFF_SLOT>(),
        );
    }
    if lane < count.field_u32::<1>() {
        joint_dual_lane(
            &systems,
            &poses,
            &scene,
            lane,
            count.field_u32::<DUAL_JOINTS_OFF_SLOT>(),
        );
    }
}

/// Advance one phase channel like the CPU `advance_gear_channel`: angular
/// sides accumulate the wrapped raw delta, linear sides store the raw value.
#[inline(always)]
fn gear_phase_advance(prev_cont: f32, prev_raw: f32, side: GearSide) -> f32 {
    if side.angular != 0 {
        prev_cont + wrap_pi(side.raw - prev_raw)
    } else {
        side.raw
    }
}

/// Advance one gear record's phase memory from the final pose buffer.
///
/// Mirrors CPU `update_gear_mem`: each side's raw coordinate is measured
/// from its coordinated joint record at the live poses; angular sides
/// accumulate `prev_cont + wrap_pi(raw - prev_raw)`, prismatic sides store
/// the raw value. Non-gear records are untouched.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper; the device gear-phase parity tests cover it"
fn gear_phase_lane(
    poses: &Storage<f32, 0, 6, ReadOnly>,
    scene: &Storage<f32, 0, 7, ReadWrite>,
    joints_off: u32,
    index: u32,
) {
    let base = joints_off + index * SCENE_JOINT_WORDS;
    if scene.load(base + SCENE_JOINT_KIND) as u32 == JOINT_KIND_GEAR {
        let first = GearSide::load(poses, scene, joints_off, base, 0);
        let second = GearSide::load(poses, scene, joints_off, base, 1);
        let prev_raw0 = scene.load(base + SCENE_JOINT_PHASE_RAW);
        let prev_raw1 = scene.load(base + SCENE_JOINT_PHASE_RAW + 1);
        let prev_cont0 = scene.load(base + SCENE_JOINT_PHASE_CONT);
        let prev_cont1 = scene.load(base + SCENE_JOINT_PHASE_CONT + 1);
        scene.store(base + SCENE_JOINT_PHASE_RAW, first.raw);
        scene.store(base + SCENE_JOINT_PHASE_RAW + 1, second.raw);
        scene.store(
            base + SCENE_JOINT_PHASE_CONT,
            gear_phase_advance(prev_cont0, prev_raw0, first),
        );
        scene.store(
            base + SCENE_JOINT_PHASE_CONT + 1,
            gear_phase_advance(prev_cont1, prev_raw1, second),
        );
    }
}

/// Advance gear phase memory for every Gear record in the packed scene.
///
/// Lane `i < joints` recomputes the coordinated sides' raw coordinates from
/// the final device poses and writes the new step phase (`PHASE_RAW` /
/// `PHASE_CONT`) into the gear record, mirroring CPU `update_gear_mem`
/// without a host round trip. Non-gear lanes are no-ops. Dispatched after
/// all solver iterations and before scene readback, in the same submission.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`.
pub fn cs_main_scene_gear_phase(
    #[gpu(uniform, group = 0, binding = 4)] count: Uniform<BodyCount>,
    #[gpu(storage_buffer, group = 0, binding = 6, read_only)] poses: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 7)] scene: Storage<f32, ReadWrite>,
) {
    let lane = global_invocation_lane::<0>();
    if lane < count.field_u32::<1>() {
        gear_phase_lane(
            &poses,
            &scene,
            count.field_u32::<DUAL_JOINTS_OFF_SLOT>(),
            lane,
        );
    }
}

#[derive(Clone, Copy)]
struct ElementSweep {
    /// Vertex being solved.
    index: u32,
    /// First entry of this vertex's CSR range in the element incidence list.
    start: u32,
    /// Number of elements incident to this vertex.
    count: u32,
    /// Word offset of the packed element records.
    elements_off: u32,
    /// Element records in the region (the incidence list follows them).
    elements: u32,
}

/// Load one packed vertex pose into element slot `slot`.
///
/// The slot is a constant at every call site, so after inlining the store is a
/// fixed-offset write into the local position array (the llvm2gpu subset has no
/// dynamic aggregate stores).
#[inline(always)]
fn load_vertex(
    poses: &Storage<f32, 0, 6, ReadWrite>,
    vertex: u32,
    x: &mut [[f32; 3]; MAX_ELEMENT_VERTICES],
    slot: usize,
) {
    let p = load_vec3(poses, vertex * POSE_STRIDE);
    x[slot][0] = p[0];
    x[slot][1] = p[1];
    x[slot][2] = p[2];
}

/// Stamp element rows for one particle from the packed scene and live poses.
///
/// One filtered pass per kind over the vertex's element CSR range, in the
/// order membrane, bending, tet, edge: a single kind test per pass keeps each
/// loop's control flow the plain M1 shape the llvm2gpu subset lowers. Within a
/// pass the order is ascending element index, and the per-kind gradient and
/// block are the shared
/// [`membrane_vertex`]/[`bend_vertex`]/[`tet_vertex`]/[`edge_vertex`] entries
/// the CPU sweep also runs, so the math cannot drift between host and device.
///
/// # Accumulation order
///
/// The CPU sweep visits a vertex's elements in one ascending sequence over all
/// kinds. The device groups by kind, so the two sums differ in f32 association
/// only; for a body whose element list is kind-grouped (cloth builders push
/// every membrane before any bending) the orders coincide exactly. The M2
/// parity gate compares device and reference through the same order, and the
/// engine trajectory gate covers the residual association difference.
// qual:allow(test_quality, untested) reason: "shader helper; the device cloth parity test runs it through cs_main_multi"
fn stamp_scene_element_rows<S: StorageAccess>(
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: ElementSweep,
) {
    stamp_membrane_rows(poses, scene, h, b, sweep);
    stamp_four_vertex_rows::<{ ELEMENT_KIND_BEND }, S>(poses, scene, h, b, sweep);
    stamp_four_vertex_rows::<{ ELEMENT_KIND_TET }, S>(poses, scene, h, b, sweep);
    stamp_edge_rows(poses, scene, h, b, sweep);
}

/// Add one element's 3x3 block and gradient to the assembled particle system.
#[inline(always)]
fn stamp_element_block(
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    grad: &[f32; LINEAR],
    hess: &[[f32; LINEAR]; LINEAR],
) {
    stamp_lower_3(h, hess);
    b[0] += grad[0];
    b[1] += grad[1];
    b[2] += grad[2];
}

/// Load the 16 payload words of one packed element record.
#[inline(always)]
fn load_payload<S: StorageAccess>(
    scene: &Storage<f32, 0, 7, S>,
    base: u32,
    payload: &mut [f32; ELEMENT_PAYLOAD_WORDS],
) {
    let mut word = 0u32;
    while word < SCENE_ELEMENT_PAYLOAD_WORDS {
        payload[word as usize] = scene.load(base + SCENE_ELEMENT_PAYLOAD + word);
        word += 1;
    }
}

/// StVK membrane pass: every incident triangle stamps its vertex block.
// qual:allow(test_quality, untested) reason: "shader helper; the device cloth parity test runs it through cs_main_multi"
fn stamp_membrane_rows<S: StorageAccess>(
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: ElementSweep,
) {
    let incidence_off = sweep.elements_off + sweep.elements * SCENE_ELEMENT_WORDS;
    let mut entry = 0u32;
    while entry < sweep.count {
        let element = scene.load(incidence_off + sweep.start + entry) as u32;
        let base = sweep.elements_off + element * SCENE_ELEMENT_WORDS;
        if scene.load(base + SCENE_ELEMENT_KIND) == ELEMENT_KIND_MEMBRANE as f32 {
            let v0 = scene.load(base + SCENE_ELEMENT_V0) as u32;
            let v1 = scene.load(base + SCENE_ELEMENT_V1) as u32;
            let v2 = scene.load(base + SCENE_ELEMENT_V0 + 2) as u32;
            let mut x = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
            load_vertex(poses, v0, &mut x, 0);
            load_vertex(poses, v1, &mut x, 1);
            load_vertex(poses, v2, &mut x, 2);
            let mut local = 0u32;
            if v0 == sweep.index {
                local = 0;
            }
            if v1 == sweep.index {
                local = 1;
            }
            if v2 == sweep.index {
                local = 2;
            }
            let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
            load_payload(scene, base, &mut payload);
            let mut grad = [0.0f32; LINEAR];
            let mut hess = [[0.0f32; LINEAR]; LINEAR];
            membrane_vertex(&x, &payload, local, &mut grad, &mut hess);
            stamp_element_block(h, b, &grad, &hess);
        }
        entry += 1;
    }
}

/// Four-vertex element pass: every incident hinge or tetrahedron of `KIND`
/// stamps its vertex block.
///
/// `KIND` is a const generic, so after monomorphisation the per-kind branch
/// folds and the kernel lowers exactly one vertex entry per pass. The two
/// kinds share this walk because their packed records and vertex entries have
/// the same shape (four vertices, one PSD block per vertex); writing it twice
/// would be two copies of the same accumulation-order contract.
// qual:allow(test_quality, untested) reason: "shader helper; the device cloth and tet parity tests run it through cs_main_multi"
fn stamp_four_vertex_rows<const KIND: u32, S: StorageAccess>(
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: ElementSweep,
) {
    let incidence_off = sweep.elements_off + sweep.elements * SCENE_ELEMENT_WORDS;
    let mut entry = 0u32;
    while entry < sweep.count {
        let element = scene.load(incidence_off + sweep.start + entry) as u32;
        let base = sweep.elements_off + element * SCENE_ELEMENT_WORDS;
        if scene.load(base + SCENE_ELEMENT_KIND) == KIND as f32 {
            let v0 = scene.load(base + SCENE_ELEMENT_V0) as u32;
            let v1 = scene.load(base + SCENE_ELEMENT_V1) as u32;
            let v2 = scene.load(base + SCENE_ELEMENT_V0 + 2) as u32;
            let v3 = scene.load(base + SCENE_ELEMENT_V0 + MAX_ELEMENT_VERTICES as u32 - 1) as u32;
            let mut x = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
            load_vertex(poses, v0, &mut x, 0);
            load_vertex(poses, v1, &mut x, 1);
            load_vertex(poses, v2, &mut x, 2);
            load_vertex(poses, v3, &mut x, MAX_ELEMENT_VERTICES - 1);
            let mut local = 0u32;
            if v0 == sweep.index {
                local = 0;
            }
            if v1 == sweep.index {
                local = 1;
            }
            if v2 == sweep.index {
                local = 2;
            }
            if v3 == sweep.index {
                local = MAX_ELEMENT_VERTICES as u32 - 1;
            }
            let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
            load_payload(scene, base, &mut payload);
            let mut grad = [0.0f32; LINEAR];
            let mut hess = [[0.0f32; LINEAR]; LINEAR];
            if KIND == ELEMENT_KIND_BEND {
                bend_vertex(&x, &payload, local, &mut grad, &mut hess);
            } else {
                tet_vertex(&x, &payload, local, &mut grad, &mut hess);
            }
            stamp_element_block(h, b, &grad, &hess);
        }
        entry += 1;
    }
}

/// Distance (edge) pass: every incident edge stamps its penalty row.
// qual:allow(test_quality, untested) reason: "shader helper; the device chain parity test runs it through cs_main_multi"
fn stamp_edge_rows<S: StorageAccess>(
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, S>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: ElementSweep,
) {
    let incidence_off = sweep.elements_off + sweep.elements * SCENE_ELEMENT_WORDS;
    let mut entry = 0u32;
    while entry < sweep.count {
        let element = scene.load(incidence_off + sweep.start + entry) as u32;
        let base = sweep.elements_off + element * SCENE_ELEMENT_WORDS;
        if scene.load(base + SCENE_ELEMENT_KIND) == ELEMENT_KIND_EDGE as f32 {
            let v0 = scene.load(base + SCENE_ELEMENT_V0) as u32;
            let v1 = scene.load(base + SCENE_ELEMENT_V1) as u32;
            let mut x = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
            load_vertex(poses, v0, &mut x, 0);
            load_vertex(poses, v1, &mut x, 1);
            let local = if v0 == sweep.index { 0 } else { 1 };
            let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
            load_payload(scene, base, &mut payload);
            let mut grad = [0.0f32; LINEAR];
            let mut hess = [[0.0f32; LINEAR]; LINEAR];
            edge_vertex(
                &x,
                &payload,
                local,
                scene.load(base + SCENE_ELEMENT_LAM),
                scene.load(base + SCENE_ELEMENT_PEN),
                &mut grad,
                &mut hess,
            );
            stamp_element_block(h, b, &grad, &hess);
        }
        entry += 1;
    }
}

#[derive(Clone, Copy)]
struct JointSweep {
    index: u32,
    /// First entry of this body's CSR range in the joint incidence list.
    start: u32,
    /// Number of joints incident to this body.
    count: u32,
    /// Word offset of the packed joint records.
    joints_off: u32,
    /// Word offset of the body→joint incidence list.
    incidence_off: u32,
    /// Timestep, for the spring row's damping term.
    dt: f32,
}

/// Stamp joint rows for one body from the packed scene and live poses.
// qual:allow(srp, max_parameters=6) reason: "three shader resources, the assembled system/residual and one joint sweep context"
// qual:allow(test_quality, untested) reason: "scene joint assembly is exercised by the fused Ball/Fixed trajectory and three-colour readback tests"
// qual:allow(iosp) reason: "one CSR walk stamps every incident joint of a body; the gear record resolves its coordinated sides inside the same visit"
fn stamp_scene_joint_rows<A: StorageAccess>(
    systems: &Storage<f32, 0, 0, A>,
    poses: &Storage<f32, 0, 6, ReadWrite>,
    scene: &Storage<f32, 0, 7, ReadWrite>,
    h: &mut [f32; MATRIX_ELEMS],
    b: &mut [f32; DOF],
    sweep: JointSweep,
) {
    // The host builds the same CSR shape as `attach_pair_ranges`, so a body
    // visits only the joints it touches instead of scanning the whole scene.
    let mut entry = 0u32;
    while entry < sweep.count {
        let joint_index = scene.load(sweep.incidence_off + sweep.start + entry) as u32;
        let base = sweep.joints_off + joint_index * SCENE_JOINT_WORDS;
        let dual = JointDual::load(systems, poses, scene, sweep.joints_off, base);
        dual.stamp_primal_rows(scene, base, sweep.index, h, b, sweep.dt);
        entry += 1;
    }
}

/// Rung-3 kernel: rebuild contact and joint rows from the device scene and
/// solve one dense `6×6` LDL per enabled body.
///
/// Contact geometry and residual always use live poses. `solve_enabled = 0`
/// skips only that body's solve; its mass and geometry remain available to its
/// neighbours. `ok_flags` is `1.0` on success, `0.0` on a dense-LDL breakdown
/// (with a zeroed delta), and `-1.0` when the body is skipped by the solve gate:
/// a fused colour sweep reduces slots with `max`, so skipped slots stay neutral
/// while a real breakdown still clears the body's flag.
///
/// The same entry serves deformable particles (#350): `dof_kind` in the system
/// record selects the top-left `3×3` solve and position-only integration, with
/// the rest of the row assembly shared unchanged.
#[gpu_entry(compute(threads(64)))]
// Eight separate arguments are the fixed wgpu binding ABI, not a Rust data API.
#[allow(clippy::too_many_arguments)]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "cs_main_multi")]`.
// qual:allow(complexity, max_function_lines=179) reason: "one entry sequences the inertial block, joint rows, contact scratch copy and the dense solve"
// qual:allow(iosp) reason: "the kernel entry is one staged sequence (inertial, joints, contacts, solve); splitting it would scatter the shared registers"
pub fn cs_main_multi(
    #[gpu(storage_buffer, group = 0, binding = 0)] systems: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 1)] rows: Storage<f32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] delta: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] ok_flags: Storage<f32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 4)] count: Uniform<BodyCount>,
    #[gpu(uniform, group = 0, binding = 5)] dt_uniform: Uniform<Timestep>,
    #[gpu(storage_buffer, group = 0, binding = 6)] poses: Storage<f32, ReadWrite>,
    // Contact scene: pairs then points, CSR-indexed per body. Host-row-only
    // dispatches leave every `pair_count` at zero, so this binding stays unread.
    #[gpu(storage_buffer, group = 0, binding = 7)] scene: Storage<f32>,
    // Colour index list (#350 M4): word 0 is the list length, words 1.. the
    // vertex index of each lane. A zero length means identity: lane `i` is
    // vertex `i` and the dispatch covers the whole roster.
    #[gpu(storage_buffer, group = 0, binding = 8)] indices: Storage<f32>,
) {
    let lane = global_invocation_lane::<0>();
    let index_count = indices.load(0) as u32;
    let listed = indices.load(1 + lane) as u32;
    let index = if index_count > 0 { listed } else { lane };
    if index >= count.field_u32::<0>() {
        return;
    }
    let base = index * MULTI_SYSTEM_WORDS;
    if systems.load(base + SOLVE_ENABLED_WORD) <= FLAG_BIAS {
        let state = index * STATE_WORDS;
        delta.store(state, 0.0);
        delta.store(state + 1, 0.0);
        delta.store(state + 2, 0.0);
        delta.store(state + ANGULAR_WORD, 0.0);
        delta.store(state + ANGULAR_WORD + 1, 0.0);
        delta.store(state + ANGULAR_WORD + 2, 0.0);
        // Skipped (not broken): `-1.0` keeps a colour-slot max neutral.
        ok_flags.store(index, -1.0);
        return;
    }
    let dt = dt_uniform.field_f32::<0>();
    let linear = hessian_lin(systems.load(base + INV_MASS_WORD), dt);
    let pose_base = index * POSE_STRIDE;
    let q = load_quat(&poses, pose_base + POSE_ROT_OFFSET);
    let inertia = load_vec3(&systems, base);
    let mut h = [0.0f32; MATRIX_ELEMS];
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        put(&mut h, lane, lane, linear);
        lane += 1;
    }
    // Angular inertial block `R·diag(I)·Rᵀ/dt²` — the full world tensor, not
    // its body-frame diagonal: a rotated non-isotropic body couples the
    // angular axes, and the residual below already uses the world tensor.
    stamp_world_inertia(&mut h, inertia, q, dt);
    // Rebuild the residual from the LIVE pose, not from a staged snapshot:
    // `m/dt²·(pos − inertial)` and `I⁻¹/dt²·rotvec(q, q_inertial)`. Without
    // this the second iteration solves the same linearisation again, so ten
    // batched dispatches produce exactly the first iteration's answer.
    let pos = load_vec3(&poses, pose_base);
    let inertial = load_vec3(&systems, base + INERTIAL_WORD);
    let q_inertial = load_quat(&systems, base + INERTIAL_ROT_WORD);
    let mut b = [0.0f32; DOF];
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        b[lane as usize] = linear * (pos[lane as usize] - inertial[lane as usize]);
        lane += 1;
    }
    let spin = quat_diff(q, q_inertial);
    let angular = world_inertia_apply(inertia, q, spin);
    let inv_dt2 = 1.0 / (dt * dt);
    let mut lane = 0u32;
    while lane < LINEAR_DOFS {
        b[(ANGULAR_START + lane) as usize] = angular[lane as usize] * inv_dt2;
        lane += 1;
    }
    let joint_count = count.field_u32::<1>();
    let joints_off = count.field_u32::<DUAL_JOINTS_OFF_SLOT>();
    let own_joint_start = systems.load(base + JOINT_START_WORD) as u32;
    let own_joint_count = systems.load(base + JOINT_COUNT_WORD) as u32;
    if own_joint_count > 0 {
        stamp_scene_joint_rows(
            &systems,
            &poses,
            &scene,
            &mut h,
            &mut b,
            JointSweep {
                index,
                start: own_joint_start,
                count: own_joint_count,
                joints_off,
                // The host appends the incidence list right after the joint
                // records, so the offset needs no extra uniform slot.
                incidence_off: joints_off + joint_count * SCENE_JOINT_WORDS,
                dt,
            },
        );
    }
    let dof_kind = systems.load(base + MULTI_DOF_KIND_WORD) as u32;
    // Contact rows are the hot path, and the dense `h` below stays a
    // thread-local array because the LDL indexes it dynamically. Stamp them
    // into a scratch copy that is only touched with constant indices (so the
    // backend scalarizes it into registers) and fold it back afterwards. The
    // copy in/out keeps the accumulation order of every entry unchanged.
    let mut contact_h = [0.0f32; MATRIX_ELEMS];
    copy_lower(&mut contact_h, &h);
    stamp_pair_contacts(
        &systems,
        &poses,
        &scene,
        &mut contact_h,
        &mut b,
        PairSweep {
            index,
            base,
            pos,
            q,
            dt,
            points_off: count.field_u32::<2>(),
            sides_off: count.field_u32::<6>(),
        },
    );
    copy_lower(&mut h, &contact_h);
    if joint_count == 0 && dof_kind == DOF_KIND_RIGID {
        // Only a rigid body reads the flattened host-row buffer; a particle's
        // row words are its element CSR range.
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
    }
    if dof_kind == DOF_KIND_PARTICLE {
        // The row assembly above is the whole 6×6; a particle's exact block is
        // its top-left 3×3 (linear-only rows, no angular DOF). Elements stamp
        // after contacts, in ascending element order. Only the solve and the
        // pose integration differ from the rigid path.
        stamp_scene_element_rows(
            &poses,
            &scene,
            &mut h,
            &mut b,
            ElementSweep {
                index,
                start: systems.load(base + ROW_START_WORD) as u32,
                count: systems.load(base + ROW_COUNT_WORD) as u32,
                elements_off: count.field_u32::<4>(),
                elements: count.field_u32::<5>(),
            },
        );
        // Mass-proportional body damping (`c/h` diagonal, `c/h·(x − prev_x)`
        // residual) stamps once per vertex after the element rows, matching
        // `DeformableBody::solve_sweep_inner` on the CPU.
        stamp_particle_damping(
            &mut h,
            &mut b,
            systems.load(base + MULTI_PARTICLE_DAMPING_WORD),
            dt,
            pos,
            load_vec3(&systems, base + SYS_POS0_WORD),
        );
        solve_particle_lane(&h, &b, &poses, &delta, &ok_flags, index);
        return;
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

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn separated(gap: f32) -> SeparatedContact {
        SeparatedContact {
            gap,
            n: [0.0, 1.0, 0.0],
            vel_a: [0.0, -0.1, 0.0],
            vel_b: [0.0, 0.1, 0.0],
            dt: DT,
            point_count: 2,
            inv_mass_sum: 2.0,
        }
    }

    #[test]
    fn length2_squared_uses_matching_operand_lanes() {
        assert_eq!(length2_squared(3.0, 4.0), 25.0);
        assert_eq!(length2_squared(-2.0, 5.0), 29.0);
    }

    #[test]
    fn quaternion_integration_normalizes_multi_axis_output() {
        let q = quat_integrate(0.3, -0.2, 0.4, [0.0, 0.0, 0.0, 1.0]);
        let norm = q.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-6, "q={q:?}, norm={norm}");
    }

    #[test]
    fn separated_damper_enforces_imminence_and_reduced_mass() {
        let (live, pen, force) = separated_damper(separated(0.001), -0.01);
        assert!(live);
        assert!((pen - 0.5 / (DT * DT)).abs() < 1e-6);
        assert!(force < 0.0);

        let (live, _, _) = separated_damper(separated(1.0), -0.01);
        assert!(!live);
    }

    #[test]
    fn separated_damper_skips_zero_total_inverse_mass() {
        let mut contact = separated(0.001);
        contact.inv_mass_sum = 0.0;
        let (live, _, _) = separated_damper(contact, -0.01);
        assert!(!live);
    }

    #[test]
    fn rigid_inverse_mass_matches_the_cpu_lever_formula() {
        let identity = [0.0f32, 0.0, 0.0, 1.0];
        assert_eq!(
            rigid_inverse_mass(
                0.0,
                [1.0, 1.0, 1.0],
                identity,
                [0.0, 1.0, 0.0],
                [0.1, 0.0, 0.0]
            ),
            0.0,
            "static bodies contribute no inverse mass"
        );
        // Sphere: I = diag(0.4 m r²) with m = 1.5, r = 0.09, inv_m = 1/1.5.
        let mass = 1.5f32;
        let radius = 0.09f32;
        let inertia = [0.4 * mass * radius * radius; 3];
        let inv_mass = 1.0 / mass;
        let n = [0.0f32, 1.0, 0.0];
        let r = [0.05f32, 0.0, 0.0];
        let w = rigid_inverse_mass(inv_mass, inertia, identity, n, r);
        // n · ((I⁻¹ (r × n)) × r) = |r × n|² / I for isotropic I, r ⟂ n.
        let lever2 = r[0] * r[0] + r[1] * r[1] + r[2] * r[2];
        let expected = inv_mass + lever2 / inertia[0];
        assert!(
            (w - expected).abs() <= 1e-5,
            "isotropic lever inverse mass {w} vs {expected}"
        );
        assert!(
            w > inv_mass + 1e-4,
            "the inertia lever term must increase the inverse mass, got {w} vs inv_m {inv_mass}"
        );
        // A centred contact has r × n = 0, so only the linear inverse mass remains.
        let centred = rigid_inverse_mass(inv_mass, inertia, identity, n, [0.0, 0.09, 0.0]);
        assert!(
            (centred - inv_mass).abs() <= 1e-6,
            "centred contact inverse mass {centred} vs {inv_mass}"
        );
    }

    #[test]
    fn world_inertia_block_is_symmetric_and_rotates_the_diagonal() {
        let inertia = [1.0f32, 2.0, 4.0];
        // 90° about Z maps body X→world Y, Y→−X, Z→Z.
        let rot = [
            0.0f32,
            0.0,
            core::f32::consts::FRAC_1_SQRT_2,
            core::f32::consts::FRAC_1_SQRT_2,
        ];
        let mut h = [0.0f32; MATRIX_ELEMS];
        // Unit timestep: the block's structure is what this pins, not the
        // `1/dt²` scale.
        stamp_world_inertia(&mut h, inertia, rot, 1.0);
        // R·diag(1,2,4)·Rᵀ = diag(2,1,4) for this rotation.
        assert!((at(&h, 3, 3) - 2.0).abs() < 1e-5);
        assert!((at(&h, 4, 4) - 1.0).abs() < 1e-5);
        assert!((at(&h, 5, 5) - 4.0).abs() < 1e-5);
        assert!(at(&h, 3, 4).abs() < 1e-6);
        assert!(at(&h, 3, 5).abs() < 1e-6);
        assert!(at(&h, 4, 5).abs() < 1e-6);

        // A generic rotation keeps the block symmetric with a non-zero
        // off-diagonal (the diagonal-only assembly could never produce it).
        let q = [0.2f32, -0.3, 0.1, 0.927_361_9];
        let mut h = [0.0f32; MATRIX_ELEMS];
        stamp_world_inertia(&mut h, inertia, q, 1.0);
        let mut x = 3u32;
        while x < 6 {
            let mut y = 3u32;
            while y < 6 {
                assert!((at(&h, x, y) - at(&h, y, x)).abs() < 1e-6);
                y += 1;
            }
            x += 1;
        }
        assert!(at(&h, 3, 4).abs() > 1e-3);
    }

    /// Reference entry of the full symmetric row the CPU `stamp_row` builds.
    fn row_entry(na: [f32; 3], ta: [f32; 3], pen: f32, row: u32, col: u32) -> f32 {
        let (r, c) = (row as usize, col as usize);
        let ang = ANGULAR_START as usize;
        if row < LINEAR_DOFS && col < LINEAR_DOFS {
            pen * na[r] * na[c]
        } else if row >= ANGULAR_START && col >= ANGULAR_START {
            pen * ta[r - ang] * ta[c - ang]
        } else if row >= ANGULAR_START {
            pen * ta[r - ang] * na[c]
        } else {
            pen * na[r] * ta[c - ang]
        }
    }

    #[test]
    fn stamp_matches_the_symmetric_row_on_the_lower_triangle() {
        let na = [0.3f32, -0.5, 0.8];
        let ta = [0.2f32, 0.7, -0.4];
        let (pen, force) = (3.5f32, -1.25f32);
        let mut h = [0.0f32; MATRIX_ELEMS];
        let mut b = [0.0f32; DOF];
        stamp(&mut h, &mut b, na, ta, pen, force);
        let mut row = 0u32;
        while row < DOF as u32 {
            let mut col = 0u32;
            while col < DOF as u32 {
                if col <= row {
                    let want = row_entry(na, ta, pen, row, col);
                    assert!((at(&h, row, col) - want).abs() < 1e-6, "h[{row}][{col}]");
                } else {
                    // The LDL solve reads only the lower triangle: the mirror
                    // entries stay untouched instead of being written twice.
                    assert_eq!(at(&h, row, col), 0.0, "upper h[{row}][{col}] is dead");
                }
                col += 1;
            }
            let dir = if row < LINEAR_DOFS {
                na[row as usize]
            } else {
                ta[(row - ANGULAR_START) as usize]
            };
            assert_eq!(b[row as usize], force * dir);
            row += 1;
        }
    }

    #[test]
    fn stamp_angular_writes_only_the_lower_angular_block() {
        let axis = [0.6f32, -0.8, 0.25];
        let (pen, force) = (2.5f32, 0.75f32);
        let mut h = [0.0f32; MATRIX_ELEMS];
        let mut b = [0.0f32; DOF];
        stamp_angular(&mut h, &mut b, axis, pen, force);
        let mut row = 0u32;
        while row < DOF as u32 {
            let mut col = 0u32;
            while col < DOF as u32 {
                if row >= ANGULAR_START && col >= ANGULAR_START && col <= row {
                    let want = pen
                        * axis[(row - ANGULAR_START) as usize]
                        * axis[(col - ANGULAR_START) as usize];
                    assert!((at(&h, row, col) - want).abs() < 1e-6, "h[{row}][{col}]");
                } else {
                    assert_eq!(at(&h, row, col), 0.0, "h[{row}][{col}] must stay zero");
                }
                col += 1;
            }
            row += 1;
        }
        assert_eq!(b[3], force * axis[0]);
        assert_eq!(b[4], force * axis[1]);
        assert_eq!(b[5], force * axis[2]);
    }

    #[test]
    fn copy_lower_moves_only_the_lower_triangle() {
        let mut src = [0.0f32; MATRIX_ELEMS];
        let mut row = 0u32;
        while row < DOF as u32 {
            let mut col = 0u32;
            while col <= row {
                src[(row * DOF as u32 + col) as usize] = (row * DOF as u32 + col) as f32 + 1.0;
                col += 1;
            }
            row += 1;
        }
        let marker = 7.0f32;
        let mut dst = [marker; MATRIX_ELEMS];
        copy_lower(&mut dst, &src);
        let mut row = 0u32;
        while row < DOF as u32 {
            let mut col = 0u32;
            while col < DOF as u32 {
                if col <= row {
                    assert_eq!(at(&dst, row, col), at(&src, row, col));
                } else {
                    assert_eq!(at(&dst, row, col), marker, "upper entry must not move");
                }
                col += 1;
            }
            row += 1;
        }
    }

    #[test]
    fn solve_3x3_solves_an_spd_block_and_reports_breakdown() {
        // `ok` is `1.0` on success and `0.0` on breakdown; the flag boundary.
        const SOLVED: f32 = 0.5;
        // h = [[4, 1, 0], [1, 3, 1], [0, 1, 2]] (SPD), b = [1, 2, 3].
        let mut h = [0.0f32; MATRIX_ELEMS];
        put(&mut h, 0, 0, 4.0);
        put(&mut h, 1, 0, 1.0);
        put(&mut h, 1, 1, 3.0);
        put(&mut h, 2, 0, 0.0);
        put(&mut h, 2, 1, 1.0);
        put(&mut h, 2, 2, 2.0);
        let b = [1.0f32, 2.0, 3.0];
        let mut x = [0.0f32; LINEAR];
        assert!(solve_3x3(&h, &b, &mut x) > SOLVED);
        // Residual h·x must equal b (the solve is exact in exact arithmetic;
        // f32 leaves a few ulps). `h` stores the lower triangle only.
        let mut row = 0usize;
        while row < 3 {
            let mut sum = 0.0f32;
            let mut col = 0usize;
            while col < 3 {
                let entry = if col <= row {
                    h[row * DOF + col]
                } else {
                    h[col * DOF + row]
                };
                sum += entry * x[col];
                col += 1;
            }
            assert!(
                (sum - b[row]).abs() < 1e-5,
                "row {row}: {sum} != {}",
                b[row]
            );
            row += 1;
        }
        // A non-positive pivot is a breakdown, and only the linear block counts:
        // the angular half may be degenerate without affecting the solve.
        let mut h = [0.0f32; MATRIX_ELEMS];
        put(&mut h, 0, 0, 1.0);
        put(&mut h, 1, 1, -1.0);
        put(&mut h, 2, 2, 1.0);
        let mut x = [0.0f32; LINEAR];
        assert!(solve_3x3(&h, &b, &mut x) <= SOLVED);
    }

    #[test]
    // qual:allow(test_quality, no_sut) reason: "ABI pin: the constant record layout is the subject, there is no runtime object to exercise"
    fn scene_element_abi_is_reserved_at_thirty_two_words() {
        // The element record layout is part of the scene ABI: #350 fixes it at
        // 32 words so host packing and kernel cannot drift. Header (8),
        // payload (16), lam (4), pen (4) tile the record exactly: kind, four
        // vertex slots, vertex count, extra start/count.
        for (offset, expected) in [
            (SCENE_ELEMENT_KIND, 0),
            (SCENE_ELEMENT_V0, 1),
            (SCENE_ELEMENT_V1, SCENE_ELEMENT_V1),
            (SCENE_ELEMENT_VERTEX_COUNT, SCENE_ELEMENT_V0 + 4),
            (SCENE_ELEMENT_PAYLOAD, SCENE_ELEMENT_VERTEX_COUNT + 3),
            (
                SCENE_ELEMENT_LAM,
                SCENE_ELEMENT_PAYLOAD + SCENE_ELEMENT_PAYLOAD_WORDS,
            ),
            (
                SCENE_ELEMENT_PEN,
                SCENE_ELEMENT_LAM + SCENE_ELEMENT_DUAL_SLOTS,
            ),
            (
                SCENE_ELEMENT_WORDS,
                SCENE_ELEMENT_PEN + SCENE_ELEMENT_DUAL_SLOTS,
            ),
        ] {
            assert_eq!(offset, expected, "element record word {offset}");
        }
        assert_eq!(SCENE_ELEMENT_WORDS as usize * 4, 128, "128-byte record");
        assert_eq!(SCENE_ELEMENT_VERTEX_SLOTS, 4);
        assert_eq!(SCENE_ELEMENT_PAYLOAD_WORDS, 16);
        assert_eq!(SCENE_ELEMENT_DUAL_SLOTS, 4);
        // Kind codes are the `Element` enum order in `ornis-physics`.
        for (kind, expected) in [
            (ELEMENT_KIND_MEMBRANE, 0),
            (ELEMENT_KIND_BEND, 1),
            (ELEMENT_KIND_TET, 2),
            (ELEMENT_KIND_EDGE, 3),
        ] {
            assert_eq!(kind, expected, "element kind code");
        }
        // Per-kind payload layout, all inside the 16 payload words.
        for (slot, expected) in [
            (ELEMENT_MEMBRANE_DM_INV, 0),
            (ELEMENT_MEMBRANE_REST_AREA, ELEMENT_MEMBRANE_DM_INV + 4),
            (ELEMENT_MEMBRANE_MU, ELEMENT_MEMBRANE_REST_AREA + 1),
            (ELEMENT_MEMBRANE_LAMBDA, ELEMENT_MEMBRANE_MU + 1),
            (ELEMENT_MEMBRANE_DAMPING, ELEMENT_MEMBRANE_LAMBDA + 1),
            (ELEMENT_BEND_REST_ANGLE, 0),
            (ELEMENT_BEND_STIFFNESS, ELEMENT_BEND_REST_ANGLE + 1),
            (ELEMENT_BEND_DAMPING, ELEMENT_BEND_STIFFNESS + 1),
            (ELEMENT_TET_DM_INV, 0),
            (ELEMENT_TET_REST_VOLUME, ELEMENT_TET_DM_INV + 9),
            (ELEMENT_TET_MU, ELEMENT_TET_REST_VOLUME + 1),
            (ELEMENT_TET_LAMBDA, ELEMENT_TET_MU + 1),
            (ELEMENT_TET_DAMPING, ELEMENT_TET_LAMBDA + 1),
            (ELEMENT_EDGE_REST, 0),
            (ELEMENT_EDGE_STIFFNESS, ELEMENT_EDGE_REST + 1),
            (ELEMENT_EDGE_DAMPING, ELEMENT_EDGE_STIFFNESS + 1),
        ] {
            assert!(slot < SCENE_ELEMENT_PAYLOAD_WORDS, "payload word {slot}");
            assert_eq!(slot, expected, "payload word {slot}");
        }
        // The shared math reads the payload through the same length.
        assert_eq!(ELEMENT_PAYLOAD_WORDS, SCENE_ELEMENT_PAYLOAD_WORDS as usize);
        assert_eq!(MAX_ELEMENT_VERTICES, SCENE_ELEMENT_VERTEX_SLOTS as usize);
    }

    #[test]
    fn edge_vertex_terms_are_a_psd_distance_block() {
        let x0 = [0.0f32, 0.0, 0.0];
        let x1 = [2.0f32, 0.0, 0.0];
        let (rest, pen, lambda) = (1.0f32, 4.0f32, 0.5f32);
        let mut g0 = [0.0f32; 3];
        let mut h0 = [[0.0f32; 3]; 3];
        edge_vertex_terms(
            EdgeVertex {
                x0,
                x1,
                rest_length: rest,
                pen,
                lambda,
                local: 0,
            },
            &mut g0,
            &mut h0,
        );
        let mut g1 = [0.0f32; 3];
        let mut h1 = [[0.0f32; 3]; 3];
        edge_vertex_terms(
            EdgeVertex {
                x0,
                x1,
                rest_length: rest,
                pen,
                lambda,
                local: 1,
            },
            &mut g1,
            &mut h1,
        );
        // C = 1, force = 4*1 + 0.5 = 4.5 along +X.
        assert!((g0[0] + 4.5).abs() < 1e-6, "g0={g0:?}");
        assert!((g1[0] - 4.5).abs() < 1e-6, "g1={g1:?}");
        // Endpoint gradients sum to zero (translation invariance).
        for lane in 0..3 {
            assert!((g0[lane] + g1[lane]).abs() < 1e-6);
        }
        // GN Hessian: pen·nnᵀ = diag(4, 0, 0), symmetric and PSD.
        assert!((h0[0][0] - 4.0).abs() < 1e-6);
        assert_eq!(h0[1][1], 0.0);
        assert_eq!(h0[0][1], 0.0);
        assert_eq!(h0, h1);
    }

    #[test]
    fn edge_vertex_terms_are_inert_at_zero_length() {
        let x = [1.0f32, 2.0, 3.0];
        let mut grad = [0.0f32; 3];
        let mut hess = [[0.0f32; 3]; 3];
        edge_vertex_terms(
            EdgeVertex {
                x0: x,
                x1: x,
                rest_length: 0.5,
                pen: 10.0,
                lambda: 0.0,
                local: 0,
            },
            &mut grad,
            &mut hess,
        );
        assert_eq!(grad, [0.0; 3]);
        assert_eq!(hess, [[0.0; 3]; 3]);
    }

    #[test]
    fn particle_damping_stamps_diagonal_and_prev_position_residual() {
        assert_eq!(particle_damping_over_h(3.0, 0.5), 6.0);
        assert_eq!(particle_damping_over_h(0.0, 0.5), 0.0);
        assert_eq!(particle_damping_over_h(-2.0, 0.5), 0.0);

        let mut h = [0.0f32; MATRIX_ELEMS];
        let mut b = [0.0f32; DOF];
        h[7] = 10.0;
        b[3] = 4.0;
        stamp_particle_damping(&mut h, &mut b, 3.0, 0.5, [1.0, 3.0, -2.0], [0.0, 1.0, 0.5]);
        assert_eq!(h[0], 6.0);
        assert_eq!(h[7], 16.0);
        assert_eq!(h[14], 6.0);
        assert_eq!(h[1], 0.0, "off-diagonal stays untouched");
        assert_eq!(b[0], 6.0);
        assert_eq!(b[1], 12.0);
        assert_eq!(b[2], -15.0);
        assert_eq!(b[3], 4.0, "angular residual stays untouched");

        // Zero or negative rate is an exact identity on the assembled system.
        let (h0, b0) = (h, b);
        stamp_particle_damping(&mut h, &mut b, 0.0, 0.5, [9.0; 3], [1.0; 3]);
        assert_eq!(h, h0);
        assert_eq!(b, b0);
    }
}
