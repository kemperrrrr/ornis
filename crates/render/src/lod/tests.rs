use glam::{Mat4, Vec3};

use super::{DEFAULT_LOD_HYSTERESIS, LodSelection, LodView, ShadowLod};

/// Eye of the test views.
const EYE: Vec3 = Vec3::new(3.0, 2.0, 9.0);
/// Vertical field of view of the test views, in degrees: the projection
/// scale is `1 / tan(30°) = √3`.
const FOV_Y: f32 = 60.0;
/// Boundaries of the test selection; with `√3` they sit at eye distances
/// of about 17.3, 43.3, and 115.5 radii.
const SIZES: [f32; 3] = [0.1, 0.04, 0.015];

/// Perspective view from [`EYE`] looking down `-z`.
fn view_proj() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(EYE, EYE - Vec3::Z, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(FOV_Y.to_radians(), 1.5, 0.1, 500.0);
    proj * view
}

/// [`SIZES`] with `hysteresis`.
fn selection(hysteresis: f32) -> LodSelection {
    LodSelection {
        screen_sizes: SIZES,
        hysteresis,
    }
}

/// The view of [`selection`] in [`view_proj`].
fn lod(hysteresis: f32) -> LodView {
    LodView::of(selection(hysteresis), &view_proj()).expect("a perspective view with boundaries")
}

/// A point `ahead` units in front of [`EYE`].
fn ahead(ahead: f32) -> Vec3 {
    EYE - Vec3::Z * ahead
}

/// Eye distance per unit of radius of boundary `index`.
fn boundary(index: usize) -> f32 {
    3.0_f32.sqrt() / SIZES[index]
}

#[test]
fn spec_reads_off_and_up_to_three_sizes() {
    assert_eq!(LodSelection::from_spec(" OFF "), Some(LodSelection::OFF));
    assert_eq!(
        LodSelection::from_spec("0.1, 0.04,0.015"),
        Some(selection(DEFAULT_LOD_HYSTERESIS))
    );
    let one = LodSelection::from_spec("0.2").expect("one size");
    assert_eq!(one.screen_sizes, [0.2, 0.0, 0.0]);
    assert_eq!(one.boundaries().1, 1);
    assert_eq!(LodSelection::from_spec("0.1,0.05,0.02,0.01"), None);
    assert_eq!(LodSelection::from_spec("near"), None);
    assert_eq!(LodSelection::from_spec("0.1,,0.02"), None);
}

#[test]
fn boundaries_stop_at_the_first_unusable_size() {
    let usable = |screen_sizes, hysteresis| {
        LodSelection {
            screen_sizes,
            hysteresis,
        }
        .boundaries()
        .1
    };
    assert_eq!(usable(SIZES, 0.1), 3);
    assert_eq!(usable([0.1, 0.2, 0.01], 0.0), 1, "ascending");
    assert_eq!(usable([0.1, 0.0, 0.01], 0.0), 1, "zero ends the list");
    assert_eq!(usable([f32::NAN, 0.05, 0.01], 0.0), 0, "non-finite");
    assert_eq!(usable([-0.1, 0.05, 0.01], 0.0), 0, "negative");
    // 0.1 · 0.9 / 1.1 ≈ 0.0818: a closer next size would overlap bands.
    assert_eq!(usable([0.1, 0.085, 0.01], 0.1), 1, "overlapping bands");
    assert_eq!(usable([0.1, 0.08, 0.06], 0.1), 3);
    assert!(LodSelection::OFF.is_off());
    assert!(LodSelection::default().is_off());
}

#[test]
fn hysteresis_is_clamped_and_never_nan() {
    let band = |hysteresis| selection(hysteresis).band();
    assert_eq!(band(0.1), 0.1);
    assert_eq!(band(-1.0), 0.0);
    assert_eq!(band(2.0), 0.5);
    assert_eq!(band(f32::NAN), 0.0);
    assert_eq!(band(f32::INFINITY), 0.0);
}

#[test]
fn level_counts_the_boundaries_a_sphere_lies_beyond() {
    let view = lod(0.0);
    assert_eq!(view.levels(), 4);
    let level_at = |distance: f32| view.level(ahead(distance), 1.0, 0);
    assert_eq!(level_at(1.0), 0);
    assert_eq!(level_at(boundary(0) * 0.99), 0);
    assert_eq!(level_at(boundary(0) * 1.01), 1);
    assert_eq!(level_at(boundary(1) * 1.01), 2);
    assert_eq!(level_at(boundary(2) * 1.01), 3);
    assert_eq!(level_at(1.0e4), 3);
    // Twice the radius doubles the distance of every boundary.
    assert_eq!(view.level(ahead(boundary(0) * 1.5), 2.0, 0), 0);
}

#[test]
fn hysteresis_keeps_the_previous_side_inside_the_band() {
    let view = lod(0.1);
    let inside = ahead(boundary(0) * 1.05);
    assert_eq!(view.level(inside, 1.0, 0), 0, "finer stays finer");
    assert_eq!(view.level(inside, 1.0, 1), 1, "coarser stays coarser");
    assert_eq!(view.level(inside, 1.0, 3), 1, "from any coarser level");
    let beyond = ahead(boundary(0) * 1.15);
    assert_eq!(view.level(beyond, 1.0, 0), 1, "leaves past the band");
    let within = ahead(boundary(0) * 0.85);
    assert_eq!(view.level(within, 1.0, 1), 0, "comes back past the band");
    // A jump across several boundaries lands at once.
    assert_eq!(view.level(ahead(boundary(2) * 1.2), 1.0, 0), 3);
    assert_eq!(view.level(ahead(1.0), 1.0, 3), 0);
}

#[test]
fn the_level_is_a_fixed_point_of_itself() {
    let view = lod(0.1);
    for step in 0..400 {
        let distance = 1.0 + step as f32 * 0.4;
        for previous in 0..4 {
            let level = view.level(ahead(distance), 1.0, previous);
            assert_eq!(
                view.level(ahead(distance), 1.0, level),
                level,
                "distance {distance}, previous {previous}"
            );
        }
    }
}

#[test]
fn odd_spheres_draw_full_detail() {
    let view = lod(0.1);
    let far = ahead(1.0e4);
    assert_eq!(view.level(far, -1.0, 3), 0);
    assert_eq!(view.level(far, f32::NAN, 3), 0);
    assert_eq!(view.level(far, f32::INFINITY, 3), 0);
    assert_eq!(view.level(Vec3::splat(f32::NAN), 1.0, 3), 0);
}

#[test]
fn views_without_an_eye_or_boundaries_select_nothing() {
    assert_eq!(LodView::of(LodSelection::OFF, &view_proj()), None);
    let ortho = glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 10.0);
    assert_eq!(LodView::of(selection(0.1), &ortho), None);
    assert_eq!(LodView::of(selection(0.1), &Mat4::ZERO), None);
}

#[test]
fn shadow_levels_follow_the_camera_level() {
    for camera in 0..=3 {
        assert_eq!(ShadowLod::Full.level(camera, 3), 0);
        assert_eq!(ShadowLod::Camera.level(camera, 3), camera);
        assert_eq!(ShadowLod::Coarser.level(camera, 3), (camera + 1).min(3));
    }
    // A mesh with fewer levels than the camera picks clamps every policy.
    assert_eq!(ShadowLod::Camera.level(3, 1), 1);
    assert_eq!(ShadowLod::Coarser.level(u8::MAX, 2), 2);
    assert_eq!(ShadowLod::default(), ShadowLod::Camera);
}
