//! StVK membrane triangle: shared state, energy and per-vertex block.
//!
//! Called by the CPU sweep and the device kernel (membrane pass); the formulas
//! are the one implementation both run.

use crate::math::clamp_psd_2;
use crate::{
    ELEMENT_MEMBRANE_DM_INV, ELEMENT_MEMBRANE_LAMBDA, ELEMENT_MEMBRANE_MU,
    ELEMENT_MEMBRANE_REST_AREA,
};

use super::{AXES, ELEMENT_PAYLOAD_WORDS, HALF, MAX_ELEMENT_VERTICES, dot, sub3};

pub(super) fn payload_dm_inv(payload: &[f32; ELEMENT_PAYLOAD_WORDS]) -> [[f32; 2]; 2] {
    let base = ELEMENT_MEMBRANE_DM_INV as usize;
    [
        [payload[base], payload[base + 1]],
        [payload[base + 2], payload[base + 3]],
    ]
}

/// Columns of the membrane deformation gradient `F = Ds · Dm^-1`.
pub(super) fn membrane_frame(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    dm_inv: &[[f32; 2]; 2],
    f: &mut [[f32; AXES]; 2],
) {
    let ds0 = sub3(x[1], x[0]);
    let ds1 = sub3(x[2], x[0]);
    let mut lane = 0usize;
    while lane < AXES {
        f[0][lane] = ds0[lane] * dm_inv[0][0] + ds1[lane] * dm_inv[1][0];
        f[1][lane] = ds0[lane] * dm_inv[0][1] + ds1[lane] * dm_inv[1][1];
        lane += 1;
    }
}

/// Independent Green strain components `[E00, E01, E11]` of a frame.
pub(super) fn membrane_strain(f: &[[f32; AXES]; 2]) -> [f32; AXES] {
    let a00 = dot(f[0], f[0]);
    let a01 = dot(f[0], f[1]);
    let a11 = dot(f[1], f[1]);
    [HALF * (a00 - 1.0), HALF * a01, HALF * (a11 - 1.0)]
}

/// StVK material tangent `S = 2 mu E + lambda tr(E) I` from the strain.
fn membrane_tangent(e: [f32; AXES], mu: f32, lambda: f32) -> [[f32; 2]; 2] {
    let tr = e[0] + e[2];
    let two_mu = 2.0 * mu;
    [
        [two_mu * e[0] + lambda * tr, two_mu * e[1]],
        [two_mu * e[1], two_mu * e[2] + lambda * tr],
    ]
}

/// Rest-area energy density `mu ||E||^2 + lambda/2 tr(E)^2`.
fn membrane_density(e: [f32; AXES], mu: f32, lambda: f32) -> f32 {
    let tr = e[0] + e[2];
    mu * (e[0] * e[0] + 2.0 * e[1] * e[1] + e[2] * e[2]) + HALF * lambda * tr * tr
}

/// StVK membrane energy of a triangle at `x`.
pub fn membrane_energy(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    dm_inv: &[[f32; 2]; 2],
    rest_area: f32,
    mu: f32,
    lambda: f32,
) -> f32 {
    let mut f = [[0.0f32; AXES]; 2];
    membrane_frame(x, dm_inv, &mut f);
    rest_area * membrane_density(membrane_strain(&f), mu, lambda)
}

/// Gradient and PSD Hessian block of one membrane vertex.
///
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`](super::element_vertex)) and the
/// device kernel (which calls this directly in its membrane pass) run this
/// exact function.
pub fn membrane_vertex(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    local: u32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    let dm_inv = payload_dm_inv(payload);
    let rest_area = payload[ELEMENT_MEMBRANE_REST_AREA as usize];
    let mu = payload[ELEMENT_MEMBRANE_MU as usize];
    let lambda = payload[ELEMENT_MEMBRANE_LAMBDA as usize];
    let mut f = [[0.0f32; AXES]; 2];
    membrane_frame(x, &dm_inv, &mut f);
    let s_raw = membrane_tangent(membrane_strain(&f), mu, lambda);
    // Clamp the material tangent to PSD: StVK's geometric term goes
    // indefinite under compression and VBD's block solve needs a PSD block.
    // The gradient keeps the exact (unclamped) stress, only the block is
    // projected -- the CPU sweep has always done it this way.
    let s = clamp_psd_2(s_raw);
    // P = F·S columns, from the exact material tangent.
    let mut p = [[0.0f32; AXES]; 2];
    let mut lane = 0usize;
    while lane < AXES {
        p[0][lane] = f[0][lane] * s_raw[0][0] + f[1][lane] * s_raw[1][0];
        p[1][lane] = f[0][lane] * s_raw[0][1] + f[1][lane] * s_raw[1][1];
        lane += 1;
    }
    // Rest-frame row of this vertex: r1/r2 are the rows of Dm^-1, r0 the
    // negative sum (translation invariance of F = sum_a x_a (x) r_a).
    let mut ra = [0.0f32; 2];
    if local == 0 {
        ra[0] = -dm_inv[0][0] - dm_inv[1][0];
        ra[1] = -dm_inv[0][1] - dm_inv[1][1];
    } else if local == 1 {
        ra[0] = dm_inv[0][0];
        ra[1] = dm_inv[0][1];
    } else {
        ra[0] = dm_inv[1][0];
        ra[1] = dm_inv[1][1];
    }
    // fr = F·ra (one 3-vector per column pair), rs = ra·S·ra, rr = |ra|².
    let fr = [
        f[0][0] * ra[0] + f[1][0] * ra[1],
        f[0][1] * ra[0] + f[1][1] * ra[1],
        f[0][2] * ra[0] + f[1][2] * ra[1],
    ];
    let rs =
        ra[0] * (s[0][0] * ra[0] + s[0][1] * ra[1]) + ra[1] * (s[1][0] * ra[0] + s[1][1] * ra[1]);
    let rr = ra[0] * ra[0] + ra[1] * ra[1];
    let mut i = 0usize;
    while i < AXES {
        let mut j = 0usize;
        while j < AXES {
            let ff = f[0][i] * f[0][j] + f[1][i] * f[1][j];
            let diag = if i == j { rs } else { 0.0 };
            hess[i][j] = rest_area * (diag + mu * rr * ff + (mu + lambda) * fr[i] * fr[j]);
            j += 1;
        }
        grad[i] = (p[0][i] * ra[0] + p[1][i] * ra[1]) * rest_area;
        i += 1;
    }
}
