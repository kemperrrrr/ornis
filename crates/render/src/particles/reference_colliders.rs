//! Analytic physics-collider narrowphase and response for the CPU particle
//! reference (mirror of `ornis-gpu-particles::collide`).

use glam::Vec3;
use ornis_gpu_abi::particles::COLLISION_BOUNCE;
use ornis_gpu_abi::particles::COLLISION_KILL;
use ornis_gpu_abi::particles::COLLISION_NONE;
use ornis_gpu_abi::particles::MAX_BOUNCE_CORRECTION;
use ornis_gpu_abi::particles::MIN_NORMAL_LEN2;

use super::ParticleCollider;
use super::ParticleColliderShape;
use super::ParticleColliders;
use super::ParticleCollision;
use super::ParticleEmitter;
use super::ParticleSettings;
use super::reference::SimParticle;
use super::reference::simulate_core;

/// One contact of the particle sphere against an analytic collider (the host
/// mirror of the kernel's `Contact`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColliderContact {
    /// Whether the particle touches the collider.
    pub hit: bool,
    /// Outward unit normal of the contact.
    pub normal: Vec3,
    /// Overlap along the normal.
    pub penetration: f32,
}

/// A miss.
const NO_COLLIDER_CONTACT: ColliderContact = ColliderContact {
    hit: false,
    normal: Vec3::ZERO,
    penetration: 0.0,
};

impl ColliderContact {
    /// A contact of `normal` with `penetration`.
    fn hit(normal: Vec3, penetration: f32) -> Self {
        Self {
            hit: true,
            normal,
            penetration,
        }
    }
}

/// Contact of the sphere `(position, radius)` against `collider`: the host
/// mirror of the kernel's narrowphase (sphere, oriented box, half-space).
pub fn collider_contact(
    collider: &ParticleCollider,
    position: Vec3,
    radius: f32,
) -> ColliderContact {
    match collider.shape {
        ParticleColliderShape::Sphere { radius: sphere } => {
            let offset = position - collider.position;
            let distance2 = offset.dot(offset);
            let sum = sphere + radius;
            if distance2 < sum * sum {
                let distance = distance2.sqrt();
                ColliderContact::hit(unit_or(offset, Vec3::Y), sum - distance)
            } else {
                NO_COLLIDER_CONTACT
            }
        }
        ParticleColliderShape::Box { half_extents } => {
            box_contact(collider, half_extents, position, radius)
        }
        ParticleColliderShape::Plane { normal } => {
            // The kernel coerces the stored normal to a unit vector at the
            // contact (a defensive renormalization of host-sanitized data).
            let normal = unit_or(normal, Vec3::Y);
            let signed = (position - collider.position).dot(normal);
            if signed < radius {
                ColliderContact::hit(normal, radius - signed)
            } else {
                NO_COLLIDER_CONTACT
            }
        }
    }
}

/// Box narrowphase of [`collider_contact`]: outside the closest point gives
/// the normal and separation; inside, the nearest face is the exit.
fn box_contact(
    collider: &ParticleCollider,
    half_extents: Vec3,
    position: Vec3,
    radius: f32,
) -> ColliderContact {
    let local = collider.rotation.inverse() * (position - collider.position);
    let closest = local.clamp(-half_extents, half_extents);
    let delta = local - closest;
    let distance2 = delta.length_squared();
    if distance2 > 0.0 {
        let distance = distance2.sqrt();
        if distance < radius {
            return ColliderContact::hit(collider.rotation * (delta / distance), radius - distance);
        }
        return NO_COLLIDER_CONTACT;
    }
    let gaps = half_extents - local.abs();
    // The kernel's sequential nearest-face walk, in the same order: a NaN gap
    // fails every strict comparison and keeps the starting axis 0 on both
    // sides (the contact then carries the NaN through, exactly like the GPU).
    let mut depth = gaps.x;
    let mut axis = 0;
    if gaps.y < depth {
        depth = gaps.y;
        axis = 1;
    }
    if gaps.z < depth {
        depth = gaps.z;
        axis = 2;
    }
    let sign = if axis == 0 {
        face_sign(local.x)
    } else if axis == 1 {
        face_sign(local.y)
    } else {
        face_sign(local.z)
    };
    let mut normal_local = Vec3::ZERO;
    match axis {
        0 => normal_local.x = sign,
        1 => normal_local.y = sign,
        _ => normal_local.z = sign,
    }
    ColliderContact::hit(collider.rotation * normal_local, depth + radius)
}

/// Outward sign of a face at `value`: `+1` on the positive side and on zero
/// (the kernel's `if value < 0.0`, which keeps `-0.0` positive).
fn face_sign(value: f32) -> f32 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

/// Normalized `value`, or `fallback` when its length is below the shader guard.
fn unit_or(value: Vec3, fallback: Vec3) -> Vec3 {
    let length2 = value.dot(value);
    if length2 > ornis_gpu_abi::particles::MIN_JITTER_LEN2 {
        let unit = value / length2.sqrt();
        if unit.dot(unit) > 0.0 {
            return unit;
        }
    }
    fallback
}

/// Applies the frame's collision response against every active collider and
/// returns the number of collider tests run (the CPU query counter of this
/// call).
///
/// Mirrors the kernel's `collide_bodies`: one pass in set order, the particle
/// sphere is the billboard half extent ([`SimParticle::size`], the quad's half
/// size, so it matches the visible disc), and a bounce pushes it out along the
/// contact normal but reflects the velocity only when it moves into the
/// contact. An outward normal velocity is left untouched, so a depth bounce
/// off the same body is not cancelled. [`ParticleCollision`]
/// [`Kill`](ParticleCollision::Kill) makes the survivor check drop it.
///
/// The query count is per call: the GPU counter word accumulates one recording
/// and is zeroed by its clear dispatch, so a frame that records more than once
/// ends with the last recording's total.
pub fn collide_bodies(
    particle: &mut SimParticle,
    colliders: &ParticleColliders,
    collision: ParticleCollision,
) -> u32 {
    let (mode, restitution, friction) = collision.lanes();
    if mode == COLLISION_NONE as f32 || colliders.is_empty() {
        return 0;
    }
    let radius = particle.size();
    let mut tests = 0;
    for collider in colliders {
        tests += 1;
        let contact = collider_contact(collider, particle.position, radius);
        if !contact.hit {
            continue;
        }
        if mode == COLLISION_KILL as f32 {
            particle.lifetime = particle.age;
        }
        if mode == COLLISION_BOUNCE as f32 {
            let correction = contact.penetration.min(MAX_BOUNCE_CORRECTION);
            particle.position += contact.normal * correction;
            let along = particle.velocity.dot(contact.normal);
            if along < 0.0 {
                let tangent = particle.velocity - contact.normal * along;
                particle.velocity =
                    tangent * (1.0 - friction) - contact.normal * (along * restitution);
            }
            // The kernel recomputes the key exactly from the pushed position
            // (it has the camera); this reference tracks the same delta with
            // the forward axis only, which is the same value up to rounding.
            particle.key -= contact.normal.dot(particle.forward) * correction;
        }
    }
    tests
}

/// [`super::reference::simulate`] with the frame's analytic colliders applied
/// to every step (the kernel's body collision; the reference has no depth
/// buffer).
// qual:allow(srp, max_parameters=9) reason: "the reference takes the emitter and its placement, the frame settings and the view, the list bounds and the collider set"
#[allow(clippy::too_many_arguments)]
pub fn simulate_with_colliders(
    emitter: &ParticleEmitter,
    origin: Vec3,
    direction: Vec3,
    settings: ParticleSettings,
    camera: Vec3,
    forward: Vec3,
    capacity: u32,
    frames: u32,
    colliders: &ParticleColliders,
) -> Vec<SimParticle> {
    simulate_core(
        emitter, origin, direction, settings, camera, forward, capacity, frames, colliders, 0,
    )
    .0
}

/// Unit normal facing the camera, or the backward view axis when `normal` is
/// degenerate.
fn facing_normal(normal: Vec3, forward: Vec3) -> Vec3 {
    let length2 = normal.x * normal.x + normal.y * normal.y + normal.z * normal.z;
    if length2 <= MIN_NORMAL_LEN2 {
        return -forward;
    }
    let inverse = 1.0 / length2.sqrt();
    let unit = normal * inverse;
    if unit.dot(forward) > 0.0 { -unit } else { unit }
}

/// Bounce response: push the particle out along the surface normal by the
/// penetration projected on it (capped at [`MAX_BOUNCE_CORRECTION`]), reflect
/// its incoming normal speed by `restitution` and damp its tangential speed by
/// `friction`.
pub(super) fn bounce(
    particle: &mut SimParticle,
    surface_depth: f32,
    surface_normal: Vec3,
    restitution: f32,
    friction: f32,
) {
    let forward = particle.forward;
    let depth = -particle.key;
    let normal = facing_normal(surface_normal, forward);
    // The particle and the surface point lie on one view ray, so the depth
    // excess is the normal separation projected through `cos`.
    let cos = forward.dot(normal);
    let signed = (depth - surface_depth) * cos;
    let penetration = if signed < 0.0 { -signed } else { 0.0 };
    let correction = penetration.min(MAX_BOUNCE_CORRECTION);
    particle.position += normal * correction;
    let along = particle.velocity.dot(normal);
    // Only the velocity into the surface reflects.
    let push = if along < 0.0 { along } else { 0.0 };
    let tangent = particle.velocity - normal * along;
    particle.velocity = tangent * (1.0 - friction) - normal * (push * restitution);
    particle.key -= cos * correction;
}
