//! Contact rows of the CPU colour-ordered reference.
//!
//! Mirrors the kernel's sphere-contact stamp for a particle side: separated
//! damper with the imminence gate, or normal plus friction rows with the
//! shared force projection ([`contact_force`]).

use super::{DOF, Sweep, VEC_EPS};
use crate::gpu::GpuAvbdPose;
use ornis_gpu_avbd::{
    ALPHA, C_EPS, MARGIN, PENALTY_MAX, SCENE_PAIR_A, SCENE_PAIR_B, SCENE_PAIR_POINT_COUNT,
    SCENE_PAIR_POINT_START, SCENE_PAIR_WORDS, SCENE_POINT_LAM, SCENE_POINT_PEN, SCENE_POINT_WORDS,
    contact_force,
};

use super::frame::{ContactFrame, LinearRow, dot3, pos0_of, row_live, stamp, vec3_at};

/// One packed contact side resolved for the sweeping vertex.
pub(super) struct PairSide {
    pub(super) sign: f32,
    pub(super) frame: ContactFrame,
    pub(super) point_start: usize,
    pub(super) point_count: usize,
    /// Step displacement of side A minus side B (zero spin on particles).
    pub(super) delta: [f32; 3],
    pub(super) inv_mass_sum: f32,
    pub(super) a_vel: [f32; 3],
    pub(super) b_vel: [f32; 3],
}

impl Sweep<'_> {
    /// Resolve pair `pair` for `vertex`, or `None` when it names another body.
    pub(super) fn pair_side(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        pair: usize,
        vertex: usize,
    ) -> Option<PairSide> {
        let base = pair * SCENE_PAIR_WORDS as usize;
        let a = words[base + SCENE_PAIR_A as usize] as u32 as usize;
        let other = words[base + SCENE_PAIR_B as usize] as u32 as usize;
        let is_a = a == vertex;
        if !is_a && other != vertex {
            return None;
        }
        let (a_pos, b_pos, a_pos0, b_pos0, a_vel, b_vel) = if is_a {
            (
                poses[vertex].position,
                poses[other].position,
                pos0_of(&self.systems[vertex]),
                pos0_of(&self.systems[other]),
                self.systems[vertex].state.velocity,
                self.systems[other].state.velocity,
            )
        } else {
            (
                poses[other].position,
                poses[vertex].position,
                pos0_of(&self.systems[other]),
                pos0_of(&self.systems[vertex]),
                self.systems[other].state.velocity,
                self.systems[vertex].state.velocity,
            )
        };
        Some(PairSide {
            sign: if is_a { 1.0 } else { -1.0 },
            frame: ContactFrame::load(words, base),
            point_start: words[base + SCENE_PAIR_POINT_START as usize] as u32 as usize,
            point_count: words[base + SCENE_PAIR_POINT_COUNT as usize] as u32 as usize,
            delta: [
                (a_pos[0] - a_pos0[0]) - (b_pos[0] - b_pos0[0]),
                (a_pos[1] - a_pos0[1]) - (b_pos[1] - b_pos0[1]),
                (a_pos[2] - a_pos0[2]) - (b_pos[2] - b_pos0[2]),
            ],
            inv_mass_sum: self.systems[a].mass.inv_mass + self.systems[other].mass.inv_mass,
            a_vel,
            b_vel,
        })
    }

    /// Stamp one point's rows into the 3×3 block of the sweeping vertex.
    pub(super) fn stamp_point(
        &self,
        h: &mut [f32; DOF * DOF],
        b: &mut [f32; DOF],
        words: &[f32],
        side: &PairSide,
        point: usize,
    ) {
        let frame = &side.frame;
        let point_base = self.points_off + (side.point_start + point) * SCENE_POINT_WORDS as usize;
        let lam = vec3_at(words, point_base + SCENE_POINT_LAM as usize);
        let pen = vec3_at(words, point_base + SCENE_POINT_PEN as usize);
        let touching = frame.gap <= 0.0;
        let c0 = if touching { frame.gap + MARGIN } else { 0.0 };
        let cn = c0 * (1.0 - ALPHA) + dot3(frame.n, side.delta);
        let base_row = LinearRow {
            axis: frame.n,
            sign: side.sign,
            pen: 0.0,
            force: 0.0,
        };
        if !touching {
            // Separated damper, mirroring the kernel's imminence gate and
            // reduced-mass stiffness.
            let approach = dot3(
                [
                    side.b_vel[0] - side.a_vel[0],
                    side.b_vel[1] - side.a_vel[1],
                    side.b_vel[2] - side.a_vel[2],
                ],
                frame.n,
            )
            .max(0.0);
            if frame.gap - approach * self.dt <= 0.0
                && cn.abs() >= C_EPS
                && side.inv_mass_sum > VEC_EPS
            {
                let npts = (side.point_count as f32).max(1.0);
                let m_red = 1.0 / side.inv_mass_sum;
                let pen_d = (2.0 * m_red / (self.dt * self.dt) / npts).min(PENALTY_MAX);
                let f_d = (pen_d * cn).min(0.0);
                stamp(
                    h,
                    b,
                    LinearRow {
                        pen: pen_d,
                        force: f_d,
                        ..base_row
                    },
                );
            }
            return;
        }
        let ct1 = dot3(frame.t1, side.delta);
        let ct2 = dot3(frame.t2, side.delta);
        let f = contact_force(cn, pen, lam, [ct1, ct2], frame.mu);
        for (axis, live, pen, force) in [
            (frame.n, row_live(cn, f[0]), pen[0], f[0]),
            (frame.t1, row_live(ct1, f[1]), pen[1], f[1]),
            (frame.t2, row_live(ct2, f[2]), pen[2], f[2]),
        ] {
            if live {
                stamp(
                    h,
                    b,
                    LinearRow {
                        axis,
                        pen,
                        force,
                        ..base_row
                    },
                );
            }
        }
    }
}
