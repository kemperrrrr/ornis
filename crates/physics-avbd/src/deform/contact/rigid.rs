//! Particle-rigid contact narrowphase for deformables.

use glam::{Quat, Vec3};

use super::geometry::{CellGrid, within};
use super::{CONTACT_MARGIN, ContactKey, FlatParticle, SoftContact};
use crate::AvbdEngine;
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::distance::{ShapeRef, shape_distance};
use ornis_physics_core::shape::Shape;

impl AvbdEngine {
    /// Particle-rigid contacts within the particle contact radius.
    ///
    /// Each generated contact is a single particle with weight `1` against a
    /// rigid shape. Weighted vertex–triangle / edge–edge sides against a rigid
    /// endpoint are not emitted here; the GPU solver can already take those
    /// pairs, but production scenes only reach them after a later narrowphase
    /// follow-up of #349 / #350 (see #629).
    // qual:allow(iosp) reason: "narrowphase: query the grid, classify the witness, probe containment, then build the contact record"
    pub(super) fn generate_particle_rigid(
        &self,
        flat: &[FlatParticle],
        grid: &CellGrid,
        max_radius: f32,
        out: &mut Vec<SoftContact>,
    ) {
        /// Zero-radius sphere: `dist < 0` exactly when the center is inside.
        const CENTER_PROBE: Shape = Shape::Sphere { radius: 0.0 };
        let margin = max_radius + CONTACT_MARGIN;
        let mut candidates: Vec<u32> = Vec::new();
        for (hi, body) in self.bodies.iter().enumerate() {
            if body.is_trigger {
                continue;
            }
            let aabb = body.shape.aabb(body.position, body.orientation);
            candidates.clear();
            grid.query(
                aabb.min - Vec3::splat(margin),
                aabb.max + Vec3::splat(margin),
                &mut candidates,
            );
            candidates.sort_unstable();
            candidates.dedup();
            let rigid_ref = body_ref(body);
            for &id in &candidates {
                let pi = flat[id as usize];
                if pi.radius <= 0.0 {
                    continue;
                }
                let sphere = Shape::Sphere { radius: pi.radius };
                let sphere_ref = ShapeRef {
                    shape: &sphere,
                    pos: pi.pos,
                    rot: Quat::IDENTITY,
                };
                let d = shape_distance(sphere_ref, rigid_ref);
                if !within(d.dist, CONTACT_MARGIN) {
                    continue;
                }
                // Outward direction: away from the shape when the center is
                // outside, toward the nearest surface when it is already
                // contained (the witness pair alone would push a buried
                // particle deeper).
                let mut n = (pi.pos - d.point_b)
                    .normalize_or((pi.pos - body.position).normalize_or(Vec3::Y));
                if d.dist < 0.0 {
                    let center = shape_distance(
                        ShapeRef {
                            shape: &CENTER_PROBE,
                            ..sphere_ref
                        },
                        rigid_ref,
                    );
                    if center.dist < 0.0 {
                        n = (d.point_b - pi.pos).normalize_or(n);
                    }
                }
                let anchor = body.orientation.inverse() * (d.point_b - body.position);
                let mu = [pi.friction.max(body.friction); 2];
                out.push(
                    SoftContact::new(ContactKey::ParticleRigid(pi.r, hi as u32), n, pi.radius, mu)
                        .with_a(&[(pi.r, 1.0)])
                        .with_rigid(hi as u32, anchor)
                        .with_gap(d.dist),
                );
            }
        }
    }
}

/// Placed shape of a rigid body (one construction site, so the variant
/// fields are not repeated per use).
fn body_ref(body: &RigidBody) -> ShapeRef<'_> {
    ShapeRef {
        shape: &body.shape,
        pos: body.position,
        rot: body.orientation,
    }
}
