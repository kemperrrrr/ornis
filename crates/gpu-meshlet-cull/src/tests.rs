use ornis_gpu_shader::abs;

use crate::geometry::{Bounds, Model, cone_margin, world_sphere};
use crate::{CONE_SLACK, ROUNDING, SPHERE_SLACK, WORKGROUP, listed_groups};

/// A model scaling by `scale` per axis, then moving by `w`.
fn scaled(scale: (f32, f32, f32), w: (f32, f32, f32)) -> Model {
    Model {
        x: (scale.0, 0.0, 0.0),
        y: (0.0, scale.1, 0.0),
        z: (0.0, 0.0, scale.2),
        w,
    }
}

/// A meshlet around `(0, 0, 1)` of radius `0.25` whose triangles face `+z`
/// within 30° (`cutoff = sin 30°`).
fn cap() -> Bounds {
    Bounds {
        center: (0.0, 0.0, 1.0),
        radius: 0.25,
        axis: (0.0, 0.0, 1.0),
        cutoff: 0.5,
    }
}

/// The centre moves with the model and the radius takes the largest scale,
/// grown by the slack and the rounding bound of the centre's terms.
#[test]
fn the_world_sphere_follows_the_model() {
    let sphere = world_sphere(scaled((1.0, 3.0, 2.0), (10.0, -4.0, 0.5)), cap());
    assert_eq!((sphere.x, sphere.y, sphere.z), (10.0, -4.0, 2.5));
    let radius = 0.25 * 3.0;
    let rounding = ROUNDING * (10.0 + 4.0 + 2.0 + 0.5);
    let expected = radius + radius * SPHERE_SLACK + rounding;
    assert!(abs(sphere.reach - expected) < 1e-6, "{}", sphere.reach);
}

/// Seen from below (`−z`) the cap faces away; from above, or from the side
/// within the cone's spread, it does not.
#[test]
fn the_cone_faces_away_only_from_behind() {
    let model = scaled((1.0, 1.0, 1.0), (0.0, 0.0, 0.0));
    assert!(cone_margin(model, cap(), (0.0, 0.0, -5.0)) > 0.0);
    assert!(cone_margin(model, cap(), (0.0, 0.0, 5.0)) < 0.0);
    assert!(cone_margin(model, cap(), (5.0, 0.0, 1.0)) < 0.0);
}

/// The margin grows with the slack: a meshlet the plain test would just
/// drop is kept.
#[test]
fn the_cone_margin_takes_the_slack() {
    let model = scaled((1.0, 1.0, 1.0), (0.0, 0.0, 0.0));
    let eye = (0.0, 0.0, -3.0);
    // dot(c − e, axis) = 4, cutoff · |c − e| + r = 2.25.
    let margin = cone_margin(model, cap(), eye);
    let expected = 4.0 - 2.25 - CONE_SLACK * (4.0 + 0.25);
    assert!(abs(margin - expected) < 1e-5, "{margin}");
}

/// The eye moves into object space through the inverse model: a stretched
/// and moved instance gives the same verdict as its object-space eye.
#[test]
fn the_eye_moves_into_object_space() {
    let model = scaled((2.0, 0.5, 4.0), (1.0, 2.0, 3.0));
    // World eye (1, 2, −17) is object (0, 0, −5).
    let world = cone_margin(model, cap(), (1.0, 2.0, -17.0));
    let object = cone_margin(
        scaled((1.0, 1.0, 1.0), (0.0, 0.0, 0.0)),
        cap(),
        (0.0, 0.0, -5.0),
    );
    assert!(abs(world - object) < 1e-5, "{world} vs {object}");
}

/// A mirrored or singular model never drops, nor does a NaN.
#[test]
fn mirrored_and_broken_models_keep_every_meshlet() {
    let eye = (0.0, 0.0, -5.0);
    let mirrored = scaled((-1.0, 1.0, 1.0), (0.0, 0.0, 0.0));
    assert!(cone_margin(mirrored, cap(), eye) <= 0.0);
    let flat = cone_margin(scaled((1.0, 1.0, 0.0), (0.0, 0.0, 0.0)), cap(), eye);
    assert!(flat <= 0.0 || flat.is_nan(), "{flat}");
    let broken = cone_margin(scaled((f32::NAN, 1.0, 1.0), (0.0, 0.0, 0.0)), cap(), eye);
    assert!(broken <= 0.0 || broken.is_nan(), "{broken}");
}

/// The dispatch covers the listed instances, never more than the region
/// holds, and stays within the device's workgroup limit.
#[test]
fn the_dispatch_covers_the_listed_instances() {
    assert_eq!(listed_groups(0, 4096, 65_535), 0, "nothing listed");
    assert_eq!(listed_groups(1, 4096, 65_535), 1);
    assert_eq!(listed_groups(WORKGROUP, 4096, 65_535), 1);
    assert_eq!(listed_groups(WORKGROUP + 1, 4096, 65_535), 2);
    assert_eq!(
        listed_groups(10_000, 4096, 65_535),
        4096 / WORKGROUP,
        "the culler counts the instances it could not store too"
    );
    assert_eq!(listed_groups(u32::MAX, u32::MAX, 7), 7, "the device limit");
}
