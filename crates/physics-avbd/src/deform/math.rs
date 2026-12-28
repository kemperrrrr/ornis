//! Dense 2x2/3x3 kernels for the deformable elements: the CPU-only 2x2
//! inverse plus re-exports of the shared 3x3 kernels.
//!
//! The PSD projections and the 3x3 determinant/inverse/Frobenius helpers live
//! in `ornis-gpu-avbd` because the device kernel runs the same ones: sharing
//! the functions is what keeps the CPU sweep and the shader from drifting when
//! StVK goes indefinite under compression or a tet inverts. The remaining
//! helper here is CPU-only 2x2 construction math.

use super::DEGENERATE;

pub(super) use ornis_gpu_avbd::invert_3;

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
