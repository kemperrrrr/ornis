//! The camera ray, the view depth and the unprojection.
//!
//! The froxel grid lives in screen space, so both kernels need the world
//! position behind a screen point. The camera block carries the
//! view-projection matrix and its inverse, and the view depth of a world
//! point is the distance along the camera's forward axis — the `w` row of
//! the view-projection matrix.
//!
//! The ray through an NDC point is the intersection of two planes: the
//! vertical plane `clip.x = ndc_x * clip.w` and the horizontal one. Their
//! normals cross into the ray direction, and the sign is fixed by the view
//! depth growing along it.
//!
//! The camera block is read through its slot layout (`view_proj` in slots
//! 0..3, `inv_view_proj` in 4..7, `camera_pos` in slot 8), so the helpers
//! take any uniform block with that layout.

use ornis_gpu_shader::{GpuStruct, Uniform, Vec3, cross_lane, length3};

/// The camera block holds `view_proj` in slots 0..3, `inv_view_proj` in 4..7
/// and `camera_pos` in slot 8.
pub const CAMERA_POS: usize = 8;

/// The first slot of `inv_view_proj`.
const INV_VIEW_PROJ: usize = 4;

/// The slot of the last row of the view-projection matrix: the row that
/// carries the homogeneous coordinate of the point.
const LAST_ROW: usize = 3;

/// The slot of the last column of the inverse view-projection matrix.
const LAST_COLUMN: usize = 3;

/// Lane of the `x` component.
pub const X_LANE: usize = 0;
/// Lane of the `y` component.
pub const Y_LANE: usize = 1;
/// Lane of the `z` component.
pub const Z_LANE: usize = 2;
/// Lane of the `w` component.
pub const W_LANE: usize = 3;

/// One row of the view-projection matrix.
#[derive(Clone, Copy)]
struct Row {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

/// Row `LANE` of the view-projection matrix.
#[inline(always)]
fn row<const LANE: usize, T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
) -> Row {
    Row {
        x: camera.vec4_lane::<0, LANE>(),
        y: camera.vec4_lane::<1, LANE>(),
        z: camera.vec4_lane::<2, LANE>(),
        w: camera.vec4_lane::<LAST_ROW, LANE>(),
    }
}

/// Lane `LANE` of `inv_view_proj · (x, y, z, 1)`.
#[inline(always)]
fn inv_lane<const LANE: usize, T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
    x: f32,
    y: f32,
    z: f32,
) -> f32 {
    camera.vec4_lane::<INV_VIEW_PROJ, LANE>() * x
        + camera.vec4_lane::<{ INV_VIEW_PROJ + 1 }, LANE>() * y
        + camera.vec4_lane::<{ INV_VIEW_PROJ + 2 }, LANE>() * z
        + camera.vec4_lane::<{ INV_VIEW_PROJ + LAST_COLUMN }, LANE>()
}

/// The world position of the camera.
#[inline(always)]
pub fn camera_position<T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
) -> Vec3 {
    Vec3::new(
        camera.vec4_lane::<CAMERA_POS, X_LANE>(),
        camera.vec4_lane::<CAMERA_POS, Y_LANE>(),
        camera.vec4_lane::<CAMERA_POS, Z_LANE>(),
    )
}

/// The world direction of the ray through the NDC point `(x, y)`.
#[inline(always)]
pub fn ray_direction<T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
    ndc_x: f32,
    ndc_y: f32,
) -> Vec3 {
    let rx = row::<X_LANE, T, G, B>(camera);
    let ry = row::<Y_LANE, T, G, B>(camera);
    let rw = row::<W_LANE, T, G, B>(camera);
    // The ray lies in the plane `clip.x = ndc_x * clip.w` and in the plane
    // `clip.y = ndc_y * clip.w`; their normals cross into the ray direction.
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
    let cx = cross_lane::<0>(nx.x, nx.y, nx.z, ny.x, ny.y, ny.z);
    let cy = cross_lane::<1>(nx.x, nx.y, nx.z, ny.x, ny.y, ny.z);
    let cz = cross_lane::<2>(nx.x, nx.y, nx.z, ny.x, ny.y, ny.z);
    let length = length3(cx, cy, cz);
    let dir = Vec3::new(cx / length, cy / length, cz / length);
    // The ray points away from the camera, so the view depth grows along it.
    if rw.x * dir.x + rw.y * dir.y + rw.z * dir.z < 0.0 {
        Vec3::new(-dir.x, -dir.y, -dir.z)
    } else {
        dir
    }
}

/// The world point at the given view depth on the ray through `(x, y)`.
#[inline(always)]
pub fn point_at_depth<T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
    ndc_x: f32,
    ndc_y: f32,
    depth: f32,
) -> Vec3 {
    let dir = ray_direction(camera, ndc_x, ndc_y);
    let w = row::<W_LANE, T, G, B>(camera);
    let eye = camera_position(camera);
    // The view depth grows along the ray at this rate per metre.
    let rate = w.x * dir.x + w.y * dir.y + w.z * dir.z;
    let at_eye = w.x * eye.x + w.y * eye.y + w.z * eye.z + w.w;
    let along = (depth - at_eye) / rate;
    Vec3::new(
        eye.x + dir.x * along,
        eye.y + dir.y * along,
        eye.z + dir.z * along,
    )
}

/// The world point behind the NDC point `(x, y, z)`, and its view depth.
///
/// The perspective divide leaves the distance along the view axis: the
/// `w` of the unprojection is the *reciprocal* of the clip `w`, so the view
/// depth is the `w` row of the view-projection matrix applied to the world
/// point.
#[inline(always)]
pub fn unproject<T: GpuStruct, const G: u32, const B: u32>(
    camera: &Uniform<T, G, B>,
    ndc_x: f32,
    ndc_y: f32,
    ndc_z: f32,
) -> (Vec3, f32) {
    let w = inv_lane::<W_LANE, T, G, B>(camera, ndc_x, ndc_y, ndc_z);
    let world = Vec3::new(
        inv_lane::<X_LANE, T, G, B>(camera, ndc_x, ndc_y, ndc_z) / w,
        inv_lane::<Y_LANE, T, G, B>(camera, ndc_x, ndc_y, ndc_z) / w,
        inv_lane::<Z_LANE, T, G, B>(camera, ndc_x, ndc_y, ndc_z) / w,
    );
    let row = row::<W_LANE, T, G, B>(camera);
    let depth = row.x * world.x + row.y * world.y + row.z * world.z + row.w;
    (world, depth)
}
