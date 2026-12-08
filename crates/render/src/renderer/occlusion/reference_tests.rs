//! The CPU reference of the Hi-Z kernels on hand-made depths: the pyramid
//! of a ramp, a wall hiding what stands behind it, and every doubtful case
//! kept. The GPU kernels are checked against it in
//! `tests/occlusion_parity.rs`.

use glam::{Mat4, Quat, Vec3};

use super::reference::{hiz_reference_occluded, hiz_reference_pyramid};

/// Depth size of the wall scenes (16:9).
const SIZE: (u32, u32) = (64, 36);
/// Vertical field of view of the wall scenes (radians).
const FOV_Y: f32 = std::f32::consts::FRAC_PI_3;
/// Near and far planes of the wall scenes (m).
const PLANES: (f32, f32) = (0.1, 100.0);
/// Distance of the wall in front of the eye (m).
const WALL: f32 = 5.0;
/// Distance of the spheres behind the wall (m).
const FAR: f32 = 20.0;
/// Radius of the small test spheres (m).
const SMALL: f32 = 0.5;
/// Side offset that puts a sphere at `FAR` in the left or right half.
const SIDE: f32 = 10.0;

/// The camera at the origin looking down `-z`, `0..1` depth like wgpu.
fn view_proj() -> Mat4 {
    let aspect = SIZE.0 as f32 / SIZE.1 as f32;
    let projection =
        glam::camera::rh::proj::directx::perspective(FOV_Y, aspect, PLANES.0, PLANES.1);
    projection * glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y)
}

/// The model of a sphere of `radius` at `center`.
fn sphere(center: Vec3, radius: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(radius), Quat::IDENTITY, center)
}

/// The depth of a wall `WALL` m out over the columns `columns` (the far
/// plane elsewhere), and its pyramid.
fn wall(columns: std::ops::Range<u32>) -> Vec<f32> {
    let near = view_proj().project_point3(Vec3::new(0.0, 0.0, -WALL)).z;
    let depth: Vec<f32> = (0..SIZE.1)
        .flat_map(|_| (0..SIZE.0).map(|x| if columns.contains(&x) { near } else { 1.0 }))
        .collect();
    hiz_reference_pyramid(&depth, SIZE)
}

#[test]
fn reference_pyramid_keeps_the_farthest_depth_of_each_clamped_block() {
    let depth: Vec<f32> = (0..15).map(|index| index as f32).collect();
    let pyramid = hiz_reference_pyramid(&depth, (5, 3));
    // Level 0 (3×2): blocks of the 5×3 ramp, the odd column and row
    // clamped; level 1 (2×1) and level 2 (1×1) reduce the level below.
    let expected = [6.0, 8.0, 9.0, 11.0, 13.0, 14.0, 13.0, 14.0, 14.0];
    assert_eq!(pyramid, expected);
    assert!(hiz_reference_pyramid(&[], (0, 0)).is_empty());
}

#[test]
fn reference_test_culls_what_the_wall_hides_and_keeps_the_rest() {
    let vp = view_proj();
    let full = wall(0..SIZE.0);
    let behind = sphere(Vec3::new(0.0, 0.0, -FAR), SMALL);
    let large = sphere(Vec3::new(0.0, 0.0, -FAR * 2.0), WALL);
    let in_front = sphere(Vec3::new(0.0, 0.0, -2.0), SMALL);
    assert!(hiz_reference_occluded(&vp, (&full, SIZE), &behind));
    assert!(
        hiz_reference_occluded(&vp, (&full, SIZE), &large),
        "a wide sphere reads a coarser level"
    );
    assert!(!hiz_reference_occluded(&vp, (&full, SIZE), &in_front));
    let left = wall(0..SIZE.0 / 2);
    let left_sphere = sphere(Vec3::new(-SIDE, 0.0, -FAR), SMALL);
    let right_sphere = sphere(Vec3::new(SIDE, 0.0, -FAR), SMALL);
    assert!(hiz_reference_occluded(&vp, (&left, SIZE), &left_sphere));
    assert!(!hiz_reference_occluded(&vp, (&left, SIZE), &right_sphere));
    assert!(
        !hiz_reference_occluded(&vp, (&left, SIZE), &behind),
        "straddles the wall's edge"
    );
}

#[test]
fn reference_test_keeps_every_doubtful_candidate() {
    let vp = view_proj();
    let full = wall(0..SIZE.0);
    let behind = sphere(Vec3::new(0.0, 0.0, -FAR), SMALL);
    assert!(
        !hiz_reference_occluded(&vp, (&[], SIZE), &behind),
        "no previous pyramid"
    );
    let cleared = wall(0..0);
    assert!(
        !hiz_reference_occluded(&vp, (&cleared, SIZE), &behind),
        "nothing drawn"
    );
    let around_eye = sphere(Vec3::ZERO, SMALL);
    assert!(
        !hiz_reference_occluded(&vp, (&full, SIZE), &around_eye),
        "a corner behind the eye"
    );
    let nan = Mat4::from_cols_array(&[f32::NAN; 16]);
    assert!(
        !hiz_reference_occluded(&vp, (&full, SIZE), &nan),
        "a NaN radius"
    );
    let outside = sphere(Vec3::new(0.0, 0.0, -FAR), SMALL);
    let short = &full[..1];
    assert!(
        !hiz_reference_occluded(&vp, (short, SIZE), &outside),
        "reads past the pyramid"
    );
}
