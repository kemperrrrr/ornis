//! Rung-3 GPU AVBD scene: host-side task assembly for the full solver step.
//!
//! Rung 1/2 (`super::avbd`) stage already-assembled 6x6 systems; rung 3 keeps
//! discovery on the host (contacts + joints are produced by
//! [`crate::avbd::AvbdEngine`]) but uploads the *whole scene* — body roster,
//! contact pairs, joints and their dual state — as one packed `f32` buffer so
//! the device kernel can re-assemble each body's 6x6 Hessian + gradient every
//! primal iteration, run the dense LDL, apply the update, and run the dual
//! update on device. See `avbd3.wgsl`.
//!
//! # Layout
//!
//! Single storage buffer `scene: array<f32>` (indices stored as exactly
//! representable `f32`, read back as `u32` via `u32(x)`). Fixed strides
//! ([`BODY_WORDS`], [`CONTACT_WORDS`], [`POINT_WORDS`], [`JOINT_WORDS`]) are
//! mirrored as WGSL `const`s; layout is pinned by `layout_tests`. Sections:
//! `bodies` → `contacts` → `points` → `joints`, each `*_off` word-aligned.
//!
//! Body scalars are captured **after** warm-start (matching the CPU sweep
//! start); `pos`/`rot` are the only fields the kernel mutates. `pos0`, `rot0`,
//! `inertial`, `inertial_rot`, `vel`, mass model, friction and sleep/solvable
//! flags are read-only inputs. Dual state (`lam`, `pen`, `roll_lam`, `stuck`,
//! joint `lam_*`, `pen_*`, `sacc`, `acc_lim`, `lim_dual`, `gear_mem`) lives in
//! `points`/`joints` and is read-write on device, read back to restore the
//! engine's warm-start state for the next step.
//!
//! # Graph coloring
//!
//! The CPU sweep is Gauss–Seidel in reverse handle order. The GPU sweep is
//! Gauss–Seidel **per color**: bodies in one color share no contact/joint edge
//! (and no gear coupling), so a whole color dispatches in parallel without
//! races, colors run sequentially. Convergence differs slightly from the CPU
//! order (documented, like rung 2 — behavioural parity, never bit-identical).

// ---------------------------------------------------------------------------
// Word strides + field offsets (mirrored in avbd3.wgsl)
// ---------------------------------------------------------------------------

/// Words per body record.
pub const BODY_WORDS: usize = 42;
/// Words per contact-pair record (points live in the `points` section).
pub const CONTACT_WORDS: usize = 10;
/// Words per contact-point record.
pub const POINT_WORDS: usize = 16;
/// Words per joint record.
pub const JOINT_WORDS: usize = 84;

// Body field offsets.
pub const BODY_POS: usize = 0;
pub const BODY_ROT: usize = 3;
pub const BODY_VEL: usize = 7;
pub const BODY_POS0: usize = 10;
pub const BODY_ROT0: usize = 13;
pub const BODY_INERTIAL: usize = 17;
pub const BODY_INERTIAL_ROT: usize = 20;
pub const BODY_INV_MASS: usize = 24;
pub const BODY_EFF_INV_MASS: usize = 25;
pub const BODY_INERTIA: usize = 26;
pub const BODY_SOLVABLE: usize = 29;
pub const BODY_ASLEEP: usize = 30;
pub const BODY_IS_SPHERE: usize = 31;
pub const BODY_RADIUS: usize = 32;
pub const BODY_ROLLING: usize = 33;
pub const BODY_TORSION: usize = 34;
pub const BODY_FRICTION: usize = 35;
pub const BODY_FRICTION_T: usize = 36;
pub const BODY_HAS_FDIR: usize = 37;
pub const BODY_FDIR: usize = 38;
// 38 + 3 = 41; pad to 42.

// Contact field offsets.
pub const CONTACT_A: usize = 0;
pub const CONTACT_B: usize = 1;
pub const CONTACT_N: usize = 2;
pub const CONTACT_MU: usize = 5;
pub const CONTACT_GAP: usize = 7;
pub const CONTACT_POINT_OFFSET: usize = 8;
pub const CONTACT_NPOINTS: usize = 9;

// Point field offsets.
pub const POINT_RA: usize = 0;
pub const POINT_RB: usize = 3;
pub const POINT_LAM: usize = 6;
pub const POINT_PEN: usize = 9;
pub const POINT_STUCK: usize = 12;
pub const POINT_ROLL_LAM: usize = 13;
// 13 + 3 = 16.

// Joint kind codes (f32 in buffer; `u32()` on read).
pub const JK_BALL: u32 = 0;
pub const JK_REVOLUTE: u32 = 1;
pub const JK_PRISMATIC: u32 = 2;
pub const JK_FIXED: u32 = 3;
pub const JK_DISTANCE: u32 = 4;
pub const JK_ROPE: u32 = 5;
pub const JK_SPRING: u32 = 6;
pub const JK_WHEEL: u32 = 7;
pub const JK_GEAR: u32 = 8;
pub const JK_SIXDOF: u32 = 9;
pub const JK_MOTOR: u32 = 10;

// AxisConfig codes.
pub const AX_FREE: u32 = 0;
pub const AX_LOCKED: u32 = 1;
pub const AX_LIMITED: u32 = 2;

// Joint field offsets.
pub const JOINT_A: usize = 0;
pub const JOINT_B: usize = 1;
pub const JOINT_KIND: usize = 2;
pub const JOINT_LIM_HAS: usize = 3;
pub const JOINT_LIM_LO: usize = 4;
pub const JOINT_LIM_HI: usize = 5;
pub const JOINT_REF_VAL: usize = 6;
pub const JOINT_SPIN_REF: usize = 7;
pub const JOINT_GRATIO: usize = 8;
pub const JOINT_GB0: usize = 9;
pub const JOINT_GB1: usize = 10;
pub const JOINT_LA: usize = 11;
pub const JOINT_LB: usize = 14;
pub const JOINT_AX_A: usize = 17;
pub const JOINT_AX_B: usize = 20;
pub const JOINT_BX_A: usize = 23;
pub const JOINT_BX_B: usize = 26;
pub const JOINT_SUSP: usize = 29;
pub const JOINT_Q_REF: usize = 31;
pub const JOINT_DREF: usize = 35;
pub const JOINT_SIX_LIN: usize = 38;
pub const JOINT_SIX_ANG: usize = 47;
pub const JOINT_ACC_LIM: usize = 56;
pub const JOINT_LIM_DUAL: usize = 57;
pub const JOINT_SACC: usize = 58;
pub const JOINT_LAM_L: usize = 64;
pub const JOINT_LAM_A: usize = 67;
pub const JOINT_PEN_L: usize = 70;
pub const JOINT_PEN_A: usize = 73;
pub const JOINT_SPRING_REST: usize = 76;
pub const JOINT_SPRING_STIFF: usize = 77;
pub const JOINT_SPRING_DAMP: usize = 78;
pub const JOINT_SPRING_ACCEL: usize = 79;
pub const JOINT_GEAR_MEM: usize = 80;
// 80 + 4 = 84.

/// Iteration count (official AVBD `ITERS`; same as CPU `step_inner`).
pub const GPU3_ITERS: u32 = 10;

/// One packed rung-3 scene ready for upload (`WgpuAvbdSolver::solve_scene`).
#[derive(Clone, Debug, Default)]
pub struct GpuAvbdScene3 {
    /// Packed `f32` words: header + bodies + contacts + points + joints.
    pub words: Vec<f32>,
    /// Word offset of the contacts section.
    pub contacts_off: usize,
    /// Word offset of the points section.
    pub points_off: usize,
    /// Word offset of the joints section.
    pub joints_off: usize,
    /// Body count.
    pub bodies: usize,
    /// Contact-pair count.
    pub contacts: usize,
    /// Joint count.
    pub joints: usize,
    /// Solvable, awake body indices ordered by color.
    pub color_bodies: Vec<u32>,
    /// `color_offsets[c]..color_offsets[c + 1]` slices `color_bodies`.
    pub color_offsets: Vec<u32>,
}

/// Readback from [`crate::gpu::WgpuAvbdSolver::solve_scene`]: the mutated
/// body poses + dual state the engine restores.
#[derive(Clone, Debug, Default)]
pub struct GpuAvbdScene3Out {
    /// Full scene after the rung-3 sweep (same layout as `words` in).
    pub words: Vec<f32>,
    /// pt4a BDF1-GPU readback: per body `BDF1_OUT_WORDS=6` linear(3)+angular(3),
    /// only meaningful for solvable-awake; empty when pt4a not produced.
    pub bdf1: Vec<f32>,
}

impl GpuAvbdScene3 {
    /// Bodies in color `c`.
    pub fn color_bodies(&self, c: usize) -> &[u32] {
        let lo = self.color_offsets[c] as usize;
        let hi = self.color_offsets[c + 1] as usize;
        &self.color_bodies[lo..hi]
    }

    /// Number of colors.
    pub fn num_colors(&self) -> usize {
        self.color_offsets.len().saturating_sub(1)
    }
}
