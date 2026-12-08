use glam::{Mat4, Vec3};

use super::{DetailCulling, DetailView};

/// Eye of the test views.
const EYE: Vec3 = Vec3::new(3.0, 2.0, 9.0);
/// Vertical field of view of the test views, in degrees.
const FOV_Y: f32 = 60.0;

/// Perspective view from [`EYE`] looking down `-z`, with `jitter` added to
/// clip x/y the way TAA offsets the projection.
fn view_proj(jitter: (f32, f32)) -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(EYE, EYE - Vec3::Z, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(FOV_Y.to_radians(), 1.5, 0.1, 500.0);
    let shift = Mat4::from_translation(Vec3::new(jitter.0, jitter.1, 0.0));
    shift * proj * view
}

/// Thresholds with only a draw distance.
fn distance(max_distance: f32) -> DetailCulling {
    DetailCulling {
        max_distance,
        min_screen_size: 0.0,
    }
}

/// Thresholds with only a screen size.
fn size(min_screen_size: f32) -> DetailCulling {
    DetailCulling {
        max_distance: 0.0,
        min_screen_size,
    }
}

/// The test of `culling` in the unjittered view.
fn detail(culling: DetailCulling) -> DetailView {
    DetailView::of(culling, &view_proj((0.0, 0.0))).expect("a perspective view with a threshold")
}

/// A point `ahead` units in front of [`EYE`].
fn ahead(ahead: f32) -> Vec3 {
    EYE - Vec3::Z * ahead
}

#[test]
fn thresholds_that_are_not_finite_and_positive_are_off() {
    let vp = view_proj((0.0, 0.0));
    assert!(DetailCulling::OFF.is_off());
    assert_eq!(DetailCulling::default(), DetailCulling::OFF);
    for value in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let culling = DetailCulling {
            max_distance: value,
            min_screen_size: value,
        };
        assert!(culling.is_off(), "{value}");
        assert_eq!(DetailView::of(culling, &vp), None, "{value}");
    }
    assert!(!distance(10.0).is_off());
    assert!(!size(0.01).is_off());
}

#[test]
fn the_eye_comes_back_from_the_view_projection_with_and_without_jitter() {
    let plain = detail(distance(10.0));
    assert!(plain.eye.distance(EYE) < 1e-4, "{:?}", plain.eye);
    let culling = size(0.01);
    let still = detail(culling);
    let jittered = DetailView::of(culling, &view_proj((0.003, -0.002))).expect("perspective");
    assert!(jittered.eye.distance(EYE) < 1e-4, "{:?}", jittered.eye);
    let drift = (jittered.size_scale - still.size_scale).abs();
    assert!(drift <= still.size_scale * 1e-6, "{drift}");
}

#[test]
fn orthographic_and_degenerate_views_are_never_detail_culled() {
    let view = glam::camera::rh::view::look_at_mat4(EYE, Vec3::ZERO, Vec3::Y);
    let ortho = glam::camera::rh::proj::directx::orthographic(-4.0, 4.0, -3.0, 3.0, 0.1, 50.0);
    let culling = DetailCulling {
        max_distance: 10.0,
        min_screen_size: 0.01,
    };
    assert_eq!(DetailView::of(culling, &(ortho * view)), None);
    assert_eq!(DetailView::of(culling, &Mat4::ZERO), None);
    assert_eq!(DetailView::of(culling, &Mat4::NAN), None);
}

#[test]
fn the_draw_distance_drops_spheres_whose_surface_lies_beyond_it() {
    let test = detail(distance(10.0));
    assert_eq!(test.max_distance, 10.0);
    assert_eq!(test.size_scale, 0.0);
    assert!(!test.keeps(ahead(11.0), 0.5), "surface at 10.5");
    assert!(test.keeps(ahead(11.0), 1.5), "surface at 9.5");
    assert!(test.keeps(EYE + Vec3::X * 9.0, 0.1), "beside the eye");
    assert!(
        !test.keeps(EYE - Vec3::new(8.0, 8.0, 0.0), 0.5),
        "behind and aside"
    );
}

#[test]
fn the_size_scale_matches_the_projected_diameter() {
    let culling = size(0.01);
    let test = detail(culling);
    let vp = view_proj((0.0, 0.0));
    let (radius, depth) = (0.1, 17.0);
    let ndc_y = |point: Vec3| {
        let clip = vp * point.extend(1.0);
        clip.y / clip.w
    };
    // Half the viewport height spans one NDC unit, so the diameter share is
    // the NDC half-extent of the sphere.
    let share = ndc_y(ahead(depth) + Vec3::Y * radius) - ndc_y(ahead(depth));
    let estimate = radius * test.size_scale * culling.min_screen_size / depth;
    assert!(
        (share - estimate).abs() < share * 1e-3,
        "{share} {estimate}"
    );
    let edge = radius * test.size_scale;
    let expected = radius / (FOV_Y.to_radians() / 2.0).tan() / culling.min_screen_size;
    assert!(
        (edge - expected).abs() < expected * 1e-5,
        "{edge} {expected}"
    );
    assert!(test.keeps(ahead(edge * 0.98), radius));
    assert!(!test.keeps(ahead(edge * 1.02), radius));
}

#[test]
fn both_thresholds_drop_a_sphere_either_one_drops() {
    let test = detail(DetailCulling {
        max_distance: 30.0,
        min_screen_size: 0.01,
    });
    assert!(test.keeps(ahead(5.0), 0.1));
    assert!(!test.keeps(ahead(25.0), 0.1), "too small");
    assert!(!test.keeps(ahead(40.0), 5.0), "too far");
    assert!(test.keeps(ahead(29.0), 5.0), "large and near enough");
}

#[test]
fn non_finite_and_negative_spheres_are_kept() {
    let test = detail(DetailCulling {
        max_distance: 1.0,
        min_screen_size: 0.5,
    });
    let far = ahead(100.0);
    assert!(test.keeps(Vec3::NAN, 0.1));
    assert!(test.keeps(Vec3::new(f32::INFINITY, 0.0, 0.0), 0.1));
    assert!(test.keeps(far, f32::NAN));
    assert!(test.keeps(far, f32::INFINITY));
    assert!(test.keeps(far, -1.0));
    assert!(!test.keeps(far, 0.0), "a point far away is dropped");
}

#[test]
fn specs_name_off_a_distance_and_both_thresholds() {
    let both = DetailCulling {
        max_distance: 500.0,
        min_screen_size: 0.002,
    };
    let size_only = DetailCulling {
        max_distance: 0.0,
        min_screen_size: 0.002,
    };
    for (spec, expected) in [
        ("off", Some(DetailCulling::OFF)),
        (" OFF ", Some(DetailCulling::OFF)),
        ("", Some(DetailCulling::OFF)),
        ("500", Some(distance(500.0))),
        ("500, 0.002", Some(both)),
        (",0.002", Some(size_only)),
        ("far", None),
        ("500,tiny", None),
    ] {
        assert_eq!(DetailCulling::from_spec(spec), expected, "{spec:?}");
    }
}
