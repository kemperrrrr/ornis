//! CPU side of the culling debug overlay (#241): the unit wire sphere, the
//! frustum edges, and the per-instance records the line shaders read.

use glam::{Mat4, Vec3, Vec4};

use super::super::frame_cull::Verdict;

/// Segments of one great circle.
const CIRCLE_SEGMENTS: usize = 32;
/// Great circles of the wire sphere (one per axis plane).
const CIRCLES: usize = 3;
/// Line-list vertices of the unit wire sphere.
pub(super) const SPHERE_VERTICES: u32 = (CIRCLES * CIRCLE_SEGMENTS * 2) as u32;
/// Line-list vertices of one frustum's twelve edges.
pub(super) const FRUSTUM_VERTICES: u32 = 24;
/// Corners of a frustum; corner `i` sets [`X_BIT`], [`Y_BIT`], [`Z_BIT`]
/// for its far side along each axis.
const CORNERS: usize = 8;
/// Corner bit of the `+x` side.
const X_BIT: usize = 1;
/// Corner bit of the `+y` side.
const Y_BIT: usize = 2;
/// Corner bit of the far plane.
const Z_BIT: usize = 4;

/// Colour of an instance in the camera list.
const VISIBLE: [f32; 4] = [0.1, 1.0, 0.2, 1.0];
/// Colour of an instance outside the camera frustum.
const FRUSTUM_CULLED: [f32; 4] = [1.0, 0.15, 0.1, 1.0];
/// Colour of an instance dropped by the distance or screen-size test.
const DETAIL_CULLED: [f32; 4] = [1.0, 0.85, 0.1, 1.0];
/// Colour of a shadow view's frustum.
pub(super) const SHADOW_FRUSTUM: [f32; 4] = [0.1, 0.8, 1.0, 1.0];

/// One overlay instance: a sphere scaling the unit shape and a colour
/// (vertex-buffer locations 1 and 2 of the `ornis-gpu-cull-debug` shaders).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct DebugInstance {
    /// `xyz` center, `w` radius.
    pub(super) sphere: [f32; 4],
    /// Linear RGBA.
    pub(super) color: [f32; 4],
}

impl DebugInstance {
    /// The overlay record of a culled sphere with its verdict's colour.
    pub(super) fn of((center, radius): (Vec3, f32), verdict: Verdict) -> Self {
        let color = match verdict {
            Verdict::Visible => VISIBLE,
            Verdict::Frustum => FRUSTUM_CULLED,
            Verdict::Detail => DETAIL_CULLED,
        };
        Self {
            sphere: [center.x, center.y, center.z, radius],
            color,
        }
    }

    /// The unit instance that leaves world-space frustum points in place.
    pub(super) fn unit(color: [f32; 4]) -> Self {
        Self {
            sphere: [0.0, 0.0, 0.0, 1.0],
            color,
        }
    }
}

/// Appends the line list of the unit wire sphere: one great circle in each
/// of the `xy`, `yz`, and `zx` planes.
pub(super) fn push_unit_sphere(points: &mut Vec<[f32; 3]>) {
    let point = |circle: usize, step: usize| {
        let angle = std::f32::consts::TAU * step as f32 / CIRCLE_SEGMENTS as f32;
        let (sin, cos) = angle.sin_cos();
        match circle {
            0 => [cos, sin, 0.0],
            1 => [0.0, cos, sin],
            _ => [sin, 0.0, cos],
        }
    };
    for circle in 0..CIRCLES {
        for step in 0..CIRCLE_SEGMENTS {
            points.push(point(circle, step));
            points.push(point(circle, step + 1));
        }
    }
}

/// Appends the twelve edges of the frustum of `view_proj` (NDC `x`, `y` in
/// `[-1, 1]`, depth in `[0, 1]`) as world-space line-list points; returns
/// `false` and appends nothing for a singular or non-finite matrix.
pub(super) fn push_frustum(points: &mut Vec<[f32; 3]>, view_proj: &Mat4) -> bool {
    let inverse = view_proj.inverse();
    let corner = |index: usize| {
        let x = if index & X_BIT == 0 { -1.0 } else { 1.0 };
        let y = if index & Y_BIT == 0 { -1.0 } else { 1.0 };
        let z = if index & Z_BIT == 0 { 0.0 } else { 1.0 };
        let world = inverse * Vec4::new(x, y, z, 1.0);
        world.truncate() / world.w
    };
    let corners: Vec<Vec3> = (0..CORNERS).map(corner).collect();
    if !corners.iter().all(|corner| corner.is_finite()) {
        return false;
    }
    for (from, to) in frustum_edges() {
        points.push(corners[from].to_array());
        points.push(corners[to].to_array());
    }
    true
}

/// The twelve edges of a box over [`CORNERS`]: every pair of corners
/// differing in one bit.
fn frustum_edges() -> impl Iterator<Item = (usize, usize)> {
    (0..CORNERS).flat_map(|from| {
        [X_BIT, Y_BIT, Z_BIT]
            .into_iter()
            .filter(move |bit| from & bit == 0)
            .map(move |bit| (from, from | bit))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unit_sphere_is_three_closed_unit_circles() {
        let mut points = Vec::new();
        push_unit_sphere(&mut points);
        assert_eq!(points.len(), SPHERE_VERTICES as usize);
        for point in &points {
            let length = Vec3::from_array(*point).length();
            assert!((length - 1.0).abs() < 1e-5, "{point:?} on the unit sphere");
        }
        let segments = points.chunks(2).collect::<Vec<_>>();
        let first = Vec3::from_array(segments[0][0]);
        let closing = Vec3::from_array(segments[CIRCLE_SEGMENTS - 1][1]);
        assert!(first.distance(closing) < 1e-5, "each circle closes");
    }

    #[test]
    fn a_frustum_has_twelve_edges_between_its_corners() {
        assert_eq!(frustum_edges().count() * 2, FRUSTUM_VERTICES as usize);
        let box_proj =
            glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.0, 2.0);
        let mut points = Vec::new();
        assert!(push_frustum(&mut points, &box_proj));
        assert_eq!(points.len(), FRUSTUM_VERTICES as usize);
        for point in &points {
            let [x, y, z] = *point;
            assert!((x.abs() - 1.0).abs() < 1e-5 && (y.abs() - 1.0).abs() < 1e-5);
            assert!(
                z.abs() < 1e-5 || (z + 2.0).abs() < 1e-5,
                "near 0, far -2: {z}"
            );
        }
        assert!(!push_frustum(&mut points, &Mat4::ZERO), "singular");
        assert_eq!(points.len(), FRUSTUM_VERTICES as usize, "nothing appended");
    }

    #[test]
    fn instances_take_their_verdict_colour() {
        let sphere = (Vec3::new(1.0, 2.0, 3.0), 0.5);
        let visible = DebugInstance::of(sphere, Verdict::Visible);
        assert_eq!(visible.sphere, [1.0, 2.0, 3.0, 0.5]);
        assert_eq!(visible.color, VISIBLE);
        assert_eq!(
            DebugInstance::of(sphere, Verdict::Frustum).color,
            FRUSTUM_CULLED
        );
        assert_eq!(
            DebugInstance::of(sphere, Verdict::Detail).color,
            DETAIL_CULLED
        );
        assert_eq!(
            DebugInstance::unit(SHADOW_FRUSTUM).sphere,
            [0.0, 0.0, 0.0, 1.0]
        );
    }
}
