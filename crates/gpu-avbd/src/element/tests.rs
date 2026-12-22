//! Unit tests of the shared element math: gradients against finite
//! differences of the shared energies, row semantics and PSD blocks.

use super::membrane::payload_dm_inv;
use super::*;
use crate::{
    ELEMENT_BEND_REST_ANGLE, ELEMENT_BEND_STIFFNESS, ELEMENT_MEMBRANE_DM_INV,
    ELEMENT_MEMBRANE_LAMBDA, ELEMENT_MEMBRANE_MU, ELEMENT_MEMBRANE_REST_AREA, ELEMENT_TET_DM_INV,
    ELEMENT_TET_LAMBDA, ELEMENT_TET_MU, ELEMENT_TET_REST_VOLUME,
};
use ornis_gpu_shader::length3;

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

/// Rest triangle (identity rest frame, area HALF) with the test stiffness:
/// payload, decoded `Dm^-1` and rest area.
fn rest_triangle() -> ([f32; ELEMENT_PAYLOAD_WORDS], [[f32; 2]; 2], f32) {
    let payload = triangle_payload(60.0, 30.0);
    let dm_inv = payload_dm_inv(&payload);
    let rest_area = payload[ELEMENT_MEMBRANE_REST_AREA as usize];
    (payload, dm_inv, rest_area)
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
    let (payload, dm_inv, rest_area) = rest_triangle();
    let x = [
        [0.0f32, 0.0, 0.0],
        [0.35, 0.05, 0.02],
        [0.03, 0.31, 0.04],
        [0.0; AXES],
    ];
    check_gradient(ELEMENT_KIND_MEMBRANE, payload, x, 3, 0.0, 0.0, |p| {
        membrane_energy(p, &dm_inv, rest_area, 60.0, 30.0)
    });
}

#[test]
fn membrane_at_rest_is_stress_free() {
    let (payload, dm_inv, rest_area) = rest_triangle();
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0; AXES],
    ];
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

/// Unknown kind code: not any of the four packed ABI kinds.
const UNKNOWN_KIND: u32 = 99;

#[test]
fn unknown_kind_has_inert_terms_and_no_rows() {
    // A non-degenerate configuration with a live penalty: only the kind
    // guard keeps the element inert (the edge formula would fire otherwise).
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
        UNKNOWN_KIND as f32,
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
    assert_eq!(element_rows(UNKNOWN_KIND, &x, &payload, &mut c), 0);
    assert_eq!(c, [0.0; 4]);
}

/// Identity rest frame and the unit tet's rest volume with the test material.
fn tet_payload(mu: f32, lambda: f32) -> [f32; ELEMENT_PAYLOAD_WORDS] {
    let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
    let mut lane = 0usize;
    while lane < 3 {
        payload[ELEMENT_TET_DM_INV as usize + lane * 4] = 1.0;
        lane += 1;
    }
    payload[ELEMENT_TET_REST_VOLUME as usize] = 1.0 / 6.0;
    payload[ELEMENT_TET_MU as usize] = mu;
    payload[ELEMENT_TET_LAMBDA as usize] = lambda;
    payload
}

/// Identity rest frame of [`tet_payload`].
const TET_DM_INV: [[f32; AXES]; AXES] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[test]
fn tet_vertex_matches_the_energy_gradient() {
    let payload = tet_payload(60.0, 30.0);
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.05, 0.05, 0.02],
        [0.03, 0.95, 0.04],
        [0.02, 0.03, 1.1],
    ];
    check_gradient(ELEMENT_KIND_TET, payload, x, 4, 0.0, 0.0, |p| {
        tet_energy(p, TET_DM_INV, 1.0 / 6.0, 60.0, 30.0)
    });
}

#[test]
fn tet_hessian_matches_finite_difference_of_the_gradient() {
    let payload = tet_payload(60.0, 30.0);
    // A stretched, sheared configuration whose block is positive definite, so
    // the PSD projection is the identity and the FD comparison is exact.
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.1, 0.02, -0.01],
        [0.03, 1.05, 0.02],
        [-0.01, 0.04, 1.08],
    ];
    let eps = 1e-3f32;
    for local in 0..4usize {
        let mut grad = [0.0f32; AXES];
        let mut hess = [[0.0f32; AXES]; AXES];
        element_vertex(
            ELEMENT_KIND_TET as f32,
            local as u32,
            &x,
            &payload,
            0.0,
            0.0,
            &mut grad,
            &mut hess,
        );
        // The returned block is the raw Hessian only when the PSD projection
        // is the identity, which a positive-definite block guarantees: every
        // Cholesky pivot must be comfortably positive (a projected indefinite
        // block keeps a near-zero pivot).
        let d0 = hess[0][0];
        let l10 = hess[1][0] / d0;
        let d1 = hess[1][1] - l10 * hess[1][0];
        let l20 = hess[2][0] / d0;
        let l21 = (hess[2][1] - l20 * hess[1][0]) / d1;
        let d2 = hess[2][2] - l20 * hess[2][0] - l21 * (hess[2][1] - l20 * hess[1][0]);
        assert!(
            d0 > 1e-3 && d1 > 1e-3 && d2 > 1e-3,
            "local {local}: block not positive definite (pivots {d0}, {d1}, {d2}): \
             the PSD projection is active and the FD comparison would be meaningless"
        );
        for axis in 0..AXES {
            let mut plus = x;
            let mut minus = x;
            plus[local][axis] += eps;
            minus[local][axis] -= eps;
            let mut gp = [0.0f32; AXES];
            let mut hp = [[0.0f32; AXES]; AXES];
            let mut gm = [0.0f32; AXES];
            let mut hm = [[0.0f32; AXES]; AXES];
            element_vertex(
                ELEMENT_KIND_TET as f32,
                local as u32,
                &plus,
                &payload,
                0.0,
                0.0,
                &mut gp,
                &mut hp,
            );
            element_vertex(
                ELEMENT_KIND_TET as f32,
                local as u32,
                &minus,
                &payload,
                0.0,
                0.0,
                &mut gm,
                &mut hm,
            );
            for other in 0..AXES {
                let fd = (gp[other] - gm[other]) / (2.0 * eps);
                let analytic = hess[other][axis];
                let scale = analytic.abs().max(1.0);
                // Measured agreement is ~1e-4 relative (f32 central
                // differences of a ~1e1 gradient): two orders tighter than the
                // old 5e-2 while above the differencing noise floor.
                assert!(
                    (analytic - fd).abs() < 1e-3 * scale,
                    "local {local} d grad[{other}] / d x[{axis}]: analytic {analytic} vs fd {fd}"
                );
            }
        }
    }
}

#[test]
fn tet_at_rest_is_stress_free() {
    let payload = tet_payload(60.0, 30.0);
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    assert!(tet_energy(&x, TET_DM_INV, 1.0 / 6.0, 60.0, 30.0).abs() < 1e-6);
    for local in 0..4 {
        let mut grad = [0.0f32; AXES];
        let mut hess = [[0.0f32; AXES]; AXES];
        element_vertex(
            ELEMENT_KIND_TET as f32,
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

/// Largest negative quadratic form of `h` over the axes and a few mixed
/// directions (0 when the block is PSD).
fn worst_quadratic_form(h: [[f32; AXES]; AXES]) -> f32 {
    let probes = [
        [1.0f32, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [0.3, -0.7, 0.5],
    ];
    let mut worst = 0.0f32;
    for v in probes {
        let mut q = 0.0f32;
        for (i, vi) in v.iter().enumerate() {
            for (j, vj) in v.iter().enumerate() {
                q += vi * h[i][j] * vj;
            }
        }
        if q < worst {
            worst = q;
        }
    }
    worst
}

#[test]
fn inverted_tet_stays_finite_and_psd() {
    let payload = tet_payload(60.0, 30.0);
    // Fourth vertex through the base plane: det F < 0, J clamped.
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.1, 0.1, -0.5],
    ];
    assert!(tet_energy(&x, TET_DM_INV, 1.0 / 6.0, 60.0, 30.0).is_finite());
    for local in 0..4 {
        let mut grad = [0.0f32; AXES];
        let mut hess = [[0.0f32; AXES]; AXES];
        element_vertex(
            ELEMENT_KIND_TET as f32,
            local,
            &x,
            &payload,
            0.0,
            0.0,
            &mut grad,
            &mut hess,
        );
        assert!(grad.iter().all(|g| g.is_finite()), "grad {grad:?}");
        assert!(
            hess.iter().flatten().all(|v| v.is_finite()),
            "hess {hess:?}"
        );
        let worst = worst_quadratic_form(hess);
        assert!(worst >= -1e-4, "block not PSD: {hess:?} (q {worst})");
    }
}

#[test]
fn singular_tet_is_inert() {
    let payload = tet_payload(60.0, 30.0);
    // Coplanar vertices: det F = 0.
    let x = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    assert_eq!(tet_energy(&x, TET_DM_INV, 1.0 / 6.0, 60.0, 30.0), 0.0);
    for local in 0..4 {
        let mut grad = [0.0f32; AXES];
        let mut hess = [[0.0f32; AXES]; AXES];
        element_vertex(
            ELEMENT_KIND_TET as f32,
            local,
            &x,
            &payload,
            0.0,
            0.0,
            &mut grad,
            &mut hess,
        );
        assert_eq!(grad, [0.0; AXES]);
        assert_eq!(hess, [[0.0; AXES]; AXES]);
    }
}

#[test]
fn tet_rows_report_volume_ratio_and_mean_stretch() {
    let payload = tet_payload(60.0, 30.0);
    let rest = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ];
    let mut c = [1.0f32; 4];
    assert_eq!(element_rows(ELEMENT_KIND_TET, &rest, &payload, &mut c), 2);
    assert!(c[0].abs() < 1e-6 && c[1].abs() < 1e-6, "rest rows {c:?}");
    let s = 1.1f32;
    let scaled = [
        [0.0f32, 0.0, 0.0],
        [s, 0.0, 0.0],
        [0.0, s, 0.0],
        [0.0, 0.0, s],
    ];
    assert_eq!(element_rows(ELEMENT_KIND_TET, &scaled, &payload, &mut c), 2);
    assert!((c[0] - (s * s * s - 1.0)).abs() < 1e-5, "volume {}", c[0]);
    assert!((c[1] - (s - 1.0)).abs() < 1e-5, "stretch {}", c[1]);
}

#[test]
fn every_packed_kind_is_ported() {
    for kind in [
        ELEMENT_KIND_MEMBRANE,
        ELEMENT_KIND_BEND,
        ELEMENT_KIND_TET,
        ELEMENT_KIND_EDGE,
    ] {
        assert!(element_kind_ported(kind), "kind {kind}");
        assert!(element_kind_vertices(kind) >= 2, "kind {kind}");
    }
    assert!(!element_kind_ported(UNKNOWN_KIND));
    assert_eq!(element_kind_vertices(UNKNOWN_KIND), 0);
}
