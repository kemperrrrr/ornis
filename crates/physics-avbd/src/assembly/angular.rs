//! Angular/limit joint primal row stamping and body-system helpers for AVBD.

use super::{BodySystem, JointPrimalCtx};
use crate::rows::{
    diagonalize, geometric_stiffness_ball_socket, quat_diff_vec, regularized_limit, row_live,
    sixdof_ang_error, warm_limit_state, wrap_pi,
};
use crate::{
    ALPHA, ANGULAR_OFFSET, AvbdEngine, AvbdJoint, AvbdJointKind, GearSide, LIMIT_SLOP_ANG,
    LIMIT_SLOP_LIN, SIXDOF_FRAME,
};
use glam::Vec3;
use ornis_physics_core::joint::{AxisConfig, hinge_twist, quat_twist};
use ornis_physics_core::math::tangent_basis;

pub(super) fn stamp_geometric_stiffness(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    fl: Vec3,
    sys: &mut BodySystem,
) {
    let r = if ctx.is_a {
        ctx.a.orientation
            * (j.la
                + if j.kind == AvbdJointKind::Fixed {
                    j.dref
                } else {
                    Vec3::ZERO
                })
    } else {
        -(ctx.b.orientation * j.lb)
    };
    let fa = fl.to_array();
    let mut h_mat = [[0.0f32; ANGULAR_OFFSET]; ANGULAR_OFFSET];
    for (k, fk) in fa.iter().enumerate() {
        let g = geometric_stiffness_ball_socket(k, r);
        for x in 0..ANGULAR_OFFSET {
            for y in 0..ANGULAR_OFFSET {
                h_mat[x][y] += g[x][y] * fk;
            }
        }
    }
    let hd = diagonalize(h_mat);
    sys.lhs[ANGULAR_OFFSET][ANGULAR_OFFSET] += hd.x;
    sys.lhs[4][4] += hd.y;
    sys.lhs[5][5] += hd.z;
}

pub(super) fn stamp_angular_align(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    locals: (Vec3, Vec3),
    sys: &mut BodySystem,
) {
    let axa0 = ctx.rot0_a * locals.0;
    let (t1, t2) = tangent_basis(axa0);
    stamp_angular_align_rows(j, ctx, locals, [t1, t2], sys);
}

fn stamp_angular_align_rows(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    locals: (Vec3, Vec3),
    tangents: [Vec3; 2],
    sys: &mut BodySystem,
) {
    let axa = ctx.a.orientation * locals.0;
    let axb = ctx.b.orientation * locals.1;
    let axa0 = ctx.rot0_a * locals.0;
    let axb0 = ctx.rot0_b * locals.1;
    for (li, t) in tangents.into_iter().enumerate() {
        let c = t.dot(axa - axb) - ALPHA * t.dot(axa0 - axb0);
        let pen = j.pen_a[li];
        let f = pen * c + j.lam_a[li];
        if !row_live(c, f) {
            continue;
        }
        let g_ang = if ctx.is_a {
            axa.cross(t)
        } else {
            -(axb.cross(t))
        };
        AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g_ang, pen, f);
    }
}

pub(super) fn stamp_gear_angular_sides(
    j: &AvbdJoint,
    h: usize,
    sides: (&GearSide, &GearSide),
    sys: &mut BodySystem,
) {
    let (sa, sb) = sides;
    let Some(f) = super::linear::gear_live_force(j, sides) else {
        return;
    };
    for (side, coef) in [(sa, 1.0), (sb, j.gratio)] {
        if !side.kind.is_angular() || (h != side.a && h != side.b) {
            continue;
        }
        let g = if h == side.a { -side.axis } else { side.axis };
        AvbdEngine::stamp_angular_row(
            &mut sys.lhs,
            &mut sys.rhs,
            g,
            j.pen_l[0] * coef * coef,
            f * coef,
        );
    }
}

pub(super) fn stamp_angular_sixdof(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    for (i, &e) in SIXDOF_FRAME.iter().enumerate() {
        stamp_angular_sixdof_axis(j, ctx, i, e, sys);
    }
}

fn stamp_angular_sixdof_axis(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    i: usize,
    e: Vec3,
    sys: &mut BodySystem,
) {
    let dir = (ctx.a.orientation * e).normalize_or(e);
    let g = if ctx.is_a { -dir } else { dir };
    match j.six_ang[i] {
        AxisConfig::Free => {}
        AxisConfig::Locked => {
            let c = sixdof_ang_error(j, ctx.a, ctx.b, i);
            let f = j.pen_a[i] * c + j.lam_a[i];
            if row_live(c, f) {
                AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g, j.pen_a[i], f);
            }
        }
        AxisConfig::Limited { min, max } => {
            let ref_twist = quat_twist(j.q_ref, e);
            let travel = hinge_twist(ctx.a.orientation, ctx.b.orientation, e) - ref_twist;
            let acc = j.sacc[ANGULAR_OFFSET + i];
            let Some(lower) = warm_limit_state(travel, min, max, LIMIT_SLOP_ANG, acc) else {
                return;
            };
            let initial = hinge_twist(ctx.rot0_a, ctx.rot0_b, e) - ref_twist;
            let c = regularized_limit(travel, initial, if lower { min } else { max }, lower);
            let f_raw = j.pen_a[i] * c + acc;
            let f = if lower {
                f_raw.min(0.0)
            } else {
                f_raw.max(0.0)
            };
            if row_live(c, f) {
                AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g, j.pen_a[i], f);
            }
        }
    }
}

pub(super) fn stamp_angular_fixed(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    let diff = quat_diff_vec(ctx.a.orientation.conjugate() * ctx.b.orientation, j.q_ref);
    let diff0 = quat_diff_vec(ctx.rot0_a.conjugate() * ctx.rot0_b, j.q_ref);
    for k in 0..ANGULAR_OFFSET {
        let c = diff[k] - ALPHA * diff0[k];
        let f = j.pen_a[k] * c + j.lam_a[k];
        if !row_live(c, f) {
            continue;
        }
        let dir = ctx.a.orientation * SIXDOF_FRAME[k];
        let g = if ctx.is_a { -dir } else { dir };
        AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g, j.pen_a[k], f);
    }
}

pub(super) fn stamp_joint_limit(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    let Some([lo, hi]) = j.lim else {
        return;
    };
    match j.kind {
        AvbdJointKind::Revolute => stamp_limit_revolute(j, ctx, [lo, hi], sys),
        AvbdJointKind::Prismatic => stamp_limit_prismatic(j, ctx, [lo, hi], sys),
        _ => {}
    }
}

fn stamp_limit_revolute(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    bounds: [f32; 2],
    sys: &mut BodySystem,
) {
    let angle = wrap_pi(hinge_twist(ctx.a.orientation, ctx.b.orientation, j.ax_a) - j.ref_val);
    let Some(lower) = warm_limit_state(angle, bounds[0], bounds[1], LIMIT_SLOP_ANG, j.acc_lim)
    else {
        return;
    };
    let initial = wrap_pi(hinge_twist(ctx.rot0_a, ctx.rot0_b, j.ax_a) - j.ref_val);
    let c = regularized_limit(
        angle,
        initial,
        if lower { bounds[0] } else { bounds[1] },
        lower,
    );
    let f_raw = j.pen_a[2] * c + j.acc_lim;
    let f = if lower {
        f_raw.min(0.0)
    } else {
        f_raw.max(0.0)
    };
    if row_live(c, f) {
        let g = if ctx.is_a { -ctx.wa } else { ctx.wa };
        AvbdEngine::stamp_angular_row(&mut sys.lhs, &mut sys.rhs, g, j.pen_a[2], f);
    }
}

fn stamp_limit_prismatic(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    bounds: [f32; 2],
    sys: &mut BodySystem,
) {
    let s = (ctx.pb - ctx.pa).dot(ctx.wa) - j.ref_val;
    let Some(lower) = warm_limit_state(s, bounds[0], bounds[1], LIMIT_SLOP_LIN, j.lim_dual) else {
        return;
    };
    let axis0 = (ctx.rot0_a * j.ax_a).normalize_or(Vec3::Z);
    let initial = (ctx.pb0 - ctx.pa0).dot(axis0) - j.ref_val;
    let c = regularized_limit(s, initial, if lower { bounds[0] } else { bounds[1] }, lower);
    let f_raw = j.pen_l[2] * c + j.lim_dual;
    let f = if lower {
        f_raw.min(0.0)
    } else {
        f_raw.max(0.0)
    };
    if row_live(c, f) {
        AvbdEngine::stamp_row(
            &mut sys.lhs,
            &mut sys.rhs,
            ctx.wa,
            j.pen_l[2],
            f,
            ctx.lever(j),
            ctx.b_minus_a_sign(),
        );
    }
}
