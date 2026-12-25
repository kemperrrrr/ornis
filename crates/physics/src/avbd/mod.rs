//! Augmented Vertex Block Descent (Giles et al, SIGGRAPH'25) rigid-body engine
//! (AVBD): a second [`crate::engine::PhysicsEngine`]
//! implementation (M1, Genesis-style engine-level modularity).
//!
//! Ports the Augmented Vertex Block Descent update rules from
//! savant117/avbd-demo3d (MIT, Giles et al, SIGGRAPH'25): per-body 6x6 SPD
//! assembly (linear + angular + cross blocks) solved with dense LDL, plus a
//! per-constraint dual (lambda/penalty) update. Contacts use the Taylor
//! constraint `C = C0*(1-alpha) + J*dq` with push-only normal clamp and a
//! joint friction-cone clamp; joints are infinite-stiffness equalities of
//! the form `C = live - alpha*C0`.
//!
//! Validated by spike `spikes/001-avbd-stack` (4-box stack stands 300 steps,
//! rest heights +-6mm, settle on step 11). Spike lessons structural here:
//! dual rules are ported, never guessed; orientation uses the official exact
//! quaternion operators (naive xyz-add + linear-diff destabilizes levers);
//! joints carry the official geometric-stiffness term (without it ball
//! joints spin up through long levers).
//!
//! # M1/M2 scope (closed) + M3 at the Engine level
//!
//! - Shapes: all pairs query through `crate::distance::shape_distance`;
//!   face-stable multi-point manifolds are built for box-involved pairs
//!   (witness is fallback only — it slides and rocks stacks); everything
//!   else solves on the witness pair (functional but tippy).
//! - Contact frames are persistent per pair (witness normals flip sign at
//!   first touch; a flipped frame turns compressive lambda tensile).
//! - Anchors follow the official merge: frozen while static grip holds
//!   (`stick`), refreshed to live geometry on slide — but never while
//!   penetrating (support first) and never for resting pairs (empty shells
//!   beyond `GEN_MARGIN`, no stale push, no lambda burn).
//! - Friction is anisotropic (ODE `fdir1`/`mu`/`mu2` parity: per-axis
//!   Coulomb coefficients on a body-A-wins frame, elliptical cone
//!   projection) plus rolling/torsion resistance (MuJoCo triple: pure
//!   couples capped by mu × normal force). Zero coefficients skip the rows
//!   entirely, so default scenes pay nothing.
//! - Joints: [`crate::joint::JointKind::Ball`], free
//!   [`crate::joint::JointKind::Revolute`] (hinge axis via two angular rows)
//!   with travel limits (one-sided accumulator rows, Box2D order) and
//!   deadbeat impulse motors (exact clamped velocity step, no dual state),
//!   [`crate::joint::JointKind::Prismatic`] (2 perp + 2 angular rows, same
//!   limit/motor drive along the slide axis),
//!   [`crate::joint::JointKind::Fixed`] (weld: ball rows + locked assembly
//!   rotation), [`crate::joint::JointKind::Distance`] (single rod row),
//!   [`crate::joint::JointKind::Wheel`] (2 perp rows + 2 angular rows about
//!   the axle (spin about it is free) + a position-level suspension spring
//!   from Box2D frequency/damping (fixed penalty, sag holds the load;
//!   zero frequency degrades to a rigid slide row); deadbeat spin motor
//!   about the axle), [`crate::joint::JointKind::Gear`] (position-level
//!   equality `coord_a + ratio*coord_b = const` over hinge/slide
//!   coordinates, closer to Box2D than the builtin velocity-only pass)
//!   and [`crate::joint::JointKind::SixDof`] (per-axis free/locked/limited
//!   rows in body A's live assembly frame, mirroring the builtin position
//!   pass; locked rows measure the twist-independent swing when exactly one
//!   axis is open, like the builtin swing hold, and the full rotation vector
//!   otherwise; limited forces in dual-owned per-axis slots) and
//!   [`crate::joint::JointKind::Motor`] (free 6-DOF velocity drive as a
//!   deadbeat impulse, like the hinge/slide motors — no position rows,
//!   the SI-only `correction` pull has no penalty counterpart here).
//!   Sleep (M2, closed): quiet dynamics freeze per body (builtin 0.15 m/s
//!   + 0.5 s parity) and wake on fresh pairs/joint edits/velocity kicks;
//!   wake propagates through live pairs (1 cm backstop), so no per-engine
//!   island pass is needed here.
//!   Substeps (M2, closed): fixed-step accumulator — the tuned core always
//!   advances in exact 1/60 s increments (120 Hz hosts alternate sim/skip,
//!   hitches replay whole steps, debt past 4 steps clamps to slow motion).
//!   TOI (M2, closed at builtin linear parity — angular sweep stays
//!   discrete: a body whose step displacement exceeds half its smallest
//!   dimension sweeps `cast_shape` and clamps to the first hit; jointed
//!   partners are excluded so joint swings never self-clamp).
//!   No-collide for pin joints (builtin `joint_pairs` parity, narrowed to
//!   Ball/Revolute/Prismatic/Distance/Wheel): jointed bodies skip contact
//!   discovery — a hinge pin passes through its mount, and contact
//!   friction there is a phantom brake on the joint. Fixed/SixDof are
//!   excluded (weld-like assemblies whose tests bury boxes by
//!   construction; there the contact is structural).
//!   Fracture (M3, at the [`crate::Engine`] level, not in this engine):
//!   the orchestrator's contact-event pass splits bodies on hard hits,
//!   uniform for both solvers; reports wait in
//!   [`crate::Engine::drain_fracture_events`] (see `tests/fracture.rs`).
//!   Penalty joints show ~10cm dynamic stretch at swing bottom; motors droop
//!   under sustained load (velocity servo); ball position-servo rows damp
//!   fast orbital motion through long levers (all bounded, tested).
//! - Sphere piles settle on floors/boxes (rolling friction helps); the tall
//!   sphere tower is closed by measurement
//!   (`avbd_tall_tower_drop_settle_holds`: 6-sphere drop-settle holds,
//!   rolling multi-point contact was not needed).
//! - No islands inside this engine (deliberate): one implicit step of 10
//!   iterations; island routing lives at the orchestrator as
//!   [`crate::RoutingKind::Islands`] (`split.rs`). Broadphase stays an O(n2)
//!   bounding-sphere prefilter inside `AvbdEngine` (honest residual).
//!   Joint swings and spinning bodies rely on the discrete phase (angular
//!   sweep covered by measurement up to 60 rad/s, same as the builtin's
//!   linear-cast limit).
//!   The pre-touch pair band (points form up to `GEN_MARGIN` before contact)
//!   is load-bearing for fast impacts: their frozen-anchor C diverges on
//!   touchdown and the penalty ramp turns it into a projection catch.
//!   Gating point creation on touch was tried and reverted (fast bodies
//!   skip the window and tunnel); gating row force on live gap was tried
//!   and reverted (broke 4 settled scenes). Near-pass phantom force inside
//!   the band stays an M2 item (needs pressure-gated friction rows).
//! - The prismatic limit chase (dual/primal accumulator race, +5.7m
//!   attractor) is knife-edge sensitive: hot-loop code motion alone flips
//!   the slider outcome. Don't churn the limit rows cosmetically; M2 must
//!   robustify (damp) the chase itself.
//! - Deformables (#348, S1-S3): 3-DOF particles swept by vertex block
//!   descent in the same iteration loop, with StVK cloth membrane +
//!   dihedral bending and Neo-Hookean tets (see `deform`). Pins are exact
//!   (zero inverse mass). Contacts (#349) add particle-particle,
//!   vertex-triangle, edge-edge and particle-rigid AVBD rows with friction,
//!   warm-started duals and a spatial-hash broadphase; rigid<->particle
//!   attachment joints are still absent (S4). The GPU deformable path
//!   (#350 M0-M4, PR #537/#547/#560/#574/#590) runs the same roster on the
//!   device: particles join the unified vertex roster, membrane, bending,
//!   tet and edge elements are staged since M3, weighted self-collision
//!   sides and particle-rigid coupling rows since M4; mass-proportional
//!   damping has no device record yet, so a damped body declines the device
//!   path. The CPU sweep stays authoritative and is what a declined scene
//!   falls back to.
//! - GPU path (`gpu` feature, opt-in and off by default): rung 3
//!   (`cs_main_multi` + `cs_main_scene_dual` from `ornis-gpu-avbd`) runs the
//!   whole primal sweep, the contact dual update (isotropic/anisotropic
//!   friction, rolling/torsion) and every joint kind on the device, with
//!   device-resident iterations and one pose/dual readback per step. It is
//!   attached through `AvbdEngine::set_gpu_multi_solver`; an unsupported
//!   scene or a dispatch failure keeps the CPU sweep and bumps
//!   `AvbdEngine::gpu_fallback_steps`.
//! - Orientation integrates with the exact exponential map
//!   (`exp(v/2)*q`, not chord Euler — the chord loses ~|w·dt|²/2 of angle
//!   per step, i.e. 0.25%/step spin decay at 10 rad/s) and differentiates
//!   with exact angle-axis recovery (`2*asin(|xyz|)`); per-step
//!   renormalization prevents long-term drift (the demo never
//!   renormalizes).

mod assembly;
mod deform;
mod joints_ext;
mod pair_csr;
mod parity;
mod rows;
mod sleep;

pub use deform::{ClothDesc, DeformHandle, DeformableBody, StrandDesc, TetDesc};
use deform::{ContactCsr, SoftContact};
pub use parity::{ParityChannel, ParityError, ParityLimits, ParityViolation};

#[cfg(test)]
mod contact_tests;
#[cfg(test)]
mod joint_tests;

pub use assembly::solve_6x6;

/// Spatial degrees of freedom per rigid body (3 linear + 3 angular):
/// every 6-vector/6x6-system in the AVBD sweep (`sacc`, constraint rows,
/// the dense LDL) is sized by this.
pub(crate) const SPATIAL_DOF: usize = 6;

/// Offset of the angular block inside 6-vectors (`sacc[3..6]`, `rhs[3..6]`,
/// the lower-right 3x3 of constraint rows): the 3 linear DOFs come first.
pub(crate) const ANGULAR_OFFSET: usize = 3;

use self::rows::{inverse_symmetric, mat3_vec, pair_allowed, shape_min_dimension};
// The GPU sweep applies a solved 6-vector exactly like `solve_body`, so the
// pose integrator is shared rather than re-derived on the device path.
pub(crate) use self::rows::quat_integrate;
// The device residual reference and `solve_body` must measure the same spin,
// so they share one implementation instead of two.
pub(crate) use self::rows::quat_diff_vec;
// The rung-3 inertial reference assembles the same world block as
// `solve_body`, so it shares the tensor assembly instead of re-deriving it.
pub(crate) use self::rows::world_inertia;

use glam::{Quat, Vec3};
use std::collections::BTreeSet;
use std::f32::consts::PI;

use crate::body::{BodyHandle, BodyType, RigidBody};
use crate::constants::CCD_TRAVEL_GATE_FRACTION;
use crate::distance::{ShapeRef, cast_shape, shape_distance};
use crate::engine::{PhysicsEngine, raycast_shape_hit};
use crate::errors::{JointError, QueryError};
use crate::joint::{AxisConfig, JointHandle, JointKind, JointMotor};
use crate::math::{Ray, RaycastHit, tangent_basis};
use crate::migration::{JointReference, JointSnapshot};
use crate::shape::Shape;
use crate::trigger::{
    CONTACT_BEGIN_SLOP, CONTACT_HIT_THRESHOLD, ContactEvent, ContactEventKind, TriggerEvent,
    TriggerEventKind,
};
/// Solver iterations per step (official default).
const ITERS: usize = 10;
/// Stabilization: only `(1-alpha)` of the step-start violation enters `C`.
const ALPHA: f32 = 0.99;
/// Warmstart decay for duals and penalties (Eq. 19).
const GAMMA: f32 = 0.999;
/// Additive penalty ramp scale (Eq. 16, official `betaLin` for linear
/// constraints AND contact rows).
const BETA: f32 = 10000.0;
/// Additive penalty ramp scale for angular rows (official `betaAng`).
/// The old code used `BETA` for the hinge/limit angular rows too: at
/// 100x the official rate an angular penalty crosses the explicit
/// stability bound (pen*dt^2/I) in a handful of holding steps and the
/// row diverges — the prismatic slider (whose bob hangs 1m off-axis,
/// i.e. whose limit row IS an angular fight through the lever) held
/// ~200 steps, then snapped to +5.7m. Contacts keep `BETA` regardless
/// of axis (official `betaLin` covers all contact rows).
const BETA_ANG: f32 = 100.0;
/// Speculative contact margin folded into the normal `C0`.
const MARGIN: f32 = 0.01;
/// Penalty clamp range (official `PENALTY_MIN/MAX`).
const PENALTY_MIN: f32 = 1.0;
const PENALTY_MAX: f32 = 1.0e10;
/// Penalty of a freshly created contact row (official: clamped up from 0).
const PENALTY_INIT: f32 = 1.0;
/// Penalty of a freshly created joint row (official: constructed at 0,
/// Eq. 19 clamps up to `PENALTY_MIN`; stiffness comes from lambda first).
const JOINT_PENALTY_INIT: f32 = 1.0;
/// Pair creation distance: witness gap below this opens a contact pair.
const GEN_MARGIN: f32 = 0.05;
/// Box-corner manifold expansion around the witness plane.
const EXPAND_SLOP: f32 = 0.005;
/// Contact-point dedup distance when expanding manifolds.
const POINT_MATCH_DIST: f32 = 0.03;
/// Dual-memory match distance for persistent points across steps.
const LAMBDA_MATCH_DIST: f32 = 0.05;
/// Constraint satisfaction tolerance: a row with `|C|` below this carries
/// no fresh violation — no dual accumulation, no penalty ramp. Positions
/// are O(1) in f32 (eps ~1.2e-7), so anything smaller is rounding dust.
/// A dust violation with a live warm force still stamps (see `row_live`):
/// only dust force on dust violation is skipped, so idle rows cannot
/// ratchet lambda or penalty into a slow runaway.
const C_EPS: f32 = 1e-7;

/// Static-friction position threshold (official `STICK_THRESH`): a point
/// whose tangential violation is below this kept its grip last step.
const STICK_THRESH: f32 = 0.00001;
/// Sleep thresholds (builtin parity: islands sleep below 0.15 m/s and
/// 0.15 rad/s): a dynamic body slower than both for [`SLEEP_TIME`] seconds
/// freezes — skipped by the sweep and BDF1, static for the solver — and
/// wakes on new contact pairs, joint add/remove, or an externally set
/// velocity. No islands: AVBD wakes per body (a settled stack sleeps as
/// individual frozen supports; a bulldozer push through an *existing* pair
/// does not propagate wake — documented M3 gap).
const SLEEP_LIN: f32 = 0.15;
const SLEEP_ANG: f32 = 0.15;
/// Midpoint / half-extent scale.
const HALF: f32 = 0.5;
const SLEEP_TIME: f32 = HALF;
/// Gated-wake thresholds (builtin `wake_on_impact` + penetration-wake
/// parity): a NEW pair wakes its sleepers only on [`WAKE_IMPACT_SPEED`] m/s
/// approach or a fresh overlap deeper than 1 cm.
const WAKE_IMPACT_SPEED: f32 = HALF;
const WAKE_PENETRATION: f32 = 0.01;

/// Angular travel slop for revolute limits (official `ANGULAR_SLOP`).
const LIMIT_SLOP_ANG: f32 = 0.005;
/// Slide travel slop for prismatic limits (official `LINEAR_SLOP`).
const LIMIT_SLOP_LIN: f32 = 0.002;
/// Cap on contact points per pair (official manifold holds 8).
const MAX_POINTS: usize = 8;
/// Cap on limit-row penalties (explicit-servo stability): a limit holds a
/// persistent bias (C = -F/pen, never converges to zero like contacts), so
/// an uncapped BETA ramp crosses the explicit stability bound pen*dt^2/m
/// (~1.4e4 for m=1) after ~150 holding steps and diverges into a growing
/// limit cycle (a slider held 150 steps, then fell through and snapped to
/// +5.7m). 1e4 holds 10N at 1mm penetration (inside the 2mm slop band, so
/// the row sleeps) with stability factor 2.8. Heavier loads sag deeper but
/// stay stable. Contacts need no cap (their C converges geometrically
/// within the step's iterations — a stable race).
const LIM_PEN_MAX: f32 = 1e4;

/// Fixed penalty of rolling/torsion rows (no dual ramp — the torque cap,
/// not the stiffness, shapes the resistance, mirroring the official
/// impulse clamp).
const ROLL_PEN: f32 = 100.0;
/// Minimum meaningful TOI displacement length (m): shorter steps carry no sweep direction, and the hit-fraction divide needs a nonzero floor — the clamped length stands in for an exactly-zero displacement without changing any nonzero trajectory.
/// The value matches [`crate::sequential_impulse`] segment floors bit-for-bit but guards a different quantity (cast displacement, not segment extent), so it keeps its own name.
const MIN_TOI_DISP_LENGTH: f32 = 1e-9;
/// Rest deadband for BDF1 angular-velocity recovery (quaternion-difference length): vectors below this are f32 dust on O(1) positions, so the body reports exactly zero spin instead of a dust angular velocity that would veto sleep and leak into motors.
/// Same value as the TOI floor with a different meaning (spin dust, not sweep length), hence a separate const.
const SPIN_REST_EPS: f32 = 1e-9;
/// CCD restitution gate (m/s of incoming normal speed): only TOI arrivals faster than this earn the one-shot restitution bounce in the clamp — slower arrivals stick and let positional correction own the rest, mirroring the builtin bounce threshold so CCD never invents energy at rest.
const CCD_BOUNCE_SPEED: f32 = 1.0;
/// A single contact point: material anchors on both bodies plus the dual
/// state. Anchors are body-local, fixed at detection (spike lesson).
/// Penalty is per-axis (official `penalty` float3): a shared penalty lets
/// the loaded axis stiffen the idle axes into lever instability.
#[derive(Clone, Debug)]
struct AvbdPoint {
    ra: Vec3,
    rb: Vec3,
    lam: [f32; ANGULAR_OFFSET],
    pen: [f32; ANGULAR_OFFSET],
    /// Static grip held last step (official `stick`): anchors stay frozen.
    /// Rolling/sliding points refresh anchors to live geometry (otherwise a
    /// spinning body's frozen lever orbits and pumps energy).
    stuck: bool,
    /// Rolling/torsion dual memory `[roll_t1, roll_t2, spin_n]` (MuJoCo
    /// triple parity; fixed penalty, torque-capped, no ramp).
    roll_lam: [f32; ANGULAR_OFFSET],
}

/// Contact pair: two bodies, one normal frame, up to [`MAX_POINTS`] points.
#[derive(Clone, Debug)]
struct AvbdPair {
    a: usize,
    b: usize,
    n: Vec3,
    /// Coulomb coefficients along the frame tangents `[t1, t2]`
    /// (isotropic pairs carry `[mu, mu]`).
    mu: [f32; 2],
    /// Pre-step witness gap (`shape_distance`, signed: negative =
    /// penetrating). Drives the separated-damper rule: open pairs react
    /// with velocity only, touching pairs with the full Taylor spring.
    gap: f32,
    points: Vec<AvbdPoint>,
}

/// Joint row model selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AvbdJointKind {
    Ball,
    Revolute,
    Prismatic,
    Fixed,
    Distance,
    /// One-sided distance row (pulls past the maximum, ignores slack).
    Rope,
    /// Compliant distance row about the spec rest length (position-level
    /// spring, wheel-suspension discipline; carries no dual state).
    Spring,
    Wheel,
    Gear,
    SixDof,
    /// Free 6-DOF velocity drive (no position rows — the drive acts as a
    /// deadbeat impulse in `motor_impulse`, like the hinge/slide motors;
    /// the SI-only `correction` pull has no penalty counterpart here).
    Motor,
}

/// One gear side: referenced bodies, world axis, anchor levers and the
/// live coordinate. `kind` selects torque (revolute) vs force
/// (prismatic) gradients (mirrors the builtin `GearSideData`, minus the
/// velocity terms AVBD doesn't need — BDF1 carries velocity).
struct GearSide {
    a: usize,
    b: usize,
    kind: crate::flags::CoordKind,
    axis: Vec3,
    ra: Vec3,
    rb: Vec3,
    coord: f32,
}

/// Assembly-frame axes for SixDof rows (body A's X/Y/Z, world-projected
/// per solve like the builtin `FRAME`).
const SIXDOF_FRAME: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// Equality-constraint joint (ball anchor rows + optional hinge axis rows).
/// Per-axis penalties (official float3s): sharing one penalty across rows
/// lets the loaded row drive idle rows (via long levers) unstable.
#[derive(Clone, Debug)]
struct AvbdJoint {
    a: usize,
    b: usize,
    la: Vec3,
    lb: Vec3,
    ax_a: Vec3,
    ax_b: Vec3,
    /// Wheel spin axle in each body's local frame (orthogonalized against
    /// the suspension at creation); unused by other kinds.
    bx_a: Vec3,
    bx_b: Vec3,
    /// Wheel spring `[frequency_hz, damping_ratio]` (Box2D semantics);
    /// unused by other kinds.
    susp: [f32; 2],
    kind: AvbdJointKind,
    /// Original joint spec (mirrors the builtin stored `kind`): lets the
    /// `Engine` orchestrator migrate joints across solvers without loss.
    spec: JointKind,
    /// Travel reference: revolute reference twist (rad), prismatic reference
    /// length (m), distance rest length (m); unused otherwise.
    ref_val: f32,
    /// Wheel axle twist at assembly (rad): the position reference for an
    /// axle servo (the SI engine keeps the same value in its
    /// `reference_angle`). Unused by every other kind.
    spin_ref: f32,
    /// Fixed-joint assembly relative rotation (`qa^-1 * qb` at creation).
    q_ref: Quat,
    /// Travel window `[min, max]` (revolute rad / prismatic m); `None` = free.
    lim: Option<[f32; 2]>,
    /// Servo drive `[target_speed, max_force_or_torque]`; `None` = unpowered.
    mot: Option<[f32; 2]>,
    /// Generalized motor override (`set_joint_motor`: revolute, prismatic
    /// and wheel-axle joints). `Some` replaces the spec motor in
    /// `motor_impulse`; `None` resumes the spec motor. Spring joints carry
    /// their motor inline in the spec and never use this slot.
    servo: Option<JointMotor>,
    /// One-sided limit accumulator (mirrors the official `acc_limit`).
    acc_lim: f32,
    /// Dual-side limit state (official joint `updateDual` discipline):
    /// the prismatic limit force lives here (`lambda = F`: recomputed from
    /// current positions, stored, warmstarted by the primal). The revolute
    /// limit keeps the legacy `acc_lim` accumulator (verified by the hinge
    /// test; unifying both rows onto this slot regressed it 0.50 → 0.63 —
    /// the hinge window is entered ballistically, not held under load, so
    /// the accumulator's faster bite wins there).
    lim_dual: f32,
    /// Gear references: indices into `joints` of the two coordinated
    /// (revolute/prismatic) joints; `ref_val` holds the assembly constant.
    gb: [usize; 2],
    /// Gear transmission ratio (`coord_a + ratio * coord_b = const`).
    gratio: f32,
    /// Continuous gear-side coordinates `(prev_raw, prev_cont)` per
    /// referenced joint: hinge twists wrap to `[-PI, PI]`, so a multi-turn
    /// drive would teleport the ratio residual by `2*PI` (measured:
    /// violent snap when arm A crosses PI, chaos-dependent recovery).
    /// Refreshed once per step in `update_gear_mem`; `gear_sides` unwraps
    /// the live raw coordinate against it (per-step motion is always a
    /// fraction of PI, so the unwrap stays correct all step).
    gear_mem: Option<([f32; 2], [f32; 2])>,
    /// SixDof per-axis config in body A's assembly frame (linear X/Y/Z).
    six_lin: [AxisConfig; ANGULAR_OFFSET],
    /// SixDof per-axis config in body A's assembly frame (angular X/Y/Z).
    six_ang: [AxisConfig; ANGULAR_OFFSET],
    /// SixDof/Fixed assembly anchor separation in A's frame
    /// (`qa^-1 * ((pb+rb)-(pa+ra))` at creation); locked linear axes
    /// measure drift relative to this.
    dref: Vec3,
    /// SixDof one-sided limit forces, dual-owned (slots 0..3 linear X/Y/Z,
    /// 3..6 angular): warmstarted by the primal, committed by the dual —
    /// same discipline as `lim_dual`, one slot per limited axis.
    sacc: [f32; SPATIAL_DOF],
    lam_l: [f32; ANGULAR_OFFSET],
    lam_a: [f32; ANGULAR_OFFSET],
    pen_l: [f32; ANGULAR_OFFSET],
    pen_a: [f32; ANGULAR_OFFSET],
}

/// Read-only discovery bundle for one candidate pair: everything the
/// sequential merge needs, nothing it writes. Discovery is a pure
/// function of the step-top state, so the thread schedule cannot leak
/// into the pairs (the M2 Strong-Confluence claim for AVBD).
struct Discovered {
    ia: usize,
    ib: usize,
    trigger: bool,
    exists: bool,
    normal: Vec3,
    mu: [f32; 2],
    signed: f32,
    fresh: Vec<(Vec3, Vec3)>,
    wake_vote: bool,
}
/// Why the device sweep declined a step and used the CPU instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuFallbackReason {
    /// A joint or contact mode is not represented by the device scene.
    UnsupportedScene,
    /// Contact indices or adjacency cannot cross the device ABI.
    SceneLayout,
    /// Systems, rows, or packed scene exceed their allocated capacity.
    Capacity,
    /// Host staging violated a scene/state invariant.
    Invariant,
    /// The device does not expose a required limit.
    DeviceLimit,
    /// Device dispatch or readback failed.
    Dispatch,
}

#[cfg(feature = "gpu")]
const GPU_PAIR_INCIDENCES: usize = 2;

/// Packed device scene plus each body's contact-pair and joint CSR ranges.
#[cfg(feature = "gpu")]
pub type GpuContactSceneStaging = (
    crate::gpu::GpuContactScene,
    Vec<(u32, u32)>,
    Vec<(u32, u32)>,
);

#[cfg(feature = "gpu")]
enum GpuColoredSweep {
    HostDual,
    DeviceScene {
        scene: crate::gpu::GpuContactScene,
        rollback: SweepRollback,
    },
}

/// Host state a failed device attempt must restore.
///
/// Rigid bodies carry pose and both velocities (the separated damper reads
/// them); particles carry positions only (their velocities are BDF1-derived
/// after the step, and the device never writes them).
#[cfg(feature = "gpu")]
struct SweepRollback {
    bodies: Vec<(Vec3, Quat, Vec3, Vec3)>,
    particles: Vec<Vec3>,
}

/// One staged colour: per-body systems, flattened compatibility rows and the
/// compacted vertex index list (#350 M4; empty = identity dispatch).
#[cfg(feature = "gpu")]
type StagedColour = (
    Vec<crate::gpu::GpuAvbdMultiSystem>,
    Vec<crate::gpu::GpuAvbdRow>,
    Vec<u32>,
);

/// Device tail of one joint record that only a gear fills: coordinated joint
/// indices, transmission ratio and the step-start phase memory.
#[cfg(feature = "gpu")]
#[derive(Clone, Copy)]
struct GpuGearTail {
    gb: [u32; 2],
    ratio: f32,
    phase_raw: [f32; 2],
    phase_cont: [f32; 2],
}

#[cfg(feature = "gpu")]
impl GpuGearTail {
    /// Empty tail for every non-gear joint.
    const NEUTRAL: Self = Self {
        gb: [0; 2],
        ratio: 0.0,
        phase_raw: [0.0; 2],
        phase_cont: [0.0; 2],
    };
}

/// How one step's solver iteration loop is executed.
#[cfg(feature = "gpu")]
enum IterationPlan {
    /// The device ran every iteration in one submission.
    Device,
    /// No colour has work: only the host dual update runs per iteration.
    HostDual,
    /// Authoritative CPU sweep: no solver attached, unsupported scene or a
    /// device failure that was rolled back.
    Cpu,
}

#[cfg(feature = "gpu")]
fn gpu_dispatch_fallback_reason(error: &crate::gpu::GpuDispatchError) -> GpuFallbackReason {
    use crate::gpu::GpuDispatchError as Error;
    match error {
        Error::SceneTooLarge { .. } | Error::CapacityExceeded { .. } => GpuFallbackReason::Capacity,
        Error::SceneLayout(_)
        | Error::SceneRequired
        | Error::StateKindMismatch
        | Error::SceneSnapshotMismatch
        | Error::SceneStatePoisoned
        | Error::UnknownDofKind { .. }
        | Error::UnsupportedParticleRow { .. } => GpuFallbackReason::Invariant,
        Error::StorageBufferLimit { .. }
        | Error::WorkgroupLimit { .. }
        | Error::SlotAlignment { .. } => GpuFallbackReason::DeviceLimit,
        Error::MapFailed(_)
        | Error::RangeUnavailable(_)
        | Error::CallbackLost
        | Error::PollFailed(_) => GpuFallbackReason::Dispatch,
    }
}

/// AVBD rigid-body engine; see the module docs for formulation and scope.
///
/// Bodies are stored in handle order (`swap_remove` on removal, exactly like
/// [`crate::engine::SequentialImpulseEngine`]); contacts and joints remap the
/// same way. Single-threaded, hence deterministic by construction.
#[derive(Clone, Debug)]
pub struct AvbdEngine {
    gravity: Vec3,
    bodies: Vec<RigidBody>,
    /// Deformable bodies (cloth/tets): a registry independent of the rigid
    /// table, swept by vertex block descent inside the iteration loop.
    deformables: Vec<DeformableBody>,
    /// Contacts between deformable particles and against rigid bodies (#349),
    /// regenerated each step with warm-started AVBD duals.
    soft_contacts: Vec<SoftContact>,
    /// Particle -> contact CSR over the flat deformable roster.
    soft_particle_csr: ContactCsr,
    /// Rigid body -> contact CSR.
    soft_rigid_csr: ContactCsr,
    /// Flat position snapshot of all deformable particles, refreshed per
    /// iteration so cross-body contacts see the Gauss-Seidel order.
    deform_positions: Vec<Vec3>,
    /// Flat step-start position snapshot (constant within a step).
    deform_prev: Vec<Vec3>,
    /// Flat base offset of each deformable body in `deform_positions`.
    deform_base: Vec<u32>,
    pairs: Vec<AvbdPair>,
    /// Body→pair CSR over `pairs`, rebuilt lazily after any pair-list change
    /// so the primal sweep visits only a body's own rows.
    pair_csr: pair_csr::PairCsr,
    joints: Vec<AvbdJoint>,
    prev_touch: BTreeSet<(usize, usize)>,
    prev_trigger: BTreeSet<(usize, usize)>,
    contact_events: Vec<ContactEvent>,
    trigger_events: Vec<TriggerEvent>,
    pos0: Vec<Vec3>,
    rot0: Vec<Quat>,
    inertial: Vec<Vec3>,
    inertial_rot: Vec<Quat>,
    pre_vel: Vec<Vec3>,
    /// Per-body sleep timers (seconds below thresholds) and frozen flags.
    sleep_timer: Vec<f32>,
    asleep: Vec<bool>,
    /// Post-step poses of the previous substep (driver baseline): the
    /// engine never integrates kinematic bodies, so any change here is a
    /// driver teleport. `step_inner` rewinds kinematic `pos0`/`rot0` to
    /// these so contact/joint rows see driver motion as within-step `dq`
    /// at full strength.
    prev_pos: Vec<Vec3>,
    prev_rot: Vec<Quat>,
    /// Fixed-step accumulator (seconds of host time awaiting simulation):
    /// the core always advances in exact `DT_STEP` increments, so 120 Hz
    /// hosts alternate sim/skip and hitch frames catch up — wall speed is
    /// exact on average without touching the tuned single-step dynamics.
    time_debt: f32,
    /// Opt-in legacy GPU AVBD attachment (rung 1, `gpu` feature): set via
    /// [`AvbdEngine::set_gpu_avbd`], default off. The stub never dispatches
    /// (`runs_on_device` is `false`), so attaching it changes no trajectory
    /// and does not count a GPU fallback; device work attaches through
    /// [`AvbdEngine::set_gpu_multi_solver`] instead.
    #[cfg(feature = "gpu")]
    gpu_avbd: Option<crate::gpu::GpuAvbdStub>,
    /// Opt-in rung-3 device solver for the primal sweep
    /// ([`AvbdEngine::set_gpu_multi_solver`]); default off. Shared behind
    /// `Arc` because the engine is `Clone` and a device is one object, not a
    /// per-engine copy.
    #[cfg(feature = "gpu")]
    gpu_multi_solver: Option<std::sync::Arc<crate::gpu::WgpuAvbdMultiSolver>>,
    /// Whether the step loop should attempt the device sweep. Cleared for the
    /// rest of a step when the device path fails, so one failure costs one
    /// CPU fallback, not one per iteration.
    #[cfg(feature = "gpu")]
    gpu_sweep_attached: bool,
    /// Cached graph colouring for the current exact edge list. Recomputed when
    /// topology changes; reused across the `ITERS` sweeps of one step.
    #[cfg(feature = "gpu")]
    gpu_color_cache: Option<(Vec<crate::gpu::GpuAvbdEdge>, crate::gpu::GpuAvbdColoring)>,
    /// Per-step cache for the all-scene support check.
    #[cfg(feature = "gpu")]
    gpu_support_cache: Option<bool>,
    /// Last reason the device sweep declined work, for diagnostics only.
    #[cfg(feature = "gpu")]
    gpu_last_fallback_reason: Option<GpuFallbackReason>,
    /// Original staging/device error associated with the last fallback.
    #[cfg(feature = "gpu")]
    gpu_last_fallback_error: Option<String>,
    /// Set by `step_inner` when any iteration of the current step ran on the
    /// CPU because the device path was unavailable; consumed (and reset) by
    /// `step_cpu` so the fallback counter is per completed step.
    #[cfg(feature = "gpu")]
    gpu_step_fell_back: bool,
    /// Completed steps that fell back to CPU while a device solver was
    /// attached and attempted work (observability for the opt-in flag; never
    /// a physics input). The inert rung-1 stub never counts here.
    #[cfg(feature = "gpu")]
    gpu_fallback_steps: u64,
    /// Optional wall-clock split of the device path, enabled by benchmarks
    /// through [`AvbdEngine::set_gpu_profile`]. Never a physics input.
    #[cfg(feature = "gpu")]
    gpu_profile: Option<crate::gpu::GpuStepProfile>,
}

impl AvbdEngine {
    /// Bodies in handle order, cloned for solver migration (`Engine`
    /// re-registers them 1:1, so handles stay valid across the switch).
    pub(crate) fn bodies_snapshot(&self) -> Vec<RigidBody> {
        // Sleepers migrate awake with their mass model restored (warm-start
        // state never migrates anyway, and a zeroed inverse mass must not
        // leak into the new engine).
        self.bodies
            .iter()
            .enumerate()
            .map(|(h, b)| {
                let mut c = b.clone();
                // `asleep` may lag `bodies` (it only grows on sleep
                // transitions) — a missing entry means awake.
                if self.asleep.get(h).copied().unwrap_or(false) && c.body_type == BodyType::Dynamic
                {
                    c.restore_sleep_triple();
                }
                c
            })
            .collect()
    }

    /// Driver poses at the previous completed step (new bodies use their pose).
    pub(crate) fn body_baselines(&self) -> Vec<crate::broadphase::PrevPose> {
        self.bodies
            .iter()
            .enumerate()
            .map(|(h, b)| crate::broadphase::PrevPose {
                pos: self.prev_pos.get(h).copied().unwrap_or(b.position),
                rot: self.prev_rot.get(h).copied().unwrap_or(b.orientation),
            })
            .collect()
    }

    /// Restore a driver's within-step motion baseline after rebuilding.
    pub(crate) fn restore_body_baseline(
        &mut self,
        h: crate::body::BodyHandle,
        pose: crate::broadphase::PrevPose,
    ) {
        self.ensure_scratch();
        let h = h.index();
        if h < self.bodies.len() {
            self.prev_pos[h] = pose.pos;
            self.prev_rot[h] = pose.rot;
        }
    }

    /// Completed-step event baseline for transparent solver migration.
    pub(crate) fn event_state(&self) -> crate::migration::EventState {
        crate::migration::EventState {
            contacts: self
                .prev_touch
                .iter()
                .copied()
                .map(|(a, b)| {
                    (
                        crate::body::BodyHandle::from(a),
                        crate::body::BodyHandle::from(b),
                    )
                })
                .collect(),
            triggers: self
                .prev_trigger
                .iter()
                .copied()
                .map(|(a, b)| {
                    (
                        crate::body::BodyHandle::from(a),
                        crate::body::BodyHandle::from(b),
                    )
                })
                .collect(),
        }
    }

    /// Seed a rebuilt solver without manufacturing a new contact/trigger begin.
    pub(crate) fn restore_event_state(&mut self, state: crate::migration::EventState) {
        self.prev_touch = state
            .contacts
            .into_iter()
            .map(|(a, b)| (a.index(), b.index()))
            .collect();
        self.prev_trigger = state
            .triggers
            .into_iter()
            .map(|(a, b)| (a.index(), b.index()))
            .collect();
    }

    /// Number of live joints in dense handle order.
    pub(crate) fn joint_count(&self) -> usize {
        self.joints.len()
    }

    /// Physical joint state in handle order; numerical warm starts stay local.
    pub(crate) fn joint_snapshots(&self) -> Vec<JointSnapshot> {
        self.joints
            .iter()
            .map(|j| {
                let mut reference = JointReference {
                    rotation: j.q_ref,
                    anchor_delta: j.dref,
                    ..JointReference::default()
                };
                match j.kind {
                    AvbdJointKind::Revolute => {
                        reference.angle = crate::invariants::Radians(j.ref_val);
                    }
                    AvbdJointKind::Wheel => {
                        // Slide length rides `length`, axle twist `angle`
                        // (the SI engine keeps the same split).
                        reference.length = crate::invariants::Meters(j.ref_val);
                        reference.angle = crate::invariants::Radians(j.spin_ref);
                    }
                    AvbdJointKind::Prismatic => {
                        reference.length = crate::invariants::Meters(j.ref_val);
                    }
                    // Rope constraint constant IS the maximum (like the
                    // distance rest length and the gear constant); spring
                    // rest rides in the spec motor, not the reference.
                    AvbdJointKind::Distance | AvbdJointKind::Rope | AvbdJointKind::Gear => {
                        reference.distance = crate::invariants::Meters(j.ref_val);
                    }
                    _ => {}
                }
                if j.kind == AvbdJointKind::Gear
                    && let Some((a, b)) = self.gear_sides(j)
                {
                    // Rebase continuous gear phase into the new engine's raw
                    // chart without changing the current constraint error.
                    let raw = |r: usize| {
                        let side = &self.joints[r];
                        Self::joint_coordinate(side, &self.bodies[side.a], &self.bodies[side.b])
                            .unwrap_or(0.0)
                    };
                    reference.distance.0 -=
                        (a.coord - raw(j.gb[0])) + j.gratio * (b.coord - raw(j.gb[1]));
                }
                JointSnapshot {
                    a: crate::body::BodyHandle::from(j.a),
                    b: crate::body::BodyHandle::from(j.b),
                    spec: j.spec,
                    reference,
                    servo: j.servo,
                }
            })
            .collect()
    }

    /// Restore the assembly pose after creating a migrated joint.
    pub(crate) fn restore_joint_reference(&mut self, h: JointHandle, r: JointReference) {
        let Some(j) = self.joints.get_mut(h.index()) else {
            return;
        };
        j.q_ref = r.rotation;
        j.dref = r.anchor_delta;
        if j.kind == AvbdJointKind::Wheel {
            j.spin_ref = r.angle.0;
        }
        j.ref_val = match j.kind {
            AvbdJointKind::Revolute => r.angle.0,
            AvbdJointKind::Prismatic | AvbdJointKind::Wheel => r.length.0,
            AvbdJointKind::Distance | AvbdJointKind::Gear => r.distance.0,
            // Rope maximum and spring rest ride in the spec (immutable
            // after creation) — restoring the assembly length here would
            // clobber them. Ball, Fixed and SixDof need nothing either.
            _ => j.ref_val,
        };
    }

    /// Local-space body read: `h` is an AVBD-table index, not a global handle.
    /// Thin reinterpretation over [`PhysicsEngine::get_body`]; same lookup.
    pub(crate) fn get_body_local(&self, h: crate::body::LocalAvbdBody) -> Option<&RigidBody> {
        self.bodies.get(h.index())
    }

    /// Local-space body write: `h` is an AVBD-table index, not a global handle.
    pub(crate) fn get_body_mut_local(
        &mut self,
        h: crate::body::LocalAvbdBody,
    ) -> Option<&mut RigidBody> {
        self.bodies.get_mut(h.index())
    }

    /// Local-space wake: `h` is an AVBD-table index, not a global handle.
    pub(crate) fn wake_body_local(&mut self, h: crate::body::LocalAvbdBody) {
        if h.index() < self.bodies.len() {
            self.wake_body(h.index());
        }
    }

    /// Local-space baseline restore: `h` is an AVBD-table index.
    pub(crate) fn restore_body_baseline_local(
        &mut self,
        h: crate::body::LocalAvbdBody,
        pose: crate::broadphase::PrevPose,
    ) {
        self.restore_body_baseline(crate::body::BodyHandle::from(h), pose);
    }

    /// Local-space joint restore: `h` is an AVBD-table index.
    pub(crate) fn restore_joint_reference_local(
        &mut self,
        h: crate::joint::LocalAvbdJoint,
        r: JointReference,
    ) {
        self.restore_joint_reference(JointHandle::from(h), r);
    }

    /// Generalized motor override on an assembled joint (see
    /// [`crate::joint::JointMotor`]): `Some` replaces the spec motor for
    /// the deadbeat drive in `motor_impulse`, `None` clears the override.
    /// Only revolute, prismatic and wheel joints take a motor; spring
    /// joints carry theirs inline in the spec. Wakes both members.
    ///
    /// # Errors
    ///
    /// [`crate::errors::JointError::UnknownRef`] for a stale handle,
    /// `Unsupported` for a joint kind without a driven axis, `NonFinite`
    /// for an invalid motor (see `crate::migration::validate_motor`).
    pub fn set_joint_motor(
        &mut self,
        handle: JointHandle,
        motor: Option<JointMotor>,
    ) -> Result<(), JointError> {
        use crate::errors::JointError;
        if let Some(m) = motor {
            crate::migration::validate_motor(&m)?;
        }
        let Some(j) = self.joints.get(handle.index()) else {
            return Err(JointError::UnknownRef {
                handle: handle.index(),
            });
        };
        if !matches!(
            j.kind,
            AvbdJointKind::Revolute | AvbdJointKind::Prismatic | AvbdJointKind::Wheel
        ) {
            return Err(JointError::Unsupported {
                detail: "set_joint_motor needs a revolute, prismatic or wheel joint".to_string(),
            });
        }
        self.joints[handle.index()].servo = motor;
        let (a, b) = (self.joints[handle.index()].a, self.joints[handle.index()].b);
        self.wake_body(a);
        self.wake_body(b);
        Ok(())
    }

    /// Current motor override of a joint (`None` = spec motor applies, if
    /// any). `None` for an invalid handle.
    pub fn joint_motor(&self, handle: JointHandle) -> Option<JointMotor> {
        self.joints.get(handle.index())?.servo
    }

    /// Restore the motor override after a solver migration (verbatim).
    pub(crate) fn restore_joint_motor(&mut self, h: JointHandle, motor: Option<JointMotor>) {
        if let Some(j) = self.joints.get_mut(h.index()) {
            j.servo = motor;
        }
    }

    /// Local-space motor restore: `h` is an AVBD-table index.
    pub(crate) fn restore_joint_motor_local(
        &mut self,
        h: crate::joint::LocalAvbdJoint,
        motor: Option<JointMotor>,
    ) {
        self.restore_joint_motor(JointHandle::from(h), motor);
    }

    /// Local-space motor override: `h` is an AVBD-table index.
    pub(crate) fn set_joint_motor_local(
        &mut self,
        h: crate::joint::LocalAvbdJoint,
        motor: Option<JointMotor>,
    ) -> Result<(), JointError> {
        self.set_joint_motor(JointHandle::from(h), motor)
    }

    /// Local-space joint creation: inputs and output are AVBD-table indices.
    /// Returns the local joint handle (a lossless `u32` reinterpretation of
    /// the engine's dense [`JointHandle`]).
    pub(crate) fn add_joint_local(
        &mut self,
        a: crate::body::LocalAvbdBody,
        b: crate::body::LocalAvbdBody,
        spec: JointKind,
    ) -> Result<crate::joint::LocalAvbdJoint, JointError> {
        self.add_joint(
            crate::body::BodyHandle::from(a),
            crate::body::BodyHandle::from(b),
            spec,
        )
        .map(crate::joint::LocalAvbdJoint::from)
    }

    /// Dense removal also removes dependent gears before remapping survivors.
    fn retain_joints(&mut self, removed: Vec<bool>) {
        let kinds: Vec<_> = self.joints.iter().map(|j| j.spec).collect();
        let remap = crate::migration::joint_remap(&kinds, removed);
        let mut old = 0;
        self.joints.retain_mut(|j| {
            let keep = remap[old].is_some();
            old += 1;
            if keep {
                crate::migration::remap_gear(&mut j.spec, &remap);
                if let JointKind::Gear {
                    joint_a, joint_b, ..
                } = j.spec
                {
                    j.gb = [joint_a.index(), joint_b.index()];
                }
            }
            keep
        });
    }

    /// Dynamic bodies currently frozen by sleep (observability for tests
    /// and the 16.7 ms budget: sleepers skip the sweep and BDF1).
    pub fn sleeping_count(&self) -> usize {
        self.asleep.iter().filter(|&&s| s).count()
    }

    /// Attach (`Some`) or detach (`None`) the legacy rung-1 GPU AVBD stub
    /// (`gpu` feature). Default off.
    ///
    /// The stub never dispatches: `runs_on_device` is `false` by construction,
    /// so attaching it changes no trajectory and does **not** move
    /// [`AvbdEngine::gpu_fallback_steps`] — a fallback is only counted when a
    /// device solver was actually attempted and the CPU took over. Device
    /// work attaches through [`AvbdEngine::set_gpu_multi_solver`].
    // qual:allow(dry, boilerplate) reason: "intentional opt-in setter matching set_gpu_multi_solver; no duplicated solver policy"
    #[cfg(feature = "gpu")]
    pub fn set_gpu_avbd(&mut self, stub: Option<crate::gpu::GpuAvbdStub>) {
        self.gpu_avbd = stub;
    }

    /// Whether the legacy rung-1 stub is attached (opt-in flag state, not
    /// device execution — the stub never dispatches).
    #[cfg(feature = "gpu")]
    pub fn gpu_avbd_enabled(&self) -> bool {
        self.gpu_avbd.is_some()
    }

    /// Attach (`Some`) or detach (`None`) the opt-in rung-3 device solver.
    ///
    /// Runs the primal sweep, isotropic contact dual-update and supported
    /// joint dual-update on the device, ordered by graph colour
    /// (`AvbdEngine::gpu_colored_sweep`) so it reproduces the CPU sweep's
    /// Gauss–Seidel coupling rather than a Jacobi approximation. All colours,
    /// both dual domains and every solver iteration share one submission;
    /// poses and dual state are read back once per step.
    ///
    /// Scenes the staging cannot express are declined, not silently degraded:
    /// a joint kind outside the staged set (see
    /// [`AvbdEngine::gpu_scene_supported`]), a dispatch failure, or a scene that
    /// outgrows the solver's buffers all keep the CPU sweep and bump
    /// [`AvbdEngine::gpu_fallback_steps`]. Bodies the CPU sweep would skip
    /// (static, kinematic, sleeping) are masked out and never written back.
    ///
    /// **Default stays off.** One step uses one submission and one pose
    /// readback for at most 64 populated colours; more colours are a typed
    /// capacity fallback (an accepted limit, see `MAX_COLOR_SLOTS`). Host
    /// discovery, colouring, system assembly and scene staging run once per
    /// step. No performance advantage over CPU is implied without the separate
    /// benchmark results.
    #[cfg(feature = "gpu")]
    pub fn set_gpu_multi_solver(
        &mut self,
        solver: Option<std::sync::Arc<crate::gpu::WgpuAvbdMultiSolver>>,
    ) {
        self.gpu_sweep_attached = solver.is_some();
        self.gpu_multi_solver = solver;
    }

    /// Run the whole solver iteration loop on the device, ordered by graph
    /// colour.
    ///
    /// Returns `None` when no solver is attached, the scene is unsupported or
    /// dispatch/readback fails, so the caller falls back to the CPU sweep.
    ///
    /// The CPU sweep is Gauss–Seidel: each body reads the poses its
    /// predecessors just wrote. A single all-bodies dispatch is Jacobi instead
    /// — every body solves from the same snapshot, so a contact's two ends
    /// correct independently within one iteration. That is a different
    /// dynamics, not a different implementation of the same one.
    ///
    /// Sweeping one colour at a time restores the coupling: bodies in a colour
    /// share no edge, so they can solve in parallel. Per-colour bind-group slots
    /// keep systems and rows distinct while one shared device pose buffer carries
    /// each colour's results into the next. Colour grouping can converge
    /// differently from the CPU's reverse sequential order, so the contract is
    /// trajectory parity in tolerance rather than an identical iteration trace.
    ///
    /// `iters` iterations of the whole colour sequence plus both dual domains
    /// are encoded into one submission: the kernel rebuilds rows from live
    /// device poses and updates packed dual state in place, so nothing returns
    /// to the host between iterations. Only the final poses and dual state are
    /// read back. If dispatch or readback fails, the sweep restores the
    /// iteration-start poses and velocities before returning `None`. The
    /// subsequent CPU sweep is reproducible and the fallback is counted once in
    /// `gpu_fallback_steps`.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one staging → submit → readback sequence; splitting it would hand out half a submission"
    fn gpu_colored_sweep(&mut self, iters: u32) -> Option<GpuColoredSweep> {
        let started = std::time::Instant::now();
        let profiling = self.gpu_profile.is_some();
        let solver = self.gpu_multi_solver.clone()?;
        if !self.gpu_scene_supported_cached() {
            return None;
        }
        let (coloring, active) = (self.gpu_coloring_cached(), self.gpu_vertex_active());
        let colors = coloring.color_count();
        // Nothing awake and no constraint to stamp is a successful no-op, not
        // a fallback. Reporting one made a settled stack count 180 fallbacks.
        if colors == 0 || !active.iter().any(|a| *a) {
            return Some(GpuColoredSweep::HostDual);
        }
        // Pair/point data and dual state stay unchanged between iterations:
        // the device updates the packed dual region in place. Pack and upload
        // them once; only per-colour systems differ between dispatches.
        let (scene, pair_ranges, joint_ranges) = self
            .gpu_contact_scene()
            .map_err(|error| {
                self.gpu_record_fallback(GpuFallbackReason::SceneLayout, error.to_string());
            })
            .ok()?;
        let scene_id = solver
            .upload_scene(&scene)
            .map_err(|error| {
                let reason = gpu_dispatch_fallback_reason(&error);
                self.gpu_record_fallback(reason, error.to_string());
            })
            .ok()?;
        // A failure after upload or dispatch must not leak device poses into
        // the authoritative CPU sweep. Keep velocities too: they are part of
        // the next separated-damper snapshot even though the primal kernel does
        // not write them directly.
        let rollback = SweepRollback {
            bodies: self
                .bodies
                .iter()
                .map(|body| {
                    (
                        body.position,
                        body.orientation,
                        body.velocity,
                        body.angular_velocity,
                    )
                })
                .collect(),
            particles: self.gpu_particle_positions(),
        };
        let poses = self.gpu_vertex_poses();
        let mut particle_poses: Vec<crate::gpu::GpuAvbdPose> =
            poses.iter().skip(self.bodies.len()).copied().collect();
        let mut measured = None;
        let result = (|| -> Result<crate::gpu::GpuContactScene, (GpuFallbackReason, String)> {
            let staged = self.gpu_stage_colours(&solver, &coloring, &pair_ranges, &joint_ranges)?;
            let colors: Vec<_> = staged
                .iter()
                .map(|(systems, rows, indices)| {
                    crate::gpu::GpuAvbdColorInput::with_indices(systems, rows, indices)
                })
                .collect();
            let host_staging = started.elapsed();
            let scene = if profiling {
                let (scene, sweep) = solver
                    .sweep_color_iterations_vertices_profiled(
                        &mut self.bodies,
                        &mut particle_poses,
                        &poses,
                        &colors,
                        scene_id,
                        &active,
                        DT_STEP,
                        iters,
                    )
                    .map_err(|error| (gpu_dispatch_fallback_reason(&error), error.to_string()))?;
                measured = Some((host_staging, sweep));
                scene
            } else {
                solver
                    .sweep_color_iterations_vertices(
                        &mut self.bodies,
                        &mut particle_poses,
                        &poses,
                        &colors,
                        scene_id,
                        &active,
                        DT_STEP,
                        iters,
                    )
                    .map_err(|error| (gpu_dispatch_fallback_reason(&error), error.to_string()))?
            };
            self.gpu_apply_particle_poses(&particle_poses)
                .map_err(|error| (GpuFallbackReason::Invariant, error))?;
            Ok(scene)
        })();
        let scene = match result {
            Ok(scene) => scene,
            Err((reason, error)) => {
                self.gpu_restore_iteration(&rollback);
                self.gpu_record_fallback(reason, error);
                return None;
            }
        };
        if let (Some((host_staging, sweep)), Some(profile)) = (measured, self.gpu_profile.as_mut())
        {
            profile.host_staging += host_staging + sweep.staging;
            profile.submit_wait += sweep.submit_wait;
            profile.readback_apply += sweep.readback_apply;
        }
        Some(GpuColoredSweep::DeviceScene { scene, rollback })
    }

    /// Stage every populated colour's systems and rows for one fused sweep.
    ///
    /// Colour-independent inputs are built once: inertial systems and
    /// compatibility joint rows are shared, and a colour only gates its solve,
    /// attaches its row range and its share of the scene's CSR ranges.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one colour list is the staging unit: the loop interleaves mask, capacity check and scene-range attach per colour; splitting would hand out half a colour"
    fn gpu_stage_colours(
        &self,
        solver: &crate::gpu::WgpuAvbdMultiSolver,
        coloring: &crate::gpu::GpuAvbdColoring,
        pair_ranges: &[(u32, u32)],
        joint_ranges: &[(u32, u32)],
    ) -> Result<Vec<StagedColour>, (GpuFallbackReason, String)> {
        // Inertial systems and compatibility joint rows are colour-independent:
        // both are pure functions of the engine state, and a colour only gates
        // its solve and attaches its row range. Build them once per step
        // instead of once per colour (bit-identical records either way).
        let base_systems = self.gpu_avbd_inertial_systems(DT_STEP);
        let mut joint_rows = self.gpu_avbd_joint_rows_by_body();
        joint_rows.resize(base_systems.len(), Vec::new());
        let mut staged = Vec::new();
        for color in 0..coloring.color_count() {
            let in_color: Vec<bool> = coloring.colors().iter().map(|c| *c == color).collect();
            if !in_color.iter().any(|c| *c) {
                continue;
            }
            let (mut systems, rows) =
                Self::gpu_avbd_colored_systems_from(&base_systems, &joint_rows, &in_color);
            if systems.is_empty() || !solver.can_stage(systems.len(), rows.len()) {
                return Err((
                    GpuFallbackReason::Capacity,
                    format!(
                        "colour {color}: {} systems and {} rows exceed allocated capacity",
                        systems.len(),
                        rows.len()
                    ),
                ));
            }
            attach_scene_ranges(&mut systems, pair_ranges, joint_ranges, Some(&in_color));
            // Compaction list: exactly the vertices of this colour, ascending.
            let indices: Vec<u32> = in_color
                .iter()
                .enumerate()
                .filter(|(_, member)| **member)
                .map(|(vertex, _)| vertex as u32)
                .collect();
            staged.push((systems, rows, indices));
        }
        if staged.is_empty() {
            return Err((
                GpuFallbackReason::Invariant,
                "active colouring has no populated colour".to_owned(),
            ));
        }
        Ok(staged)
    }

    #[cfg(feature = "gpu")]
    fn gpu_restore_iteration(&mut self, rollback: &SweepRollback) {
        for (body, &(position, orientation, velocity, angular_velocity)) in
            self.bodies.iter_mut().zip(&rollback.bodies)
        {
            body.position = position;
            body.orientation = orientation;
            body.velocity = velocity;
            body.angular_velocity = angular_velocity;
        }
        if let Err(error) = self.gpu_restore_particle_positions(&rollback.particles) {
            debug_assert!(false, "particle rollback failed: {error}");
        }
    }

    #[cfg(feature = "gpu")]
    fn gpu_validate_contact_dual_anchors(
        &self,
        scene: &crate::gpu::GpuContactScene,
    ) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        for (index, point) in self
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter())
            .enumerate()
        {
            let base = scene.points_off + index * point_words;
            let ra = point.ra.to_array();
            let rb = point.rb.to_array();
            for axis in 0..ANGULAR_OFFSET {
                for (label, offset, expected) in [
                    ("ra", ornis_gpu_avbd::SCENE_POINT_RA, ra[axis]),
                    ("rb", ornis_gpu_avbd::SCENE_POINT_RB, rb[axis]),
                ] {
                    let actual = scene.words[base + offset as usize + axis];
                    if actual != expected {
                        return Err(format!(
                            "device dual scene anchor mismatch at point {index}, {label}[{axis}]: {actual} != {expected}"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    #[cfg(feature = "gpu")]
    // qual:allow(complexity, max_function_lines=85) reason: "one pass compares every immutable word of a joint record; splitting by field group would re-read the same record"
    // qual:allow(iosp) reason: "one validation pass over every immutable word of a joint record; a split by field group would re-read the same record"
    fn gpu_validate_joint_dual_metadata(
        &self,
        scene: &crate::gpu::GpuContactScene,
    ) -> Result<(), String> {
        for (index, joint) in self.joints.iter().enumerate() {
            let base = scene.joints_off + index * ornis_gpu_avbd::SCENE_JOINT_WORDS as usize;
            let kind = match joint.kind {
                AvbdJointKind::Ball => ornis_gpu_avbd::JOINT_KIND_BALL as f32,
                AvbdJointKind::Fixed => ornis_gpu_avbd::JOINT_KIND_FIXED as f32,
                AvbdJointKind::Revolute => ornis_gpu_avbd::JOINT_KIND_REVOLUTE as f32,
                AvbdJointKind::Prismatic => ornis_gpu_avbd::JOINT_KIND_PRISMATIC as f32,
                AvbdJointKind::Distance => ornis_gpu_avbd::JOINT_KIND_DISTANCE as f32,
                AvbdJointKind::Rope => ornis_gpu_avbd::JOINT_KIND_ROPE as f32,
                AvbdJointKind::Spring => ornis_gpu_avbd::JOINT_KIND_SPRING as f32,
                AvbdJointKind::Wheel => ornis_gpu_avbd::JOINT_KIND_WHEEL as f32,
                AvbdJointKind::Gear => ornis_gpu_avbd::JOINT_KIND_GEAR as f32,
                AvbdJointKind::SixDof => ornis_gpu_avbd::JOINT_KIND_SIXDOF as f32,
                AvbdJointKind::Motor => ornis_gpu_avbd::JOINT_KIND_MOTOR as f32,
            };
            let indices_match = [
                (ornis_gpu_avbd::SCENE_JOINT_A, joint.a as f32),
                (ornis_gpu_avbd::SCENE_JOINT_B, joint.b as f32),
                (ornis_gpu_avbd::SCENE_JOINT_KIND, kind),
            ]
            .into_iter()
            .all(|(offset, expected)| scene.words[base + offset as usize] == expected);
            let anchors_match = [
                (ornis_gpu_avbd::SCENE_JOINT_LA, joint.la.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_LB, joint.lb.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_DREF, joint.dref.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_AX_A, joint.ax_a.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_AX_B, joint.ax_b.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_BX_A, joint.bx_a.to_array()),
                (ornis_gpu_avbd::SCENE_JOINT_BX_B, joint.bx_b.to_array()),
            ]
            .into_iter()
            .all(|(offset, expected)| {
                (0..ANGULAR_OFFSET)
                    .all(|axis| scene.words[base + offset as usize + axis] == expected[axis])
            });
            let expected_q = joint.q_ref.to_array();
            let rotation_matches = (0..expected_q.len()).all(|axis| {
                scene.words[base + ornis_gpu_avbd::SCENE_JOINT_QREF as usize + axis]
                    == expected_q[axis]
            });
            let [lim_lo, lim_hi] = joint.lim.unwrap_or([0.0, -1.0]);
            let [mot_target, mot_max] = joint.mot.unwrap_or([0.0, 0.0]);
            let (spring_stiffness, spring_damping, spring_model) = match joint.spec.spring_motor() {
                Some(motor) => (motor.stiffness, motor.damping, motor.model),
                None => (0.0, 0.0, crate::joint::MotorModel::ForceBased),
            };
            let spring_model = match spring_model {
                crate::joint::MotorModel::ForceBased => ornis_gpu_avbd::SPRING_MODEL_FORCE as f32,
                crate::joint::MotorModel::AccelerationBased => {
                    ornis_gpu_avbd::SPRING_MODEL_ACCEL as f32
                }
            };
            let scalar_match = [
                (ornis_gpu_avbd::SCENE_JOINT_REF, joint.ref_val),
                (ornis_gpu_avbd::SCENE_JOINT_LIM_LO, lim_lo),
                (ornis_gpu_avbd::SCENE_JOINT_LIM_HI, lim_hi),
                (ornis_gpu_avbd::SCENE_JOINT_MOT_TARGET, mot_target),
                (ornis_gpu_avbd::SCENE_JOINT_MOT_MAX, mot_max),
                (
                    ornis_gpu_avbd::SCENE_JOINT_SPRING_STIFFNESS,
                    spring_stiffness,
                ),
                (ornis_gpu_avbd::SCENE_JOINT_SPRING_DAMPING, spring_damping),
                (ornis_gpu_avbd::SCENE_JOINT_SPRING_MODEL, spring_model),
                (ornis_gpu_avbd::SCENE_JOINT_SUSP_FREQ, joint.susp[0]),
                (ornis_gpu_avbd::SCENE_JOINT_SUSP_DAMPING, joint.susp[1]),
            ]
            .into_iter()
            .all(|(offset, expected)| scene.words[base + offset as usize] == expected);
            let six_match = Self::gpu_sixdof_metadata_matches(joint, scene, base);
            let gear_match = Self::gpu_gear_metadata_matches(joint, scene, base);
            if !(indices_match
                && anchors_match
                && rotation_matches
                && scalar_match
                && six_match
                && gear_match)
            {
                return Err(format!("device joint metadata mismatch at joint {index}"));
            }
        }
        Ok(())
    }

    /// Whether one joint's SixDof axis configs and limit windows match the
    /// packed record at `base`.
    #[cfg(feature = "gpu")]
    fn gpu_sixdof_metadata_matches(
        joint: &AvbdJoint,
        scene: &crate::gpu::GpuContactScene,
        base: usize,
    ) -> bool {
        let mut six_match = true;
        for axis in 0..ANGULAR_OFFSET {
            for (config, code, min, max) in [
                (
                    joint.six_lin[axis],
                    ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_CODE,
                    ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_MIN,
                    ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_MAX,
                ),
                (
                    joint.six_ang[axis],
                    ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_CODE,
                    ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_MIN,
                    ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_MAX,
                ),
            ] {
                let (code_value, lo, hi) = match config {
                    crate::joint::AxisConfig::Free => {
                        (ornis_gpu_avbd::SIX_AXIS_FREE as f32, 0.0, 0.0)
                    }
                    crate::joint::AxisConfig::Locked => {
                        (ornis_gpu_avbd::SIX_AXIS_LOCKED as f32, 0.0, 0.0)
                    }
                    crate::joint::AxisConfig::Limited { min, max } => {
                        (ornis_gpu_avbd::SIX_AXIS_LIMITED as f32, min, max)
                    }
                };
                six_match &= scene.words[base + code as usize + axis] == code_value
                    && scene.words[base + min as usize + axis] == lo
                    && scene.words[base + max as usize + axis] == hi;
            }
        }
        six_match
    }

    /// Whether one gear's references and phase memory match the packed record
    /// at `base` (both immutable during a sweep: the kernel only writes the
    /// gear's own dual, so a mismatch means the readback scene is not the
    /// staged one).
    #[cfg(feature = "gpu")]
    fn gpu_gear_metadata_matches(
        joint: &AvbdJoint,
        scene: &crate::gpu::GpuContactScene,
        base: usize,
    ) -> bool {
        if joint.kind != AvbdJointKind::Gear {
            return true;
        }
        let mut matches =
            scene.words[base + ornis_gpu_avbd::SCENE_JOINT_RATIO as usize] == joint.gratio;
        for (side, referenced) in joint.gb.iter().copied().enumerate() {
            matches &= scene.words[base + ornis_gpu_avbd::SCENE_JOINT_GB as usize + side]
                == referenced as f32;
        }
        if let Some((raw, cont)) = joint.gear_mem {
            for side in 0..2 {
                matches &= scene.words
                    [base + ornis_gpu_avbd::SCENE_JOINT_PHASE_RAW as usize + side]
                    == raw[side];
                matches &= scene.words
                    [base + ornis_gpu_avbd::SCENE_JOINT_PHASE_CONT as usize + side]
                    == cont[side];
            }
        }
        matches
    }

    #[cfg(feature = "gpu")]
    // qual:allow(complexity, max_function_lines=86) reason: "layout validation, point apply and joint apply share one record walk"
    // qual:allow(iosp) reason: "one validated readback transaction: length checks, metadata checks and host writes must not be split across a partial apply"
    fn gpu_apply_dual_scene(&mut self, scene: &crate::gpu::GpuContactScene) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        let rigid_points = self
            .pairs
            .iter()
            .map(|pair| pair.points.len())
            .sum::<usize>();
        let expected_points = rigid_points + self.soft_contacts.len();
        let expected_words = expected_points
            .checked_mul(point_words)
            .and_then(|words| scene.points_off.checked_add(words))
            .ok_or_else(|| "device dual scene length overflow".to_owned())?;
        // Joint records may be followed by the CSR incidence list; see
        // `expected_dual_joint_tail` for the accepted shapes. Elements are the
        // scene tail after that list (#350).
        let (expected_incidence_off, expected_incidence) =
            self.expected_dual_joint_tail(expected_words, scene)?;
        let expected_elements_off = expected_incidence_off
            .checked_add(expected_incidence)
            .ok_or_else(|| "device dual scene joint length overflow".to_owned())?;
        let expected_elements = self.gpu_element_count();
        let expected_element_incidence = self.gpu_element_incidence_entries();
        let expected_sides_off = expected_elements_off;
        let expected_sides = self.gpu_soft_contact_side_entries();
        let expected_elements_off = expected_sides_off
            .checked_add(
                expected_sides
                    .checked_mul(ornis_gpu_avbd::SCENE_SIDE_WORDS as usize)
                    .ok_or_else(|| "device dual scene side length overflow".to_owned())?,
            )
            .ok_or_else(|| "device dual scene side length overflow".to_owned())?;
        let expected_element_incidence_off = expected_elements
            .checked_mul(crate::gpu::ELEMENT_WORDS)
            .and_then(|words| expected_elements_off.checked_add(words))
            .ok_or_else(|| "device dual scene element length overflow".to_owned())?;
        let expected_total_words = expected_element_incidence_off
            .checked_add(expected_element_incidence)
            .ok_or_else(|| "device dual scene element length overflow".to_owned())?;
        let expected_pairs = GPU_PAIR_INCIDENCES * self.pairs.len() + self.gpu_soft_pair_records();
        if scene.points != expected_points
            || scene.joints_off != expected_words
            || scene.joints != self.joints.len()
            || scene.joint_incidence_off != expected_incidence_off
            || scene.sides_off != expected_sides_off
            || scene.sides != expected_sides
            || scene.elements_off != expected_elements_off
            || scene.elements != expected_elements
            || scene.element_incidence_off != expected_element_incidence_off
            || scene.element_incidence != expected_element_incidence
            || scene.words.len() != expected_total_words
            || scene.pairs != expected_pairs
        {
            return Err(format!(
                "device dual scene mismatch: {} points/{expected_points} expected, {} joints/{} expected, joints_off {}/{expected_words} expected, incidence_off {}/{expected_incidence_off} expected, {} incidence/{expected_incidence} expected, sides_off {}/{expected_sides_off} expected, {} sides/{expected_sides} expected, elements_off {}/{expected_elements_off} expected, {} elements/{expected_elements} expected, element incidence_off {}/{expected_element_incidence_off} expected, {} element incidence/{expected_element_incidence} expected, {} words/{expected_total_words} expected, {} pair records/{expected_pairs} expected",
                scene.points,
                scene.joints,
                self.joints.len(),
                scene.joints_off,
                scene.joint_incidence_off,
                scene.joint_incidence,
                scene.sides_off,
                scene.sides,
                scene.elements_off,
                scene.elements,
                scene.element_incidence_off,
                scene.element_incidence,
                scene.words.len(),
                scene.pairs,
            ));
        }
        self.gpu_validate_contact_dual_anchors(scene)?;
        self.gpu_validate_soft_dual_anchors(scene, rigid_points)?;
        self.gpu_validate_joint_dual_metadata(scene)?;
        self.gpu_validate_element_metadata(&scene.words, scene.elements_off)?;
        let mut index = 0usize;
        for pair in &mut self.pairs {
            for point in &mut pair.points {
                let base = scene.points_off + index * point_words;
                for axis in 0..ANGULAR_OFFSET {
                    point.lam[axis] =
                        scene.words[base + ornis_gpu_avbd::SCENE_POINT_LAM as usize + axis];
                    point.pen[axis] =
                        scene.words[base + ornis_gpu_avbd::SCENE_POINT_PEN as usize + axis];
                    point.roll_lam[axis] =
                        scene.words[base + ornis_gpu_avbd::SCENE_POINT_ROLL_LAM as usize + axis];
                }
                point.stuck = scene.words[base + ornis_gpu_avbd::SCENE_POINT_STUCK as usize]
                    > crate::gpu::GPU_BOOL_THRESHOLD;
                index += 1;
            }
        }
        self.gpu_apply_soft_duals(scene, index)?;
        for (index, joint) in self.joints.iter_mut().enumerate() {
            let base = scene.joints_off + index * ornis_gpu_avbd::SCENE_JOINT_WORDS as usize;
            for axis in 0..ANGULAR_OFFSET {
                joint.lam_l[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_JOINT_LAM_L as usize + axis];
                joint.pen_l[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_JOINT_PEN_L as usize + axis];
                joint.lam_a[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_JOINT_LAM_A as usize + axis];
                joint.pen_a[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_JOINT_PEN_A as usize + axis];
            }
            // One shared accumulator slot: hinge limits keep `acc_lim`, slide
            // limits keep `lim_dual` (CPU discipline).
            let limit_dual = scene.words[base + ornis_gpu_avbd::SCENE_JOINT_LIMIT_DUAL as usize];
            match joint.kind {
                AvbdJointKind::Prismatic => joint.lim_dual = limit_dual,
                AvbdJointKind::Revolute => joint.acc_lim = limit_dual,
                _ => {}
            }
            if joint.kind == AvbdJointKind::SixDof {
                for lane in 0..SPATIAL_DOF {
                    joint.sacc[lane] =
                        scene.words[base + ornis_gpu_avbd::SCENE_JOINT_SACC as usize + lane];
                }
            }
        }
        Ok(())
    }

    /// Expected `(incidence_off, incidence)` tail of a device dual scene.
    ///
    /// Joint records may be followed by the CSR incidence list, one entry per
    /// body each joint row acts on (two per ordinary joint, up to four for a
    /// gear). [`crate::gpu::GpuContactScene::attach_joint_incidence`] is
    /// optional for low-level dual-only callers, so a scene that ends right
    /// after the joint records is accepted too; any other tail length is a
    /// layout mismatch.
    #[cfg(feature = "gpu")]
    fn expected_dual_joint_tail(
        &self,
        joint_records_end: usize,
        scene: &crate::gpu::GpuContactScene,
    ) -> Result<(usize, usize), String> {
        let joints = self.joints.len();
        let joint_words = joints
            .checked_mul(ornis_gpu_avbd::SCENE_JOINT_WORDS as usize)
            .ok_or_else(|| "device dual scene joint length overflow".to_owned())?;
        let expected = self.joint_incidence_entries();
        let incidence = match scene.joint_incidence {
            0 => 0,
            incidence if incidence == expected => incidence,
            incidence => {
                return Err(format!(
                    "device dual scene incidence mismatch: {incidence} entries for {joints} joints (expected 0 or {expected})",
                ));
            }
        };
        let incidence_off = joint_records_end
            .checked_add(joint_words)
            .ok_or_else(|| "device dual scene joint length overflow".to_owned())?;
        Ok((incidence_off, incidence))
    }

    /// Completed steps that fell back to CPU while a device solver was
    /// attached and attempted work. Zero when detached or when only the inert
    /// rung-1 stub is attached; observability only, never an input.
    // qual:allow(dry, boilerplate) reason: "intentional zero-cost diagnostic getter for the documented fallback counter API"
    #[cfg(feature = "gpu")]
    pub fn gpu_fallback_steps(&self) -> u64 {
        self.gpu_fallback_steps
    }

    /// Freeze body `h` (builtin sleep semantics: static for the solver —
    /// zero inverse mass/inertia so contacts treat it as immovable and no
    /// invisible velocity can accumulate and detonate on wake).
    fn sleep_body(&mut self, h: usize) {
        if h >= self.asleep.len() || self.bodies[h].body_type != BodyType::Dynamic {
            return;
        }
        self.bodies[h].sleep_staticify();
        self.asleep[h] = true;
    }

    /// Wake body `h`, restoring its mass model (mirrors the builtin
    /// `wake_island` restore: `1/mass` + shape inertia). No-op for
    /// non-dynamics and awake bodies.
    fn wake_body(&mut self, h: usize) {
        // No-op before the first step (scratch not sized yet: everything is
        // awake with zeroed timers by construction) and for awake bodies.
        if h >= self.asleep.len() || !self.asleep[h] {
            return;
        }
        self.asleep[h] = false;
        self.sleep_timer[h] = 0.0;
        self.bodies[h].wake_restore();
    }

    /// One fixed `DT_STEP` advance. Hit/contact events emit only on the
    /// host step's last substep (earlier ones only advance state).
    fn step_inner(&mut self, emit: bool) {
        self.ensure_scratch();
        #[cfg(feature = "gpu")]
        {
            self.gpu_support_cache = None;
            self.gpu_last_fallback_reason = None;
            self.gpu_last_fallback_error = None;
        }
        self.wake_joint_motion();
        self.update_gear_mem();
        let n = self.bodies.len();
        let event_start = self.contact_events.len();
        let mut ccd_hits = Vec::new();
        // Consume torques into angular velocity (cleared each step, like the
        // builtin engine); gravity folds into the inertial position below.
        for h in 0..n {
            if !self.solvable(h) {
                continue;
            }
            let b = &mut self.bodies[h];
            let iw = world_inertia(b.inertia, b.orientation);
            let iw_inv = inverse_symmetric(
                iw,
                Vec3::new(
                    if b.inertia.x > 0.0 { b.inertia.x } else { 0.0 },
                    if b.inertia.y > 0.0 { b.inertia.y } else { 0.0 },
                    if b.inertia.z > 0.0 { b.inertia.z } else { 0.0 },
                ),
            );
            let torque = std::mem::replace(&mut b.torque, Vec3::ZERO);
            b.angular_velocity += mat3_vec(iw_inv, torque) * DT_STEP;
        }
        self.motor_impulse();
        self.rope_impulse();
        for (velocity, body) in self.pre_vel.iter_mut().zip(&self.bodies) {
            *velocity = body.velocity;
        }
        // Continuous clamp (builtin TOI parity, linear only): a dynamic body
        // whose step displacement exceeds half its smallest dimension sweeps
        // `cast_shape` along the motion and clamps to the first hit (+1mm),
        // with a one-shot bounce above the restitution threshold — otherwise
        // thin walls tunnel (10 m/s × 1/60 = 17 cm > 4 cm wall).
        for h in 0..n {
            if !self.solvable(h) || self.asleep[h] || self.bodies[h].is_trigger {
                continue;
            }
            let disp = self.bodies[h].velocity * DT_STEP;
            // TOI skip (builtin parity): the cast is only meaningful against
            // OTHER bodies — a jointed partner sweeping through the mover's
            // own swing (ball-pendulum anchors, hinge arcs) is not a wall.
            // Partners joined to the mover are excluded from the targets.
            if disp.length()
                <= CCD_TRAVEL_GATE_FRACTION * shape_min_dimension(&self.bodies[h].shape)
            {
                continue;
            }
            let mover = ShapeRef {
                shape: &self.bodies[h].shape,
                pos: self.bodies[h].position,
                rot: self.bodies[h].orientation,
            };
            let hit = {
                let joined: Vec<usize> = self
                    .joints
                    .iter()
                    .filter(|j| j.kind != AvbdJointKind::Gear)
                    .filter_map(|j| {
                        if j.a == h {
                            Some(j.b)
                        } else if j.b == h {
                            Some(j.a)
                        } else {
                            None
                        }
                    })
                    .collect();
                let targets = (0..n)
                    .filter(|&o| {
                        o != h
                            && !self.bodies[o].is_trigger
                            && pair_allowed(&self.bodies[h], &self.bodies[o])
                            && !joined.contains(&o)
                    })
                    .map(|o| {
                        (
                            BodyHandle::from(o),
                            ShapeRef {
                                shape: &self.bodies[o].shape,
                                pos: self.bodies[o].position,
                                rot: self.bodies[o].orientation,
                            },
                        )
                    });
                cast_shape(mover, disp, targets)
            };
            if let Some(hit) = hit {
                let len = disp.length().max(MIN_TOI_DISP_LENGTH);
                // `cast_shape` stops at first TOUCH (1 mm gap): stop AT the
                // reported pose — never step into it (the gap is the clean
                // touching contact the pair pass below owns) — and bound the
                // post-clamp travel to the generic creation margin, so a
                // far-wall report on a pass-through course still catches the
                // contact in the pair pass.
                let frac = (hit.t / len).clamp(0.0, 1.0);
                let e = self.bodies[h]
                    .restitution
                    .min(self.bodies[hit.handle.index()].restitution);
                let approach =
                    -(self.pre_vel[h] - self.pre_vel[hit.handle.index()]).dot(hit.normal);
                if approach > CONTACT_HIT_THRESHOLD {
                    let (a, b, normal) = if h < hit.handle.index() {
                        (BodyHandle::from(h), hit.handle, -hit.normal)
                    } else {
                        (hit.handle, BodyHandle::from(h), hit.normal)
                    };
                    ccd_hits.push(ContactEvent {
                        body_a: a,
                        body_b: b,
                        kind: ContactEventKind::Hit {
                            point: hit.point,
                            normal,
                            approach_speed: approach,
                        },
                    });
                }
                let b = &mut self.bodies[h];
                b.position += disp * frac;
                let vn = b.velocity.dot(hit.normal);
                if vn < 0.0 {
                    let bounce = if vn < -CCD_BOUNCE_SPEED { 1.0 + e } else { 1.0 };
                    b.velocity -= hit.normal * (bounce * vn);
                }
                self.wake_body(hit.handle.index());
                // Any sleeper now touching this relocated body feels the
                // impact next pair pass (fresh-contact rule); its velocity
                // field is authoritative below, so freeze it now.
                self.sleep_timer[h] = 0.0;
            }
        }
        // Contacts, triggers, and pre-step velocities for hit events.
        let trigger_now = self.generate_pairs();
        self.wake_joint_motion();
        // External wake: torques, deadbeat motors and host edits write the
        // velocity fields directly, so a sleeper above thresholds wakes
        // before warmstart (teleports surface next step via BDF1).
        for h in 0..n {
            if self.asleep[h] {
                let b = &self.bodies[h];
                if b.velocity.length() > SLEEP_LIN || b.angular_velocity.length() > SLEEP_ANG {
                    self.wake_body(h);
                }
            }
        }
        for h in 0..n {
            // Driver baseline (Box2D-parity driver contract): the engine
            // never integrates kinematic bodies, so any pose change since
            // the last substep is a driver teleport — rewind its baseline
            // to the pre-teleport pose so contact/joint rows see driver
            // motion as within-step `dq` at full strength. Without this
            // only the (1-alpha)-diluted C0 residue couples, and a 2 m/s
            // pusher ghosts through its target (measured). TOI and pair
            // geometry above already ran on the true post-teleport poses.
            if self.bodies[h].body_type == BodyType::Kinematic {
                self.pos0[h] = self.prev_pos[h];
                self.rot0[h] = self.prev_rot[h];
            } else {
                self.pos0[h] = self.bodies[h].position;
                self.rot0[h] = self.bodies[h].orientation;
            }
            if !self.solvable(h) {
                self.inertial[h] = self.bodies[h].position;
                self.inertial_rot[h] = self.bodies[h].orientation;
                continue;
            }
            let b = &self.bodies[h];
            self.inertial[h] =
                b.position + b.velocity * DT_STEP + self.gravity * (DT_STEP * DT_STEP);
            self.inertial_rot[h] = quat_integrate(b.orientation, b.angular_velocity * DT_STEP);
        }
        // Eq. 19 warmstart decay.
        for pair in &mut self.pairs {
            for pt in &mut pair.points {
                pt.lam[0] *= ALPHA * GAMMA;
                pt.lam[1] *= ALPHA * GAMMA;
                pt.lam[2] *= ALPHA * GAMMA;
                pt.roll_lam[0] *= ALPHA * GAMMA;
                pt.roll_lam[1] *= ALPHA * GAMMA;
                pt.roll_lam[2] *= ALPHA * GAMMA;
                for k in 0..ANGULAR_OFFSET {
                    pt.pen[k] = (pt.pen[k] * GAMMA).clamp(PENALTY_MIN, PENALTY_MAX);
                }
            }
        }
        for j in &mut self.joints {
            for k in 0..ANGULAR_OFFSET {
                j.lam_l[k] *= ALPHA * GAMMA;
                j.lam_a[k] *= ALPHA * GAMMA;
                j.pen_l[k] = (j.pen_l[k] * GAMMA).clamp(PENALTY_MIN, PENALTY_MAX);
                j.pen_a[k] = (j.pen_a[k] * GAMMA).clamp(PENALTY_MIN, PENALTY_MAX);
            }
        }
        // Warmstarted positions (official adaptive weight is unity on free
        // fall; proper quaternion integration like the demo).
        for h in 0..n {
            if !self.solvable(h) || self.asleep[h] {
                continue;
            }
            self.bodies[h].position = self.inertial[h];
            self.bodies[h].orientation = self.inertial_rot[h];
        }
        // Deformable particles share the inertial prediction and are then
        // swept by vertex block descent inside the same iteration loop.
        for body in &mut self.deformables {
            body.begin_step(DT_STEP, self.gravity);
        }
        // Contacts (#349) are generated from the predicted positions of the
        // step, after the rigid pair pass; their duals decay first (Eq. 19)
        // and are then matched by key into the fresh contact list.
        self.soft_contact_warmstart();
        self.generate_soft_contacts();
        // Main loop: primal sweep in reverse handle order (official sweeps
        // its body list head-first, i.e. reverse creation order), then duals.
        //
        // An attached device solver runs the whole loop in one submission:
        // every colour's `cs_main_multi` dispatch over per-body CSR row
        // ranges, followed by the scene-level `cs_main_scene_dual` (contact
        // pairs and joint records in one dispatch), repeated for all `ITERS`.
        // Device poses and packed dual state carry
        // between iterations, so the host stages and reads back once per step.
        // A scene the device cannot take falls back to the authoritative CPU
        // sweep; the step-level counter is bumped once, never per
        // iteration/substep.
        // Deformables join the unified vertex roster in M0 (#350): the step
        // stays on device when the projection supports every particle row,
        // and otherwise declines as an unsupported scene (one counted
        // fallback per step, the #350 design rule) rather than staging a
        // partial scene.
        #[cfg(feature = "gpu")]
        let plan = if !self.gpu_sweep_attached {
            IterationPlan::Cpu
        } else if !self.gpu_deform_ready() {
            self.gpu_step_fell_back = true;
            IterationPlan::Cpu
        } else {
            match self.gpu_colored_sweep(ITERS as u32) {
                Some(GpuColoredSweep::HostDual) => IterationPlan::HostDual,
                Some(GpuColoredSweep::DeviceScene { scene, rollback }) => {
                    let applied = std::time::Instant::now();
                    match self.gpu_apply_dual_scene(&scene) {
                        Ok(()) => {
                            self.record_gpu_profile_apply(applied.elapsed());
                            IterationPlan::Device
                        }
                        Err(error) => {
                            self.gpu_record_fallback(GpuFallbackReason::Invariant, error);
                            self.gpu_restore_iteration(&rollback);
                            self.gpu_step_fell_back = true;
                            IterationPlan::Cpu
                        }
                    }
                }
                None => {
                    self.gpu_step_fell_back = true;
                    IterationPlan::Cpu
                }
            }
        };
        #[cfg(feature = "gpu")]
        match plan {
            IterationPlan::Device => self.gpu_refresh_soft_gaps(),
            IterationPlan::HostDual => {
                for _ in 0..ITERS {
                    self.dual_update();
                }
            }
            IterationPlan::Cpu => self.cpu_iterations(),
        }
        #[cfg(not(feature = "gpu"))]
        self.cpu_iterations();
        // Hard equality rows are projected after the penalty race: an
        // anchored SixDof lock with exactly one free angular axis (the planar
        // plane lock) is a hard kinematic constraint, but its penalty rows
        // leave a residual swing whose BDF1 read is a nonzero off-normal spin
        // that no stiffness removes (measured: 1.34e-3 rad/s at pen 1e5 vs
        // 1.00e-3 at 1e6, 1.5e-2 at an impact step). The final pose is swung
        // exactly onto the manifold `qrel = R(e_k, theta) * q_ref`, keeping
        // the free-axis twist (the SI path projects the same manifold in its
        // position pass). Only anchored joints (exactly one dynamic side):
        // with two dynamic bodies the correction has to be split by inertia,
        // the general joint-projection problem this pass does not open.
        for j in &self.joints {
            if j.kind != AvbdJointKind::SixDof {
                continue;
            }
            let Some(k) = crate::joint::sixdof_swing_axis(&j.six_ang) else {
                continue;
            };
            if j.six_ang[k] != AxisConfig::Free {
                continue;
            }
            let a_dynamic = self.bodies[j.a].body_type == BodyType::Dynamic;
            let b_dynamic = self.bodies[j.b].body_type == BodyType::Dynamic;
            if a_dynamic == b_dynamic {
                continue;
            }
            let e = SIXDOF_FRAME[k];
            let qa = self.bodies[j.a].orientation;
            let qb = self.bodies[j.b].orientation;
            let qrel = qa.conjugate() * qb;
            // `qrel * q_ref^-1` is a rotation about the free axis when the
            // lock is satisfied; keep only its twist and rebuild the rest.
            let twist = crate::engine::joints::quat_twist(qrel * j.q_ref.conjugate(), e);
            let qrel_target = Quat::from_axis_angle(e, twist) * j.q_ref;
            if b_dynamic {
                self.bodies[j.b].orientation = (qa * qrel_target).normalize();
            } else {
                self.bodies[j.a].orientation = (qb * qrel_target.conjugate()).normalize();
            }
        }
        // BDF1 velocities + orientation renormalization (deviation from the
        // demo, which never renormalizes: prevents long-term quat drift).
        for h in 0..n {
            if !self.solvable(h) || self.asleep[h] {
                // Sleepers keep their zeroed velocity fields.
                continue;
            }
            let b = &mut self.bodies[h];
            b.velocity = (b.position - self.pos0[h]) / DT_STEP;
            // Official relative-rotation velocity `2*(q*q0^-1).xyz`, with a
            // rest deadband (positions are O(1) f32: sub-epsilon spin is dust).
            let spin = quat_diff_vec(b.orientation, self.rot0[h]);
            b.angular_velocity = if spin.length() < SPIN_REST_EPS {
                Vec3::ZERO
            } else {
                spin / DT_STEP
            };
            b.orientation = b.orientation.normalize();
        }
        // Deformable BDF1 velocities from the solved positions.
        for body in &mut self.deformables {
            body.end_step(DT_STEP);
        }
        // Sleep bookkeeping (builtin parity, per body instead of per island):
        // slow dynamics accumulate quiet time and freeze; motion resets.
        // Support rule: only a body with a TOUCHING pair (signed gap) or a
        // joint may freeze. A damper shell is not support — without this a
        // caught arrival creeps to damper-terminal velocity (below the
        // sleep threshold) and freezes mid-air instead of touching down
        // (measured: 5 m/s drop froze +3cm up with zeroed velocity).
        // Joints count as support (a pendulum at rest hangs on its joint
        // with no contact pairs); empty shells do not.
        let mut supported = vec![false; n];
        for pair in &self.pairs {
            if pair.gap <= 0.0 && !pair.points.is_empty() {
                supported[pair.a] = true;
                supported[pair.b] = true;
            }
        }
        for j in &self.joints {
            supported[j.a] = true;
            supported[j.b] = true;
        }
        self.soft_contact_support(&mut supported);
        let joint_ready = self.joint_sleep_ready();
        let mut freeze = self.asleep.clone();
        for (h, &sup) in supported.iter().enumerate() {
            if !self.solvable(h) || self.asleep[h] {
                continue;
            }
            if !sup || !joint_ready[h] {
                self.sleep_timer[h] = 0.0;
                continue;
            }
            let b = &self.bodies[h];
            if b.velocity.length() < SLEEP_LIN && b.angular_velocity.length() < SLEEP_ANG {
                self.sleep_timer[h] += DT_STEP;
                freeze[h] = self.sleep_timer[h] >= SLEEP_TIME;
            } else {
                self.sleep_timer[h] = 0.0;
            }
        }
        self.propagate_joint_flags(&mut freeze, false);
        for (h, freeze) in freeze.into_iter().enumerate() {
            if freeze && !self.asleep[h] {
                self.sleep_body(h);
            }
        }
        if emit {
            self.emit_events(trigger_now);
        }
        // A solved TOI is an impact even when the separated contact shell
        // never acquired a discrete penetration. Preserve it for fracture.
        for hit in ccd_hits {
            if !self.contact_events[event_start..].iter().any(|e| {
                e.body_a == hit.body_a
                    && e.body_b == hit.body_b
                    && matches!(e.kind, ContactEventKind::Hit { .. })
            }) {
                self.contact_events.push(hit);
            }
        }
        // Refresh the driver baseline (end-of-step poses for the next
        // substep's teleport detection).
        for h in 0..n {
            self.prev_pos[h] = self.bodies[h].position;
            self.prev_rot[h] = self.bodies[h].orientation;
        }
    }

    /// Authoritative CPU iteration loop: reverse-order primal sweeps plus the
    /// host dual update, once per solver iteration.
    // qual:allow(iosp) reason: "the loop interleaves the per-body solve gate with the primal and dual calls; that interleaving is the solver schedule itself"
    fn cpu_iterations(&mut self) {
        for _ in 0..ITERS {
            for h in (0..self.bodies.len()).rev() {
                if self.solvable(h) && !self.asleep[h] {
                    self.solve_body(h);
                }
            }
            // One VBD sweep per solver iteration, in the same loop as the
            // rigid primal (the shared iteration budget of the issue), with
            // the particle contact rows (#349) folded into each block.
            self.deform_contact_sweep();
            self.dual_update();
        }
    }

    /// Empty engine; `gravity` is a constant world-space acceleration
    /// applied to dynamic bodies each step.
    pub fn new(gravity: Vec3) -> Self {
        Self {
            gravity,
            bodies: Vec::new(),
            deformables: Vec::new(),
            soft_contacts: Vec::new(),
            soft_particle_csr: ContactCsr::default(),
            soft_rigid_csr: ContactCsr::default(),
            deform_positions: Vec::new(),
            deform_prev: Vec::new(),
            deform_base: Vec::new(),
            pairs: Vec::new(),
            pair_csr: pair_csr::PairCsr::default(),
            joints: Vec::new(),
            prev_touch: BTreeSet::new(),
            prev_trigger: BTreeSet::new(),
            contact_events: Vec::new(),
            trigger_events: Vec::new(),
            pos0: Vec::new(),
            rot0: Vec::new(),
            inertial: Vec::new(),
            inertial_rot: Vec::new(),
            pre_vel: Vec::new(),
            sleep_timer: Vec::new(),
            asleep: Vec::new(),
            prev_pos: Vec::new(),
            prev_rot: Vec::new(),
            time_debt: 0.0,
            #[cfg(feature = "gpu")]
            gpu_avbd: None,
            #[cfg(feature = "gpu")]
            gpu_multi_solver: None,
            #[cfg(feature = "gpu")]
            gpu_sweep_attached: false,
            #[cfg(feature = "gpu")]
            gpu_color_cache: None,
            #[cfg(feature = "gpu")]
            gpu_support_cache: None,
            #[cfg(feature = "gpu")]
            gpu_last_fallback_reason: None,
            #[cfg(feature = "gpu")]
            gpu_last_fallback_error: None,
            #[cfg(feature = "gpu")]
            gpu_step_fell_back: false,
            #[cfg(feature = "gpu")]
            gpu_fallback_steps: 0,
            #[cfg(feature = "gpu")]
            gpu_profile: None,
        }
    }

    /// Number of registered bodies.
    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }

    /// Number of registered deformable bodies.
    // qual:api
    pub fn deformable_count(&self) -> usize {
        self.deformables.len()
    }

    /// Register a deformable body (cloth sheet, tet solid or distance chain)
    /// and return its handle.
    ///
    /// Deformables live in their own dense registry, parallel to the rigid
    /// body table: they step by vertex block descent in the same iteration
    /// loop as the rigid AVBD sweep, and their contacts (#349) couple to
    /// rigid bodies through ordinary AVBD rows. Rigid<->particle attachment
    /// joints are still absent (see #349/#350). Scenes without deformables
    /// pay nothing.
    // qual:api
    pub fn add_deformable(&mut self, body: DeformableBody) -> DeformHandle {
        self.deformables.push(body);
        DeformHandle::from_index(self.deformables.len() - 1)
    }

    /// Remove a deformable body (swap-remove, like rigid handles: only the
    /// removed and moved handles change). No-op for a stale handle.
    // qual:api
    pub fn remove_deformable(&mut self, handle: DeformHandle) {
        let index = handle.index();
        if index < self.deformables.len() {
            self.deformables.swap_remove(index);
            // Contact rows name registry particles: the swap remapped them.
            self.soft_contacts.clear();
            self.soft_particle_csr = ContactCsr::default();
            self.soft_rigid_csr = ContactCsr::default();
            self.deform_base.clear();
            self.deform_positions.clear();
            self.deform_prev.clear();
        }
    }

    /// Read access to a deformable body.
    // qual:api
    pub fn deformable(&self, handle: DeformHandle) -> Option<&DeformableBody> {
        self.deformables.get(handle.index())
    }

    /// Mutable access to a deformable body (external position edits and
    /// pinning between steps).
    // qual:api
    pub fn deformable_mut(&mut self, handle: DeformHandle) -> Option<&mut DeformableBody> {
        self.deformables.get_mut(handle.index())
    }

    /// Bodies a joint's row acts on, deduplicated.
    ///
    /// Ordinary joints act on their two endpoints. A gear coordinates two
    /// other joint records, so its row acts on the union of both sides'
    /// endpoints (up to four bodies) and the colouring has to separate all of
    /// them: within a colour at most one body of a gear may be solved, exactly
    /// like the CPU's sequential row update.
    #[cfg(feature = "gpu")]
    fn joint_device_bodies(&self, joint: &AvbdJoint) -> Vec<usize> {
        if joint.kind != AvbdJointKind::Gear {
            return vec![joint.a, joint.b];
        }
        let mut bodies = Vec::new();
        for referenced in joint.gb {
            if let Some(side) = self.joints.get(referenced) {
                for body in [side.a, side.b] {
                    if !bodies.contains(&body) {
                        bodies.push(body);
                    }
                }
            }
        }
        bodies
    }

    /// Entries [`Self::gpu_contact_scene`] attaches to the joint incidence list:
    /// one per body each joint row acts on.
    #[cfg(feature = "gpu")]
    fn joint_incidence_entries(&self) -> usize {
        self.joints
            .iter()
            .map(|joint| self.joint_device_bodies(joint).len())
            .sum()
    }

    /// Contact + joint graph edges for race-free GPU primal sweeps.
    ///
    /// This is host discovery only; it does not stage solver rows or dispatch
    /// GPU work. Joint edges are the cliques of the bodies a row couples, so a
    /// gear contributes all pairs of its up-to-four coordinated bodies.
    /// Self-edges are harmless and ignored by graph coloring.
    #[cfg(feature = "gpu")]
    pub fn gpu_avbd_edges(&self) -> Vec<crate::gpu::GpuAvbdEdge> {
        let mut edges = Vec::with_capacity(self.pairs.len() + self.joints.len());
        edges.extend(
            self.pairs
                .iter()
                .map(|p| crate::gpu::GpuAvbdEdge::new(p.a, p.b)),
        );
        for joint in &self.joints {
            let bodies = self.joint_device_bodies(joint);
            for i in 0..bodies.len() {
                for k in (i + 1)..bodies.len() {
                    edges.push(crate::gpu::GpuAvbdEdge::new(bodies[i], bodies[k]));
                }
            }
        }
        edges
    }

    /// Colour the current topology, reusing a cached result only while the
    /// exact ordered edge list is unchanged. Counts alone are insufficient:
    /// replacing A–B with B–C changes which bodies may share a dispatch.
    #[cfg(feature = "gpu")]
    fn gpu_coloring_cached(&mut self) -> crate::gpu::GpuAvbdColoring {
        let edges = self.gpu_vertex_edges();
        let stale = self
            .gpu_color_cache
            .as_ref()
            .is_none_or(|(cached, _)| cached != &edges);
        if stale {
            let coloring = crate::gpu::GpuAvbdColoring::color(self.gpu_vertex_count(), &edges);
            self.gpu_color_cache = Some((edges, coloring));
        }
        match &self.gpu_color_cache {
            Some((_, coloring)) => coloring.clone(),
            None => crate::gpu::GpuAvbdColoring::color(
                self.gpu_vertex_count(),
                &self.gpu_vertex_edges(),
            ),
        }
    }

    /// Current contact + joint graph colored for parallel GPU primal sweeps.
    ///
    /// The graph is the unified vertex roster (#350): rigid bodies keep their
    /// indices and particles follow, so a deformable scene colours the same
    /// graph the kernel dispatches over.
    #[cfg(feature = "gpu")]
    pub fn gpu_avbd_coloring(&self) -> crate::gpu::GpuAvbdColoring {
        crate::gpu::GpuAvbdColoring::color(self.gpu_vertex_count(), &self.gpu_vertex_edges())
    }

    /// Whether every constraint in the scene is one the GPU staging can emit.
    ///
    /// `gpu_joint_scene` ports every joint kind: `Ball`, `Fixed`, `Revolute`,
    /// `Prismatic`, `Distance`, `Rope`, `Spring`, `Wheel`, `SixDof`, `Motor`
    /// and `Gear` (hinge/slider limits and limit duals included; motor impulses
    /// run on the host before the sweep for every kind, and `Motor` has no
    /// device rows at all). Contact rows (including the anisotropic friction
    /// frame and rolling/torsion couples) are rebuilt on device from the packed
    /// scene, so every contact mode is represented.
    ///
    /// A gear is staged as a record referencing its two coordinated joint
    /// records plus the step-start phase memory; its single shared row is
    /// stamped by each coordinated body in its own colour (the colouring adds
    /// the gear's four-body clique) and its dual is updated once per
    /// iteration by the gear record's lane.
    #[cfg(feature = "gpu")]
    pub fn gpu_scene_supported(&self) -> bool {
        // Every `AvbdJointKind` has a device record now. The exhaustive match
        // (no wildcard) keeps a future kind a compile error here instead of a
        // silent fallback.
        self.joints.iter().all(|j| match j.kind {
            AvbdJointKind::Ball
            | AvbdJointKind::Fixed
            | AvbdJointKind::Revolute
            | AvbdJointKind::Prismatic
            | AvbdJointKind::Distance
            | AvbdJointKind::Rope
            | AvbdJointKind::Spring
            | AvbdJointKind::Wheel
            | AvbdJointKind::Gear
            | AvbdJointKind::SixDof
            | AvbdJointKind::Motor => true,
        })
    }

    #[cfg(feature = "gpu")]
    fn gpu_scene_supported_cached(&mut self) -> bool {
        if let Some(supported) = self.gpu_support_cache {
            return supported;
        }
        let supported = self.gpu_scene_supported();
        self.gpu_support_cache = Some(supported);
        if !supported {
            self.gpu_record_fallback(
                GpuFallbackReason::UnsupportedScene,
                "joint kind is not represented by the device scene",
            );
        }
        supported
    }

    #[cfg(feature = "gpu")]
    fn gpu_record_fallback(&mut self, reason: GpuFallbackReason, error: impl Into<String>) {
        self.gpu_last_fallback_reason = Some(reason);
        self.gpu_last_fallback_error = Some(error.into());
        if reason == GpuFallbackReason::Invariant
            && let Some(error) = self.gpu_last_fallback_error.as_deref()
        {
            debug_assert!(false, "GPU staging invariant failed: {error}");
        }
    }

    /// Last reason the device sweep declined work, if any. Reset each substep.
    // qual:allow(dry, boilerplate) reason: "intentional zero-cost diagnostic getter for the documented fallback counter/reason API"
    #[cfg(feature = "gpu")]
    pub fn gpu_last_fallback_reason(&self) -> Option<GpuFallbackReason> {
        self.gpu_last_fallback_reason
    }

    /// Original error for the last device fallback, preserved for diagnostics.
    // qual:allow(dry, boilerplate) reason: "intentional zero-cost diagnostic getter for the documented fallback error API"
    #[cfg(feature = "gpu")]
    pub fn gpu_last_fallback_error(&self) -> Option<&str> {
        self.gpu_last_fallback_error.as_deref()
    }

    /// Enable (or reset) the wall-clock profile of the device path.
    ///
    /// Benchmark hook only: with profiling enabled the sweep records its
    /// staging/submit/readback split in [`crate::gpu::GpuStepProfile`].
    // qual:allow(dry, boilerplate) reason: "intentional zero-cost benchmark hook; mirrors the fallback-reason accessors"
    #[doc(hidden)]
    #[cfg(feature = "gpu")]
    pub fn set_gpu_profile(&mut self, enable: bool) {
        self.gpu_profile = enable.then(crate::gpu::GpuStepProfile::default);
    }

    /// Accumulated device-path profile since [`Self::set_gpu_profile`].
    // qual:allow(dry, boilerplate) reason: "intentional zero-cost benchmark hook; mirrors the fallback-reason accessors"
    #[doc(hidden)]
    #[cfg(feature = "gpu")]
    pub fn gpu_profile(&self) -> Option<crate::gpu::GpuStepProfile> {
        self.gpu_profile
    }

    /// Add one measured host-apply interval to the active profile, if any.
    #[cfg(feature = "gpu")]
    fn record_gpu_profile_apply(&mut self, elapsed: std::time::Duration) {
        if let Some(profile) = self.gpu_profile.as_mut() {
            profile.readback_apply += elapsed;
        }
    }

    /// Per-body flag: whether the device sweep may solve and write back this
    /// body. Mirrors the CPU gate `solvable(h) && !asleep[h]`.
    #[cfg(feature = "gpu")]
    pub fn gpu_active_bodies(&self) -> Vec<bool> {
        (0..self.bodies.len())
            .map(|h| self.solvable(h) && !self.asleep.get(h).copied().unwrap_or(false))
            .collect()
    }

    /// Stage bare inertial rung-3 systems (`row_count = 0`) for every body.
    ///
    /// This mirrors the inertial block and residual of `solve_body` before
    /// contact/joint stamping; it emits no scalar contact/joint rows here
    /// (see [`AvbdEngine::gpu_avbd_multi_systems`] for the full staged form).
    /// Call after `step_inner` has populated inertial scratch for full CPU
    /// parity; standalone calls fall back to current poses for missing scratch.
    #[cfg(feature = "gpu")]
    pub fn gpu_avbd_inertial_systems(&self, dt: f32) -> Vec<crate::gpu::GpuAvbdMultiSystem> {
        let dt2 = dt * dt;
        if !dt.is_finite()
            || dt <= 0.0
            || !dt2.is_finite()
            || dt2 <= crate::constants::DEGENERATE_LEN2
        {
            return Vec::new();
        }
        let mut systems: Vec<crate::gpu::GpuAvbdMultiSystem> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(h, b)| {
                let (is_sphere, radius) = match &b.shape {
                    Shape::Sphere { radius } => (true, *radius),
                    _ => (false, 0.0),
                };
                let inertial = self.inertial.get(h).copied().unwrap_or(b.position);
                let inertial_rot = self.inertial_rot.get(h).copied().unwrap_or(b.orientation);
                let pos0 = self.pos0.get(h).copied().unwrap_or(b.position);
                let rot0 = self.rot0.get(h).copied().unwrap_or(b.orientation);
                let metadata = |system: crate::gpu::GpuAvbdMultiSystem| {
                    system.with_shape(is_sphere, radius).with_targets(
                        [inertial.x, inertial.y, inertial.z],
                        inertial_rot.to_array(),
                        [pos0.x, pos0.y, pos0.z],
                        rot0.to_array(),
                    )
                };
                if !self.solvable(h) || self.asleep.get(h).copied().unwrap_or(false) {
                    // The explicit gate keeps full-rank joint rows from moving
                    // anchors; real mass and geometry remain visible to neighbours.
                    let mut system = metadata(crate::gpu::GpuAvbdMultiSystem::from_body_state(
                        crate::gpu::GpuAvbdMass::from_body(b),
                        b,
                        0,
                        0,
                    ));
                    system.disable_solve();
                    return system;
                }
                metadata(crate::gpu::GpuAvbdMultiSystem::from_body_state(
                    crate::gpu::GpuAvbdMass::from_body(b),
                    b,
                    0,
                    0,
                ))
            })
            .collect::<Vec<_>>();
        // The unified vertex roster: particles follow the rigid prefix (#350).
        // The early degenerate-timestep return above already covers them, so
        // the roster stays index-aligned with the scene.
        systems.extend(self.gpu_deform_particle_systems());
        systems
    }

    /// Stage one gear's device reference tail: coordinated joint indices,
    /// transmission ratio and step-start phase memory.
    ///
    /// Both sides must be live revolute/prismatic records (the shared row
    /// reads their coordinates). Before the first step (or in a standalone
    /// staging call) raw coordinates stand in for the phase memory, the same
    /// fallback `gear_sides` uses.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one gear record projection: reference validation, phase memory and ABI widening are one read of the joint"
    fn gpu_gear_record(
        &self,
        index: usize,
        joint: &AvbdJoint,
    ) -> Result<GpuGearTail, crate::gpu::GpuContactSceneError> {
        if joint.kind != AvbdJointKind::Gear {
            return Ok(GpuGearTail::NEUTRAL);
        }
        let mut raw = [0.0f32; 2];
        for (side, referenced) in joint.gb.iter().copied().enumerate() {
            let Some(record) = self.joints.get(referenced) else {
                return Err(crate::gpu::GpuContactSceneError::GearReferenceOutOfRange {
                    joint: index,
                    side,
                    referenced: referenced as u32,
                });
            };
            if !matches!(
                record.kind,
                AvbdJointKind::Revolute | AvbdJointKind::Prismatic
            ) {
                return Err(crate::gpu::GpuContactSceneError::GearReferenceKind {
                    joint: index,
                    side,
                    referenced: referenced as u32,
                });
            }
            raw[side] =
                Self::joint_coordinate(record, &self.bodies[record.a], &self.bodies[record.b])
                    .unwrap_or(0.0);
        }
        let (phase_raw, phase_cont) = joint.gear_mem.unwrap_or((raw, raw));
        let gb = [
            u32::try_from(joint.gb[0]).map_err(|_| {
                crate::gpu::GpuContactSceneError::IndexOverflow {
                    field: "gear.gb[0]",
                    value: joint.gb[0],
                }
            })?,
            u32::try_from(joint.gb[1]).map_err(|_| {
                crate::gpu::GpuContactSceneError::IndexOverflow {
                    field: "gear.gb[1]",
                    value: joint.gb[1],
                }
            })?,
        ];
        Ok(GpuGearTail {
            gb,
            ratio: joint.gratio,
            phase_raw,
            phase_cont,
        })
    }

    /// Stage one gear's device reference tail: coordinated joint indices,
    /// transmission ratio and step-start phase memory.
    ///
    /// Both sides must be live revolute/prismatic records (the shared row
    /// reads their coordinates). Before the first step (or in a standalone
    /// staging call) raw coordinates stand in for the phase memory, the same
    /// fallback `gear_sides` uses.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one record walk packs every joint kind; per-kind splits would duplicate the shared field mapping"
    fn gpu_joint_scene(
        &self,
    ) -> Result<Vec<crate::gpu::GpuJoint>, crate::gpu::GpuContactSceneError> {
        use crate::gpu::{GpuJoint, GpuJointKind};

        let mut joints = Vec::with_capacity(self.joints.len());
        for (index, joint) in self.joints.iter().enumerate() {
            let kind = match joint.kind {
                AvbdJointKind::Ball => GpuJointKind::Ball,
                AvbdJointKind::Fixed => GpuJointKind::Fixed,
                AvbdJointKind::Revolute => GpuJointKind::Revolute,
                AvbdJointKind::Prismatic => GpuJointKind::Prismatic,
                AvbdJointKind::Distance => GpuJointKind::Distance,
                AvbdJointKind::Rope => GpuJointKind::Rope,
                AvbdJointKind::Spring => GpuJointKind::Spring,
                AvbdJointKind::Wheel => GpuJointKind::Wheel,
                AvbdJointKind::Gear => GpuJointKind::Gear,
                AvbdJointKind::SixDof => GpuJointKind::SixDof,
                AvbdJointKind::Motor => GpuJointKind::Motor,
            };
            // The spring drive lives in the spec motor, not the limit/motor
            // slots; a spring without one is inert in every solver.
            let (spring_stiffness, spring_damping, spring_model) = match joint.spec.spring_motor() {
                Some(motor) => (motor.stiffness, motor.damping, motor.model),
                None => (0.0, 0.0, crate::joint::MotorModel::ForceBased),
            };
            let gear = self.gpu_gear_record(index, joint)?;
            joints.push(GpuJoint {
                a: u32::try_from(joint.a).map_err(|_| {
                    crate::gpu::GpuContactSceneError::IndexOverflow {
                        field: "joint.a",
                        value: joint.a,
                    }
                })?,
                b: u32::try_from(joint.b).map_err(|_| {
                    crate::gpu::GpuContactSceneError::IndexOverflow {
                        field: "joint.b",
                        value: joint.b,
                    }
                })?,
                kind,
                la: joint.la.to_array(),
                lb: joint.lb.to_array(),
                dref: joint.dref.to_array(),
                q_ref: joint.q_ref.to_array(),
                ax_a: joint.ax_a.to_array(),
                ax_b: joint.ax_b.to_array(),
                ref_val: joint.ref_val,
                lim: joint.lim,
                motor: joint.mot,
                limit_dual: match joint.kind {
                    AvbdJointKind::Prismatic => joint.lim_dual,
                    _ => joint.acc_lim,
                },
                spring_stiffness,
                spring_damping,
                spring_model,
                bx_a: joint.bx_a.to_array(),
                bx_b: joint.bx_b.to_array(),
                susp: joint.susp,
                six_lin: joint.six_lin,
                six_ang: joint.six_ang,
                sacc: joint.sacc,
                lam_l: joint.lam_l,
                pen_l: joint.pen_l,
                lam_a: joint.lam_a,
                pen_a: joint.pen_a,
                gb: gear.gb,
                ratio: gear.ratio,
                phase_raw: gear.phase_raw,
                phase_cont: gear.phase_cont,
            });
        }
        Ok(joints)
    }

    /// Pack the contact scene for the device: pairs, points, and each body's
    /// CSR range over the pair list.
    ///
    /// The kernel rebuilds rows from these inputs plus live poses, so this is
    /// the whole of what the host has to send per step. Each contact is emitted
    /// once per endpoint (two pair records), while each endpoint records its own
    /// CSR `[pair_start, pair_count)` and visits only its constraints.
    ///
    /// Returns `(scene, pair_ranges, joint_ranges)` where each range list maps
    /// body `h` to `(start, count)` in the scene's pair or joint incidence
    /// region.
    ///
    /// # Errors
    /// Returns an error for self-contacts, out-of-roster endpoints, indices
    /// that cannot cross the packed device ABI, or a malformed gear reference
    /// ([`crate::gpu::GpuContactSceneError::GearReferenceOutOfRange`] /
    /// [`crate::gpu::GpuContactSceneError::GearReferenceKind`]) instead of
    /// dropping the constraint.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one packing pass interleaves pairs, points and joint records; the returned ranges are its result"
    pub fn gpu_contact_scene(
        &self,
    ) -> Result<GpuContactSceneStaging, crate::gpu::GpuContactSceneError> {
        use crate::gpu::{GpuContactPair, GpuContactPoint, GpuPairSides};

        let mut points = Vec::new();
        let mut pairs = Vec::with_capacity(self.pairs.len());
        for pair in &self.pairs {
            let point_start = u32::try_from(points.len()).map_err(|_| {
                crate::gpu::GpuContactSceneError::IndexOverflow {
                    field: "point_start",
                    value: points.len(),
                }
            })?;
            for pt in &pair.points {
                points.push(GpuContactPoint {
                    ra: pt.ra.to_array(),
                    rb: pt.rb.to_array(),
                    lam: pt.lam,
                    pen: pt.pen,
                    stuck: pt.stuck,
                    roll_lam: pt.roll_lam,
                });
            }
            // The kernel rebuilds the friction frame from the packed tangent:
            // project the same body-A-wins axis the CPU `friction_frame` uses.
            let (t1, _, _) =
                rows::friction_frame(&self.bodies[pair.a], &self.bodies[pair.b], pair.n);
            let (ba, bb) = (&self.bodies[pair.a], &self.bodies[pair.b]);
            pairs.push(GpuContactPair {
                a: u32::try_from(pair.a).map_err(|_| {
                    crate::gpu::GpuContactSceneError::IndexOverflow {
                        field: "pair.a",
                        value: pair.a,
                    }
                })?,
                b: u32::try_from(pair.b).map_err(|_| {
                    crate::gpu::GpuContactSceneError::IndexOverflow {
                        field: "pair.b",
                        value: pair.b,
                    }
                })?,
                n: pair.n.to_array(),
                mu: pair.mu,
                gap: pair.gap,
                point_start,
                point_count: u32::try_from(pair.points.len()).map_err(|_| {
                    crate::gpu::GpuContactSceneError::IndexOverflow {
                        field: "pair.point_count",
                        value: pair.points.len(),
                    }
                })?,
                t1: t1.to_array(),
                // Same `max`-across-the-pair rule as the CPU rows.
                mu_roll: ba.rolling_friction.max(bb.rolling_friction),
                mu_spin: ba.torsion_friction.max(bb.torsion_friction),
            });
        }

        let joints = self.gpu_joint_scene()?;

        // Soft contacts share the pair/point regions (#350): one pair record
        // per contact in the legacy form (duplicated per endpoint by the
        // adjacency ordering below), appended after the rigid pairs so every
        // rigid index is unchanged.
        let (soft_pairs, soft_points, soft_pair_sides, soft_sides) =
            self.gpu_soft_scene_records()?;
        points.extend(soft_points);
        // Weighted soft contacts (#350 M4) list every participant on their
        // sides; each of them must find the pair in its CSR range. The rigid
        // prefix keeps its exact legacy record order and ranges; the weighted
        // records follow, duplicated per record like the legacy pairs (the
        // primal stamps only the dual owner), and the per-vertex incidence list
        // is rebuilt so a vertex sees its rigid records then its soft ones.
        let weighted = soft_pair_sides
            .iter()
            .any(|range| range.a_count + range.b_count > 0);
        let (ordered, ranges, pair_sides) = if weighted {
            // Both record kinds are duplicated per participant (as the legacy
            // adjacency does for every pair) so the dual-owner invariant keeps
            // one point-range writer. The records are then reordered by the
            // per-vertex incidence list; with no soft incidences that order is
            // exactly the legacy one, and the rigid prefix keeps its relative
            // order when soft ones are appended.
            let mut records: Vec<crate::gpu::GpuContactPair> = pairs.clone();
            let mut record_sides = vec![GpuPairSides::default(); records.len()];
            let mut incidences: Vec<(u32, u32)> = Vec::new();
            for (index, pair) in records.iter().enumerate() {
                incidences.push((pair.a, index as u32));
                incidences.push((pair.b, index as u32));
            }
            for (contact, record) in soft_pairs.iter().enumerate() {
                let range = soft_pair_sides[contact];
                if range.a_count + range.b_count == 0 {
                    // One legacy record with one incidence per endpoint: the
                    // adjacency duplicates it into each endpoint's range, so
                    // each endpoint stamps it once (the CPU sweep shape).
                    let index = records.len() as u32;
                    records.push(*record);
                    record_sides.push(range);
                    incidences.push((record.a, index));
                    incidences.push((record.b, index));
                    continue;
                }
                let mut participants = Vec::new();
                for (start, count) in [
                    (range.a_start, range.a_count),
                    (range.b_start, range.b_count),
                ] {
                    for entry in 0..count {
                        participants.push(soft_sides[(start + entry) as usize].vertex);
                    }
                }
                participants.sort_unstable();
                participants.dedup();
                for vertex in participants {
                    let index = records.len() as u32;
                    records.push(*record);
                    record_sides.push(range);
                    incidences.push((vertex, index));
                }
            }
            let (order, ranges) =
                ornis_wgpu_backend::payload_adjacency(self.gpu_vertex_count(), &incidences)?
                    .into_parts();
            let ranges = ranges
                .into_iter()
                .map(|range| (range.start, range.count))
                .collect();
            let ordered: Vec<_> = order.iter().map(|&index| records[index as usize]).collect();
            let pair_sides: Vec<_> = order
                .iter()
                .map(|&index| record_sides[index as usize])
                .collect();
            (ordered, ranges, pair_sides)
        } else {
            pairs.extend(soft_pairs);
            let edges: Vec<_> = pairs.iter().map(|pair| (pair.a, pair.b)).collect();
            let (order, ranges) =
                ornis_wgpu_backend::endpoint_adjacency(self.gpu_vertex_count(), &edges)?
                    .into_parts();
            let ordered: Vec<_> = order
                .into_iter()
                .map(|index| pairs[index as usize])
                .collect();
            let ranges = ranges
                .into_iter()
                .map(|range| (range.start, range.count))
                .collect();
            let pair_sides = vec![GpuPairSides::default(); ordered.len()];
            (ordered, ranges, pair_sides)
        };

        let mut scene = crate::gpu::GpuContactScene::pack_with_joints(&ordered, &points, &joints)?;
        let joint_ranges = scene.attach_joint_incidence(self.bodies.len(), &joints)?;
        // Weighted participants sit between the joint incidence list and the
        // element region (#350 M4).
        scene.attach_sides(&pair_sides, &soft_sides)?;
        // Elements are the scene tail after the side list (#350).
        // The per-vertex ranges they return must be exactly the ranges already
        // staged in the particle system records, or a particle would read a
        // neighbour's element slice.
        let elements = self.gpu_element_scene();
        let element_ranges = scene.attach_elements(self.gpu_vertex_count(), &elements)?;
        debug_assert_eq!(
            element_ranges,
            self.gpu_element_ranges(),
            "packed element incidence must match the staged particle CSR"
        );
        Ok((scene, ranges, joint_ranges))
    }

    /// Basic joint scalar rows per body for GPU multi-row staging.
    ///
    /// Emits the primal rows of `Ball`, `Fixed`, `Revolute` and `Prismatic`
    /// with ALPHA regularization, duals, per-axis penalties, ball-socket
    /// geometric stiffness, hinge/slide angular rows and one-sided limits,
    /// mirroring `AvbdEngine::solve_body`. `Distance`, `Rope`, `Spring`,
    /// `Wheel`, `SixDof`, `Motor` and `Gear` have no host-row reference: they
    /// are assembled only from the packed scene on device. The packed-scene
    /// device path ignores these compatibility rows (`joint_count > 0`); they
    /// remain the staged host reference for `avbd_stage_multi_solve`.
    ///
    /// **Keep in sync with `AvbdEngine::solve_body`** (`avbd/assembly.rs`).
    #[cfg(feature = "gpu")]
    // qual:allow(complexity, max_cognitive=226) reason: "one match per row domain mirrors the CPU solve_body assembly; splitting would duplicate the shared frame setup"
    // qual:allow(complexity, max_cyclomatic=56) reason: "each row domain (linear, geometric, angular, limit) branches per kind exactly like solve_body"
    // qual:allow(complexity, max_nesting_depth=7) reason: "joint -> row domain -> kind -> side is the physical nesting of one joint assembly"
    // qual:allow(complexity, max_function_lines=271) reason: "the compatibility oracle keeps every kind's rows next to the CPU assembly it mirrors"
    pub fn gpu_avbd_joint_rows_by_body(&self) -> Vec<Vec<crate::gpu::GpuAvbdRow>> {
        let mut per_body = vec![Vec::new(); self.bodies.len()];
        for joint in &self.joints {
            if !matches!(
                joint.kind,
                AvbdJointKind::Ball
                    | AvbdJointKind::Fixed
                    | AvbdJointKind::Revolute
                    | AvbdJointKind::Prismatic
            ) {
                continue;
            }
            let a = &self.bodies[joint.a];
            let b = &self.bodies[joint.b];
            let rot0_a = self.rot0.get(joint.a).copied().unwrap_or(a.orientation);
            let rot0_b = self.rot0.get(joint.b).copied().unwrap_or(b.orientation);
            let pa = a.position + a.orientation * joint.la;
            let pb = b.position + b.orientation * joint.lb;
            let pa0 = self.pos0.get(joint.a).copied().unwrap_or(a.position) + rot0_a * joint.la;
            let pb0 = self.pos0.get(joint.b).copied().unwrap_or(b.position) + rot0_b * joint.lb;
            let live = pa - pb;
            let c0v = pa0 - pb0;
            let mut fl = Vec3::ZERO;
            match joint.kind {
                AvbdJointKind::Prismatic => {
                    // Two rows perpendicular to the live slide axis.
                    let wa = (a.orientation * joint.ax_a).normalize_or(Vec3::Z);
                    let (u, v) = crate::math::tangent_basis(wa);
                    for (axis, li) in [(u, 0usize), (v, 1)] {
                        let c = (live - ALPHA * c0v).dot(axis);
                        let f = joint.pen_l[li] * c + joint.lam_l[li];
                        if !rows::row_live(c, f) {
                            continue;
                        }
                        fl += axis * f;
                        let r_side_a = a.orientation * joint.la;
                        let r_side_b = b.orientation * joint.lb;
                        for side in [joint.a, joint.b] {
                            let is_a = side == joint.a;
                            let sign = if is_a { 1.0 } else { -1.0 };
                            let r_side = if is_a { r_side_a } else { r_side_b };
                            if let Some(rows_for_side) = per_body.get_mut(side) {
                                rows_for_side.push(crate::gpu::GpuAvbdRow::new(
                                    axis,
                                    joint.pen_l[li],
                                    r_side,
                                    f,
                                    sign,
                                ));
                            }
                        }
                    }
                }
                _ => {
                    for k in 0..ANGULAR_OFFSET {
                        let mut axis = [0.0f32; ANGULAR_OFFSET];
                        axis[k] = 1.0;
                        let axis = Vec3::from_array(axis);
                        let (live, initial) = if joint.kind == AvbdJointKind::Fixed {
                            (live + a.orientation * joint.dref, c0v + rot0_a * joint.dref)
                        } else {
                            (live, c0v)
                        };
                        let c = live[k] - ALPHA * initial[k];
                        let f = joint.pen_l[k] * c + joint.lam_l[k];
                        if !rows::row_live(c, f) {
                            continue;
                        }
                        let r_side_a = a.orientation
                            * (joint.la
                                + if joint.kind == AvbdJointKind::Fixed {
                                    joint.dref
                                } else {
                                    Vec3::ZERO
                                });
                        let r_side_b = b.orientation * joint.lb;
                        fl[k] = f;
                        for side in [joint.a, joint.b] {
                            let is_a = side == joint.a;
                            let sign = if is_a { 1.0 } else { -1.0 };
                            let r_side = if is_a { r_side_a } else { r_side_b };
                            if let Some(rows_for_side) = per_body.get_mut(side) {
                                rows_for_side.push(crate::gpu::GpuAvbdRow::new(
                                    axis,
                                    joint.pen_l[k],
                                    r_side,
                                    f,
                                    sign,
                                ));
                            }
                        }
                    }
                }
            }
            // Geometric stiffness diagonalized, same as CPU `solve_body`.
            let r_a = a.orientation
                * (joint.la
                    + if joint.kind == AvbdJointKind::Fixed {
                        joint.dref
                    } else {
                        Vec3::ZERO
                    });
            let r_b = -(b.orientation * joint.lb);
            let fa = fl.to_array();
            for (r, sign_owner) in [(r_a, joint.a), (r_b, joint.b)] {
                let mut h_mat = [[0.0f32; ANGULAR_OFFSET]; ANGULAR_OFFSET];
                for (k, fk) in fa.iter().enumerate() {
                    let g = rows::geometric_stiffness_ball_socket(k, r);
                    for x in 0..ANGULAR_OFFSET {
                        for y in 0..ANGULAR_OFFSET {
                            h_mat[x][y] += g[x][y] * fk;
                        }
                    }
                }
                let hd = rows::diagonalize(h_mat);
                for (axis, pen) in [(Vec3::X, hd.x), (Vec3::Y, hd.y), (Vec3::Z, hd.z)] {
                    if pen == 0.0 {
                        continue;
                    }
                    if let Some(rows_for_side) = per_body.get_mut(sign_owner) {
                        rows_for_side.push(crate::gpu::GpuAvbdRow::angular(axis, pen, 0.0));
                    }
                }
            }
            match joint.kind {
                AvbdJointKind::Fixed => {
                    let qrel = a.orientation.conjugate() * b.orientation;
                    let diff = rows::quat_diff_vec(qrel, joint.q_ref);
                    let diff0 = rows::quat_diff_vec(rot0_a.conjugate() * rot0_b, joint.q_ref);
                    for k in 0..ANGULAR_OFFSET {
                        let c = diff[k] - ALPHA * diff0[k];
                        let f = joint.pen_a[k] * c + joint.lam_a[k];
                        if !rows::row_live(c, f) {
                            continue;
                        }
                        let dir = a.orientation * SIXDOF_FRAME[k];
                        for side in [joint.a, joint.b] {
                            let g = if side == joint.a { -dir } else { dir };
                            if let Some(rows_for_side) = per_body.get_mut(side) {
                                rows_for_side.push(crate::gpu::GpuAvbdRow::angular(
                                    g,
                                    joint.pen_a[k],
                                    f,
                                ));
                            }
                        }
                    }
                }
                AvbdJointKind::Revolute | AvbdJointKind::Prismatic => {
                    let axa = a.orientation * joint.ax_a;
                    let axb = b.orientation * joint.ax_b;
                    let axa0 = rot0_a * joint.ax_a;
                    let axb0 = rot0_b * joint.ax_b;
                    let (t1, t2) = crate::math::tangent_basis(axa0);
                    for (t, li) in [(t1, 0usize), (t2, 1)] {
                        let c = t.dot(axa - axb) - ALPHA * t.dot(axa0 - axb0);
                        let f = joint.pen_a[li] * c + joint.lam_a[li];
                        if !rows::row_live(c, f) {
                            continue;
                        }
                        for side in [joint.a, joint.b] {
                            let g = if side == joint.a {
                                axa.cross(t)
                            } else {
                                -(axb.cross(t))
                            };
                            if let Some(rows_for_side) = per_body.get_mut(side) {
                                rows_for_side.push(crate::gpu::GpuAvbdRow::angular(
                                    g,
                                    joint.pen_a[li],
                                    f,
                                ));
                            }
                        }
                    }
                }
                _ => {}
            }
            // One-sided limit row (Box2D order: after the equality rows).
            if let Some([lo, hi]) = joint.lim {
                match joint.kind {
                    AvbdJointKind::Revolute => {
                        let wa = (a.orientation * joint.ax_a).normalize_or(Vec3::Z);
                        let angle = rows::wrap_pi(
                            crate::engine::joints::hinge_twist(
                                a.orientation,
                                b.orientation,
                                joint.ax_a,
                            ) - joint.ref_val,
                        );
                        if let Some(lower) =
                            rows::warm_limit_state(angle, lo, hi, LIMIT_SLOP_ANG, joint.acc_lim)
                        {
                            let initial = rows::wrap_pi(
                                crate::engine::joints::hinge_twist(rot0_a, rot0_b, joint.ax_a)
                                    - joint.ref_val,
                            );
                            let c = rows::regularized_limit(
                                angle,
                                initial,
                                if lower { lo } else { hi },
                                lower,
                            );
                            let f_raw = joint.pen_a[2] * c + joint.acc_lim;
                            let f = if lower {
                                f_raw.min(0.0)
                            } else {
                                f_raw.max(0.0)
                            };
                            if rows::row_live(c, f) {
                                for side in [joint.a, joint.b] {
                                    let g = if side == joint.a { -wa } else { wa };
                                    if let Some(rows_for_side) = per_body.get_mut(side) {
                                        rows_for_side.push(crate::gpu::GpuAvbdRow::angular(
                                            g,
                                            joint.pen_a[2],
                                            f,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    AvbdJointKind::Prismatic => {
                        let wa = (a.orientation * joint.ax_a).normalize_or(Vec3::Z);
                        let s = (pb - pa).dot(wa) - joint.ref_val;
                        if let Some(lower) =
                            rows::warm_limit_state(s, lo, hi, LIMIT_SLOP_LIN, joint.lim_dual)
                        {
                            let axis0 = (rot0_a * joint.ax_a).normalize_or(Vec3::Z);
                            let initial = (pb0 - pa0).dot(axis0) - joint.ref_val;
                            let c = rows::regularized_limit(
                                s,
                                initial,
                                if lower { lo } else { hi },
                                lower,
                            );
                            let f_raw = joint.pen_l[2] * c + joint.lim_dual;
                            let f = if lower {
                                f_raw.min(0.0)
                            } else {
                                f_raw.max(0.0)
                            };
                            if rows::row_live(c, f) {
                                for side in [joint.a, joint.b] {
                                    let is_a = side == joint.a;
                                    let r_side = if is_a {
                                        a.orientation * joint.la
                                    } else {
                                        b.orientation * joint.lb
                                    };
                                    let lsign = if is_a { -1.0 } else { 1.0 };
                                    if let Some(rows_for_side) = per_body.get_mut(side) {
                                        rows_for_side.push(crate::gpu::GpuAvbdRow::new(
                                            wa,
                                            joint.pen_l[2],
                                            r_side,
                                            f,
                                            lsign,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        per_body
    }

    /// Stage inertial records and basic joint rows as rung-3 multi-row systems.
    ///
    /// Contacts are intentionally absent: use [`Self::gpu_avbd_multi_scene_systems`]
    /// to attach the packed scene from which the kernel rebuilds them. Returns
    /// `(systems, flattened_joint_rows)` matching `WgpuAvbdMultiSolver`.
    ///
    /// Row indices ride in the system record as `f32` (`row_start`/
    /// `row_count`), which the kernel reads back with `as u32`. Integers are
    /// exact only up to 2^24; past that the index would be silently rounded,
    /// so the bound is asserted here rather than trusted.
    #[cfg(feature = "gpu")]
    #[deprecated(note = "joint rows only; use gpu_avbd_multi_scene_systems for contact scenes")]
    #[must_use]
    pub fn gpu_avbd_multi_systems(
        &self,
        dt: f32,
    ) -> (
        Vec<crate::gpu::GpuAvbdMultiSystem>,
        Vec<crate::gpu::GpuAvbdRow>,
    ) {
        let mut systems = self.gpu_avbd_inertial_systems(dt);
        // Contacts and packed joints are stamped on the DEVICE from
        // `GpuContactScene` because their geometry depends on live poses. This
        // deprecated staging half still returns compatibility joint rows; the
        // packed-scene path ignores them whenever `joint_count > 0`.
        let joint_rows = self.gpu_avbd_joint_rows_by_body();
        let mut flat_rows = Vec::new();
        for (h, system) in systems.iter_mut().enumerate() {
            let start = flat_rows.len() as u32;
            let body_rows: Vec<_> = joint_rows.get(h).cloned().unwrap_or_default();
            let count = body_rows.len() as u32;
            flat_rows.extend(body_rows);
            system.row_start = start as f32;
            system.row_count = count as f32;
        }
        assert!(
            flat_rows.len() < (1 << 24),
            "row staging has {} rows; indices ride in f32 and are exact only below 2^24",
            flat_rows.len()
        );
        (systems, flat_rows)
    }

    /// Stage compatibility joint rows and the device-built contact/joint scene
    /// as one coherent input bundle for [`crate::gpu::WgpuAvbdMultiSolver`].
    ///
    /// Use this instead of attaching pair ranges manually: every returned system
    /// already points at its own incident pairs in the returned scene.
    ///
    /// # Errors
    /// Returns an error when contact indices cannot cross the packed device ABI.
    #[cfg(feature = "gpu")]
    #[allow(deprecated)] // coherent scene API deliberately reuses the joint-only staging half
    pub fn gpu_avbd_multi_scene_systems(
        &self,
        dt: f32,
    ) -> Result<
        (
            Vec<crate::gpu::GpuAvbdMultiSystem>,
            Vec<crate::gpu::GpuAvbdRow>,
            crate::gpu::GpuContactScene,
        ),
        crate::gpu::GpuContactSceneError,
    > {
        let (mut systems, rows) = self.gpu_avbd_multi_systems(dt);
        let (scene, pair_ranges, joint_ranges) = self.gpu_contact_scene()?;
        attach_scene_ranges(&mut systems, &pair_ranges, &joint_ranges, None);
        Ok((systems, rows, scene))
    }

    fn solvable(&self, h: usize) -> bool {
        self.bodies[h].body_type == BodyType::Dynamic && self.bodies[h].inv_mass > 0.0
    }

    /// Test hook: snapshot the bodies so a caller can run the device sweep on
    /// a copy of the same state. `#[doc(hidden)]`, not a stable API.
    #[doc(hidden)]
    pub fn bodies_for_test(&self) -> Vec<RigidBody> {
        self.bodies.clone()
    }

    /// Test hook: run one CPU primal sweep for `h`, for parity checks against
    /// the device kernel. `#[doc(hidden)]`, not a stable API.
    #[doc(hidden)]
    pub fn solve_body_for_test(&mut self, h: usize) {
        self.solve_body(h);
    }

    /// Derive one colour's systems from the step's shared base records.
    ///
    /// `base` is [`Self::gpu_avbd_inertial_systems`] and `joint_rows` is
    /// [`Self::gpu_avbd_joint_rows_by_body`] for the same engine state. Both
    /// are colour-independent pure functions of `&self`, so a colour only
    /// gates its solve and attaches its row range: rebuilding them per colour
    /// repeats identical work with bit-identical output.
    #[cfg(feature = "gpu")]
    fn gpu_avbd_colored_systems_from(
        base: &[crate::gpu::GpuAvbdMultiSystem],
        joint_rows: &[Vec<crate::gpu::GpuAvbdRow>],
        in_color: &[bool],
    ) -> (
        Vec<crate::gpu::GpuAvbdMultiSystem>,
        Vec<crate::gpu::GpuAvbdRow>,
    ) {
        let mut systems = base.to_vec();
        let mut flat_rows = Vec::new();
        for (h, system) in systems.iter_mut().enumerate() {
            if system.is_particle() {
                // A particle's row words are its element CSR range, not host
                // rows: keep them staged and only gate the solve.
                if !in_color.get(h).copied().unwrap_or(false) {
                    system.disable_solve();
                }
                continue;
            }
            if !in_color.get(h).copied().unwrap_or(false) {
                // Neighbours still need the real mass for separated dampers
                // and the real shape/pose for every row. Gate only this solve.
                system.disable_solve();
                system.row_start = 0.0;
                system.row_count = 0.0;
                continue;
            }
            let start = flat_rows.len() as u32;
            let body_rows = joint_rows.get(h).cloned().unwrap_or_default();
            let count = body_rows.len() as u32;
            flat_rows.extend(body_rows);
            system.row_start = start as f32;
            system.row_count = count as f32;
        }
        (systems, flat_rows)
    }

    /// Stage one colour's worth of the scene for a colour-ordered sweep.
    ///
    /// The body list keeps scene indices so writeback lands on the right body.
    /// Only the selected colour receives compatibility joint rows; contact and
    /// packed joint rows are rebuilt on device. Bodies outside the
    /// colour retain real mass, shape and pose for their neighbours, but their
    /// independent solve gate is disabled.
    #[cfg(feature = "gpu")]
    #[deprecated(note = "joint rows only; pair ranges require the device-scene API")]
    #[must_use]
    pub fn gpu_avbd_colored_systems(
        &self,
        dt: f32,
        in_color: &[bool],
    ) -> (
        Vec<crate::gpu::GpuAvbdMultiSystem>,
        Vec<crate::gpu::GpuAvbdRow>,
    ) {
        let base = self.gpu_avbd_inertial_systems(dt);
        // Build the same compatibility-row oracle used by the CPU comparison;
        // packed-scene dispatches rebuild these rows from live poses instead.
        let joint_rows = self.gpu_avbd_joint_rows_by_body();
        Self::gpu_avbd_colored_systems_from(&base, &joint_rows, in_color)
    }

    fn ensure_scratch(&mut self) {
        let n = self.bodies.len();
        let old = self.pos0.len();
        self.pos0.resize(n, Vec3::ZERO);
        self.rot0.resize(n, Quat::IDENTITY);
        self.inertial.resize(n, Vec3::ZERO);
        self.inertial_rot.resize(n, Quat::IDENTITY);
        self.pre_vel.resize(n, Vec3::ZERO);
        self.sleep_timer.resize(n, 0.0);
        self.asleep.resize(n, false);
        // New indices start life with no teleport: baseline = current pose.
        self.prev_pos.resize(n, Vec3::ZERO);
        self.prev_rot.resize(n, Quat::IDENTITY);
        for h in old.min(n)..n {
            self.prev_pos[h] = self.bodies[h].position;
            self.prev_rot[h] = self.bodies[h].orientation;
        }
    }
}

/// Attach each body's contact and joint CSR ranges.
///
/// A body outside the current colour keeps zero ranges: its solve gate is
/// already disabled, and the kernel must not stamp constraints for it.
#[cfg(feature = "gpu")]
fn attach_scene_ranges(
    systems: &mut [crate::gpu::GpuAvbdMultiSystem],
    pair_ranges: &[(u32, u32)],
    joint_ranges: &[(u32, u32)],
    in_color: Option<&[bool]>,
) {
    for (h, system) in systems.iter_mut().enumerate() {
        let enabled = in_color.is_none_or(|mask| mask.get(h).copied().unwrap_or(false));
        let (pair_start, pair_count) = pair_ranges.get(h).copied().unwrap_or((0, 0));
        let (joint_start, joint_count) = joint_ranges.get(h).copied().unwrap_or((0, 0));
        system.pair_start = if enabled { pair_start as f32 } else { 0.0 };
        system.pair_count = if enabled { pair_count as f32 } else { 0.0 };
        system.joint_start = if enabled { joint_start as f32 } else { 0.0 };
        system.joint_count = if enabled { joint_count as f32 } else { 0.0 };
    }
}

/// Fixed step used by the solver tuning (the formulation is dt-parametric
/// through the mass terms; the iteration count is tuned for 1/60).
const DT_STEP: f32 = 1.0 / 60.0;
/// Fixed-step accumulator cap: at most this many 1/60 s substeps per
/// `step` call; larger host debts clamp (slow motion under extreme load
/// instead of the spiral of death). Matches the builtin spirit (12
/// substeps of its own loop) while keeping AVBD's core single-step.
const MAX_SUBSTEPS: usize = 4;
impl PhysicsEngine for AvbdEngine {
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.step_cpu(dt);
    }

    fn add_body(&mut self, body: RigidBody) -> BodyHandle {
        self.bodies.push(body);
        BodyHandle::from(self.bodies.len() - 1)
    }

    fn remove_body(&mut self, handle: BodyHandle) {
        let hi = handle.index();
        if hi >= self.bodies.len() {
            return;
        }
        let last = self.bodies.len() - 1;
        // Mirror the builtin: exiting trigger pairs report Exited.
        let mut exited: Vec<(usize, usize)> = self
            .prev_trigger
            .iter()
            .filter(|(a, b)| *a == hi || *b == hi)
            .map(|(a, b)| (*a, *b))
            .collect();
        exited.sort_unstable();
        for (a, b) in exited {
            self.trigger_events.push(TriggerEvent {
                body_a: crate::body::BodyHandle::from(a),
                body_b: crate::body::BodyHandle::from(b),
                kind: TriggerEventKind::Exited,
            });
        }
        self.bodies.swap_remove(hi);
        let map = |h: usize| if h == last { hi } else { h };
        self.pairs.retain_mut(|p| {
            if p.a == hi || p.b == hi {
                return false;
            }
            p.a = map(p.a);
            p.b = map(p.b);
            true
        });
        self.pair_csr.invalidate();
        let removed = self.joints.iter().map(|j| j.a == hi || j.b == hi).collect();
        self.retain_joints(removed);
        for j in &mut self.joints {
            j.a = map(j.a);
            j.b = map(j.b);
        }
        // Handle-keyed state is stale after the swap (builtin parity).
        self.prev_touch.clear();
        self.prev_trigger.retain(|(a, b)| *a != hi && *b != hi);
        let mut remapped = BTreeSet::new();
        for (a, b) in &self.prev_trigger {
            remapped.insert((map(*a).min(map(*b)), map(*a).max(map(*b))));
        }
        self.prev_trigger = remapped;
        self.contact_events.clear();
        // Sleep vecs stay parallel; indices shifted, so wake everything
        // (removal is rare and correctness beats one quiet timer).
        if hi < self.sleep_timer.len() {
            self.sleep_timer.swap_remove(hi);
            self.asleep.swap_remove(hi);
        }
        if hi < self.prev_pos.len() {
            self.prev_pos.swap_remove(hi);
            self.prev_rot.swap_remove(hi);
        }
        for h in 0..self.bodies.len() {
            self.wake_body(h);
        }
    }

    fn get_body(&self, handle: BodyHandle) -> Option<&RigidBody> {
        self.bodies.get(usize::from(handle))
    }

    fn get_body_mut(&mut self, handle: BodyHandle) -> Option<&mut RigidBody> {
        self.bodies.get_mut(usize::from(handle))
    }

    fn add_joint(
        &mut self,
        body_a: BodyHandle,
        body_b: BodyHandle,
        kind: JointKind,
    ) -> Result<JointHandle, JointError> {
        crate::migration::validate_joint(&kind)?;
        // A new constraint disturbs both assemblies (builtin wakes the
        // island; AVBD wakes per body). Spurious wake on rejected specs is
        // harmless — one quiet timer restarts.
        self.wake_body(usize::from(body_a));
        self.wake_body(usize::from(body_b));
        let (ia, ib) = (usize::from(body_a), usize::from(body_b));
        if ia == ib {
            return Err(JointError::SelfJoint { handle: ia });
        }
        if ia >= self.bodies.len() || ib >= self.bodies.len() {
            return Err(JointError::InvalidHandles { a: ia, b: ib });
        }
        // Gear holds no bodies of its own (coordinates other joints):
        // validate + capture the assembly constant up front; rows resolve
        // both sides directly (mirrors the builtin validation).
        if let JointKind::Gear {
            joint_a,
            joint_b,
            ratio,
        } = kind
        {
            if !ratio.is_finite() {
                return Err(JointError::NonFinite {
                    field: "ratio".to_string(),
                });
            }
            let (Some(ja), Some(jb)) = (
                self.joints.get(joint_a.index()),
                self.joints.get(joint_b.index()),
            ) else {
                return Err(JointError::UnknownRef {
                    handle: self.joints.len(),
                });
            };
            if !matches!(ja.kind, AvbdJointKind::Revolute | AvbdJointKind::Prismatic)
                || !matches!(jb.kind, AvbdJointKind::Revolute | AvbdJointKind::Prismatic)
            {
                return Err(JointError::Unsupported {
                    detail: "gear must coordinate revolute/prismatic joints".to_string(),
                });
            }
            // NOTE: coordinates read the REFERENCED joints' bodies.
            let ca = {
                let (x, y) = (&self.bodies[ja.a], &self.bodies[ja.b]);
                Self::joint_coordinate(ja, x, y).unwrap_or(0.0)
            };
            let cb = {
                let (x, y) = (&self.bodies[jb.a], &self.bodies[jb.b]);
                Self::joint_coordinate(jb, x, y).unwrap_or(0.0)
            };
            let joint = AvbdJoint {
                a: ia,
                b: ib,
                la: Vec3::ZERO,
                lb: Vec3::ZERO,
                ax_a: Vec3::X,
                ax_b: Vec3::X,
                bx_a: Vec3::X,
                bx_b: Vec3::X,
                susp: [0.0; 2],
                kind: AvbdJointKind::Gear,
                spec: kind,
                ref_val: ca + ratio * cb,
                spin_ref: 0.0,
                q_ref: Quat::IDENTITY,
                lim: None,
                mot: None,
                servo: None,
                acc_lim: 0.0,
                lim_dual: 0.0,
                gb: [joint_a.index(), joint_b.index()],
                gratio: ratio,
                gear_mem: None,
                six_lin: [AxisConfig::Free; ANGULAR_OFFSET],
                six_ang: [AxisConfig::Free; ANGULAR_OFFSET],
                dref: Vec3::ZERO,
                sacc: [0.0; SPATIAL_DOF],
                lam_l: [0.0; ANGULAR_OFFSET],
                lam_a: [0.0; ANGULAR_OFFSET],
                pen_l: [JOINT_PENALTY_INIT; ANGULAR_OFFSET],
                pen_a: [JOINT_PENALTY_INIT; ANGULAR_OFFSET],
            };
            self.joints.push(joint);
            return Ok(JointHandle::from(self.joints.len() - 1));
        }
        let ba = &self.bodies[ia];
        let bb = &self.bodies[ib];
        // Frames + assembly references, resolved once in the shared
        // `joint::resolve_joint` (same values the builtin engine captures).
        let Some(r) = crate::joint::resolve_joint(
            &kind,
            ba.position,
            ba.orientation,
            bb.position,
            bb.orientation,
        ) else {
            return Err(crate::errors::JointError::BadAxis {
                detail: "joint frame resolve failed".into(),
            });
        };
        let mut joint = AvbdJoint {
            a: ia,
            b: ib,
            la: r.la,
            lb: r.lb,
            ax_a: r.ax_a,
            ax_b: r.ax_b,
            bx_a: r.bx_a,
            bx_b: r.bx_b,
            susp: [0.0; 2],
            kind: AvbdJointKind::Ball,
            spec: kind,
            ref_val: 0.0,
            spin_ref: r.ref_angle,
            q_ref: r.ref_quat,
            lim: None,
            mot: None,
            servo: None,
            acc_lim: 0.0,
            lim_dual: 0.0,
            gb: [0; 2],
            gratio: 0.0,
            gear_mem: None,
            six_lin: [AxisConfig::Free; ANGULAR_OFFSET],
            six_ang: [AxisConfig::Free; ANGULAR_OFFSET],
            dref: r.ref_anchor_delta,
            sacc: [0.0; SPATIAL_DOF],
            lam_l: [0.0; ANGULAR_OFFSET],
            lam_a: [0.0; ANGULAR_OFFSET],
            pen_l: [JOINT_PENALTY_INIT; ANGULAR_OFFSET],
            pen_a: [JOINT_PENALTY_INIT; ANGULAR_OFFSET],
        };
        match kind {
            JointKind::Ball { .. } => {}
            JointKind::Revolute { limit, motor, .. } => {
                // Admission policy: degenerate hinge axes reject (the
                // builtin substitutes a fallback instead).
                if r.degenerate {
                    return Err(JointError::BadAxis {
                        detail: "degenerate revolute hinge axis".to_string(),
                    });
                }
                joint.kind = AvbdJointKind::Revolute;
                joint.ref_val = r.ref_angle;
                joint.lim = limit.map(|l| [l.min, l.max]);
                joint.mot = motor.map(|m| [m.target_speed, m.max_torque]);
            }
            JointKind::Prismatic { limit, motor, .. } => {
                if r.degenerate {
                    return Err(JointError::BadAxis {
                        detail: "degenerate prismatic slide axis".to_string(),
                    });
                }
                joint.kind = AvbdJointKind::Prismatic;
                joint.ref_val = r.ref_length;
                joint.lim = limit.map(|l| [l.min, l.max]);
                joint.mot = motor.map(|m| [m.target_speed, m.max_force]);
            }
            JointKind::Fixed { .. } => {
                joint.kind = AvbdJointKind::Fixed;
                joint.q_ref = r.ref_quat;
            }
            JointKind::Distance { .. } => {
                joint.kind = AvbdJointKind::Distance;
                joint.ref_val = r.ref_distance;
            }
            JointKind::Rope { max_distance, .. } => {
                joint.kind = AvbdJointKind::Rope;
                joint.ref_val = max_distance;
            }
            JointKind::Spring { motor, .. } => {
                // Rest length rides in the spec motor (`target_position`,
                // read live from `j.spec` by the spring rows); the row
                // reference mirrors it for snapshots and sleep residuals.
                joint.kind = AvbdJointKind::Spring;
                joint.ref_val = motor.target_position;
            }
            JointKind::Wheel {
                suspension, motor, ..
            } => {
                joint.kind = AvbdJointKind::Wheel;
                joint.ref_val = r.ref_length;
                joint.susp = [suspension.frequency_hz, suspension.damping_ratio];
                joint.mot = motor.map(|m| [m.target_speed, m.max_torque]);
            }
            JointKind::Gear { .. } => {
                // Handled by the early gear block above; unreachable here.
                return Err(JointError::Unsupported {
                    detail: "gear handled above".to_string(),
                });
            }
            JointKind::SixDof {
                linear, angular, ..
            } => {
                joint.kind = AvbdJointKind::SixDof;
                joint.six_lin = linear;
                joint.six_ang = angular;
                joint.q_ref = r.ref_quat;
                joint.dref = r.ref_anchor_delta;
            }
            JointKind::Motor { .. } => {
                // Free drive: no anchors/axes to normalize (the resolve
                // already captured the assembly pose into `q_ref`/`dref`
                // for snapshots and the rest residual); targets and
                // budgets ride live in the spec.
                joint.kind = AvbdJointKind::Motor;
                joint.q_ref = r.ref_quat;
                joint.dref = r.ref_anchor_delta;
            }
        };
        self.joints.push(joint);
        Ok(JointHandle::from(self.joints.len() - 1))
    }

    fn remove_joint(&mut self, handle: JointHandle) {
        if handle.index() < self.joints.len() {
            let (a, b) = (self.joints[handle.index()].a, self.joints[handle.index()].b);
            self.wake_body(a);
            self.wake_body(b);
            let mut removed = vec![false; self.joints.len()];
            removed[handle.index()] = true;
            self.retain_joints(removed);
        }
    }

    fn raycast(&self, ray: Ray, max_dist: f32) -> Result<Option<RaycastHit>, QueryError> {
        crate::errors::check_ray_input(ray.origin, ray.direction, max_dist)?;
        let mut closest: Option<RaycastHit> = None;
        for (h, body) in self.bodies.iter().enumerate() {
            let inverse = body.orientation.inverse();
            let origin = inverse * (ray.origin - body.position);
            let direction = inverse * ray.direction;
            let Some((distance, local_normal)) =
                raycast_shape_hit(&body.shape, origin, direction, max_dist)
            else {
                continue;
            };
            let nearer = closest.as_ref().is_none_or(|c| distance < c.distance);
            if nearer {
                closest = Some(RaycastHit {
                    handle: BodyHandle::from(h),
                    point: ray.point_at(distance),
                    normal: (body.orientation * local_normal).normalize_or(Vec3::Y),
                    distance,
                });
            }
        }
        Ok(closest)
    }

    fn shapecast(&self, shape: &Shape, from: Vec3, to: Vec3) -> Option<RaycastHit> {
        let mover = ShapeRef {
            shape,
            pos: from,
            rot: Quat::IDENTITY,
        };
        let targets = self.bodies.iter().enumerate().map(|(h, b)| {
            (
                crate::body::BodyHandle::from(h),
                ShapeRef {
                    shape: &b.shape,
                    pos: b.position,
                    rot: b.orientation,
                },
            )
        });
        cast_shape(mover, to - from, targets).map(|h| RaycastHit {
            handle: h.handle,
            point: h.point,
            normal: h.normal,
            distance: h.t,
        })
    }

    fn drain_trigger_events(&mut self) -> Vec<TriggerEvent> {
        std::mem::take(&mut self.trigger_events)
    }

    fn drain_contact_events(&mut self) -> Vec<ContactEvent> {
        std::mem::take(&mut self.contact_events)
    }

    fn wake_body(&mut self, handle: BodyHandle) {
        self.wake_body(handle.index());
    }
}

impl AvbdEngine {
    /// CPU-only `step`, ignoring any attached GPU dispatch. Used as the
    /// non-recursive core `step` runs today, and as the explicit reference
    /// kernel; **not** a GPU fallback in GPU-only mode.
    pub fn step_cpu(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        // Fixed-step accumulator: catch up in exact `DT_STEP` increments so
        // 120 Hz hosts alternate sim/skip and hitch frames replay whole
        // steps; past the cap the debt clamps (slow motion, never spiral).
        self.time_debt = (self.time_debt + dt).min(DT_STEP * MAX_SUBSTEPS as f32);
        let mut n = 0;
        // A step counts as a fallback if any of its substeps ran on the CPU
        // while a device solver was attached. Counting here (not inside
        // `step_inner`) keeps the number aligned with completed steps.
        #[cfg(feature = "gpu")]
        let mut fell_back = false;
        while self.time_debt >= DT_STEP && n < MAX_SUBSTEPS {
            self.time_debt -= DT_STEP;
            n += 1;
            let last = self.time_debt < DT_STEP || n == MAX_SUBSTEPS;
            #[cfg(feature = "gpu")]
            {
                self.gpu_step_fell_back = false;
            }
            self.step_inner(last);
            #[cfg(feature = "gpu")]
            {
                fell_back |= self.gpu_step_fell_back;
            }
        }
        #[cfg(feature = "gpu")]
        if fell_back {
            self.gpu_fallback_steps += 1;
        }
    }

    /// Reconcile trigger and solid-contact transitions after a step.
    fn emit_events(&mut self, trigger_now: BTreeSet<(usize, usize)>) {
        for (a, b) in trigger_now.symmetric_difference(&self.prev_trigger) {
            let (a, b) = (*a, *b);
            let entered = trigger_now.contains(&(a, b));
            self.trigger_events.push(TriggerEvent {
                body_a: crate::body::BodyHandle::from(a),
                body_b: crate::body::BodyHandle::from(b),
                kind: if entered {
                    TriggerEventKind::Entered
                } else {
                    TriggerEventKind::Exited
                },
            });
        }
        self.prev_trigger = trigger_now;
        let mut touch_now = BTreeSet::new();
        let mut hits: Vec<ContactEvent> = Vec::new();
        for p in &self.pairs {
            let a = &self.bodies[p.a];
            let b = &self.bodies[p.b];
            let mut deepest = 0.0f32;
            let mut witness = (a.position + b.position) * HALF;
            for pt in &p.points {
                let pa = a.position + a.orientation * pt.ra;
                let pb = b.position + b.orientation * pt.rb;
                let gap = p.n.dot(pa - pb);
                if -gap > deepest {
                    deepest = -gap;
                    witness = pa;
                }
            }
            if deepest > CONTACT_BEGIN_SLOP {
                touch_now.insert((p.a, p.b));
                if !self.prev_touch.contains(&(p.a, p.b)) {
                    let approach = -((self.pre_vel[p.a] - self.pre_vel[p.b]).dot(p.n));
                    if approach > CONTACT_HIT_THRESHOLD {
                        hits.push(ContactEvent {
                            body_a: crate::body::BodyHandle::from(p.a),
                            body_b: crate::body::BodyHandle::from(p.b),
                            kind: ContactEventKind::Hit {
                                point: witness,
                                normal: -p.n,
                                approach_speed: approach,
                            },
                        });
                    }
                }
            }
        }
        for (a, b) in touch_now.symmetric_difference(&self.prev_touch) {
            let (a, b) = (*a, *b);
            self.contact_events.push(ContactEvent {
                body_a: crate::body::BodyHandle::from(a),
                body_b: crate::body::BodyHandle::from(b),
                kind: if touch_now.contains(&(a, b)) {
                    ContactEventKind::Begin
                } else {
                    ContactEventKind::End
                },
            });
        }
        self.contact_events.append(&mut hits);
        self.prev_touch = touch_now;
    }
}

#[cfg(all(test, feature = "gpu"))]
mod contact_scene_tests {
    use super::{ANGULAR_OFFSET, AvbdEngine, AvbdJoint, AvbdJointKind, DT_STEP};
    use crate::body::RigidBody;
    use crate::engine::PhysicsEngine;
    use crate::joint::JointKind;
    use glam::{Quat, Vec3};

    const GRAVITY_Y: f32 = -9.81;
    const GROUND_Y: f32 = -0.5;
    const GROUND_EXTENT: f32 = 4.0;
    const GROUND_HALF: f32 = 0.5;
    const BOX_HALF: f32 = 0.4;
    const STACK_PITCH: f32 = 0.81;
    const DUAL_TEST_ABS_TOL: f32 = 1e-3;
    const DUAL_TEST_REL_TOL: f32 = 1e-4;
    const DUAL_TEST_ANG_ABS_TOL: f32 = 0.02;
    const COLOUR_FIXTURE_BODIES: usize = 3;
    const COLOUR_FIXTURE_HALF_EXTENT: f32 = 0.2;
    const COLOUR_FIXTURE_LINEAR_SPEED: f32 = 0.05;
    const COLOUR_FIXTURE_ANGULAR_SPEED: f32 = 0.03;
    /// Rolling coefficient of the friction-mode fixture.
    const FRICTION_MODE_ROLL: f32 = 0.5;
    /// Torsion coefficient of the friction-mode fixture.
    const FRICTION_MODE_SPIN: f32 = 0.7;
    /// Second (transverse) friction coefficient: makes the cone elliptical.
    const FRICTION_MODE_TRANSVERSE: f32 = 0.9;
    /// Steps to settle the friction-mode fixture before perturbing it.
    const FRICTION_MODE_SETTLE_STEPS: usize = 5;
    /// Live tangential offset applied after settling.
    const FRICTION_MODE_OFFSET: f32 = 0.01;
    /// Tilt about X applied after settling (relative spin input).
    const FRICTION_MODE_TILT_X: f32 = 0.1;
    /// Tilt about Z applied after settling (relative spin input).
    const FRICTION_MODE_TILT_Z: f32 = 0.05;

    fn stack(extra: usize, gap: f32) -> AvbdEngine {
        let mut engine = AvbdEngine::new(glam::Vec3::new(0.0, GRAVITY_Y, 0.0));
        engine.add_body(crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, GROUND_Y, 0.0),
            glam::Vec3::new(GROUND_EXTENT, GROUND_HALF, GROUND_EXTENT),
            0.0,
        ));
        for i in 0..=extra {
            engine.add_body(crate::body::RigidBody::new_box(
                glam::Vec3::new(0.0, BOX_HALF + gap + i as f32 * STACK_PITCH, 0.0),
                glam::Vec3::splat(BOX_HALF),
                1.0,
            ));
        }
        engine
    }

    fn device() -> Option<(std::sync::Arc<wgpu::Device>, std::sync::Arc<wgpu::Queue>)> {
        let mut limits = wgpu::Limits::downlevel_defaults();
        limits.max_storage_buffers_per_shader_stage = crate::gpu::MULTI_REQUIRED_STORAGE_BUFFERS;
        let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
        Some((
            std::sync::Arc::new(context.device),
            std::sync::Arc::new(context.queue),
        ))
    }

    // qual:test_helper — builds the real-device three-colour parity and rollback fixture.
    fn three_colour_fixed_engine(end_duplicates: usize) -> AvbdEngine {
        let mut engine = AvbdEngine::new(glam::Vec3::ZERO);
        for index in 0..COLOUR_FIXTURE_BODIES {
            let mut body = crate::body::RigidBody::new_box(
                glam::Vec3::new(index as f32 * 2.0, 0.0, 0.0),
                glam::Vec3::splat(COLOUR_FIXTURE_HALF_EXTENT),
                1.0,
            );
            body.velocity =
                glam::Vec3::new(COLOUR_FIXTURE_LINEAR_SPEED * (index + 1) as f32, 0.0, 0.0);
            body.angular_velocity =
                glam::Vec3::new(0.0, COLOUR_FIXTURE_ANGULAR_SPEED * (index + 1) as f32, 0.0);
            engine.add_body(body);
        }
        for (a, b, count) in [(0usize, 1usize, 1usize), (0, 2, 1), (1, 2, end_duplicates)] {
            for _ in 0..count {
                let added = engine.add_joint(
                    crate::body::BodyHandle::from_raw(a as u32),
                    crate::body::BodyHandle::from_raw(b as u32),
                    crate::joint::JointKind::Fixed {
                        local_anchor_a: glam::Vec3::ZERO,
                        local_anchor_b: glam::Vec3::ZERO,
                    },
                );
                assert!(added.is_ok(), "fixed joint");
            }
        }
        // Force one live linear row per joint without changing the topology.
        for joint in &mut engine.joints {
            joint.lam_l = [-1.0, -1.0, -1.0];
        }
        assert_eq!(engine.gpu_avbd_coloring().colors(), &[0, 1, 2]);
        engine
    }

    // qual:test_helper — one CPU sweep in the device's colour order.
    // qual:allow(iosp) reason: "test helper mirrors the device colour order: one nested loop, no independent operations to split"
    fn cpu_colour_solve(engine: &mut AvbdEngine) {
        let coloring = engine.gpu_avbd_coloring();
        let active = engine.gpu_active_bodies();
        for color in 0..coloring.color_count() {
            for h in coloring.bodies_in_color(color) {
                if active[h] {
                    engine.solve_body(h);
                }
            }
        }
    }

    // qual:test_helper — compares complete authoritative body and dual state after forced fallback.
    fn assert_cpu_fallback_eq(cpu: &AvbdEngine, gpu: &AvbdEngine) {
        for (actual, expected) in gpu.bodies.iter().zip(&cpu.bodies) {
            assert_eq!(actual.position.to_array(), expected.position.to_array());
            assert_eq!(
                actual.orientation.to_array(),
                expected.orientation.to_array()
            );
            assert_eq!(actual.velocity.to_array(), expected.velocity.to_array());
            assert_eq!(
                actual.angular_velocity.to_array(),
                expected.angular_velocity.to_array()
            );
        }
        for (actual, expected) in gpu.joints.iter().zip(&cpu.joints) {
            assert_eq!(actual.lam_l, expected.lam_l);
            assert_eq!(actual.pen_l, expected.pen_l);
            assert_eq!(actual.lam_a, expected.lam_a);
            assert_eq!(actual.pen_a, expected.pen_a);
        }
    }

    #[test]
    fn coloring_cache_rebuilds_on_topology_change_with_equal_counts() {
        let mut engine = AvbdEngine::new(glam::Vec3::ZERO);
        for _ in 0..3 {
            engine.add_body(crate::body::RigidBody::new_box(
                glam::Vec3::ZERO,
                glam::Vec3::splat(0.2),
                1.0,
            ));
        }
        let joint = |_, _| crate::joint::JointKind::Ball {
            local_anchor_a: glam::Vec3::ZERO,
            local_anchor_b: glam::Vec3::ZERO,
        };
        engine
            .add_joint(
                crate::body::BodyHandle::from_raw(0),
                crate::body::BodyHandle::from_raw(1),
                joint(0, 1),
            )
            .unwrap();
        engine
            .add_joint(
                crate::body::BodyHandle::from_raw(1),
                crate::body::BodyHandle::from_raw(2),
                joint(1, 2),
            )
            .unwrap();
        assert_eq!(engine.gpu_coloring_cached().colors(), &[0, 1, 0]);

        engine.joints.clear();
        engine
            .add_joint(
                crate::body::BodyHandle::from_raw(0),
                crate::body::BodyHandle::from_raw(1),
                joint(0, 1),
            )
            .unwrap();
        engine
            .add_joint(
                crate::body::BodyHandle::from_raw(0),
                crate::body::BodyHandle::from_raw(2),
                joint(0, 2),
            )
            .unwrap();
        assert_eq!(engine.joints.len(), 2);
        assert_eq!(engine.gpu_coloring_cached().colors(), &[0, 1, 1]);
    }

    /// Reusing the step's base systems across colours must be bit-identical to
    /// the public per-colour staging entry, which rebuilds both inputs.
    #[test]
    fn shared_colour_base_is_bit_identical_to_a_per_colour_rebuild() {
        let mut engine = stack(2, 0.0);
        // One CPU step fills the inertial scratch the staging reads.
        engine.step(DT_STEP);
        let coloring = engine.gpu_avbd_coloring();
        let base = engine.gpu_avbd_inertial_systems(DT_STEP);
        let joint_rows = engine.gpu_avbd_joint_rows_by_body();
        for color in 0..coloring.color_count() {
            let in_color: Vec<bool> = (0..engine.body_count())
                .map(|h| coloring.colors()[h] == color)
                .collect();
            if !in_color.iter().any(|&inside| inside) {
                continue;
            }
            let (shared, shared_rows) =
                AvbdEngine::gpu_avbd_colored_systems_from(&base, &joint_rows, &in_color);
            #[allow(deprecated)] // the per-colour entry is the reference being replaced
            let (fresh, fresh_rows) = engine.gpu_avbd_colored_systems(DT_STEP, &in_color);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(shared.as_slice()),
                bytemuck::cast_slice::<_, u8>(fresh.as_slice()),
                "colour {color} systems"
            );
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(shared_rows.as_slice()),
                bytemuck::cast_slice::<_, u8>(fresh_rows.as_slice()),
                "colour {color} rows"
            );
        }
    }

    #[test]
    #[allow(deprecated)] // the fixture measures the compatibility staging's capacity contract
    fn colour_capacity_preflight_restores_the_cpu_step_without_dispatch() {
        let Some((device, queue)) = device() else {
            return;
        };
        let engine = three_colour_fixed_engine(20);
        // Colour 0 fits max_rows=64 and colour 1 exceeds it. Unified staging
        // must reject the whole iteration before any colour reaches the device.
        let row_counts: Vec<_> = (0..COLOUR_FIXTURE_BODIES)
            .map(|color| {
                let mask: Vec<_> = (0..COLOUR_FIXTURE_BODIES)
                    .map(|body| body == color)
                    .collect();
                engine
                    .gpu_avbd_colored_systems(super::DT_STEP, &mask)
                    .1
                    .len()
            })
            .collect();
        assert!(row_counts[0] <= 64, "fixture rows: {row_counts:?}");
        assert!(row_counts[1] > 64, "fixture rows: {row_counts:?}");

        let mut cpu = engine.clone();
        let mut gpu = engine;
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 64, 4096)
                .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver.clone()));
        cpu.step(super::DT_STEP);
        gpu.step(super::DT_STEP);

        assert_eq!(gpu.gpu_fallback_steps(), 1);
        assert_eq!(
            gpu.gpu_last_fallback_reason(),
            Some(super::GpuFallbackReason::Capacity)
        );
        assert!(
            gpu.gpu_last_fallback_error()
                .is_some_and(|error| error.contains("colour 1")),
            "fallback must identify the preflight colour, got {:?}",
            gpu.gpu_last_fallback_error()
        );
        assert_eq!(solver.pose_readback_copies(), 0);
        assert_cpu_fallback_eq(&cpu, &gpu);
    }

    /// A gear's shared row couples up to four bodies: the colouring must
    /// separate all of them (each colour then solves at most one body of the
    /// row, matching the CPU's sequential stamp) and the whole step must run
    /// on the device instead of falling back.
    #[test]
    fn gear_row_separates_its_four_body_clique_and_runs_on_device() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut engine = AvbdEngine::new(glam::Vec3::new(0.0, -9.81, 0.0));
        let mut handles = Vec::new();
        for index in 0..4 {
            handles.push(engine.add_body(crate::body::RigidBody::new_box(
                glam::Vec3::new(index as f32 * 0.8, 1.5, 0.0),
                glam::Vec3::splat(0.2),
                1.0,
            )));
        }
        let hinge = |engine: &mut AvbdEngine, x, y| {
            engine
                .add_joint(
                    x,
                    y,
                    crate::joint::JointKind::Revolute {
                        local_anchor_a: glam::Vec3::ZERO,
                        local_anchor_b: glam::Vec3::ZERO,
                        local_axis_a: glam::Vec3::Y,
                        local_axis_b: glam::Vec3::Y,
                        limit: None,
                        motor: None,
                    },
                )
                .expect("hinge joint")
        };
        let first = hinge(&mut engine, handles[0], handles[1]);
        let second = hinge(&mut engine, handles[2], handles[3]);
        engine
            .add_joint(
                handles[0],
                handles[2],
                crate::joint::JointKind::Gear {
                    joint_a: first,
                    joint_b: second,
                    ratio: 2.0,
                },
            )
            .expect("gear joint");
        assert!(engine.gpu_scene_supported(), "gear is a device kind now");
        let colors = engine.gpu_avbd_coloring().colors().to_vec();
        for a in 0..4 {
            for b in (a + 1)..4 {
                assert_ne!(colors[a], colors[b], "gear clique {a}-{b} shares a colour");
            }
        }
        let (scene, _, ranges) = engine.gpu_contact_scene().expect("gear scene stages");
        assert_eq!(scene.joint_incidence, 8, "2 + 2 + 4 coordinated bodies");
        assert_eq!(ranges.len(), 4);

        let mut cpu = engine.clone();
        let mut gpu = engine;
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 4096)
                .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver));
        for _ in 0..30 {
            cpu.step(super::DT_STEP);
            gpu.step(super::DT_STEP);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "gear must stay on device: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        for h in 0..4 {
            let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
            assert!(error < 0.05, "body {h} drifted {error}");
        }
    }

    /// Gear phase across steps: a motor spins one hinge past a full turn while
    /// a gear ties it to a second hinge. The step-start phase memory keeps the
    /// ratio residual continuous (a raw-coordinate kernel would snap by `2*PI`
    /// at the crossing) and the device step tracks the CPU one with no
    /// fallback.
    #[test]
    fn gear_phase_stays_continuous_across_steps_on_device() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = AvbdEngine::new(glam::Vec3::new(0.0, -9.81, 0.0));
        let ground = cpu.add_body(crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, -0.5, 0.0),
            glam::Vec3::new(4.0, 0.5, 4.0),
            0.0,
        ));
        let arm_a = cpu.add_body(crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, 1.0, 0.0),
            glam::Vec3::new(0.6, 0.1, 0.1),
            1.0,
        ));
        let arm_b = cpu.add_body(crate::body::RigidBody::new_box(
            glam::Vec3::new(2.0, 1.0, 0.0),
            glam::Vec3::new(0.6, 0.1, 0.1),
            1.0,
        ));
        let hinge = |engine: &mut AvbdEngine, body| {
            engine
                .add_joint(
                    ground,
                    body,
                    JointKind::Revolute {
                        local_anchor_a: glam::Vec3::ZERO,
                        local_anchor_b: glam::Vec3::ZERO,
                        local_axis_a: glam::Vec3::Y,
                        local_axis_b: glam::Vec3::Y,
                        limit: None,
                        motor: Some(crate::joint::RevoluteMotor {
                            target_speed: 12.0,
                            max_torque: 40.0,
                        }),
                    },
                )
                .expect("hinge joint")
        };
        let first = hinge(&mut cpu, arm_a);
        let second = hinge(&mut cpu, arm_b);
        let gear = cpu
            .add_joint(
                arm_a,
                arm_b,
                JointKind::Gear {
                    joint_a: first,
                    joint_b: second,
                    ratio: 1.5,
                },
            )
            .expect("gear joint");
        let mut gpu = cpu.clone();
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 4096)
                .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver));
        for _ in 0..60 {
            cpu.step(super::DT_STEP);
            gpu.step(super::DT_STEP);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "gear must stay on device: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        let (_, cont) = cpu.joints[gear.index()]
            .gear_mem
            .expect("phase memory refreshes every step");
        assert!(
            cont[0].abs() > std::f32::consts::TAU,
            "fixture must cross a full turn, got {cont:?}"
        );
        for h in 0..cpu.body_count() {
            let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
            assert!(error < 0.05, "body {h} drifted {error}");
        }
    }

    /// Gear primal+dual against the real CPU colour-ordered sweep, one fused
    /// iteration at a time: the shared row's four-body gradient and the gear
    /// dual must match the sequential CPU reference.
    #[test]
    fn device_iterations_track_colored_cpu_for_gear() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = AvbdEngine::new(glam::Vec3::new(0.0, -9.81, 0.0));
        let mut arms = Vec::new();
        for x in [0.0f32, 1.0] {
            arms.push(cpu.add_body(crate::body::RigidBody::new_box(
                glam::Vec3::new(x, 1.5, 0.0),
                glam::Vec3::new(0.6, 0.1, 0.1),
                1.0,
            )));
        }
        let anchor = cpu.add_body(crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, 2.0, 0.0),
            glam::Vec3::splat(0.2),
            0.0,
        ));
        let hinge = |engine: &mut AvbdEngine, body| {
            engine
                .add_joint(
                    anchor,
                    body,
                    JointKind::Revolute {
                        local_anchor_a: glam::Vec3::ZERO,
                        local_anchor_b: glam::Vec3::ZERO,
                        local_axis_a: glam::Vec3::Y,
                        local_axis_b: glam::Vec3::Y,
                        limit: None,
                        motor: None,
                    },
                )
                .expect("hinge joint")
        };
        let first = hinge(&mut cpu, arms[0]);
        let second = hinge(&mut cpu, arms[1]);
        cpu.add_joint(
            arms[0],
            arms[1],
            JointKind::Gear {
                joint_a: first,
                joint_b: second,
                ratio: 2.0,
            },
        )
        .expect("gear joint");
        // Settle so the gear rows carry a real load.
        for _ in 0..5 {
            cpu.step(DT_STEP);
        }
        let mut gpu = cpu.clone();
        gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device, queue, 64, 4096, 32_768,
            )
            .expect("multi solver"),
        )));
        for iteration in 0..5 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            let staged = gpu.gpu_colored_sweep(1).expect("device sweep");
            let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
                panic!("iteration {iteration}: gear must run on the device");
            };
            gpu.gpu_apply_dual_scene(&scene)
                .expect("validated joint dual apply");
            for h in 0..cpu.body_count() {
                let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
                assert!(
                    error <= 1e-3,
                    "iteration {iteration} body {h}: position error {error}"
                );
            }
            for (actual, expected) in gpu.joints.iter().zip(&cpu.joints) {
                assert!(
                    (actual.lam_l[0] - expected.lam_l[0]).abs() <= 1e-2,
                    "iteration {iteration}: gear dual {} vs {}",
                    actual.lam_l[0],
                    expected.lam_l[0]
                );
            }
        }
    }

    #[test]
    #[allow(deprecated)] // reuse the three-colour compatibility fixture for readback instrumentation
    fn fused_colour_loop_copies_poses_once_per_iteration() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut engine = three_colour_fixed_engine(1);
        engine.ensure_scratch();
        let mut cpu = engine.clone();
        cpu_colour_solve(&mut cpu);
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 1024)
                .expect("multi solver"),
        );
        engine.set_gpu_multi_solver(Some(solver.clone()));
        let before = solver.pose_readback_copies();
        assert!(engine.gpu_colored_sweep(1).is_some());
        assert_eq!(solver.pose_readback_copies(), before + 1);
        assert_eq!(engine.gpu_fallback_steps(), 0);
        for h in 0..cpu.body_count() {
            let position_error = cpu.bodies[h].position.distance(engine.bodies[h].position);
            assert!(
                position_error <= 1e-4,
                "body {h}: fused device joint position error {position_error}"
            );
            for axis in 0..4 {
                let orientation_error = (cpu.bodies[h].orientation.to_array()[axis]
                    - engine.bodies[h].orientation.to_array()[axis])
                    .abs();
                assert!(
                    orientation_error <= 1e-4,
                    "body {h} quaternion lane {axis}: fused device joint error {orientation_error}"
                );
            }
        }
    }

    /// A deformable body with mass-proportional damping is declined by the
    /// device path as an unsupported scene (#350 seam): damping has no device
    /// scene record yet. One counted fallback per step, and the body still
    /// steps on the CPU. Every element kind is ported since M3.
    #[test]
    fn damped_element_scene_declines_device_with_unsupported_reason() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        engine.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
        let mut solid_body =
            super::DeformableBody::tet_cube(super::TetDesc::new(Vec3::ZERO, 1.0, 1));
        solid_body.damping = 1.0;
        let solid = engine.add_deformable(solid_body);
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 64, 4096)
                .expect("multi solver"),
        );
        engine.set_gpu_multi_solver(Some(solver));
        engine.step(super::DT_STEP);
        assert_eq!(engine.gpu_fallback_steps(), 1);
        assert_eq!(
            engine.gpu_last_fallback_reason(),
            Some(super::GpuFallbackReason::UnsupportedScene)
        );
        assert!(
            engine.deformable(solid).is_some(),
            "the tet solid still steps on the CPU"
        );
    }

    #[test]
    fn post_submit_failure_restores_poses_velocities_and_dual_state() {
        let Some((device, queue)) = device() else {
            return;
        };
        let engine = three_colour_fixed_engine(20);
        let mut cpu = engine.clone();
        let mut gpu = engine;
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 4096)
                .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver.clone()));
        solver.fail_after_submit_once();

        cpu.step(super::DT_STEP);
        gpu.step(super::DT_STEP);

        assert_eq!(solver.pose_readback_copies(), 1);
        assert_eq!(gpu.gpu_fallback_steps(), 1);
        assert_eq!(
            gpu.gpu_last_fallback_reason(),
            Some(super::GpuFallbackReason::Dispatch)
        );
        assert_cpu_fallback_eq(&cpu, &gpu);

        // The failed submission already mutated the device dual state (lambda
        // and penalties), but the host scene is authoritative: the next sweep
        // re-uploads it in full. A second step must therefore run on device and
        // match the CPU again instead of reading the mutated device state.
        let copies = solver.pose_readback_copies();
        cpu.step(super::DT_STEP);
        gpu.step(super::DT_STEP);
        assert_eq!(gpu.gpu_fallback_steps(), 1, "no new fallback");
        assert!(
            solver.pose_readback_copies() > copies,
            "the second step must dispatch on device again"
        );
        // The second step really ran on device, so its float contraction is
        // only tolerance-equal to the CPU trajectory (the fallback step above
        // was exact because the CPU did the work).
        for (h, (actual, expected)) in gpu.bodies.iter().zip(&cpu.bodies).enumerate() {
            let error = actual.position.distance(expected.position);
            assert!(
                error <= 1e-3,
                "body {h} position error {error} after re-upload"
            );
            for axis in 0..4 {
                let error = (actual.orientation.to_array()[axis]
                    - expected.orientation.to_array()[axis])
                    .abs();
                assert!(
                    error <= 1e-3,
                    "body {h} quaternion lane {axis} error {error} after re-upload"
                );
            }
        }
    }

    #[test]
    fn fallback_reason_maps_invariants_and_device_limits() {
        assert_eq!(
            super::gpu_dispatch_fallback_reason(&crate::gpu::GpuDispatchError::StateKindMismatch),
            super::GpuFallbackReason::Invariant
        );
        assert_eq!(
            super::gpu_dispatch_fallback_reason(
                &crate::gpu::GpuDispatchError::SceneSnapshotMismatch
            ),
            super::GpuFallbackReason::Invariant
        );
        assert_eq!(
            super::gpu_dispatch_fallback_reason(
                &crate::gpu::GpuDispatchError::StorageBufferLimit {
                    required: crate::gpu::MULTI_REQUIRED_STORAGE_BUFFERS,
                    actual: crate::gpu::MULTI_REQUIRED_STORAGE_BUFFERS - 1,
                }
            ),
            super::GpuFallbackReason::DeviceLimit
        );
        assert_eq!(
            super::gpu_dispatch_fallback_reason(&crate::gpu::GpuDispatchError::SlotAlignment {
                slot: "systems",
                stride: 10240,
                alignment: 4096,
            }),
            super::GpuFallbackReason::DeviceLimit
        );
        assert_eq!(
            super::gpu_dispatch_fallback_reason(&crate::gpu::GpuDispatchError::CallbackLost),
            super::GpuFallbackReason::Dispatch
        );
    }

    /// CSR staging gives every body a contiguous range of the pairs naming it,
    /// and each pair appears once per endpoint (so each side stamps its own).
    #[test]
    fn contact_scene_csr_ranges_cover_each_body() {
        let mut engine = stack(2, 0.0);
        for _ in 0..30 {
            engine.step(1.0 / 60.0);
        }

        let (scene, ranges, joint_ranges) =
            engine.gpu_contact_scene().expect("valid contact scene");
        assert!(!scene.words.is_empty(), "a settled stack has contacts");
        assert!(
            scene.pairs >= 3,
            "three boxes rest on three contacts, got {}",
            scene.pairs
        );
        assert!(
            scene.points >= 3,
            "each contact carries points, got {}",
            scene.points
        );
        assert_eq!(ranges.len(), engine.body_count());
        assert_eq!(joint_ranges.len(), engine.body_count());

        // Every referenced slot must land inside the packed list. The packed
        // pair list contains incidence records, not unique contacts: an ordinary
        // contact is intentionally present once in each endpoint's CSR range.
        assert_eq!(scene.pairs, 2 * engine.pairs.len());
        let mut seen = vec![0usize; scene.pairs];
        for (body, &(start, count)) in ranges.iter().enumerate() {
            for slot in start..start + count {
                let pair_index = slot as usize;
                assert!(
                    pair_index < scene.pairs,
                    "body {body} references pair {pair_index} outside 0..{}",
                    scene.pairs
                );
                seen[pair_index] += 1;
            }
        }
        for (index, count) in seen.iter().enumerate() {
            assert_eq!(
                *count, 1,
                "packed incidence {index} must be covered exactly once; ranges={ranges:?} seen={seen:?}"
            );
        }
    }

    /// A low-level dual-only caller may stage `pack_with_joints` output before
    /// `attach_joint_incidence`: the readback then ends after the joint records
    /// and must still validate. A partial incidence tail is neither shape.
    #[test]
    fn dual_apply_accepts_a_joint_scene_without_attached_incidence() {
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        let a = engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
        let b = engine.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
        engine
            .add_joint(
                a,
                b,
                JointKind::Ball {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                },
            )
            .expect("joint fixture");
        engine.ensure_scratch();
        let (mut scene, _, _) = engine.gpu_contact_scene().expect("joint scene");
        assert!(scene.joints > 0);
        assert_eq!(scene.joint_incidence, 2 * scene.joints);
        // Drop the optional CSR list, as `pack_with_joints` alone would. The
        // element region is the tail after it, so its offset moves back too:
        // a truncated scene must describe its tail consistently.
        scene.words.truncate(scene.joint_incidence_off);
        scene.joint_incidence = 0;
        scene.sides_off = scene.words.len();
        scene.sides = 0;
        scene.elements_off = scene.words.len();
        scene.element_incidence_off = scene.words.len();
        engine
            .gpu_apply_dual_scene(&scene)
            .expect("joint records without incidence are a valid low-level scene");
        // A one-word tail is neither "no incidence" nor "two per joint".
        scene.joint_incidence = 1;
        assert!(engine.gpu_apply_dual_scene(&scene).is_err());
    }

    /// A gear stages as a record referencing both coordinated joints, and the
    /// incidence list covers every body its shared row acts on (once each,
    /// even when the two sides share a body).
    /// A packed element kind the kernel does not stamp is a typed refusal at
    /// upload, never a silently dropped row.
    #[test]
    fn device_upload_rejects_unported_element_kind() {
        let Some((device, queue)) = device() else {
            return;
        };
        let solver =
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 4, 4, 1024)
                .expect("multi solver");
        let mut scene = crate::gpu::GpuContactScene::pack(&[], &[]).expect("empty scene");
        let mut element = crate::gpu::GpuElement {
            kind: ornis_gpu_avbd::ELEMENT_KIND_EDGE + 1,
            vertices: [0, 1, 0, 0],
            vertex_count: 2,
            payload: [0.0; ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD_WORDS as usize],
            lam: [0.0; ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize],
            pen: [0.0; ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize],
        };
        element.payload[ornis_gpu_avbd::ELEMENT_EDGE_REST as usize] = 0.1;
        element.pen[0] = 10.0;
        scene.attach_elements(2, &[element]).expect("packed");
        let error = solver
            .upload_scene(&scene)
            .expect_err("unported element kind must be rejected");
        assert!(
            matches!(
                error,
                crate::gpu::GpuDispatchError::SceneLayout(
                    crate::gpu::GpuContactSceneError::UnsupportedElementKind { .. }
                )
            ),
            "unexpected error: {error:?}"
        );
    }

    #[test]
    fn contact_scene_stages_gear_with_multi_body_incidence() {
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        let a = engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
        let b = engine.add_body(RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.25, 1.0));
        let c = engine.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
        let hinge = |engine: &mut AvbdEngine, x, y| {
            engine
                .add_joint(
                    x,
                    y,
                    JointKind::Revolute {
                        local_anchor_a: Vec3::ZERO,
                        local_anchor_b: Vec3::ZERO,
                        local_axis_a: Vec3::Y,
                        local_axis_b: Vec3::Y,
                        limit: None,
                        motor: None,
                    },
                )
                .expect("hinge joint")
        };
        let first = hinge(&mut engine, a, b);
        let second = hinge(&mut engine, b, c);
        engine
            .add_joint(
                a,
                c,
                JointKind::Gear {
                    joint_a: first,
                    joint_b: second,
                    ratio: 2.0,
                },
            )
            .expect("gear joint");
        let (scene, _, ranges) = engine.gpu_contact_scene().expect("gear scene stages");
        assert_eq!(scene.joints, 3);
        // Both hinges contribute both endpoints, the gear the union of the
        // sides' bodies: {a, b} + {b, c} + {a, b, c} = 2 + 2 + 3.
        assert_eq!(scene.joint_incidence, 7);
        assert_eq!(engine.joint_incidence_entries(), 7);
        let gear = 2u32;
        for (body, expected) in [(0usize, 2u32), (1, 3), (2, 2)] {
            let (start, count) = ranges[body];
            assert_eq!(count, expected, "body {body} incident joint count");
            let entries = &scene.words[scene.joint_incidence_off + start as usize
                ..scene.joint_incidence_off + (start + count) as usize];
            assert!(
                entries.contains(&(gear as f32)),
                "body {body} must own the gear row: {entries:?}"
            );
        }
        let gear_base =
            scene.joints_off + gear as usize * ornis_gpu_avbd::SCENE_JOINT_WORDS as usize;
        assert_eq!(
            scene.words[gear_base + ornis_gpu_avbd::SCENE_JOINT_KIND as usize],
            ornis_gpu_avbd::JOINT_KIND_GEAR as f32
        );
        assert_eq!(
            scene.words[gear_base + ornis_gpu_avbd::SCENE_JOINT_GB as usize],
            0.0
        );
        assert_eq!(
            scene.words[gear_base + ornis_gpu_avbd::SCENE_JOINT_GB as usize + 1],
            1.0
        );
        assert_eq!(
            scene.words[gear_base + ornis_gpu_avbd::SCENE_JOINT_RATIO as usize],
            2.0
        );
    }

    #[test]
    fn device_dual_scene_rejects_changed_anchors_before_mutating_host() {
        let mut engine = stack(3, 0.0);
        for _ in 0..5 {
            engine.step(1.0 / 60.0);
        }
        let (mut scene, _, _) = engine.gpu_contact_scene().expect("valid contact scene");
        assert!(scene.points > 1, "the regression needs two host points");
        let before: Vec<_> = engine
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter().map(|point| point.lam))
            .collect();
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        scene.words[scene.points_off + ornis_gpu_avbd::SCENE_POINT_LAM as usize] += 42.0;
        let second = scene.points_off + point_words;
        scene.words[second + ornis_gpu_avbd::SCENE_POINT_RA as usize] += 1.0;

        let error = engine
            .gpu_apply_dual_scene(&scene)
            .expect_err("changed immutable anchors must reject the download");
        assert!(error.contains("anchor"), "unexpected error: {error}");
        let after: Vec<_> = engine
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter().map(|point| point.lam))
            .collect();
        assert_eq!(after, before, "validation must precede every host write");
    }

    fn joint_dual_tolerance(label: &str, actual: f32, expected: f32) -> f32 {
        let abs_tol = if label.ends_with("_a") {
            DUAL_TEST_ANG_ABS_TOL
        } else {
            DUAL_TEST_ABS_TOL
        };
        abs_tol + DUAL_TEST_REL_TOL * actual.abs().max(expected.abs())
    }

    fn assert_joint_dual_eq(
        scene: &crate::gpu::GpuContactScene,
        joint_index: usize,
        joint: &AvbdJoint,
        kind: AvbdJointKind,
        expected_incidence: usize,
    ) {
        assert_eq!(
            (scene.joint_incidence_off, scene.joint_incidence),
            (
                scene.joints_off + scene.joints * ornis_gpu_avbd::SCENE_JOINT_WORDS as usize,
                expected_incidence,
            ),
            "dual readback keeps the attached CSR incidence list after the joint records"
        );
        let base = scene.joints_off + joint_index * ornis_gpu_avbd::SCENE_JOINT_WORDS as usize;
        for (label, offset, expected) in [
            ("lam_l", ornis_gpu_avbd::SCENE_JOINT_LAM_L, joint.lam_l),
            ("pen_l", ornis_gpu_avbd::SCENE_JOINT_PEN_L, joint.pen_l),
            ("lam_a", ornis_gpu_avbd::SCENE_JOINT_LAM_A, joint.lam_a),
            ("pen_a", ornis_gpu_avbd::SCENE_JOINT_PEN_A, joint.pen_a),
        ] {
            for (axis, expected) in expected.iter().enumerate().take(ANGULAR_OFFSET) {
                let actual = scene.words[base + offset as usize + axis];
                let tolerance = joint_dual_tolerance(label, actual, *expected);
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "{kind:?} {label}[{axis}]: device {actual} vs CPU {expected}"
                );
            }
        }
    }

    // qual:allow(complexity, max_cognitive=33) reason: "one oracle covers both endpoint sides, free-body incidence, warm starts, fused primal/dual and metadata rejection"
    // qual:allow(complexity, max_function_lines=157) reason: "one oracle covers both endpoint sides, free-body incidence, warm starts, fused primal/dual and metadata rejection"
    #[test]
    fn device_joint_dual_matches_cpu_for_ball_and_fixed() {
        let Some((device, queue)) = device() else {
            return;
        };
        for kind in [AvbdJointKind::Ball, AvbdJointKind::Fixed] {
            for dynamic_side in 0..2 {
                let mut cpu = AvbdEngine::new(Vec3::ZERO);
                let a_mass = if dynamic_side == 0 { 1.0 } else { 0.0 };
                let b_mass = if dynamic_side == 1 { 1.0 } else { 0.0 };
                let a = cpu.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, a_mass));
                let b = cpu.add_body(RigidBody::new_sphere(
                    Vec3::new(2.0, 0.0, 0.0),
                    0.25,
                    b_mass,
                ));
                cpu.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.25, 1.0));
                cpu.add_joint(
                    a,
                    b,
                    JointKind::Ball {
                        local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                        local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                    },
                )
                .expect("joint fixture");
                cpu.joints[0].kind = kind;
                cpu.ensure_scratch();
                cpu.joints[0].lam_l = [-1.0, 0.2, 0.3];
                cpu.joints[0].pen_l = [100.0, 200.0, 300.0];
                cpu.joints[0].lam_a = [-0.4, 0.5, -0.6];
                cpu.joints[0].pen_a = [400.0, 500.0, 600.0];
                cpu.bodies[0].position = Vec3::new(0.03, -0.02, 0.01);
                cpu.bodies[1].position = Vec3::new(2.07, 0.04, -0.03);
                cpu.bodies[0].orientation = Quat::from_rotation_y(0.3);
                cpu.bodies[1].orientation = Quat::from_rotation_z(-0.4);
                let (systems, rows, scene) = cpu
                    .gpu_avbd_multi_scene_systems(DT_STEP)
                    .expect("joint scene");
                assert_eq!(scene.joints, 1);
                assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
                let poses: Vec<_> = cpu
                    .bodies
                    .iter()
                    .map(|body| {
                        crate::gpu::GpuAvbdPose::new(
                            body.position.to_array(),
                            body.orientation.to_array(),
                        )
                    })
                    .collect();
                let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                    device.clone(),
                    queue.clone(),
                    8,
                    128,
                    1024,
                )
                .expect("multi solver");
                solver.upload(&systems, &rows).expect("systems upload");
                solver.upload_poses(&poses);
                let scene_id = solver.upload_scene(&scene).expect("scene upload");
                for _ in 0..2 {
                    cpu.dual_update();
                    solver
                        .dual_update_scene(scene_id)
                        .expect("device joint dual");
                }
                let updated = solver.download_scene(scene_id).expect("scene download");
                assert_joint_dual_eq(
                    &updated,
                    0,
                    &cpu.joints[0],
                    kind,
                    cpu.joint_incidence_entries(),
                );

                cpu.joints[0].lam_l = [0.0; ANGULAR_OFFSET];
                cpu.joints[0].pen_l = [1.0; ANGULAR_OFFSET];
                cpu.joints[0].lam_a = [0.0; ANGULAR_OFFSET];
                cpu.joints[0].pen_a = [1.0; ANGULAR_OFFSET];
                let mut applied = cpu.clone();
                let (systems, host_rows, scene) = cpu
                    .gpu_avbd_multi_scene_systems(DT_STEP)
                    .expect("restaged joint scene");
                // Dropping the compatibility rows makes this a true device-joint
                // oracle: the kernel must assemble every primal row from the scene.
                let device_rows: [crate::gpu::GpuAvbdRow; 0] = [];
                assert!(!host_rows.is_empty(), "fixture needs a CPU row oracle");
                let poses: Vec<_> = cpu
                    .bodies
                    .iter()
                    .map(|body| {
                        crate::gpu::GpuAvbdPose::new(
                            body.position.to_array(),
                            body.orientation.to_array(),
                        )
                    })
                    .collect();
                let active = applied.gpu_active_bodies();
                for h in (0..cpu.body_count()).rev() {
                    if cpu.solvable(h) {
                        cpu.solve_body(h);
                    }
                }
                solver
                    .upload(&systems, &device_rows)
                    .expect("systems restage");
                solver.upload_poses(&poses);
                let scene_id = solver.upload_scene(&scene).expect("scene restage");
                let updated = solver
                    .sweep_body_deltas_dual_staged_scene(
                        &mut applied.bodies,
                        crate::gpu::GpuAvbdStagedInput::new(&systems, &device_rows, &poses),
                        scene_id,
                        &active,
                        DT_STEP,
                    )
                    .expect("fused primal and dual");
                let mut expected = applied.clone();
                expected.dual_update();
                assert_joint_dual_eq(
                    &updated,
                    0,
                    &expected.joints[0],
                    kind,
                    expected.joint_incidence_entries(),
                );
                applied
                    .gpu_apply_dual_scene(&updated)
                    .expect("validated joint apply");
                for (label, actual, expected) in [
                    ("lam_l", applied.joints[0].lam_l, expected.joints[0].lam_l),
                    ("pen_l", applied.joints[0].pen_l, expected.joints[0].pen_l),
                    ("lam_a", applied.joints[0].lam_a, expected.joints[0].lam_a),
                    ("pen_a", applied.joints[0].pen_a, expected.joints[0].pen_a),
                ] {
                    for axis in 0..ANGULAR_OFFSET {
                        let tolerance = joint_dual_tolerance(label, actual[axis], expected[axis]);
                        assert!(
                            (actual[axis] - expected[axis]).abs() <= tolerance,
                            "{kind:?} applied {label}[{axis}]: device {} vs CPU {} (tol {tolerance})",
                            actual[axis],
                            expected[axis]
                        );
                    }
                }
                for h in 0..cpu.body_count() {
                    let error = cpu.bodies[h].position.distance(applied.bodies[h].position);
                    assert!(error <= 1e-4, "{kind:?} body {h} fused pose error {error}");
                    for axis in 0..4 {
                        let error = (cpu.bodies[h].orientation.to_array()[axis]
                            - applied.bodies[h].orientation.to_array()[axis])
                            .abs();
                        assert!(
                            error <= 1e-4,
                            "{kind:?} body {h} quaternion lane {axis} fused pose error {error}"
                        );
                    }
                }

                let mut corrupted = updated.clone();
                corrupted.words[corrupted.joints_off + ornis_gpu_avbd::SCENE_JOINT_LA as usize] +=
                    1.0;
                let before = applied.joints[0].lam_l;
                assert!(applied.gpu_apply_dual_scene(&corrupted).is_err());
                assert_eq!(applied.joints[0].lam_l, before);
            }
        }
    }

    /// Hinge/slider device dual: two device passes (linear + tangent angular +
    /// one-sided limit accumulator) must match the real CPU `dual_update`
    /// term by term, with the limit active on both kinds.
    #[test]
    fn device_joint_dual_matches_cpu_for_revolute_and_prismatic() {
        let Some((device, queue)) = device() else {
            return;
        };
        use crate::joint::{PrismaticLimit, RevoluteLimit};
        for kind in [AvbdJointKind::Revolute, AvbdJointKind::Prismatic] {
            let mut cpu = AvbdEngine::new(Vec3::ZERO);
            let a = cpu.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
            let b = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
            cpu.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.25, 1.0));
            let spec = match kind {
                AvbdJointKind::Revolute => JointKind::Revolute {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                    local_axis_a: Vec3::Y,
                    local_axis_b: Vec3::Y,
                    limit: Some(RevoluteLimit {
                        min: -0.1,
                        max: 0.1,
                    }),
                    motor: None,
                },
                _ => JointKind::Prismatic {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                    local_axis_a: Vec3::X,
                    local_axis_b: Vec3::X,
                    limit: Some(PrismaticLimit {
                        min: -0.1,
                        max: 0.1,
                    }),
                    motor: None,
                },
            };
            cpu.add_joint(a, b, spec).expect("joint fixture");
            cpu.ensure_scratch();
            cpu.joints[0].lam_l = [-1.0, 0.2, 0.3];
            cpu.joints[0].pen_l = [100.0, 200.0, 300.0];
            cpu.joints[0].lam_a = [-0.4, 0.5, -0.6];
            cpu.joints[0].pen_a = [400.0, 500.0, 600.0];
            cpu.joints[0].acc_lim = 7.0;
            cpu.joints[0].lim_dual = 7.0;
            cpu.bodies[0].position = Vec3::new(0.03, -0.02, 0.01);
            cpu.bodies[1].position = Vec3::new(2.07, 0.04, -0.03);
            cpu.bodies[0].orientation = Quat::from_rotation_y(0.3);
            cpu.bodies[1].orientation = Quat::from_rotation_z(-0.4);
            // Push the joint past its upper bound so the limit row is active.
            if kind == AvbdJointKind::Revolute {
                cpu.bodies[1].orientation = Quat::from_rotation_y(0.5) * cpu.bodies[1].orientation;
            } else {
                cpu.bodies[1].position += Vec3::X * 0.5;
            }
            let (systems, rows, scene) = cpu
                .gpu_avbd_multi_scene_systems(DT_STEP)
                .expect("joint scene");
            assert_eq!(scene.joints, 1);
            assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
            let poses: Vec<_> = cpu
                .bodies
                .iter()
                .map(|body| {
                    crate::gpu::GpuAvbdPose::new(
                        body.position.to_array(),
                        body.orientation.to_array(),
                    )
                })
                .collect();
            let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                8,
                128,
                1024,
            )
            .expect("multi solver");
            solver.upload(&systems, &rows).expect("systems upload");
            solver.upload_poses(&poses);
            let scene_id = solver.upload_scene(&scene).expect("scene upload");
            for _ in 0..2 {
                cpu.dual_update();
                solver
                    .dual_update_scene(scene_id)
                    .expect("device joint dual");
            }
            let updated = solver.download_scene(scene_id).expect("scene download");
            assert_joint_dual_eq(
                &updated,
                0,
                &cpu.joints[0],
                kind,
                cpu.joint_incidence_entries(),
            );
            let expected_limit = match kind {
                AvbdJointKind::Revolute => cpu.joints[0].acc_lim,
                _ => cpu.joints[0].lim_dual,
            };
            assert_ne!(expected_limit, 0.0, "{kind:?} limit must be active");
            let actual_limit =
                updated.words[updated.joints_off + ornis_gpu_avbd::SCENE_JOINT_LIMIT_DUAL as usize];
            let tolerance = joint_dual_tolerance("limit_dual", actual_limit, expected_limit);
            assert!(
                (actual_limit - expected_limit).abs() <= tolerance,
                "{kind:?} limit dual: device {actual_limit} vs CPU {expected_limit}"
            );
        }
    }

    /// SixDof device dual: per-axis locked (linear X, angular Z) and limited
    /// (linear Y upper, angular Y lower) rows plus the dual-owned `sacc`
    /// accumulators must match the real CPU `dual_update` term by term over
    /// two passes.
    ///
    /// The fixture warms every dual lane and moves both limited axes clearly
    /// outside their windows (upper for linear Y, lower for angular Y), so the
    /// regularized violation stays far from the `C_EPS` deadband, where driver
    /// `atan2` rounding could otherwise decide the update. The locked
    /// equality, the one-sided limit state and its penalty ramp are all
    /// exercised.
    #[test]
    fn device_joint_dual_matches_cpu_for_sixdof() {
        use crate::joint::AxisConfig;
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = AvbdEngine::new(Vec3::ZERO);
        let a = cpu.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
        let b = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
        cpu.add_joint(
            a,
            b,
            JointKind::SixDof {
                local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                linear: [
                    AxisConfig::Locked,
                    AxisConfig::Limited {
                        min: -0.1,
                        max: 0.1,
                    },
                    AxisConfig::Free,
                ],
                angular: [
                    AxisConfig::Free,
                    AxisConfig::Limited {
                        min: -0.2,
                        max: 0.2,
                    },
                    AxisConfig::Locked,
                ],
            },
        )
        .expect("six-DOF joint fixture");
        cpu.ensure_scratch();
        cpu.joints[0].lam_l = [-1.0, 0.2, 0.3];
        cpu.joints[0].pen_l = [100.0, 200.0, 300.0];
        cpu.joints[0].lam_a = [-0.4, 0.5, -0.6];
        cpu.joints[0].pen_a = [400.0, 500.0, 600.0];
        cpu.joints[0].sacc = [1.0, -2.0, 3.0, -4.0, 5.0, -6.0];
        cpu.bodies[0].position = Vec3::new(0.03, -0.02, 0.01);
        cpu.bodies[1].position = Vec3::new(2.07, 0.34, -0.03);
        cpu.bodies[0].orientation = Quat::from_rotation_y(0.3);
        // Relative Y twist ≈ -1.2 rad: the angular Y window (-0.2..0.2) is
        // left by a wide margin, so rounding cannot flip the limit decision.
        cpu.bodies[1].orientation = Quat::from_rotation_y(-0.9) * Quat::from_rotation_z(-0.4);
        let (systems, rows, scene) = cpu
            .gpu_avbd_multi_scene_systems(DT_STEP)
            .expect("joint scene");
        assert_eq!(scene.joints, 1);
        assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
        let poses = gpu_poses(&cpu);
        let solver =
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 128, 1024)
                .expect("multi solver");
        solver.upload_poses(&poses);
        solver.upload(&systems, &rows).expect("systems upload");
        let scene_id = solver.upload_scene(&scene).expect("scene upload");
        for pass in 0..2 {
            cpu.dual_update();
            solver
                .dual_update_scene(scene_id)
                .expect("device joint dual");
            let updated = solver.download_scene(scene_id).expect("scene download");
            let kind = AvbdJointKind::SixDof;
            assert_joint_dual_eq(
                &updated,
                0,
                &cpu.joints[0],
                kind,
                cpu.joint_incidence_entries(),
            );
            let base = updated.joints_off;
            for lane in 0..cpu.joints[0].sacc.len() {
                let actual = updated.words[base + ornis_gpu_avbd::SCENE_JOINT_SACC as usize + lane];
                let expected = cpu.joints[0].sacc[lane];
                let tolerance = joint_dual_tolerance("sacc", actual, expected);
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "pass {pass} sacc[{lane}]: device {actual} vs CPU {expected}"
                );
            }
        }
        // Only the limited lanes commit one-sided forces: linear Y (upper,
        // index 1, positive) and angular Y (lower, index 4, negative). The
        // other lanes are pre-seeded, so they cannot prove engagement. The
        // magnitude gate rules out a deadband-only update: with the axes well
        // outside their windows the committed force is O(1e2), not rounding.
        assert!(
            cpu.joints[0].sacc[1] > 1.0,
            "upper-limited linear Y must commit a positive force, sacc = {:?}",
            cpu.joints[0].sacc
        );
        assert!(
            cpu.joints[0].sacc[4] < -1.0,
            "lower-limited angular Y must commit a negative force, sacc = {:?}",
            cpu.joints[0].sacc
        );
    }

    /// Hinge and slider primal rows (linear, tangent angular, limits) track the
    /// real CPU sweep in the same colour order, iteration after iteration.
    #[test]
    // qual:allow(complexity, max_cognitive=30) reason: "the fixture plus one iteration loop compares poses, orientation lanes and every joint dual lane of two joints"
    // qual:allow(complexity, max_function_lines=145) reason: "fixture, device dual apply and the three comparison loops are one oracle"
    fn device_iterations_track_colored_cpu_for_hinge_and_slider() {
        use crate::joint::{PrismaticLimit, PrismaticMotor, RevoluteLimit, RevoluteMotor};
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut handles = Vec::new();
        for (position, mass) in [
            (Vec3::new(0.0, 2.0, 0.0), 0.0),
            (Vec3::new(0.0, 1.4, 0.0), 1.0),
            (Vec3::new(0.8, 1.4, 0.0), 1.0),
        ] {
            // Spheres keep the fixture's inertia isotropic; the full-step
            // integration test next door owns the box anisotropy.
            handles.push(cpu.add_body(RigidBody::new_sphere(position, 0.2, mass)));
        }
        let (anchor, hinge, slider) = (handles[0], handles[1], handles[2]);
        let joints = [
            (
                anchor,
                hinge,
                JointKind::Revolute {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::Y,
                    local_axis_b: Vec3::Y,
                    limit: Some(RevoluteLimit {
                        min: -0.1,
                        max: 0.1,
                    }),
                    motor: Some(RevoluteMotor {
                        target_speed: 1.5,
                        max_torque: 4.0,
                    }),
                },
            ),
            (
                hinge,
                slider,
                JointKind::Prismatic {
                    local_anchor_a: Vec3::ZERO,
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::X,
                    local_axis_b: Vec3::X,
                    limit: Some(PrismaticLimit {
                        min: -0.05,
                        max: 0.05,
                    }),
                    motor: Some(PrismaticMotor {
                        target_speed: 0.8,
                        max_force: 6.0,
                    }),
                },
            ),
        ];
        for (a, b, spec) in joints {
            cpu.add_joint(a, b, spec).expect("joint fixture");
        }
        for _ in 0..5 {
            cpu.step(DT_STEP);
        }
        // Drive both joints past their upper bounds so the limit rows engage
        // from the first iteration (the 5 steps alone may stay inside).
        cpu.bodies[1].orientation = Quat::from_rotation_y(0.6) * cpu.bodies[1].orientation;
        cpu.bodies[2].position += Vec3::X * 0.4;
        let mut gpu = cpu.clone();
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device, queue, 64, 4096, 16_384,
            )
            .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver));
        let mut limit_active = false;
        for iteration in 0..10 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            let staged = gpu.gpu_colored_sweep(1).expect("iteration {iteration}");
            let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
                panic!("iteration {iteration}: hinge+slider must run on the device");
            };
            // Apply the device dual state itself (limit accumulator included)
            // instead of re-running the host dual on the read-back poses.
            gpu.gpu_apply_dual_scene(&scene)
                .expect("validated joint dual apply");
            limit_active |= cpu
                .joints
                .iter()
                .any(|joint| joint.acc_lim != 0.0 || joint.lim_dual != 0.0);
            for h in 0..cpu.body_count() {
                let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
                assert!(
                    error <= 1e-3,
                    "iteration {iteration} body {h}: position error {error}"
                );
                for axis in 0..4 {
                    let error = (cpu.bodies[h].orientation.to_array()[axis]
                        - gpu.bodies[h].orientation.to_array()[axis])
                        .abs();
                    assert!(
                        error <= 1e-3,
                        "iteration {iteration} body {h} quaternion lane {axis}: error {error}"
                    );
                }
            }
            for (index, (joint, device_joint)) in cpu.joints.iter().zip(&gpu.joints).enumerate() {
                for axis in 0..ANGULAR_OFFSET {
                    for (label, actual, expected) in [
                        ("lam_l", device_joint.lam_l[axis], joint.lam_l[axis]),
                        ("pen_l", device_joint.pen_l[axis], joint.pen_l[axis]),
                        ("lam_a", device_joint.lam_a[axis], joint.lam_a[axis]),
                        ("pen_a", device_joint.pen_a[axis], joint.pen_a[axis]),
                    ] {
                        let error = (actual - expected).abs();
                        let tolerance = 1e-2 + 1e-3 * expected.abs();
                        assert!(
                            error <= tolerance,
                            "iteration {iteration} joint {index} {label}[{axis}]: device {actual} vs CPU {expected}"
                        );
                    }
                }
                let (actual, expected) = match joint.kind {
                    AvbdJointKind::Revolute => (device_joint.acc_lim, joint.acc_lim),
                    _ => (device_joint.lim_dual, joint.lim_dual),
                };
                let tolerance = 1e-2 + 1e-3 * expected.abs();
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "iteration {iteration} joint {index} limit dual: device {actual} vs CPU {expected}"
                );
            }
        }
        assert!(
            limit_active,
            "the fixture must engage at least one limit so the limit rows are covered"
        );
    }

    /// Distance and rope device duals: the rod equality and the one-sided
    /// rope accumulator must match the real CPU `dual_update` on a stretched
    /// anchor delta over two device passes.
    #[test]
    fn device_joint_dual_matches_cpu_for_distance_and_rope() {
        let Some((device, queue)) = device() else {
            return;
        };
        for kind in [AvbdJointKind::Distance, AvbdJointKind::Rope] {
            let mut cpu = AvbdEngine::new(Vec3::ZERO);
            let a = cpu.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
            let b = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
            cpu.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.25, 1.0));
            let spec = match kind {
                AvbdJointKind::Distance => JointKind::Distance {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                },
                _ => JointKind::Rope {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                    max_distance: 1.5,
                },
            };
            cpu.add_joint(a, b, spec).expect("joint fixture");
            cpu.ensure_scratch();
            cpu.joints[0].lam_l = [2.0, 0.5, -0.5];
            cpu.joints[0].pen_l = [50.0, 100.0, 150.0];
            cpu.joints[0].lam_a = [-0.4, 0.5, -0.6];
            cpu.joints[0].pen_a = [400.0, 500.0, 600.0];
            cpu.bodies[0].position = Vec3::new(0.03, -0.02, 0.01);
            // Stretch the rod/rope well past its reference.
            cpu.bodies[1].position = Vec3::new(3.07, 0.04, -0.03);
            cpu.bodies[0].orientation = Quat::from_rotation_y(0.3);
            cpu.bodies[1].orientation = Quat::from_rotation_z(-0.4);
            let (systems, rows, scene) = cpu
                .gpu_avbd_multi_scene_systems(DT_STEP)
                .expect("joint scene");
            assert_eq!(scene.joints, 1);
            assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
            let poses: Vec<_> = cpu
                .bodies
                .iter()
                .map(|body| {
                    crate::gpu::GpuAvbdPose::new(
                        body.position.to_array(),
                        body.orientation.to_array(),
                    )
                })
                .collect();
            let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                8,
                128,
                1024,
            )
            .expect("multi solver");
            solver.upload(&systems, &rows).expect("systems upload");
            solver.upload_poses(&poses);
            let scene_id = solver.upload_scene(&scene).expect("scene upload");
            for _ in 0..2 {
                cpu.dual_update();
                solver
                    .dual_update_scene(scene_id)
                    .expect("device joint dual");
            }
            let updated = solver.download_scene(scene_id).expect("scene download");
            assert_joint_dual_eq(
                &updated,
                0,
                &cpu.joints[0],
                kind,
                cpu.joint_incidence_entries(),
            );
            if kind == AvbdJointKind::Rope {
                assert!(cpu.joints[0].lam_l[0] >= 0.0, "rope tension is one-sided");
            }
        }
    }

    /// Fused iterations for the fixed-penalty spring and the rod/rope rows:
    /// the device sweep (with its dual scene applied) tracks the real CPU
    /// colour-ordered sweep iteration after iteration.
    #[test]
    fn device_iterations_track_colored_cpu_for_distance_rope_spring() {
        use crate::joint::{JointMotor, MotorKind, MotorModel, SpringIntegration};
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        // qual:allow(dry, fragment) reason: "the fixture repeats the per-body constructor shape; extracting it would hide the values under test"
        let anchor = cpu.add_body(RigidBody::new_box(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::splat(0.2),
            0.0,
        ));
        let rod = cpu.add_body(RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.15, 1.0));
        let rope = cpu.add_body(RigidBody::new_sphere(Vec3::new(1.0, 1.0, 0.0), 0.15, 1.0));
        let spring = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 1.0, 0.0), 0.15, 1.0));
        let zero = (Vec3::ZERO, Vec3::ZERO);
        cpu.add_joint(
            anchor,
            rod,
            JointKind::Distance {
                local_anchor_a: zero.0,
                local_anchor_b: zero.1,
            },
        )
        .expect("distance joint");
        cpu.add_joint(
            anchor,
            rope,
            JointKind::Rope {
                local_anchor_a: zero.0,
                local_anchor_b: zero.1,
                max_distance: 1.2,
            },
        )
        .expect("rope joint");
        cpu.add_joint(
            anchor,
            spring,
            JointKind::Spring {
                local_anchor_a: zero.0,
                local_anchor_b: zero.1,
                motor: JointMotor {
                    kind: MotorKind::Position,
                    target_position: 1.0,
                    target_velocity: 0.0,
                    stiffness: 50.0,
                    damping: 1.0,
                    max_force: 1000.0,
                    model: MotorModel::AccelerationBased,
                },
                integration: SpringIntegration::Implicit,
            },
        )
        .expect("spring joint");
        for _ in 0..5 {
            cpu.step(DT_STEP);
        }
        let mut gpu = cpu.clone();
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device, queue, 64, 4096, 16_384,
            )
            .expect("multi solver"),
        );
        gpu.set_gpu_multi_solver(Some(solver));
        for iteration in 0..5 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            let staged = gpu.gpu_colored_sweep(1).expect("device sweep");
            let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
                panic!("iteration {iteration}: distance/rope/spring must run on the device");
            };
            gpu.gpu_apply_dual_scene(&scene)
                .expect("validated joint dual apply");
            for h in 0..cpu.body_count() {
                let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
                assert!(
                    error <= 1e-3,
                    "iteration {iteration} body {h}: position error {error}"
                );
                for axis in 0..4 {
                    let error = (cpu.bodies[h].orientation.to_array()[axis]
                        - gpu.bodies[h].orientation.to_array()[axis])
                        .abs();
                    assert!(
                        error <= 1e-3,
                        "iteration {iteration} body {h} quaternion lane {axis}: error {error}"
                    );
                }
            }
            for (index, (joint, device_joint)) in cpu.joints.iter().zip(&gpu.joints).enumerate() {
                let tolerance = 1e-2 + 1e-3 * joint.lam_l[0].abs();
                assert!(
                    (device_joint.lam_l[0] - joint.lam_l[0]).abs() <= tolerance,
                    "iteration {iteration} joint {index} lam_l[0]: device {} vs CPU {}",
                    device_joint.lam_l[0],
                    joint.lam_l[0]
                );
            }
        }
    }

    #[test]
    fn kernel_constants_and_contact_force_match_cpu_and_stay_in_cone() {
        assert_eq!(super::ALPHA, ornis_gpu_avbd::ALPHA);
        assert_eq!(super::MARGIN, ornis_gpu_avbd::MARGIN);
        assert_eq!(super::C_EPS, ornis_gpu_avbd::C_EPS);
        assert_eq!(super::PENALTY_MAX, ornis_gpu_avbd::PENALTY_MAX);
        assert_eq!(super::BETA, ornis_gpu_avbd::DUAL_BETA);
        assert_eq!(super::BETA_ANG, ornis_gpu_avbd::JOINT_DUAL_BETA_ANG);
        assert_eq!(super::STICK_THRESH, ornis_gpu_avbd::STICK_THRESH);
        assert_eq!(super::ROLL_PEN, ornis_gpu_avbd::ROLL_PEN);
        assert_eq!(super::LIMIT_SLOP_ANG, ornis_gpu_avbd::LIMIT_SLOP_ANG);
        assert_eq!(super::LIMIT_SLOP_LIN, ornis_gpu_avbd::LIMIT_SLOP_LIN);
        assert_eq!(super::LIM_PEN_MAX, ornis_gpu_avbd::LIMIT_PEN_MAX);
        assert_eq!(
            crate::math::TANGENT_REF_AXIS_DOT,
            ornis_gpu_avbd::TANGENT_REF_DOT
        );
        assert_eq!(super::LIMIT_SLOP_ANG, ornis_gpu_avbd::LIMIT_SLOP_ANG);
        assert_eq!(super::LIMIT_SLOP_LIN, ornis_gpu_avbd::LIMIT_SLOP_LIN);
        assert_eq!(super::LIM_PEN_MAX, ornis_gpu_avbd::LIMIT_PEN_MAX);
        assert_eq!(
            crate::math::TANGENT_REF_AXIS_DOT,
            ornis_gpu_avbd::TANGENT_REF_DOT
        );
        let cases = [
            ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0], [0.5, 0.5]),
            (
                [100.0, 10.0, 10.0],
                [-1.0, 0.2, -0.2],
                [0.01, 0.01],
                [0.5, 0.5],
            ),
            (
                [100.0, 10.0, 10.0],
                [-1.0, 5.0, 5.0],
                [0.5, 0.5],
                [0.5, 0.5],
            ),
            ([50.0, 0.0, 10.0], [-2.0, 1.0, 1.0], [0.1, 0.1], [0.4, 0.6]),
            ([50.0, 10.0, 0.0], [-2.0, 1.0, 1.0], [0.1, 0.1], [0.4, 0.6]),
            ([80.0, 10.0, 10.0], [0.5, 0.0, 0.0], [0.0, 0.0], [0.0, 0.0]),
            ([10.0, 10.0, 10.0], [1.0, 1.0, 1.0], [1.0, 1.0], [0.3, 0.3]),
            (
                [-30.0, 7.0, 3.0],
                [-0.5, -0.9, 0.4],
                [0.2, -0.1],
                [0.7, 0.2],
            ),
        ];
        for (i, (pens, lam, ct, mu)) in cases.iter().enumerate() {
            let cn = if i % 2 == 0 { -0.02 } else { 0.015 };
            let expected = AvbdEngine::contact_force(cn, *pens, *lam, *ct, *mu);
            let actual = ornis_gpu_avbd::contact_force(cn, *pens, *lam, *ct, *mu);
            for axis in 0..3 {
                let tolerance = 1e-4 + 1e-5 * expected[axis].abs().max(actual[axis].abs());
                assert!(
                    (actual[axis] - expected[axis]).abs() <= tolerance,
                    "case {i}, axis {axis}: kernel {} vs CPU {} (tol {tolerance})",
                    actual[axis],
                    expected[axis]
                );
            }
            assert!(actual[0] <= 0.0, "case {i}: normal force is not push-only");
            assert!(actual[1].abs() <= actual[0].abs() * mu[0] + 1e-4);
            assert!(actual[2].abs() <= actual[0].abs() * mu[1] + 1e-4);
        }
    }

    #[test]
    fn separated_damper_uses_out_of_colour_dynamic_mass() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut lower = crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, 0.4, 0.0),
            glam::Vec3::splat(0.4),
            1.0,
        );
        lower.velocity = glam::Vec3::new(0.0, 0.1, 0.0);
        let mut upper = crate::body::RigidBody::new_box(
            glam::Vec3::new(0.0, 1.202, 0.0),
            glam::Vec3::splat(0.4),
            1.0,
        );
        upper.velocity = glam::Vec3::new(0.0, -0.1, 0.0);
        let mut cpu = AvbdEngine::new(glam::Vec3::ZERO);
        cpu.add_body(lower);
        cpu.add_body(upper);
        cpu.step(1.0 / 60.0);
        assert!(
            cpu.pairs.iter().any(|pair| pair.gap > 0.0),
            "the regression scene must remain in the separated-damper branch"
        );

        let mut gpu = cpu.clone();
        let solver =
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 64, 256)
                .expect("multi solver");
        gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
        cpu_colour_solve(&mut cpu);
        assert!(gpu.gpu_colored_sweep(1).is_some());
        for h in 0..cpu.body_count() {
            let handle = crate::body::BodyHandle::from_raw(h as u32);
            let expected = cpu.get_body(handle).unwrap().position;
            let actual = gpu.get_body(handle).unwrap().position;
            let error = expected.distance(actual);
            assert!(
                error <= 1e-4,
                "body {h}: separated damper used the wrong neighbour mass (err {error})"
            );
        }
    }

    /// Device primal iterations track the real CPU sweep in the same colour
    /// order from the first touching step, including static/out-of-colour metadata.
    #[test]
    fn device_iterations_track_colored_cpu_from_first_contact() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = stack(3, 0.0);
        for _ in 0..5 {
            cpu.step(1.0 / 60.0);
        }
        let mut gpu = cpu.clone();
        let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
            device, queue, 64, 4096, 16_384,
        )
        .expect("multi solver");
        gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(solver)));
        for iteration in 0..10 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            assert!(gpu.gpu_colored_sweep(1).is_some());
            gpu.dual_update();
            for h in 0..cpu.body_count() {
                let handle = crate::body::BodyHandle::from_raw(h as u32);
                let cpu_body = cpu.get_body(handle).unwrap();
                let gpu_body = gpu.get_body(handle).unwrap();
                let err = cpu_body.position.distance(gpu_body.position);
                assert!(
                    err <= 1e-4,
                    "iteration {iteration} body {h}: cpu={:?} gpu={:?} (err {err})",
                    cpu_body.position,
                    gpu_body.position
                );
            }
        }
    }

    // qual:test_helper — every body pose of the looped shape against the host-driven one.
    fn assert_loop_poses_match(looped: &AvbdEngine, driven: &AvbdEngine) {
        for (h, (looped, driven)) in looped.bodies.iter().zip(&driven.bodies).enumerate() {
            let position = looped.position.distance(driven.position);
            assert!(
                position <= 1e-4,
                "body {h}: loop vs host-driven position error {position}"
            );
            for (axis, (looped_lane, driven_lane)) in looped
                .orientation
                .to_array()
                .into_iter()
                .zip(driven.orientation.to_array())
                .enumerate()
            {
                let orientation = (looped_lane - driven_lane).abs();
                assert!(
                    orientation <= 1e-4,
                    "body {h} quaternion lane {axis}: loop vs host-driven error {orientation}"
                );
            }
        }
    }

    // qual:test_helper — contact and joint dual state of the looped shape against the host-driven one.
    fn assert_loop_duals_match(looped: &AvbdEngine, driven: &AvbdEngine) {
        for (pair, driven_pair) in looped.pairs.iter().zip(&driven.pairs) {
            for (point, driven_point) in pair.points.iter().zip(&driven_pair.points) {
                for axis in 0..ANGULAR_OFFSET {
                    let lambda = (point.lam[axis] - driven_point.lam[axis]).abs();
                    let penalty = (point.pen[axis] - driven_point.pen[axis]).abs();
                    assert!(lambda <= 1e-4, "loop vs host-driven lambda {lambda}");
                    assert!(penalty <= 1e-4, "loop vs host-driven penalty {penalty}");
                }
                assert_eq!(point.stuck, driven_point.stuck);
            }
        }
        for (joint, driven_joint) in looped.joints.iter().zip(&driven.joints) {
            for axis in 0..ANGULAR_OFFSET {
                for (label, actual, expected) in [
                    ("lam_l", joint.lam_l[axis], driven_joint.lam_l[axis]),
                    ("pen_l", joint.pen_l[axis], driven_joint.pen_l[axis]),
                    ("lam_a", joint.lam_a[axis], driven_joint.lam_a[axis]),
                    ("pen_a", joint.pen_a[axis], driven_joint.pen_a[axis]),
                ] {
                    let error = (actual - expected).abs();
                    assert!(
                        error <= 1e-4,
                        "joint {label}[{axis}] loop vs host-driven {error}"
                    );
                }
            }
        }
    }

    /// The device-resident loop is a latency change, not a dynamics change:
    /// one submission running `ITERS` fused iterations must land on the same
    /// pose and dual state as the previous host-driven shape (one submission
    /// and one readback per iteration), and it must pay exactly one pose
    /// readback for the whole loop.
    #[test]
    fn device_iteration_loop_matches_host_driven_sweeps() {
        let Some((device, queue)) = device() else {
            return;
        };
        let iterations = super::ITERS as u32;
        let mut base = three_colour_contact_ball_engine();
        base.ensure_scratch();
        base.step(DT_STEP);
        assert!(!base.pairs.is_empty(), "fixture needs live contacts");
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 1024)
                .expect("multi solver"),
        );
        let mut looped = base.clone();
        looped.set_gpu_multi_solver(Some(solver.clone()));
        let mut driven = base.clone();
        driven.set_gpu_multi_solver(Some(solver.clone()));

        let copies = solver.pose_readback_copies();
        let staged = looped
            .gpu_colored_sweep(iterations)
            .expect("fused iteration loop");
        assert_eq!(
            solver.pose_readback_copies(),
            copies + 1,
            "all iterations share one pose readback"
        );
        let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
            panic!("iteration loop must use the device scene");
        };
        looped
            .gpu_apply_dual_scene(&scene)
            .expect("loop dual apply");
        for iteration in 0..iterations {
            let staged = driven.gpu_colored_sweep(1).expect("single sweep");
            let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
                panic!("iteration {iteration} must use the device scene");
            };
            driven
                .gpu_apply_dual_scene(&scene)
                .expect("driven dual apply");
        }
        assert_eq!(
            solver.pose_readback_copies(),
            copies + 1 + u64::from(iterations),
            "the host-driven shape pays one readback per iteration"
        );

        assert_loop_poses_match(&looped, &driven);
        assert_loop_duals_match(&looped, &driven);
    }

    /// The device contact-dual pass mutates each shared point exactly once and
    /// preserves its state across iterations, matching the real CPU dual sweep.
    /// An empty pair ahead of the first real manifold must not claim its range.
    #[test]
    fn device_contact_dual_matches_cpu_with_empty_pair_and_updates_each_point_once() {
        let (device, queue) = match device() {
            Some(adapter) => adapter,
            None => {
                eprintln!("device contact dual: no adapter — skipped");
                return;
            }
        };
        let mut cpu = stack(3, 0.0);
        for _ in 0..5 {
            cpu.step(1.0 / 60.0);
        }
        let mut empty = cpu.pairs[0].clone();
        empty.points.clear();
        cpu.pairs.insert(0, empty);
        cpu.pair_csr.invalidate();
        let (systems, rows, scene) = cpu
            .gpu_avbd_multi_scene_systems(DT_STEP)
            .expect("contact scene");
        assert_eq!(scene.pairs, 2 * cpu.pairs.len());
        assert!(scene.points > 0, "the real manifolds retain their points");
        let poses: Vec<_> = cpu
            .bodies
            .iter()
            .map(|body| {
                crate::gpu::GpuAvbdPose::new(body.position.to_array(), body.orientation.to_array())
            })
            .collect();
        let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
            device, queue, 64, 4096, 16_384,
        )
        .expect("multi solver");
        solver.upload(&systems, &rows).expect("systems upload");
        // qual:allow(dry, fragment) reason: "the upload sequence repeats the device-oracle staging; each call names its buffer"
        solver.upload_poses(&poses);
        let scene_id = solver.upload_scene(&scene).expect("scene upload");

        for _ in 0..2 {
            cpu.dual_update();
            solver.dual_update_scene(scene_id).expect("device dual");
        }
        let updated = solver.download_scene(scene_id).expect("scene download");
        assert_eq!(
            &updated.words[..scene.points_off],
            &scene.words[..scene.points_off],
            "point-only readback must preserve the immutable pair region"
        );
        let expected: Vec<_> = cpu
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter())
            .collect();
        assert_eq!(expected.len(), scene.points);
        for (index, point) in expected.into_iter().enumerate() {
            let base = updated.points_off + index * ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
            for axis in 0..ANGULAR_OFFSET {
                let lambda = updated.words[base + ornis_gpu_avbd::SCENE_POINT_LAM as usize + axis];
                let penalty = updated.words[base + ornis_gpu_avbd::SCENE_POINT_PEN as usize + axis];
                for (actual, expected, label) in [
                    (lambda, point.lam[axis], "lambda"),
                    (penalty, point.pen[axis], "penalty"),
                ] {
                    let tolerance = 1e-3 + 1e-4 * actual.abs().max(expected.abs());
                    assert!(
                        (actual - expected).abs() <= tolerance,
                        "point {index} axis {axis} {label}: device {actual} vs CPU {expected}"
                    );
                }
            }
            let stuck = updated.words[base + ornis_gpu_avbd::SCENE_POINT_STUCK as usize];
            assert_eq!(stuck > 0.5, point.stuck, "point {index} stuck flag");
        }
    }

    /// Poses for a device sweep, one per engine body.
    // qual:test_helper — shared by the friction-mode device parity tests.
    fn gpu_poses(engine: &AvbdEngine) -> Vec<crate::gpu::GpuAvbdPose> {
        engine
            .bodies
            .iter()
            .map(|body| {
                crate::gpu::GpuAvbdPose::new(body.position.to_array(), body.orientation.to_array())
            })
            .collect()
    }

    /// Opt-in multi solver sized for the friction-mode parity scenes.
    // qual:test_helper — one solver factory keeps the device tests' capacities in sync.
    fn friction_mode_solver(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
    ) -> std::sync::Arc<crate::gpu::WgpuAvbdMultiSolver> {
        std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device, queue, 16, 4096, 16_384,
            )
            .expect("multi solver"),
        )
    }

    /// Contact fixture with every device friction mode live: an anisotropic
    /// frame on the dynamic bodies, rolling resistance and torsional
    /// resistance.
    // qual:test_helper — one fixture feeds the packing, dual and primal parity tests.
    // qual:allow(iosp) reason: "fixture construction is a short setup sequence; splitting it would scatter one scene across helpers"
    fn friction_mode_engine() -> AvbdEngine {
        let mut engine = stack(1, 0.0);
        for body in &mut engine.bodies {
            body.rolling_friction = FRICTION_MODE_ROLL;
            body.torsion_friction = FRICTION_MODE_SPIN;
        }
        for body in engine.bodies.iter_mut().skip(1) {
            assert!(
                body.set_friction_axis(Vec3::X).is_ok(),
                "unit friction axis"
            );
            body.friction_transverse = FRICTION_MODE_TRANSVERSE;
        }
        for _ in 0..FRICTION_MODE_SETTLE_STEPS {
            engine.step(DT_STEP);
        }
        // Tangential offset and relative spin after the step: the friction
        // rows see a live violation, the couple lanes see relative rotation,
        // and the packed anisotropic frame differs from `tangent_basis(n)`.
        for body in engine.bodies.iter_mut().skip(1) {
            body.position += Vec3::new(FRICTION_MODE_OFFSET, 0.0, 0.0);
            body.orientation = Quat::from_rotation_x(FRICTION_MODE_TILT_X)
                * Quat::from_rotation_z(FRICTION_MODE_TILT_Z)
                * body.orientation;
        }
        engine
    }

    /// Regression: these contact modes used to make `gpu_scene_supported`
    /// decline the whole sweep. The packed scene now carries the friction
    /// frame, the second coefficient and the rolling/torsion coefficients.
    #[test]
    fn gpu_scene_supported_accepts_anisotropic_rolling_and_torsion_contacts() {
        let engine = friction_mode_engine();
        assert!(
            engine.gpu_scene_supported(),
            "anisotropic/rolling/torsion contact must go to the device scene"
        );
    }

    #[test]
    fn packed_scene_carries_the_anisotropic_frame_and_resistance_coefficients() {
        let engine = friction_mode_engine();
        let (_, _, scene) = engine
            .gpu_avbd_multi_scene_systems(DT_STEP)
            .expect("contact scene");
        assert_eq!(scene.pairs, 2 * engine.pairs.len());
        assert_eq!(engine.pairs.len(), 2, "two stacked contacts");
        assert!(scene.points > 0);
        let t1 = [
            scene.words[ornis_gpu_avbd::SCENE_PAIR_T1 as usize],
            scene.words[ornis_gpu_avbd::SCENE_PAIR_T1 as usize + 1],
            scene.words[ornis_gpu_avbd::SCENE_PAIR_T1 as usize + 2],
        ];
        let n = [
            scene.words[ornis_gpu_avbd::SCENE_PAIR_N as usize],
            scene.words[ornis_gpu_avbd::SCENE_PAIR_N as usize + 1],
            scene.words[ornis_gpu_avbd::SCENE_PAIR_N as usize + 2],
        ];
        assert!(
            t1[0] > 0.99,
            "the packed frame must follow body B's projected X axis, got {t1:?}"
        );
        assert!(t1[0] * n[0] + t1[1] * n[1] + t1[2] * n[2] < 1e-5);
        assert_eq!(
            scene.words[ornis_gpu_avbd::SCENE_PAIR_MU as usize + 1],
            FRICTION_MODE_TRANSVERSE,
            "the transverse coefficient reaches the elliptical cone"
        );
        assert_eq!(
            scene.words[ornis_gpu_avbd::SCENE_PAIR_MU_ROLL as usize],
            FRICTION_MODE_ROLL
        );
        assert_eq!(
            scene.words[ornis_gpu_avbd::SCENE_PAIR_MU_SPIN as usize],
            FRICTION_MODE_SPIN
        );
    }

    #[test]
    fn device_contact_dual_matches_cpu_for_rolling_and_torsion() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = friction_mode_engine();
        let (systems, rows, scene) = cpu
            .gpu_avbd_multi_scene_systems(DT_STEP)
            .expect("contact scene");
        let poses = gpu_poses(&cpu);
        let solver = friction_mode_solver(device, queue);
        solver.upload(&systems, &rows).expect("systems upload");
        solver.upload_poses(&poses);
        let scene_id = solver.upload_scene(&scene).expect("scene upload");
        for _ in 0..2 {
            cpu.dual_update();
            solver.dual_update_scene(scene_id).expect("device dual");
        }
        let updated = solver.download_scene(scene_id).expect("scene download");
        let expected: Vec<_> = cpu
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter())
            .collect();
        assert_eq!(expected.len(), scene.points);
        let mut roll_live = false;
        for (index, point) in expected.into_iter().enumerate() {
            let base = updated.points_off + index * ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
            for axis in 0..ANGULAR_OFFSET {
                let lambda = updated.words[base + ornis_gpu_avbd::SCENE_POINT_LAM as usize + axis];
                let penalty = updated.words[base + ornis_gpu_avbd::SCENE_POINT_PEN as usize + axis];
                let roll =
                    updated.words[base + ornis_gpu_avbd::SCENE_POINT_ROLL_LAM as usize + axis];
                roll_live |= roll != 0.0;
                for (actual, expected, label) in [
                    (lambda, point.lam[axis], "lambda"),
                    (penalty, point.pen[axis], "penalty"),
                    (roll, point.roll_lam[axis], "roll"),
                ] {
                    // `lambda = pen * C + lambda_prev`: device and CPU evaluate
                    // C with different f32 association (driver FMA contraction,
                    // `atan2` vs `asin`), and the penalty multiplies that
                    // rounding, so the tolerance scales with the magnitude
                    // instead of pretending both sides are bit-identical.
                    let tolerance = 1e-3 + 1e-4 * actual.abs().max(expected.abs());
                    assert!(
                        (actual - expected).abs() <= tolerance,
                        "point {index} axis {axis} {label}: device {actual} vs CPU {expected}"
                    );
                }
            }
            let stuck = updated.words[base + ornis_gpu_avbd::SCENE_POINT_STUCK as usize];
            assert_eq!(stuck > 0.5, point.stuck, "point {index} stuck flag");
        }
        assert!(
            roll_live,
            "the fixture must exercise the rolling/torsion dual"
        );
        // The host apply must carry the device roll memory back, or the next
        // stage would drop it.
        let mut applied = cpu.clone();
        applied
            .gpu_apply_dual_scene(&updated)
            .expect("validated apply");
        for (index, point) in applied
            .pairs
            .iter()
            .flat_map(|pair| pair.points.iter())
            .enumerate()
        {
            let base = updated.points_off + index * ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
            for axis in 0..ANGULAR_OFFSET {
                assert_eq!(
                    point.roll_lam[axis],
                    updated.words[base + ornis_gpu_avbd::SCENE_POINT_ROLL_LAM as usize + axis],
                    "point {index} roll lane {axis} must be applied to the host"
                );
            }
        }
    }

    /// Device primal iterations track the CPU sweep with anisotropic friction
    /// and rolling/torsion couples live. Before the gate was narrowed, the
    /// sweep declined the scene and this loop never dispatched.
    #[test]
    fn device_iterations_track_colored_cpu_with_friction_modes() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = friction_mode_engine();
        let mut gpu = cpu.clone();
        gpu.set_gpu_multi_solver(Some(friction_mode_solver(device, queue)));
        for iteration in 0..10 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            assert!(
                gpu.gpu_colored_sweep(1).is_some(),
                "iteration {iteration}: the device must own the friction-mode scene"
            );
            gpu.dual_update();
            for h in 0..cpu.body_count() {
                let position_error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
                assert!(
                    position_error <= 1e-4,
                    "iteration {iteration} body {h}: position error {position_error}"
                );
                for axis in 0..4 {
                    let orientation_error = (cpu.bodies[h].orientation.to_array()[axis]
                        - gpu.bodies[h].orientation.to_array()[axis])
                        .abs();
                    assert!(
                        orientation_error <= 1e-4,
                        "iteration {iteration} body {h} quaternion lane {axis}: error {orientation_error}"
                    );
                }
            }
        }
    }

    /// A full step with these contact modes stays on the device: the fallback
    /// counter (which the old gate bumped every step) stays zero.
    #[test]
    fn friction_mode_contacts_run_a_full_device_step_without_fallback() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut cpu = friction_mode_engine();
        let mut gpu = cpu.clone();
        gpu.set_gpu_multi_solver(Some(friction_mode_solver(device, queue)));
        for _ in 0..10 {
            cpu.step(DT_STEP);
            gpu.step(DT_STEP);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "device step fell back: {:?} {:?}",
            gpu.gpu_last_fallback_reason(),
            gpu.gpu_last_fallback_error()
        );
        for h in 0..cpu.body_count() {
            let position_error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
            assert!(
                position_error <= 1e-3,
                "body {h}: device/CPU position drift {position_error}"
            );
        }
    }

    // qual:test_helper — three fully-connected bodies: contacts on 0-1 and 1-2, Ball joint on 0-2.
    fn three_colour_contact_ball_engine() -> AvbdEngine {
        let mut engine = AvbdEngine::new(glam::Vec3::ZERO);
        for index in 0..COLOUR_FIXTURE_BODIES {
            let mut body = crate::body::RigidBody::new_box(
                glam::Vec3::new(index as f32 * 0.25, 0.0, 0.0),
                glam::Vec3::splat(COLOUR_FIXTURE_HALF_EXTENT),
                1.0,
            );
            body.velocity =
                glam::Vec3::new(COLOUR_FIXTURE_LINEAR_SPEED * (index + 1) as f32, 0.0, 0.0);
            body.angular_velocity =
                glam::Vec3::new(0.0, COLOUR_FIXTURE_ANGULAR_SPEED * (index + 1) as f32, 0.0);
            engine.add_body(body);
        }
        let added = engine.add_joint(
            crate::body::BodyHandle::from_raw(0),
            crate::body::BodyHandle::from_raw(2),
            crate::joint::JointKind::Ball {
                local_anchor_a: glam::Vec3::ZERO,
                local_anchor_b: glam::Vec3::ZERO,
            },
        );
        assert!(added.is_ok(), "ball joint");
        engine
    }

    #[test]
    fn fused_colour_loop_with_contacts_and_ball_joint_matches_cpu() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut engine = three_colour_contact_ball_engine();
        engine.ensure_scratch();
        // One full CPU step generates the live contacts the next sweep stages.
        engine.step(DT_STEP);
        assert!(!engine.pairs.is_empty(), "fixture needs live contacts");
        assert_eq!(engine.gpu_avbd_coloring().color_count(), 3);
        let mut cpu = engine.clone();
        cpu_colour_solve(&mut cpu);
        let solver = std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 1024, 1024)
                .expect("multi solver"),
        );
        engine.set_gpu_multi_solver(Some(solver.clone()));
        assert!(engine.gpu_colored_sweep(1).is_some());
        assert_eq!(engine.gpu_fallback_steps(), 0);
        assert_eq!(solver.pose_readback_copies(), 1);
        for h in 0..cpu.body_count() {
            let position_error = cpu.bodies[h].position.distance(engine.bodies[h].position);
            assert!(
                position_error <= 1e-4,
                "body {h}: contact+Ball fused position error {position_error}"
            );
            for axis in 0..4 {
                let orientation_error = (cpu.bodies[h].orientation.to_array()[axis]
                    - engine.bodies[h].orientation.to_array()[axis])
                    .abs();
                assert!(
                    orientation_error <= 1e-4,
                    "body {h} quaternion lane {axis}: contact+Ball fused error {orientation_error}"
                );
            }
        }
    }

    #[test]
    fn middle_colour_breakdown_leaves_the_pose_unchanged_for_the_next_colour() {
        let Some((device, queue)) = device() else {
            return;
        };
        let solver =
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 64, 64)
                .expect("multi solver");
        let scene_id = solver
            .upload_scene(&crate::gpu::GpuContactScene::default())
            .expect("empty scene");
        let mass = crate::gpu::GpuAvbdMass {
            inertia: [1.0; 3],
            inv_mass: 1.0,
        };
        let singular = crate::gpu::GpuAvbdMass {
            inertia: [0.0; 3],
            inv_mass: 0.0,
        };
        let poses = [
            crate::gpu::GpuAvbdPose::new([1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
            crate::gpu::GpuAvbdPose::new([0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
            crate::gpu::GpuAvbdPose::new([0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 1.0]),
        ];
        let initial: Vec<_> = poses
            .iter()
            .map(|pose| {
                crate::body::RigidBody::new_sphere(glam::Vec3::from_array(pose.position), 0.5, 1.0)
            })
            .collect();
        let colour_systems: Vec<Vec<crate::gpu::GpuAvbdMultiSystem>> = (0..3)
            .map(|slot| {
                let entry = if slot == 1 { singular } else { mass };
                (0..3)
                    .map(|body| {
                        let mut system = crate::gpu::GpuAvbdMultiSystem::from_body_state(
                            entry,
                            &initial[body],
                            0,
                            0,
                        );
                        if body != slot {
                            system.disable_solve();
                        }
                        system
                    })
                    .collect()
            })
            .collect();
        let rows: [crate::gpu::GpuAvbdRow; 0] = [];
        let colours: Vec<_> = colour_systems
            .iter()
            .map(|systems| crate::gpu::GpuAvbdColorInput::new(systems, &rows))
            .collect();
        let dt = DT_STEP;
        let mut bodies = initial.clone();
        solver
            .sweep_color_iterations(&mut bodies, &poses, &colours, scene_id, &[true; 3], dt, 1)
            .expect("fused three-colour sweep");
        // The middle colour broke down: its body keeps the pose the first
        // colour left (untouched, because it was disabled there).
        assert_eq!(bodies[1].position, glam::Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(bodies[1].orientation, glam::Quat::IDENTITY);
        // The next colour starts from that unchanged pose: a lone colour-2
        // sweep from the same uploads must produce the identical result.
        let mut reference = initial.clone();
        solver
            .sweep_color_iterations(
                &mut reference,
                &poses,
                &colours[2..],
                scene_id,
                &[true; 3],
                dt,
                1,
            )
            .expect("reference sweep");
        assert_eq!(bodies[2].position, reference[2].position);
        assert_eq!(bodies[2].orientation, reference[2].orientation);
        assert_ne!(bodies[0].position, glam::Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn sixty_four_colours_stage_and_sixty_five_fail_before_device_work() {
        let Some((device, queue)) = device() else {
            return;
        };
        let solver =
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 64, 64)
                .expect("multi solver");
        let scene_id = solver
            .upload_scene(&crate::gpu::GpuContactScene::default())
            .expect("empty scene");
        let mass = crate::gpu::GpuAvbdMass {
            inertia: [1.0; 3],
            inv_mass: 1.0,
        };
        let mut bodies = [crate::body::RigidBody::new_sphere(
            glam::Vec3::ZERO,
            0.5,
            1.0,
        )];
        let poses = [crate::gpu::GpuAvbdPose::new([0.0; 3], [0.0, 0.0, 0.0, 1.0])];
        // Only slot 0 solve-enables the body; every other slot is skipped.
        let systems: Vec<Vec<crate::gpu::GpuAvbdMultiSystem>> = (0..65)
            .map(|slot| {
                let mut system =
                    crate::gpu::GpuAvbdMultiSystem::from_body_state(mass, &bodies[0], 0, 0);
                if slot != 0 {
                    system.disable_solve();
                }
                vec![system]
            })
            .collect();
        let rows: [crate::gpu::GpuAvbdRow; 0] = [];
        let exactly_64: Vec<_> = systems[..64]
            .iter()
            .map(|systems| crate::gpu::GpuAvbdColorInput::new(systems, &rows))
            .collect();
        solver
            .sweep_color_iterations(
                &mut bodies,
                &poses,
                &exactly_64,
                scene_id,
                &[true],
                DT_STEP,
                1,
            )
            .expect("64 colour slots fit");
        assert_eq!(solver.pose_readback_copies(), 1);
        let after_64 = bodies[0].position;
        let poses_after = [crate::gpu::GpuAvbdPose::new(
            after_64.to_array(),
            bodies[0].orientation.to_array(),
        )];
        let too_many: Vec<_> = systems
            .iter()
            .map(|systems| crate::gpu::GpuAvbdColorInput::new(systems, &rows))
            .collect();
        assert!(matches!(
            solver.sweep_color_iterations(
                &mut bodies,
                &poses_after,
                &too_many,
                scene_id,
                &[true],
                DT_STEP,
                1,
            ),
            Err(crate::gpu::GpuDispatchError::CapacityExceeded {
                resource: "colour slots",
                needed: 65,
                capacity: 64,
            })
        ));
        // The 65th colour is rejected before any dispatch or readback.
        assert_eq!(solver.pose_readback_copies(), 1);
        assert_eq!(bodies[0].position, after_64);
    }
    /// Wheel and Motor device records: the axle angular rows and the
    /// zero-frequency rigid slide slot must match the real CPU `dual_update`
    /// term by term, and the row-less Motor record round-trips unchanged.
    #[test]
    fn device_joint_dual_matches_cpu_for_wheel_and_motor() {
        use crate::joint::WheelSuspension;
        let Some((device, queue)) = device() else {
            return;
        };
        for kind in [AvbdJointKind::Wheel, AvbdJointKind::Motor] {
            let mut cpu = AvbdEngine::new(Vec3::ZERO);
            let a = cpu.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.25, 1.0));
            let b = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 0.0, 0.0), 0.25, 1.0));
            cpu.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.25, 1.0));
            let spec = match kind {
                AvbdJointKind::Wheel => JointKind::Wheel {
                    local_anchor_a: Vec3::new(0.2, 0.1, 0.0),
                    local_anchor_b: Vec3::new(-0.2, 0.1, 0.0),
                    local_suspension_a: Vec3::Y,
                    local_suspension_b: Vec3::Y,
                    local_axle_a: Vec3::X,
                    local_axle_b: Vec3::X,
                    // Zero frequency: the rigid slide row owns slot 2.
                    suspension: WheelSuspension {
                        frequency_hz: 0.0,
                        damping_ratio: 0.0,
                    },
                    motor: None,
                },
                _ => JointKind::Motor {
                    linear_target: Vec3::new(0.1, 0.0, 0.0),
                    angular_target: Vec3::new(0.0, 0.2, 0.0),
                    max_force: 1.0,
                    max_torque: 1.0,
                    correction: 0.3,
                },
            };
            cpu.add_joint(a, b, spec).expect("joint fixture");
            cpu.ensure_scratch();
            cpu.joints[0].lam_l = [-1.0, 0.2, 0.3];
            cpu.joints[0].pen_l = [100.0, 200.0, 300.0];
            cpu.joints[0].lam_a = [-0.4, 0.5, -0.6];
            cpu.joints[0].pen_a = [400.0, 500.0, 600.0];
            cpu.joints[0].sacc = [1.0, -2.0, 3.0, -4.0, 5.0, -6.0];
            cpu.bodies[0].position = Vec3::new(0.03, -0.02, 0.01);
            cpu.bodies[1].position = Vec3::new(2.07, 0.04, -0.03);
            cpu.bodies[0].orientation = Quat::from_rotation_y(0.3);
            cpu.bodies[1].orientation = Quat::from_rotation_z(-0.4);
            // Push the limited axes past their windows.
            cpu.bodies[1].position += Vec3::Y * 0.3;
            cpu.bodies[1].orientation = Quat::from_rotation_y(0.5) * cpu.bodies[1].orientation;
            let (systems, rows, scene) = cpu
                .gpu_avbd_multi_scene_systems(DT_STEP)
                .expect("joint scene");
            assert_eq!(scene.joints, 1);
            assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
            let poses: Vec<_> = cpu
                .bodies
                .iter()
                .map(|body| {
                    crate::gpu::GpuAvbdPose::new(
                        body.position.to_array(),
                        body.orientation.to_array(),
                    )
                })
                .collect();
            let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                8,
                128,
                1024,
            )
            .expect("multi solver");
            solver.upload(&systems, &rows).expect("systems upload");
            solver.upload_poses(&poses);
            let scene_id = solver.upload_scene(&scene).expect("scene upload");
            for _ in 0..1 {
                cpu.dual_update();
                solver
                    .dual_update_scene(scene_id)
                    .expect("device joint dual");
            }
            let updated = solver.download_scene(scene_id).expect("scene download");
            assert_joint_dual_eq(
                &updated,
                0,
                &cpu.joints[0],
                kind,
                cpu.joint_incidence_entries(),
            );
            let base = updated.joints_off;
            for lane in 0..cpu.joints[0].sacc.len() {
                let actual = updated.words[base + ornis_gpu_avbd::SCENE_JOINT_SACC as usize + lane];
                let expected = cpu.joints[0].sacc[lane];
                let tolerance = joint_dual_tolerance("sacc", actual, expected);
                assert!(
                    (actual - expected).abs() <= tolerance,
                    "{kind:?} sacc[{lane}]: device {actual} vs CPU {expected}"
                );
            }
        }
    }

    /// Gear device dual oracle: the shared row's multiplier and its capped
    /// penalty ramp match the real CPU gear pass for both ratio signs, with a
    /// phase memory two turns away from the live raw coordinates.
    ///
    /// Only `prev_cont` carries multi-turn history; a kernel that used the raw
    /// twist would see a residual off by `2*PI*(1 + ratio)` and land on a
    /// completely different multiplier.
    #[test]
    fn device_joint_dual_matches_cpu_for_gear_with_multi_turn_phase() {
        let Some((device, queue)) = device() else {
            return;
        };
        for ratio in [2.0f32, -2.0] {
            let mut cpu = AvbdEngine::new(Vec3::ZERO);
            let a = cpu.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.3), 1.0));
            let b = cpu.add_body(RigidBody::new_box(
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::splat(0.3),
                1.0,
            ));
            let c = cpu.add_body(RigidBody::new_box(
                Vec3::new(2.0, 0.0, 0.0),
                Vec3::splat(0.3),
                1.0,
            ));
            let hinge = |engine: &mut AvbdEngine, x, y| {
                engine
                    .add_joint(
                        x,
                        y,
                        JointKind::Revolute {
                            local_anchor_a: Vec3::ZERO,
                            local_anchor_b: Vec3::ZERO,
                            local_axis_a: Vec3::Y,
                            local_axis_b: Vec3::Y,
                            limit: None,
                            motor: None,
                        },
                    )
                    .expect("hinge joint")
            };
            let first = hinge(&mut cpu, a, b);
            let second = hinge(&mut cpu, b, c);
            let gear = cpu
                .add_joint(
                    a,
                    c,
                    JointKind::Gear {
                        joint_a: first,
                        joint_b: second,
                        ratio,
                    },
                )
                .expect("gear joint");
            cpu.ensure_scratch();
            // Non-zero raw twists: the sides are no longer at their assembly
            // reference, so the unwrap actually has something to unwrap.
            cpu.bodies[1].orientation = Quat::from_rotation_y(2.5);
            cpu.bodies[2].orientation = Quat::from_rotation_y(-1.7);
            let raw = |cpu: &AvbdEngine, r: usize| {
                let side = &cpu.joints[r];
                AvbdEngine::joint_coordinate(side, &cpu.bodies[side.a], &cpu.bodies[side.b])
                    .unwrap_or(0.0)
            };
            let raw0 = raw(&cpu, first.index());
            let raw1 = raw(&cpu, second.index());
            let gi = gear.index();
            let tau = std::f32::consts::TAU;
            cpu.joints[gi].gear_mem = Some(([raw0, raw1], [raw0 + 2.0 * tau, raw1 - 2.0 * tau]));
            cpu.joints[gi].lam_l[0] = -3.0;
            cpu.joints[gi].pen_l[0] = 500.0;
            let (systems, rows, scene) = cpu
                .gpu_avbd_multi_scene_systems(DT_STEP)
                .expect("joint scene");
            assert_eq!(scene.joints, 3);
            assert_eq!(scene.pairs, 0, "fixture isolates joint duals");
            let poses: Vec<_> = cpu
                .bodies
                .iter()
                .map(|body| {
                    crate::gpu::GpuAvbdPose::new(
                        body.position.to_array(),
                        body.orientation.to_array(),
                    )
                })
                .collect();
            let solver = crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device.clone(),
                queue.clone(),
                8,
                128,
                2048,
            )
            .expect("multi solver");
            solver.upload(&systems, &rows).expect("systems upload");
            solver.upload_poses(&poses);
            let scene_id = solver.upload_scene(&scene).expect("scene upload");
            cpu.dual_update();
            solver
                .dual_update_scene(scene_id)
                .expect("device joint dual");
            let updated = solver.download_scene(scene_id).expect("scene download");
            assert_joint_dual_eq(
                &updated,
                gi,
                &cpu.joints[gi],
                AvbdJointKind::Gear,
                cpu.joint_incidence_entries(),
            );
        }
    }

    /// Wheel (axle angular + suspension spring) and Motor (no device rows)
    /// track the real CPU colour-ordered sweep with the device dual applied.
    #[test]
    // qual:allow(complexity, max_cognitive=36) reason: "fixture plus one iteration loop comparing poses and every dual lane of two joints"
    // qual:allow(complexity, max_function_lines=154) reason: "fixture, device dual apply and the pose/dual comparison loops are one oracle"
    fn device_iterations_track_colored_cpu_for_wheel_and_motor() {
        use crate::joint::{RevoluteMotor, WheelSuspension};
        // qual:allow(dry, fragment) reason: "the device handle guard repeats every GPU test; it is the skip contract"
        let Some((device, queue)) = device() else {
            return;
        };
        // qual:allow(dry, fragment) reason: "the fixture setup repeats the other joint oracle; the joint specs below are the subject"
        let mut cpu = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let anchor = cpu.add_body(RigidBody::new_box(
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::splat(0.2),
            0.0,
        ));
        let wheel = cpu.add_body(RigidBody::new_sphere(Vec3::new(0.0, 2.0, 0.0), 0.15, 1.0));
        let motor = cpu.add_body(RigidBody::new_sphere(Vec3::new(2.0, 1.0, 0.0), 0.15, 1.0));
        cpu.add_joint(
            anchor,
            wheel,
            JointKind::Wheel {
                local_anchor_a: Vec3::ZERO,
                local_anchor_b: Vec3::ZERO,
                local_suspension_a: Vec3::Y,
                local_suspension_b: Vec3::Y,
                local_axle_a: Vec3::X,
                local_axle_b: Vec3::X,
                suspension: WheelSuspension {
                    frequency_hz: 2.0,
                    damping_ratio: 0.7,
                },
                motor: Some(RevoluteMotor {
                    target_speed: 1.0,
                    max_torque: 2.0,
                }),
            },
        )
        .expect("wheel joint");
        cpu.add_joint(
            anchor,
            motor,
            JointKind::Motor {
                linear_target: Vec3::new(0.1, 0.0, 0.0),
                angular_target: Vec3::new(0.0, 0.2, 0.0),
                max_force: 1.0,
                max_torque: 1.0,
                correction: 0.3,
            },
        )
        .expect("motor joint");
        for _ in 0..5 {
            cpu.step(DT_STEP);
        }
        let mut gpu = cpu.clone();
        gpu.set_gpu_multi_solver(Some(std::sync::Arc::new(
            crate::gpu::WgpuAvbdMultiSolver::new_with_scene_capacity(
                device, queue, 64, 4096, 32_768,
            )
            .expect("multi solver"),
        )));
        for iteration in 0..5 {
            let coloring = cpu.gpu_avbd_coloring();
            let active = cpu.gpu_active_bodies();
            for color in 0..coloring.color_count() {
                for h in coloring.bodies_in_color(color) {
                    if active[h] {
                        cpu.solve_body(h);
                    }
                }
            }
            cpu.dual_update();
            let staged = gpu.gpu_colored_sweep(1).expect("device sweep");
            let super::GpuColoredSweep::DeviceScene { scene, .. } = staged else {
                panic!("iteration {iteration}: wheel/motor must run on the device");
            };
            gpu.gpu_apply_dual_scene(&scene)
                .expect("validated joint dual apply");
            for h in 0..cpu.body_count() {
                let error = cpu.bodies[h].position.distance(gpu.bodies[h].position);
                assert!(
                    error <= 1e-3,
                    "iteration {iteration} body {h}: position error {error}"
                );
                for axis in 0..4 {
                    let error = (cpu.bodies[h].orientation.to_array()[axis]
                        - gpu.bodies[h].orientation.to_array()[axis])
                        .abs();
                    assert!(
                        error <= 1e-3,
                        "iteration {iteration} body {h} quaternion lane {axis}: error {error}"
                    );
                }
            }
            for (index, (joint, device_joint)) in cpu.joints.iter().zip(&gpu.joints).enumerate() {
                for axis in 0..ANGULAR_OFFSET {
                    for (label, actual, expected) in [
                        ("lam_l", device_joint.lam_l[axis], joint.lam_l[axis]),
                        ("pen_l", device_joint.pen_l[axis], joint.pen_l[axis]),
                        ("lam_a", device_joint.lam_a[axis], joint.lam_a[axis]),
                        ("pen_a", device_joint.pen_a[axis], joint.pen_a[axis]),
                    ] {
                        let tolerance = 1e-2 + 1e-3 * expected.abs();
                        assert!(
                            (actual - expected).abs() <= tolerance,
                            "iteration {iteration} joint {index} {label}[{axis}]: device {actual} vs CPU {expected}"
                        );
                    }
                }
                for lane in 0..joint.sacc.len() {
                    let tolerance = 1e-2 + 1e-3 * joint.sacc[lane].abs();
                    assert!(
                        (device_joint.sacc[lane] - joint.sacc[lane]).abs() <= tolerance,
                        "iteration {iteration} joint {index} sacc[{lane}]: device {} vs CPU {}",
                        device_joint.sacc[lane],
                        joint.sacc[lane]
                    );
                }
            }
        }
    }
}
