//! Contact rows in the AVBD iteration: the particle sweep wiring, the
//! dual update, warm start and the rigid-side stamp.

use glam::Vec3;

use super::{ParticleRef, SoftContact, SoftContactView, contact_tangents};
use crate::avbd::rows::row_live;
use crate::avbd::{AvbdEngine, BETA, C_EPS, DT_STEP, PENALTY_MAX, SPATIAL_DOF};

impl AvbdEngine {
    /// One particle sweep per deformable body, with its contact rows, in
    /// registry order. The flat snapshot is refreshed after each body so
    /// cross-body contacts see the Gauss-Seidel order exactly.
    pub(crate) fn deform_contact_sweep(&mut self) {
        self.refresh_deform_positions();
        let n = self.deformables.len();
        for bi in 0..n {
            {
                let view = SoftContactView {
                    contacts: &self.soft_contacts,
                    csr: &self.soft_particle_csr,
                    body: bi,
                    positions: &self.deform_positions,
                    prev: &self.deform_prev,
                    base: &self.deform_base,
                    rigid: &self.bodies,
                    pos0: &self.pos0,
                    rot0: &self.rot0,
                };
                self.deformables[bi].solve_sweep_with_contacts(DT_STEP, &view);
            }
            let start = self.deform_base[bi] as usize;
            let end = start + self.deformables[bi].particle_count();
            if let Some(slot) = self.deform_positions.get_mut(start..end) {
                slot.copy_from_slice(&self.deformables[bi].positions);
            }
        }
    }

    /// Dual update of every soft contact (same rules as the rigid pair
    /// point dual, gated on a live normal violation).
    // qual:allow(iosp) reason: "dual pass: evaluate the shared residual, project the force through the cone, then commit lambda/penalty"
    pub(crate) fn soft_contact_dual_update(&mut self) {
        for c in self.soft_contacts.iter_mut() {
            let anchor = c.rigid.map(|r| r.anchor).unwrap_or(Vec3::ZERO);
            let (cn, ct1, ct2) = c.residuals(
                |p| self.deformables[p.body as usize].positions[p.particle as usize],
                |p| self.deformables[p.body as usize].prev_positions[p.particle as usize],
                |id| {
                    let b = &self.bodies[id as usize];
                    (
                        b.position + b.orientation * anchor,
                        self.pos0[id as usize] + self.rot0[id as usize] * anchor,
                    )
                },
            );
            c.gap = cn;
            if !c.touching {
                continue;
            }
            let f = Self::contact_force(cn, c.pen, c.lam, [ct1, ct2], c.mu);
            if cn.abs() >= C_EPS {
                c.lam[0] = f[0];
                if f[0] < 0.0 {
                    c.pen[0] = (c.pen[0] + BETA * cn.abs()).min(PENALTY_MAX);
                }
            }
            commit_friction(c, ct1, ct2, f);
        }
    }

    /// Eq. 19 warm-start decay for the soft contact duals.
    pub(crate) fn soft_contact_warmstart(&mut self) {
        for c in &mut self.soft_contacts {
            for k in 0..c.lam.len() {
                c.lam[k] *= crate::avbd::ALPHA * crate::avbd::GAMMA;
                c.pen[k] =
                    (c.pen[k] * crate::avbd::GAMMA).clamp(crate::avbd::PENALTY_MIN, PENALTY_MAX);
            }
        }
    }

    /// Rigid-side rows of the particle-rigid contacts naming body `h`.
    // qual:allow(iosp) reason: "rigid-side row assembly: evaluate the residual, project the force, stamp normal and friction rows"
    pub(crate) fn stamp_soft_contact_rows(
        &self,
        h: usize,
        lhs: &mut [[f32; SPATIAL_DOF]; SPATIAL_DOF],
        rhs: &mut [f32; SPATIAL_DOF],
    ) {
        for &ci in self.soft_rigid_csr.range(h) {
            let c = &self.soft_contacts[ci as usize];
            let Some(rigid) = c.rigid else {
                continue;
            };
            if rigid.body as usize != h {
                continue;
            }
            let anchor = rigid.anchor;
            let (cn, ct1, ct2) = c.residuals(
                |p| self.particle_position(p),
                |p| self.prev_particle_position(p),
                |id| {
                    let b = &self.bodies[id as usize];
                    (
                        b.position + b.orientation * anchor,
                        self.pos0[id as usize] + self.rot0[id as usize] * anchor,
                    )
                },
            );
            let r = self.bodies[h].orientation * anchor;
            if !c.touching {
                let pen = c.damper_pen;
                let f = (pen * cn).min(0.0);
                if pen > 0.0 && f != 0.0 {
                    Self::stamp_row(lhs, rhs, c.n, pen, f, r, -1.0);
                }
                continue;
            }
            let f = Self::contact_force(cn, c.pen, c.lam, [ct1, ct2], c.mu);
            let (t1, t2) = contact_tangents(c.n);
            for (axis, pen, force, cv) in [
                (c.n, c.pen[0], f[0], cn),
                (t1, c.pen[1], f[1], ct1),
                (t2, c.pen[2], f[2], ct2),
            ] {
                if row_live(cv, force) {
                    Self::stamp_row(lhs, rhs, axis, pen, force, r, -1.0);
                }
            }
        }
    }

    /// World position of a registry particle.
    fn particle_position(&self, p: ParticleRef) -> Vec3 {
        self.deformables
            .get(p.body as usize)
            .and_then(|b| b.positions.get(p.particle as usize))
            .copied()
            .unwrap_or(Vec3::ZERO)
    }

    /// Step-start position of a registry particle.
    fn prev_particle_position(&self, p: ParticleRef) -> Vec3 {
        self.deformables
            .get(p.body as usize)
            .and_then(|b| b.prev_positions.get(p.particle as usize))
            .copied()
            .unwrap_or(Vec3::ZERO)
    }

    /// Mark rigid bodies held by a touching soft contact as supported, so
    /// sleep never freezes a body that cloth is actually holding up.
    pub(crate) fn soft_contact_support(&self, supported: &mut [bool]) {
        for c in &self.soft_contacts {
            if c.gap > 0.0 || !c.touching {
                continue;
            }
            if let Some(r) = c.rigid
                && let Some(slot) = supported.get_mut(r.body as usize)
            {
                *slot = true;
            }
        }
    }
}

/// Commit the tangential multipliers and ramp their penalties inside the
/// Coulomb ellipse (mirrors the rigid pair point dual).
fn commit_friction(c: &mut SoftContact, ct1: f32, ct2: f32, f: [f32; 3]) {
    let b1 = f[0].abs() * c.mu[0];
    let b2 = f[0].abs() * c.mu[1];
    let ft = [c.pen[1] * ct1 + c.lam[1], c.pen[2] * ct2 + c.lam[2]];
    let s = if b1 > 0.0 && b2 > 0.0 {
        (ft[0] / b1) * (ft[0] / b1) + (ft[1] / b2) * (ft[1] / b2)
    } else {
        f32::INFINITY
    };
    c.lam[1] = f[1];
    c.lam[2] = f[2];
    if s <= 1.0 {
        if ct1.abs() >= C_EPS {
            c.pen[1] = (c.pen[1] + BETA * ct1.abs()).min(PENALTY_MAX);
        }
        if ct2.abs() >= C_EPS {
            c.pen[2] = (c.pen[2] + BETA * ct2.abs()).min(PENALTY_MAX);
        }
    }
}
