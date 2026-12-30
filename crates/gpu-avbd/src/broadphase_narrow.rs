//! Contact-manifold expansion for GPU broadphase.

use ornis_gpu_shader::{ReadWrite, Storage, length3};

use super::geom::{
    abs_v, q_apply, q_conj, q_inv, support_corner, v_add, v_dot, v_len2, v_scale, v_sub,
};
use super::{D_POINTS, D_POINTS_OFF, EXPAND_SLOP, HALF, MARGIN, MAX_POINTS, POINT_MATCH_DIST};

/// Support plane of a body along `normal` (CPU `support_plane`).
pub(super) fn support_plane(
    pos: [f32; 3],
    rot: [f32; 4],
    shape: u32,
    half: [f32; 3],
    normal: [f32; 3],
    witness: [f32; 3],
    sign: f32,
) -> f32 {
    if shape == 1u32 {
        let local = q_apply(q_conj(rot), normal);
        let extent =
            abs_v(local[0]) * half[0] + abs_v(local[1]) * half[1] + abs_v(local[2]) * half[2];
        v_dot(normal, pos) - sign * extent
    } else {
        v_dot(normal, witness)
    }
}

/// Append one manifold lever pair to the discovered record if distinct.
///
/// The lever count lives in the discovered record (`D_POINTS`), so no loop
/// phi carries it across the inlined manifold loops.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "manifold slot cap and lever word stride of the contact record"
pub(super) fn push_point(
    out: &Storage<f32, 0, 7, ReadWrite>,
    base: u32,
    ra_l: [f32; 3],
    rb_l: [f32; 3],
) {
    let count = out.load(base + D_POINTS) as u32;
    if count >= MAX_POINTS {
        return;
    }
    let mut p = 0u32;
    let mut duplicate = 0u32;
    while p < count {
        let at = base + D_POINTS_OFF + p * 6u32;
        let same_a = v_len2(v_sub(
            [out.load(at), out.load(at + 1u32), out.load(at + 2u32)],
            ra_l,
        )) < POINT_MATCH_DIST * POINT_MATCH_DIST;
        let same_b = v_len2(v_sub(
            [
                out.load(at + 3u32),
                out.load(at + 4u32),
                out.load(at + 5u32),
            ],
            rb_l,
        )) < POINT_MATCH_DIST * POINT_MATCH_DIST;
        if same_a && same_b {
            duplicate = 1u32;
        }
        p += 1u32;
    }
    if duplicate == 0u32 {
        let at = base + D_POINTS_OFF + count * 6u32;
        out.store(at, ra_l[0]);
        out.store(at + 1u32, ra_l[1]);
        out.store(at + 2u32, ra_l[2]);
        out.store(at + 3u32, rb_l[0]);
        out.store(at + 4u32, rb_l[1]);
        out.store(at + 5u32, rb_l[2]);
        out.store(base + D_POINTS, (count + 1u32) as f32);
    }
}

/// Append the qualifying support corners of one box side of the contact patch.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
// qual:allow(complexity, magic_numbers) reason: "corner loop bound and lever word stride of the contact patch"
pub(super) fn append_corners(
    out: &Storage<f32, 0, 7, ReadWrite>,
    base: u32,
    pos_a: [f32; 3],
    rot_a: [f32; 4],
    pos_b: [f32; 3],
    rot_b: [f32; 4],
    shape_side: u32,
    half_side: [f32; 3],
    normal: [f32; 3],
    witness: [f32; 3],
    sign: f32,
    pc: [f32; 3],
    patch: f32,
    slop: f32,
    plane_a: f32,
    plane_b: f32,
) {
    if shape_side != 1u32 {
        return;
    }
    let pos_side = if sign > 0.0 { pos_a } else { pos_b };
    let rot_side = if sign > 0.0 { rot_a } else { rot_b };
    let inv_a = q_inv(rot_a);
    let inv_b = q_inv(rot_b);
    let signed_n = v_scale(normal, sign);
    let mut k = 0u32;
    while k < 8u32 {
        let count = out.load(base + D_POINTS) as u32;
        let world = support_corner(k, pos_side, half_side, rot_side);
        let rel_c = v_sub(world, pc);
        let tang = v_sub(rel_c, v_scale(normal, v_dot(rel_c, normal)));
        let eligible = abs_v(v_dot(v_sub(world, witness), signed_n)) <= slop
            && length3(tang[0], tang[1], tang[2]) <= patch
            && count < MAX_POINTS;
        if eligible {
            let local_corner = [
                if (k & 4) != 0 {
                    half_side[0]
                } else {
                    -half_side[0]
                },
                if (k & 2) != 0 {
                    half_side[1]
                } else {
                    -half_side[1]
                },
                if (k & 1) != 0 {
                    half_side[2]
                } else {
                    -half_side[2]
                },
            ];
            let (ra_l, rb_l) = if sign > 0.0 {
                let pb_w = v_add(world, v_scale(normal, plane_b - v_dot(normal, world)));
                (local_corner, q_apply(inv_b, v_sub(pb_w, pos_b)))
            } else {
                let pa_w = v_add(world, v_scale(normal, plane_a - v_dot(normal, world)));
                (q_apply(inv_a, v_sub(pa_w, pos_a)), local_corner)
            };
            push_point(out, base, ra_l, rb_l);
        }
        k += 1u32;
    }
}

#[allow(clippy::too_many_arguments)]
/// Expand the contact patch (CPU `expand_contact_points`), writing levers
/// directly into the reserved discovered record.
#[inline(always)]
// qual:allow(complexity, magic_numbers) reason: "contact patch bounds and lever word stride of the manifold expansion"
pub(super) fn expand_contact_points(
    out: &Storage<f32, 0, 7, ReadWrite>,
    base: u32,
    pos_a: [f32; 3],
    rot_a: [f32; 4],
    shape_a: u32,
    half_a: [f32; 3],
    ra: f32,
    pos_b: [f32; 3],
    rot_b: [f32; 4],
    shape_b: u32,
    half_b: [f32; 3],
    rb: f32,
    pa: [f32; 3],
    pb: [f32; 3],
    normal: [f32; 3],
    signed: f32,
) {
    let pp = v_scale(v_add(pa, pb), HALF);
    let patch = ra.min(rb) + MARGIN;
    let pa_c = v_sub(pos_a, v_scale(normal, v_dot(v_sub(pos_a, pp), normal)));
    let pb_c = v_sub(pos_b, v_scale(normal, v_dot(v_sub(pos_b, pp), normal)));
    let plane_a = support_plane(pos_a, rot_a, shape_a, half_a, normal, pa, 1.0);
    let plane_b = support_plane(pos_b, rot_b, shape_b, half_b, normal, pb, -1.0);
    let slop = EXPAND_SLOP + (-signed).max(0.0);
    out.store(base + D_POINTS, 0.0f32);
    append_corners(
        out, base, pos_a, rot_a, pos_b, rot_b, shape_a, half_a, normal, pa, 1.0, pa_c, patch, slop,
        plane_a, plane_b,
    );
    append_corners(
        out, base, pos_a, rot_a, pos_b, rot_b, shape_b, half_b, normal, pb, -1.0, pb_c, patch,
        slop, plane_a, plane_b,
    );
    if out.load(base + D_POINTS) >= 2.0f32 && out.load(base + D_POINTS) < MAX_POINTS as f32 {
        let mid = if ra < rb {
            pa_c
        } else if rb < ra {
            pb_c
        } else {
            v_scale(v_add(pa_c, pb_c), HALF)
        };
        let pa_m = v_add(mid, v_scale(normal, plane_a - v_dot(normal, mid)));
        let pb_m = v_add(mid, v_scale(normal, plane_b - v_dot(normal, mid)));
        push_point(
            out,
            base,
            q_apply(q_inv(rot_a), v_sub(pa_m, pos_a)),
            q_apply(q_inv(rot_b), v_sub(pb_m, pos_b)),
        );
    }
    if out.load(base + D_POINTS) < 3.0f32 {
        push_point(
            out,
            base,
            q_apply(q_inv(rot_a), v_sub(pa, pos_a)),
            q_apply(q_inv(rot_b), v_sub(pb, pos_b)),
        );
    }
}
