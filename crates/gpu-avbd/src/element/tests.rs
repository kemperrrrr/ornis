//! Unit tests of the shared element math: gradients against finite
//! differences of the shared energies, row semantics and PSD blocks.

use super::membrane::payload_dm_inv;
use super::*;
use crate::{
    ELEMENT_BEND_REST_ANGLE, ELEMENT_BEND_STIFFNESS, ELEMENT_MEMBRANE_DM_INV,
    ELEMENT_MEMBRANE_LAMBDA, ELEMENT_MEMBRANE_MU, ELEMENT_MEMBRANE_REST_AREA,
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
