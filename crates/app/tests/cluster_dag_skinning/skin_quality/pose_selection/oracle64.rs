//! Independent brute-force f64 sampled surface comparison.
//!
//! This is a numerical diagnostic, not a certified distance bound or an
//! exhaustive Hausdorff computation. No f32 BVH or point/triangle routine is
//! shared with the existing `surface` probe.
use super::Triangle;
use glam::DVec3;

fn segment_distance2(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let length2 = ab.length_squared();
    if length2 == 0.0 {
        return (p - a).length_squared();
    }
    let t = ((p - a).dot(ab) / length2).clamp(0.0, 1.0);
    (p - (a + t * ab)).length_squared()
}

fn triangle_distance2(p: DVec3, [a, b, c]: [DVec3; 3]) -> f64 {
    let normal = (b - a).cross(c - a);
    let n2 = normal.length_squared();
    if n2 > 0.0 && n2.is_finite() {
        let projected = p - normal * ((p - a).dot(normal) / n2);
        let inside = [(a, b), (b, c), (c, a)]
            .iter()
            .all(|&(x, y)| (y - x).cross(projected - x).dot(normal) >= 0.0);
        if inside {
            return (p - projected).length_squared();
        }
    }
    segment_distance2(p, a, b)
        .min(segment_distance2(p, b, c))
        .min(segment_distance2(p, c, a))
}

#[derive(Debug)]
pub(super) struct Samples {
    pub max: f64,
    pub count: usize,
}

/// Max over two samples of each of at most 128 source faces. Full target
/// scan avoids relying on the f32 nearest-triangle BVH. Even f64 arithmetic
/// has rounding and near-degenerate cases; these maxima are not certificates.
pub(super) fn measure(source: &[Triangle], target: &[Triangle]) -> Option<Samples> {
    if source.is_empty()
        || target.is_empty()
        || source
            .iter()
            .chain(target)
            .flatten()
            .any(|p| !p.is_finite())
    {
        return None;
    }
    let target: Vec<_> = target.iter().map(|t| t.map(|p| p.as_dvec3())).collect();
    let count = source.len().min(128);
    let mut max = 0.0_f64;
    for i in 0..count {
        let [a, b, c] = source[i * source.len() / count].map(|p| p.as_dvec3());
        for p in [(a + b + c) / 3.0, (a + b) * 0.5] {
            let nearest = target
                .iter()
                .map(|&t| triangle_distance2(p, t))
                .fold(f64::INFINITY, f64::min);
            if !nearest.is_finite() {
                return None;
            }
            max = max.max(nearest.sqrt());
        }
    }
    Some(Samples {
        max,
        count: count * 2,
    })
}

#[test]
fn stable_self_distance_across_scales_and_translations() {
    for (base, span) in [(0.0_f32, 1.0_f32), (1e8, 32.0), (1e-12, 1e-14)] {
        let a = glam::Vec3::new(base, base, base);
        let tri = [a, a + glam::Vec3::X * span, a + glam::Vec3::Y * span];
        let self_distance = measure(&[tri], &[tri]).unwrap();
        assert_eq!(self_distance.count, 2);
        assert!(
            self_distance.max <= f64::from(span.abs()) * 1e-8,
            "{self_distance:?}"
        );
    }
}

#[test]
fn analytic_distance_and_degenerate_triangles() {
    let a = DVec3::ZERO;
    let b = DVec3::X;
    let c = DVec3::Y;
    assert!((triangle_distance2(DVec3::new(0.25, 0.25, 2.0), [a, b, c]) - 4.0).abs() < 1e-12);
    assert!((triangle_distance2(DVec3::new(2.0, 0.0, 0.0), [a, b, c]) - 1.0).abs() < 1e-12);
    assert!((triangle_distance2(DVec3::Y, [a, a, a]) - 1.0).abs() < 1e-12);
    assert!((triangle_distance2(DVec3::new(0.5, 1.0, 0.0), [a, b, b]) - 1.0).abs() < 1e-12);
    assert!(measure(&[], &[[glam::Vec3::ZERO; 3]]).is_none());
}

#[test]
fn slender_triangle_is_not_collapsed_by_fixed_threshold() {
    let a = DVec3::ZERO;
    let b = DVec3::X;
    let c = DVec3::new(0.0, 1e-12, 0.0);
    let p = DVec3::new(0.25, 0.25e-12, 1e-6);
    assert!((triangle_distance2(p, [a, b, c]) - 1e-12).abs() < 1e-24);
}

#[test]
fn sampling_is_not_a_global_error_certificate() {
    let flat = [glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Y];
    let mut faces = vec![flat; 129];
    // The deterministic 128-face pattern omits the last face.
    faces[128] = flat.map(|p| p + 10.0 * glam::Vec3::Z);
    let result = measure(&faces, &[flat]).unwrap();
    assert!(result.max < 1e-12);
    assert!(triangle_distance2(faces[128][0].as_dvec3(), flat.map(|p| p.as_dvec3())) >= 100.0);
}
