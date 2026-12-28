//! Raycasts against axial primitives (capsule, cylinder, cone).

use glam::Vec3;

use crate::constants::{DEGENERATE_LEN2, NEAR_ZERO};

use super::{keep_closest_hit, ray_sphere_hit};

const DEGENERATE_EPS: f32 = DEGENERATE_LEN2;
const MIN_SEGMENT_LENGTH: f32 = NEAR_ZERO;

/// Exact intersection with the cylindrical side of a local Y-axis capsule.
fn ray_capsule_cylinder_hit(
    origin: Vec3,
    direction: Vec3,
    radius: f32,
    half_height: f32,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let a = direction.x * direction.x + direction.z * direction.z;
    if a <= DEGENERATE_EPS {
        return None;
    }
    let half_b = origin.x * direction.x + origin.z * direction.z;
    let c = origin.x * origin.x + origin.z * origin.z - radius * radius;
    let discriminant = half_b * half_b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    let denominator = a;
    let roots = [
        (-half_b - root) / denominator,
        (-half_b + root) / denominator,
    ];
    let mut best = None;
    for distance in roots {
        if distance < 0.0 || distance > max_dist {
            continue;
        }
        let point = origin + direction * distance;
        if point.y < -half_height || point.y > half_height {
            continue;
        }
        let normal = Vec3::new(point.x, 0.0, point.z).normalize_or(Vec3::X);
        best = keep_closest_hit(best, Some((distance, normal)));
    }
    best
}

/// Exact local-space ray/capsule intersection: finite cylinder side plus its
/// two spherical caps. The nearest valid feature is returned.
pub(super) fn ray_capsule_hit(
    origin: Vec3,
    direction: Vec3,
    radius: f32,
    half_height: f32,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let mut best = ray_capsule_cylinder_hit(origin, direction, radius, half_height, max_dist);
    for center in [
        Vec3::new(0.0, -half_height, 0.0),
        Vec3::new(0.0, half_height, 0.0),
    ] {
        best = keep_closest_hit(
            best,
            ray_sphere_hit(origin, direction, center, radius, max_dist),
        );
    }
    best
}

/// Ray vs a flat-capped cylinder along local +Y (local frame): curved wall
/// quadratic plus two cap disks. Returns distance and the local normal.
pub(super) fn ray_cylinder_hit(
    origin: Vec3,
    direction: Vec3,
    radius: f32,
    half_height: f32,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let mut best: Option<(f32, Vec3)> = None;
    // Curved wall: |o.xz + t*d.xz|^2 = r^2.
    let a = direction.x * direction.x + direction.z * direction.z;
    if a > DEGENERATE_EPS {
        let half_b = origin.x * direction.x + origin.z * direction.z;
        let c = origin.x * origin.x + origin.z * origin.z - radius * radius;
        let disc = half_b * half_b - a * c;
        if disc >= 0.0 {
            let root = disc.sqrt();
            for t in [(-half_b - root) / a, (-half_b + root) / a] {
                if t >= 0.0 && t <= max_dist {
                    let y = origin.y + direction.y * t;
                    if y.abs() <= half_height {
                        let n =
                            Vec3::new(origin.x + direction.x * t, 0.0, origin.z + direction.z * t)
                                .normalize_or(Vec3::X);
                        best = keep_closest_hit(best, Some((t, n)));
                        break; // Nearer root first.
                    }
                }
            }
        }
    }
    // Caps: planes y = ±half_height with a radial check.
    if direction.y.abs() > DEGENERATE_EPS {
        for (plane_y, n) in [(half_height, Vec3::Y), (-half_height, Vec3::NEG_Y)] {
            let t = (plane_y - origin.y) / direction.y;
            if t >= 0.0 && t <= max_dist {
                let px = origin.x + direction.x * t;
                let pz = origin.z + direction.z * t;
                if px * px + pz * pz <= radius * radius {
                    best = keep_closest_hit(best, Some((t, n)));
                }
            }
        }
    }
    best
}

/// Ray vs a solid cone (apex `+half_height`, base disk at `-half_height`,
/// local frame): cone-surface quadratic plus the base cap. The apex hit
/// reports +Y (the tip direction) — the tip normal is undefined.
pub(super) fn ray_cone_hit(
    origin: Vec3,
    direction: Vec3,
    radius: f32,
    half_height: f32,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    // Surface: x^2 + z^2 = k^2 * (h - y)^2, k = r / (2h).
    let k = if half_height > MIN_SEGMENT_LENGTH {
        radius / (2.0 * half_height)
    } else {
        return None;
    };
    let mut best: Option<(f32, Vec3)> = None;
    let a =
        direction.x * direction.x + direction.z * direction.z - k * k * direction.y * direction.y;
    let h = k * k * (half_height - origin.y) * direction.y
        + origin.x * direction.x
        + origin.z * direction.z;
    let c = origin.x * origin.x + origin.z * origin.z
        - k * k * (half_height - origin.y) * (half_height - origin.y);
    // Quadratic a*t^2 + 2*h*t + c = 0 (linear fallback when a ~ 0).
    let mut roots = [0.0f32; 2];
    let n_roots = if a.abs() > DEGENERATE_EPS {
        let disc = h * h - a * c;
        if disc < 0.0 {
            0
        } else {
            let root = disc.sqrt();
            roots = [(-h - root) / a, (-h + root) / a];
            2
        }
    } else if h.abs() > DEGENERATE_EPS {
        roots = [-c / (2.0 * h), f32::INFINITY];
        1
    } else {
        0
    };
    for t in roots.into_iter().take(n_roots) {
        if t >= 0.0 && t <= max_dist {
            let y = origin.y + direction.y * t;
            if y >= -half_height && y <= half_height {
                let px = origin.x + direction.x * t;
                let pz = origin.z + direction.z * t;
                // Gradient of x^2+z^2-k^2*(h-y)^2, outward.
                let n = Vec3::new(px, k * k * (half_height - y), pz).normalize_or(Vec3::Y);
                best = keep_closest_hit(best, Some((t, n)));
            }
        }
    }
    // Base cap disk at y = -half_height.
    if direction.y.abs() > DEGENERATE_EPS {
        let t = (-half_height - origin.y) / direction.y;
        if t >= 0.0 && t <= max_dist {
            let px = origin.x + direction.x * t;
            let pz = origin.z + direction.z * t;
            if px * px + pz * pz <= radius * radius {
                best = keep_closest_hit(best, Some((t, Vec3::NEG_Y)));
            }
        }
    }
    best
}
