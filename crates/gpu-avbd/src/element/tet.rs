//! Neo-Hookean tetrahedron: shared state, energy and per-vertex block.
//!
//! Called by the CPU sweep and the device kernel (tet pass); the formulas are
//! the one implementation both run.
//!
//! # Inversion and singular configurations
//!
//! `det F` is floored at [`J_MIN`]: below it the force uses the clamped
//! determinant together with the true `F^-T`, so it is a guard rather than the
//! exact gradient of the clamped energy. A singular `F` makes the element inert
//! (zero energy and force) instead of producing NaN. Both are temporary
//! inversion handling; an inversion-free formulation is a measured option from
//! #349 (Planar-DAT).

use ornis_gpu_shader::ln;
use ornis_gpu_shader::sqrt;

use crate::math::{det_3, frobenius_sq, invert_3, is_invertible_3, psd_project_3, transpose_3};
use crate::{ELEMENT_TET_DM_INV, ELEMENT_TET_LAMBDA, ELEMENT_TET_MU, ELEMENT_TET_REST_VOLUME};

use super::{AXES, ELEMENT_PAYLOAD_WORDS, HALF, MAX_ELEMENT_VERTICES};

/// Floor on `det F` for the Neo-Hookean force/Hessian: inversion handling is
/// deferred (an inversion-free formulation is a measured option from
/// `avbd-deform-2`), so the clamped determinant keeps the log and `F^-T`
/// finite instead of blowing up through a flipped element.
pub const J_MIN: f32 = 0.05;
/// Ambient dimension as a float (`||F||^2 - 3` in the Neo-Hookean energy).
const SPACE_DIM: f32 = 3.0;

/// Decode the packed 3x3 rest inverse of a tet (row-major, nine words).
pub(super) fn payload_dm_inv(payload: &[f32; ELEMENT_PAYLOAD_WORDS]) -> [[f32; AXES]; AXES] {
    let base = ELEMENT_TET_DM_INV as usize;
    [
        [payload[base], payload[base + 1], payload[base + 2]],
        [payload[base + 3], payload[base + 4], payload[base + 5]],
        [payload[base + 6], payload[base + 7], payload[base + 8]],
    ]
}

/// Rest-frame rows `r_a`: rows `1..3` of `Dm^-1`, row `0` their negative sum
/// (translation invariance of `F = sum_a x_a (x) r_a`).
fn rest_rows(dm_inv: [[f32; AXES]; AXES]) -> [[f32; AXES]; MAX_ELEMENT_VERTICES] {
    let mut r = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
    let mut lane = 0usize;
    while lane < AXES {
        r[0][lane] = -dm_inv[0][lane] - dm_inv[1][lane] - dm_inv[2][lane];
        r[1][lane] = dm_inv[0][lane];
        r[2][lane] = dm_inv[1][lane];
        r[3][lane] = dm_inv[2][lane];
        lane += 1;
    }
    r
}

/// Deformation gradient `F = sum_a x_a (x) r_a`, stored row-major
/// `f[row][col]`.
///
/// The four vertex terms are spelled out with constant vertex indices: a
/// dynamic row index of a local aggregate is outside the llvm2gpu subset.
fn frame(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    r: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    f: &mut [[f32; AXES]; AXES],
) {
    let mut col = 0usize;
    while col < AXES {
        let r0 = r[0][col];
        let r1 = r[1][col];
        let r2 = r[2][col];
        let r3 = r[3][col];
        f[0][col] = x[0][0] * r0 + x[1][0] * r1 + x[2][0] * r2 + x[3][0] * r3;
        f[1][col] = x[0][1] * r0 + x[1][1] * r1 + x[2][1] * r2 + x[3][1] * r3;
        f[2][col] = x[0][2] * r0 + x[1][2] * r1 + x[2][2] * r2 + x[3][2] * r3;
        col += 1;
    }
}

/// Clamped determinant `J = max(det F, J_MIN)`.
fn clamped_j(f: [[f32; AXES]; AXES]) -> f32 {
    det_3(f).max(J_MIN)
}

/// Neo-Hookean tet energy at `x` (`0` for a singular `F`).
pub fn tet_energy(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    dm_inv: [[f32; AXES]; AXES],
    rest_volume: f32,
    mu: f32,
    lambda: f32,
) -> f32 {
    let r = rest_rows(dm_inv);
    let mut f = [[0.0f32; AXES]; AXES];
    frame(x, &r, &mut f);
    let mut energy = 0.0f32;
    if is_invertible_3(f) {
        let j = clamped_j(f);
        energy = rest_volume
            * (HALF * mu * (frobenius_sq(f) - SPACE_DIM) - mu * ln(j)
                + HALF * lambda * (j - 1.0) * (j - 1.0));
    }
    energy
}

/// Diagnostic rows of one tet: `[J - 1, sqrt(I_C / 3) - 1]` (volume ratio and
/// mean stretch, both zero at rest); returns `2`.
pub(super) fn tet_rows(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    c: &mut [f32; MAX_ELEMENT_VERTICES],
) -> u32 {
    let dm_inv = payload_dm_inv(payload);
    let r = rest_rows(dm_inv);
    let mut f = [[0.0f32; AXES]; AXES];
    frame(x, &r, &mut f);
    c[0] = clamped_j(f) - 1.0;
    c[1] = sqrt(frobenius_sq(f) / SPACE_DIM) - 1.0;
    2
}

/// One vertex's rest-frame row `r_a`, selected with constant indices.
///
/// A dynamic row index of a local aggregate is outside the llvm2gpu subset;
/// every branch writes all three lanes, so each lane becomes one `select`.
fn vertex_row(r: &[[f32; AXES]; MAX_ELEMENT_VERTICES], local: u32) -> [f32; AXES] {
    let mut ra = [0.0f32; AXES];
    if local == 0 {
        ra[0] = r[0][0];
        ra[1] = r[0][1];
        ra[2] = r[0][2];
    } else if local == 1 {
        ra[0] = r[1][0];
        ra[1] = r[1][1];
        ra[2] = r[1][2];
    } else if local == 2 {
        ra[0] = r[2][0];
        ra[1] = r[2][1];
        ra[2] = r[2][2];
    } else {
        ra[0] = r[3][0];
        ra[1] = r[3][1];
        ra[2] = r[3][2];
    }
    ra
}

/// Gradient and PSD Hessian block of one tet vertex.
///
/// Shared per-kind entry: the CPU sweep (through
/// [`element_vertex`](super::element_vertex)) and the device kernel (which
/// calls this directly in its tet pass) run this exact function. A singular
/// deformation gradient leaves the block zero (inert, never NaN).
///
/// # Hessian
///
/// For the variation `dF = e_col (x) r_a` of one vertex the Neo-Hookean
/// tangent contracted twice with `r_a` is
/// `H[i][col] = V (mu |ra|^2 delta_icol + (mu + lambda J^2) fra_i fra_col)`
/// with `fra = F^-T r_a` (the material is isotropic, so the deviatoric and
/// volumetric terms collapse into one rank-one update). The nine entries are
/// written with constant indices, then the block is PSD-projected.
pub fn tet_vertex(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    local: u32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    let dm_inv = payload_dm_inv(payload);
    let rest_volume = payload[ELEMENT_TET_REST_VOLUME as usize];
    let mu = payload[ELEMENT_TET_MU as usize];
    let lambda = payload[ELEMENT_TET_LAMBDA as usize];
    let r = rest_rows(dm_inv);
    let mut f = [[0.0f32; AXES]; AXES];
    frame(x, &r, &mut f);
    let j = clamped_j(f);
    let mut f_inv_t = [[0.0f32; AXES]; AXES];
    let ok = invert_3(f, &mut f_inv_t);
    f_inv_t = transpose_3(f_inv_t);
    let ra = vertex_row(&r, local);
    let mask = if ok { 1.0 } else { 0.0 };
    // P = mu (F - F^-T) + lambda (J-1) J F^-T, row by row.
    let vol = lambda * (j - 1.0) * j;
    let p00 = mu * (f[0][0] - f_inv_t[0][0]) + vol * f_inv_t[0][0];
    let p01 = mu * (f[0][1] - f_inv_t[0][1]) + vol * f_inv_t[0][1];
    let p02 = mu * (f[0][2] - f_inv_t[0][2]) + vol * f_inv_t[0][2];
    let p10 = mu * (f[1][0] - f_inv_t[1][0]) + vol * f_inv_t[1][0];
    let p11 = mu * (f[1][1] - f_inv_t[1][1]) + vol * f_inv_t[1][1];
    let p12 = mu * (f[1][2] - f_inv_t[1][2]) + vol * f_inv_t[1][2];
    let p20 = mu * (f[2][0] - f_inv_t[2][0]) + vol * f_inv_t[2][0];
    let p21 = mu * (f[2][1] - f_inv_t[2][1]) + vol * f_inv_t[2][1];
    let p22 = mu * (f[2][2] - f_inv_t[2][2]) + vol * f_inv_t[2][2];
    grad[0] = mask * (p00 * ra[0] + p01 * ra[1] + p02 * ra[2]) * rest_volume;
    grad[1] = mask * (p10 * ra[0] + p11 * ra[1] + p12 * ra[2]) * rest_volume;
    grad[2] = mask * (p20 * ra[0] + p21 * ra[1] + p22 * ra[2]) * rest_volume;
    // fra = F^-T ra; H = V (mu |ra|^2 I + (mu + lambda J^2) fra fra^T).
    let fra0 = f_inv_t[0][0] * ra[0] + f_inv_t[0][1] * ra[1] + f_inv_t[0][2] * ra[2];
    let fra1 = f_inv_t[1][0] * ra[0] + f_inv_t[1][1] * ra[1] + f_inv_t[1][2] * ra[2];
    let fra2 = f_inv_t[2][0] * ra[0] + f_inv_t[2][1] * ra[1] + f_inv_t[2][2] * ra[2];
    let ra_sq = ra[0] * ra[0] + ra[1] * ra[1] + ra[2] * ra[2];
    let vol_coef = rest_volume * (mu + lambda * j * j);
    let diag = rest_volume * mu * ra_sq;
    let mut raw = [[0.0f32; AXES]; AXES];
    raw[0][0] = diag + vol_coef * fra0 * fra0;
    raw[0][1] = vol_coef * fra0 * fra1;
    raw[0][2] = vol_coef * fra0 * fra2;
    raw[1][0] = vol_coef * fra1 * fra0;
    raw[1][1] = diag + vol_coef * fra1 * fra1;
    raw[1][2] = vol_coef * fra1 * fra2;
    raw[2][0] = vol_coef * fra2 * fra0;
    raw[2][1] = vol_coef * fra2 * fra1;
    raw[2][2] = diag + vol_coef * fra2 * fra2;
    let projected = psd_project_3(raw);
    let mut row = 0usize;
    while row < AXES {
        let mut col = 0usize;
        while col < AXES {
            hess[row][col] = mask * projected[row][col];
            col += 1;
        }
        row += 1;
    }
}
