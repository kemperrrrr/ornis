//! GPU projection of the deformable roster (#350 M0).
//!
//! One vertex roster: rigid bodies keep their indices `0..n_rigid` unchanged,
//! particles follow in registry order (`n_rigid..n_vertex`). Everything the
//! device kernel reads is indexed by that roster: system records, poses, the
//! pair CSR and colouring. A particle is a vertex record with
//! `dof_kind = PARTICLE`, identity orientation and zero material anchors.
//!
//! M0 ports the particle primal for **sphere contacts only**: every contact
//! row must name a single particle per side with unit weight (or replace one
//! side by a rigid body), elements are not stamped, and damping has no scene
//! record. Anything outside that subset is a typed [`GpuDeformUnsupported`]
//! and the step falls back to the authoritative CPU sweep with one counted
//! fallback.

use glam::Vec3;

use crate::avbd::{ANGULAR_OFFSET, AvbdEngine, MARGIN};

use super::contact::{ParticleRef, SoftContact};
use crate::gpu::{
    GpuAvbdEdge, GpuAvbdMultiSystem, GpuAvbdPose, GpuContactPair, GpuContactPoint,
    GpuContactSceneError,
};

/// Why the deformable roster cannot be projected onto the M0 device kernel.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub(crate) enum GpuDeformUnsupported {
    /// Elastic element rows are not stamped on the device yet (#350 M2/M3).
    #[error("deformable body {body} has {elements} elements, not stamped in M0")]
    Elements {
        /// Deformable registry index.
        body: usize,
        /// Element count of the body.
        elements: usize,
    },
    /// Mass-proportional damping has no device scene record yet.
    #[error("deformable body {body} has damping {damping}, not represented in M0")]
    Damping {
        /// Deformable registry index.
        body: usize,
        /// Damping rate (1/s).
        damping: f32,
    },
    /// A contact side is not one unit-weight particle.
    #[error(
        "contact {contact} side {side} has {participants} participants, M0 stages one unit-weight particle per side"
    )]
    ContactSide {
        /// Soft-contact index.
        contact: usize,
        /// `"a"` or `"b"`.
        side: &'static str,
        /// Participants on that side.
        participants: usize,
    },
    /// A contact side carries a non-unit weight.
    #[error("contact {contact} side {side} has weight {weight}, M0 stages unit weights")]
    ContactWeight {
        /// Soft-contact index.
        contact: usize,
        /// `"a"` or `"b"`.
        side: &'static str,
        /// The weight.
        weight: f32,
    },
    /// A contact names a particle outside the flat roster.
    #[error("contact {contact} names particle {body}.{particle}, outside the roster")]
    ContactParticle {
        /// Soft-contact index.
        contact: usize,
        /// Deformable registry index.
        body: u32,
        /// Particle index inside the body.
        particle: u32,
    },
}

impl AvbdEngine {
    /// Flat base offset of every deformable body in the particle roster,
    /// with the total as the trailing entry.
    ///
    /// Recomputed from the registry instead of the per-step scratch so
    /// standalone staging calls (tests, tools) see the same roster as a step.
    pub(crate) fn gpu_particle_base(&self) -> Vec<u32> {
        let mut base = Vec::with_capacity(self.deformables.len() + 1);
        let mut total = 0u32;
        for body in &self.deformables {
            base.push(total);
            total += body.particle_count() as u32;
        }
        base.push(total);
        base
    }

    /// Unified vertex count: rigid bodies first, then all particles.
    pub(crate) fn gpu_vertex_count(&self) -> usize {
        self.bodies.len() + self.gpu_particle_base().last().copied().unwrap_or(0) as usize
    }

    /// Why the current deformable roster cannot run on the M0 kernel.
    ///
    /// `None` means the projection is supported: no elements, no damping,
    /// every contact a single unit-weight particle per side (rigid endpoint
    /// allowed on side B), every referenced particle in range.
    pub(crate) fn gpu_deform_projection_error(&self) -> Option<GpuDeformUnsupported> {
        for (index, body) in self.deformables.iter().enumerate() {
            if !body.elements.is_empty() {
                return Some(GpuDeformUnsupported::Elements {
                    body: index,
                    elements: body.elements.len(),
                });
            }
            if body.damping != 0.0 {
                return Some(GpuDeformUnsupported::Damping {
                    body: index,
                    damping: body.damping,
                });
            }
        }
        self.soft_contacts
            .iter()
            .enumerate()
            .find_map(|(contact, c)| self.contact_projection_error(contact, c))
    }

    /// Why one soft contact is outside the M0 subset, if it is.
    fn contact_projection_error(
        &self,
        contact: usize,
        c: &SoftContact,
    ) -> Option<GpuDeformUnsupported> {
        let mut participants = 0usize;
        for (side, entries, len) in [("a", &c.a, c.na), ("b", &c.b, c.nb)] {
            if len == 0 {
                // Side B may be a rigid endpoint instead.
                if side == "b" && c.rigid.is_some() {
                    continue;
                }
                return Some(GpuDeformUnsupported::ContactSide {
                    contact,
                    side,
                    participants: 0,
                });
            }
            if len > 1 {
                return Some(GpuDeformUnsupported::ContactSide {
                    contact,
                    side,
                    participants: len as usize,
                });
            }
            participants += 1;
            let entry = entries[0];
            if entry.w != 1.0 {
                return Some(GpuDeformUnsupported::ContactWeight {
                    contact,
                    side,
                    weight: entry.w,
                });
            }
            let inside = (entry.p.body as usize) < self.deformables.len()
                && (entry.p.particle as usize)
                    < self.deformables[entry.p.body as usize].particle_count();
            if !inside {
                return Some(GpuDeformUnsupported::ContactParticle {
                    contact,
                    body: entry.p.body,
                    particle: entry.p.particle,
                });
            }
        }
        if participants == 0 {
            return Some(GpuDeformUnsupported::ContactSide {
                contact,
                side: "a",
                participants: 0,
            });
        }
        None
    }

    /// Record the M0 projection refusal, if any, as one counted fallback.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_deform_ready(&mut self) -> bool {
        match self.gpu_deform_projection_error() {
            None => true,
            Some(error) => {
                self.gpu_record_fallback(
                    crate::avbd::GpuFallbackReason::UnsupportedScene,
                    error.to_string(),
                );
                false
            }
        }
    }

    /// Particle vertex records appended after the rigid systems.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_deform_particle_systems(&self) -> Vec<GpuAvbdMultiSystem> {
        let mut systems = Vec::new();
        for body in &self.deformables {
            for particle in 0..body.particle_count() {
                let inv_mass = body.inv_masses[particle];
                let mut system = GpuAvbdMultiSystem::from_particle(
                    inv_mass,
                    body.contact_radius,
                    body.velocities[particle].to_array(),
                    body.prev_positions[particle].to_array(),
                    body.inertial[particle].to_array(),
                );
                if inv_mass <= 0.0 {
                    system.disable_solve();
                }
                systems.push(system);
            }
        }
        systems
    }

    /// Unified pose staging: rigid bodies then particles, the particles with
    /// identity orientation (their quaternion lanes are never integrated).
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_vertex_poses(&self) -> Vec<GpuAvbdPose> {
        let mut poses: Vec<GpuAvbdPose> = self
            .bodies
            .iter()
            .map(|b| GpuAvbdPose::new(b.position.to_array(), b.orientation.to_array()))
            .collect();
        for body in &self.deformables {
            for position in &body.positions {
                poses.push(GpuAvbdPose::new(position.to_array(), [0.0, 0.0, 0.0, 1.0]));
            }
        }
        poses
    }

    /// Unified per-vertex activity: the rigid solve/awake gate followed by
    /// the particle `inv_mass > 0` gate (particles never sleep).
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_vertex_active(&self) -> Vec<bool> {
        let mut active = self.gpu_active_bodies();
        for body in &self.deformables {
            for &inv_mass in &body.inv_masses {
                active.push(inv_mass > 0.0);
            }
        }
        active
    }

    /// Edges of the unified constraint graph: the existing rigid pair/joint
    /// edges plus every soft contact's vertex clique and every element's
    /// vertex clique.
    ///
    /// M0 contacts are single-particle pairs (or a particle and a rigid
    /// body), but the clique is written for the general weighted side so the
    /// colouring stays correct when element rows join.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_vertex_edges(&self) -> Vec<GpuAvbdEdge> {
        let mut edges = self.gpu_avbd_edges();
        let n_rigid = self.bodies.len();
        let base = self.gpu_particle_base();
        let vertex =
            |p: ParticleRef| n_rigid + base[p.body as usize] as usize + p.particle as usize;
        for contact in &self.soft_contacts {
            let mut participants: Vec<usize> = [&contact.a, &contact.b]
                .into_iter()
                .flatten()
                .filter(|entry| entry.w != 0.0)
                .map(|entry| vertex(entry.p))
                .collect();
            if let Some(rigid) = contact.rigid {
                participants.push(rigid.body as usize);
            }
            for (index, &a) in participants.iter().enumerate() {
                for &b in &participants[index + 1..] {
                    edges.push(GpuAvbdEdge::new(a, b));
                }
            }
        }
        // Every vertex pair of an element is a clique: a per-vertex block solve
        // reads all of them, so they must never run in the same colour.
        for (index, body) in self.deformables.iter().enumerate() {
            for element in &body.elements {
                let participants: Vec<usize> = element
                    .vertices()
                    .iter()
                    .map(|&v| n_rigid + base[index] as usize + v as usize)
                    .collect();
                for (slot, &a) in participants.iter().enumerate() {
                    for &b in &participants[slot + 1..] {
                        edges.push(GpuAvbdEdge::new(a, b));
                    }
                }
            }
        }
        edges
    }

    /// Packed pair and point records of the soft contacts, in contact order.
    ///
    /// Precondition: [`Self::gpu_deform_projection_error`] is `None` (the M0
    /// contact subset). The engine checks it before staging; a low-level
    /// caller that skips the check gets a debug assertion, exactly like other
    /// packed-scene preconditions that the upload then validates.
    ///
    /// One pair record per contact (both endpoints still find it through the
    /// pair CSR), one point per contact. A particle endpoint contributes a
    /// zero material anchor; the rigid endpoint keeps its material anchor.
    /// The signed gap encodes the CPU step-start residual so the kernel's
    /// sphere branch rebuilds exactly the same Taylor `c0`:
    /// `gap = c0 - MARGIN` while touching (`c0 <= 0`), plain `c0` otherwise
    /// (the separated damper never reads `c0`). `is_sphere = 1` on particle
    /// records selects that branch.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_soft_scene_records(
        &self,
    ) -> Result<(Vec<GpuContactPair>, Vec<GpuContactPoint>), GpuContactSceneError> {
        debug_assert!(
            self.gpu_deform_projection_error().is_none(),
            "soft contacts are packed only for the M0 device subset: {:?}",
            self.gpu_deform_projection_error()
        );
        let n_rigid = self.bodies.len();
        let base = self.gpu_particle_base();
        let vertex =
            |p: ParticleRef| n_rigid + base[p.body as usize] as usize + p.particle as usize;
        // Soft points follow every rigid point in the shared packed region:
        // the pair range must name the right record or the dual writes land on
        // a rigid point and the soft point stays unowned.
        let rigid_points: usize = self.pairs.iter().map(|pair| pair.points.len()).sum();
        let mut pairs = Vec::with_capacity(self.soft_contacts.len());
        let mut points = Vec::with_capacity(self.soft_contacts.len());
        for (contact, c) in self.soft_contacts.iter().enumerate() {
            let a_vertex = vertex(c.a[0].p);
            let (b_vertex, rb) = match c.rigid {
                Some(rigid) => (rigid.body as usize, rigid.anchor.to_array()),
                None => (vertex(c.b[0].p), [0.0; ANGULAR_OFFSET]),
            };
            let c0 = c.taylor_c0();
            let gap = if c0 > 0.0 { c0 } else { c0 - MARGIN };
            pairs.push(GpuContactPair {
                a: a_vertex as u32,
                b: b_vertex as u32,
                n: c.n.to_array(),
                mu: c.mu,
                gap,
                point_start: (rigid_points + contact) as u32,
                point_count: 1,
                t1: crate::math::tangent_basis(c.n).0.to_array(),
                // The soft contact has no rolling/torsion rows (#348/#349).
                mu_roll: 0.0,
                mu_spin: 0.0,
            });
            points.push(GpuContactPoint {
                ra: [0.0; ANGULAR_OFFSET],
                rb,
                lam: c.lam,
                pen: c.pen,
                stuck: false,
                roll_lam: [0.0; ANGULAR_OFFSET],
            });
        }
        Ok((pairs, points))
    }

    /// Write the device's final particle poses back into the registry.
    ///
    /// `poses` is the particle half of the pose buffer in roster order; pins
    /// (solve gate off) read back their uploaded pose unchanged.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_apply_particle_poses(&mut self, poses: &[GpuAvbdPose]) -> Result<(), String> {
        let base = self.gpu_particle_base();
        for (flat, pose) in poses.iter().enumerate() {
            let flat = flat as u32;
            let Some(body) = base
                .windows(2)
                .position(|range| flat >= range[0] && flat < range[1])
            else {
                return Err(format!("particle pose {flat} is outside the roster"));
            };
            let particle = (flat - base[body]) as usize;
            let Some(slot) = self.deformables[body].positions.get_mut(particle) else {
                return Err(format!("particle pose {flat} has no registry slot"));
            };
            *slot = Vec3::from_array(pose.position);
        }
        Ok(())
    }

    /// Particle positions snapshot for rollback after a failed device attempt.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_particle_positions(&self) -> Vec<Vec3> {
        self.deformables
            .iter()
            .flat_map(|body| body.positions.iter().copied())
            .collect()
    }

    /// Restore particle positions saved by [`Self::gpu_particle_positions`].
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_restore_particle_positions(&mut self, saved: &[Vec3]) -> Result<(), String> {
        let base = self.gpu_particle_base();
        for (flat, position) in saved.iter().enumerate() {
            let flat = flat as u32;
            let Some(body) = base
                .windows(2)
                .position(|range| flat >= range[0] && flat < range[1])
            else {
                return Err(format!("particle {flat} is outside the roster"));
            };
            let particle = (flat - base[body]) as usize;
            let Some(slot) = self.deformables[body].positions.get_mut(particle) else {
                return Err(format!("particle {flat} has no registry slot"));
            };
            *slot = *position;
        }
        Ok(())
    }

    /// Refresh the diagnostic normal residual of every soft contact from the
    /// post-sweep state.
    ///
    /// The CPU dual updates `gap` while it commits lambdas; the device dual
    /// computes the same residual in the shader but only writes the packed
    /// multipliers. This restores the host copy so sleep support and tests see
    /// the solved state, not the generation-time one.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_refresh_soft_gaps(&mut self) {
        for c in self.soft_contacts.iter_mut() {
            let anchor = c.rigid.map(|r| r.anchor).unwrap_or(Vec3::ZERO);
            let (cn, _, _) = c.residuals(
                |p| self.deformables[p.body as usize].positions[p.particle as usize],
                |p| self.deformables[p.body as usize].prev_positions[p.particle as usize],
                |id| {
                    let b = &self.bodies[id as usize];
                    (
                        b.position + b.orientation * anchor,
                        self.pos0[id as usize] + self.rot0[id as usize] * anchor,
                    )
                },
            );
            c.gap = cn;
        }
    }

    /// Validate the packed anchors of the soft-contact point tail against the
    /// live contacts: a particle endpoint has no material anchor, a rigid
    /// endpoint keeps its body-local anchor in the B slot.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_validate_soft_dual_anchors(
        &self,
        scene: &crate::gpu::GpuContactScene,
        point_base: usize,
    ) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        for (index, contact) in self.soft_contacts.iter().enumerate() {
            let base = scene.points_off + (point_base + index) * point_words;
            let expected_rb = contact
                .rigid
                .map(|r| r.anchor.to_array())
                .unwrap_or([0.0; ANGULAR_OFFSET]);
            for (axis, rb) in expected_rb.iter().copied().enumerate() {
                for (label, offset, expected) in [
                    ("ra", ornis_gpu_avbd::SCENE_POINT_RA, 0.0f32),
                    ("rb", ornis_gpu_avbd::SCENE_POINT_RB, rb),
                ] {
                    let actual = scene.words[base + offset as usize + axis];
                    if actual != expected {
                        return Err(format!(
                            "device soft dual scene anchor mismatch at contact {index}, {label}[{axis}]: {actual} != {expected}"
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    /// Commit the device dual state (normal + tangential multipliers and
    /// penalties) of the soft-contact point tail back into the registry.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_apply_soft_duals(
        &mut self,
        scene: &crate::gpu::GpuContactScene,
        point_base: usize,
    ) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        for (index, contact) in self.soft_contacts.iter_mut().enumerate() {
            let base = scene.points_off + (point_base + index) * point_words;
            for axis in 0..ANGULAR_OFFSET {
                contact.lam[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_POINT_LAM as usize + axis];
                contact.pen[axis] =
                    scene.words[base + ornis_gpu_avbd::SCENE_POINT_PEN as usize + axis];
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avbd::{ClothDesc, DeformableBody};
    use crate::body::RigidBody;
    use crate::engine::PhysicsEngine;

    /// A scene mixing a rigid-rigid pair and soft contacts must give every
    /// point range a disjoint owner: the soft points start after all rigid
    /// points, so each packed point is named by exactly its two directed pair
    /// records and the dual writes never land on another contact's point.
    #[test]
    fn mixed_rigid_and_soft_points_have_disjoint_owned_ranges() {
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        // Two overlapping boxes: a rigid pair with at least one point.
        engine.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
        engine.add_body(RigidBody::new_box(
            Vec3::new(0.4, 0.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));
        // A particle strand overlapping its neighbours: soft contacts.
        let mut desc = ClothDesc::new(Vec3::new(0.0, 3.0, 0.0), 1, 3);
        desc.spacing = 0.6;
        let mut body = DeformableBody::cloth_grid(desc);
        body.contact_radius = 0.4;
        engine.add_deformable(body);
        engine.step_cpu(1.0 / 60.0);
        assert!(!engine.pairs.is_empty(), "the boxes must have a rigid pair");
        assert!(
            !engine.soft_contacts.is_empty(),
            "the strand must contact itself"
        );
        let rigid_points: usize = engine.pairs.iter().map(|pair| pair.points.len()).sum();
        assert!(rigid_points > 0);
        let (scene, _ranges, _joint_ranges) = engine.gpu_contact_scene().expect("device scene");
        assert_eq!(scene.points, rigid_points + engine.soft_contacts.len());
        let mut covered = vec![0usize; scene.points];
        for pair in 0..scene.pairs {
            let base = pair * ornis_gpu_avbd::SCENE_PAIR_WORDS as usize;
            let start =
                scene.words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize] as usize;
            let count =
                scene.words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_COUNT as usize] as usize;
            for owners in covered
                .get_mut(start..start + count)
                .expect("point range inside the packed region")
            {
                *owners += 1;
            }
        }
        assert!(
            covered.iter().all(|&owners| owners == 2),
            "each point is named by its two directed records: {covered:?}"
        );
    }
}
