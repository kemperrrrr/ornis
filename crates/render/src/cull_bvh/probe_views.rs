//! Visibility volumes for environment, reflection, and irradiance probes.

use std::f32::consts::FRAC_PI_2;

use glam::Vec3;
use ornis_core::Meters;

use crate::camera::Frustum;
use crate::ibl::CubeFace;

use super::views::VisibilityVolume;

/// Minimal gap (m) between the clamped near and far planes of a capture face.
const MIN_PROBE_DEPTH_SPAN: f32 = 1.0e-3;

/// Spherical influence volume around `position` with capture/blend `radius`.
#[must_use]
// qual:api — #239 probe query API; in-tree callers are tests.
pub const fn influence_sphere(position: Vec3, radius: Meters) -> VisibilityVolume {
    VisibilityVolume::sphere(position, radius)
}

/// Forward and up vectors matching the hardware cubemap face frame (`+X..-Z`).
const fn cube_face_frame(face: CubeFace) -> (Vec3, Vec3) {
    match face {
        CubeFace::PositiveX => (Vec3::X, Vec3::NEG_Y),
        CubeFace::NegativeX => (Vec3::NEG_X, Vec3::NEG_Y),
        CubeFace::PositiveY => (Vec3::Y, Vec3::Z),
        CubeFace::NegativeY => (Vec3::NEG_Y, Vec3::NEG_Z),
        CubeFace::PositiveZ => (Vec3::Z, Vec3::NEG_Y),
        CubeFace::NegativeZ => (Vec3::NEG_Z, Vec3::NEG_Y),
    }
}

/// Clamps `(near, far)` to a positive, non-empty depth range.
fn clamp_depth(near: Meters, far: Meters) -> (f32, f32) {
    let near_m = near.get().max(MIN_PROBE_DEPTH_SPAN);
    (near_m, far.get().max(near_m + MIN_PROBE_DEPTH_SPAN))
}

/// 90° capture frustum of `face` over an already clamped depth range.
fn face_frustum(position: Vec3, depth: (f32, f32), face: CubeFace) -> Frustum {
    let (forward, up) = cube_face_frame(face);
    let view = glam::camera::rh::view::look_at_mat4(position, position + forward, up);
    let proj = glam::camera::rh::proj::directx::perspective(FRAC_PI_2, 1.0, depth.0, depth.1);
    Frustum::from_view_proj(&(proj * view))
}

/// Single 90° capture frustum for `face` of a cubemap probe at `position`.
#[must_use]
// qual:api — #239 probe query API; in-tree callers are tests.
pub fn cube_face(position: Vec3, near: Meters, far: Meters, face: CubeFace) -> Frustum {
    face_frustum(position, clamp_depth(near, far), face)
}

/// All six 90° capture frustums of a probe at `position` in [`CubeFace::ALL`] order.
#[must_use]
// qual:api — #239 probe query API; in-tree callers are tests.
pub fn all_cube_faces(position: Vec3, near: Meters, far: Meters) -> [Frustum; 6] {
    let depth = clamp_depth(near, far);
    CubeFace::ALL.map(|face| face_frustum(position, depth, face))
}
