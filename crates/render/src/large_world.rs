//! Reverse-Z, infinite far planes, and camera-relative matrices for
//! kilometre-scale scenes (#156).
//!
//! The compatibility default keeps the historical DirectX `0..1` depth,
//! `Less` compares, clear-to-`1` and world-space `f32` matrices, so a
//! renderer that never enables [`LargeWorldConfig`] stays bit-identical to
//! master. Enabling the config switches the scene camera to reverse-Z
//! (`Greater`, clear `0`), optionally drops the far plane, and rebuilds
//! model matrices relative to the eye in `f64` so a 1 mm camera step 20 km
//! from the origin does not jitter.
//!
//! Shadow maps stay on the standard forward-Z convention: they are fitted
//! tightly around casters, so reverse-Z buys little there, and every
//! comparison sampler already assumes `LessEqual` against a `1` clear.

use glam::{DVec3, Mat4, Vec3, Vec4};
use ornis_assets::scene::CameraProjection;

use crate::camera::CameraView;

/// Half of a full field of view, for the infinite-far perspective scale.
const HALF_FOV: f32 = 0.5;

/// Hardware depth convention of the scene camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DepthConvention {
    /// DirectX `0..1`: near `0`, far `1`, clear `1`, `Less` / `LessEqual`.
    #[default]
    Standard,
    /// Reverse-Z: near `1`, far `0`, clear `0`, `Greater` / `GreaterEqual`.
    ReverseZ,
}

impl DepthConvention {
    /// Depth value the scene pass clears to (the far plane).
    pub const fn clear_depth(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::ReverseZ => 0.0,
        }
    }

    /// Rasterizer compare for a depth-writing scene pass.
    pub const fn depth_compare(self) -> wgpu::CompareFunction {
        match self {
            Self::Standard => wgpu::CompareFunction::Less,
            Self::ReverseZ => wgpu::CompareFunction::Greater,
        }
    }

    /// Rasterizer compare that also accepts equal depth (outlines, debug).
    pub const fn depth_compare_equal(self) -> wgpu::CompareFunction {
        match self {
            Self::Standard => wgpu::CompareFunction::LessEqual,
            Self::ReverseZ => wgpu::CompareFunction::GreaterEqual,
        }
    }

    /// `camera_pos.w` uploaded with the frame camera: `1` standard, `0`
    /// reverse-Z. Shaders that only read `xyz` are unaffected.
    pub const fn camera_pos_w(self) -> f32 {
        match self {
            Self::Standard => 1.0,
            Self::ReverseZ => 0.0,
        }
    }

    /// `true` when this is [`Self::ReverseZ`].
    pub const fn is_reverse(self) -> bool {
        matches!(self, Self::ReverseZ)
    }

    /// Whether `depth` is the cleared far plane (no surface).
    pub fn is_background(self, depth: f32) -> bool {
        match self {
            Self::Standard => depth >= self.clear_depth(),
            Self::ReverseZ => depth <= self.clear_depth(),
        }
    }
}

/// Far clip of the scene projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FarPlane {
    /// Use [`CameraView::far`].
    #[default]
    Finite,
    /// Perspective reverse-Z with the far plane at infinity. Orthographic
    /// cameras keep the finite far plane: an infinite ortho box is undefined.
    Infinite,
}

/// Origin of the matrices uploaded to the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WorldOrigin {
    /// World-space models and a full look-at view (historical path).
    #[default]
    World,
    /// Models relative to the eye; the view matrix carries rotation only.
    CameraRelative,
}

/// Opt-in large-world rendering. [`Self::COMPATIBILITY`] is the master path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LargeWorldConfig {
    /// Scene depth convention.
    pub depth: DepthConvention,
    /// Finite or infinite far plane.
    pub far: FarPlane,
    /// World or camera-relative uploads.
    pub origin: WorldOrigin,
}

impl Default for LargeWorldConfig {
    fn default() -> Self {
        Self::COMPATIBILITY
    }
}

impl LargeWorldConfig {
    /// Historical master path: standard-Z, finite far, world origin.
    pub const COMPATIBILITY: Self = Self {
        depth: DepthConvention::Standard,
        far: FarPlane::Finite,
        origin: WorldOrigin::World,
    };

    /// Reverse-Z, infinite perspective far, camera-relative uploads.
    pub const LARGE_WORLD: Self = Self {
        depth: DepthConvention::ReverseZ,
        far: FarPlane::Infinite,
        origin: WorldOrigin::CameraRelative,
    };

    /// Reverse-Z with a finite far plane and world-space matrices.
    pub const REVERSE_Z: Self = Self {
        depth: DepthConvention::ReverseZ,
        far: FarPlane::Finite,
        origin: WorldOrigin::World,
    };
}

/// View-projection of `view` under `config`.
///
/// Compatibility returns the same matrices as
/// [`crate::camera::camera_view_projection`]. Reverse-Z remaps the
/// projection so the near plane is depth `1`. Camera-relative drops the
/// view translation; the returned eye stays the world-space eye so CPU
/// systems (CSM, picking) keep a world position.
pub fn camera_view_projection_ex(
    view: &CameraView,
    surface_size: (u32, u32),
    config: LargeWorldConfig,
) -> (Mat4, Vec3) {
    let (w, h) = (surface_size.0 as f64, surface_size.1 as f64);
    let aspect = if h > 0.0 { w as f32 / h as f32 } else { 1.0 };
    let view_matrix = look_at_view(view, config.origin);
    let projection = projection_matrix(view, aspect, config);
    (projection * view_matrix, view.eye)
}

/// Look-at view, optionally with the translation removed.
pub fn look_at_view(view: &CameraView, origin: WorldOrigin) -> Mat4 {
    let view_matrix = glam::camera::rh::view::look_at_mat4(view.eye, view.target, view.up);
    match origin {
        WorldOrigin::World => view_matrix,
        WorldOrigin::CameraRelative => translation_free_view(view_matrix),
    }
}

/// Rotation-only view: the look-at translation lives in the fourth column.
pub fn translation_free_view(view: Mat4) -> Mat4 {
    let mut cols = view.to_cols_array_2d();
    cols[3][0] = 0.0;
    cols[3][1] = 0.0;
    cols[3][2] = 0.0;
    Mat4::from_cols_array_2d(&cols)
}

/// Projection of `view` for `aspect` under `config`.
pub fn projection_matrix(view: &CameraView, aspect: f32, config: LargeWorldConfig) -> Mat4 {
    let near = view.near.get();
    let far = view.far.get();
    match (view.projection, config.depth, config.far) {
        (CameraProjection::Perspective, DepthConvention::Standard, _) => {
            glam::camera::rh::proj::directx::perspective(
                view.fov.get().to_radians(),
                aspect,
                near,
                far,
            )
        }
        (CameraProjection::Perspective, DepthConvention::ReverseZ, FarPlane::Finite) => {
            reverse_z_projection(glam::camera::rh::proj::directx::perspective(
                view.fov.get().to_radians(),
                aspect,
                near,
                far,
            ))
        }
        (CameraProjection::Perspective, DepthConvention::ReverseZ, FarPlane::Infinite) => {
            perspective_infinite_reverse_z(view.fov.get().to_radians(), aspect, near)
        }
        (CameraProjection::Orthographic { half_height }, DepthConvention::Standard, _) => {
            let half = half_height.get();
            glam::camera::rh::proj::directx::orthographic(
                -half * aspect,
                half * aspect,
                -half,
                half,
                near,
                far,
            )
        }
        (CameraProjection::Orthographic { half_height }, DepthConvention::ReverseZ, _) => {
            let half = half_height.get();
            reverse_z_projection(glam::camera::rh::proj::directx::orthographic(
                -half * aspect,
                half * aspect,
                -half,
                half,
                near,
                far,
            ))
        }
    }
}

/// Hi-Z level-count flag: the high bit marks a reverse-Z pyramid.
pub const REVERSE_Z_LEVEL_FLAG: u32 = 1 << 16;

/// Packs a Hi-Z level count with the reverse-Z flag when `reverse`.
///
/// A zero count stays zero so a missing pyramid still keeps every candidate.
pub fn pack_hiz_levels(levels: u32, reverse: bool) -> u32 {
    if reverse && levels > 0 {
        levels | REVERSE_Z_LEVEL_FLAG
    } else {
        levels
    }
}

/// Reverse-Z remap of a DirectX `0..1` projection: `clip.z' = clip.w - clip.z`.
///
/// After the perspective divide this is `ndc.z' = 1 - ndc.z`, so near maps
/// to `1` and far to `0`. Works for perspective and orthographic matrices.
pub fn reverse_z_projection(projection: Mat4) -> Mat4 {
    let mut cols = projection.to_cols_array_2d();
    for col in &mut cols {
        col[2] = col[3] - col[2];
    }
    Mat4::from_cols_array_2d(&cols)
}

/// Infinite-far reverse-Z perspective (RH, DirectX clip, near maps to `1`).
///
/// `clip.z = near`, `clip.w = -z_view`, so `ndc.z = near / distance`.
pub fn perspective_infinite_reverse_z(fov_y_rad: f32, aspect: f32, near: f32) -> Mat4 {
    let f = 1.0 / (fov_y_rad * HALF_FOV).tan();
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, -1.0),
        Vec4::new(0.0, 0.0, near, 0.0),
    )
}

/// Model matrix whose translation is `world_translation - eye`, computed in
/// `f64` so kilometre-scale worlds keep millimetre precision.
pub fn camera_relative_model(model: Mat4, eye: Vec3) -> Mat4 {
    camera_relative_model_f64(model, eye.as_dvec3())
}

/// [`camera_relative_model`] with an `f64` eye (the reference path).
pub fn camera_relative_model_f64(model: Mat4, eye: DVec3) -> Mat4 {
    let translation = DVec3::new(
        f64::from(model.w_axis.x),
        f64::from(model.w_axis.y),
        f64::from(model.w_axis.z),
    ) - eye;
    let mut relative = model;
    relative.w_axis.x = translation.x as f32;
    relative.w_axis.y = translation.y as f32;
    relative.w_axis.z = translation.z as f32;
    relative
}

/// `f64` reference: `(model_f64 translation) - eye`, then downcast.
#[cfg(test)]
pub fn camera_relative_model_reference(model: Mat4, eye: DVec3) -> Mat4 {
    let model64 = model.as_dmat4();
    let mut relative = model64;
    relative.w_axis.x = model64.w_axis.x - eye.x;
    relative.w_axis.y = model64.w_axis.y - eye.y;
    relative.w_axis.z = model64.w_axis.z - eye.z;
    relative.as_mat4()
}

/// Light or shadow view-projection that expects camera-relative positions:
/// `vp_world * T(eye)`.
pub fn camera_relative_view_proj(view_proj: Mat4, eye: Vec3) -> Mat4 {
    view_proj * Mat4::from_translation(eye)
}

/// World point expressed relative to `eye`, in `f64` then `f32`.
pub fn camera_relative_point(point: Vec3, eye: Vec3) -> Vec3 {
    let relative = point.as_dvec3() - eye.as_dvec3();
    relative.as_vec3()
}

/// Positive view-space depth in meters from a reverse-Z NDC depth.
///
/// Finite reverse-Z: `ndc` is `1` at near and `0` at far. Infinite reverse-Z
/// (`far` infinite or non-finite) uses `near / ndc`.
pub fn linear_view_depth_reverse_z(ndc: f32, near: f32, far: f32) -> f32 {
    if !(ndc.is_finite() && near.is_finite()) || near <= 0.0 || ndc <= 0.0 {
        return 0.0;
    }
    if !far.is_finite() || far <= near {
        return near / ndc;
    }
    let denom = near + ndc * (far - near);
    if !denom.is_finite() || denom.abs() <= f32::EPSILON {
        return far;
    }
    (near * far / denom).max(0.0)
}

/// Clip-space depth of a view-space point (`z_view` negative in front).
#[cfg(test)]
pub fn projected_depth(projection: Mat4, z_view: f32) -> f32 {
    let clip = projection * Vec4::new(0.0, 0.0, z_view, 1.0);
    clip.z / clip.w
}

/// `f64` look-at times projection, for camera-relative matrix tests.
#[cfg(test)]
pub fn camera_relative_view_proj_f64(
    view: &CameraView,
    aspect: f32,
    config: LargeWorldConfig,
) -> glam::DMat4 {
    let view_f = look_at_view(view, config.origin).as_dmat4();
    let proj = projection_matrix(view, aspect, config).as_dmat4();
    proj * view_f
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::{CameraView, camera_view_projection};
    use ornis_core::{Degrees, Meters};

    fn persp_view() -> CameraView {
        CameraView {
            eye: Vec3::new(0.0, 0.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            projection: CameraProjection::Perspective,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
        }
    }

    fn ndc_z(view_proj: Mat4, point: Vec3) -> f32 {
        let clip = view_proj * point.extend(1.0);
        clip.z / clip.w
    }

    #[test]
    fn compatibility_matches_historical_view_projection() {
        let view = persp_view();
        let (historical, eye) = camera_view_projection(&view, (320, 180));
        let (compat, eye2) =
            camera_view_projection_ex(&view, (320, 180), LargeWorldConfig::COMPATIBILITY);
        assert_eq!(historical, compat);
        assert_eq!(eye, eye2);
    }

    #[test]
    fn reverse_z_finite_maps_near_to_one_and_far_to_zero() {
        let view = persp_view();
        let (vp, _) = camera_view_projection_ex(&view, (1, 1), LargeWorldConfig::REVERSE_Z);
        let near_pt = view.eye + (view.target - view.eye).normalize() * view.near.get();
        let far_pt = view.eye + (view.target - view.eye).normalize() * view.far.get();
        let near_z = ndc_z(vp, near_pt);
        let far_z = ndc_z(vp, far_pt);
        assert!(
            (near_z - 1.0).abs() < 1e-5,
            "near reverse-Z depth {near_z}, expected 1"
        );
        assert!(
            far_z.abs() < 1e-5,
            "far reverse-Z depth {far_z}, expected 0"
        );
        assert!(near_z > far_z);
    }

    #[test]
    fn infinite_reverse_z_maps_near_to_one_and_falls_with_distance() {
        let mut view = persp_view();
        view.far = Meters::new(1.0e9);
        let config = LargeWorldConfig {
            depth: DepthConvention::ReverseZ,
            far: FarPlane::Infinite,
            origin: WorldOrigin::World,
        };
        let (vp, _) = camera_view_projection_ex(&view, (1, 1), config);
        let dir = (view.target - view.eye).normalize();
        let near_z = ndc_z(vp, view.eye + dir * view.near.get());
        let mid_z = ndc_z(vp, view.eye + dir * 10.0);
        let far_z = ndc_z(vp, view.eye + dir * 10_000.0);
        assert!((near_z - 1.0).abs() < 1e-5, "near {near_z}");
        assert!(mid_z < near_z && far_z < mid_z && far_z > 0.0);
        let expected_mid = view.near.get() / 10.0;
        assert!(
            (mid_z - expected_mid).abs() < 1e-5,
            "infinite reverse-Z at 10 m: {mid_z} vs {expected_mid}"
        );
    }

    #[test]
    fn reverse_z_separates_half_metre_at_five_kilometres() {
        let eye = Vec3::new(0.0, 0.0, 0.0);
        let view = CameraView {
            eye,
            target: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::Y,
            projection: CameraProjection::Perspective,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(20_000.0),
        };
        let config = LargeWorldConfig {
            depth: DepthConvention::ReverseZ,
            far: FarPlane::Infinite,
            origin: WorldOrigin::World,
        };
        let (vp, _) = camera_view_projection_ex(&view, (1, 1), config);
        let near_plane = ndc_z(vp, Vec3::new(0.0, 0.0, -5_000.0));
        let far_plane = ndc_z(vp, Vec3::new(0.0, 0.0, -5_000.5));
        assert!(
            near_plane > far_plane,
            "0.5 m gap at 5 km must remain ordered: {near_plane} vs {far_plane}"
        );
        assert!(
            (near_plane - far_plane) > 1.0e-9,
            "gap {near_plane} vs {far_plane} collapsed in f32"
        );
    }

    #[test]
    fn standard_z_half_metre_at_five_kilometres_with_far_100_is_clipped() {
        let view = CameraView {
            eye: Vec3::ZERO,
            target: Vec3::new(0.0, 0.0, -1.0),
            up: Vec3::Y,
            projection: CameraProjection::Perspective,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
        };
        let (vp, _) = camera_view_projection(&view, (1, 1));
        let z = ndc_z(vp, Vec3::new(0.0, 0.0, -5_000.0));
        assert!(z > 1.0, "5 km is past the default 100 m far plane, ndc {z}");
    }

    #[test]
    fn orthographic_reverse_z_maps_near_to_one() {
        let view = CameraView {
            eye: Vec3::new(0.0, 0.0, 9.0),
            target: Vec3::ZERO,
            up: Vec3::Y,
            projection: CameraProjection::Orthographic {
                half_height: Meters::new(2.0),
            },
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
        };
        let (vp, _) = camera_view_projection_ex(&view, (320, 180), LargeWorldConfig::REVERSE_Z);
        let near_pt = Vec3::new(0.0, 0.0, 9.0 - 0.1);
        let far_pt = Vec3::new(0.0, 0.0, 9.0 - 100.0);
        let near_z = ndc_z(vp, near_pt);
        let far_z = ndc_z(vp, far_pt);
        assert!((near_z - 1.0).abs() < 1e-4, "ortho near {near_z}");
        assert!(far_z.abs() < 1e-4, "ortho far {far_z}");
    }

    #[test]
    fn camera_relative_model_matches_f64_reference() {
        let eye = Vec3::new(20_000.0, 3.0, -4_000.0);
        let model = Mat4::from_translation(Vec3::new(20_000.5, 3.25, -4_000.125));
        let got = camera_relative_model(model, eye);
        let reference = camera_relative_model_reference(model, eye.as_dvec3());
        assert!(
            (got.w_axis - reference.w_axis).length() < 1e-6,
            "{:?} vs {:?}",
            got.w_axis,
            reference.w_axis
        );
        let naive = {
            let mut m = model;
            m.w_axis.x -= eye.x;
            m.w_axis.y -= eye.y;
            m.w_axis.z -= eye.z;
            m
        };
        // The f64 path is the one we ship; it must agree with the reference
        // even when a pure f32 subtract would already be acceptable here.
        assert!((got.w_axis.truncate() - naive.w_axis.truncate()).length() < 1e-3);
    }

    #[test]
    fn camera_relative_view_proj_matches_world_on_a_near_origin_point() {
        let view = persp_view();
        let (world_vp, eye) =
            camera_view_projection_ex(&view, (1, 1), LargeWorldConfig::COMPATIBILITY);
        let relative_cfg = LargeWorldConfig {
            origin: WorldOrigin::CameraRelative,
            ..LargeWorldConfig::COMPATIBILITY
        };
        let (rel_vp, _) = camera_view_projection_ex(&view, (1, 1), relative_cfg);
        let world_pt = Vec3::new(0.2, -0.1, 0.0);
        let rel_pt = camera_relative_point(world_pt, eye);
        let world_clip = world_vp * world_pt.extend(1.0);
        let rel_clip = rel_vp * rel_pt.extend(1.0);
        let world_ndc = world_clip.truncate() / world_clip.w;
        let rel_ndc = rel_clip.truncate() / rel_clip.w;
        assert!(
            (world_ndc - rel_ndc).length() < 1e-5,
            "{world_ndc:?} vs {rel_ndc:?}"
        );
    }

    #[test]
    fn millimetre_step_20km_from_origin_moves_camera_relative_ndc() {
        let eye = Vec3::new(20_000.0, 0.0, 0.0);
        let object = Vec3::new(20_000.0, 0.0, -5.0);
        let view_a = CameraView {
            eye,
            target: object,
            up: Vec3::Y,
            projection: CameraProjection::Perspective,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
        };
        let mut view_b = view_a;
        view_b.eye.x += 0.001;
        let cfg = LargeWorldConfig::LARGE_WORLD;
        let (vp_a, _) = camera_view_projection_ex(&view_a, (128, 128), cfg);
        let (vp_b, _) = camera_view_projection_ex(&view_b, (128, 128), cfg);
        let rel_a = camera_relative_point(object, view_a.eye);
        let rel_b = camera_relative_point(object, view_b.eye);
        let ndc = |vp: Mat4, p: Vec3| {
            let c = vp * p.extend(1.0);
            (c / c.w).truncate()
        };
        let delta = (ndc(vp_a, rel_a) - ndc(vp_b, rel_b)).truncate().length();
        assert!(
            delta > 0.0,
            "a 1 mm camera step must change the camera-relative NDC, delta {delta}"
        );
        assert!(
            delta < 0.01,
            "a 1 mm step must stay a sub-pixel shift, delta {delta}"
        );
    }

    #[test]
    fn linear_view_depth_reverse_z_inverts_standard_samples() {
        let near = 0.1;
        let far = 100.0;
        let at_near = linear_view_depth_reverse_z(1.0, near, far);
        let at_far = linear_view_depth_reverse_z(0.0, near, far);
        assert!((at_near - near).abs() < 1e-5, "{at_near}");
        assert_eq!(at_far, 0.0);
        let infinite = linear_view_depth_reverse_z(0.5, near, f32::INFINITY);
        assert!((infinite - near / 0.5).abs() < 1e-5, "{infinite}");
    }

    #[test]
    fn depth_convention_clear_and_compare() {
        assert_eq!(DepthConvention::Standard.clear_depth(), 1.0);
        assert_eq!(DepthConvention::ReverseZ.clear_depth(), 0.0);
        assert_eq!(
            DepthConvention::Standard.depth_compare(),
            wgpu::CompareFunction::Less
        );
        assert_eq!(
            DepthConvention::ReverseZ.depth_compare(),
            wgpu::CompareFunction::Greater
        );
        assert!(DepthConvention::Standard.is_background(1.0));
        assert!(!DepthConvention::Standard.is_background(0.5));
        assert!(DepthConvention::ReverseZ.is_background(0.0));
        assert!(!DepthConvention::ReverseZ.is_background(0.5));
    }
}
