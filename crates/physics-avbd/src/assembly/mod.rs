//! Per-body 6x6 assembly and dense LDL solve for the AVBD engine.
//!
//! Owns [`solve_6x6`] and the primal [`AvbdEngine::solve_body`] sweep (inertial
//! + contact/joint-row Hessian).
//!
//! Row math and discovery live in [`rows`](super::rows), joint duals in
//! [`joints_ext`](super::joints_ext).

mod angular;
mod contacts;
mod linear;

use self::angular::{
    stamp_angular_align, stamp_angular_fixed, stamp_angular_sixdof, stamp_gear_angular_sides,
    stamp_geometric_stiffness, stamp_joint_limit,
};
use self::contacts::{
    apply_body_solve, compute_damper_row, init_body_system, joint_touches_body, pick_side_lever,
    stamp_contact_triple, stamp_linear_wheel, stamp_optional_row, stamp_rolling_triple,
};
use self::linear::{
    stamp_gear_linear_sides, stamp_linear_ball_like, stamp_linear_distance, stamp_linear_prismatic,
    stamp_linear_rope, stamp_linear_sixdof, stamp_linear_spring,
};
use super::rows::{friction_frame, quat_diff_vec};
use super::{AvbdEngine, AvbdJoint, AvbdJointKind, AvbdPair, AvbdPoint, SPATIAL_DOF};
use glam::{Quat, Vec3};
use ornis_physics_core::body::RigidBody;

pub use ornis_physics_gpu_avbd::solve_6x6;

pub(super) struct BodySystem {
    pub(super) lhs: [[f32; SPATIAL_DOF]; SPATIAL_DOF],
    pub(super) rhs: [f32; SPATIAL_DOF],
}

pub(super) struct JointPrimalCtx<'a> {
    pub(super) h: usize,
    pub(super) is_a: bool,
    pub(super) sign: f32,
    pub(super) a: &'a RigidBody,
    pub(super) b: &'a RigidBody,
    pub(super) rot0_a: Quat,
    pub(super) rot0_b: Quat,
    pub(super) pa: Vec3,
    pub(super) pb: Vec3,
    pub(super) pa0: Vec3,
    pub(super) pb0: Vec3,
    pub(super) live: Vec3,
    pub(super) c0v: Vec3,
    pub(super) wa: Vec3,
}

impl<'a> JointPrimalCtx<'a> {
    fn new(
        h: usize,
        j: &AvbdJoint,
        a: &'a RigidBody,
        b: &'a RigidBody,
        prev: ((Vec3, Quat), (Vec3, Quat)),
    ) -> Self {
        let ((pos0_a, rot0_a), (pos0_b, rot0_b)) = prev;
        let (pa, pb, pa0, pb0) =
            super::rows::joint_anchors(j, a, b, (pos0_a, rot0_a), (pos0_b, rot0_b));
        let is_a = j.a == h;
        Self {
            h,
            is_a,
            sign: if is_a { 1.0 } else { -1.0 },
            a,
            b,
            rot0_a,
            rot0_b,
            pa,
            pb,
            pa0,
            pb0,
            live: pa - pb,
            c0v: pa0 - pb0,
            wa: (a.orientation * j.ax_a).normalize_or(Vec3::Z),
        }
    }

    pub(super) fn lever(&self, j: &AvbdJoint) -> Vec3 {
        if self.is_a {
            self.a.orientation * j.la
        } else {
            self.b.orientation * j.lb
        }
    }

    pub(super) fn b_minus_a_sign(&self) -> f32 {
        if self.is_a { -1.0 } else { 1.0 }
    }
}

impl AvbdEngine {
    /// Solve one body against all its pairs and joints (official primal).
    pub(super) fn solve_body(&mut self, h: usize) {
        let mut sys = init_body_system(&self.bodies[h], self.inertial[h], self.inertial_rot[h]);
        self.accumulate_body_contacts(h, &mut sys);
        self.accumulate_body_joints(h, &mut sys);
        self.stamp_soft_contact_rows(h, &mut sys.lhs, &mut sys.rhs);
        apply_body_solve(&mut self.bodies[h], sys);
    }

    fn accumulate_body_contacts(&mut self, h: usize, sys: &mut BodySystem) {
        self.pair_csr.ensure(self.bodies.len(), &self.pairs);
        let (pair_start, pair_count) = self.pair_csr.range(h);
        for slot in pair_start..pair_start + pair_count {
            let pi = self.pair_csr.pair(slot);
            self.accumulate_pair_contacts(h, pi, sys);
        }
    }

    fn accumulate_pair_contacts(&self, h: usize, pi: usize, sys: &mut BodySystem) {
        let is_a = self.pairs[pi].a == h;
        let sign = if is_a { 1.0 } else { -1.0 };
        for qi in 0..self.pairs[pi].points.len() {
            self.accumulate_contact_point(pi, qi, is_a, sign, sys);
        }
    }

    fn accumulate_contact_point(
        &self,
        pi: usize,
        qi: usize,
        is_a: bool,
        sign: f32,
        sys: &mut BodySystem,
    ) {
        let pair = &self.pairs[pi];
        let pt = &pair.points[qi];
        let touching = pair.gap <= 0.0;
        let c0 = if touching { self.gap_c0(pi, qi) } else { 0.0 };
        let (cn, r_up, r_lo) = self.row_c(pair, pt, pair.n, c0);
        let r_side = if is_a { r_up } else { r_lo };
        if !touching {
            self.stamp_separated_damper(pair, cn, r_side, sign, sys);
            return;
        }
        self.stamp_touching_contact(pair, pt, (cn, r_side), (is_a, sign), sys);
    }

    fn stamp_separated_damper(
        &self,
        pair: &AvbdPair,
        cn: f32,
        r_side: Vec3,
        sign: f32,
        sys: &mut BodySystem,
    ) {
        let ba = &self.bodies[pair.a];
        let bb = &self.bodies[pair.b];
        let row = compute_damper_row(ba, bb, pair, cn);
        stamp_optional_row(sys, pair.n, row, r_side, sign);
    }

    fn stamp_touching_contact(
        &self,
        pair: &AvbdPair,
        pt: &AvbdPoint,
        normal_row: (f32, Vec3),
        side: (bool, f32),
        sys: &mut BodySystem,
    ) {
        let (cn, r_side) = normal_row;
        let (is_a, sign) = side;
        let ba = &self.bodies[pair.a];
        let bb = &self.bodies[pair.b];
        let n = pair.n;
        let t1 = friction_frame(ba, bb, n).0;
        let t2 = t1.cross(n);
        let (ra_f, rb_f) = Self::friction_levers(ba, bb, n, pt);
        let r_side_f = pick_side_lever(is_a, ra_f, rb_f);
        let (ct1, _, _) = self.row_c_levers(pair, t1, 0.0, ra_f, rb_f);
        let (ct2, _, _) = self.row_c_levers(pair, t2, 0.0, ra_f, rb_f);
        let f = Self::contact_force(cn, pt.pen, pt.lam, [ct1, ct2], pair.mu);
        stamp_contact_triple(
            sys,
            ([n, t1, t2], [cn, ct1, ct2], f),
            (pt.pen, [r_side, r_side_f, r_side_f]),
            sign,
        );
        self.stamp_rolling_contact(pair, pt, [t1, t2, n], (f[0], is_a), sys);
    }

    fn stamp_rolling_contact(
        &self,
        pair: &AvbdPair,
        pt: &AvbdPoint,
        axes: [Vec3; 3],
        force_side: (f32, bool),
        sys: &mut BodySystem,
    ) {
        let (fn_val, is_a) = force_side;
        let ba = &self.bodies[pair.a];
        let bb = &self.bodies[pair.b];
        let mu_roll = ba.rolling_friction.max(bb.rolling_friction);
        let mu_spin = ba.torsion_friction.max(bb.torsion_friction);
        if mu_roll <= 0.0 && mu_spin <= 0.0 {
            return;
        }
        let wrel = quat_diff_vec(ba.orientation, self.rot0[pair.a])
            - quat_diff_vec(bb.orientation, self.rot0[pair.b]);
        stamp_rolling_triple(
            sys,
            (wrel, axes, [mu_roll, mu_roll, mu_spin]),
            (fn_val.abs(), pt.roll_lam, is_a),
        );
    }

    fn accumulate_body_joints(&self, h: usize, sys: &mut BodySystem) {
        for ji in 0..self.joints.len() {
            if joint_touches_body(&self.joints[ji], h) {
                self.accumulate_one_joint(h, ji, sys);
            }
        }
    }

    fn accumulate_one_joint(&self, h: usize, ji: usize, sys: &mut BodySystem) {
        let j = &self.joints[ji];
        let ctx = JointPrimalCtx::new(
            h,
            j,
            &self.bodies[j.a],
            &self.bodies[j.b],
            (
                (self.pos0[j.a], self.rot0[j.a]),
                (self.pos0[j.b], self.rot0[j.b]),
            ),
        );
        let fl = self.stamp_joint_linear(j, &ctx, sys);
        stamp_geometric_stiffness(j, &ctx, fl, sys);
        self.stamp_joint_angular(j, &ctx, sys);
        stamp_joint_limit(j, &ctx, sys);
    }

    fn stamp_joint_linear(
        &self,
        j: &AvbdJoint,
        ctx: &JointPrimalCtx<'_>,
        sys: &mut BodySystem,
    ) -> Vec3 {
        match j.kind {
            AvbdJointKind::Ball | AvbdJointKind::Revolute | AvbdJointKind::Fixed => {
                stamp_linear_ball_like(j, ctx, sys)
            }
            AvbdJointKind::Prismatic => stamp_linear_prismatic(j, ctx, sys),
            AvbdJointKind::Distance => stamp_linear_distance(j, ctx, sys),
            AvbdJointKind::Rope => stamp_linear_rope(j, ctx, sys),
            AvbdJointKind::Spring => {
                stamp_linear_spring(j, ctx, sys);
                Vec3::ZERO
            }
            AvbdJointKind::Gear => {
                self.stamp_linear_gear(j, ctx.h, sys);
                Vec3::ZERO
            }
            AvbdJointKind::SixDof => {
                stamp_linear_sixdof(j, ctx, sys);
                Vec3::ZERO
            }
            AvbdJointKind::Wheel => stamp_linear_wheel(j, ctx, sys),
            AvbdJointKind::Motor => Vec3::ZERO,
        }
    }

    fn stamp_linear_gear(&self, j: &AvbdJoint, h: usize, sys: &mut BodySystem) {
        let Some((sa, sb)) = self.gear_sides(j) else {
            return;
        };
        stamp_gear_linear_sides(j, h, (&sa, &sb), sys);
    }

    fn stamp_joint_angular(&self, j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
        match j.kind {
            AvbdJointKind::Revolute | AvbdJointKind::Prismatic => {
                stamp_angular_align(j, ctx, (j.ax_a, j.ax_b), sys);
            }
            AvbdJointKind::Gear => self.stamp_angular_gear(j, ctx.h, sys),
            AvbdJointKind::SixDof => stamp_angular_sixdof(j, ctx, sys),
            AvbdJointKind::Wheel => stamp_angular_align(j, ctx, (j.bx_a, j.bx_b), sys),
            AvbdJointKind::Fixed => stamp_angular_fixed(j, ctx, sys),
            _ => {}
        }
    }

    fn stamp_angular_gear(&self, j: &AvbdJoint, h: usize, sys: &mut BodySystem) {
        let Some((sa, sb)) = self.gear_sides(j) else {
            return;
        };
        stamp_gear_angular_sides(j, h, (&sa, &sb), sys);
    }
}
