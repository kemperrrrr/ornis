//! Bounded analytic collider snapshot of the physics world for the particle
//! simulation.
//!
//! The particle simulate kernel cannot query the CPU physics world, so the
//! host publishes a small analytic set instead: every body whose shape is a
//! sphere, box or half-space becomes one world-space collider (position,
//! rotation, normal). The set is capped by the caller's budget, so the
//! per-frame upload and the per-particle test stay bounded no matter how many
//! bodies the world holds; the snapshot counts what it left out.
//!
//! The renderer owns the GPU-side counterpart (and the packing); this module
//! only reads the solver through [`PhysicsEngine::get_body`], so it works for
//! any engine behind the seam, including the split registry.

use glam::Quat;
use glam::Vec3;

use crate::BodyHandle;
use crate::RigidBody;
use crate::Shape;
use crate::engine::PhysicsEngine;

/// Analytic shape of one published collider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleColliderShape {
    /// Sphere around the collider position.
    Sphere {
        /// Distance from the centre to the surface.
        radius: f32,
    },
    /// Oriented box, turned by the collider rotation.
    Box {
        /// Half-size along each local axis.
        half_extents: Vec3,
    },
    /// Half-space through the collider position, solid behind the normal.
    HalfSpace {
        /// Outward unit normal of the free side.
        normal: Vec3,
    },
}

/// One analytic collider a particle can test against, in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleCollider {
    /// Collider primitive.
    pub shape: ParticleColliderShape,
    /// World-space centre of the body.
    pub position: Vec3,
    /// World rotation of the body (the box orientation).
    pub rotation: Quat,
}

/// The bounded collider set of one frame and the count it could not publish.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ColliderSnapshot {
    /// Published colliders in body-handle order.
    pub colliders: Vec<ParticleCollider>,
    /// Bodies left out: an unsupported shape, a trigger, or past the budget.
    pub dropped: u32,
}

/// Collects at most `max` analytic colliders from the bodies of `engine`.
///
/// Sphere, box and half-space bodies are published in handle order; every
/// other shape (capsule, cylinder, cone, hull, heightfield, trimesh,
/// compound, rounded) is dropped and counted, as are trigger bodies (they
/// are not solid geometry) and bodies past the budget. The walk is
/// `O(body_count)` and allocates at most `max` entries.
pub fn collect_particle_colliders(engine: &crate::Engine, max: usize) -> ColliderSnapshot {
    let mut snapshot = ColliderSnapshot::default();
    for body in bodies(engine) {
        snapshot.consider(body, max);
    }
    snapshot
}

/// Collects at most `max` analytic colliders from the bodies of `engine`,
/// prioritizing those closest to `reference_points` (e.g. active particle
/// emitters) when the world exceeds `max`.
///
/// When `reference_points` is empty or the total number of valid analytic
/// colliders is at most `max`, bodies are published in handle order, matching
/// [`collect_particle_colliders`] identically. When valid colliders exceed
/// `max`, they are ranked by minimum squared surface distance to
/// `reference_points`, with deterministic tie-breaking by body handle index.
pub fn collect_particle_colliders_near(
    engine: &crate::Engine,
    max: usize,
    reference_points: &[Vec3],
) -> ColliderSnapshot {
    if reference_points.is_empty() {
        return collect_particle_colliders(engine, max);
    }

    let mut snapshot = ColliderSnapshot::default();
    let mut candidates: Vec<(f32, usize, ParticleCollider)> = Vec::new();

    for (index, body) in (0..engine.body_count())
        .filter_map(|i| engine.get_body(BodyHandle::from(i)).map(|b| (i, b)))
    {
        if body.is_trigger {
            snapshot.dropped = snapshot.dropped.saturating_add(1);
            continue;
        }
        let shape = match &body.shape {
            Shape::Sphere { radius } => ParticleColliderShape::Sphere { radius: *radius },
            Shape::Box { half_extents } => ParticleColliderShape::Box {
                half_extents: *half_extents,
            },
            Shape::HalfSpace { normal } => ParticleColliderShape::HalfSpace {
                normal: body.orientation * normal.get(),
            },
            _ => {
                snapshot.dropped = snapshot.dropped.saturating_add(1);
                continue;
            }
        };
        let collider = ParticleCollider {
            shape,
            position: body.position,
            rotation: body.orientation,
        };
        let dist_sq = min_surface_distance_sq(&collider, reference_points);
        candidates.push((dist_sq, index, collider));
    }

    if candidates.len() > max {
        let excess = (candidates.len() - max) as u32;
        snapshot.dropped = snapshot.dropped.saturating_add(excess);
        if max > 0 {
            let cmp = |a: &(f32, usize, ParticleCollider), b: &(f32, usize, ParticleCollider)| {
                a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1))
            };
            candidates.select_nth_unstable_by(max - 1, cmp);
            candidates.truncate(max);
            candidates.sort_unstable_by(cmp);
        } else {
            candidates.clear();
        }
    }

    // When `candidates.len() <= max`, `candidates` was collected in ascending
    // handle order and keeps that order without sorting.
    snapshot.colliders = candidates.into_iter().map(|(_, _, c)| c).collect();
    snapshot
}

fn min_surface_distance_sq(collider: &ParticleCollider, points: &[Vec3]) -> f32 {
    let mut best = f32::INFINITY;
    for &p in points {
        let d2 = match collider.shape {
            ParticleColliderShape::Sphere { radius } => {
                let d = ((p - collider.position).length() - radius.max(0.0)).max(0.0);
                d * d
            }
            ParticleColliderShape::Box { half_extents } => {
                let local = collider.rotation.inverse() * (p - collider.position);
                let clamped = local.clamp(-half_extents, half_extents);
                (local - clamped).length_squared()
            }
            ParticleColliderShape::HalfSpace { normal } => {
                let d = (p - collider.position).dot(normal).max(0.0);
                d * d
            }
        };
        if d2 < best {
            best = d2;
        }
    }
    best
}

/// The engine's bodies in handle order.
fn bodies(engine: &crate::Engine) -> impl Iterator<Item = &RigidBody> {
    (0..engine.body_count()).filter_map(|index| engine.get_body(BodyHandle::from(index)))
}

impl ColliderSnapshot {
    /// Publishes the analytic collider of `body` when the budget allows it,
    /// counting every body it leaves out (a trigger, an unsupported shape or
    /// one past the budget).
    fn consider(&mut self, body: &RigidBody, max: usize) {
        if body.is_trigger {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        let shape = match &body.shape {
            Shape::Sphere { radius } => ParticleColliderShape::Sphere { radius: *radius },
            Shape::Box { half_extents } => ParticleColliderShape::Box {
                half_extents: *half_extents,
            },
            Shape::HalfSpace { normal } => ParticleColliderShape::HalfSpace {
                normal: body.orientation * normal.get(),
            },
            _ => {
                self.dropped = self.dropped.saturating_add(1);
                return;
            }
        };
        if self.colliders.len() < max {
            self.colliders.push(ParticleCollider {
                shape,
                position: body.position,
                rotation: body.orientation,
            });
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SolverKind;

    /// An engine with a floor, a sphere, a box and a capsule.
    fn world() -> crate::Engine {
        let mut engine =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        engine.add_body(
            RigidBody::try_new_halfspace(Vec3::ZERO, Vec3::Y, 0.0).expect("static floor"),
        );
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 1.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_box(
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::splat(0.25),
            1.0,
        ));
        engine.add_body(RigidBody::new_capsule(
            Vec3::new(-2.0, 0.0, 0.0),
            0.2,
            0.5,
            1.0,
        ));
        engine
    }

    #[test]
    fn collects_sphere_box_and_plane_in_handle_order() {
        let engine = world();
        let snapshot = collect_particle_colliders(&engine, 8);
        assert_eq!(snapshot.colliders.len(), 3);
        assert_eq!(
            snapshot.colliders[0].shape,
            ParticleColliderShape::HalfSpace { normal: Vec3::Y }
        );
        assert_eq!(
            snapshot.colliders[1].shape,
            ParticleColliderShape::Sphere { radius: 0.5 }
        );
        assert_eq!(snapshot.colliders[1].position, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(
            snapshot.colliders[2].shape,
            ParticleColliderShape::Box {
                half_extents: Vec3::splat(0.25)
            }
        );
        assert_eq!(
            snapshot.dropped, 1,
            "the capsule has no analytic particle test"
        );
    }

    #[test]
    fn budget_drops_the_rest_and_counts_them() {
        let engine = world();
        let snapshot = collect_particle_colliders(&engine, 2);
        assert_eq!(snapshot.colliders.len(), 2);
        assert_eq!(
            snapshot.dropped, 2,
            "one shape past the budget plus the capsule"
        );
    }

    #[test]
    fn a_rotated_body_turns_its_collider() {
        let mut engine = crate::Engine::new(SolverKind::SequentialImpulse, Vec3::ZERO);
        let mut body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0);
        body.orientation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        engine.add_body(body);
        let snapshot = collect_particle_colliders(&engine, 4);
        assert_eq!(snapshot.colliders.len(), 1);
        assert_eq!(snapshot.dropped, 0);
        assert!(
            (snapshot.colliders[0].rotation * Vec3::X - Vec3::Y).length() < 1.0e-5,
            "the box rotation is the body orientation"
        );
    }

    #[test]
    fn near_prefers_closest_colliders_over_handle_order() {
        let mut engine =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        // Body 0: far sphere at x = 100
        engine.add_body(RigidBody::new_sphere(Vec3::new(100.0, 0.0, 0.0), 0.5, 1.0));
        // Body 1: far box at x = 50
        engine.add_body(RigidBody::new_box(
            Vec3::new(50.0, 0.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));
        // Body 2: near sphere at x = 1
        engine.add_body(RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.5, 1.0));
        // Body 3: near box at x = 2
        engine.add_body(RigidBody::new_box(
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));

        let snapshot = collect_particle_colliders_near(&engine, 2, &[Vec3::ZERO]);
        assert_eq!(snapshot.colliders.len(), 2);
        assert_eq!(snapshot.dropped, 2);
        assert_eq!(snapshot.colliders[0].position, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(snapshot.colliders[1].position, Vec3::new(2.0, 0.0, 0.0));
    }

    #[test]
    fn near_ties_break_deterministically_by_handle_order() {
        let mut engine =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(5.0, 0.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(-5.0, 0.0, 0.0), 0.5, 1.0));

        let snapshot = collect_particle_colliders_near(&engine, 1, &[Vec3::ZERO]);
        assert_eq!(snapshot.colliders.len(), 1);
        assert_eq!(snapshot.dropped, 1);
        assert_eq!(snapshot.colliders[0].position, Vec3::new(5.0, 0.0, 0.0));
    }

    #[test]
    fn near_preserves_handle_order_when_within_budget() {
        let mut engine =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        // Handle 0 is far, handle 1 is close, handle 2 is unsupported, handle 3 is a trigger.
        engine.add_body(RigidBody::new_sphere(Vec3::new(100.0, 0.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(1.0, 0.0, 0.0), 0.5, 1.0));
        engine.add_body(RigidBody::new_capsule(
            Vec3::new(0.5, 0.0, 0.0),
            0.2,
            0.5,
            1.0,
        ));
        let mut trigger = RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0);
        trigger.is_trigger = true;
        engine.add_body(trigger);

        let expected = collect_particle_colliders(&engine, 64);
        let actual = collect_particle_colliders_near(&engine, 64, &[Vec3::ZERO]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn near_selects_closest_beyond_64_regardless_of_insertion_order() {
        let mut forward =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        for i in 0..70 {
            forward.add_body(RigidBody::new_sphere(
                Vec3::new(100.0 + i as f32 * 2.0, 0.0, 0.0),
                0.5,
                1.0,
            ));
        }
        let nearest_pos = Vec3::new(1.0, 0.0, 0.0);
        forward.add_body(RigidBody::new_sphere(nearest_pos, 0.5, 1.0));

        let mut reverse =
            crate::Engine::new(SolverKind::SequentialImpulse, Vec3::new(0.0, -9.81, 0.0));
        reverse.add_body(RigidBody::new_sphere(nearest_pos, 0.5, 1.0));
        for i in (0..70).rev() {
            reverse.add_body(RigidBody::new_sphere(
                Vec3::new(100.0 + i as f32 * 2.0, 0.0, 0.0),
                0.5,
                1.0,
            ));
        }

        let snap_fwd = collect_particle_colliders_near(&forward, 64, &[Vec3::ZERO]);
        let snap_rev = collect_particle_colliders_near(&reverse, 64, &[Vec3::ZERO]);
        assert_eq!(snap_fwd.colliders.len(), 64);
        assert_eq!(snap_fwd.dropped, 7);
        assert_eq!(snap_fwd.colliders[0].position, nearest_pos);
        assert_eq!(snap_rev.colliders.len(), 64);
        assert_eq!(snap_rev.dropped, 7);
        assert_eq!(snap_rev.colliders[0].position, nearest_pos);
    }
}
