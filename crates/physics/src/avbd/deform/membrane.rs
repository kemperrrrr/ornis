//! StVK cloth membrane triangle.

use glam::Vec3;

use super::math::clamp_psd_2;
use super::{AXES, HALF, TRI_VERTS};

/// StVK membrane triangle: rest inverse 2x2 frame, rest area and Lamé
/// parameters (surface units).
#[derive(Clone, Debug)]
pub(super) struct Membrane {
    /// Particle indices.
    pub(super) v: [u32; TRI_VERTS],
    /// Inverse of the 2x2 rest edge matrix (columns `x1-x0`, `x2-x0` in the
    /// triangle's rest plane).
    pub(super) dm_inv: [[f32; 2]; 2],
    /// Rest area (m^2).
    pub(super) rest_area: f32,
    /// Shear modulus (N/m for a surface).
    pub(super) mu: f32,
    /// First Lamé parameter (N/m).
    pub(super) lambda: f32,
}

/// Shared per-configuration membrane quantities (computed once per visit,
/// used by both the energy and the vertex block).
struct MembraneState {
    /// Columns of `F = Ds Dm^-1`.
    f: [Vec3; 2],
    /// Material tangent `S = 2 mu E + lambda tr(E) I`.
    s: [[f32; 2]; 2],
    /// `P = F S` columns.
    p: [Vec3; 2],
    energy: f32,
}

impl Membrane {
    /// Evaluate the shared state at positions `x`.
    fn state(&self, x: &[Vec3]) -> MembraneState {
        let p = [
            x[self.v[0] as usize],
            x[self.v[1] as usize],
            x[self.v[2] as usize],
        ];
        let ds = [p[1] - p[0], p[2] - p[0]];
        let m = self.dm_inv;
        let f = [
            ds[0] * m[0][0] + ds[1] * m[1][0],
            ds[0] * m[0][1] + ds[1] * m[1][1],
        ];
        let a00 = f[0].dot(f[0]);
        let a01 = f[0].dot(f[1]);
        let a11 = f[1].dot(f[1]);
        let e00 = HALF * (a00 - 1.0);
        let e01 = HALF * a01;
        let e11 = HALF * (a11 - 1.0);
        let tr = e00 + e11;
        let two_mu = 2.0 * self.mu;
        let s = [
            [two_mu * e00 + self.lambda * tr, two_mu * e01],
            [two_mu * e01, two_mu * e11 + self.lambda * tr],
        ];
        MembraneState {
            f,
            s,
            p: [
                f[0] * s[0][0] + f[1] * s[1][0],
                f[0] * s[0][1] + f[1] * s[1][1],
            ],
            energy: self.rest_area
                * (self.mu * (e00 * e00 + 2.0 * e01 * e01 + e11 * e11)
                    + HALF * self.lambda * tr * tr),
        }
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        self.state(x).energy
    }

    /// Gradient and PSD Hessian block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        let st = self.state(x);
        let m = self.dm_inv;
        // Rest-frame rows: r1/r2 are the rows of Dm^-1, r0 the negative sum
        // (translation invariance of F = sum_a x_a (x) r_a).
        let r1 = [m[0][0], m[0][1]];
        let r2 = [m[1][0], m[1][1]];
        let ra = match local {
            0 => [-r1[0] - r2[0], -r1[1] - r2[1]],
            1 => r1,
            _ => r2,
        };
        // Clamp the material tangent to PSD: StVK's geometric term goes
        // indefinite under compression and VBD's block solve needs a PSD
        // block. Clamping S (not the assembled block) keeps the geometric
        // part intact and costs one 2x2 eigen-clamp.
        let s = clamp_psd_2(st.s);
        let fr = st.f[0] * ra[0] + st.f[1] * ra[1];
        let rs = ra[0] * (s[0][0] * ra[0] + s[0][1] * ra[1])
            + ra[1] * (s[1][0] * ra[0] + s[1][1] * ra[1]);
        let rr = ra[0] * ra[0] + ra[1] * ra[1];
        let mut hess = [[0.0f32; AXES]; AXES];
        for (i, row) in hess.iter_mut().enumerate() {
            for (j, slot) in row.iter_mut().enumerate() {
                let ff = st.f[0][i] * st.f[0][j] + st.f[1][i] * st.f[1][j];
                *slot = self.rest_area
                    * (if i == j { rs } else { 0.0 }
                        + self.mu * rr * ff
                        + (self.mu + self.lambda) * fr[i] * fr[j]);
            }
        }
        (hess, (st.p[0] * ra[0] + st.p[1] * ra[1]) * self.rest_area)
    }
}
