//! Reverse-Z, infinite far planes, and camera-relative matrices for
//! kilometre-scale scenes (#156).
//!
//! The compatibility default keeps the historical DirectX `0..1` depth,
//! `Less` compares, clear-to-`1` and world-space `f32` matrices, so a
//! renderer that never enables [`crate::large_world::LargeWorldConfig`] stays bit-identical to
//! master. Enabling the config switches the scene camera to reverse-Z
//! (`Greater`, clear `0`), optionally drops the far plane, and rebuilds
//! model matrices relative to the eye in `f64` so a 1 mm camera step 20 km
//! from the origin does not jitter.
//!
//! Shadow maps stay on the standard forward-Z convention: they are fitted
//! tightly around casters, so reverse-Z buys little there, and every
//! comparison sampler already assumes `LessEqual` against a `1` clear.

use glam::{DMat4, DVec3, DVec4, Mat4, Vec3, Vec4};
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
    let (vp, eye) = camera_view_projection_ex_f64(
        view,
        view.eye.as_dvec3(),
        view.target.as_dvec3(),
        surface_size,
        config,
    );
    (vp, eye.as_vec3())
}

/// [`camera_view_projection_ex`] from an `f64` look-at.
///
/// Camera-relative builds the rotation around the origin in `f64` so a
/// 1 mm step 20 km from the world origin is not lost to `f32` eye
/// quantization (~1.95 mm per ULP). Compatibility still uses the
/// historical `f32` look-at.
pub fn camera_view_projection_ex_f64(
    view: &CameraView,
    eye: DVec3,
    target: DVec3,
    surface_size: (u32, u32),
    config: LargeWorldConfig,
) -> (Mat4, DVec3) {
    let (w, h) = (surface_size.0 as f64, surface_size.1 as f64);
    let aspect = if h > 0.0 { w as f32 / h as f32 } else { 1.0 };
    if config == LargeWorldConfig::COMPATIBILITY {
        let mut f32_view = *view;
        f32_view.eye = eye.as_vec3();
        f32_view.target = target.as_vec3();
        let view_matrix =
            glam::camera::rh::view::look_at_mat4(f32_view.eye, f32_view.target, f32_view.up);
        let projection = projection_matrix(&f32_view, aspect, config);
        return (projection * view_matrix, eye);
    }
    let view_matrix = look_at_view_f64(eye, target, view.up, config.origin);
    let projection = projection_matrix(view, aspect, config).as_dmat4();
    ((projection * view_matrix).as_mat4(), eye)
}

/// Look-at view, optionally with the translation removed.
pub fn look_at_view(view: &CameraView, origin: WorldOrigin) -> Mat4 {
    look_at_view_f64(view.eye.as_dvec3(), view.target.as_dvec3(), view.up, origin).as_mat4()
}

/// `f64` look-at. Camera-relative looks from the origin along
/// `target - eye`, so the uploaded view carries rotation only.
pub fn look_at_view_f64(eye: DVec3, target: DVec3, up: Vec3, origin: WorldOrigin) -> DMat4 {
    match origin {
        WorldOrigin::World => look_at_rh_f64(eye, target, up.as_dvec3()),
        WorldOrigin::CameraRelative => look_at_rh_f64(DVec3::ZERO, target - eye, up.as_dvec3()),
    }
}

/// Right-handed look-at in `f64` (same convention as glam's `look_at_mat4`).
fn look_at_rh_f64(eye: DVec3, target: DVec3, up: DVec3) -> DMat4 {
    let f = (target - eye).normalize();
    let s = f.cross(up).normalize();
    let u = s.cross(f);
    DMat4::from_cols(
        DVec4::new(s.x, u.x, -f.x, 0.0),
        DVec4::new(s.y, u.y, -f.y, 0.0),
        DVec4::new(s.z, u.z, -f.z, 0.0),
        DVec4::new(-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0),
    )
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

/// Model matrix whose translation is `world_translation - eye`.
///
/// The eye is `f64` so a 1 mm camera step 20 km from the origin is not
/// quantized to the `f32` ULP (~1.95 mm) before the subtract. The model
/// translation is promoted from the uploaded `f32` matrix.
pub fn camera_relative_model(model: Mat4, eye: DVec3) -> Mat4 {
    camera_relative_model_f64(model, eye)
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
/// `vp_world * T(eye)`, multiplied in `f64` before the `f32` download.
pub fn camera_relative_view_proj(view_proj: Mat4, eye: DVec3) -> Mat4 {
    (view_proj.as_dmat4() * DMat4::from_translation(eye)).as_mat4()
}

/// World point expressed relative to `eye`, in `f64` then `f32`.
pub fn camera_relative_point(point: Vec3, eye: DVec3) -> Vec3 {
    (point.as_dvec3() - eye).as_vec3()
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
    let view_f = look_at_view_f64(
        view.eye.as_dvec3(),
        view.target.as_dvec3(),
        view.up,
        config.origin,
    );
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
        let eye = DVec3::new(20_000.0, 3.0, -4_000.0);
        let model = Mat4::from_translation(Vec3::new(20_000.5, 3.25, -4_000.125));
        let got = camera_relative_model(model, eye);
        let reference = camera_relative_model_reference(model, eye);
        assert!(
            (got.w_axis - reference.w_axis).length() < 1e-6,
            "{:?} vs {:?}",
            got.w_axis,
            reference.w_axis
        );
        let naive = {
            let mut m = model;
            m.w_axis.x -= eye.x as f32;
            m.w_axis.y -= eye.y as f32;
            m.w_axis.z -= eye.z as f32;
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
        let rel_pt = camera_relative_point(world_pt, eye.as_dvec3());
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
        // A real 1 mm step is below the f32 ULP at 20 km (~1.95 mm). The
        // f64 eye keeps it; strafing eye and target together keeps the
        // look direction so the object is not re-centred.
        let eye = DVec3::new(20_000.0, 0.0, 0.0);
        let object = Vec3::new(20_000.0, 0.0, -5.0);
        let view = CameraView {
            eye: eye.as_vec3(),
            target: object,
            up: Vec3::Y,
            projection: CameraProjection::Perspective,
            fov: Degrees::new(60.0),
            near: Meters::new(0.1),
            far: Meters::new(100.0),
        };
        let step = DVec3::new(0.001, 0.0, 0.0);
        let cfg = LargeWorldConfig::LARGE_WORLD;
        let (vp_a, eye_a) =
            camera_view_projection_ex_f64(&view, eye, object.as_dvec3(), (128, 128), cfg);
        let (vp_b, eye_b) = camera_view_projection_ex_f64(
            &view,
            eye + step,
            object.as_dvec3() + step,
            (128, 128),
            cfg,
        );
        assert!(
            (eye_b.x - eye_a.x - 0.001).abs() < 1.0e-12,
            "the f64 eye must keep the 1 mm step, delta {}",
            eye_b.x - eye_a.x
        );
        let rel_a = camera_relative_point(object, eye_a);
        let rel_b = camera_relative_point(object, eye_b);
        assert!(
            (rel_b.x + 0.001).abs() < 1.0e-6,
            "camera-relative x must keep the 1 mm, got {}",
            rel_b.x
        );
        let ndc = |vp: Mat4, p: Vec3| {
            let c = vp * p.extend(1.0);
            (c / c.w).truncate()
        };
        let ndc_a = ndc(vp_a, rel_a);
        let ndc_b = ndc(vp_b, rel_b);
        let delta = (ndc_a - ndc_b).truncate().length();
        assert!(
            delta > 1.0e-4,
            "a 1 mm camera strafe must change the camera-relative NDC, delta {delta}"
        );
        assert!(
            delta < 0.01,
            "a 1 mm step must stay a sub-pixel shift, delta {delta}"
        );
        let ndc64 = |eye: DVec3, target: DVec3| {
            let vp = look_at_view_f64(eye, target, view.up, cfg.origin);
            let proj = projection_matrix(&view, 1.0, cfg).as_dmat4();
            let rel = object.as_dvec3() - eye;
            let clip = (proj * vp) * rel.extend(1.0);
            (clip / clip.w).truncate().as_vec3()
        };
        assert!(
            (ndc_a - ndc64(eye, object.as_dvec3())).length() < 1.0e-5,
            "{ndc_a:?} vs f64 {:?}",
            ndc64(eye, object.as_dvec3())
        );
        assert!(
            (ndc_b - ndc64(eye + step, object.as_dvec3() + step)).length() < 1.0e-5,
            "{ndc_b:?} vs f64 {:?}",
            ndc64(eye + step, object.as_dvec3() + step)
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
