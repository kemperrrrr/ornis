use super::frame::{ContactFrame, dot3, vec3_at};
use super::{FLAG_BIAS, LINEAR, Sweep};
use crate::gpu::GpuAvbdPose;
use ornis_gpu_avbd::{
    ALPHA, C_EPS, DUAL_BETA, MARGIN, PENALTY_MAX, SCENE_PAIR_DUAL_OWNER, SCENE_PAIR_WORDS,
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
        let hdr = super::frame::PairHeader::load(words, base);
        let (a, b) = (hdr.a, hdr.b);
        let frame = ContactFrame::load(words, base);
        let (point_start, point_count) = (hdr.point_start, hdr.point_count);
        let ranges = hdr.ranges;
        let weighted = ranges.a_count + ranges.b_count > 0;
        for point in 0..point_count {
            let point_base = self.points_off + (point_start + point) * SCENE_POINT_WORDS as usize;
            let delta = if weighted {
                let rb_local =
                    super::frame::point_rb_local(words, self.points_off, point_start + point);
                [
                    self.weighted_axis_delta(words, poses, ranges, b, rb_local, frame.n),
                    self.weighted_axis_delta(words, poses, ranges, b, rb_local, frame.t1),
                    self.weighted_axis_delta(words, poses, ranges, b, rb_local, frame.t2),
                ]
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
            dual_point(words, point_base, frame, delta, weighted);
        }
    }

    /// Axis displacement `(A − B)` along `u` of a weighted pair: particle side
    /// sums or the rigid material-anchor delta when `b_count == 0` (#629).
    // qual:allow(srp, max_parameters=6) reason: "CPU mirror of the shader helper: words, poses, side ranges, rigid body, anchor and axis"
    pub(super) fn weighted_axis_delta(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        ranges: super::frame::SideRanges,
        b_body: usize,
        rb_local: [f32; LINEAR],
        u: [f32; LINEAR],
    ) -> f32 {
        let a_delta = self.axis_delta(words, poses, ranges.a_start, ranges.a_count, u);
        let b_delta = if ranges.b_count == 0 {
            super::frame::rigid_anchor_delta(&self.systems[b_body], &poses[b_body], rb_local, u)
        } else {
            self.axis_delta(words, poses, ranges.b_start, ranges.b_count, u)
        };
        a_delta - b_delta
    }
}

/// One point's dual update, mirroring `update_point` for particle endpoints:
/// zero levers and zero spin, no rolling/torsion.
fn dual_point(
    words: &mut [f32],
    base: usize,
    frame: ContactFrame,
    delta: [f32; LINEAR],
    weighted: bool,
) {
    let residual = point_residual(frame, delta, weighted);
    commit_point(words, base, frame, residual);
}

/// Normal and tangential residuals of one point: the axis residual for a
/// weighted pair, the projected displacement for the legacy form.
fn point_residual(frame: ContactFrame, delta: [f32; LINEAR], weighted: bool) -> [f32; LINEAR] {
    let c0 = if frame.gap > 0.0 {
        0.0
    } else if weighted {
        frame.gap
    } else {
        frame.gap + MARGIN
    };
    let (dn, dt1, dt2) = if weighted {
        (delta[0], delta[1], delta[2])
    } else {
        (
            dot3(frame.n, delta),
            dot3(frame.t1, delta),
            dot3(frame.t2, delta),
        )
    };
    [c0 * (1.0 - ALPHA) + dn, dt1, dt2]
}

/// Project one point's force through the cone and commit its multipliers and
/// penalties (the shared rules of the legacy and weighted forms).
fn commit_point(words: &mut [f32], base: usize, frame: ContactFrame, residual: [f32; LINEAR]) {
    let (cn, ct1, ct2) = (residual[0], residual[1], residual[2]);
    let mut lam = vec3_at(words, base + SCENE_POINT_LAM as usize);
    let mut pen = vec3_at(words, base + SCENE_POINT_PEN as usize);
    let f = contact_force(cn, pen, lam, [ct1, ct2], frame.mu);
    let ft = [pen[1] * ct1 + lam[1], pen[2] * ct2 + lam[2]];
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
        && (ft[0] / bound[0]) * (ft[0] / bound[0]) + (ft[1] / bound[1]) * (ft[1] / bound[1]) <= 1.0;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// One touching point: the residual is the projected displacement and the
    /// cone commit writes a non-positive normal multiplier back.
    #[test]
    fn point_dual_commits_the_cone() {
        let mut words = vec![0.0f32; SCENE_POINT_WORDS as usize];
        for lane in 0..LINEAR {
            words[SCENE_POINT_PEN as usize + lane] = if lane == 0 { 100.0 } else { 10.0 };
        }
        let frame = ContactFrame {
            n: [0.0, 1.0, 0.0],
            t1: [1.0, 0.0, 0.0],
            t2: [0.0, 0.0, 1.0],
            mu: [0.5, 0.5],
            gap: -0.02,
        };
        let residual = point_residual(frame, [0.001, 0.0, 0.0], false);
        assert!(residual[0] < 0.0);
        commit_point(&mut words, 0, frame, residual);
        assert!(words[SCENE_POINT_LAM as usize] <= 0.0);
        dual_point(&mut words, 0, frame, [0.001, 0.0, 0.0], false);
    }
}
