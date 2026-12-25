//! Analytic collider contacts of the particle simulation.
//!
//! The simulate kernel walks a bounded list of analytic colliders (sphere,
//! oriented box, half-space) uploaded from the physics world by the host. The
//! test is world-space: a collider the camera does not see still contacts a
//! particle. The response mirrors the depth collision (positional push along
//! the contact normal, restitution on the incoming normal speed, friction on
//! the tangent), so the two paths compose in one step.
//!
//! The host reference in `ornis-render` mirrors this arithmetic; the CPU/GPU
//! parity gate compares the records and the query counter checks the budget.

use ornis_gpu_abi::particles::COLLIDER_BOX;
use ornis_gpu_abi::particles::COLLIDER_CENTER;
use ornis_gpu_abi::particles::COLLIDER_EXTENT;
use ornis_gpu_abi::particles::COLLIDER_PLANE;
use ornis_gpu_abi::particles::COLLIDER_ROTATION;
use ornis_gpu_abi::particles::COLLIDER_SPHERE;
use ornis_gpu_abi::particles::COLLIDER_WORDS;
use ornis_gpu_abi::particles::COLLISION_BOUNCE;
use ornis_gpu_abi::particles::COLLISION_KILL;
use ornis_gpu_abi::particles::COLLISION_NONE;
use ornis_gpu_abi::particles::MAX_BOUNCE_CORRECTION;
use ornis_gpu_abi::particles::MAX_COLLIDERS;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::sqrt;

use crate::Particle;
use crate::ZERO;
use crate::vec_add;
use crate::vec_cross;
use crate::vec_dot;
use crate::vec_normalize;
use crate::vec_scale;
use crate::vec_sub;
use crate::view_key;

/// Fourth lane of a packed `vec4` group of words.
const LANE_W: u32 = 3;

/// Collider buffer of the simulate kernel (group 0, binding 10).
pub type ColliderList = Storage<f32, 0, 10, ReadOnly>;

/// World rotation quaternion of a box collider.
#[derive(Clone, Copy)]
pub struct QuatDesc {
    /// First imaginary component.
    pub x: f32,
    /// Second imaginary component.
    pub y: f32,
    /// Third imaginary component.
    pub z: f32,
    /// Real component.
    pub w: f32,
}

/// One analytic collider as the kernel reads it.
#[derive(Clone, Copy)]
pub struct ColliderDesc {
    /// [`COLLIDER_SPHERE`], [`COLLIDER_BOX`], [`COLLIDER_PLANE`] or an
    /// unknown kind for an empty slot.
    pub kind: u32,
    /// World-space centre (a point on the plane for a half-space).
    pub center: Vec3,
    /// Sphere radius (unused by the other kinds).
    pub radius: f32,
    /// Box half extents or plane outward unit normal.
    pub extent: Vec3,
    /// World rotation of a box.
    pub rotation: QuatDesc,
}

/// One contact of the particle sphere against a collider.
#[derive(Clone, Copy)]
pub struct Contact {
    /// `1` when the particle touches, `0` otherwise.
    pub hit: f32,
    /// Outward contact normal (unit, pointing away from the collider).
    pub normal: Vec3,
    /// Overlap along the normal, in world units.
    pub penetration: f32,
}

/// A contact of `normal` with `penetration`.
#[inline(always)]
fn contact_of(normal: Vec3, penetration: f32) -> Contact {
    Contact {
        hit: 1.0,
        normal,
        penetration,
    }
}

/// The frame's collision response factors.
#[derive(Clone, Copy)]
pub struct CollisionDesc {
    /// `COLLISION_NONE`, `COLLISION_KILL` or `COLLISION_BOUNCE`.
    pub mode: u32,
    /// Fraction of the normal speed kept by a bounce.
    pub restitution: f32,
    /// Fraction of the tangential speed removed by a bounce.
    pub friction: f32,
}

/// Camera eye and forward axis, the pair the sort key needs.
#[derive(Clone, Copy)]
pub struct ViewDesc {
    /// Camera position.
    pub camera: Vec3,
    /// Camera forward axis.
    pub forward: Vec3,
}

/// A miss: no contact.
#[inline(always)]
fn no_contact() -> Contact {
    Contact {
        hit: 0.0,
        normal: ZERO,
        penetration: 0.0,
    }
}

/// Unit vector of `value`, or `fallback` when it is degenerate.
#[inline(always)]
fn unit_or(value: Vec3, fallback: Vec3) -> Vec3 {
    let unit = vec_normalize(value);
    if unit.x * unit.x + unit.y * unit.y + unit.z * unit.z > 0.0 {
        unit
    } else {
        fallback
    }
}

/// Rotates `value` by the unit quaternion `q`.
#[inline(always)]
fn rotate(q: QuatDesc, value: Vec3) -> Vec3 {
    let axis = Vec3::new(q.x, q.y, q.z);
    let twice = vec_scale(vec_cross(axis, value), 2.0);
    vec_add(
        vec_add(value, vec_scale(twice, q.w)),
        vec_cross(axis, twice),
    )
}

/// Rotates `value` by the inverse of the unit quaternion `q`.
#[inline(always)]
fn rotate_inverse(q: QuatDesc, value: Vec3) -> Vec3 {
    rotate(
        QuatDesc {
            x: -q.x,
            y: -q.y,
            z: -q.z,
            w: q.w,
        },
        value,
    )
}

/// Loads collider `index` of the buffer.
#[inline(always)]
pub fn load_collider(list: ColliderList, index: u32) -> ColliderDesc {
    let base = index * COLLIDER_WORDS;
    ColliderDesc {
        center: Vec3::new(
            list.load(base + COLLIDER_CENTER),
            list.load(base + COLLIDER_CENTER + 1),
            list.load(base + COLLIDER_CENTER + 2),
        ),
        radius: list.load(base + COLLIDER_CENTER + LANE_W),
        extent: Vec3::new(
            list.load(base + COLLIDER_EXTENT),
            list.load(base + COLLIDER_EXTENT + 1),
            list.load(base + COLLIDER_EXTENT + 2),
        ),
        kind: list.load(base + COLLIDER_EXTENT + LANE_W) as u32,
        rotation: QuatDesc {
            x: list.load(base + COLLIDER_ROTATION),
            y: list.load(base + COLLIDER_ROTATION + 1),
            z: list.load(base + COLLIDER_ROTATION + 2),
            w: list.load(base + COLLIDER_ROTATION + LANE_W),
        },
    }
}

/// Contact of the sphere `(position, radius)` against `collider`.
#[inline(always)]
pub fn collider_contact(collider: ColliderDesc, position: Vec3, radius: f32) -> Contact {
    if collider.kind == COLLIDER_SPHERE {
        return sphere_contact(collider, position, radius);
    }
    if collider.kind == COLLIDER_BOX {
        return box_contact(collider, position, radius);
    }
    if collider.kind == COLLIDER_PLANE {
        return plane_contact(collider, position, radius);
    }
    no_contact()
}

/// Sphere-sphere contact.
#[inline(always)]
fn sphere_contact(collider: ColliderDesc, position: Vec3, radius: f32) -> Contact {
    let offset = vec_sub(position, collider.center);
    let distance2 = vec_dot(offset, offset);
    let sum = collider.radius + radius;
    if distance2 < sum * sum {
        let distance = sqrt(distance2);
        return contact_of(unit_or(offset, Vec3::new(0.0, 1.0, 0.0)), sum - distance);
    }
    no_contact()
}

/// Half-space contact: the particle is behind the plane when the signed
/// distance along the outward normal is below its radius.
#[inline(always)]
fn plane_contact(collider: ColliderDesc, position: Vec3, radius: f32) -> Contact {
    let normal = unit_or(collider.extent, Vec3::new(0.0, 1.0, 0.0));
    let signed = vec_dot(vec_sub(position, collider.center), normal);
    if signed < radius {
        return contact_of(normal, radius - signed);
    }
    no_contact()
}

/// Oriented-box contact of the particle sphere.
///
/// Outside the box the closest point gives the normal and the separation;
/// with the centre inside, the nearest face is the exit and the push is the
/// distance to it plus the radius.
#[inline(always)]
fn box_contact(collider: ColliderDesc, position: Vec3, radius: f32) -> Contact {
    let local = rotate_inverse(collider.rotation, vec_sub(position, collider.center));
    let closest = Vec3::new(
        clamp(local.x, -collider.extent.x, collider.extent.x),
        clamp(local.y, -collider.extent.y, collider.extent.y),
        clamp(local.z, -collider.extent.z, collider.extent.z),
    );
    let delta = vec_sub(local, closest);
    let distance2 = vec_dot(delta, delta);
    if distance2 > 0.0 {
        let distance = sqrt(distance2);
        if distance < radius {
            return contact_of(
                rotate(collider.rotation, vec_scale(delta, 1.0 / distance)),
                radius - distance,
            );
        }
        return no_contact();
    }
    let gap_x = collider.extent.x - abs(local.x);
    let gap_y = collider.extent.y - abs(local.y);
    let gap_z = collider.extent.z - abs(local.z);
    let mut depth = gap_x;
    let mut axis = 0u32;
    if gap_y < depth {
        depth = gap_y;
        axis = 1;
    }
    if gap_z < depth {
        depth = gap_z;
        axis = 2;
    }
    let sign_x = if local.x < 0.0 { -1.0 } else { 1.0 };
    let sign_y = if local.y < 0.0 { -1.0 } else { 1.0 };
    let sign_z = if local.z < 0.0 { -1.0 } else { 1.0 };
    let mut normal_local = Vec3::new(sign_x, 0.0, 0.0);
    if axis == 1 {
        normal_local = Vec3::new(0.0, sign_y, 0.0);
    }
    if axis == 2 {
        normal_local = Vec3::new(0.0, 0.0, sign_z);
    }
    contact_of(rotate(collider.rotation, normal_local), depth + radius)
}

/// Applies the frame's collision mode against every active collider of the
/// bounded list.
///
/// One pass per collider in buffer order (no early exit, so the shader loop
/// has one exit). The particle is the sphere of its billboard half extent
/// ([`Particle::size`] is the quad's half extent, so the sphere matches the
/// visible disc); a bounce pushes it out along the contact normal and
/// reflects the velocity only when it moves into the contact. An outward
/// normal velocity is left untouched: the depth path may already have
/// reflected it off the same body, and damping it again would cancel the
/// bounce. [`COLLISION_KILL`] lets the survivor check drop it;
/// `COLLISION_NONE` only leaves the particle at its integrated state.
#[inline(always)]
pub fn collide_bodies(
    particle: Particle,
    colliders: ColliderList,
    count: u32,
    collision: CollisionDesc,
    view: ViewDesc,
) -> BodyCollision {
    // Without a response mode the collider walk is pure work: skip it.
    if collision.mode == COLLISION_NONE {
        return BodyCollision { particle, hit: 0.0 };
    }
    // The uniform count is host data: never walk past the uploaded budget.
    let bounded = if count < MAX_COLLIDERS {
        count
    } else {
        MAX_COLLIDERS
    };
    let mut position = particle.position;
    let mut velocity = particle.velocity;
    let mut lifetime = particle.lifetime;
    let mut hit = 0.0;
    let radius = particle.size();
    let mut index = 0u32;
    while index < bounded {
        let collider = load_collider(colliders, index);
        let contact = collider_contact(collider, position, radius);
        if contact.hit > 0.0 {
            hit = 1.0;
            if collision.mode == COLLISION_KILL {
                lifetime = particle.age;
            }
            if collision.mode == COLLISION_BOUNCE {
                let correction = f32::min(contact.penetration, MAX_BOUNCE_CORRECTION);
                position = vec_add(position, vec_scale(contact.normal, correction));
                let along = vec_dot(velocity, contact.normal);
                // Only a velocity into the surface responds; an outward one
                // (already reflected by the depth path) keeps its speed.
                if along < 0.0 {
                    let tangent = vec_sub(velocity, vec_scale(contact.normal, along));
                    velocity = vec_sub(
                        vec_scale(tangent, 1.0 - collision.friction),
                        vec_scale(contact.normal, along * collision.restitution),
                    );
                }
            }
        }
        index += 1;
    }
    BodyCollision {
        particle: particle.with_motion(
            position,
            velocity,
            lifetime,
            view_key(position, view.camera, view.forward),
        ),
        hit,
    }
}

/// Result of testing one particle against the frame's analytic colliders.
#[derive(Clone, Copy)]
pub struct BodyCollision {
    /// Particle after every contact response.
    pub particle: Particle,
    /// `1.0` when at least one collider was hit, `0.0` otherwise.
    pub hit: f32,
}
