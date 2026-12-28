//! Linear joint primal row stamping for the AVBD 6x6 assembly.

use super::{BodySystem, JointPrimalCtx};
use crate::rows::{eff_inv_mass, regularized_limit, row_live, warm_limit_state};
use crate::{
    ALPHA, AvbdEngine, AvbdJoint, AvbdJointKind, DT_STEP, GearSide, LIMIT_SLOP_LIN, SIXDOF_FRAME,
};
use glam::Vec3;
use ornis_physics_core::constants::NEAR_ZERO;
use ornis_physics_core::joint::{AxisConfig, MotorModel};
use ornis_physics_core::math::tangent_basis;

pub(super) fn gear_live_force(j: &AvbdJoint, sides: (&GearSide, &GearSide)) -> Option<f32> {
    let (sa, sb) = sides;
    let c = sa.coord + j.gratio * sb.coord - j.ref_val;
    let f = j.pen_l[0] * c + j.lam_l[0];
    row_live(c, f).then_some(f)
}

pub(super) fn stamp_linear_ball_like(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    sys: &mut BodySystem,
) -> Vec3 {
    let (live, initial, r_side) = ball_like_frames(j, ctx);
    let frame = (live, initial, r_side, ctx.sign);
    Vec3::new(
        stamp_ball_like_axis(sys, j, frame, (0, Vec3::X)),
        stamp_ball_like_axis(sys, j, frame, (1, Vec3::Y)),
        stamp_ball_like_axis(sys, j, frame, (2, Vec3::Z)),
    )
}

fn ball_like_frames(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>) -> (Vec3, Vec3, Vec3) {
    let (live, initial) = if j.kind == AvbdJointKind::Fixed {
        (
            ctx.live + ctx.a.orientation * j.dref,
            ctx.c0v + ctx.rot0_a * j.dref,
        )
    } else {
        (ctx.live, ctx.c0v)
    };
    let r_side = if ctx.is_a {
        ctx.a.orientation
            * (j.la
                + if j.kind == AvbdJointKind::Fixed {
                    j.dref
                } else {
                    Vec3::ZERO
                })
    } else {
        ctx.b.orientation * j.lb
    };
    (live, initial, r_side)
}

fn stamp_ball_like_axis(
    sys: &mut BodySystem,
    j: &AvbdJoint,
    frame: (Vec3, Vec3, Vec3, f32),
    axis_k: (usize, Vec3),
) -> f32 {
    let (live, initial, r_side, sign) = frame;
    let (k, axis) = axis_k;
    let (c, f) = linear_row_eval(live[k], initial[k], j.pen_l[k], j.lam_l[k]);
    if row_live(c, f) {
        AvbdEngine::stamp_row(
            &mut sys.lhs,
            &mut sys.rhs,
            axis,
            j.pen_l[k],
            f,
            r_side,
            sign,
        );
        f
    } else {
        0.0
    }
}

fn linear_row_eval(live_k: f32, init_k: f32, pen: f32, lam: f32) -> (f32, f32) {
    let c = live_k - ALPHA * init_k;
    (c, pen * c + lam)
}

pub(super) fn stamp_linear_prismatic(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    sys: &mut BodySystem,
) -> Vec3 {
    let (u, v) = tangent_basis(ctx.wa);
    stamp_perp_linear_rows(j, ctx, [u, v], sys)
}

pub(super) fn stamp_perp_linear_rows(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    axes: [Vec3; 2],
    sys: &mut BodySystem,
) -> Vec3 {
    let r_side = ctx.lever(j);
    let residual = ctx.live - ALPHA * ctx.c0v;
    let mut fl = Vec3::ZERO;
    for (li, ax) in axes.into_iter().enumerate() {
        let c = residual.dot(ax);
        let f = j.pen_l[li] * c + j.lam_l[li];
        if !row_live(c, f) {
            continue;
        }
        AvbdEngine::stamp_row(
            &mut sys.lhs,
            &mut sys.rhs,
            ax,
            j.pen_l[li],
            f,
            r_side,
            ctx.sign,
        );
        fl += ax * f;
    }
    fl
}

pub(super) fn stamp_linear_distance(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    sys: &mut BodySystem,
) -> Vec3 {
    let len = ctx.live.length();
    let dir = if len > NEAR_ZERO {
        ctx.live / len
    } else {
        Vec3::Y
    };
    let c = (len - j.ref_val) - ALPHA * (ctx.c0v.length() - j.ref_val);
    let f = j.pen_l[0] * c + j.lam_l[0];
    if !row_live(c, f) {
        return Vec3::ZERO;
    }
    AvbdEngine::stamp_row(
        &mut sys.lhs,
        &mut sys.rhs,
        dir,
        j.pen_l[0],
        f,
        ctx.lever(j),
        ctx.sign,
    );
    dir * f
}

pub(super) fn stamp_linear_rope(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    sys: &mut BodySystem,
) -> Vec3 {
    let len = ctx.live.length();
    if len <= j.ref_val {
        return Vec3::ZERO;
    }
    stamp_linear_distance(j, ctx, sys)
}

pub(super) fn stamp_linear_spring(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    let Some(motor) = j.spec.spring_motor() else {
        return;
    };
    let ka = eff_inv_mass(ctx.a);
    let kb = eff_inv_mass(ctx.b);
    if ka + kb <= NEAR_ZERO {
        return;
    }
    let m = 1.0 / (ka + kb);
    let (stiff, dampc) = match motor.model {
        MotorModel::ForceBased => (motor.stiffness, motor.damping),
        MotorModel::AccelerationBased => (motor.stiffness * m, motor.damping * m),
    };
    if stiff <= 0.0 && dampc <= 0.0 {
        return;
    }
    let len = ctx.live.length();
    let dir = if len > NEAR_ZERO {
        ctx.live / len
    } else {
        Vec3::Y
    };
    let s = len - motor.target_position;
    let s0 = ctx.c0v.length() - motor.target_position;
    let (pen, f) = if stiff > 0.0 {
        (stiff, stiff * s + dampc * (s - s0) / DT_STEP)
    } else {
        (dampc / DT_STEP, dampc * (s - s0) / DT_STEP)
    };
    AvbdEngine::stamp_row(
        &mut sys.lhs,
        &mut sys.rhs,
        dir,
        pen,
        f,
        ctx.lever(j),
        ctx.sign,
    );
}

pub(super) fn stamp_gear_linear_sides(
    j: &AvbdJoint,
    h: usize,
    sides: (&GearSide, &GearSide),
    sys: &mut BodySystem,
) {
    let (sa, sb) = sides;
    let Some(f) = gear_live_force(j, sides) else {
        return;
    };
    for (side, coef) in [(sa, 1.0), (sb, j.gratio)] {
        if side.kind.is_angular() || (h != side.a && h != side.b) {
            continue;
        }
        let lsign = if h == side.a { -1.0 } else { 1.0 };
        let r_side = if h == side.a { side.ra } else { side.rb };
        AvbdEngine::stamp_row(
            &mut sys.lhs,
            &mut sys.rhs,
            side.axis,
            j.pen_l[0] * coef * coef,
            f * coef,
            r_side,
            lsign,
        );
    }
}

pub(super) fn stamp_linear_sixdof(j: &AvbdJoint, ctx: &JointPrimalCtx<'_>, sys: &mut BodySystem) {
    for (i, &e) in SIXDOF_FRAME.iter().enumerate() {
        stamp_linear_sixdof_axis(j, ctx, i, e, sys);
    }
}

pub(super) fn stamp_linear_sixdof_axis(
    j: &AvbdJoint,
    ctx: &JointPrimalCtx<'_>,
    i: usize,
    e: Vec3,
    sys: &mut BodySystem,
) {
    let dir = (ctx.a.orientation * e).normalize_or(e);
    let r_side = ctx.lever(j);
    let lsign = ctx.b_minus_a_sign();
    match j.six_lin[i] {
        AxisConfig::Free => {}
        AxisConfig::Locked => {
            let c = ((ctx.pb - ctx.pa) - ctx.a.orientation * j.dref).dot(dir);
            let f = j.pen_l[i] * c + j.lam_l[i];
            if row_live(c, f) {
                AvbdEngine::stamp_row(
                    &mut sys.lhs,
                    &mut sys.rhs,
                    dir,
                    j.pen_l[i],
                    f,
                    r_side,
                    lsign,
                );
            }
        }
        AxisConfig::Limited { min, max } => {
            let sep = ((ctx.pb - ctx.pa) - ctx.a.orientation * j.dref).dot(dir);
            let Some(lower) = warm_limit_state(sep, min, max, LIMIT_SLOP_LIN, j.sacc[i]) else {
                return;
            };
            let axis0 = (ctx.rot0_a * e).normalize_or(e);
            let initial = ((ctx.pb0 - ctx.pa0) - ctx.rot0_a * j.dref).dot(axis0);
            let c = regularized_limit(sep, initial, if lower { min } else { max }, lower);
            let f_raw = j.pen_l[i] * c + j.sacc[i];
            let f = if lower {
                f_raw.min(0.0)
            } else {
                f_raw.max(0.0)
            };
            if row_live(c, f) {
                AvbdEngine::stamp_row(
                    &mut sys.lhs,
                    &mut sys.rhs,
                    dir,
                    j.pen_l[i],
                    f,
                    r_side,
                    lsign,
                );
            }
        }
    }
}
