//! Shared pure element math for the AVBD deformable path (#348/#350).
//!
//! The CPU deformable sweep in `ornis-physics` and the device kernel
//! (`cs_main_multi`'s element stamping) call these functions, so an element's
//! gradient, Hessian block and row residuals cannot drift between the two
//! implementations. Everything here is `no_std`, fixed-size arrays and written
//! in the llvm2gpu subset: indexed loops over constant bounds, no allocation,
//! no iterators over runtime slices.
//!
//! # Element kinds
//!
//! Kind codes are the packed scene ABI (`ornis-physics`' `Element` enum
//! order): membrane `0`, bending `1`, tet `2`, edge `3`. M2 ports the triangle
//! StVK membrane and the dihedral bending hinge; the tet stays on the CPU path
//! until M3, so [`element_vertex`] treats it as inert (the host projection
//! never stages it).

use ornis_gpu_shader::{atan2, dot3, length3};

use crate::math::clamp_psd_2;
use crate::{
    ELEMENT_BEND_REST_ANGLE, ELEMENT_BEND_STIFFNESS, ELEMENT_EDGE_REST, ELEMENT_KIND_BEND,
    ELEMENT_KIND_EDGE, ELEMENT_KIND_MEMBRANE, ELEMENT_KIND_TET, ELEMENT_MEMBRANE_DM_INV,
    ELEMENT_MEMBRANE_LAMBDA, ELEMENT_MEMBRANE_MU, ELEMENT_MEMBRANE_REST_AREA,
    SCENE_ELEMENT_PAYLOAD_WORDS,
};

/// Most vertices one packed element record can reference (the four ABI slots).
pub const MAX_ELEMENT_VERTICES: usize = 4;

/// Cartesian axes of one vertex block (shared by the CPU and device math).
pub const AXES: usize = 3;

/// Vertices of a membrane triangle (also its independent strain components).
const MEMBRANE_VERTICES: u32 = 3;

/// Half factor of the elastic energy split.
const HALF: f32 = 0.5;

/// Payload words in one packed element record.
pub const ELEMENT_PAYLOAD_WORDS: usize = SCENE_ELEMENT_PAYLOAD_WORDS as usize;

// One vertex visit of a packed element is passed as plain scalars and
// references (kind, local slot, vertex count, live positions, payload, first
// dual slot) rather than a struct: the llvm2gpu subset cannot store a
// reference inside an aggregate, and inlining keeps the reference arguments
// as direct pointers.

/// `a - b`.
fn sub3(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + b`.
fn add3(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `a * s`.
fn scale3(a: [f32; AXES], s: f32) -> [f32; AXES] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// Dot product through the SDK, so both targets sum in the same order.
fn dot(a: [f32; AXES], b: [f32; AXES]) -> f32 {
    dot3(a[0], a[1], a[2], b[0], b[1], b[2])
}

/// Cross product through the SDK (the GPU `cross` builtin per lane).
fn cross(a: [f32; AXES], b: [f32; AXES]) -> [f32; AXES] {
    [
        ornis_gpu_shader::cross_lane::<0>(a[0], a[1], a[2], b[0], b[1], b[2]),
        ornis_gpu_shader::cross_lane::<1>(a[0], a[1], a[2], b[0], b[1], b[2]),
        ornis_gpu_shader::cross_lane::<2>(a[0], a[1], a[2], b[0], b[1], b[2]),
    ]
}

/// Decode the membrane rest inverse `Dm^-1` from its payload words.
fn payload_dm_inv(payload: &[f32; ELEMENT_PAYLOAD_WORDS]) -> [[f32; 2]; 2] {
    let base = ELEMENT_MEMBRANE_DM_INV as usize;
    [
        [payload[base], payload[base + 1]],
        [payload[base + 2], payload[base + 3]],
    ]
}

/// Columns of the membrane deformation gradient `F = Ds · Dm^-1`.
fn membrane_frame(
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
fn membrane_strain(f: &[[f32; AXES]; 2]) -> [f32; AXES] {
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
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`]) and the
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
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`]) and the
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

/// Gradient and Hessian block of one edge vertex (M1 penalty row).
///
/// Shared per-kind entry: the CPU sweep (through [`element_vertex`]) and the
/// device kernel (which calls this directly in its edge pass) run this exact
/// function.
pub fn edge_vertex(
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    local: u32,
    lambda: f32,
    pen: f32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    crate::edge_vertex_terms(
        crate::EdgeVertex {
            x0: x[0],
            x1: x[1],
            rest_length: payload[ELEMENT_EDGE_REST as usize],
            pen,
            lambda,
            local,
        },
        grad,
        hess,
    );
}

/// Whether the device element path implements this kind.
///
/// M2 ports the membrane, bending and distance elements; the tet lands in
/// M3. The host staging, the upload validation and the CPU reference all ask
/// this one predicate so a kind cannot be accepted on one side and dropped on
/// the other.
pub fn element_kind_ported(kind: u32) -> bool {
    if kind == ELEMENT_KIND_TET {
        return false;
    }
    kind == ELEMENT_KIND_MEMBRANE || kind == ELEMENT_KIND_BEND || kind == ELEMENT_KIND_EDGE
}

/// Vertices a ported kind's records must reference (`0` for an unported kind).
pub fn element_kind_vertices(kind: u32) -> u32 {
    if kind == ELEMENT_KIND_MEMBRANE {
        MEMBRANE_VERTICES
    } else if kind == ELEMENT_KIND_BEND {
        MAX_ELEMENT_VERTICES as u32
    } else if kind == ELEMENT_KIND_EDGE {
        2
    } else {
        0
    }
}

/// Gradient and Hessian block of one visited vertex of a packed element.
///
/// This is the single seam the CPU deformable sweep and the device kernel
/// share: the kind selection (and every per-kind formula below it) is the same
/// compiled source on both targets. The block is the exact per-vertex block
/// for the membrane (PSD-clamped material tangent), the bending Gauss-Newton
/// block and the edge penalty block; unported kinds (tet until M3) are inert.
///
/// `kind` is the packed ABI's `f32` kind word (exact small integers) and the
/// selection is branchless: every kind's block is evaluated and weighted by
/// `0`/`1` masks. A multi-arm `if` chain here cannot be lowered once inlined
/// into the kernel's element loop -- the arms reach the loop exit, so the
/// branch's merge is the function exit and the shader subset has no
/// representation for a `break` that leaves the loop from inside a `switch`.
/// The weight masks are `select`s, and the per-kind formulas are the shared
/// ones either way.
// The visited vertex's inputs and both output blocks: splitting the signature
// would hand out half a block (the shader subset cannot pass an aggregate of
// pointers around).
#[allow(clippy::too_many_arguments)]
pub fn element_vertex(
    kind: f32,
    local: u32,
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    lambda: f32,
    pen: f32,
    grad: &mut [f32; AXES],
    hess: &mut [[f32; AXES]; AXES],
) {
    let mut i = 0usize;
    while i < AXES {
        grad[i] = 0.0;
        let mut j = 0usize;
        while j < AXES {
            hess[i][j] = 0.0;
            j += 1;
        }
        i += 1;
    }
    // Early-return dispatch: the CPU sweep is the hot path and pays one kind,
    // not three. This function is not reachable from the shader (the kernel
    // calls the per-kind entries directly), so its branch shape is free.
    if kind == ELEMENT_KIND_MEMBRANE as f32 {
        membrane_vertex(x, payload, local, grad, hess);
        return;
    }
    if kind == ELEMENT_KIND_BEND as f32 {
        bend_vertex(x, payload, local, grad, hess);
        return;
    }
    if kind == ELEMENT_KIND_EDGE as f32 {
        edge_vertex(x, payload, local, lambda, pen, grad, hess);
    }
    // Any other kind (the tet until M3) stays inert.
}

/// Scalar row residuals `C` of one element in the fixed row order, written
/// into `c`; returns the row count.
///
/// The order is part of the seam contract: an edge has one row
/// `|x1 - x0| - rest`; a membrane has three Green strain rows
/// `[E00, E01, E11]` (the independent components of `E`, matching the
/// `[S00, S01, S11]` layout of its material tangent); a bending hinge has one
/// row `theta - theta0`; an unported kind has none. Rows are primal
/// diagnostics in M2: element ALM state stays reserved (zero), so this is what
/// the parity gate and stretch reporting evaluate, not a dual update.
pub fn element_rows(
    kind: u32,
    x: &[[f32; AXES]; MAX_ELEMENT_VERTICES],
    payload: &[f32; ELEMENT_PAYLOAD_WORDS],
    c: &mut [f32; MAX_ELEMENT_VERTICES],
) -> u32 {
    let mut i = 0usize;
    while i < MAX_ELEMENT_VERTICES {
        c[i] = 0.0;
        i += 1;
    }
    if kind == ELEMENT_KIND_MEMBRANE {
        let dm_inv = payload_dm_inv(payload);
        let mut f = [[0.0f32; AXES]; 2];
        membrane_frame(x, &dm_inv, &mut f);
        let e = membrane_strain(&f);
        c[0] = e[0];
        c[1] = e[1];
        c[2] = e[2];
        MEMBRANE_VERTICES
    } else if kind == ELEMENT_KIND_BEND {
        let mut grad = [[0.0f32; AXES]; MAX_ELEMENT_VERTICES];
        let theta = dihedral(x, &mut grad);
        c[0] = theta - payload[ELEMENT_BEND_REST_ANGLE as usize];
        1
    } else if kind == ELEMENT_KIND_EDGE {
        let d = sub3(x[1], x[0]);
        c[0] = length3(d[0], d[1], d[2]) - payload[ELEMENT_EDGE_REST as usize];
        1
    } else {
        0
    }
}

/// Stamp a 3x3 block's lower triangle into a dense 6x6 system's top-left
/// corner (the particle block of the unified solve).
pub fn stamp_lower_3(h: &mut [f32; 36], block: &[[f32; AXES]; AXES]) {
    h[0] += block[0][0];
    h[6] += block[1][0];
    h[7] += block[1][1];
    h[12] += block[2][0];
    h[13] += block[2][1];
    h[14] += block[2][2];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ELEMENT_MEMBRANE_REST_AREA;

    /// Triangle in the XY plane, rest frame = the identity (rest area HALF).
    fn triangle_payload(mu: f32, lambda: f32) -> [f32; ELEMENT_PAYLOAD_WORDS] {
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload[ELEMENT_MEMBRANE_DM_INV as usize] = 1.0;
        payload[ELEMENT_MEMBRANE_DM_INV as usize + 3] = 1.0;
        payload[ELEMENT_MEMBRANE_REST_AREA as usize] = HALF;
        payload[ELEMENT_MEMBRANE_MU as usize] = mu;
        payload[ELEMENT_MEMBRANE_LAMBDA as usize] = lambda;
        payload
    }

    /// Central-difference gradient check of one vertex's shared block.
    fn check_gradient(
        kind: u32,
        payload: [f32; ELEMENT_PAYLOAD_WORDS],
        x: [[f32; AXES]; MAX_ELEMENT_VERTICES],
        vertices: usize,
        lambda: f32,
        pen: f32,
        energy: impl Fn(&[[f32; AXES]; MAX_ELEMENT_VERTICES]) -> f32,
    ) {
        let eps = 1e-3f32;
        for local in 0..vertices {
            let mut grad = [0.0f32; AXES];
            let mut hess = [[0.0f32; AXES]; AXES];
            element_vertex(
                kind as f32,
                local as u32,
                &x,
                &payload,
                lambda,
                pen,
                &mut grad,
                &mut hess,
            );
            for axis in 0..3 {
                let mut plus = x;
                plus[local][axis] += eps;
                let mut minus = x;
                minus[local][axis] -= eps;
                let fd = (energy(&plus) - energy(&minus)) / (2.0 * eps);
                assert!(
                    (grad[axis] - fd).abs() < 5e-2,
                    "kind {kind} local {local} axis {axis}: analytic {} vs fd {fd}",
                    grad[axis]
                );
            }
        }
    }

    #[test]
    fn membrane_vertex_matches_the_energy_gradient() {
        let payload = triangle_payload(60.0, 30.0);
        let x = [
            [0.0f32, 0.0, 0.0],
            [0.35, 0.05, 0.02],
            [0.03, 0.31, 0.04],
            [0.0; AXES],
        ];
        let dm_inv = payload_dm_inv(&payload);
        let rest_area = payload[ELEMENT_MEMBRANE_REST_AREA as usize];
        check_gradient(ELEMENT_KIND_MEMBRANE, payload, x, 3, 0.0, 0.0, |p| {
            membrane_energy(p, &dm_inv, rest_area, 60.0, 30.0)
        });
    }

    #[test]
    fn membrane_at_rest_is_stress_free() {
        let payload = triangle_payload(60.0, 30.0);
        let x = [
            [0.0f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0; AXES],
        ];
        let dm_inv = payload_dm_inv(&payload);
        let rest_area = payload[ELEMENT_MEMBRANE_REST_AREA as usize];
        assert!(membrane_energy(&x, &dm_inv, rest_area, 60.0, 30.0).abs() < 1e-6);
        for local in 0..3 {
            let mut grad = [0.0f32; AXES];
            let mut hess = [[0.0f32; AXES]; AXES];
            element_vertex(
                ELEMENT_KIND_MEMBRANE as f32,
                local,
                &x,
                &payload,
                0.0,
                0.0,
                &mut grad,
                &mut hess,
            );
            assert!(grad.iter().all(|g| g.abs() < 1e-5), "grad {grad:?}");
        }
    }

    #[test]
    fn bend_vertex_matches_the_energy_gradient() {
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload[ELEMENT_BEND_REST_ANGLE as usize] = 0.1;
        payload[ELEMENT_BEND_STIFFNESS as usize] = 2.0;
        let x = [
            [0.0f32, 0.0, 0.0],
            [1.0, 0.1, 0.0],
            [0.2, 1.0, 0.1],
            [0.1, 0.2, 1.0],
        ];
        check_gradient(ELEMENT_KIND_BEND, payload, x, 4, 0.0, 0.0, |p| {
            bend_energy(p, 0.1, 2.0)
        });
    }

    #[test]
    fn edge_vertex_matches_the_penalty_energy() {
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload[ELEMENT_EDGE_REST as usize] = HALF;
        let stiffness = 3.5f32;
        let x = [
            [0.1f32, -0.2, 0.3],
            [1.4, HALF, -0.1],
            [0.0; AXES],
            [0.0; AXES],
        ];
        check_gradient(ELEMENT_KIND_EDGE, payload, x, 2, 0.0, stiffness, |p| {
            let d = sub3(p[1], p[0]);
            HALF * stiffness * (length3(d[0], d[1], d[2]) - HALF).powi(2)
        });
        // The row diagnostic is the same length residual.
        let mut c = [0.0f32; 4];
        assert_eq!(element_rows(ELEMENT_KIND_EDGE, &x, &payload, &mut c), 1);
        let d = sub3(x[1], x[0]);
        assert!((c[0] - (length3(d[0], d[1], d[2]) - HALF)).abs() < 1e-6);
    }

    #[test]
    fn membrane_rows_are_the_green_strain_components() {
        let payload = triangle_payload(60.0, 30.0);
        // Uniaxial stretch by 2 along X with the rest frame identity.
        let x = [
            [0.0f32, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0; AXES],
        ];
        let mut c = [0.0f32; 4];
        assert_eq!(element_rows(ELEMENT_KIND_MEMBRANE, &x, &payload, &mut c), 3);
        assert!((c[0] - 1.5).abs() < 1e-6, "E00 {}", c[0]);
        assert!(c[1].abs() < 1e-6, "E01 {}", c[1]);
        assert!(c[2].abs() < 1e-6, "E11 {}", c[2]);
    }

    #[test]
    fn bend_rows_are_the_angle_error() {
        let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        payload[ELEMENT_BEND_REST_ANGLE as usize] = 0.0;
        let x = [
            [-1.0f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let mut c = [0.0f32; 4];
        assert_eq!(element_rows(ELEMENT_KIND_BEND, &x, &payload, &mut c), 1);
        assert!(
            (c[0] - core::f32::consts::FRAC_PI_2).abs() < 1e-5,
            "{}",
            c[0]
        );
    }

    #[test]
    fn unported_kind_has_inert_terms_and_no_rows() {
        // A non-degenerate configuration with a live penalty: only the kind
        // guard keeps the tet inert (the edge formula would fire otherwise).
        let x = [
            [0.0f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
        let mut grad = [1.0f32; AXES];
        let mut hess = [[1.0f32; AXES]; AXES];
        element_vertex(
            crate::ELEMENT_KIND_TET as f32,
            0,
            &x,
            &payload,
            0.0,
            5.0,
            &mut grad,
            &mut hess,
        );
        assert_eq!(grad, [0.0; AXES]);
        assert_eq!(hess, [[0.0; AXES]; AXES]);
        let mut c = [1.0f32; 4];
        assert_eq!(
            element_rows(crate::ELEMENT_KIND_TET, &x, &payload, &mut c),
            0
        );
        assert_eq!(c, [0.0; 4]);
    }
}
