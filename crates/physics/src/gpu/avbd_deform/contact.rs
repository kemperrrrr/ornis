//! Contact rows of the CPU colour-ordered reference.
//!
//! Mirrors the kernel's sphere-contact stamp for a particle side: separated
//! damper with the imminence gate, or normal plus friction rows with the
//! shared force projection ([`contact_force`]).

use super::{DOF, LINEAR, SIDE_VERTEX, SIDE_WEIGHT, SIDE_WORDS, Sweep, VEC_EPS};
use crate::gpu::GpuAvbdPose;
use ornis_gpu_avbd::{
    ALPHA, C_EPS, MARGIN, PENALTY_MAX, SCENE_PAIR_A, SCENE_PAIR_B, SCENE_PAIR_POINT_COUNT,
    SCENE_PAIR_POINT_START, SCENE_PAIR_WORDS, SCENE_POINT_LAM, SCENE_POINT_PEN, SCENE_POINT_RB,
    SCENE_POINT_WORDS, contact_force, quat_apply,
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
    /// Weighted-side pair (#350 M4): `gap` is the exact Taylor `c0`.
    pub(super) weighted: bool,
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
        let a_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize] as u32;
        let b_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize] as u32;
        if a_count + b_count > 0 {
            return self.weighted_pair_side(words, poses, pair, vertex);
        }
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
            weighted: false,
        })
    }

    /// Weighted-side form of [`Self::pair_side`] (#350 M4): the participant's
    /// effective sign folds its weight, and the residual is the weighted side
    /// sum exactly like the CPU `SoftContact::residuals`.
    fn weighted_pair_side(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        pair: usize,
        vertex: usize,
    ) -> Option<PairSide> {
        let base = pair * SCENE_PAIR_WORDS as usize;
        let a_start = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A as usize] as u32;
        let a_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize] as u32;
        let b_start = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B as usize] as u32;
        let b_count = words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize] as u32;
        let b_body = words[base + SCENE_PAIR_B as usize] as u32 as usize;
        // Rigid side B (`b_count == 0`, #629): the rigid body is `b` and is not
        // in the particle side list, so it matches by vertex index with unit
        // weight and side-B sign `-1`, exactly like `stamp_weighted_contact`.
        let is_rigid = b_count == 0 && b_body == vertex;
        let mut weight = if is_rigid {
            1.0
        } else {
            self.side_weight(words, a_start, a_count, vertex as u32)
        };
        let mut sign = if is_rigid { -1.0 } else { 1.0 };
        if !is_rigid && weight == 0.0 {
            weight = self.side_weight(words, b_start, b_count, vertex as u32);
            sign = -1.0;
        }
        if weight == 0.0 {
            return None;
        }
        let frame = ContactFrame::load(words, base);
        let point_start = words[base + SCENE_PAIR_POINT_START as usize] as u32 as usize;
        let rb_local = self.point_rb_local(words, point_start);
        let axis = |u: [f32; LINEAR]| {
            self.axis_delta(words, poses, a_start, a_count, u)
                - self.side_b_axis_delta(words, poses, b_start, b_count, b_body, rb_local, u)
        };
        Some(PairSide {
            sign: sign * weight,
            frame,
            point_start,
            point_count: words[base + SCENE_PAIR_POINT_COUNT as usize] as u32 as usize,
            // For a weighted pair the three slots are the axis residuals
            // (normal, t1, t2), not a world-space delta.
            delta: [axis(frame.n), axis(frame.t1), axis(frame.t2)],
            inv_mass_sum: self.side_inv_mass(words, a_start, a_count)
                + self.side_inv_mass(words, b_start, b_count)
                + if b_count == 0 {
                    self.systems[b_body].mass.inv_mass
                } else {
                    0.0
                },
            a_vel: self.side_velocity(words, a_start, a_count),
            b_vel: if b_count == 0 {
                self.rigid_point_velocity(poses, b_body, rb_local)
            } else {
                self.side_velocity(words, b_start, b_count)
            },
            weighted: true,
        })
    }

    /// Material anchor `rb` of the point at `point_start` (#629).
    pub(super) fn point_rb_local(&self, words: &[f32], point_start: usize) -> [f32; LINEAR] {
        vec3_at(
            words,
            self.points_off + point_start * SCENE_POINT_WORDS as usize + SCENE_POINT_RB as usize,
        )
    }

    /// Axis displacement of side B of a weighted pair: particle side sum, or
    /// rigid material-anchor delta when `b_count == 0` (#629).
    pub(super) fn side_b_axis_delta(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        start: u32,
        count: u32,
        b_body: usize,
        rb_local: [f32; LINEAR],
        u: [f32; LINEAR],
    ) -> f32 {
        if count == 0 {
            self.rigid_anchor_delta(poses, b_body, rb_local, u)
        } else {
            self.axis_delta(words, poses, start, count, u)
        }
    }

    /// Rigid material-anchor displacement along `u` in the kernel's exact
    /// scalar order (`rigid_anchor_axis_delta`, #629).
    pub(super) fn rigid_anchor_delta(
        &self,
        poses: &[GpuAvbdPose],
        body: usize,
        rb_local: [f32; LINEAR],
        u: [f32; LINEAR],
    ) -> f32 {
        let system = &self.systems[body];
        let pos = poses[body].position;
        let pos0 = system.pos0;
        let ra_now = quat_apply(poses[body].orientation, rb_local);
        let ra0 = quat_apply(system.rot0, rb_local);
        dot3(
            u,
            [
                (pos[0] + ra_now[0]) - (pos0[0] + ra0[0]),
                (pos[1] + ra_now[1]) - (pos0[1] + ra0[1]),
                (pos[2] + ra_now[2]) - (pos0[2] + ra0[2]),
            ],
        )
    }

    /// Velocity of a rigid material anchor point `v + ω × r` (#629).
    pub(super) fn rigid_point_velocity(
        &self,
        poses: &[GpuAvbdPose],
        body: usize,
        rb_local: [f32; LINEAR],
    ) -> [f32; LINEAR] {
        let system = &self.systems[body];
        let r = quat_apply(poses[body].orientation, rb_local);
        let w = system.state.angular;
        let v = system.state.velocity;
        [
            v[0] + (w[1] * r[2] - w[2] * r[1]),
            v[1] + (w[2] * r[0] - w[0] * r[2]),
            v[2] + (w[0] * r[1] - w[1] * r[0]),
        ]
    }

    /// Weight of `vertex` on one weighted side.
    pub(super) fn side_weight(&self, words: &[f32], start: u32, count: u32, vertex: u32) -> f32 {
        let mut weight = 0.0;
        for entry in 0..count {
            let base = self.sides_off + (start + entry) as usize * SIDE_WORDS;
            if words[base + SIDE_VERTEX] as u32 == vertex {
                weight = words[base + SIDE_WEIGHT];
            }
        }
        weight
    }

    /// Weighted displacement of one side along `u`: `Σ w · u·(pos - pos0)`.
    ///
    /// The exact scalar accumulation order of the device kernel, so the
    /// weighted residual cannot drift by f32 association.
    pub(super) fn axis_delta(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        start: u32,
        count: u32,
        u: [f32; LINEAR],
    ) -> f32 {
        let mut delta = 0.0;
        for entry in 0..count {
            let base = self.sides_off + (start + entry) as usize * SIDE_WORDS;
            let vertex = words[base + SIDE_VERTEX] as u32 as usize;
            let weight = words[base + SIDE_WEIGHT];
            let pos = poses[vertex].position;
            let pos0 = pos0_of(&self.systems[vertex]);
            delta += weight
                * (u[0] * (pos[0] - pos0[0])
                    + u[1] * (pos[1] - pos0[1])
                    + u[2] * (pos[2] - pos0[2]));
        }
        delta
    }

    /// Weighted inverse mass `Σ w² inv_mass` of one side.
    pub(super) fn side_inv_mass(&self, words: &[f32], start: u32, count: u32) -> f32 {
        let mut inv = 0.0;
        for entry in 0..count {
            let base = self.sides_off + (start + entry) as usize * SIDE_WORDS;
            let vertex = words[base + SIDE_VERTEX] as u32 as usize;
            let weight = words[base + SIDE_WEIGHT];
            inv += weight * weight * self.systems[vertex].mass.inv_mass;
        }
        inv
    }

    /// Weighted velocity `Σ w velocity` of one side.
    pub(super) fn side_velocity(&self, words: &[f32], start: u32, count: u32) -> [f32; LINEAR] {
        let mut velocity = [0.0f32; LINEAR];
        for entry in 0..count {
            let base = self.sides_off + (start + entry) as usize * SIDE_WORDS;
            let vertex = words[base + SIDE_VERTEX] as u32 as usize;
            let weight = words[base + SIDE_WEIGHT];
            for (lane, slot) in velocity.iter_mut().enumerate() {
                *slot += weight * self.systems[vertex].state.velocity[lane];
            }
        }
        velocity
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
        let c0 = if !touching {
            0.0
        } else if side.weighted {
            // Weighted pairs store the exact Taylor point.
            frame.gap
        } else {
            frame.gap + MARGIN
        };
        let (dn, dt1, dt2) = if side.weighted {
            (side.delta[0], side.delta[1], side.delta[2])
        } else {
            (
                dot3(frame.n, side.delta),
                dot3(frame.t1, side.delta),
                dot3(frame.t2, side.delta),
            )
        };
        let cn = c0 * (1.0 - ALPHA) + dn;
        let base_row = LinearRow {
            axis: frame.n,
            sign: side.sign,
            pen: 0.0,
            force: 0.0,
        };
        if !touching {
            self.stamp_separated_point(h, b, side, frame, cn);
            return;
        }
        let ct1 = dt1;
        let ct2 = dt2;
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

    /// Separated-contact damper row: the kernel's imminence gate and
    /// reduced-mass one-step stopping stiffness.
    fn stamp_separated_point(
        &self,
        h: &mut [f32; DOF * DOF],
        b: &mut [f32; DOF],
        side: &PairSide,
        frame: &ContactFrame,
        cn: f32,
    ) {
        let approach = dot3(
            [
                side.b_vel[0] - side.a_vel[0],
                side.b_vel[1] - side.a_vel[1],
                side.b_vel[2] - side.a_vel[2],
            ],
            frame.n,
        )
        .max(0.0);
        if frame.gap - approach * self.dt > 0.0 || cn.abs() < C_EPS || side.inv_mass_sum <= VEC_EPS
        {
            return;
        }
        let npts = (side.point_count as f32).max(1.0);
        let m_red = 1.0 / side.inv_mass_sum;
        let pen = (2.0 * m_red / (self.dt * self.dt) / npts).min(PENALTY_MAX);
        let force = (pen * cn).min(0.0);
        stamp(
            h,
            b,
            LinearRow {
                axis: frame.n,
                sign: side.sign,
                pen,
                force,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{
        GpuAvbdMultiSystem, GpuAvbdPose, GpuContactPair, GpuContactPoint, GpuContactScene,
        GpuContactSide, GpuPairSides,
    };

    /// The weighted side helpers reproduce the kernel's scalar sums: weights,
    /// reduced inverse mass, weighted velocity and per-axis displacement.
    #[test]
    fn weighted_side_helpers_match_the_kernel_sums() {
        let systems = [
            GpuAvbdMultiSystem::from_particle(
                1.0,
                0.1,
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
            ),
            GpuAvbdMultiSystem::from_particle(
                1.0,
                0.1,
                [0.0, 2.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
            ),
            GpuAvbdMultiSystem::from_particle(
                1.0,
                0.1,
                [0.0, 0.0, 4.0],
                [0.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ),
        ];
        let poses = [
            GpuAvbdPose::new([0.5, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
            GpuAvbdPose::new([1.5, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]),
            GpuAvbdPose::new([0.0, 1.5, 0.0], [0.0, 0.0, 0.0, 1.0]),
        ];
        let pair = GpuContactPair {
            a: 0,
            b: 1,
            n: [0.0, 1.0, 0.0],
            mu: [0.5, 0.5],
            gap: -0.01,
            point_start: 0,
            point_count: 1,
            t1: [1.0, 0.0, 0.0],
            mu_roll: 0.0,
            mu_spin: 0.0,
        };
        let point = GpuContactPoint {
            ra: [0.0; 3],
            rb: [0.0; 3],
            lam: [0.0; 3],
            pen: [100.0, 10.0, 10.0],
            stuck: false,
            roll_lam: [0.0; 3],
        };
        let mut scene = GpuContactScene::pack(&[pair], &[point]).expect("scene");
        scene
            .attach_sides(
                &[GpuPairSides {
                    a_start: 0,
                    a_count: 1,
                    b_start: 1,
                    b_count: 2,
                }],
                &[
                    GpuContactSide {
                        vertex: 0,
                        weight: 1.0,
                    },
                    GpuContactSide {
                        vertex: 1,
                        weight: 0.5,
                    },
                    GpuContactSide {
                        vertex: 2,
                        weight: 0.5,
                    },
                ],
            )
            .expect("sides");
        let sweep = Sweep {
            systems: &systems,
            points_off: scene.points_off,
            elements_off: scene.elements_off,
            sides_off: scene.sides_off,
            dt: 1.0 / 60.0,
        };
        let words = &scene.words;
        assert_eq!(sweep.side_weight(words, 0, 1, 0), 1.0);
        assert_eq!(sweep.side_weight(words, 1, 2, 2), 0.5);
        assert_eq!(sweep.side_weight(words, 1, 2, 0), 0.0);
        assert_eq!(sweep.side_inv_mass(words, 0, 1), 1.0);
        assert_eq!(sweep.side_inv_mass(words, 1, 2), 0.5);
        assert_eq!(sweep.side_velocity(words, 0, 1), [1.0, 0.0, 0.0]);
        assert_eq!(sweep.side_velocity(words, 1, 2), [0.0, 1.0, 2.0]);
        // Axis displacement A - B along `u`: the pose delta of each side.
        let axis = [0.0, 1.0, 0.0];
        let delta_a = sweep.axis_delta(words, &poses, 0, 1, axis);
        let delta_b = sweep.axis_delta(words, &poses, 1, 2, axis);
        assert_eq!(delta_a, 0.0);
        assert_eq!(delta_b, 0.5 * (0.0 - 0.0) + 0.5 * (1.5 - 1.0));
        let side = sweep
            .weighted_pair_side(words, &poses, 0, 1)
            .expect("participant");
        assert_eq!(side.sign, -0.5);
        assert_eq!(side.delta[0], delta_a - delta_b);
        // Exercise both primal stamps: the weighted point row and the
        // separated-contact damper.
        let mut h = [0.0f32; DOF * DOF];
        let mut b = [0.0f32; DOF];
        sweep.stamp_point(&mut h, &mut b, words, &side, 0);
        sweep.stamp_separated_point(&mut h, &mut b, &side, &side.frame, 0.001);
        assert!(h[0] > 0.0);
    }
}
