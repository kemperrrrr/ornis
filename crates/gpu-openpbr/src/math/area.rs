//! Area-emitter geometry: the closest point on a rectangle or disk and the
//! radius of the sphere that encloses the emitter.
//!
//! The light walk uses the closest point as the representative direction of
//! an area light (a zero-size emitter returns the centre, so it shades
//! exactly like a point light) and the described radius to widen the
//! specular lobe by the emitter's angular size. The cluster bound uses the
//! same described radius. Everything is lane-explicit scalar math, the shape
//! the translator accepts.

use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sqrt;

use crate::math::EPS;
use crate::math::add3;
use crate::math::scale3;
use crate::math::sub3;

/// Radius of the sphere enclosing a rectangle with half extents `hx`, `hy`.
#[inline(always)]
#[must_use]
pub fn rectangle_radius(hx: f32, hy: f32) -> f32 {
    sqrt(hx * hx + hy * hy)
}

/// Closest point on the rectangle `± hx·u ± hy·v` to `p`, as an offset from
/// the rectangle centre.
///
/// `u` and `v` are orthonormal. A zero extent clamps that axis to zero, so
/// both extents zero return the zero vector exactly.
#[inline(always)]
#[must_use]
pub fn rectangle_closest_offset(p: Vec3, u: Vec3, v: Vec3, hx: f32, hy: f32) -> Vec3 {
    let du = clamp(dot3(p.x, p.y, p.z, u.x, u.y, u.z), -hx, hx);
    let dv = clamp(dot3(p.x, p.y, p.z, v.x, v.y, v.z), -hy, hy);
    add3(scale3(u, du), scale3(v, dv))
}

/// Closest point on the disk `(center, normal, radius)` to `p`.
///
/// The point is projected onto the disk plane and pulled back to the rim when
/// it lies outside. Radius zero returns `center` exactly.
#[inline(always)]
#[must_use]
pub fn disk_closest(center: Vec3, normal: Vec3, radius: f32, p: Vec3) -> Vec3 {
    let d = sub3(p, center);
    let along = dot3(d.x, d.y, d.z, normal.x, normal.y, normal.z);
    let radial = sub3(d, scale3(normal, along));
    let len = length3(radial.x, radial.y, radial.z);
    let pull = if len > EPS {
        (radius / len).min(1.0)
    } else {
        0.0
    };
    add3(center, scale3(radial, pull))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::sub3;
    use crate::math::v3;
    use ornis_gpu_shader::length3;

    /// Distance between two lanes.
    fn dist(a: Vec3, b: Vec3) -> f32 {
        let d = sub3(a, b);
        length3(d.x, d.y, d.z)
    }

    /// Zero extents collapse the emitter onto its centre: the representative
    /// point is bit-exactly the point-light position.
    #[test]
    fn zero_size_emitters_return_the_centre() {
        let center = v3(0.25, -1.0, 2.5);
        let p = v3(3.0, 4.0, -5.0);
        let u = v3(1.0, 0.0, 0.0);
        let v = v3(0.0, 0.0, 1.0);
        assert_eq!(
            rectangle_closest_offset(p, u, v, 0.0, 0.0),
            v3(0.0, 0.0, 0.0)
        );
        assert_eq!(disk_closest(center, v, 0.0, p), center);
        assert_eq!(rectangle_radius(0.0, 0.0), 0.0);
    }

    /// A point off the panel projects onto the clamped rectangle, never
    /// outside its extents.
    #[test]
    fn rectangle_clamps_to_its_extents() {
        let u = v3(1.0, 0.0, 0.0);
        let v = v3(0.0, 1.0, 0.0);
        let inside = rectangle_closest_offset(v3(1.0, 0.5, 4.0), u, v, 2.0, 1.0);
        assert!(dist(inside, v3(1.0, 0.5, 0.0)) < 1e-6);
        let outside = rectangle_closest_offset(v3(-9.0, 9.0, 4.0), u, v, 2.0, 1.0);
        assert!(dist(outside, v3(-2.0, 1.0, 0.0)) < 1e-6);
    }

    /// Inside the disk the projection is kept; outside it lands on the rim.
    #[test]
    fn disk_projects_then_clamps_to_the_rim() {
        let center = v3(0.0, 0.0, 0.0);
        let normal = v3(0.0, 1.0, 0.0);
        let inside = disk_closest(center, normal, 2.0, v3(1.0, 5.0, 0.0));
        assert!(dist(inside, v3(1.0, 0.0, 0.0)) < 1e-6);
        let rim = disk_closest(center, normal, 2.0, v3(0.0, 5.0, 9.0));
        assert!((rim.length() - 2.0).abs() < 1e-6);
        assert!(rim.y.abs() < 1e-6);
    }

    /// The described radius is the half-diagonal of the rectangle and the
    /// radius of the disk.
    #[test]
    fn described_radius_covers_the_emitter() {
        assert!((rectangle_radius(3.0, 4.0) - 5.0).abs() < 1e-6);
        let corner = v3(3.0, 0.0, 4.0);
        assert!(corner.length() <= rectangle_radius(3.0, 4.0) + 1e-6);
    }
}
