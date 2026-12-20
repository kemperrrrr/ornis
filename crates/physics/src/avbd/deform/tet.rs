//! Neo-Hookean tetrahedron.
//!
//! # Inversion and singular configurations
//!
//! `det F` is floored at [`J_MIN`]: below it the force uses the clamped
//! determinant together with the true `F^-T`, so it is a guard rather than
//! the exact gradient of the clamped energy. A singular `F` makes the element
//! inert (zero energy and force) for that evaluation instead of producing
//! NaN. Both are temporary inversion handling; an inversion-free formulation
//! is a measured option from #349 (Planar-DAT).

use glam::Vec3;

use super::math::{det_3, frobenius_sq, invert_3, psd_project_3, transpose_3};
use super::{AXES, HALF, TET_VERTS};
use crate::avbd::rows::mat3_vec;

/// Floor on `det F` for the Neo-Hookean force/Hessian: inversion handling is
/// deferred (an inversion-free formulation is a measured option from
/// `avbd-deform-2`), so the clamped determinant keeps the log and `F^-T`
/// finite instead of blowing up through a flipped element.
const J_MIN: f32 = 0.05;
/// Ambient dimension as a float (`||F||^2 - 3` in the Neo-Hookean energy).
const SPACE_DIM: f32 = 3.0;

/// Neo-Hookean tetrahedron: rest inverse 3x3 frame, rest volume and Lamé
/// parameters.
#[derive(Clone, Debug)]
pub(super) struct Tet {
    /// Particle indices.
    pub(super) v: [u32; TET_VERTS],
    /// Inverse of the rest edge matrix (columns `x1-x0`, `x2-x0`, `x3-x0`).
    pub(super) dm_inv: [[f32; AXES]; AXES],
    /// Rest volume (m^3).
    pub(super) rest_volume: f32,
    /// Shear modulus.
    pub(super) mu: f32,
    /// First Lamé parameter.
    pub(super) lambda: f32,
}

/// Shared per-configuration tet quantities.
struct TetState {
    /// Rest-frame rows (r0 = negative sum: translation invariance).
    r: [Vec3; TET_VERTS],
    /// Clamped inverse transpose `F^-T`.
    f_inv_t: [[f32; AXES]; AXES],
    /// Clamped determinant.
    j: f32,
    /// First Piola-Kirchhoff stress.
    p_mat: [[f32; AXES]; AXES],
    energy: f32,
}

impl Tet {
    /// Evaluate the shared state at positions `x` (`None` for a singular F).
    fn state(&self, x: &[Vec3]) -> Option<TetState> {
        let p = [
            x[self.v[0] as usize],
            x[self.v[1] as usize],
            x[self.v[2] as usize],
            x[self.v[3] as usize],
        ];
        let m = self.dm_inv;
        let r = [
            Vec3::new(
                -m[0][0] - m[1][0] - m[2][0],
                -m[0][1] - m[1][1] - m[2][1],
                -m[0][2] - m[1][2] - m[2][2],
            ),
            Vec3::from(m[0]),
            Vec3::from(m[1]),
            Vec3::from(m[2]),
        ];
        // F = sum_a x_a (x) r_a, stored row-major f[row][col].
        let mut f = [[0.0f32; AXES]; AXES];
        for a in 0..TET_VERTS {
            let pa = p[a];
            let ra = r[a];
            for c in 0..AXES {
                f[0][c] += pa.x * ra[c];
                f[1][c] += pa.y * ra[c];
                f[2][c] += pa.z * ra[c];
            }
        }
        let j = det_3(f).max(J_MIN);
        let f_inv_t = transpose_3(invert_3(f)?);
        let energy = self.rest_volume
            * (HALF * self.mu * (frobenius_sq(f) - SPACE_DIM) - self.mu * j.ln()
                + HALF * self.lambda * (j - 1.0) * (j - 1.0));
        // P = mu (F - F^-T) + lambda (J-1) J F^-T.
        let mut p_mat = [[0.0f32; AXES]; AXES];
        let vol = self.lambda * (j - 1.0) * j;
        for i in 0..AXES {
            for c in 0..AXES {
                p_mat[i][c] = self.mu * (f[i][c] - f_inv_t[i][c]) + vol * f_inv_t[i][c];
            }
        }
        Some(TetState {
            r,
            f_inv_t,
            j,
            p_mat,
            energy,
        })
    }

    /// Element energy at positions `x`.
    pub(super) fn energy(&self, x: &[Vec3]) -> f32 {
        self.state(x).map_or(0.0, |s| s.energy)
    }

    /// Gradient and PSD block of local vertex `local`.
    pub(super) fn vertex_terms(&self, x: &[Vec3], local: usize) -> ([[f32; AXES]; AXES], Vec3) {
        let Some(st) = self.state(x) else {
            return ([[0.0f32; AXES]; AXES], Vec3::ZERO);
        };
        let ra = st.r[local];
        let grad = mat3_vec(st.p_mat, ra) * self.rest_volume;
        let mut hess = [[0.0f32; AXES]; AXES];
        for col in 0..AXES {
            // dF = e_col (x) r_a.
            let mut df = [[0.0f32; AXES]; AXES];
            for i in 0..AXES {
                df[i][col] = ra[i];
            }
            let q = material_hessian_apply(st.f_inv_t, st.j, df, self.mu, self.lambda);
            for i in 0..AXES {
                hess[i][col] =
                    self.rest_volume * (q[i][0] * ra[0] + q[i][1] * ra[1] + q[i][2] * ra[2]);
            }
        }
        (psd_project_3(hess), grad)
    }
}

/// Neo-Hookean material tangent applied to one variation `df`:
/// `A[dF] = mu dF + (mu - lambda J (J-1)) F^-T dF^T F^-T
///          + lambda J (2J-1) (F^-T : dF) F^-T`.
fn material_hessian_apply(
    f_inv_t: [[f32; AXES]; AXES],
    j: f32,
    df: [[f32; AXES]; AXES],
    mu: f32,
    lambda: f32,
) -> [[f32; AXES]; AXES] {
    let dft = transpose_3(df);
    let inv_term = super::math::mat_mul_3(super::math::mat_mul_3(f_inv_t, dft), f_inv_t);
    let mut trace = 0.0f32;
    for i in 0..AXES {
        for k in 0..AXES {
            trace += f_inv_t[i][k] * df[i][k];
        }
    }
    let mut out = [[0.0f32; AXES]; AXES];
    let inv_coef = mu - lambda * j * (j - 1.0);
    let tr_coef = lambda * j * (2.0 * j - 1.0) * trace;
    for i in 0..AXES {
        for k in 0..AXES {
            out[i][k] = mu * df[i][k] + inv_coef * inv_term[i][k] + tr_coef * f_inv_t[i][k];
        }
    }
    out
}
