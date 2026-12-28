//! Body-system initialization, LDL solve, and contact row stamping for AVBD.

use super::{BodySystem, JointPrimalCtx, solve_6x6};
use crate::rows::{eff_inv_mass, mat3_vec, quat_diff_vec, quat_integrate, row_live, world_inertia};
use crate::{
    ALPHA, ANGULAR_OFFSET, AvbdEngine, AvbdJoint, AvbdJointKind, AvbdPair, C_EPS, DT_STEP,
    PENALTY_MAX, ROLL_PEN, SPATIAL_DOF,
};
use glam::{Quat, Vec3};
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::constants::NEAR_ZERO;
use ornis_physics_core::math::tangent_basis;
use std::f32::consts::TAU;

pub(super) fn init_body_system(body: &RigidBody, inertial: Vec3, inertial_rot: Quat) -> BodySystem {
    let m_dt2 = 1.0 / eff_inv_mass(body) / (DT_STEP * DT_STEP);
    let iw = world_inertia(body.inertia, body.orientation);
    let mut lhs = [[0.0f32; SPATIAL_DOF]; SPATIAL_DOF];
    for (i, row) in lhs.iter_mut().enumerate().take(ANGULAR_OFFSET) {
        row[i] = m_dt2;
    }
    for a in 0..ANGULAR_OFFSET {
        for b in 0..ANGULAR_OFFSET {
            lhs[ANGULAR_OFFSET + a][ANGULAR_OFFSET + b] = iw[a][b] / (DT_STEP * DT_STEP);
        }
    }
    let mut rhs = [0.0f32; SPATIAL_DOF];
    let rl = m_dt2 * (body.position - inertial);
    rhs[0] = rl.x;
    rhs[1] = rl.y;
    rhs[2] = rl.z;
    let ra = mat3_vec(iw, quat_diff_vec(body.orientation, inertial_rot)) / (DT_STEP * DT_STEP);
    rhs[ANGULAR_OFFSET] = ra.x;
    rhs[ANGULAR_OFFSET + 1] = ra.y;
    rhs[ANGULAR_OFFSET + 2] = ra.z;
    BodySystem { lhs, rhs }
}

pub(super) fn apply_body_solve(body: &mut RigidBody, sys: BodySystem) {
    let neg = [
        -sys.rhs[0],
        -sys.rhs[1],
        -sys.rhs[2],
        -sys.rhs[ANGULAR_OFFSET],
        -sys.rhs[ANGULAR_OFFSET + 1],
        -sys.rhs[ANGULAR_OFFSET + 2],
    ];
    if let Some(dx) = solve_6x6(sys.lhs, neg) {
        body.position += Vec3::new(dx[0], dx[1], dx[2]);
        body.orientation = quat_integrate(
            body.orientation,
            Vec3::new(
                dx[ANGULAR_OFFSET],
                dx[ANGULAR_OFFSET + 1],
                dx[ANGULAR_OFFSET + 2],
            ),
        );
    }
}

pub(super) fn compute_damper_row(
    ba: &RigidBody,
    bb: &RigidBody,
    pair: &AvbdPair,
    cn: f32,
) -> Option<(f32, f32)> {
    let approach = (bb.velocity - ba.velocity).dot(pair.n).max(0.0);
    if pair.gap - approach * DT_STEP > 0.0 || cn.abs() < C_EPS {
        return None;
    }
    let npts = pair.points.len().max(1) as f32;
    let ka = eff_inv_mass(ba);
    let kb = eff_inv_mass(bb);
    if ka + kb <= NEAR_ZERO {
        return None;
    }
    let m_red = 1.0 / (ka + kb);
    let pen_d = (2.0 * m_red / (DT_STEP * DT_STEP) / npts).min(PENALTY_MAX);
    let f_d = (pen_d * cn).min(0.0);
    Some((pen_d, f_d))
}

pub(super) fn stamp_contact_triple(
    sys: &mut BodySystem,
    rows: ([Vec3; 3], [f32; 3], [f32; 3]),
    params: ([f32; 3], [Vec3; 3]),
    sign: f32,
) {
    let (axes, cs, fs) = rows;
    let (pens, levers) = params;
    for row in 0..ANGULAR_OFFSET {
        if !row_live(cs[row], fs[row]) {
            continue;
        }
        AvbdEngine::stamp_row(
            &mut sys.lhs,
            &mut sys.rhs,
            axes[row],
            pens[row],
            fs[row],
            levers[row],
            sign,
        );
    }
}

pub(super) fn stamp_rolling_triple(
    sys: &mut BodySystem,
    geom: (Vec3, [Vec3; 3], [f32; 3]),
    state: (f32, [f32; 3], bool),
) {
    let (wrel, axes, mus) = geom;
    let (fn_abs, roll_lam, is_a) = state;
    for li in 0..ANGULAR_OFFSET {
        if mus[li] <= 0.0 {
            continue;
        }
        let c = wrel.dot(axes[li]);
        let cap = mus[li] * fn_abs;
        let fr = (ROLL_PEN * c + roll_lam[li]).clamp(-cap, cap);
        let g = if is_a { axes[li] } else { -axes[li] };
        AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g, ROLL_PEN, fr);
    }
}

pub(super) fn stamp_optional_row(
    sys: &mut BodySystem,
    n: Vec3,
    row: Option<(f32, f32)>,
    r_side: Vec3,
    sign: f32,
) {
    if let Some((pen_d, f_d)) = row {
        AvbdEngine::stamp_row(&mut sys.lhs, &mut sys.rhs, n, pen_d, f_d, r_side, sign);
    }
}

pub(super) fn pick_side_lever(is_a: bool, ra: Vec3, rb: Vec3) -> Vec3 {
    if is_a { ra } else { rb }
}

pub(super) fn joint_touches_body(j: &AvbdJoint, h: usize) -> bool {
    j.a == h || j.b == h || j.kind == AvbdJointKind::Gear
}

pub(super) fn stamp_linear_wheel(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    sys: &mut BodySystem,
) -> Vec3 {
    let (u, v) = tangent_basis(ctx.wa);
    let fl = super::linear::stamp_perp_linear_rows(j, ctx, [u, v], sys);
    stamp_wheel_suspension(j, ctx, sys);
    fl
}

fn stamp_wheel_suspension(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    let s = (ctx.pb - ctx.pa).dot(ctx.wa) - j.ref_val;
    let r_side = ctx.lever(j);
    let lsign = ctx.b_minus_a_sign();
    let wa0 = (ctx.rot0_a * j.ax_a).normalize_or(Vec3::Z);
    let s0 = (ctx.pb0 - ctx.pa0).dot(wa0) - j.ref_val;
    if j.susp[0] > 0.0 {
        let ka = eff_inv_mass(ctx.a);
        let kb = eff_inv_mass(ctx.b);
        if ka + kb <= NEAR_ZERO {
            return;
        }
        let m = 1.0 / (ka + kb);
        let omega = TAU * j.susp[0];
        let stiff = m * omega * omega;
        let dampc = 2.0 * m * j.susp[1] * omega;
        let f = stiff * s + dampc * (s - s0) / DT_STEP;
        AvbdEngine::stamp_row(&mut sys.lhs, &mut sys.rhs, ctx.wa, stiff, f, r_side, lsign);
    } else {
        let c = s - ALPHA * s0;
        let f = j.pen_l[2] * c + j.lam_l[2];
        if row_live(c, f) {
            AvbdEngine::stamp_row(
                &mut sys.lhs,
                &mut sys.rhs,
                ctx.wa,
                j.pen_l[2],
                f,
                r_side,
                lsign,
            );
        }
    }
}
