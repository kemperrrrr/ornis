//! Joint sub-solver for `SequentialImpulseEngine` (G5): velocity and position
//! stages of the ball/revolute joint constraints. Split out of `engine.rs`
//! to keep each type's method count within the structural gate's thresholds.

use std::f32::consts::{PI, TAU};

use glam::Quat;
use glam::Vec3;

use super::*;
use crate::constants::{DEGENERATE_LEN2, NEAR_ZERO, POS_CORRECTION_EPS};
use crate::joint::{
    AxisConfig, JointMotor, MotorKind, PrismaticLimit, RevoluteLimit, SpringIntegration,
    WheelSuspension,
};

/// Translational DOFs before angular slots in a 6-DOF joint.
const LINEAR_DOF_COUNT: usize = 3;

/// Numerical zero for effective-mass guards: rows with `k`/`k_eff` below
/// this are skipped as degenerate (infinite mass ratio, collapsed axes).
/// Same magnitude as [`NEAR_ZERO`] (length/residual domain), not the
/// SI contact-row [`crate::constants::MIN_EFFECTIVE_MASS`] (`1e-10`).
const MIN_EFFECTIVE_MASS: f32 = NEAR_ZERO;

/// Numerical zero for segment-length guards: lengths below this are treated
/// as collapsed (no meaningful direction to constrain along).
const MIN_SEGMENT_LENGTH: f32 = NEAR_ZERO;

/// Numerical zero for accumulated-impulse and squared-length guards: values
/// at or below this magnitude are treated as exactly zero (nothing stored,
/// no tangent to build).
const DEGENERATE_EPS: f32 = DEGENERATE_LEN2;

pub use ornis_physics_core::joint::{hinge_twist, quat_twist};

/// World hinge frame for a revolute joint: normalized world axis plus its
/// fixed tangent pair (the plane the angular correction lives in).
#[allow(dead_code)]
fn hinge_frame(orientation: Quat, axis: Vec3) -> (Vec3, Vec3, Vec3) {
    try_hinge_frame(orientation, axis).unwrap_or((Vec3::Z, Vec3::X, Vec3::Y))
}

/// Explicit fallible hinge frame: `None` for a zero/non-finite local axis
/// or a degenerate world projection instead of silently substituting a
/// default axis. Callers skip the angular correction on `None`.
fn try_hinge_frame(orientation: Quat, axis: Vec3) -> Option<(Vec3, Vec3, Vec3)> {
    if !axis.is_finite() || axis.length_squared() < DEGENERATE_EPS {
        return None;
    }
    let unit = crate::invariants::UnitVec3::normalize_checked(orientation * axis)?;
    let wa = unit.get();
    let (t1, t2) = crate::math::tangent_basis_unit(unit);
    if t1.length_squared() < DEGENERATE_EPS || t2.length_squared() < DEGENERATE_EPS {
        return None;
    }
    Some((wa, t1, t2))
}

impl SequentialImpulseEngine {
    /// Joint sub-solver (G5), run once per substep after the contact pass.
    /// Ball joint: 3 linear equality constraints along the world axes at the
    /// anchor points. Revolute: ball + 2 angular equality constraints along
    /// the axes perpendicular to the hinge (the hinge rotation itself is
    /// free). Both are warm-started from impulses accumulated last substep,
    /// exactly like the contact cache. Joints and contacts alternate at
    /// substep granularity (12 substeps ≈ 720 Hz), which converges well for
    /// chains; true per-iteration interleaving is left for a later refactor.
    /// Velocity stage of the joint solver: warm start from the accumulated
    /// impulses, then velocity iterations. Runs before positions move.
    /// `sub_dt` bounds the motor impulse (`max_torque * sub_dt`).
    pub(super) fn solve_joints_velocity(&mut self, sub_dt: f32) {
        if self.joints.is_empty() {
            return;
        }

        let Self {
            bodies,
            joints,
            asleep,
            velocity_iterations,
            ..
        } = self;

        for joint in joints.iter_mut() {
            let (a, b) = (joint.body_a.index(), joint.body_b.index());
            // Gears resolve four bodies and check sleep in their own pass.
            if matches!(joint.kind, JointKind::Gear { .. }) {
                continue;
            }
            // A fully sleeping jointed pair is frozen; island-coherent sleep
            // guarantees both members share the sleep state.
            if asleep[a] && asleep[b] {
                continue;
            }
            if !matches!(
                joint.kind,
                JointKind::Ball { .. } | JointKind::Revolute { .. } | JointKind::Prismatic { .. }
            ) {
                solve_new_joint_velocity(bodies, joint, a, b, *velocity_iterations, sub_dt);
                continue;
            }
            let (la, lb) = joint.local_anchors();
            let align_axes = alignment_axes(&joint.kind);
            let prism_axis_a = joint.prismatic_axes().map(|(axis_a, _)| axis_a);

            // --- Warm start: re-apply the accumulated impulses (G2b pattern).
            // Anchors are computed ONCE here and reused verbatim by the
            // iterations below (original behaviour).
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            joint_warm_start(bodies, joint, a, b, ra, rb, align_axes);

            // --- Velocity iterations.
            for _ in 0..*velocity_iterations {
                if let Some(axis_a) = prism_axis_a {
                    // Box2D point-to-line: constrain the two perpendicular
                    // directions, leave the slide axis free.
                    let wa = (bodies[a].orientation * axis_a).normalize_or(Vec3::Z);
                    let t1 = crate::math::tangent_basis(wa).0;
                    let t2 = wa.cross(t1).normalize_or_zero();
                    for t in [t1, t2] {
                        joint_prismatic_linear_iteration(bodies, joint, a, b, ra, rb, t);
                    }
                } else {
                    joint_linear_velocity_iteration(bodies, joint, a, b, ra, rb);
                }
                if let Some((axis_a, _)) = align_axes {
                    joint_angular_velocity_iteration(bodies, joint, a, b, axis_a);
                }
            }
            // --- Limit/motor drive on the free axis (revolute hinge or
            // prismatic slide). Motor first, then the limit wins past the
            // bounds (Box2D order); the motor pauses while a limit is
            // violated. The generalized servo override (if set) replaces
            // the spec motor; otherwise the spec motor converts into the
            // unified drive (velocity semantics, bit-identical).
            if prism_axis_a.is_some() {
                let (limit, motor) = joint.prismatic_drive();
                let servo = joint.servo;
                let eff = servo.or_else(|| motor.map(|m| m.as_general()));
                if limit.is_some() || eff.is_some() {
                    joint_prismatic_drive_velocity_iteration(
                        bodies, joint, a, b, ra, rb, limit, eff, sub_dt,
                    );
                }
            } else if let Some((axis_a, _)) = align_axes {
                let (limit, motor) = joint.drive();
                let servo = joint.servo;
                let eff = servo.or_else(|| motor.map(|m| m.as_general()));
                if limit.is_some() || eff.is_some() {
                    joint_drive_velocity_iteration(bodies, joint, a, b, axis_a, limit, eff, sub_dt);
                }
            }
        }
        // Gear pass (separate loop: gears read other joints while the
        // bodies are mutably borrowed — the two cannot mix in one loop).
        self.solve_gears_velocity(sub_dt);
    }

    /// Position stage of the joint solver (split impulse: positions only).
    /// Runs after `integrate_positions`, like Box3D's joint position pass.
    pub(super) fn solve_joints_position(&mut self) {
        let Self {
            bodies,
            joints,
            asleep,
            position_iterations,
            ..
        } = self;
        for joint in joints.iter_mut() {
            solve_single_joint_position(bodies, joint, asleep, *position_iterations);
        }
    }

    /// Gear velocity pass (separate loop — gears read the referenced joints
    /// while the bodies are mutably borrowed). One Baumgarte-stabilized
    /// velocity solve per substep, warm-started; no position pass (same
    /// standing as the velocity-only hinge/slide limits — a documented
    /// deviation from Box2D, which also solves gear positions).
    fn solve_gears_velocity(&mut self, sub_dt: f32) {
        const BETA: f32 = 0.2;
        const MAX_C: f32 = 0.5;
        for gi in 0..self.joints.len() {
            let (ja, jb, ratio, c0) = match &self.joints[gi].kind {
                JointKind::Gear {
                    joint_a,
                    joint_b,
                    ratio,
                } => (
                    *joint_a,
                    *joint_b,
                    *ratio,
                    self.joints[gi].reference_distance,
                ),
                _ => continue,
            };
            // Resolve + validate the referenced joints (removals rebuild the
            // table, but a stale index must go quiet, never panic).
            let (Some(ra), Some(rb)) = (self.joints.get(ja.index()), self.joints.get(jb.index()))
            else {
                continue;
            };
            let (Some(sa), Some(sb)) = (
                gear_side_data(&self.bodies, ra),
                gear_side_data(&self.bodies, rb),
            ) else {
                continue;
            };
            let raw = [sa.coord, sb.coord];
            let kinds = [sa.kind, sb.kind];
            let previous = self.joints[gi].gear_mem;
            let continuous = std::array::from_fn(|k| {
                crate::migration::gear_coordinate(
                    raw[k],
                    kinds[k],
                    previous.map(|(r, c)| (r[k], c[k])),
                )
            });
            self.joints[gi].gear_mem = Some((raw, continuous));
            // All four bodies asleep = frozen assembly.
            if self.asleep[sa.a] && self.asleep[sa.b] && self.asleep[sb.a] && self.asleep[sb.b] {
                continue;
            }
            // Warm start: re-apply the accumulated generalized impulse.
            let acc = self.joints[gi].acc_gear;
            if acc.abs() > DEGENERATE_EPS {
                gear_apply_delta(&mut self.bodies, &sa, acc);
                gear_apply_delta(&mut self.bodies, &sb, acc * ratio);
            }
            // Re-read the sides after the warm start (axes/anchors moved).
            let (Some(sa), Some(sb)) = (
                gear_side_data(&self.bodies, &self.joints[ja.index()]),
                gear_side_data(&self.bodies, &self.joints[jb.index()]),
            ) else {
                continue;
            };
            let c = (continuous[0] + ratio * continuous[1] - c0).clamp(-MAX_C, MAX_C);
            let k = sa.eff + ratio * ratio * sb.eff;
            if k < MIN_EFFECTIVE_MASS || sub_dt <= 0.0 {
                continue;
            }
            let dl = -((sa.rate + ratio * sb.rate) + BETA * c / sub_dt) / k;
            self.joints[gi].acc_gear += dl;
            gear_apply_delta(&mut self.bodies, &sa, dl);
            gear_apply_delta(&mut self.bodies, &sb, dl * ratio);
        }
    }
}

/// Axis-alignment equality axes of a joint with a distinguished direction
/// (revolute hinge or prismatic slide): the two axes must stay parallel,
/// enforced by 2 angular constraints. None for every other joint (fixed,
/// wheel and six-DOF locks run their own angular passes; ball, distance
/// and gear constrain no axes).
fn alignment_axes(kind: &JointKind) -> Option<(Vec3, Vec3)> {
    match kind {
        JointKind::Revolute {
            local_axis_a,
            local_axis_b,
            ..
        }
        | JointKind::Prismatic {
            local_axis_a,
            local_axis_b,
            ..
        } => Some((*local_axis_a, *local_axis_b)),
        _ => None,
    }
}

/// Warm start for one joint: re-apply the accumulated linear and angular
/// impulses from last substep (G2b pattern).
#[allow(clippy::needless_range_loop)]
fn joint_warm_start(
    bodies: &mut [RigidBody],
    joint: &Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    revolute_axes: Option<(Vec3, Vec3)>,
) {
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    for (k, dir) in AXES.iter().enumerate() {
        let l = joint.acc_lin[k];
        if l.abs() > DEGENERATE_EPS {
            apply_impulse(bodies, a, b, dir * l, ra, rb);
        }
    }
    if let Some((axis_a, _)) = revolute_axes {
        let Some((_, t1, t2)) = try_hinge_frame(bodies[a].orientation, axis_a) else {
            return;
        };
        for (k, t) in [t1, t2].iter().enumerate() {
            let l = joint.acc_ang[k];
            if l.abs() > DEGENERATE_EPS {
                apply_angular_impulse(bodies, a, b, t * l);
            }
        }
    }
}

/// One linear velocity iteration for one joint (3 world-axis equality
/// constraints at the anchor points). Equality constraint: no clamp, any sign
/// of impulse.
#[allow(clippy::needless_range_loop)]
fn joint_linear_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
) {
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    for (k, dir) in AXES.iter().enumerate() {
        let k_eff = effective_mass(bodies, a, b, *dir, ra, rb);
        if k_eff < MIN_EFFECTIVE_MASS {
            continue;
        }
        let vrel = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(*dir);
        let dl = -vrel / k_eff;
        joint.acc_lin[k] += dl;
        apply_impulse(bodies, a, b, dir * dl, ra, rb);
    }
}

/// One angular velocity iteration for a revolute joint (2 equality
/// constraints along the tangents of the hinge axis).
#[allow(clippy::needless_range_loop)]
fn joint_angular_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    axis_a: Vec3,
) {
    let Some((_, t1, t2)) = try_hinge_frame(bodies[a].orientation, axis_a) else {
        return;
    };
    for (k, t) in [t1, t2].iter().enumerate() {
        let (ba, bb) = (&bodies[a], &bodies[b]);
        let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, *t).dot(*t)
            + mul_inv_inertia(bb.inertia, bb.orientation, *t).dot(*t);
        if k_eff < MIN_EFFECTIVE_MASS {
            continue;
        }
        let wrel = (bb.angular_velocity - ba.angular_velocity).dot(*t);
        let dl = -wrel / k_eff;
        joint.acc_ang[k] += dl;
        apply_angular_impulse(bodies, a, b, t * dl);
    }
}

/// One linear velocity iteration for a prismatic joint along a single
/// perpendicular direction `t` (point-to-line, Box2D formulation).
/// Equality constraint: no clamp, any sign of impulse. The impulse is
/// accumulated into the joint's world-axis totals (frame-independent —
/// a linear impulse is a linear impulse whatever basis it was solved in),
/// so the shared ball-style warm start stays exact.
#[allow(clippy::needless_range_loop)]
fn joint_prismatic_linear_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    t: Vec3,
) {
    let k_eff = effective_mass(bodies, a, b, t, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let vrel = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(t);
    let dl = -vrel / k_eff;
    joint.acc_lin[0] += dl * t.x;
    joint.acc_lin[1] += dl * t.y;
    joint.acc_lin[2] += dl * t.z;
    apply_impulse(bodies, a, b, t * dl, ra, rb);
}

/// Slide-axis drive: generalized motor toward its velocity/position/servo
/// target, then the one-sided travel limit (Box2D order — the limit wins
/// past the bounds). Linear mirror of [`joint_drive_velocity_iteration`]:
/// same accumulator discipline (`acc_limit`), force clamp instead of
/// torque clamp. A [`MotorKind::Velocity`] motor reproduces the legacy
/// [`PrismaticMotor`] solve op-for-op; position/servo kinds add the shared
/// [`JointMotor::servo_impulse`] spring.
#[allow(clippy::too_many_arguments)]
fn joint_prismatic_drive_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    limit: Option<PrismaticLimit>,
    motor: Option<JointMotor>,
    sub_dt: f32,
) {
    const LINEAR_SLOP: f32 = 0.002;
    let wa = (bodies[a].orientation * joint.prismatic_axes().map(|(x, _)| x).unwrap_or(Vec3::Z))
        .normalize_or(Vec3::Z);
    let s =
        ((bodies[b].position + rb) - (bodies[a].position + ra)).dot(wa) - joint.reference_length;
    let k_eff = effective_mass(bodies, a, b, wa, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let v = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(wa);
    let violated = match limit {
        Some(lim) if s <= lim.min + LINEAR_SLOP => Some(true),
        Some(lim) if s >= lim.max - LINEAR_SLOP => Some(false),
        _ => None,
    };
    match violated {
        None => {
            joint.acc_limit = 0.0;
            if let Some(m) = motor
                && sub_dt > 0.0
                && m.max_force > 0.0
            {
                let dl = match m.kind {
                    MotorKind::Velocity => m.velocity_impulse(m.target_velocity - v, k_eff, sub_dt),
                    MotorKind::Position | MotorKind::Servo => {
                        m.servo_impulse(m.target_position - s, m.target_velocity - v, k_eff, sub_dt)
                    }
                };
                apply_impulse(bodies, a, b, wa * dl, ra, rb);
            }
        }
        // One-sided block: lower forbids v < 0 (accumulator >= 0), upper
        // forbids v > 0 (accumulator <= 0). The clamp self-corrects on side
        // flips by dumping the stale impulse in one step.
        Some(lower) => {
            let dl = -v / k_eff;
            let next = if lower {
                (joint.acc_limit + dl).max(0.0)
            } else {
                (joint.acc_limit + dl).min(0.0)
            };
            apply_impulse(bodies, a, b, wa * (next - joint.acc_limit), ra, rb);
            joint.acc_limit = next;
        }
    }
}
/// Hinge-axis drive: generalized motor toward its velocity/position/servo
/// target, then the one-sided travel limit (Box2D order — the limit wins
/// past the bounds). The motor pauses while a limit is violated and
/// resumes inside the window.
///
/// Limits are velocity-only (Box2D parity): no position correction, the
/// accumulated one-sided impulse plus a small slop holds the bound. Motor
/// needs no accumulator: the torque-clamped target solve converges in one
/// iteration. A [`MotorKind::Velocity`] motor reproduces the legacy
/// [`RevoluteMotor`] solve op-for-op; position/servo kinds add the shared
/// [`JointMotor::servo_impulse`] spring about the assembly twist.
///
/// Which travel bound (if any) the hinge violates: `Some(Lower)` vs
/// `Some(Upper)`, `None` = freely inside the window (or no limit).
/// Pure classifier: the impulse application lives in the drive iteration.
fn hinge_limit_state(angle: f32, limit: Option<RevoluteLimit>) -> Option<crate::flags::LimitSide> {
    use crate::flags::LimitSide::{Lower, Upper};
    const ANGULAR_SLOP: f32 = 0.005; // ~0.3 deg of bound penetration
    match limit {
        Some(lim) if angle <= lim.min + ANGULAR_SLOP => Some(Lower),
        Some(lim) if angle >= lim.max - ANGULAR_SLOP => Some(Upper),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn joint_drive_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    axis_a: Vec3,
    limit: Option<RevoluteLimit>,
    motor: Option<JointMotor>,
    sub_dt: f32,
) {
    let wa = (bodies[a].orientation * axis_a).normalize_or(Vec3::Z);
    let angle =
        hinge_twist(bodies[a].orientation, bodies[b].orientation, axis_a) - joint.reference_angle;
    let angle = (angle + PI).rem_euclid(TAU) - PI;
    let (ba, bb) = (&bodies[a], &bodies[b]);
    let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, wa).dot(wa)
        + mul_inv_inertia(bb.inertia, bb.orientation, wa).dot(wa);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let w = (bb.angular_velocity - ba.angular_velocity).dot(wa);
    match hinge_limit_state(angle, limit) {
        None => {
            joint.acc_limit = 0.0;
            if let Some(m) = motor
                && sub_dt > 0.0
                && m.max_force > 0.0
            {
                let dl = match m.kind {
                    MotorKind::Velocity => m.velocity_impulse(m.target_velocity - w, k_eff, sub_dt),
                    MotorKind::Position | MotorKind::Servo => {
                        let pos_err = (m.target_position - angle + PI).rem_euclid(TAU) - PI;
                        m.servo_impulse(pos_err, m.target_velocity - w, k_eff, sub_dt)
                    }
                };
                apply_angular_impulse(bodies, a, b, wa * dl);
            }
        }
        // One-sided block: lower forbids w < 0 (accumulator >= 0), upper
        // forbids w > 0 (accumulator <= 0). The clamp self-corrects on side
        // flips by dumping the stale impulse in one step.
        Some(side) => {
            let dl = -w / k_eff;
            let next = if side.is_lower() {
                (joint.acc_limit + dl).max(0.0)
            } else {
                (joint.acc_limit + dl).min(0.0)
            };
            apply_angular_impulse(bodies, a, b, wa * (next - joint.acc_limit));
            joint.acc_limit = next;
        }
    }
}

/// One Baumgarte-style linear position step along `dir` for the anchor
/// separation error `e` (clamped to MAX correction).
fn joint_linear_position_step(
    bodies: &mut [RigidBody],
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    raw_e: f32,
    dir: Vec3,
) {
    // Baumgarte-style, same β/cap policy as contacts.
    const BETA: f32 = 0.2;
    const MAX_LIN_CORRECTION: f32 = 0.25;
    let e = raw_e.clamp(-MAX_LIN_CORRECTION, MAX_LIN_CORRECTION);
    if e.abs() < POS_CORRECTION_EPS {
        return;
    }
    let k_eff = effective_mass(bodies, a, b, dir, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let lambda = -BETA * e / k_eff;
    apply_positional_impulse(bodies, a, b, dir * lambda, ra, rb);
}

/// Angular position correction for a revolute joint: align the two hinge
/// axes with an inertia-weighted split pseudo-rotation.
fn hinge_alignment_error_and_basis(
    qa: Quat,
    qb: Quat,
    axis_a: Vec3,
    axis_b: Vec3,
) -> (Vec3, [Vec3; 2]) {
    let wa = (qa * axis_a).normalize_or(Vec3::Z);
    let wb = (qb * axis_b).normalize_or(Vec3::Z);
    let e = wa.cross(wb);
    let t1 = crate::math::tangent_basis(wa).0;
    let t2 = wa.cross(t1).normalize_or_zero();
    (e, [t1, t2])
}

fn joint_angular_position_pass(
    bodies: &mut [RigidBody],
    a: usize,
    b: usize,
    axis_a: Vec3,
    axis_b: Vec3,
) {
    let (e, axes) = hinge_alignment_error_and_basis(
        bodies[a].orientation,
        bodies[b].orientation,
        axis_a,
        axis_b,
    );
    apply_angular_error_axes(bodies, (a, b), e, &axes);
}

/// Gear-compatible coordinate of one joint, measured from its assembly
/// reference: hinge twist (revolute) or slide separation (prismatic).
/// `None` for every other kind — gears only coordinate these two.
pub(super) fn joint_coordinate(bodies: &[RigidBody], joint: &Joint) -> Option<f32> {
    let (a, b) = (joint.body_a.index(), joint.body_b.index());
    match &joint.kind {
        JointKind::Revolute { local_axis_a, .. } => Some(
            hinge_twist(bodies[a].orientation, bodies[b].orientation, *local_axis_a)
                - joint.reference_angle,
        ),
        JointKind::Prismatic {
            local_anchor_a,
            local_anchor_b,
            local_axis_a,
            ..
        } => {
            let wa = (bodies[a].orientation * *local_axis_a).normalize_or(Vec3::Z);
            let ra = bodies[a].orientation * *local_anchor_a;
            let rb = bodies[b].orientation * *local_anchor_b;
            Some(
                ((bodies[b].position + rb) - (bodies[a].position + ra)).dot(wa)
                    - joint.reference_length,
            )
        }
        _ => None,
    }
}

/// Precomputed dynamics of one gear side: bodies, world axis, anchor levers,
/// coordinate, rate and effective mass. `kind` selects torque (revolute)
/// vs force (prismatic) application.
struct GearSideData {
    a: usize,
    b: usize,
    axis: Vec3,
    ra: Vec3,
    rb: Vec3,
    kind: crate::flags::CoordKind,
    coord: f32,
    rate: f32,
    eff: f32,
}

/// Dynamics of a gear-compatible joint side; `None` for other kinds or
/// degenerate (zero-mass) axes.
fn gear_side_data(bodies: &[RigidBody], joint: &Joint) -> Option<GearSideData> {
    let (a, b) = (joint.body_a.index(), joint.body_b.index());
    match &joint.kind {
        JointKind::Revolute { local_axis_a, .. } => {
            let wa = (bodies[a].orientation * *local_axis_a).normalize_or(Vec3::Z);
            let (ba, bb) = (&bodies[a], &bodies[b]);
            let eff = mul_inv_inertia(ba.inertia, ba.orientation, wa).dot(wa)
                + mul_inv_inertia(bb.inertia, bb.orientation, wa).dot(wa);
            Some(GearSideData {
                a,
                b,
                axis: wa,
                ra: Vec3::ZERO,
                rb: Vec3::ZERO,
                kind: crate::flags::CoordKind::Angular,
                coord: hinge_twist(ba.orientation, bb.orientation, *local_axis_a)
                    - joint.reference_angle,
                rate: (bb.angular_velocity - ba.angular_velocity).dot(wa),
                eff,
            })
        }
        JointKind::Prismatic {
            local_anchor_a,
            local_anchor_b,
            local_axis_a,
            ..
        } => {
            let wa = (bodies[a].orientation * *local_axis_a).normalize_or(Vec3::Z);
            let ra = bodies[a].orientation * *local_anchor_a;
            let rb = bodies[b].orientation * *local_anchor_b;
            let eff = effective_mass(bodies, a, b, wa, ra, rb);
            Some(GearSideData {
                a,
                b,
                axis: wa,
                ra,
                rb,
                kind: crate::flags::CoordKind::Linear,
                coord: ((bodies[b].position + rb) - (bodies[a].position + ra)).dot(wa)
                    - joint.reference_length,
                rate: (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(wa),
                eff,
            })
        }
        _ => None,
    }
}

/// Apply a generalized gear impulse: torque about the hinge axis
/// (revolute) or force along the slide axis (prismatic).
fn gear_apply_delta(bodies: &mut [RigidBody], side: &GearSideData, delta: f32) {
    if side.kind.is_angular() {
        apply_angular_impulse(bodies, side.a, side.b, side.axis * delta);
    } else {
        apply_impulse(bodies, side.a, side.b, side.axis * delta, side.ra, side.rb);
    }
}

/// One angular lock velocity iteration about explicit world axes
/// (fixed/wheel/six-DOF): kills relative spin about each axis (equality, no
/// clamp). `acc` slots align with `axes` — the caller keeps the same order
/// at warm start.
fn joint_angular_lock_velocity_iteration(
    bodies: &mut [RigidBody],
    acc: &mut [f32],
    a: usize,
    b: usize,
    axes: &[Vec3],
) {
    for (k, t) in axes.iter().enumerate() {
        let (ba, bb) = (&bodies[a], &bodies[b]);
        let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, *t).dot(*t)
            + mul_inv_inertia(bb.inertia, bb.orientation, *t).dot(*t);
        if k_eff < MIN_EFFECTIVE_MASS {
            continue;
        }
        let wrel = (bb.angular_velocity - ba.angular_velocity).dot(*t);
        let dl = -wrel / k_eff;
        if let Some(slot) = acc.get_mut(k) {
            *slot += dl;
        }
        apply_angular_impulse(bodies, a, b, t * dl);
    }
}

/// Warm start for an angular lock: re-apply the accumulated impulses about
/// the same axes, in the same order, as the iterations.
fn joint_angular_lock_warm_start(
    bodies: &mut [RigidBody],
    acc: &[f32],
    a: usize,
    b: usize,
    axes: &[Vec3],
) {
    for (k, t) in axes.iter().enumerate() {
        let l = acc.get(k).copied().unwrap_or(0.0);
        if l.abs() > DEGENERATE_EPS {
            apply_angular_impulse(bodies, a, b, t * l);
        }
    }
}

/// Angular lock position pass: drives the relative orientation back to the
/// assembly `reference`. The error is the axis-angle of
/// `(qa^-1 * qb) * reference^-1` in the world frame; each lock axis
/// corrects its own component (Baumgarte-style, same β/cap as the hinge
/// pass). `axes` selects the locked directions (all three = fixed joint).
fn apply_angular_positional_pair(bodies: &mut [RigidBody], a: usize, b: usize, da: Vec3, db: Vec3) {
    let (ma, mb) = super::math::pair_bodies_mut(bodies, a, b);
    apply_positional_rotation(ma, da);
    apply_positional_rotation(mb, db);
}

fn angular_axis_deltas(
    ba: &RigidBody,
    bb: &RigidBody,
    t: Vec3,
    raw_err: f32,
) -> Option<(Vec3, Vec3)> {
    const BETA: f32 = 0.2;
    const MAX_ANG_CORRECTION: f32 = 0.5;
    let err = raw_err.clamp(-MAX_ANG_CORRECTION, MAX_ANG_CORRECTION);
    if err.abs() < POS_CORRECTION_EPS {
        return None;
    }
    let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, t).dot(t)
        + mul_inv_inertia(bb.inertia, bb.orientation, t).dot(t);
    if k_eff < MIN_EFFECTIVE_MASS {
        return None;
    }
    let lambda = -BETA * err / k_eff;
    let da = mul_inv_inertia(ba.inertia, ba.orientation, t * -lambda);
    let db = mul_inv_inertia(bb.inertia, bb.orientation, t * lambda);
    Some((da, db))
}

fn apply_one_angular_error_axis(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    e: Vec3,
    t: Vec3,
) {
    if let Some((da, db)) = angular_axis_deltas(&bodies[a], &bodies[b], t, e.dot(t)) {
        apply_angular_positional_pair(bodies, a, b, da, db);
    }
}

fn apply_angular_error_axes(
    bodies: &mut [RigidBody],
    pair: (usize, usize),
    e: Vec3,
    axes: &[Vec3],
) {
    for &t in axes {
        apply_one_angular_error_axis(bodies, pair, e, t);
    }
}

fn joint_world_levers_and_error(
    bodies: &[RigidBody],
    (a, b): (usize, usize),
    (la, lb): (Vec3, Vec3),
) -> (Vec3, Vec3, Vec3) {
    let ra = bodies[a].orientation * la;
    let rb = bodies[b].orientation * lb;
    let c = (bodies[b].position + rb) - (bodies[a].position + ra);
    (ra, rb, c)
}

fn joint_linear_axes_position_pass(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    (ra, rb): (Vec3, Vec3),
    e: Vec3,
    dirs: &[Vec3],
) {
    for &dir in dirs {
        joint_linear_position_step(bodies, a, b, ra, rb, e.dot(dir), dir);
    }
}

fn prismatic_position_dirs(qa: Quat, axis_a: Vec3) -> [Vec3; 2] {
    let wa = (qa * axis_a).normalize_or(Vec3::Z);
    let t1 = crate::math::tangent_basis(wa).0;
    let t2 = wa.cross(t1).normalize_or_zero();
    [t1, t2]
}

fn solve_classic_linear_step(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    levers: (Vec3, Vec3),
    c: Vec3,
    prism_axis_a: Option<Vec3>,
) {
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    match prism_axis_a {
        Some(axis_a) => {
            let dirs = prismatic_position_dirs(bodies[a].orientation, axis_a);
            joint_linear_axes_position_pass(bodies, (a, b), levers, c, &dirs);
        }
        None => {
            joint_linear_axes_position_pass(bodies, (a, b), levers, c, &AXES);
        }
    }
}

fn solve_classic_angular_step(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    align_axes: Option<(Vec3, Vec3)>,
) {
    if let Some((axis_a, axis_b)) = align_axes {
        joint_angular_position_pass(bodies, a, b, axis_a, axis_b);
    }
}

fn solve_classic_joint_position_iter(
    bodies: &mut [RigidBody],
    pair: (usize, usize),
    anchors: (Vec3, Vec3),
    prism_axis_a: Option<Vec3>,
    align_axes: Option<(Vec3, Vec3)>,
) {
    let (ra, rb, c) = joint_world_levers_and_error(bodies, pair, anchors);
    solve_classic_linear_step(bodies, pair, (ra, rb), c, prism_axis_a);
    solve_classic_angular_step(bodies, pair, align_axes);
}

fn solve_classic_joint_position(
    bodies: &mut [RigidBody],
    joint: &Joint,
    pair: (usize, usize),
    iterations: u32,
) {
    let anchors = joint.local_anchors();
    let align_axes = alignment_axes(&joint.kind);
    let prism_axis_a = joint.prismatic_axes().map(|(axis_a, _)| axis_a);
    for _ in 0..iterations {
        solve_classic_joint_position_iter(bodies, pair, anchors, prism_axis_a, align_axes);
    }
}

enum JointPosDispatch {
    Skip,
    Classic(usize, usize),
    Extended(usize, usize),
}

fn classify_joint_position(joint: &Joint, asleep: &[bool]) -> JointPosDispatch {
    if matches!(joint.kind, JointKind::Gear { .. }) {
        return JointPosDispatch::Skip;
    }
    let (a, b) = (joint.body_a.index(), joint.body_b.index());
    if asleep[a] && asleep[b] {
        return JointPosDispatch::Skip;
    }
    if matches!(
        joint.kind,
        JointKind::Ball { .. } | JointKind::Revolute { .. } | JointKind::Prismatic { .. }
    ) {
        JointPosDispatch::Classic(a, b)
    } else {
        JointPosDispatch::Extended(a, b)
    }
}

fn solve_single_joint_position(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    asleep: &[bool],
    iterations: u32,
) {
    match classify_joint_position(joint, asleep) {
        JointPosDispatch::Skip => {}
        JointPosDispatch::Classic(a, b) => {
            solve_classic_joint_position(bodies, joint, (a, b), iterations);
        }
        JointPosDispatch::Extended(a, b) => {
            solve_new_joint_position(bodies, joint, a, b, iterations);
        }
    }
}

fn angular_lock_error_vec(qa: Quat, qb: Quat, reference: Quat) -> Option<Vec3> {
    let mut q_err = (qa.conjugate() * qb) * reference.conjugate();
    if q_err.w < 0.0 {
        q_err = -q_err;
    }
    let angle = 2.0 * q_err.xyz().length().atan2(q_err.w);
    if angle < POS_CORRECTION_EPS {
        return None;
    }
    Some((qa * q_err.xyz()).normalize_or(Vec3::X) * angle)
}

fn apply_angular_error_axes_opt(
    bodies: &mut [RigidBody],
    pair: (usize, usize),
    e_opt: Option<Vec3>,
    axes: &[Vec3],
) {
    if let Some(e) = e_opt {
        apply_angular_error_axes(bodies, pair, e, axes);
    }
}

fn joint_angular_lock_position_pass(
    bodies: &mut [RigidBody],
    a: usize,
    b: usize,
    reference: Quat,
    axes: &[Vec3],
) {
    let e_opt = angular_lock_error_vec(bodies[a].orientation, bodies[b].orientation, reference);
    apply_angular_error_axes_opt(bodies, (a, b), e_opt, axes);
}

/// Distance-rod velocity iteration: keeps the anchor separation rate at
/// zero along the anchor delta axis (rigid rod — Box2D `b2DistanceJoint`
/// with zero frequency/damping). Equality constraint, warm-started via
/// `acc_dist`.
fn joint_distance_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
) {
    let delta = (bodies[b].position + rb) - (bodies[a].position + ra);
    let len = delta.length();
    if len < MIN_SEGMENT_LENGTH {
        return;
    }
    let n = delta / len;
    let k_eff = effective_mass(bodies, a, b, n, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let vrel = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(n);
    let dl = -vrel / k_eff;
    joint.acc_dist += dl;
    apply_impulse(bodies, a, b, n * dl, ra, rb);
}

/// Rope velocity row (one-sided distance inequality): when stretched
/// (`len > max`), kills the separating anchor velocity with the
/// upper-bound clamp discipline (pulling impulse only — a slack or
/// approaching rope is never pushed). Slack zeroes the clamp memory;
/// there is no warm-start re-application (a stale pull would phantom-drag
/// a slack pair — the same reason hinge/slide limits keep clamp memory
/// instead of re-applying).
fn joint_rope_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    max_distance: f32,
) {
    let delta = (bodies[b].position + rb) - (bodies[a].position + ra);
    let len = delta.length();
    if len < MIN_SEGMENT_LENGTH || len <= max_distance {
        joint.acc_rope = 0.0;
        return;
    }
    let n = delta / len;
    let k_eff = effective_mass(bodies, a, b, n, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let vrel = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(n);
    // Upper-bound convention shared with the hinge/slide limits: the
    // pulling impulse is non-positive along +n (toward each other), the
    // clamp self-corrects when the stretch closes.
    let dl = -vrel / k_eff;
    let prev = joint.acc_rope;
    let next = (prev + dl).min(0.0);
    joint.acc_rope = next;
    apply_impulse(bodies, a, b, n * (next - prev), ra, rb);
}

/// Spring velocity row: the generalized [`JointMotor`] drive along the
/// anchor delta axis about the rest length (`target_position`), implicit
/// by default (the wheel-spring closed form — unconditionally stable) or
/// semi-explicit Euler ([`SpringIntegration::Explicit`], conditionally
/// stable). Stateless like the wheel spring (no accumulator that could
/// walk); the motor budget clamps both variants.
#[allow(clippy::too_many_arguments)]
fn joint_spring_velocity_iteration(
    bodies: &mut [RigidBody],
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    motor: JointMotor,
    integration: SpringIntegration,
    sub_dt: f32,
) {
    let delta = (bodies[b].position + rb) - (bodies[a].position + ra);
    let len = delta.length();
    if len < MIN_SEGMENT_LENGTH || sub_dt <= 0.0 {
        return;
    }
    let n = delta / len;
    let k_eff = effective_mass(bodies, a, b, n, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    // Stretch from rest (positive = over-extended) and its rate.
    let s = len - motor.target_position;
    let v = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(n);
    let (stiff, damp) = motor.pd_coefficients(k_eff);
    let cap = motor.max_force * sub_dt;
    let dl = match integration {
        SpringIntegration::Implicit => {
            let denom = 1.0 + sub_dt * (stiff * sub_dt + damp) * k_eff;
            if denom <= 0.0 {
                0.0
            } else {
                (sub_dt * (-stiff * s - (stiff * sub_dt + damp) * v) / denom).clamp(-cap, cap)
            }
        }
        SpringIntegration::Explicit => ((-(stiff * s + damp * v)) * sub_dt).clamp(-cap, cap),
    };
    apply_impulse(bodies, a, b, n * dl, ra, rb);
}

/// Free-motor velocity rows (Box3D `b3MotorJoint` spirit): 3 linear +
/// 3 angular COM-level rows driving the B-minus-A relative velocity toward
/// the spec targets. Limit-row discipline, not deadbeat: each axis
/// accumulates into the shared warm-start totals (`acc_lin`/`acc_ang`)
/// clamped to `±budget·sub_dt`, so a weak motor ramps gradually and
/// under-delivers against overload instead of snapping to the target.
/// Warm-started like the equality rows (the clamp self-corrects stale
/// accumulation in one step — at the target the residual correction
/// unwinds the holding impulse to exactly the load).
fn joint_motor_velocity_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    sub_dt: f32,
) {
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    let Some(drive) = joint.kind.motor_drive() else {
        return;
    };
    if sub_dt <= 0.0 {
        return;
    }
    for (k, dir) in AXES.iter().enumerate() {
        if drive.max_force > 0.0 {
            let k_eff = effective_mass(bodies, a, b, *dir, Vec3::ZERO, Vec3::ZERO);
            if k_eff >= MIN_EFFECTIVE_MASS {
                let vrel = (bodies[b].velocity - bodies[a].velocity).dot(*dir);
                let dl = -(vrel - drive.linear_target.dot(*dir)) / k_eff;
                let cap = drive.max_force * sub_dt;
                let next = (joint.acc_lin[k] + dl).clamp(-cap, cap);
                apply_impulse(
                    bodies,
                    a,
                    b,
                    dir * (next - joint.acc_lin[k]),
                    Vec3::ZERO,
                    Vec3::ZERO,
                );
                joint.acc_lin[k] = next;
            }
        }
        if drive.max_torque > 0.0 {
            let (ba, bb) = (&bodies[a], &bodies[b]);
            let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, *dir).dot(*dir)
                + mul_inv_inertia(bb.inertia, bb.orientation, *dir).dot(*dir);
            if k_eff >= MIN_EFFECTIVE_MASS {
                let wrel = (bb.angular_velocity - ba.angular_velocity).dot(*dir);
                let dl = -(wrel - drive.angular_target.dot(*dir)) / k_eff;
                let cap = drive.max_torque * sub_dt;
                let next = (joint.acc_ang[k] + dl).clamp(-cap, cap);
                apply_angular_impulse(bodies, a, b, dir * (next - joint.acc_ang[k]));
                joint.acc_ang[k] = next;
            }
        }
    }
}

/// Free-motor position pull (the `correction` share of the spec): a weak
/// PBD-style projection toward the assembly relative pose — inverse-mass
/// split translation plus inertia-weighted split rotation, scaled by
/// `correction` (clamped drift control, not a lock). Runs ONCE per
/// substep, not per position iteration: compounding it over the iteration
/// count would stiffen the pull into a pose hold. `correction == 0` is a
/// pure velocity drive and skips entirely (no pose memory). A static side
/// takes none of the correction; an all-infinite-mass pair skips (never
/// divides by dust).
fn motor_linear_correction_step(
    bodies: &mut [RigidBody],
    joint: &Joint,
    (a, b): (usize, usize),
    c: f32,
) {
    const MAX_LIN_CORRECTION: f32 = 0.25;
    let e = (bodies[b].position - bodies[a].position)
        - bodies[a].orientation * joint.reference_anchor_delta;
    let pull = e * c;
    if pull.length_squared() < POS_CORRECTION_EPS * POS_CORRECTION_EPS {
        return;
    }
    let len = pull.length();
    let pull = if len > MAX_LIN_CORRECTION {
        pull / len * MAX_LIN_CORRECTION
    } else {
        pull
    };
    let (ima, imb) = (bodies[a].inv_mass.max(0.0), bodies[b].inv_mass.max(0.0));
    let sum = ima + imb;
    if sum > 0.0 {
        let (lo, hi, swapped) = if a < b { (a, b, false) } else { (b, a, true) };
        let (head, tail) = bodies.split_at_mut(hi);
        let (ma, mb) = if swapped {
            (&mut tail[0], &mut head[lo])
        } else {
            (&mut head[lo], &mut tail[0])
        };
        ma.position += pull * (ima / sum);
        mb.position -= pull * (imb / sum);
    }
}

fn compute_motor_angular_deltas(
    ba: &RigidBody,
    bb: &RigidBody,
    reference: Quat,
    c: f32,
) -> Option<(Vec3, Vec3)> {
    const MAX_ANG_CORRECTION: f32 = 0.5;
    let raw = angular_lock_error_vec(ba.orientation, bb.orientation, reference)?;
    let scaled = raw * c;
    let len = scaled.length();
    let e = if len > MAX_ANG_CORRECTION {
        scaled / len * MAX_ANG_CORRECTION
    } else {
        scaled
    };
    let da = mul_inv_inertia(ba.inertia, ba.orientation, -e);
    let db = mul_inv_inertia(bb.inertia, bb.orientation, e);
    if da.length_squared() > 0.0 || db.length_squared() > 0.0 {
        Some((da, db))
    } else {
        None
    }
}

fn motor_correction_factor(joint: &Joint) -> Option<f32> {
    let c = joint.kind.motor_drive()?.correction.clamp(0.0, 1.0);
    (c > 0.0).then_some(c)
}

fn apply_motor_angular_correction(
    bodies: &mut [RigidBody],
    a: usize,
    b: usize,
    reference_quat: Quat,
    c: f32,
) {
    if let Some((da, db)) = compute_motor_angular_deltas(&bodies[a], &bodies[b], reference_quat, c)
    {
        apply_angular_positional_pair(bodies, a, b, da, db);
    }
}

fn joint_motor_position_correction(bodies: &mut [RigidBody], joint: &Joint, a: usize, b: usize) {
    let Some(c) = motor_correction_factor(joint) else {
        return;
    };
    motor_linear_correction_step(bodies, joint, (a, b), c);
    apply_motor_angular_correction(bodies, a, b, joint.reference_quat, c);
}

/// Wheel suspension spring (semi-implicit Euler in generalized
/// coordinates — a deliberate deviation from the Box2D gamma/bias
/// formulation, which goes unstable when the substep is small: its
/// accumulator eigenvalue is `1 - m·gamma` with
/// `m·gamma = 1/(2·zeta·omega·h + omega^2·h^2)`, so our 720 Hz substeps
/// diverge for any soft spring while Box2D's 60 Hz steps barely hold).
/// Inputs keep Box2D frequency/damping semantics
/// (`k = m·omega^2`, `c = 2·m·zeta·omega` on the reduced mass); the
/// denominator `1 + h·(k·h + c)·K` keeps the solve unconditionally stable
/// for any frequency at any substep count. Stateless (no accumulator —
/// nothing that can walk to infinity); runs once per substep with the
/// drives. Zero frequency locks the suspension rigidly (infinite
/// stiffness) instead of springing.
#[allow(clippy::too_many_arguments)]
fn joint_wheel_spring_iteration(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    suspension: WheelSuspension,
    sub_dt: f32,
) {
    let Some((axis_a, _, _, _)) = joint.wheel_drive() else {
        return;
    };
    let wa = (bodies[a].orientation * axis_a).normalize_or(Vec3::Z);
    let s =
        ((bodies[b].position + rb) - (bodies[a].position + ra)).dot(wa) - joint.reference_length;
    let k_eff = effective_mass(bodies, a, b, wa, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let v = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(wa);
    if suspension.frequency_hz <= 0.0 || sub_dt <= 0.0 {
        // Rigid suspension: plain equality along the slide axis.
        let dl = -v / k_eff;
        joint.acc_limit += dl;
        apply_impulse(bodies, a, b, wa * dl, ra, rb);
        return;
    }
    // Implicit spring about the rest length: J settles velocity AND
    // position together, solved in closed form (denominator >= 1 always).
    let m = 1.0 / k_eff;
    let omega = TAU * suspension.frequency_hz;
    let stiff = m * omega * omega;
    let damp = 2.0 * m * suspension.damping_ratio * omega;
    let denom = 1.0 + sub_dt * (stiff * sub_dt + damp) * k_eff;
    let dl = sub_dt * (-stiff * s - (stiff * sub_dt + damp) * v) / denom;
    apply_impulse(bodies, a, b, wa * dl, ra, rb);
}

/// One-sided six-DOF linear limit iteration along `dir`: blocks separation
/// past `[min, max]` (meters from the assembly pose, `sep` signed along
/// `dir`) with the Box2D one-sided clamp discipline. Accumulates into
/// `acc[slot]` (slots 0..3 = X/Y/Z).
#[allow(clippy::too_many_arguments)]
fn joint_sixdof_linear_limit_iteration(
    bodies: &mut [RigidBody],
    acc: &mut [f32],
    slot: usize,
    a: usize,
    b: usize,
    ra: Vec3,
    rb: Vec3,
    dir: Vec3,
    sep: f32,
    min: f32,
    max: f32,
) {
    const LINEAR_SLOP: f32 = 0.002;
    let k_eff = effective_mass(bodies, a, b, dir, ra, rb);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let v = (point_velocity(&bodies[b], rb) - point_velocity(&bodies[a], ra)).dot(dir);
    let violated = if sep <= min + LINEAR_SLOP {
        Some(true)
    } else if sep >= max - LINEAR_SLOP {
        Some(false)
    } else {
        None
    };
    // One-sided block: lower forbids v < 0 (accumulator >= 0), upper
    // forbids v > 0 (accumulator <= 0). Inside the window the accumulator
    // resets — same discipline as the hinge/slide drives.
    match violated {
        None => {
            if let Some(slot) = acc.get_mut(slot) {
                *slot = 0.0;
            }
        }
        Some(lower) => {
            let dl = -v / k_eff;
            let cur = acc.get(slot).copied().unwrap_or(0.0);
            let next = if lower {
                (cur + dl).max(0.0)
            } else {
                (cur + dl).min(0.0)
            };
            if let Some(slot) = acc.get_mut(slot) {
                *slot = next;
            }
            apply_impulse(bodies, a, b, dir * (next - cur), ra, rb);
        }
    }
}

/// One-sided six-DOF angular limit iteration about `dir` (world): blocks
/// twist past `[min, max]` (radians from the assembly twist `ref_twist`,
/// measured with [`hinge_twist`] about the matching local axis). Same
/// one-sided clamp discipline as the hinge drive; accumulates into
/// `acc[slot]` (slots 3..6 = X/Y/Z).
#[allow(clippy::too_many_arguments)]
fn joint_sixdof_angular_limit_iteration(
    bodies: &mut [RigidBody],
    acc: &mut [f32],
    slot: usize,
    a: usize,
    b: usize,
    dir: Vec3,
    angle: f32,
    ref_twist: f32,
    min: f32,
    max: f32,
) {
    const ANGULAR_SLOP: f32 = 0.005;
    let travel = angle - ref_twist;
    let (ba, bb) = (&bodies[a], &bodies[b]);
    let k_eff = mul_inv_inertia(ba.inertia, ba.orientation, dir).dot(dir)
        + mul_inv_inertia(bb.inertia, bb.orientation, dir).dot(dir);
    if k_eff < MIN_EFFECTIVE_MASS {
        return;
    }
    let w = (bb.angular_velocity - ba.angular_velocity).dot(dir);
    let violated = if travel <= min + ANGULAR_SLOP {
        Some(true)
    } else if travel >= max - ANGULAR_SLOP {
        Some(false)
    } else {
        None
    };
    match violated {
        None => {
            if let Some(slot) = acc.get_mut(slot) {
                *slot = 0.0;
            }
        }
        Some(lower) => {
            let dl = -w / k_eff;
            let cur = acc.get(slot).copied().unwrap_or(0.0);
            let next = if lower {
                (cur + dl).max(0.0)
            } else {
                (cur + dl).min(0.0)
            };
            if let Some(slot) = acc.get_mut(slot) {
                *slot = next;
            }
            apply_angular_impulse(bodies, a, b, dir * (next - cur));
        }
    }
}

/// Velocity stage for the fixed/distance/wheel/six-DOF joints (G5b).
/// Mirrors the legacy path discipline: warm start, equality iterations,
/// then the one-sided/spring/motor stage once per substep. Gears run in
/// [`SequentialImpulseEngine::solve_gears_velocity`] instead (separate loop).
#[allow(clippy::too_many_arguments)]
fn solve_new_joint_velocity(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    iterations: u32,
    sub_dt: f32,
) {
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    const FRAME: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    let (la, lb) = joint.local_anchors();
    match joint.kind {
        JointKind::Fixed { .. } => {
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            joint_warm_start(bodies, joint, a, b, ra, rb, None);
            joint_angular_lock_warm_start(bodies, &joint.acc_ang, a, b, &AXES);
            for _ in 0..iterations {
                joint_linear_velocity_iteration(bodies, joint, a, b, ra, rb);
                joint_angular_lock_velocity_iteration(bodies, &mut joint.acc_ang, a, b, &AXES);
            }
        }
        JointKind::Distance { .. } => {
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            // Warm start along the current rod axis.
            let delta = (bodies[b].position + rb) - (bodies[a].position + ra);
            if delta.length() >= MIN_SEGMENT_LENGTH && joint.acc_dist.abs() > DEGENERATE_EPS {
                let n = delta / delta.length();
                apply_impulse(bodies, a, b, n * joint.acc_dist, ra, rb);
            }
            for _ in 0..iterations {
                joint_distance_velocity_iteration(bodies, joint, a, b, ra, rb);
            }
        }
        JointKind::Rope { max_distance, .. } => {
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            // No warm-start re-application (one-sided clamp memory only —
            // see `joint_rope_velocity_iteration`).
            for _ in 0..iterations {
                joint_rope_velocity_iteration(bodies, joint, a, b, ra, rb, max_distance);
            }
        }
        JointKind::Spring {
            motor, integration, ..
        } => {
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            // Stateless spring (no accumulator): one drive per substep.
            joint_spring_velocity_iteration(bodies, a, b, ra, rb, motor, integration, sub_dt);
        }
        JointKind::Motor { .. } => {
            // Free 6-DOF drive at the centers of mass (no anchors, no
            // levers): warm-start the accumulated budget-clamped impulse,
            // then iterate the 6 rows.
            const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
            for (k, dir) in AXES.iter().enumerate() {
                let l = joint.acc_lin[k];
                if l.abs() > DEGENERATE_EPS {
                    apply_impulse(bodies, a, b, dir * l, Vec3::ZERO, Vec3::ZERO);
                }
                let t = joint.acc_ang[k];
                if t.abs() > DEGENERATE_EPS {
                    apply_angular_impulse(bodies, a, b, dir * t);
                }
            }
            for _ in 0..iterations {
                joint_motor_velocity_iteration(bodies, joint, a, b, sub_dt);
            }
        }
        JointKind::Wheel { .. } => {
            let Some((susp_a, axle_a, suspension, motor)) = joint.wheel_drive() else {
                return;
            };
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            let qa = bodies[a].orientation;
            let ws = (qa * susp_a).normalize_or(Vec3::Y);
            let wx = (qa * axle_a).normalize_or(Vec3::Z);
            let third = ws.cross(wx).normalize_or(crate::math::tangent_basis(ws).0);
            let lock = [ws, third];
            joint_warm_start(bodies, joint, a, b, ra, rb, None);
            joint_angular_lock_warm_start(bodies, &joint.acc_ang, a, b, &lock);
            // Warm-start the spring along the current suspension axis.
            if joint.acc_limit.abs() > DEGENERATE_EPS {
                apply_impulse(bodies, a, b, ws * joint.acc_limit, ra, rb);
            }
            for _ in 0..iterations {
                let t1 = crate::math::tangent_basis(ws).0;
                let t2 = ws.cross(t1).normalize_or_zero();
                for t in [t1, t2] {
                    joint_prismatic_linear_iteration(bodies, joint, a, b, ra, rb, t);
                }
                joint_angular_lock_velocity_iteration(bodies, &mut joint.acc_ang, a, b, &lock);
            }
            joint_wheel_spring_iteration(bodies, joint, a, b, ra, rb, suspension, sub_dt);
            // Wheel spin is the revolute special case: the spec motor
            // converts into the unified drive, overridden by a servo.
            let eff = joint.servo.or_else(|| motor.map(|m| m.as_general()));
            if eff.is_some() {
                joint_drive_velocity_iteration(bodies, joint, a, b, axle_a, None, eff, sub_dt);
            }
        }
        JointKind::SixDof { .. } => {
            let Some((linear, angular)) = joint.sixdof_config() else {
                return;
            };
            let ra = bodies[a].orientation * la;
            let rb = bodies[b].orientation * lb;
            let qa = bodies[a].orientation;
            let qb = bodies[b].orientation;
            // Locked linear axes accumulate into the shared world totals
            // (frame-independent, like the prismatic perp basis).
            joint_warm_start(bodies, joint, a, b, ra, rb, None);
            // Locked angular axes, X/Y/Z order, slots aligned 1:1.
            let mut lock = [Vec3::ZERO; FRAME.len()];
            let mut n_lock = 0;
            for (i, e) in FRAME.iter().enumerate() {
                if angular[i] == AxisConfig::Locked {
                    lock[n_lock] = (qa * *e).normalize_or(*e);
                    n_lock += 1;
                }
            }
            joint_angular_lock_warm_start(bodies, &joint.acc_ang, a, b, &lock[..n_lock]);
            for _ in 0..iterations {
                for (i, e) in FRAME.iter().enumerate() {
                    if linear[i] == AxisConfig::Locked {
                        let dir = (qa * *e).normalize_or(*e);
                        joint_prismatic_linear_iteration(bodies, joint, a, b, ra, rb, dir);
                    }
                }
                joint_angular_lock_velocity_iteration(
                    bodies,
                    &mut joint.acc_ang,
                    a,
                    b,
                    &lock[..n_lock],
                );
            }
            // One-sided limits, once per substep (velocity-only parity).
            let delta = (bodies[b].position + rb) - (bodies[a].position + ra);
            for (i, e) in FRAME.iter().enumerate() {
                let dir = (qa * *e).normalize_or(*e);
                if let AxisConfig::Limited { min, max } = linear[i] {
                    joint_sixdof_linear_limit_iteration(
                        bodies,
                        &mut joint.acc_6dof,
                        i,
                        a,
                        b,
                        ra,
                        rb,
                        dir,
                        delta.dot(dir) - joint.reference_anchor_delta.dot(*e),
                        min,
                        max,
                    );
                }
                if let AxisConfig::Limited { min, max } = angular[i] {
                    joint_sixdof_angular_limit_iteration(
                        bodies,
                        &mut joint.acc_6dof,
                        LINEAR_DOF_COUNT + i,
                        a,
                        b,
                        dir,
                        hinge_twist(qa, qb, *e),
                        quat_twist(joint.reference_quat, *e),
                        min,
                        max,
                    );
                }
            }
        }
        // Legacy kinds and gears never reach here (dispatched by the caller).
        JointKind::Ball { .. }
        | JointKind::Revolute { .. }
        | JointKind::Prismatic { .. }
        | JointKind::Gear { .. } => {}
    }
}

/// Position stage for the fixed/distance/rope/wheel/six-DOF joints (split
/// impulse, positions only). Locked axes get Baumgarte steps; limited axes
/// and gears are velocity-only (same standing as the hinge/slide limits).
fn joint_anchor_offset_error(
    bodies: &[RigidBody],
    a: usize,
    c: Vec3,
    ref_anchor_delta: Vec3,
) -> Vec3 {
    c - bodies[a].orientation * ref_anchor_delta
}

fn solve_fixed_joint_position_iter(
    bodies: &mut [RigidBody],
    joint: &Joint,
    (a, b): (usize, usize),
    anchors: (Vec3, Vec3),
) {
    const AXES: [Vec3; SPATIAL_AXES] = [Vec3::X, Vec3::Y, Vec3::Z];
    let (ra, rb, c) = joint_world_levers_and_error(bodies, (a, b), anchors);
    let e = joint_anchor_offset_error(bodies, a, c, joint.reference_anchor_delta);
    joint_linear_axes_position_pass(bodies, (a, b), (ra, rb), e, &AXES);
    joint_angular_lock_position_pass(bodies, a, b, joint.reference_quat, &AXES);
}

fn solve_fixed_joint_position(
    bodies: &mut [RigidBody],
    joint: &Joint,
    pair: (usize, usize),
    iterations: u32,
) {
    let anchors = joint.local_anchors();
    for _ in 0..iterations {
        solve_fixed_joint_position_iter(bodies, joint, pair, anchors);
    }
}

fn distance_step_args(
    bodies: &[RigidBody],
    (a, b): (usize, usize),
    anchors: (Vec3, Vec3),
    target_dist: f32,
    one_sided: bool,
) -> Option<(Vec3, Vec3, f32, Vec3)> {
    let (ra, rb, delta) = joint_world_levers_and_error(bodies, (a, b), anchors);
    let len = delta.length();
    if len < MIN_SEGMENT_LENGTH || (one_sided && len <= target_dist) {
        return None;
    }
    Some((ra, rb, len - target_dist, delta / len))
}

fn solve_distance_or_rope_position(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    anchors: (Vec3, Vec3),
    (target_dist, one_sided): (f32, bool),
    iterations: u32,
) {
    for _ in 0..iterations {
        if let Some((ra, rb, err, dir)) =
            distance_step_args(bodies, (a, b), anchors, target_dist, one_sided)
        {
            joint_linear_position_step(bodies, a, b, ra, rb, err, dir);
        }
    }
}

fn wheel_position_frames(qa: Quat, susp_a: Vec3, axle_a: Vec3) -> ([Vec3; 2], [Vec3; 2]) {
    let ws = (qa * susp_a).normalize_or(Vec3::Y);
    let wx = (qa * axle_a).normalize_or(Vec3::Z);
    let t1 = crate::math::tangent_basis(ws).0;
    let t2 = ws.cross(t1).normalize_or_zero();
    let third = ws.cross(wx).normalize_or(t1);
    ([t1, t2], [ws, third])
}

fn solve_wheel_joint_position_iter(
    bodies: &mut [RigidBody],
    joint: &Joint,
    (a, b): (usize, usize),
    anchors: (Vec3, Vec3),
    (susp_a, axle_a): (Vec3, Vec3),
) {
    let (ra, rb, c) = joint_world_levers_and_error(bodies, (a, b), anchors);
    let e = joint_anchor_offset_error(bodies, a, c, joint.reference_anchor_delta);
    let (lin_dirs, lock) = wheel_position_frames(bodies[a].orientation, susp_a, axle_a);
    joint_linear_axes_position_pass(bodies, (a, b), (ra, rb), e, &lin_dirs);
    joint_angular_lock_position_pass(bodies, a, b, joint.reference_quat, &lock);
}

fn solve_wheel_joint_position(
    bodies: &mut [RigidBody],
    joint: &Joint,
    pair: (usize, usize),
    iterations: u32,
) {
    let Some((susp_a, axle_a, _, _)) = joint.wheel_drive() else {
        return;
    };
    let anchors = joint.local_anchors();
    for _ in 0..iterations {
        solve_wheel_joint_position_iter(bodies, joint, pair, anchors, (susp_a, axle_a));
    }
}

const SPATIAL_AXES: usize = 3;

fn collect_locked_world_axes(
    qa: Quat,
    config: &[AxisConfig; SPATIAL_AXES],
) -> ([Vec3; SPATIAL_AXES], usize) {
    const FRAME: [Vec3; SPATIAL_AXES] = [Vec3::X, Vec3::Y, Vec3::Z];
    let mut dirs = [Vec3::ZERO; SPATIAL_AXES];
    let mut count = 0;
    for (i, &axis) in FRAME.iter().enumerate() {
        if config[i] == AxisConfig::Locked {
            dirs[count] = (qa * axis).normalize_or(axis);
            count += 1;
        }
    }
    (dirs, count)
}

fn sixdof_swing_pair(ref_quat: Quat, k: usize) -> (Vec3, Vec3) {
    const FRAME: [Vec3; SPATIAL_AXES] = [Vec3::X, Vec3::Y, Vec3::Z];
    (FRAME[k], ref_quat.conjugate() * FRAME[k])
}

fn maybe_sixdof_angular_lock(
    bodies: &mut [RigidBody],
    (a, b): (usize, usize),
    ref_quat: Quat,
    lock: &[Vec3],
) {
    if !lock.is_empty() {
        joint_angular_lock_position_pass(bodies, a, b, ref_quat, lock);
    }
}

fn solve_sixdof_angular_step(
    bodies: &mut [RigidBody],
    joint: &Joint,
    (a, b): (usize, usize),
    angular: &[AxisConfig; SPATIAL_AXES],
) {
    if let Some(k) = crate::joint::sixdof_swing_axis(angular) {
        let (axis_a, axis_b) = sixdof_swing_pair(joint.reference_quat, k);
        joint_angular_position_pass(bodies, a, b, axis_a, axis_b);
        return;
    }
    let (lock, n_lock) = collect_locked_world_axes(bodies[a].orientation, angular);
    maybe_sixdof_angular_lock(bodies, (a, b), joint.reference_quat, &lock[..n_lock]);
}

fn solve_sixdof_joint_position_iter(
    bodies: &mut [RigidBody],
    joint: &Joint,
    (a, b): (usize, usize),
    anchors: (Vec3, Vec3),
    (linear, angular): (&[AxisConfig; SPATIAL_AXES], &[AxisConfig; SPATIAL_AXES]),
) {
    let (ra, rb, c) = joint_world_levers_and_error(bodies, (a, b), anchors);
    let e = joint_anchor_offset_error(bodies, a, c, joint.reference_anchor_delta);
    let (lin_dirs, n_lin) = collect_locked_world_axes(bodies[a].orientation, linear);
    joint_linear_axes_position_pass(bodies, (a, b), (ra, rb), e, &lin_dirs[..n_lin]);
    solve_sixdof_angular_step(bodies, joint, (a, b), angular);
}

fn solve_sixdof_joint_position(
    bodies: &mut [RigidBody],
    joint: &Joint,
    pair: (usize, usize),
    iterations: u32,
) {
    let Some((linear, angular)) = joint.sixdof_config() else {
        return;
    };
    let anchors = joint.local_anchors();
    for _ in 0..iterations {
        solve_sixdof_joint_position_iter(bodies, joint, pair, anchors, (&linear, &angular));
    }
}

fn solve_new_joint_position(
    bodies: &mut [RigidBody],
    joint: &mut Joint,
    a: usize,
    b: usize,
    iterations: u32,
) {
    let anchors = joint.local_anchors();
    match joint.kind {
        JointKind::Fixed { .. } => solve_fixed_joint_position(bodies, joint, (a, b), iterations),
        JointKind::Distance { .. } => solve_distance_or_rope_position(
            bodies,
            (a, b),
            anchors,
            (joint.reference_distance, false),
            iterations,
        ),
        JointKind::Rope { max_distance, .. } => solve_distance_or_rope_position(
            bodies,
            (a, b),
            anchors,
            (max_distance, true),
            iterations,
        ),
        JointKind::Wheel { .. } => solve_wheel_joint_position(bodies, joint, (a, b), iterations),
        JointKind::SixDof { .. } => solve_sixdof_joint_position(bodies, joint, (a, b), iterations),
        JointKind::Motor { .. } => joint_motor_position_correction(bodies, joint, a, b),
        JointKind::Spring { .. }
        | JointKind::Ball { .. }
        | JointKind::Revolute { .. }
        | JointKind::Prismatic { .. }
        | JointKind::Gear { .. } => {}
    }
}
