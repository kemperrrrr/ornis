//! Dihedral bending hinge: shared angle, gradient, energy and vertex block.
//!
//! Called by the CPU sweep and the device kernel (bending pass); the formulas
//! are the one implementation both run.

use ornis_gpu_shader::{atan2, length3};

use crate::{ELEMENT_BEND_REST_ANGLE, ELEMENT_BEND_STIFFNESS};

use super::{
    AXES, ELEMENT_PAYLOAD_WORDS, HALF, MAX_ELEMENT_VERTICES, add3, cross, dot, scale3, sub3,
};

/// Position derivatives of the shared edge, the opposite vectors and the
/// normalized edge direction for one hinge vertex and one axis:
/// `[de, da, db, deh]`.
///
/// Branchless vertex selection (masks instead of an if-chain): the chain
/// provably covers `0..4`, so LLVM turns its last arm into an unreachable
/// `switch` default the shader subset cannot lower.
fn hinge_derivative(
    vertex: usize,
    dp: [f32; AXES],
    eh: [f32; AXES],
    len: f32,
) -> [[f32; AXES]; MAX_ELEMENT_VERTICES] {
    let radial = sub3(dp, scale3(eh, dot(eh, dp)));
    let radial_over_len = scale3(radial, 1.0 / len);
    let w0 = mask(vertex == 0);
    let w1 = mask(vertex == 1);
    let w2 = mask(vertex == 2);
    let w3 = mask(vertex == MAX_ELEMENT_VERTICES - 1);
    [
        scale3(dp, w1 - w0),
        scale3(dp, w2 - w0),
        scale3(dp, w3 - w0),
        scale3(radial_over_len, w1 - w0),
    ]
}

/// `1.0` when `flag`, else `0.0` (a shader `select`, not a branch).
fn mask(flag: bool) -> f32 {
    if flag { 1.0 } else { 0.0 }
}

/// Dihedral angle across the edge `(x0, x1)` between the triangles
/// `(x0, x1, x2)` and `(x0, x1, x3)`, plus its analytic gradient per vertex.
///
/// `theta = atan2(S, C)` with `C = na . nb` and `S = (na x nb) . e_hat` over
/// the unnormalized face normals `na = e x (x2-x0)`, `nb = e x (x3-x0)`, so the
/// length factors cancel in the atan2 and no normalization of the normals is
/// needed. The quotient rule gives `d theta = (C dS - S dC) / (S^2 + C^2)`;
/// `dS`/`dC` follow from the cross-product Jacobians of `na`/`nb` and the
/// normalized edge direction.
pub fn dihedral(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    grad: &mut [[f32; AXES]; MAX_ELEMENT_VERTICES],
) -> f32 {
    let e = sub3(x[1], x[0]);
    let a = sub3(x[2], x[0]);
    let b = sub3(x[3], x[0]);
    let len = length3(e[0], e[1], e[2]);
    let mut vertex = 0usize;
    while vertex < MAX_ELEMENT_VERTICES {
        grad[vertex][0] = 0.0;
        grad[vertex][1] = 0.0;
        grad[vertex][2] = 0.0;
        vertex += 1;
    }
    // Single-exit shape: the degenerate cases leave zero gradient and the
    // angle (or zero), which keeps the region easy for the shader lowerer.
    let mut theta = 0.0f32;
    if len > ornis_gpu_abi::thresholds::DEGENERATE {
        let eh = scale3(e, 1.0 / len);
        let na = cross(e, a);
        let nb = cross(e, b);
        let nab = cross(na, nb);
        let s = dot(nab, eh);
        let c = dot(na, nb);
        let denom = s * s + c * c;
        theta = atan2(s, c);
        if denom > ornis_gpu_abi::thresholds::DEGENERATE {
            vertex = 0;
            while vertex < MAX_ELEMENT_VERTICES {
                let mut axis = 0usize;
                while axis < AXES {
                    let mut dp = [0.0f32; AXES];
                    dp[axis] = 1.0;
                    // Position derivatives of the shared edge, the opposite
                    // vectors and the normalized edge direction.
                    let bundle = hinge_derivative(vertex, dp, eh, len);
                    let de = bundle[0];
                    let da = bundle[1];
                    let db = bundle[2];
                    let deh = bundle[3];
                    let dna = add3(cross(de, a), cross(e, da));
                    let dnb = add3(cross(de, b), cross(e, db));
                    let ds = dot(add3(cross(dna, nb), cross(na, dnb)), eh) + dot(nab, deh);
                    let dc = dot(dna, nb) + dot(na, dnb);
                    grad[vertex][axis] = (c * ds - s * dc) / denom;
                    axis += 1;
                }
                vertex += 1;
            }
        }
    }
    theta
}

/// Bending hinge energy `½ k (theta - theta0)^2` at `x`.
pub fn bend_energy(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    rest_angle: f32,
    stiffness: f32,
) -> f32 {
    let mut grad = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
    let err = dihedral(x, &mut grad) - rest_angle;
    HALF * stiffness * err * err
}

/// Gradient and Gauss-Newton block of one bending vertex.
///
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`](super::element_vertex)) and the
/// device kernel (which calls this directly in its bending pass) run this
/// exact function.
pub fn bend_vertex(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    local: u32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    let rest_angle = payload[ELEMENT_BEND_REST_ANGLE as usize];
    let stiffness = payload[ELEMENT_BEND_STIFFNESS as usize];
    let mut angle_grad = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
    let theta = dihedral(x, &mut angle_grad);
    let err = theta - rest_angle;
    let g = angle_grad[local as usize];
    let mut i = 0usize;
    while i < AXES {
        let mut j = 0usize;
        while j < AXES {
            hess[i][j] = stiffness * g[i] * g[j];
            j += 1;
        }
        grad[i] = g[i] * (stiffness * err);
        i += 1;
    }
}
