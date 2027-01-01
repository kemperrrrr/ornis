//! The CPU side of the camera ray, the view depth and the unprojection.
//!
//! Mirrors the geometry in `ornis-gpu-froxel-grid::ray`: the froxel grid
//! lives in screen space, so both the injection and the CPU reference need
//! the world position behind a screen point. The camera block carries the
//! view-projection matrix and its inverse, and the view depth of a world
//! point is the distance along the camera's forward axis — the `w` row of
//! the view-projection matrix.

use glam::{Mat4, Vec3};

use ornis_render_core::CameraUniform;

use crate::frame_passes::FogSettings;

use super::grid::FROXEL_DEPTH_FAR;

/// Lane of `camera_pos.w` below this marks reverse-Z.
const REVERSE_Z_W: f32 = 0.5;

/// The reverse-Z background depth, replaced by a stand-in the unprojection
/// can divide by.
const REVERSE_Z_FAR_STANDIN: f32 = 1.0e-4;

/// The row of the view-projection matrix that carries the homogeneous
/// coordinate: the view depth of a world point is its dot product with it.
const W_ROW: usize = 3;

/// The geometry of one view ray: the eye, the point behind the pixel, the
/// view depth of that point and the distance to it.
pub(super) struct RaySetup {
    /// The world position of the camera.
    pub(super) eye: Vec3,
    /// The world position behind the pixel.
    pub(super) world: Vec3,
    /// The view depth of `world`.
    pub(super) scene_depth: f32,
    /// The distance from the eye to `world`.
    pub(super) dist: f32,
}

/// The optical depth of the analytic fog between the camera and a point.
pub(super) fn analytic_depth(settings: &FogSettings, cam_y: f32, world_y: f32, dist: f32) -> f32 {
    crate::fog::height_fog_optical_depth(
        crate::fog::HeightFogRay {
            camera_y: cam_y,
            world_y,
            distance: dist,
        },
        crate::fog::HeightFogProfile {
            density: settings.density,
            height_falloff: settings.height_falloff,
            base_height: settings.base_height,
        },
    )
}

/// The optical depth of the analytic fog past the far edge of the grid.
pub(super) fn analytic_beyond(ray: &RaySetup, settings: &FogSettings) -> f32 {
    if ray.scene_depth <= FROXEL_DEPTH_FAR {
        return 0.0;
    }
    let along = FROXEL_DEPTH_FAR / ray.scene_depth;
    let delta = ray.world - ray.eye;
    let total = analytic_depth(settings, ray.eye.y, ray.world.y, ray.dist);
    let inside = analytic_depth(
        settings,
        ray.eye.y,
        ray.eye.y + delta.y * along,
        ray.dist * along,
    );
    (total - inside).max(0.0)
}

/// The world position of the camera.
fn camera_position(camera: &CameraUniform) -> Vec3 {
    Vec3::new(
        camera.camera_pos[0],
        camera.camera_pos[1],
        camera.camera_pos[2],
    )
}

/// The view-projection matrix of the camera.
fn view_projection(camera: &CameraUniform) -> Mat4 {
    Mat4::from_cols_array_2d(&camera.view_proj)
}

/// The world direction of the ray through the NDC point `(x, y)`.
///
/// The ray lies in the plane `clip.x = ndc_x * clip.w` and in the plane
/// `clip.y = ndc_y * clip.w`; their normals cross into the ray direction.
fn ray_direction(camera: &CameraUniform, ndc_x: f32, ndc_y: f32) -> Vec3 {
    let m = view_projection(camera);
    let rx = m.row(0);
    let ry = m.row(1);
    let rw = m.row(W_ROW);
    let nx = Vec3::new(
        rx.x - ndc_x * rw.x,
        rx.y - ndc_x * rw.y,
        rx.z - ndc_x * rw.z,
    );
    let ny = Vec3::new(
        ry.x - ndc_y * rw.x,
        ry.y - ndc_y * rw.y,
        ry.z - ndc_y * rw.z,
    );
    let dir = nx.cross(ny).normalize();
    // The ray points away from the camera, so the view depth grows along it.
    if rw.truncate().dot(dir) < 0.0 {
        -dir
    } else {
        dir
    }
}

/// The world point at the given view depth on the ray through `(x, y)`.
pub(super) fn point_at_depth(camera: &CameraUniform, ndc_x: f32, ndc_y: f32, depth: f32) -> Vec3 {
    let dir = ray_direction(camera, ndc_x, ndc_y);
    let w = view_projection(camera).row(W_ROW);
    let eye = camera_position(camera);
    let rate = w.truncate().dot(dir);
    let at_eye = w.truncate().dot(eye) + w.w;
    let along = (depth - at_eye) / rate;
    eye + dir * along
}

/// The world point behind the NDC point `(x, y, z)`, and its view depth.
///
/// The perspective divide leaves the distance along the view axis: the `w` of
/// the unprojection is the reciprocal of the clip `w`, so the view depth is
/// the `w` row of the view-projection matrix applied to the world point.
fn unproject(camera: &CameraUniform, ndc_x: f32, ndc_y: f32, ndc_z: f32) -> (Vec3, f32) {
    let inv = Mat4::from_cols_array_2d(&camera.inv_view_proj);
    let clip = inv * glam::Vec4::new(ndc_x, ndc_y, ndc_z, 1.0);
    let world = clip.truncate() / clip.w;
    let row = view_projection(camera).row(W_ROW);
    let depth = row.truncate().dot(world) + row.w;
    (world, depth)
}

/// The geometry of the view ray through the pixel `(u, v)` at `depth`.
pub(super) fn ray_setup(camera: &CameraUniform, u: f32, v: f32, depth: f32) -> RaySetup {
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    // The reverse-Z background carries no depth; the shader stands a small
    // value in its place so the unprojection can divide by it.
    let reverse = camera.camera_pos[3] < REVERSE_Z_W;
    let sample_z = if reverse && depth <= 0.0 {
        REVERSE_Z_FAR_STANDIN
    } else {
        depth
    };
    let (world, scene_depth) = unproject(camera, ndc_x, ndc_y, sample_z);
    let eye = camera_position(camera);
    let dist = (world - eye).length();
    RaySetup {
        eye,
        world,
        scene_depth,
        dist,
    }
}
