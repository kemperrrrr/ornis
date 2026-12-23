use super::frame::{ContactFrame, dot3, vec3_at};
use super::{FLAG_BIAS, Sweep};
use crate::gpu::GpuAvbdPose;
use ornis_gpu_avbd::{
    ALPHA, C_EPS, DUAL_BETA, MARGIN, PENALTY_MAX, SCENE_PAIR_A, SCENE_PAIR_B,
    SCENE_PAIR_DUAL_OWNER, SCENE_PAIR_POINT_COUNT, SCENE_PAIR_POINT_START, SCENE_PAIR_WORDS,
    SCENE_POINT_LAM, SCENE_POINT_PEN, SCENE_POINT_STUCK, SCENE_POINT_WORDS, STICK_THRESH,
    contact_force,
};

impl Sweep<'_> {
    /// One pair's dual update: only the record marked as dual owner writes the
    /// shared point range, exactly like the kernel.
    pub(super) fn dual_pair(&self, words: &mut [f32], poses: &[GpuAvbdPose], pair: usize) {
        let base = pair * SCENE_PAIR_WORDS as usize;
        if words[base + SCENE_PAIR_DUAL_OWNER as usize] <= FLAG_BIAS {
            return;
        }
        let a = words[base + SCENE_PAIR_A as usize] as u32 as usize;
        let b = words[base + SCENE_PAIR_B as usize] as u32 as usize;
        let frame = ContactFrame::load(words, base);
        let point_start = words[base + SCENE_PAIR_POINT_START as usize] as u32 as usize;
        let point_count = words[base + SCENE_PAIR_POINT_COUNT as usize] as u32 as usize;
        let a_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize] as u32;
        let b_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize] as u32;
        let weighted = a_count + b_count > 0;
        let delta = if weighted {
            let a_start = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A as usize] as u32;
            let b_start = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B as usize] as u32;
            let axis = |u: [f32; 3]| {
                self.axis_delta(words, poses, a_start, a_count, u)
                    - self.axis_delta(words, poses, b_start, b_count, u)
            };
            [axis(frame.n), axis(frame.t1), axis(frame.t2)]
        } else {
            [
                (poses[a].position[0] - self.systems[a].pos0[0])
                    - (poses[b].position[0] - self.systems[b].pos0[0]),
                (poses[a].position[1] - self.systems[a].pos0[1])
                    - (poses[b].position[1] - self.systems[b].pos0[1]),
                (poses[a].position[2] - self.systems[a].pos0[2])
                    - (poses[b].position[2] - self.systems[b].pos0[2]),
            ]
        };
        for point in 0..point_count {
            self.dual_point(words, point_start, point, frame, delta, weighted);
        }
    }

    /// One point's dual update, mirroring `update_point` for particle
    /// endpoints: zero levers and zero spin, no rolling/torsion.
    pub(super) fn dual_point(
        &self,
        words: &mut [f32],
        point_start: usize,
        point: usize,
        frame: ContactFrame,
        delta: [f32; 3],
        weighted: bool,
    ) {
        let base = self.points_off + (point_start + point) * SCENE_POINT_WORDS as usize;
        let mut lam = vec3_at(words, base + SCENE_POINT_LAM as usize);
        let mut pen = vec3_at(words, base + SCENE_POINT_PEN as usize);
        let c0 = if frame.gap > 0.0 {
            0.0
        } else if weighted {
            frame.gap
        } else {
            frame.gap + MARGIN
        };
        let cn = c0 * (1.0 - ALPHA)
            + if weighted {
                delta[0]
            } else {
                dot3(frame.n, delta)
            };
        let ct1 = if weighted {
            delta[1]
        } else {
            dot3(frame.t1, delta)
        };
        let ct2 = if weighted {
            delta[2]
        } else {
            dot3(frame.t2, delta)
        };
        let ft = [pen[1] * ct1 + lam[1], pen[2] * ct2 + lam[2]];
        let f = contact_force(cn, pen, lam, [ct1, ct2], frame.mu);
        let mu_max = frame.mu[0].max(frame.mu[1]);
        let stuck = (ft[0] * ft[0] + ft[1] * ft[1]).sqrt() <= f[0].abs() * mu_max
            && (ct1 * ct1 + ct2 * ct2).sqrt() < STICK_THRESH;
        words[base + SCENE_POINT_STUCK as usize] = if stuck { 1.0 } else { 0.0 };
        let touching = frame.gap <= 0.0;
        if touching && cn.abs() >= C_EPS {
            lam[0] = f[0];
            if f[0] < 0.0 {
                pen[0] = (pen[0] + DUAL_BETA * cn.abs()).min(PENALTY_MAX);
            }
        }
        let bound = [f[0].abs() * frame.mu[0], f[0].abs() * frame.mu[1]];
        let within_cone = bound[0] > 0.0
            && bound[1] > 0.0
            && (ft[0] / bound[0]) * (ft[0] / bound[0]) + (ft[1] / bound[1]) * (ft[1] / bound[1])
                <= 1.0;
        if touching {
            lam[1] = f[1];
            lam[2] = f[2];
            if within_cone {
                if ct1.abs() >= C_EPS {
                    pen[1] = (pen[1] + DUAL_BETA * ct1.abs()).min(PENALTY_MAX);
                }
                if ct2.abs() >= C_EPS {
                    pen[2] = (pen[2] + DUAL_BETA * ct2.abs()).min(PENALTY_MAX);
                }
            }
        }
        for (lane, (lambda, penalty)) in lam.iter().zip(&pen).enumerate() {
            words[base + SCENE_POINT_LAM as usize + lane] = *lambda;
            words[base + SCENE_POINT_PEN as usize + lane] = *penalty;
        }
    }
}
