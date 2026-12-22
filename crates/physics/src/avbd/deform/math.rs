//! Dense 2x2/3x3 kernels for the deformable elements: analytic inverses and
//! the re-exported PSD projections.
//!
//! The PSD projections live in `ornis-gpu-avbd` because the device kernel runs
//! the same ones: sharing the function is what keeps the CPU sweep and the
//! shader from drifting when StVK goes indefinite under compression. The
//! remaining helpers here are CPU-only construction/inversion math.

use super::{AXES, DEGENERATE};

pub(super) use ornis_gpu_avbd::{mat_mul_3, psd_project_3, transpose_3};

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

/// Squared Frobenius norm of a 3x3 matrix.
pub(super) fn frobenius_sq(m: [[f32; AXES]; AXES]) -> f32 {
    m.iter().flat_map(|row| row.iter()).map(|x| x * x).sum()
}
