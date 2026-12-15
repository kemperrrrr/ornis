use crate::lod::{LodBounds, LodView, Model, Sphere, error_margin, largest_scale, selected};
use crate::{DRAWN, KEEP_BAND, SKIPPED};

/// The parent error of a root in the GPU records (`GPU_ROOT_ERROR`).
const ROOT_PARENT: f32 = -1.0;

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

/// The margin of `sphere` under `model` seen from `eye`, leaning `lean`
/// toward showing.
fn leaning(model: Model, sphere: Sphere, eye: (f32, f32, f32), lean: f32) -> f32 {
    let view = LodView {
        eye,
        lod_scale: LOD_SCALE,
    };
    error_margin(model, sphere, view, largest_scale(model), lean)
}

/// The margin of `sphere` under `model` seen from `eye`, unleaning.
fn margin(model: Model, sphere: Sphere, eye: (f32, f32, f32)) -> f32 {
    leaning(model, sphere, eye, 0.0)
}

/// The test view from `(5, 0, 0)`.
fn from_five() -> LodView {
    LodView {
        eye: (5.0, 0.0, 0.0),
        lod_scale: LOD_SCALE,
    }
}

/// `value` moved by `ulps` representable `f32`s (both finite and positive).
fn nudged(value: f32, ulps: i32) -> f32 {
    f32::from_bits(value.to_bits().wrapping_add_signed(ulps))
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

/// A cluster is drawn exactly when its own error does not show and its
/// parent's does: from 5 units, `0.01` stays under the threshold and
/// `0.1` passes it; the parent of a root always shows.
#[test]
fn a_cluster_is_drawn_between_its_own_and_its_parent_s_error() {
    let identity = uniform(1.0, 0.0);
    let view = from_five();
    let verdict = |own: f32, parent: f32| {
        let lod = LodBounds {
            own: sphere(own),
            parent: sphere(parent),
        };
        selected(identity, lod, view)
    };
    assert_eq!(verdict(0.01, 0.1), DRAWN, "the cut");
    assert_eq!(
        verdict(0.1, 0.2),
        SKIPPED,
        "too coarse: its own error shows"
    );
    assert_eq!(
        verdict(0.001, 0.01),
        SKIPPED,
        "too fine: its parent would do"
    );
    assert_eq!(verdict(0.0, ROOT_PARENT), DRAWN, "a lone leaf root");
    assert_eq!(
        verdict(0.1, ROOT_PARENT),
        SKIPPED,
        "a root whose own error shows"
    );
}

/// A group's sphere exactly on the threshold (`0.04 · 100 = 4` against
/// `5 − 1 = 4`): its siblings, which read it as their parent, and the
/// clusters it produced, which read it as their own, both draw — the
/// keep band overlaps the levels there instead of leaving the choice to
/// rounding.
#[test]
fn a_sphere_on_the_threshold_draws_both_levels() {
    let identity = uniform(1.0, 0.0);
    let view = from_five();
    let group = sphere(0.04);
    assert_eq!(margin(identity, group, view.eye), 0.0, "on the threshold");
    let sibling = LodBounds {
        own: sphere(0.001),
        parent: group,
    };
    let produced = LodBounds {
        own: group,
        parent: sphere(0.1),
    };
    assert_eq!(selected(identity, sibling, view), DRAWN, "the finer level");
    assert_eq!(
        selected(identity, produced, view),
        DRAWN,
        "the coarser level"
    );
}

/// Two evaluations of one sphere that round apart — here the eye moved by
/// up to 8 ulps between them, far from the origin where an ulp is about a
/// thousandth — never open a hole: no eye sees the sphere's error shown at
/// the produced clusters' site (own, leaning back) and not at the
/// siblings' (parent, leaning forward). Without the band they do.
#[test]
fn a_few_ulps_of_disagreement_never_open_a_hole() {
    const FAR: f32 = 1.0e4;
    const NUDGES: core::ops::RangeInclusive<i32> = -8..=8;
    let moved = uniform(1.0, FAR);
    let group = sphere(0.04);
    let holes = |lean: f32| {
        let mut holes = 0_usize;
        for step in -256..=256 {
            let eye = nudged(FAR + 5.0, step);
            for (own_at, parent_at) in NUDGES.flat_map(|a| NUDGES.map(move |b| (a, b))) {
                let own = leaning(moved, group, (nudged(eye, own_at), 0.0, 0.0), -lean);
                let parent = leaning(moved, group, (nudged(eye, parent_at), 0.0, 0.0), lean);
                holes += usize::from(own > 0.0 && parent <= 0.0);
            }
        }
        holes
    };
    assert_eq!(holes(KEEP_BAND), 0, "the band closes every hole");
    assert!(holes(0.0) > 0, "without it the rounding opens some");
}
