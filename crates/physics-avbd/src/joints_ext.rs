//! Joint rows, gear/motor bookkeeping and dual updates for the AVBD engine.
//!
//! Owns the joint-coordinate, gear-memory, motor-impulse and limit helpers plus
//! the [`AvbdEngine::dual_update`] sweep over pairs and joints. Split out of
//! `rows` so both files stay under the complexity gate; moved verbatim from
//! `avbd.rs` (phase 3).

use super::rows::{
    eff_inv_mass, friction_frame, inverse_symmetric, limit_state, mat3_vec, quat_diff_vec,
    regularized_limit, sixdof_ang_error, warm_limit_state, world_inertia, wrap_pi,
};
use super::*;
use ornis_physics_core::joint::{hinge_twist, quat_twist};

/// Numerical zero for motor effective-mass guards: hinge/slide rows with `k` below this are skipped as degenerate (infinite mass ratio from static pairings or collapsed axes), so the deadbeat servo never divides by dust inertia.
/// Repeated per motor kind (revolute/prismatic/wheel) with one shared meaning.
const MIN_EFFECTIVE_MASS: f32 = 1e-9;

impl AvbdEngine {
    /// Step-start normal violation of a point (gap + margin).
    pub(super) fn gap_c0(&self, pi: usize, qi: usize) -> f32 {
        let p = &self.pairs[pi];
        let pt = &p.points[qi];
        let a = &self.bodies[p.a];
        let b = &self.bodies[p.b];
        if matches!(a.shape, Shape::Sphere { .. }) || matches!(b.shape, Shape::Sphere { .. }) {
            return p.gap + MARGIN;
        }
        let pa = self.pos0[p.a] + self.rot0[p.a] * pt.ra;
        let pb = self.pos0[p.b] + self.rot0[p.b] * pt.rb;
        p.n.dot(pa - pb) + MARGIN
    }

    /// Gear-compatible coordinate of an AVBD joint, measured from its
    /// assembly reference (mirrors the builtin `joint_coordinate`):
    /// revolute twist minus `ref_val`, prismatic slide minus `ref_val`.
    /// `None` for every other kind.
    pub(super) fn joint_coordinate(j: &AvbdJoint, a: &RigidBody, b: &RigidBody) -> Option<f32> {
        match j.kind {
            AvbdJointKind::Revolute => {
                Some(hinge_twist(a.orientation, b.orientation, j.ax_a) - j.ref_val)
            }
            AvbdJointKind::Prismatic => {
                let wa = (a.orientation * j.ax_a).normalize_or(Vec3::Z);
                let pa = a.position + a.orientation * j.la;
                let pb = b.position + b.orientation * j.lb;
                Some((pb - pa).dot(wa) - j.ref_val)
            }
            _ => None,
        }
    }

    /// Refresh gear angle memory once per step (see `gear_mem`): store the
    /// current raw side coordinates so `gear_sides` can unwrap continuity
    /// across PI crossings for the whole step.
    ///
    /// Called at the end of a CPU step (and after a post-solver pose
    /// projection on a device step) so the stored phase is the next step's
    /// step-start reference; a device step updates the same pair in the packed
    /// scene with `cs_main_scene_gear_phase` and applies it on readback.
    pub(super) fn update_gear_mem(&mut self) {
        for gi in 0..self.joints.len() {
            self.update_one_gear_mem(gi);
        }
    }

    /// Initialize phase memory for gears that have none yet (first step or a
    /// gear added between steps), leaving already-refreshed memory untouched.
    pub(super) fn init_missing_gear_mem(&mut self) {
        for gi in 0..self.joints.len() {
            if matches!(self.joints[gi].kind, AvbdJointKind::Gear)
                && self.joints[gi].gear_mem.is_none()
            {
                self.update_one_gear_mem(gi);
            }
        }
    }

    fn update_one_gear_mem(&mut self, gi: usize) {
        if !matches!(self.joints[gi].kind, AvbdJointKind::Gear) {
            return;
        }
        let gb = self.joints[gi].gb;
        let (Some((raw0, ang0)), Some((raw1, ang1))) = (
            self.read_gear_side_raw(gb[0]),
            self.read_gear_side_raw(gb[1]),
        ) else {
            return;
        };
        let prev = self.joints[gi].gear_mem;
        self.joints[gi].gear_mem = Some(advance_gear_mem(prev, [raw0, raw1], [ang0, ang1]));
    }

    fn read_gear_side_raw(&self, gb: usize) -> Option<(f32, bool)> {
        let r = self.joints.get(gb)?;
        let raw = Self::joint_coordinate(r, &self.bodies[r.a], &self.bodies[r.b])?;
        Some((raw, matches!(r.kind, AvbdJointKind::Revolute)))
    }

    /// Live dynamics of both gear sides for a gear joint (`None` on stale
    /// references or non-hinge/slide kinds — gears go quiet, never panic,
    /// like the builtin validation).
    pub(super) fn gear_sides(&self, j: &AvbdJoint) -> Option<(GearSide, GearSide)> {
        Some((self.build_gear_side(j, 0)?, self.build_gear_side(j, 1)?))
    }

    fn build_gear_side(&self, j: &AvbdJoint, k: usize) -> Option<GearSide> {
        let r = self.joints.get(j.gb[k])?;
        let (ba, bb) = (&self.bodies[r.a], &self.bodies[r.b]);
        let raw = Self::joint_coordinate(r, ba, bb)?;
        let unwrapped = unwrap_gear_coord(r.kind, raw, j.gear_mem, k);
        make_gear_side(r, ba, bb, unwrapped)
    }
    /// (measured: 6 m/s catch → 70 m teleport, then a slow reel-in).
    pub(super) fn rope_impulse(&mut self) {
        for ji in 0..self.joints.len() {
            if self.joints[ji].kind != AvbdJointKind::Rope {
                continue;
            }
            let (a, b, la, lb, max) = {
                let j = &self.joints[ji];
                (j.a, j.b, j.la, j.lb, j.ref_val)
            };
            let (pa, pb) = (
                self.bodies[a].position + self.bodies[a].orientation * la,
                self.bodies[b].position + self.bodies[b].orientation * lb,
            );
            let delta = pb - pa;
            let len = delta.length();
            // Validation guarantees `max > 0`, so a stretched rope has a
            // safe divide (no separate segment floor needed).
            if len <= max {
                continue;
            }
            let n = delta / len;
            let (ra, rb) = (pa - self.bodies[a].position, pb - self.bodies[b].position);
            let ka = eff_inv_mass(&self.bodies[a]);
            let kb = eff_inv_mass(&self.bodies[b]);
            let ta = ra.cross(n);
            let tb = rb.cross(n);
            let k = ka + kb + self.ang_inv_wa(a, ta).dot(ta) + self.ang_inv_wa(b, tb).dot(tb);
            if k < MIN_EFFECTIVE_MASS {
                continue;
            }
            let va = self.bodies[a].velocity + self.bodies[a].angular_velocity.cross(ra);
            let vb = self.bodies[b].velocity + self.bodies[b].angular_velocity.cross(rb);
            let vsep = (vb - va).dot(n);
            if vsep <= 0.0 {
                continue;
            }
            let dj = -vsep / k;
            if self.solvable(a) {
                let ia = self.ang_inv_wa(a, ta);
                self.bodies[a].velocity -= n * (dj * ka);
                self.bodies[a].angular_velocity -= ia * dj;
            }
            if self.solvable(b) {
                let ib = self.ang_inv_wa(b, tb);
                self.bodies[b].velocity += n * (dj * kb);
                self.bodies[b].angular_velocity += ib * dj;
            }
        }
    }

    /// Deadbeat motor impulses (official impulse semantics): the exact
    /// clamped velocity step through the pair effective mass, applied to
    /// the velocity fields BEFORE warmstart so the sweep integrates them
    /// jointly with the joint rows. (A post-solve position nudge was tried
    /// and reverted: the ball rows read it as anchor violation and undo
    /// half the spin every step.) Runs once per step; motors need no
    /// iteration and no dual state. Pauses while a limit is violated
    /// (Box2D order).
    ///
    /// The drive is the unified [`ornis_physics_core::joint::JointMotor`] equation: the
    /// servo override (if set) replaces the spec motor, otherwise the spec
    /// velocity motor converts into it (bit-identical deadbeat). Position
    /// and servo kinds add the shared [`ornis_physics_core::joint::JointMotor::servo_impulse`]
    /// spring about the assembly reference.
    pub(super) fn motor_impulse(&mut self) {
        for ji in 0..self.joints.len() {
            // Free motors carry their drive inline in the spec (no
            // servo/mot slots): branch before the override gate below.
            if self.joints[ji].kind == AvbdJointKind::Motor {
                self.free_motor_impulse(ji);
                continue;
            }
            let (kind, eff) = {
                let j = &self.joints[ji];
                let eff = j.servo.or_else(|| {
                    j.mot
                        .map(|[target, max]| ornis_physics_core::joint::JointMotor {
                            kind: ornis_physics_core::joint::MotorKind::Velocity,
                            target_position: 0.0,
                            target_velocity: target,
                            stiffness: 0.0,
                            damping: 0.0,
                            max_force: max,
                            model: ornis_physics_core::joint::MotorModel::default(),
                        })
                });
                (j.kind, eff)
            };
            let Some(m) = eff else { continue };
            if m.max_force <= 0.0 || self.joint_limit_violated(ji) {
                continue;
            }
            let (a, b) = {
                let j = &self.joints[ji];
                (j.a, j.b)
            };
            match kind {
                AvbdJointKind::Revolute => {
                    let wa =
                        (self.bodies[a].orientation * self.joints[ji].ax_a).normalize_or(Vec3::Z);
                    let w =
                        (self.bodies[b].angular_velocity - self.bodies[a].angular_velocity).dot(wa);
                    let ia = self.ang_inv_wa(a, wa);
                    let ib = self.ang_inv_wa(b, wa);
                    let k = ia.dot(wa) + ib.dot(wa);
                    if k < MIN_EFFECTIVE_MASS {
                        continue;
                    }
                    let dj = match m.kind {
                        ornis_physics_core::joint::MotorKind::Velocity => {
                            m.velocity_impulse(m.target_velocity - w, k, DT_STEP)
                        }
                        ornis_physics_core::joint::MotorKind::Position
                        | ornis_physics_core::joint::MotorKind::Servo => {
                            let angle = wrap_pi(
                                hinge_twist(
                                    self.bodies[a].orientation,
                                    self.bodies[b].orientation,
                                    self.joints[ji].ax_a,
                                ) - self.joints[ji].ref_val,
                            );
                            let pos_err = wrap_pi(m.target_position - angle);
                            m.servo_impulse(pos_err, m.target_velocity - w, k, DT_STEP)
                        }
                    };
                    if self.solvable(a) {
                        self.bodies[a].angular_velocity += -dj * ia;
                    }
                    if self.solvable(b) {
                        self.bodies[b].angular_velocity += dj * ib;
                    }
                }
                AvbdJointKind::Prismatic => {
                    let wa =
                        (self.bodies[a].orientation * self.joints[ji].ax_a).normalize_or(Vec3::Z);
                    let v = (self.bodies[b].velocity - self.bodies[a].velocity).dot(wa);
                    let ka = eff_inv_mass(&self.bodies[a]);
                    let kb = eff_inv_mass(&self.bodies[b]);
                    let k = ka + kb;
                    if k < MIN_EFFECTIVE_MASS {
                        continue;
                    }
                    let dj = match m.kind {
                        ornis_physics_core::joint::MotorKind::Velocity => {
                            m.velocity_impulse(m.target_velocity - v, k, DT_STEP)
                        }
                        ornis_physics_core::joint::MotorKind::Position
                        | ornis_physics_core::joint::MotorKind::Servo => {
                            let j = &self.joints[ji];
                            let pa = self.bodies[a].position + self.bodies[a].orientation * j.la;
                            let pb = self.bodies[b].position + self.bodies[b].orientation * j.lb;
                            let s = (pb - pa).dot(wa) - j.ref_val;
                            m.servo_impulse(
                                m.target_position - s,
                                m.target_velocity - v,
                                k,
                                DT_STEP,
                            )
                        }
                    };
                    if self.solvable(a) {
                        self.bodies[a].velocity += -dj * ka * wa;
                    }
                    if self.solvable(b) {
                        self.bodies[b].velocity += dj * kb * wa;
                    }
                }
                AvbdJointKind::Wheel => {
                    // Deadbeat spin about the axle (same pattern as the
                    // hinge motor, keyed on `bx`).
                    let wa =
                        (self.bodies[a].orientation * self.joints[ji].bx_a).normalize_or(Vec3::Z);
                    let w =
                        (self.bodies[b].angular_velocity - self.bodies[a].angular_velocity).dot(wa);
                    let ia = self.ang_inv_wa(a, wa);
                    let ib = self.ang_inv_wa(b, wa);
                    let k = ia.dot(wa) + ib.dot(wa);
                    if k < MIN_EFFECTIVE_MASS {
                        continue;
                    }
                    let dj = match m.kind {
                        ornis_physics_core::joint::MotorKind::Velocity => {
                            m.velocity_impulse(m.target_velocity - w, k, DT_STEP)
                        }
                        ornis_physics_core::joint::MotorKind::Position
                        | ornis_physics_core::joint::MotorKind::Servo => {
                            let angle = wrap_pi(
                                hinge_twist(
                                    self.bodies[a].orientation,
                                    self.bodies[b].orientation,
                                    self.joints[ji].bx_a,
                                ) - self.joints[ji].spin_ref,
                            );
                            let pos_err = wrap_pi(m.target_position - angle);
                            m.servo_impulse(pos_err, m.target_velocity - w, k, DT_STEP)
                        }
                    };
                    if self.solvable(a) {
                        self.bodies[a].angular_velocity += -dj * ia;
                    }
                    if self.solvable(b) {
                        self.bodies[b].angular_velocity += dj * ib;
                    }
                }
                _ => {}
            }
        }
    }

    /// Free-motor deadbeat drive for one [`AvbdJointKind::Motor`] joint:
    /// the exact budget-clamped velocity step per world axis through the
    /// pair effective mass (centers of mass — no anchors, no levers),
    /// applied to the velocity fields BEFORE warmstart like the other
    /// motors. No iteration, no dual state, no position rows (the SI-only
    /// `correction` pull has no penalty counterpart here).
    fn free_motor_impulse(&mut self, ji: usize) {
        const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
        let Some(drive) = self.joints[ji].spec.motor_drive() else {
            return;
        };
        let (a, b) = {
            let j = &self.joints[ji];
            (j.a, j.b)
        };
        for axis in AXES {
            let v = (self.bodies[b].velocity - self.bodies[a].velocity).dot(axis);
            let (ka_lin, kb_lin) = (eff_inv_mass(&self.bodies[a]), eff_inv_mass(&self.bodies[b]));
            let dj =
                drive.linear_impulse(drive.linear_target.dot(axis) - v, ka_lin + kb_lin, DT_STEP);
            if dj != 0.0 {
                if self.solvable(a) {
                    self.bodies[a].velocity += -dj * ka_lin * axis;
                }
                if self.solvable(b) {
                    self.bodies[b].velocity += dj * kb_lin * axis;
                }
            }
            let w = (self.bodies[b].angular_velocity - self.bodies[a].angular_velocity).dot(axis);
            let ia = self.ang_inv_wa(a, axis);
            let ib = self.ang_inv_wa(b, axis);
            let ka = ia.dot(axis) + ib.dot(axis);
            let dw = drive.angular_impulse(drive.angular_target.dot(axis) - w, ka, DT_STEP);
            if dw != 0.0 {
                if self.solvable(a) {
                    self.bodies[a].angular_velocity += -dw * ia;
                }
                if self.solvable(b) {
                    self.bodies[b].angular_velocity += dw * ib;
                }
            }
        }
    }

    /// World inverse inertia times a direction (zero unless dynamic).
    fn ang_inv_wa(&self, h: usize, wa: Vec3) -> Vec3 {
        let b = &self.bodies[h];
        if !self.solvable(h) {
            return Vec3::ZERO;
        }
        let iw = world_inertia(b.inertia, b.orientation);
        let iw_inv = inverse_symmetric(
            iw,
            Vec3::new(
                b.inertia.x.max(0.0),
                b.inertia.y.max(0.0),
                b.inertia.z.max(0.0),
            ),
        );
        mat3_vec(iw_inv, wa)
    }

    /// Current limit-violation state of a joint (for the motor pause rule).
    fn joint_limit_violated(&self, ji: usize) -> bool {
        let j = &self.joints[ji];
        let Some([lo, hi]) = j.lim else {
            return false;
        };
        let a = &self.bodies[j.a];
        let b = &self.bodies[j.b];
        match j.kind {
            AvbdJointKind::Revolute => {
                let angle = wrap_pi(hinge_twist(a.orientation, b.orientation, j.ax_a) - j.ref_val);
                limit_state(angle, lo, hi, LIMIT_SLOP_ANG).is_some()
            }
            AvbdJointKind::Prismatic => {
                let wa = (a.orientation * j.ax_a).normalize_or(Vec3::Z);
                let pa = a.position + a.orientation * j.la;
                let pb = b.position + b.orientation * j.lb;
                let s = (pb - pa).dot(wa) - j.ref_val;
                limit_state(s, lo, hi, LIMIT_SLOP_LIN).is_some()
            }
            _ => false,
        }
    }
    /// Dual update for every pair and joint (official dual core).
    pub(super) fn dual_update(&mut self) {
        self.dual_update_contacts();
        self.dual_update_joints();
        self.dual_update_gears();
        self.soft_contact_dual_update();
    }

    fn dual_update_contacts(&mut self) {
        for pi in 0..self.pairs.len() {
            self.dual_update_pair(pi);
        }
    }

    fn dual_update_pair(&mut self, pi: usize) {
        let n = self.pairs[pi].n;
        let (t1, _, _) = friction_frame(
            &self.bodies[self.pairs[pi].a],
            &self.bodies[self.pairs[pi].b],
            n,
        );
        let t2 = t1.cross(n);
        for qi in 0..self.pairs[pi].points.len() {
            self.dual_update_contact_point(pi, qi, t1, t2);
        }
    }

    fn dual_update_contact_point(&mut self, pi: usize, qi: usize, t1: Vec3, t2: Vec3) {
        let touching = pair_is_touching(&self.pairs[pi]);
        let (cn, ct1, ct2) = self.contact_point_residuals(pi, qi, touching, t1, t2);
        let mu = self.pairs[pi].mu;
        let (pen, lam) = {
            let pt = &self.pairs[pi].points[qi];
            (pt.pen, pt.lam)
        };
        let f = Self::contact_force(cn, pen, lam, [ct1, ct2], mu);
        commit_contact_point_dual(
            &mut self.pairs[pi].points[qi],
            touching,
            [cn, ct1, ct2],
            mu,
            f,
        );
        self.dual_update_rolling_point(pi, qi, touching, t1, t2);
    }

    fn contact_point_residuals(
        &self,
        pi: usize,
        qi: usize,
        touching: bool,
        t1: Vec3,
        t2: Vec3,
    ) -> (f32, f32, f32) {
        let pair = &self.pairs[pi];
        let pt = &pair.points[qi];
        let c0 = self.touching_gap_c0(pi, qi, touching);
        let (cn, _, _) = self.row_c(pair, pt, pair.n, c0);
        let (ra_f, rb_f) =
            Self::friction_levers(&self.bodies[pair.a], &self.bodies[pair.b], pair.n, pt);
        let (ct1, _, _) = self.row_c_levers(pair, t1, 0.0, ra_f, rb_f);
        let (ct2, _, _) = self.row_c_levers(pair, t2, 0.0, ra_f, rb_f);
        (cn, ct1, ct2)
    }

    fn touching_gap_c0(&self, pi: usize, qi: usize, touching: bool) -> f32 {
        if touching { self.gap_c0(pi, qi) } else { 0.0 }
    }

    fn dual_update_rolling_point(
        &mut self,
        pi: usize,
        qi: usize,
        touching: bool,
        t1: Vec3,
        t2: Vec3,
    ) {
        if !touching {
            return;
        }
        let (a_idx, b_idx, n) = {
            let p = &self.pairs[pi];
            (p.a, p.b, p.n)
        };
        let ba = &self.bodies[a_idx];
        let bb = &self.bodies[b_idx];
        let mu_roll = ba.rolling_friction.max(bb.rolling_friction);
        let mu_spin = ba.torsion_friction.max(bb.torsion_friction);
        if mu_roll <= 0.0 && mu_spin <= 0.0 {
            return;
        }
        let wrel = quat_diff_vec(ba.orientation, self.rot0[a_idx])
            - quat_diff_vec(bb.orientation, self.rot0[b_idx]);
        commit_rolling_dual(
            &mut self.pairs[pi].points[qi],
            wrel,
            [t1, t2, n],
            [mu_roll, mu_roll, mu_spin],
        );
    }

    fn dual_update_joints(&mut self) {
        for ji in 0..self.joints.len() {
            self.dual_update_one_joint(ji);
        }
    }

    fn dual_update_one_joint(&mut self, ji: usize) {
        let a_idx = self.joints[ji].a;
        let b_idx = self.joints[ji].b;
        let ctx = JointDualCtx::new(
            &self.joints[ji],
            &self.bodies[a_idx],
            &self.bodies[b_idx],
            (self.pos0[a_idx], self.rot0[a_idx]),
            (self.pos0[b_idx], self.rot0[b_idx]),
        );
        let j = &mut self.joints[ji];
        dual_update_joint_linear(j, &ctx);
        dual_update_joint_angular(j, &ctx);
        dual_update_joint_limit(j, &ctx);
    }

    fn dual_update_gears(&mut self) {
        for gi in 0..self.joints.len() {
            self.dual_update_one_gear(gi);
        }
    }

    fn dual_update_one_gear(&mut self, gi: usize) {
        if !matches!(self.joints[gi].kind, AvbdJointKind::Gear) {
            return;
        }
        let Some((sa, sb)) = self.gear_sides(&self.joints[gi]) else {
            return;
        };
        commit_gear_dual(&mut self.joints[gi], sa.coord, sb.coord);
    }
}

struct JointDualCtx<'a> {
    a: &'a RigidBody,
    b: &'a RigidBody,
    rot0_a: Quat,
    rot0_b: Quat,
    pa: Vec3,
    pb: Vec3,
    pa0: Vec3,
    pb0: Vec3,
    live: Vec3,
    c0v: Vec3,
}

impl<'a> JointDualCtx<'a> {
    fn new(
        j: &AvbdJoint,
        a: &'a RigidBody,
        b: &'a RigidBody,
        prev_a: (Vec3, Quat),
        prev_b: (Vec3, Quat),
    ) -> Self {
        let (pa, pb, pa0, pb0) = super::rows::joint_anchors(j, a, b, prev_a, prev_b);
        Self {
            a,
            b,
            rot0_a: prev_a.1,
            rot0_b: prev_b.1,
            pa,
            pb,
            pa0,
            pb0,
            live: pa - pb,
            c0v: pa0 - pb0,
        }
    }
}

fn advance_gear_mem(
    prev: Option<([f32; 2], [f32; 2])>,
    raw: [f32; 2],
    ang: [bool; 2],
) -> ([f32; 2], [f32; 2]) {
    match prev {
        Some((prev_raw, prev_cont)) => (
            raw,
            [
                advance_gear_channel(prev_cont[0], prev_raw[0], raw[0], ang[0]),
                advance_gear_channel(prev_cont[1], prev_raw[1], raw[1], ang[1]),
            ],
        ),
        None => (raw, raw),
    }
}

fn advance_gear_channel(prev_cont: f32, prev_raw: f32, raw: f32, angular: bool) -> f32 {
    if angular {
        prev_cont + wrap_pi(raw - prev_raw)
    } else {
        raw
    }
}

fn unwrap_gear_coord(
    kind: AvbdJointKind,
    raw: f32,
    gear_mem: Option<([f32; 2], [f32; 2])>,
    k: usize,
) -> f32 {
    match gear_mem {
        Some((prev_raw, prev_cont)) if matches!(kind, AvbdJointKind::Revolute) => {
            prev_cont[k] + wrap_pi(raw - prev_raw[k])
        }
        _ => raw,
    }
}

fn make_gear_side(r: &AvbdJoint, ba: &RigidBody, bb: &RigidBody, coord: f32) -> Option<GearSide> {
    let (kind, axis, ra, rb) = match r.kind {
        AvbdJointKind::Revolute => {
            let wa = (ba.orientation * r.ax_a).normalize_or(Vec3::Z);
            (
                ornis_physics_core::flags::CoordKind::Angular,
                wa,
                Vec3::ZERO,
                Vec3::ZERO,
            )
        }
        AvbdJointKind::Prismatic => {
            let wa = (ba.orientation * r.ax_a).normalize_or(Vec3::Z);
            let ra = ba.orientation * r.la;
            let rb = bb.orientation * r.lb;
            (ornis_physics_core::flags::CoordKind::Linear, wa, ra, rb)
        }
        _ => return None,
    };
    Some(GearSide {
        a: r.a,
        b: r.b,
        kind,
        axis,
        ra,
        rb,
        coord,
    })
}

fn commit_contact_point_dual(
    pt: &mut AvbdPoint,
    touching: bool,
    c: [f32; 3],
    mu: [f32; 2],
    f: [f32; 3],
) {
    let [cn, ct1, ct2] = c;
    let pen = pt.pen;
    let lam = pt.lam;
    let bnd = f[0].abs() * mu[0].max(mu[1]);
    let ft_u = [pen[1] * ct1 + lam[1], pen[2] * ct2 + lam[2]];
    let fs = (ft_u[0] * ft_u[0] + ft_u[1] * ft_u[1]).sqrt();
    pt.stuck = fs <= bnd && (ct1 * ct1 + ct2 * ct2).sqrt() < STICK_THRESH;
    if !touching {
        return;
    }
    if cn.abs() >= C_EPS {
        pt.lam[0] = f[0];
        if f[0] < 0.0 {
            pt.pen[0] = (pt.pen[0] + BETA * cn.abs()).min(PENALTY_MAX);
        }
    }
    let [b1, b2] = [f[0].abs() * mu[0], f[0].abs() * mu[1]];
    let in_cone = b1 > 0.0 && b2 > 0.0 && (ft_u[0] / b1).powi(2) + (ft_u[1] / b2).powi(2) <= 1.0;
    pt.lam[1] = f[1];
    pt.lam[2] = f[2];
    if in_cone {
        for (k, ct) in [(1, ct1), (2, ct2)] {
            if ct.abs() >= C_EPS {
                pt.pen[k] = (pt.pen[k] + BETA * ct.abs()).min(PENALTY_MAX);
            }
        }
    }
}

fn commit_rolling_dual(pt: &mut AvbdPoint, wrel: Vec3, axes: [Vec3; 3], mus: [f32; 3]) {
    let lam_n = pt.lam[0].abs();
    let rl = pt.roll_lam;
    for li in 0..ANGULAR_OFFSET {
        let mur = mus[li];
        if mur <= 0.0 {
            continue;
        }
        let c = wrel.dot(axes[li]);
        let cap = mur * lam_n;
        pt.roll_lam[li] = (ROLL_PEN * c + rl[li]).clamp(-cap, cap);
    }
}

fn commit_gear_dual(g: &mut AvbdJoint, sa_coord: f32, sb_coord: f32) {
    let c = sa_coord + g.gratio * sb_coord - g.ref_val;
    if c.abs() < C_EPS {
        return;
    }
    g.lam_l[0] += g.pen_l[0] * c;
    g.pen_l[0] = (g.pen_l[0] + BETA * c.abs()).min(LIM_PEN_MAX);
}

fn dual_update_joint_linear(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    match j.kind {
        AvbdJointKind::Ball | AvbdJointKind::Revolute | AvbdJointKind::Fixed => {
            dual_linear_ball_like(j, ctx);
        }
        AvbdJointKind::Prismatic => dual_linear_prismatic(j, ctx),
        AvbdJointKind::Distance => dual_linear_distance(j, ctx),
        AvbdJointKind::Rope => dual_linear_rope(j, ctx),
        AvbdJointKind::SixDof => dual_sixdof_all(j, ctx),
        AvbdJointKind::Wheel => dual_linear_wheel(j, ctx),
        AvbdJointKind::Spring | AvbdJointKind::Gear | AvbdJointKind::Motor => {}
    }
}

fn dual_linear_ball_like(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let (live, initial) = if j.kind == AvbdJointKind::Fixed {
        (
            ctx.live + ctx.a.orientation * j.dref,
            ctx.c0v + ctx.rot0_a * j.dref,
        )
    } else {
        (ctx.live, ctx.c0v)
    };
    for k in 0..ANGULAR_OFFSET {
        let c = live[k] - ALPHA * initial[k];
        if c.abs() >= C_EPS {
            j.lam_l[k] += j.pen_l[k] * c;
            j.pen_l[k] = (j.pen_l[k] + BETA * c.abs()).min(PENALTY_MAX);
        }
    }
}

fn dual_linear_prismatic(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let wa = (ctx.a.orientation * j.ax_a).normalize_or(Vec3::Z);
    let (u, v) = tangent_basis(wa);
    commit_perp_linear_duals(j, ctx.live, ctx.c0v, [u, v]);
}

fn dual_linear_wheel(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let wa = (ctx.a.orientation * j.ax_a).normalize_or(Vec3::Z);
    let (u, v) = tangent_basis(wa);
    commit_perp_linear_duals(j, ctx.live, ctx.c0v, [u, v]);
    commit_wheel_rigid_slide_dual(j, wa, ctx);
}

fn commit_perp_linear_duals(j: &mut AvbdJoint, live: Vec3, c0v: Vec3, axes: [Vec3; 2]) {
    let residual = live - ALPHA * c0v;
    for (li, ax) in axes.into_iter().enumerate() {
        let c = residual.dot(ax);
        if c.abs() >= C_EPS {
            j.lam_l[li] += j.pen_l[li] * c;
            j.pen_l[li] = (j.pen_l[li] + BETA * c.abs()).min(PENALTY_MAX);
        }
    }
}

fn commit_wheel_rigid_slide_dual(j: &mut AvbdJoint, wa: Vec3, ctx: &JointDualCtx<'_>) {
    if j.susp[0] > 0.0 {
        return;
    }
    let wa0 = (ctx.rot0_a * j.ax_a).normalize_or(Vec3::Z);
    let c = (-ctx.live.dot(wa) - j.ref_val) - ALPHA * (-(ctx.pa0 - ctx.pb0).dot(wa0) - j.ref_val);
    if c.abs() >= C_EPS {
        j.lam_l[2] += j.pen_l[2] * c;
        j.pen_l[2] = (j.pen_l[2] + BETA * c.abs()).min(LIM_PEN_MAX);
    }
}

fn dual_linear_distance(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let c = (ctx.live.length() - j.ref_val) - ALPHA * (ctx.c0v.length() - j.ref_val);
    if c.abs() >= C_EPS {
        j.lam_l[0] += j.pen_l[0] * c;
        j.pen_l[0] = (j.pen_l[0] + BETA * c.abs()).min(PENALTY_MAX);
    }
}

fn dual_linear_rope(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let len = ctx.live.length();
    if len > j.ref_val {
        let c = (len - j.ref_val) - ALPHA * (ctx.c0v.length() - j.ref_val);
        if c.abs() >= C_EPS {
            j.lam_l[0] = (j.lam_l[0] + j.pen_l[0] * c).max(0.0);
            j.pen_l[0] = (j.pen_l[0] + BETA * c.abs()).min(LIM_PEN_MAX);
        }
    } else {
        j.lam_l[0] = 0.0;
    }
}

fn dual_sixdof_all(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    for (i, &e) in SIXDOF_FRAME.iter().enumerate() {
        dual_sixdof_lin_axis(j, ctx, i, e);
    }
    for (i, &e) in SIXDOF_FRAME.iter().enumerate() {
        dual_sixdof_ang_axis(j, ctx, i, e);
    }
}

fn dual_sixdof_lin_axis(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>, i: usize, e: Vec3) {
    let rot_a = ctx.a.orientation;
    let dir = (rot_a * e).normalize_or(e);
    match j.six_lin[i] {
        AxisConfig::Free => {}
        AxisConfig::Locked => {
            let c = ((ctx.pb - ctx.pa) - rot_a * j.dref).dot(dir);
            commit_eq_dual(&mut j.lam_l[i], &mut j.pen_l[i], c, BETA, PENALTY_MAX);
        }
        AxisConfig::Limited { min, max } => {
            let sep = ((ctx.pb - ctx.pa) - rot_a * j.dref).dot(dir);
            let axis0 = (ctx.rot0_a * e).normalize_or(e);
            let initial = ((ctx.pb0 - ctx.pa0) - ctx.rot0_a * j.dref).dot(axis0);
            let spec = LimitDualSpec {
                val: sep,
                initial,
                bounds: [min, max],
                slop: LIMIT_SLOP_LIN,
                beta: BETA,
            };
            commit_limit_dual_axis(&mut j.sacc[i], &mut j.pen_l[i], spec);
        }
    }
}

fn dual_sixdof_ang_axis(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>, i: usize, e: Vec3) {
    match j.six_ang[i] {
        AxisConfig::Free => {}
        AxisConfig::Locked => {
            let c = sixdof_ang_error(j, ctx.a, ctx.b, i);
            commit_eq_dual(&mut j.lam_a[i], &mut j.pen_a[i], c, BETA_ANG, PENALTY_MAX);
        }
        AxisConfig::Limited { min, max } => {
            let ref_twist = quat_twist(j.q_ref, e);
            let travel = hinge_twist(ctx.a.orientation, ctx.b.orientation, e) - ref_twist;
            let initial = hinge_twist(ctx.rot0_a, ctx.rot0_b, e) - ref_twist;
            let spec = LimitDualSpec {
                val: travel,
                initial,
                bounds: [min, max],
                slop: LIMIT_SLOP_ANG,
                beta: BETA_ANG,
            };
            commit_limit_dual_axis(&mut j.sacc[ANGULAR_OFFSET + i], &mut j.pen_a[i], spec);
        }
    }
}

struct LimitDualSpec {
    val: f32,
    initial: f32,
    bounds: [f32; 2],
    slop: f32,
    beta: f32,
}

fn commit_eq_dual(lam: &mut f32, pen: &mut f32, c: f32, beta: f32, pen_max: f32) {
    if c.abs() >= C_EPS {
        *lam += *pen * c;
        *pen = (*pen + beta * c.abs()).min(pen_max);
    }
}

fn commit_limit_dual_axis(acc: &mut f32, pen: &mut f32, spec: LimitDualSpec) {
    let Some(lower) = warm_limit_state(spec.val, spec.bounds[0], spec.bounds[1], spec.slop, *acc)
    else {
        *acc = 0.0;
        return;
    };
    let bound = if lower {
        spec.bounds[0]
    } else {
        spec.bounds[1]
    };
    let c = regularized_limit(spec.val, spec.initial, bound, lower);
    commit_one_sided_dual(acc, pen, c, lower, spec.beta);
}

fn commit_one_sided_dual(acc: &mut f32, pen: &mut f32, c: f32, lower: bool, beta: f32) {
    if c.abs() < C_EPS {
        return;
    }
    let f = *pen * c + *acc;
    *acc = if lower { f.min(0.0) } else { f.max(0.0) };
    *pen = (*pen + beta * c.abs()).min(LIM_PEN_MAX);
}

fn dual_update_joint_angular(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    match j.kind {
        AvbdJointKind::Revolute | AvbdJointKind::Prismatic => {
            dual_angular_align(j, ctx, j.ax_a, j.ax_b);
        }
        AvbdJointKind::Wheel => dual_angular_align(j, ctx, j.bx_a, j.bx_b),
        AvbdJointKind::Fixed => dual_angular_fixed(j, ctx),
        _ => {}
    }
}

fn dual_angular_align(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>, local_a: Vec3, local_b: Vec3) {
    let axa0 = ctx.rot0_a * local_a;
    let (t1, t2) = tangent_basis(axa0);
    commit_angular_align_duals(
        j,
        ctx.a.orientation * local_a - ctx.b.orientation * local_b,
        axa0 - ctx.rot0_b * local_b,
        [t1, t2],
    );
}

fn commit_angular_align_duals(j: &mut AvbdJoint, diff: Vec3, diff0: Vec3, tangents: [Vec3; 2]) {
    for (li, t) in tangents.into_iter().enumerate() {
        let c = t.dot(diff) - ALPHA * t.dot(diff0);
        if c.abs() < C_EPS {
            continue;
        }
        j.lam_a[li] += j.pen_a[li] * c;
        j.pen_a[li] = (j.pen_a[li] + BETA_ANG * c.abs()).min(PENALTY_MAX);
    }
}

fn dual_angular_fixed(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let diff = quat_diff_vec(ctx.a.orientation.conjugate() * ctx.b.orientation, j.q_ref);
    let diff0 = quat_diff_vec(ctx.rot0_a.conjugate() * ctx.rot0_b, j.q_ref);
    commit_angular_fixed_duals(j, diff, diff0);
}

fn commit_angular_fixed_duals(j: &mut AvbdJoint, diff: Vec3, diff0: Vec3) {
    for k in 0..ANGULAR_OFFSET {
        let c = diff[k] - ALPHA * diff0[k];
        if c.abs() < C_EPS {
            continue;
        }
        j.lam_a[k] += j.pen_a[k] * c;
        j.pen_a[k] = (j.pen_a[k] + BETA_ANG * c.abs()).min(PENALTY_MAX);
    }
}

fn dual_update_joint_limit(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>) {
    let Some([lo, hi]) = j.lim else {
        return;
    };
    match j.kind {
        AvbdJointKind::Revolute => dual_limit_revolute(j, ctx, [lo, hi]),
        AvbdJointKind::Prismatic => dual_limit_prismatic(j, ctx, [lo, hi]),
        _ => {}
    }
}

fn dual_limit_revolute(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>, bounds: [f32; 2]) {
    let angle = wrap_pi(hinge_twist(ctx.a.orientation, ctx.b.orientation, j.ax_a) - j.ref_val);
    let initial = wrap_pi(hinge_twist(ctx.rot0_a, ctx.rot0_b, j.ax_a) - j.ref_val);
    let spec = LimitDualSpec {
        val: angle,
        initial,
        bounds,
        slop: LIMIT_SLOP_ANG,
        beta: BETA_ANG,
    };
    commit_limit_dual_axis(&mut j.acc_lim, &mut j.pen_a[2], spec);
}

fn dual_limit_prismatic(j: &mut AvbdJoint, ctx: &JointDualCtx<'_>, bounds: [f32; 2]) {
    let wa = (ctx.a.orientation * j.ax_a).normalize_or(Vec3::Z);
    let s = (ctx.pb - ctx.pa).dot(wa) - j.ref_val;
    let axis0 = (ctx.rot0_a * j.ax_a).normalize_or(Vec3::Z);
    let initial = (ctx.pb0 - ctx.pa0).dot(axis0) - j.ref_val;
    let Some(lower) = warm_limit_state(s, bounds[0], bounds[1], LIMIT_SLOP_LIN, j.lim_dual) else {
        j.acc_lim = 0.0;
        j.lim_dual = 0.0;
        return;
    };
    let bound = if lower { bounds[0] } else { bounds[1] };
    let c = regularized_limit(s, initial, bound, lower);
    commit_one_sided_dual(&mut j.lim_dual, &mut j.pen_l[2], c, lower, BETA);
}

fn pair_is_touching(pair: &AvbdPair) -> bool {
    pair.gap <= 0.0
}
