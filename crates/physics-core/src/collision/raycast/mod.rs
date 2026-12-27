//! Analytic raycasts against shapes and rigid bodies.

use glam::{Quat, Vec3};

use crate::body::RigidBody;
use crate::collision::shape::{Pose, Shape};
use crate::constants::DEGENERATE_LEN2;
use crate::math::{Ray, RaycastHit};

const DEGENERATE_EPS: f32 = DEGENERATE_LEN2;
mod axial;
mod mesh;
use axial::{ray_capsule_hit, ray_cone_hit, ray_cylinder_hit};
use mesh::{ray_heightfield_hit, ray_hull_hit, ray_trimesh_hit};

fn vec3_finite(v: Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

/// its own local frame (deterministic child order; ties keep the first
/// child via [`keep_closest_hit`]).
fn ray_compound_hit(
    children: &[(Shape, Pose)],
    origin: Vec3,
    direction: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let mut best = None;
    for (child, pose) in children {
        let inv = pose.world_rot(Quat::IDENTITY).inverse();
        let hit = raycast_shape_hit(
            child,
            inv * (origin - pose.position),
            inv * direction,
            max_dist,
        );
        best = keep_closest_hit(best, hit);
    }
    best
}

/// P5 compat: rounded raycast — the inner hit pulled back to the offset
/// surface along the ray. Exact on planar faces, first-order on curved
/// ones; grazing shell-only misses (the ray clips the skin but misses the
/// inner) report no hit. The discrete narrow phase still collides there —
/// queries are read-only hints, never the solver.
fn ray_round_hit(
    inner: &Shape,
    radius: f32,
    origin: Vec3,
    direction: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let speed = direction.length();
    if speed <= DEGENERATE_EPS || !radius.is_finite() {
        return None;
    }
    let (t_in, normal) = raycast_shape_hit(inner, origin, direction, max_dist + radius / speed)?;
    let approach = (-direction / speed).dot(normal);
    if approach <= DEGENERATE_EPS {
        return Some((t_in.min(max_dist).max(0.0), normal));
    }
    let t = t_in - radius / (approach * speed);
    if t > max_dist {
        return None;
    }
    Some((t.max(0.0), normal))
}

/// P5 compat: half-space raycast — analytic plane hit in the shape's
/// local frame (the plane runs through the local origin with unit
/// `normal`). Both entry and exit report the outward plane normal.
fn ray_halfspace_hit(
    origin: Vec3,
    direction: Vec3,
    normal: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let denom = direction.dot(normal);
    if denom.abs() <= DEGENERATE_EPS {
        return None;
    }
    let t = -origin.dot(normal) / denom;
    if t < 0.0 || t > max_dist {
        return None;
    }
    Some((t, normal))
}

/// Shared exact ray/shape query for engine implementations: hit distance
/// plus the surface normal in shape-local coordinates, or `None`.
/// [`SequentialImpulseEngine`] and [`crate::avbd::AvbdEngine`] both route
/// through this routine so raycasts agree by construction.
pub fn raycast_shape_hit(
    shape: &Shape,
    origin: Vec3,
    direction: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    match shape {
        Shape::Sphere { radius } => {
            ray_sphere_hit(origin, direction, Vec3::ZERO, *radius, max_dist)
        }
        Shape::Box { half_extents } => ray_obb_hit(origin, direction, *half_extents, max_dist),
        Shape::Capsule {
            radius,
            half_height,
        } => ray_capsule_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::Cylinder {
            radius,
            half_height,
        } => ray_cylinder_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::Cone {
            radius,
            half_height,
        } => ray_cone_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::ConvexHull(hull) => ray_hull_hit(origin, direction, hull, max_dist),
        Shape::Heightfield(hf) => ray_heightfield_hit(origin, direction, hf, max_dist),
        Shape::TriMesh(mesh) => ray_trimesh_hit(origin, direction, mesh, max_dist),
        // P5 compat (new-shape arms only; owned by the shape change, not the
        // query pipeline): compound minima, rounded pullback, plane hit.
        Shape::Compound { shapes } => ray_compound_hit(shapes, origin, direction, max_dist),
        Shape::Round {
            inner,
            border_radius,
        } => ray_round_hit(inner, *border_radius, origin, direction, max_dist),
        Shape::HalfSpace { normal } => ray_halfspace_hit(origin, direction, normal.get(), max_dist),
    }
}

/// also local so callers can rotate it back into world space.
pub(super) fn ray_sphere_hit(
    origin: Vec3,
    direction: Vec3,
    center: Vec3,
    radius: f32,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    let a = direction.length_squared();
    if a <= DEGENERATE_EPS {
        return None;
    }
    let offset = origin - center;
    let half_b = offset.dot(direction);
    let c = offset.length_squared() - radius * radius;
    let discriminant = half_b * half_b - a * c;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    let mut distance = (-half_b - root) / a;
    if distance < 0.0 {
        distance = (-half_b + root) / a;
    }
    if distance < 0.0 || distance > max_dist {
        return None;
    }
    let point = origin + direction * distance;
    Some((distance, (point - center).normalize_or(Vec3::X)))
}

/// Mutable interval and normal state for a local-space OBB ray query.
struct RayObbState {
    near: f32,
    far: f32,
    near_normal: Vec3,
    far_normal: Vec3,
}

/// Update one slab of a local-space OBB ray intersection.
fn ray_obb_slab(
    origin: f32,
    direction: f32,
    minimum: f32,
    maximum: f32,
    axis: Vec3,
    state: &mut RayObbState,
) -> bool {
    if direction.abs() <= DEGENERATE_EPS {
        return origin >= minimum && origin <= maximum;
    }
    let (entry, entry_normal, exit, exit_normal) = if direction > 0.0 {
        (
            (minimum - origin) / direction,
            -axis,
            (maximum - origin) / direction,
            axis,
        )
    } else {
        (
            (maximum - origin) / direction,
            axis,
            (minimum - origin) / direction,
            -axis,
        )
    };
    if entry > state.near {
        state.near = entry;
        state.near_normal = entry_normal;
    }
    if exit < state.far {
        state.far = exit;
        state.far_normal = exit_normal;
    }
    state.near <= state.far
}

/// Exact local-space ray/OBB intersection using a three-axis slab test.
fn ray_obb_hit(
    origin: Vec3,
    direction: Vec3,
    half_extents: Vec3,
    max_dist: f32,
) -> Option<(f32, Vec3)> {
    if direction.length_squared() <= DEGENERATE_EPS {
        return None;
    }
    let mut state = RayObbState {
        near: f32::NEG_INFINITY,
        far: max_dist,
        near_normal: Vec3::ZERO,
        far_normal: Vec3::ZERO,
    };
    if !ray_obb_slab(
        origin.x,
        direction.x,
        -half_extents.x,
        half_extents.x,
        Vec3::X,
        &mut state,
    ) || !ray_obb_slab(
        origin.y,
        direction.y,
        -half_extents.y,
        half_extents.y,
        Vec3::Y,
        &mut state,
    ) || !ray_obb_slab(
        origin.z,
        direction.z,
        -half_extents.z,
        half_extents.z,
        Vec3::Z,
        &mut state,
    ) {
        return None;
    }
    if state.far < 0.0 || state.near > max_dist {
        return None;
    }
    if state.near >= 0.0 {
        Some((state.near, state.near_normal))
    } else {
        Some((state.far, state.far_normal))
    }
}

/// Keep the closest candidate hit in a local-space ray query.
pub(super) fn keep_closest_hit(
    best: Option<(f32, Vec3)>,
    candidate: Option<(f32, Vec3)>,
) -> Option<(f32, Vec3)> {
    match (best, candidate) {
        (None, candidate) => candidate,
        (best, None) => best,
        (Some(best), Some(candidate)) => Some(if candidate.0 < best.0 {
            candidate
        } else {
            best
        }),
    }
}

/// Exact ray hit against one body: the local-frame shape raycast wrapped
/// with the world transform. Shared by the engine's raycast path and the
/// read-only `QueryPipeline` (both directions agree by construction).
/// Pure: reads `body` only.
pub fn raycast_body_hit(
    body: &RigidBody,
    handle: crate::body::BodyHandle,
    ray: &Ray,
    max_dist: f32,
) -> Option<RaycastHit> {
    if max_dist.is_nan() || max_dist < 0.0 || !vec3_finite(ray.direction) {
        return None;
    }
    let inverse = body.orientation.inverse();
    let origin = inverse * (ray.origin - body.position);
    let direction = inverse * ray.direction;
    let hit = match &body.shape {
        Shape::Sphere { radius } => {
            ray_sphere_hit(origin, direction, Vec3::ZERO, *radius, max_dist)
        }
        Shape::Box { half_extents } => ray_obb_hit(origin, direction, *half_extents, max_dist),
        Shape::Capsule {
            radius,
            half_height,
        } => ray_capsule_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::Cylinder {
            radius,
            half_height,
        } => ray_cylinder_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::Cone {
            radius,
            half_height,
        } => ray_cone_hit(origin, direction, *radius, *half_height, max_dist),
        Shape::ConvexHull(hull) => ray_hull_hit(origin, direction, hull, max_dist),
        Shape::Heightfield(hf) => ray_heightfield_hit(origin, direction, hf, max_dist),
        Shape::TriMesh(mesh) => ray_trimesh_hit(origin, direction, mesh, max_dist),
        // P5 compat: the body frame IS the shape frame here, so the shared
        // shape raycast answers directly (same kernels, no second match).
        Shape::Compound { .. } | Shape::Round { .. } | Shape::HalfSpace { .. } => {
            raycast_shape_hit(&body.shape, origin, direction, max_dist)
        }
    }?;
    let (distance, local_normal) = hit;
    let point = ray.point_at(distance);
    let normal = (body.orientation * local_normal).normalize_or(Vec3::Y);
    Some(RaycastHit {
        handle,
        point,
        normal,
        distance,
    })
}
