use crate::lod::{Model, Sphere, error_margin, largest_scale};

/// Pixels per unit at distance one over the threshold of the test views.
const LOD_SCALE: f32 = 100.0;

/// A model scaling by `scale`, then moving along `x` by `shift`.
fn uniform(scale: f32, shift: f32) -> Model {
    let zero = 0.0;
    Model {
        x: (scale, zero, zero),
        y: (zero, scale, zero),
        z: (zero, zero, scale),
        w: (shift, zero, zero),
    }
}

/// A sphere at the origin of radius `1` with `error`.
fn sphere(error: f32) -> Sphere {
    Sphere {
        center: (0.0, 0.0, 0.0),
        radius: 1.0,
        error,
    }
}

/// The margin of `sphere` under `model` seen from `eye`.
fn margin(model: Model, sphere: Sphere, eye: (f32, f32, f32)) -> f32 {
    error_margin(model, sphere, (eye, largest_scale(model), LOD_SCALE))
}

/// The margin is the error in pixels over the threshold, in distance:
/// `0.01 · 100 = 1` against `5 − 1 = 4` units away.
#[test]
fn the_margin_weighs_the_error_against_the_distance() {
    let identity = uniform(1.0, 0.0);
    assert_eq!(margin(identity, sphere(0.01), (5.0, 0.0, 0.0)), 1.0 - 4.0);
    // Ten times the error at the same distance shows.
    assert_eq!(margin(identity, sphere(0.1), (5.0, 0.0, 0.0)), 10.0 - 4.0);
}

/// A uniform scale grows the error and the distance alike: the verdict
/// stays the object-space one. The translation moves the sphere.
#[test]
fn a_uniform_scale_keeps_the_verdict() {
    let moved = uniform(2.0, 10.0);
    assert_eq!(largest_scale(moved), 2.0);
    // Object space: the eye 5 from the centre; world: 10 from it.
    let world = margin(moved, sphere(0.01), (20.0, 0.0, 0.0));
    assert_eq!(world, 2.0 * (1.0 - 4.0));
}

/// A non-uniform scale takes its largest factor for the error and the
/// radius alike.
#[test]
fn a_non_uniform_scale_errs_toward_detail() {
    let squashed = Model {
        x: (1.0, 0.0, 0.0),
        y: (0.0, 3.0, 0.0),
        z: (0.0, 0.0, 0.5),
        w: (0.0, 0.0, 0.0),
    };
    assert_eq!(largest_scale(squashed), 3.0);
    // Eye 9 from the centre: distance 9 − 3 = 6, error 0.01 · 3 · 100 = 3.
    assert_eq!(margin(squashed, sphere(0.01), (9.0, 0.0, 0.0)), 3.0 - 6.0);
}

/// No error never shows, a root's parent always does, and an error seen
/// from inside its sphere shows.
#[test]
fn exact_root_and_inside_cases() {
    let identity = uniform(1.0, 0.0);
    assert!(margin(identity, sphere(0.0), (0.0, 0.0, 0.0)) < 0.0);
    assert!(margin(identity, sphere(-1.0), (1.0e6, 0.0, 0.0)) > 0.0);
    assert!(margin(identity, sphere(1.0e-6), (0.5, 0.0, 0.0)) > 0.0);
    // On the sphere: distance zero, any error shows.
    assert!(margin(identity, sphere(1.0e-6), (1.0, 0.0, 0.0)) > 0.0);
}

/// Spheres of one group: as the eye recedes, the margin falls through the
/// threshold once (the cut moves to coarser levels monotonically).
#[test]
fn the_margin_falls_as_the_eye_recedes() {
    let identity = uniform(1.0, 0.0);
    let mut previous = f32::INFINITY;
    for step in 1..64 {
        let eye = (step as f32, 0.0, 0.0);
        let now = margin(identity, sphere(0.05), eye);
        assert!(now < previous, "{step}: {now} after {previous}");
        previous = now;
    }
}
