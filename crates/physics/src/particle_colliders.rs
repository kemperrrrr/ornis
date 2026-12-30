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
    if reference_points.is_empty() || max == 0 || engine.body_count() <= max {
        return collect_particle_colliders(engine, max);
    }

    // Collect every valid collider in handle order without measuring distances.
    let mut snapshot = ColliderSnapshot::default();
    for body in bodies(engine) {
        snapshot.consider(body, usize::MAX);
    }

    // When `snapshot.colliders.len() <= max`, the result is already the same
    // as `collect_particle_colliders`.
    if snapshot.colliders.len() > max {
        retain_nearest(&mut snapshot, max, reference_points);
    }
    snapshot
}

/// Keeps the nearest collected colliders up to the budget, nearest first.
fn retain_nearest(snapshot: &mut ColliderSnapshot, max: usize, points: &[Vec3]) {
    let colliders = &snapshot.colliders;
    let excess = (colliders.len() - max) as u32;
    let mut nearest: Vec<(f32, usize)> = Vec::with_capacity(colliders.len());
    for (index, collider) in colliders.iter().enumerate() {
        nearest.push((min_surface_distance_sq(collider, points), index));
    }
    let cmp = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1));
    nearest.select_nth_unstable_by(max - 1, cmp);
    nearest.truncate(max);
    nearest.sort_unstable_by(cmp);
    snapshot.colliders = nearest.iter().map(|&(_, index)| colliders[index]).collect();
    snapshot.dropped = snapshot.dropped.saturating_add(excess);
}

#[inline]
fn min_surface_distance_sq(collider: &ParticleCollider, points: &[Vec3]) -> f32 {
    let mut best = f32::INFINITY;
    let position = collider.position;
    match collider.shape {
        ParticleColliderShape::Sphere { radius } => {
            let radius = radius.max(0.0);
            for &p in points {
                let d = ((p - position).length() - radius).max(0.0);
                let d2 = d * d;
                if d2 < best {
                    best = d2;
                    if best == 0.0 {
                        break;
                    }
                }
            }
        }
        ParticleColliderShape::Box { half_extents } => {
            let inverse = collider.rotation.inverse();
            let axis_aligned = collider.rotation == Quat::IDENTITY;
            for &p in points {
                let delta = p - position;
                let local = if axis_aligned && delta.is_finite() {
                    delta
                } else {
                    inverse * delta
                };
                let clamped = local.clamp(-half_extents, half_extents);
                let d2 = (local - clamped).length_squared();
                if d2 < best {
                    best = d2;
                    if best == 0.0 {
                        break;
                    }
                }
            }
        }
        ParticleColliderShape::HalfSpace { normal } => {
            for &p in points {
                let d = (p - position).dot(normal).max(0.0);
                let d2 = d * d;
                if d2 < best {
                    best = d2;
                    if best == 0.0 {
                        break;
                    }
                }
            }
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

    fn mixed_colliders(valid: usize) -> crate::Engine {
        let mut engine = crate::Engine::new(SolverKind::SequentialImpulse, Vec3::ZERO);
        for i in 0..valid {
            if i % 8 == 0 {
                let mut trigger = RigidBody::new_sphere(Vec3::ZERO, 0.5, 1.0);
                trigger.is_trigger = true;
                engine.add_body(trigger);
                engine.add_body(RigidBody::new_capsule(
                    Vec3::new(0.5, 0.0, 0.0),
                    0.2,
                    0.5,
                    1.0,
                ));
            }
            // Distances generally decrease, so handle order differs from distance order.
            let x = (valid - i) as f32;
            let body = match i % 3 {
                0 => RigidBody::new_sphere(Vec3::new(x, 0.0, 0.0), 0.5, 1.0),
                1 => {
                    let mut body =
                        RigidBody::new_box(Vec3::new(x, 2.0, 0.0), Vec3::new(0.5, 1.0, 0.25), 1.0);
                    if i % 2 == 0 {
                        body.orientation = Quat::from_rotation_z(0.4);
                    }
                    body
                }
                _ => RigidBody::new_box(Vec3::new(-x, 3.0, 1.0), Vec3::splat(0.25), 1.0),
            };
            engine.add_body(body);
        }
        engine
    }

    #[test]
    fn near_matches_handle_order_for_64_valid_colliders_among_dropped_bodies() {
        let mut engine = mixed_colliders(64);
        let full = collect_particle_colliders(&engine, 64);
        assert_eq!(full.colliders.len(), 64);
        assert_eq!(full.dropped, 16);
        let points = [Vec3::ZERO, Vec3::new(3.0, 1.0, 0.0)];
        for max in [64, 65, usize::MAX] {
            assert_eq!(collect_particle_colliders_near(&engine, max, &points), full);
            assert_eq!(collect_particle_colliders_near(&engine, max, &[]), full);
        }

        engine.add_body(
            RigidBody::try_new_halfspace(Vec3::ZERO, Vec3::Y, 0.0).expect("static floor"),
        );
        // 65 valid colliders now fit into 65, but exceed 64.
        assert_eq!(
            collect_particle_colliders_near(&engine, 65, &points),
            collect_particle_colliders(&engine, 65)
        );
        let overflow = collect_particle_colliders_near(&engine, 64, &points);
        assert_eq!(overflow.colliders.len(), 64);
        assert_eq!(overflow.dropped, 17);
        // The floor contains the origin, so it is among the nearest colliders.
        assert!(
            overflow
                .colliders
                .iter()
                .take(2)
                .any(|c| c.shape == ParticleColliderShape::HalfSpace { normal: Vec3::Y })
        );
        assert_eq!(
            collect_particle_colliders_near(&engine, 0, &points),
            collect_particle_colliders(&engine, 0)
        );
        assert_eq!(
            collect_particle_colliders_near(&engine, 64, &[]),
            collect_particle_colliders(&engine, 64)
        );
    }

    /// Previous distance calculation, kept as an oracle for overflow selection.
    fn reference_distance(collider: &ParticleCollider, points: &[Vec3]) -> f32 {
        let mut best = f32::INFINITY;
        for &p in points {
            let delta = p - collider.position;
            let d2 = match collider.shape {
                ParticleColliderShape::Sphere { radius } => {
                    let d = (delta.length() - radius.max(0.0)).max(0.0);
                    d * d
                }
                ParticleColliderShape::Box { half_extents } => {
                    let local = collider.rotation.inverse() * delta;
                    let clamped = local.clamp(-half_extents, half_extents);
                    (local - clamped).length_squared()
                }
                ParticleColliderShape::HalfSpace { normal } => {
                    let d = delta.dot(normal).max(0.0);
                    d * d
                }
            };
            if d2 < best {
                best = d2;
            }
        }
        best
    }

    #[test]
    fn near_overflow_matches_full_stable_sort_for_mixed_colliders() {
        let mut engine = mixed_colliders(150);
        // Symmetric spheres at equal distances check handle-order tie-breaking.
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, -0.25, 0.0), 0.25, 1.0));
        engine.add_body(RigidBody::new_sphere(Vec3::new(0.0, 0.25, 0.0), 0.25, 1.0));
        let all = collect_particle_colliders(&engine, usize::MAX);

        for points in [
            vec![Vec3::ZERO],
            vec![Vec3::new(20.0, 2.0, 0.0), Vec3::new(-40.0, 3.0, 1.0)],
        ] {
            let mut ranked: Vec<(f32, ParticleCollider)> = all
                .colliders
                .iter()
                .map(|&collider| (reference_distance(&collider, &points), collider))
                .collect();
            ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
            for max in [1, 2, 16, 64, 151] {
                let actual = collect_particle_colliders_near(&engine, max, &points);
                let expected: Vec<ParticleCollider> =
                    ranked.iter().take(max).map(|&(_, c)| c).collect();
                assert_eq!(actual.colliders, expected, "max={max}");
                assert_eq!(
                    actual.dropped,
                    all.dropped + (all.colliders.len() - max) as u32,
                    "max={max}"
                );
            }
        }
    }
}
