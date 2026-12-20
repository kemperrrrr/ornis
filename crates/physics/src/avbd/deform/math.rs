//! Dense 2x2/3x3 kernels for the deformable elements: analytic inverses,
//! matrix products and PSD projections.

use super::{AXES, DEGENERATE};

/// Relative convergence gate of the Jacobi eigen sweeps.
const JACOBI_EPS: f32 = 1e-7;
/// Jacobi sweeps cap for a symmetric 3x3 (converges in a few).
const JACOBI_SWEEPS: usize = 8;

/// Analytic inverse of a 2x2 matrix.
pub(super) fn invert_2(m: [[f32; 2]; 2]) -> Option<[[f32; 2]; 2]> {
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    if det.abs() < DEGENERATE {
        return None;
    }
    let inv = 1.0 / det;
    Some([
        [m[1][1] * inv, -m[0][1] * inv],
        [-m[1][0] * inv, m[0][0] * inv],
    ])
}

/// Determinant of a 3x3 matrix.
pub(super) fn det_3(m: [[f32; AXES]; AXES]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// Analytic inverse of a 3x3 matrix (adjugate over determinant).
pub(super) fn invert_3(m: [[f32; AXES]; AXES]) -> Option<[[f32; AXES]; AXES]> {
    let det = det_3(m);
    if det.abs() < DEGENERATE {
        return None;
    }
    let inv = 1.0 / det;
    Some([
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv,
        ],
    ])
}

/// Matrix product of two 3x3 matrices.
pub(super) fn mat_mul_3(a: [[f32; AXES]; AXES], b: [[f32; AXES]; AXES]) -> [[f32; AXES]; AXES] {
    let mut out = [[0.0f32; AXES]; AXES];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            for (k, bk) in b.iter().enumerate() {
                *slot += a[i][k] * bk[j];
            }
        }
    }
    out
}

/// Transpose of a 3x3 matrix.
pub(super) fn transpose_3(m: [[f32; AXES]; AXES]) -> [[f32; AXES]; AXES] {
    let mut out = [[0.0f32; AXES]; AXES];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            *slot = m[j][i];
        }
    }
    out
}

/// Squared Frobenius norm of a 3x3 matrix.
pub(super) fn frobenius_sq(m: [[f32; AXES]; AXES]) -> f32 {
    m.iter().flat_map(|row| row.iter()).map(|x| x * x).sum()
}

/// Identity 3x3.
pub(super) fn identity_3() -> [[f32; AXES]; AXES] {
    let mut m = [[0.0f32; AXES]; AXES];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m
}

/// Clamp a symmetric 2x2 matrix to PSD by clamping its eigenvalues.
pub(super) fn clamp_psd_2(m: [[f32; 2]; 2]) -> [[f32; 2]; 2] {
    let (a, b, d) = (m[0][0], m[0][1], m[1][1]);
    let tr = a + d;
    let half_diff = super::HALF * (a - d);
    let disc = (half_diff * half_diff + b * b).sqrt();
    let l_max = super::HALF * tr + disc;
    let l_min = super::HALF * tr - disc;
    if l_min >= 0.0 {
        return m;
    }
    if l_max <= 0.0 {
        return [[0.0f32; 2]; 2];
    }
    // Rank-one PSD part along the dominant eigenvector.
    let v = if b.abs() > DEGENERATE {
        let n = (b * b + (l_max - a) * (l_max - a)).sqrt();
        [b / n, (l_max - a) / n]
    } else if a >= d {
        [1.0, 0.0]
    } else {
        [0.0, 1.0]
    };
    [
        [l_max * v[0] * v[0], l_max * v[0] * v[1]],
        [l_max * v[0] * v[1], l_max * v[1] * v[1]],
    ]
}

/// Cholesky-pivot positive-definiteness test for a symmetric 3x3.
fn is_positive_definite_3(m: [[f32; AXES]; AXES]) -> bool {
    let d0 = m[0][0];
    if d0 <= 0.0 {
        return false;
    }
    let l10 = m[1][0] / d0;
    let d1 = m[1][1] - l10 * m[1][0];
    if d1 <= 0.0 {
        return false;
    }
    let l20 = m[2][0] / d0;
    let l21 = (m[2][1] - l20 * m[1][0]) / d1;
    m[2][2] - l20 * m[2][0] - l21 * (m[2][1] - l20 * m[1][0]) > 0.0
}

/// Project a symmetric 3x3 matrix to PSD via Jacobi eigen-decomposition and
/// eigenvalue clamping.
pub(super) fn psd_project_3(m: [[f32; AXES]; AXES]) -> [[f32; AXES]; AXES] {
    // Fast path: most blocks are already definite (tension, near rest), and
    // the Jacobi fallback below is only needed for the indefinite
    // compression/inversion cases.
    if is_positive_definite_3(m) {
        return m;
    }
    let mut a = m;
    let mut v = identity_3();
    for _ in 0..JACOBI_SWEEPS {
        let Some((p, q)) = largest_off_diagonal(&a) else {
            break;
        };
        if a[p][q].abs() <= JACOBI_EPS * (1.0 + a[p][p].abs() + a[q][q].abs()) {
            break;
        }
        let rot = jacobi_rotation(a[p][p], a[q][q], a[p][q], p, q);
        a = mat_mul_3(transpose_3(rot), mat_mul_3(a, rot));
        v = mat_mul_3(v, rot);
    }
    // Columns of V are eigenvectors; clamp eigenvalues and reassemble.
    let mut out = [[0.0f32; AXES]; AXES];
    for (e, row_a) in a.iter().enumerate() {
        let lam = row_a[e].max(0.0);
        for (i, row) in out.iter_mut().enumerate() {
            for (j, slot) in row.iter_mut().enumerate() {
                *slot += lam * v[i][e] * v[j][e];
            }
        }
    }
    out
}

/// Off-diagonal entry with the largest magnitude, if any is nonzero.
fn largest_off_diagonal(a: &[[f32; AXES]; AXES]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    let mut max = 0.0f32;
    for (i, row) in a.iter().enumerate() {
        for (j, x) in row.iter().enumerate().skip(i + 1) {
            if x.abs() > max {
                max = x.abs();
                best = Some((i, j));
            }
        }
    }
    best
}

/// Jacobi rotation zeroing `a[p][q]`: identity with `c/s` on the `(p, q)`
/// plane.
fn jacobi_rotation(app: f32, aqq: f32, apq: f32, p: usize, q: usize) -> [[f32; AXES]; AXES] {
    let theta = (aqq - app) / (2.0 * apq);
    let t = if theta >= 0.0 {
        1.0 / (theta + (1.0 + theta * theta).sqrt())
    } else {
        -1.0 / (-theta + (1.0 + theta * theta).sqrt())
    };
    let c = 1.0 / (1.0 + t * t).sqrt();
    let s = t * c;
    let mut rot = identity_3();
    rot[p][p] = c;
    rot[p][q] = s;
    rot[q][p] = -s;
    rot[q][q] = c;
    rot
}
