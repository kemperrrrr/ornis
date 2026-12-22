//! Dense symmetric matrix kernels shared by the deformable elements.
//!
//! The CPU deformable sweep (`ornis-physics`) and the device kernel both call
//! these functions, so the PSD projections an element's block solve depends on
//! cannot drift between the two implementations. Everything is `no_std`,
//! fixed-size arrays and written in the llvm2gpu subset (indexed loops over
//! constant bounds, no allocation).

use ornis_gpu_shader::sqrt;

/// Symmetric matrix dimension of the dense kernels (3x3).
const DIM: usize = 3;
/// Half factor of the eigen-clamp formulas.
const HALF: f32 = 0.5;
/// Relative convergence gate of the Jacobi eigen sweeps.
const JACOBI_EPS: f32 = 1e-7;
/// Jacobi sweeps cap for a symmetric 3x3 (converges in a few).
const JACOBI_SWEEPS: usize = 8;
/// Determinant/length below which a rest element is degenerate.
const DEGENERATE: f32 = ornis_gpu_abi::thresholds::DEGENERATE;

/// Identity 3x3.
pub fn identity_3() -> [[f32; DIM]; DIM] {
    let mut m = [[0.0f32; DIM]; DIM];
    let mut i = 0usize;
    while i < DIM {
        m[i][i] = 1.0;
        i += 1;
    }
    m
}

/// Matrix product of two 3x3 matrices.
pub fn mat_mul_3(a: [[f32; DIM]; DIM], b: [[f32; DIM]; DIM]) -> [[f32; DIM]; DIM] {
    let mut out = [[0.0f32; DIM]; DIM];
    let mut i = 0usize;
    while i < DIM {
        let mut j = 0usize;
        while j < DIM {
            let mut sum = 0.0f32;
            let mut k = 0usize;
            while k < DIM {
                sum += a[i][k] * b[k][j];
                k += 1;
            }
            out[i][j] = sum;
            j += 1;
        }
        i += 1;
    }
    out
}

/// Determinant of a 3x3 matrix.
pub fn det_3(m: [[f32; DIM]; DIM]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// Whether a 3x3 matrix is invertible (`|det| >= DEGENERATE`).
///
/// The threshold test alone, for callers that need the singularity guard but
/// not the inverse (the tet energy computes the deformation gradient anyway
/// and only asks whether it is degenerate).
pub fn is_invertible_3(m: [[f32; DIM]; DIM]) -> bool {
    abs_f32(det_3(m)) >= DEGENERATE
}

/// Analytic inverse of a 3x3 matrix (adjugate over determinant).
///
/// Writes the inverse into `out` and returns `true`; a matrix with
/// `|det| < DEGENERATE` is not invertible, `out` is zeroed and the call returns
/// `false`. The shader has no `Option`, so the flag plus the zeroed output is
/// the one contract both targets share: a caller that ignores the flag gets an
/// inert (zero) matrix instead of NaN.
pub fn invert_3(m: [[f32; DIM]; DIM], out: &mut [[f32; DIM]; DIM]) -> bool {
    let det = det_3(m);
    let ok = abs_f32(det) >= DEGENERATE;
    let inv = if ok { 1.0 / det } else { 0.0 };
    out[0][0] = (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv;
    out[0][1] = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv;
    out[0][2] = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv;
    out[1][0] = (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv;
    out[1][1] = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv;
    out[1][2] = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv;
    out[2][0] = (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv;
    out[2][1] = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv;
    out[2][2] = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv;
    ok
}

/// Squared Frobenius norm of a 3x3 matrix.
pub fn frobenius_sq(m: [[f32; DIM]; DIM]) -> f32 {
    let mut sum = 0.0f32;
    let mut i = 0usize;
    while i < DIM {
        let mut j = 0usize;
        while j < DIM {
            sum += m[i][j] * m[i][j];
            j += 1;
        }
        i += 1;
    }
    sum
}

/// Transpose of a 3x3 matrix.
pub fn transpose_3(m: [[f32; DIM]; DIM]) -> [[f32; DIM]; DIM] {
    let mut out = [[0.0f32; DIM]; DIM];
    let mut i = 0usize;
    while i < DIM {
        let mut j = 0usize;
        while j < DIM {
            out[i][j] = m[j][i];
            j += 1;
        }
        i += 1;
    }
    out
}

/// Clamp a symmetric 2x2 matrix to PSD by clamping its eigenvalues.
pub fn clamp_psd_2(m: [[f32; 2]; 2]) -> [[f32; 2]; 2] {
    let (a, b, d) = (m[0][0], m[0][1], m[1][1]);
    let tr = a + d;
    let half_diff = HALF * (a - d);
    let disc = sqrt(half_diff * half_diff + b * b);
    let l_max = HALF * tr + disc;
    let l_min = HALF * tr - disc;
    if l_min >= 0.0 {
        return m;
    }
    if l_max <= 0.0 {
        return [[0.0f32; 2]; 2];
    }
    // Rank-one PSD part along the dominant eigenvector.
    let v = if abs_f32(b) > DEGENERATE {
        let n = sqrt(b * b + (l_max - a) * (l_max - a));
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

/// `|x|` without the SDK import (a two-line helper keeps this module free of
/// a shader import it otherwise would not need).
fn abs_f32(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// Cholesky-pivot positive-definiteness test for a symmetric 3x3.
fn is_positive_definite_3(m: [[f32; DIM]; DIM]) -> bool {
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

/// Off-diagonal entry with the largest magnitude, if any is nonzero.
fn largest_off_diagonal(a: &[[f32; DIM]; DIM]) -> (usize, usize, f32) {
    let mut best = (0usize, 1usize, 0.0f32);
    let mut i = 0usize;
    while i < DIM {
        let mut j = i + 1;
        while j < DIM {
            if abs_f32(a[i][j]) > best.2 {
                best = (i, j, abs_f32(a[i][j]));
            }
            j += 1;
        }
        i += 1;
    }
    best
}

/// Jacobi rotation zeroing `a[p][q]`: identity with `c/s` on the `(p, q)`
/// plane.
fn jacobi_rotation(app: f32, aqq: f32, apq: f32, p: usize, q: usize) -> [[f32; DIM]; DIM] {
    let theta = (aqq - app) / (2.0 * apq);
    let t = if theta >= 0.0 {
        1.0 / (theta + sqrt(1.0 + theta * theta))
    } else {
        -1.0 / (-theta + sqrt(1.0 + theta * theta))
    };
    let c = 1.0 / sqrt(1.0 + t * t);
    let s = t * c;
    let mut rot = identity_3();
    rot[p][p] = c;
    rot[p][q] = s;
    rot[q][p] = -s;
    rot[q][q] = c;
    rot
}

/// Project a symmetric 3x3 matrix to PSD via Jacobi eigen-decomposition and
/// eigenvalue clamping.
///
/// The block solve of a vertex needs a PSD Hessian; StVK under compression and
/// the Neo-Hookean tangent near inversion are indefinite, so both the CPU
/// sweep and the device kernel run this exact projection instead of trusting
/// the raw block.
pub fn psd_project_3(m: [[f32; DIM]; DIM]) -> [[f32; DIM]; DIM] {
    // Fast path: most blocks are already definite (tension, near rest), and
    // the Jacobi fallback below is only needed for the indefinite
    // compression/inversion cases.
    if is_positive_definite_3(m) {
        return m;
    }
    let mut a = m;
    let mut v = identity_3();
    let mut sweep = 0usize;
    while sweep < JACOBI_SWEEPS {
        let (p, q, max) = largest_off_diagonal(&a);
        if max <= JACOBI_EPS * (1.0 + abs_f32(a[p][p]) + abs_f32(a[q][q])) {
            break;
        }
        let rot = jacobi_rotation(a[p][p], a[q][q], a[p][q], p, q);
        a = mat_mul_3(transpose_3(rot), mat_mul_3(a, rot));
        v = mat_mul_3(v, rot);
        sweep += 1;
    }
    // Columns of V are eigenvectors; clamp eigenvalues and reassemble.
    let mut out = [[0.0f32; DIM]; DIM];
    let mut e = 0usize;
    while e < DIM {
        let lam = if a[e][e] > 0.0 { a[e][e] } else { 0.0 };
        let mut i = 0usize;
        while i < DIM {
            let mut j = 0usize;
            while j < DIM {
                out[i][j] += lam * v[i][e] * v[j][e];
                j += 1;
            }
            i += 1;
        }
        e += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn psd_projection_keeps_a_definite_block() {
        let m = [[4.0, 1.0, HALF], [1.0, 3.0, 0.25], [HALF, 0.25, 2.0]];
        assert_eq!(psd_project_3(m), m);
    }

    #[test]
    fn psd_projection_of_an_indefinite_block_is_psd() {
        // Symmetric with one negative eigenvalue and a rotated eigenbasis
        // (the off-diagonal couples the axes).
        let m = [[0.0, HALF, 0.0], [HALF, 0.0, 0.0], [0.0, 0.0, -1.0]];
        let p = psd_project_3(m);
        // The quadratic form is the PSD definition: no vector may go negative.
        for v in [
            [1.0f32, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.3, -0.7, HALF],
        ] {
            let mut q = 0.0f32;
            for (i, vi) in v.iter().enumerate() {
                for (j, vj) in v.iter().enumerate() {
                    q += vi * p[i][j] * vj;
                }
            }
            assert!(q >= -1e-5, "quadratic form {q} for {v:?}");
        }
        // The projected positive eigenvalue survives: along [1, 1, 0] the
        // original matrix has HALF.
        assert!((HALF * p[0][0] + p[0][1] + HALF * p[1][1] - HALF).abs() < 1e-4);
    }
}
