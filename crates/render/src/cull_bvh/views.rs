//! Shared visibility volumes (`VisibilityVolume`) and typed query builders
//! for camera frustums, shadow maps (`ShadowQuery`), and reflection/irradiance
//! probes (`ProbeQuery`) evaluated over [`super::CullBvh`].

use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Vec3};
use ornis_assets::LightDesc;
use ornis_core::{Degrees, Meters, UnitVec3};

use crate::camera::Frustum;
use crate::ibl::CubeFace;

/// Default half-extent (m) of the legacy origin-centered directional shadow box.
const DIR_SHADOW_DEFAULT_HALF: f32 = 12.0;

/// Distance (m) from the origin to the default directional shadow eye.
const DIR_SHADOW_DEFAULT_EYE_DIST: f32 = 30.0;

/// Depth margin (m) around the directional shadow box (`near`/`far` offset).
const DIR_SHADOW_DEPTH_MARGIN: f32 = 20.0;

/// Extra far-plane padding (m) behind a scene-fitted directional shadow box.
const DIR_SHADOW_FIT_FAR_PAD: f32 = 10.0;

/// Threshold on `|axis.y|` above which look-at switches its up vector to `+X`.
const UP_AXIS_DOT_LIMIT: f32 = 0.98;

/// Near plane (m) of a spotlight shadow perspective frustum.
const SPOT_SHADOW_NEAR: f32 = 0.5;

/// Near plane (m) shared by point-light shadow cube faces.
const POINT_SHADOW_CUBE_NEAR: f32 = 0.1;

/// Minimum clamped far plane (m) for local-light and probe perspective faces.
const MIN_PERSPECTIVE_FAR: f32 = 1.0;

/// Minimal gap (m) enforced when a caller passes `far <= near` to [`ProbeQuery`].
const MIN_PROBE_DEPTH_SPAN: f32 = 1.0e-3;

/// Conservative world-space visibility volume queried against [`super::CullBvh`].
///
/// Unifies camera view frustums, directional/spot/cube-face shadow frustums,
/// omni-directional point-light ranges, and spherical probe influence zones
/// behind one typed value without ad-hoc boolean mode flags.
#[derive(Debug, Clone)]
pub enum VisibilityVolume {
    /// Six-plane view-projection frustum (`directx` `[0, 1]` depth convention).
    Frustum(Frustum),
    /// Closed world-space sphere `(center, radius)` in meters.
    Sphere {
        /// Sphere center in world space.
        center: Vec3,
        /// Sphere radius in meters.
        radius: f32,
    },
}

impl VisibilityVolume {
    /// Extracts a six-plane [`VisibilityVolume::Frustum`] from `view_proj`.
    #[must_use]
    pub fn from_view_proj(view_proj: &Mat4) -> Self {
        let extract = |vp: &Mat4| Frustum::from_view_proj(vp);
        Self::Frustum(extract(view_proj))
    }

    /// Builds a spherical [`VisibilityVolume::Sphere`] from `center` and `radius`.
    #[must_use]
    pub const fn sphere(center: Vec3, radius: Meters) -> Self {
        Self::Sphere {
            center,
            radius: radius.get(),
        }
    }
}

/// Shadow-caster visibility volumes derived from a shadowed [`LightDesc`].
#[derive(Debug, Clone)]
pub enum LightShadowViews {
    /// Single orthographic shadow frustum for a directional light.
    Directional(Frustum),
    /// Single perspective cone frustum for a spotlight.
    Spot(Frustum),
    /// Spherical range pre-filter plus six 90° cube-face frustums for a point light.
    Point {
        /// Broad spherical range volume (`position`, `range`) covering all faces.
        range: VisibilityVolume,
        /// Per-face 90° perspective frustums ordered by [`CubeFace::ALL`].
        faces: Box<[Frustum; 6]>,
    },
}

/// Builders producing shadow-caster query volumes matching `Renderer3D`'s
/// directional, spotlight, and point-cube shadow projections.
#[derive(Debug, Clone, Copy)]
pub struct ShadowQuery;

impl ShadowQuery {
    /// Default origin-centered orthographic frustum (`±12 m`) for a directional
    /// light whose `to_light` unit vector points from the scene toward the light.
    #[must_use]
    pub fn directional(to_light: UnitVec3) -> Frustum {
        let build = |dir: Vec3| {
            let up = non_collinear_up(dir);
            let view = glam::camera::rh::view::look_at_mat4(
                dir * DIR_SHADOW_DEFAULT_EYE_DIST,
                Vec3::ZERO,
                up,
            );
            let proj = glam::camera::rh::proj::directx::orthographic(
                -DIR_SHADOW_DEFAULT_HALF,
                DIR_SHADOW_DEFAULT_HALF,
                -DIR_SHADOW_DEFAULT_HALF,
                DIR_SHADOW_DEFAULT_HALF,
                DIR_SHADOW_DEFAULT_EYE_DIST - DIR_SHADOW_DEPTH_MARGIN,
                DIR_SHADOW_DEFAULT_EYE_DIST + DIR_SHADOW_DEPTH_MARGIN,
            );
            let vp = proj * view;
            Frustum::from_view_proj(&vp)
        };
        build(to_light.get())
    }

    /// Scene-fitted orthographic frustum around `center` with half-extent
    /// `max(half_extent, 12 m)` matching `Renderer3D::set_shadow_bounds`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn directional_fitted(to_light: UnitVec3, center: Vec3, half_extent: Meters) -> Frustum {
        let build = |dir: Vec3, raw_center: Vec3, raw_half: f32| {
            let (fit_center, fit_half) = if raw_center.is_finite() && raw_half.is_finite() {
                (raw_center, raw_half.max(DIR_SHADOW_DEFAULT_HALF))
            } else {
                (Vec3::ZERO, DIR_SHADOW_DEFAULT_HALF)
            };
            let dist = fit_half + DIR_SHADOW_DEPTH_MARGIN;
            let up = non_collinear_up(dir);
            let eye = fit_center + dir * dist;
            let view = glam::camera::rh::view::look_at_mat4(eye, fit_center, up);
            let proj = glam::camera::rh::proj::directx::orthographic(
                -fit_half,
                fit_half,
                -fit_half,
                fit_half,
                1.0,
                dist + fit_half + DIR_SHADOW_FIT_FAR_PAD,
            );
            let vp = proj * view;
            Frustum::from_view_proj(&vp)
        };
        build(to_light.get(), center, half_extent.get())
    }

    /// Perspective cone frustum (`fov = 2 * outer_angle`, aspect `1.0`) for a
    /// spotlight at `position` aimed along `direction` out to `range`.
    #[must_use]
    pub fn spot(
        position: Vec3,
        direction: UnitVec3,
        outer_angle: Degrees,
        range: Meters,
    ) -> Frustum {
        let build = |axis: Vec3, deg: f32, r: f32| {
            let up = non_collinear_up(axis);
            let view = glam::camera::rh::view::look_at_mat4(position, position + axis, up);
            let proj = glam::camera::rh::proj::directx::perspective(
                deg.to_radians() * 2.0,
                1.0,
                SPOT_SHADOW_NEAR,
                r.max(MIN_PERSPECTIVE_FAR),
            );
            let vp = proj * view;
            Frustum::from_view_proj(&vp)
        };
        build(direction.get(), outer_angle.get(), range.get())
    }

    /// Omni-directional spherical range volume covering all six shadow cube
    /// faces of a point light at `position` with cutoff `range`.
    #[must_use]
    pub const fn point_range(position: Vec3, range: Meters) -> VisibilityVolume {
        VisibilityVolume::sphere(position, range)
    }

    /// Single 90° cube-face frustum for a shadowed point light at `position`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn point_face(position: Vec3, range: Meters, face: CubeFace) -> Frustum {
        let build = |r: f32| {
            cube_face_frustum(
                position,
                POINT_SHADOW_CUBE_NEAR,
                r.max(MIN_PERSPECTIVE_FAR),
                face,
            )
        };
        build(range.get())
    }

    /// All six 90° cube-face frustums for a shadowed point light in
    /// [`CubeFace::ALL`] order.
    #[must_use]
    pub fn point_all_faces(position: Vec3, range: Meters) -> [Frustum; 6] {
        let near = POINT_SHADOW_CUBE_NEAR;
        let far = range.get().max(MIN_PERSPECTIVE_FAR);
        CubeFace::ALL.map(|face| cube_face_frustum(position, near, far, face))
    }

    /// Builds the typed shadow query volumes for `light`, or returns `None`
    /// when `light` has `ShadowCast::Disabled`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn for_light(light: &LightDesc) -> Option<LightShadowViews> {
        let build = |desc: &LightDesc| match *desc {
            LightDesc::Directional {
                direction, shadow, ..
            } => shadow
                .is_enabled()
                .then(|| LightShadowViews::Directional(Self::directional(direction))),
            LightDesc::Spot {
                position,
                direction,
                range,
                outer_angle,
                shadow,
                ..
            } => shadow.is_enabled().then(|| {
                LightShadowViews::Spot(Self::spot(position, direction, outer_angle, range))
            }),
            LightDesc::Point {
                position,
                range,
                shadow,
                ..
            } => shadow.is_enabled().then(|| LightShadowViews::Point {
                range: Self::point_range(position, range),
                faces: Box::new(Self::point_all_faces(position, range)),
            }),
        };
        build(light)
    }
}

/// Builders producing visibility volumes for environment, reflection, and
/// irradiance probes over [`super::CullBvh`].
#[derive(Debug, Clone, Copy)]
pub struct ProbeQuery;

impl ProbeQuery {
    /// Spherical influence volume around `position` with capture/blend `radius`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub const fn influence_sphere(position: Vec3, radius: Meters) -> VisibilityVolume {
        VisibilityVolume::sphere(position, radius)
    }

    /// Single 90° capture frustum for `face` of a cubemap probe at `position`.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn cube_face(position: Vec3, near: Meters, far: Meters, face: CubeFace) -> Frustum {
        let build = |n: f32, f: f32| {
            let clamped_near = n.max(MIN_PROBE_DEPTH_SPAN);
            let clamped_far = f.max(clamped_near + MIN_PROBE_DEPTH_SPAN);
            cube_face_frustum(position, clamped_near, clamped_far, face)
        };
        build(near.get(), far.get())
    }

    /// All six 90° cubemap capture frustums for a probe at `position` in
    /// [`CubeFace::ALL`] order.
    #[must_use]
    // qual:api — #239 shadow/probe query API; in-tree callers are tests.
    pub fn all_cube_faces(position: Vec3, near: Meters, far: Meters) -> [Frustum; 6] {
        let build = |n: Meters, f: Meters| {
            let near_m = n.get().max(MIN_PROBE_DEPTH_SPAN);
            let far_m = f.get().max(near_m + MIN_PROBE_DEPTH_SPAN);
            CubeFace::ALL.map(|face| cube_face_frustum(position, near_m, far_m, face))
        };
        build(near, far)
    }
}

/// Selects a world-space up vector guaranteed not to be collinear with `axis`.
#[must_use]
pub(super) fn non_collinear_up(axis: Vec3) -> Vec3 {
    if axis.y.abs() > UP_AXIS_DOT_LIMIT {
        Vec3::X
    } else {
        Vec3::Y
    }
}

/// Forward and up vectors matching the hardware cubemap face frame (`+X..-Z`).
#[must_use]
pub(super) const fn cube_face_frame(face: CubeFace) -> (Vec3, Vec3) {
    match face {
        CubeFace::PositiveX => (Vec3::X, Vec3::NEG_Y),
        CubeFace::NegativeX => (Vec3::NEG_X, Vec3::NEG_Y),
        CubeFace::PositiveY => (Vec3::Y, Vec3::Z),
        CubeFace::NegativeY => (Vec3::NEG_Y, Vec3::NEG_Z),
        CubeFace::PositiveZ => (Vec3::Z, Vec3::NEG_Y),
        CubeFace::NegativeZ => (Vec3::NEG_Z, Vec3::NEG_Y),
    }
}

/// Shared 90° cubemap face [`Frustum`] used by both point-shadow cubes and
/// reflection/irradiance probe capture passes.
#[must_use]
pub(super) fn cube_face_frustum(origin: Vec3, near: f32, far: f32, face: CubeFace) -> Frustum {
    let build = |eye: Vec3, z_near: f32, z_far: f32| {
        let (forward, up) = cube_face_frame(face);
        let view = glam::camera::rh::view::look_at_mat4(eye, eye + forward, up);
        let proj = glam::camera::rh::proj::directx::perspective(FRAC_PI_2, 1.0, z_near, z_far);
        let vp = proj * view;
        Frustum::from_view_proj(&vp)
    };
    build(origin, near, far)
}
