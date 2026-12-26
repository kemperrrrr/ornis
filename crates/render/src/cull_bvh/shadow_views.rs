//! Shadow-caster query volumes built from the renderer's own shadow
//! view-projections, so a caster query sees exactly what each shadow map
//! rasterizes (#239).

use glam::Vec3;
use ornis_assets::LightDesc;
use ornis_core::{Degrees, Meters, UnitVec3};

use crate::camera::Frustum;
use crate::ibl::CubeFace;

use super::views::{CsmFrame, LightShadowViews, ShadowRig, VisibilityVolume};

/// Largest spot `outer_angle` (degrees) that still gets a perspective
/// frustum (field of view `2 × angle` stays below 180°). Wider cones use
/// the conservative range sphere.
const MAX_SPOT_FRUSTUM_ANGLE_DEG: f32 = 89.0;

/// Frustum of a column-major view-projection array.
fn frustum_of(cols: &[[f32; 4]; 4]) -> Frustum {
    Frustum::from_view_proj(&glam::Mat4::from_cols_array_2d(cols))
}

/// Legacy origin-centered directional shadow frustum (no scene fit, no CSM).
#[must_use]
pub fn directional(to_light: UnitVec3) -> Frustum {
    frustum_of(&crate::renderer::dir_shadow_vp(to_light.get()))
}

/// Directional shadow frustum fitted to the scene AABB `bounds`, as after
/// `Renderer3D::set_shadow_bounds(min, max)`.
#[must_use]
pub fn directional_fitted(to_light: UnitVec3, bounds: ([f32; 3], [f32; 3])) -> Frustum {
    let (center, half) = crate::renderer::shadow_fit_for_bounds(bounds.0, bounds.1);
    let vp = crate::renderer::dir_shadow_vp_fitted(to_light.get(), center, half);
    frustum_of(&vp)
}

/// Cube around the fitted scene box, used as the cascade depth fallback.
fn fitted_cube(bounds: ([f32; 3], [f32; 3])) -> ([f32; 3], [f32; 3]) {
    let (center, half) = crate::renderer::shadow_fit_for_bounds(bounds.0, bounds.1);
    let corner = |sign: f32| center.map(|axis| axis + sign * half);
    (corner(-1.0), corner(1.0))
}

/// Cascade frustums of the CSM owner light, or `None` when the camera
/// description is degenerate (the renderer then keeps the single map).
#[must_use]
pub fn cascades(
    frame: &CsmFrame,
    to_light: UnitVec3,
    casters: Option<([f32; 3], [f32; 3])>,
) -> Option<[Frustum; crate::renderer::CSM_CASCADES]> {
    let vps = crate::renderer::csm_cascade_vps_ex(
        frame.inv_view_proj,
        frame.camera,
        to_light.get(),
        casters,
        frame.reverse_z,
        frame.infinite_far,
    )?;
    Some(vps.map(|cols| frustum_of(&cols)))
}

/// Spotlight shadow volume: the renderer's cone frustum, or the range sphere
/// when `outer_angle` is not finite or exceeds 89° (a 180°+ perspective
/// projection is degenerate, and the sphere still bounds the lit region).
#[must_use]
pub fn spot(
    position: Vec3,
    direction: UnitVec3,
    outer_angle: Degrees,
    range: Meters,
) -> VisibilityVolume {
    let angle = outer_angle.get();
    if !(angle.is_finite() && angle <= MAX_SPOT_FRUSTUM_ANGLE_DEG) {
        return point_range(position, range);
    }
    let vp =
        crate::renderer::spot_shadow_vp(position.to_array(), direction.get(), angle, range.get());
    VisibilityVolume::Frustum(frustum_of(&vp))
}

/// Spherical range volume covering all six cube faces of a point light.
#[must_use]
pub const fn point_range(position: Vec3, range: Meters) -> VisibilityVolume {
    VisibilityVolume::sphere(position, range)
}

/// One point-light shadow cube-face frustum.
#[must_use]
pub fn point_face(position: Vec3, range: Meters, face: CubeFace) -> Frustum {
    let vp = crate::renderer::point_cube_face_vp(position.to_array(), range.get(), face as usize);
    frustum_of(&vp)
}

/// All six point-light cube-face frustums in [`CubeFace::ALL`] order.
#[must_use]
pub fn point_all_faces(position: Vec3, range: Meters) -> [Frustum; 6] {
    CubeFace::ALL.map(|face| point_face(position, range, face))
}

/// Directional volumes: cascades when `rig.csm` is set and fits, else the
/// fitted or legacy single map.
fn directional_views(to_light: UnitVec3, rig: &ShadowRig) -> LightShadowViews {
    let casters = rig.csm_casters.or(rig.scene_bounds.map(fitted_cube));
    let fitted = rig
        .csm
        .and_then(|frame| cascades(&frame, to_light, casters));
    match (fitted, rig.scene_bounds) {
        (Some(frustums), _) => LightShadowViews::Cascades(Box::new(frustums)),
        (None, Some(bounds)) => LightShadowViews::Directional(directional_fitted(to_light, bounds)),
        (None, None) => LightShadowViews::Directional(directional(to_light)),
    }
}

/// Volumes for one light regardless of its shadow flag.
fn light_views(light: &LightDesc, rig: &ShadowRig) -> LightShadowViews {
    match *light {
        LightDesc::Directional { direction, .. } => directional_views(direction, rig),
        LightDesc::Spot {
            position,
            direction,
            range,
            outer_angle,
            ..
        } => LightShadowViews::Spot(spot(position, direction, outer_angle, range)),
        LightDesc::Point {
            position, range, ..
        } => LightShadowViews::Point {
            range: point_range(position, range),
            faces: Box::new(point_all_faces(position, range)),
        },
        // Shape shadows are not in this slice (#161): the centre/range point
        // volume is the pre-#161 approximation, kept so the variant is
        // handled. `casts_shadow` reports area requests as unlit for now.
        LightDesc::Rectangle {
            position, range, ..
        }
        | LightDesc::Disk {
            position, range, ..
        } => LightShadowViews::Point {
            range: point_range(position, range),
            faces: Box::new(point_all_faces(position, range)),
        },
    }
}

/// Whether `light` casts shadows.
fn casts_shadow(light: &LightDesc) -> bool {
    match light {
        LightDesc::Directional { shadow, .. }
        | LightDesc::Spot { shadow, .. }
        | LightDesc::Point { shadow, .. } => shadow.is_enabled(),
        // No shape shadow path yet; the upload reports the request as
        // dropped instead of rendering a stale map.
        LightDesc::Rectangle { .. } | LightDesc::Disk { .. } => false,
    }
}

/// Shadow volumes for `light`, or `None` when it does not cast shadows.
///
/// A directional light gets cascades whenever `rig.csm` is set; the
/// renderer gives CSM only to the first shadowed directional light, so
/// pass `rig.csm` for that light only, or use [`for_lights`].
#[must_use]
pub fn for_light(light: &LightDesc, rig: &ShadowRig) -> Option<LightShadowViews> {
    casts_shadow(light).then(|| light_views(light, rig))
}

/// Shadow volumes for every light in upload order, with CSM applied to the
/// first shadowed directional light among the first `MAX_LIGHTS`, matching
/// the renderer's CSM owner selection.
#[must_use]
pub fn for_lights(lights: &[LightDesc], rig: &ShadowRig) -> Vec<Option<LightShadowViews>> {
    let owner = lights
        .iter()
        .take(crate::renderer::MAX_LIGHTS)
        .position(|light| matches!(light, LightDesc::Directional { .. }) && casts_shadow(light));
    let single_map = ShadowRig { csm: None, ..*rig };
    lights
        .iter()
        .enumerate()
        .map(|(idx, light)| for_light(light, if Some(idx) == owner { rig } else { &single_map }))
        .collect()
}
