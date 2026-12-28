//! GPU projection of the deformable roster (#350).
//!
//! One vertex roster: rigid bodies keep their indices `0..n_rigid` unchanged,
//! particles follow in registry order (`n_rigid..n_vertex`). Everything the
//! device kernel reads is indexed by that roster: system records, poses, the
//! pair CSR, the element CSR and colouring. A particle is a vertex record with
//! `dof_kind = PARTICLE`, identity orientation and zero material anchors.
//!
//! Ported rows: sphere contacts (single unit-weight particle per side, one
//! side a rigid body, or weighted particle sides since M4 — including a
//! weighted side against a rigid endpoint since #629), membrane, bending,
//! tet and distance (edge) elements, and mass-proportional body damping
//! (#628, staged per particle in `pad[1]` of the system record).
//! Anything outside that subset is a typed [`GpuDeformUnsupported`] and the
//! step falls back to the authoritative CPU sweep with one counted fallback.

use crate::AvbdEngine;

use super::contact::{ParticleRef, SoftContact};
use ornis_physics_gpu_avbd::{GpuAvbdEdge, GpuAvbdMultiSystem, GpuAvbdPose};

mod element;
mod element_validate;
mod readback;
mod scene;

/// Why the deformable roster cannot be projected onto the device kernel.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub(crate) enum GpuDeformUnsupported {
    /// The body carries an element kind the device kernel does not stamp.
    /// Since M3 every kind of the packed ABI is ported, so this is the guard
    /// for a future kind rather than a current refusal.
    #[error("deformable body {body} has {elements} elements of an unported kind")]
    Elements {
        /// Deformable registry index.
        body: usize,
        /// Element count of the body.
        elements: usize,
    },
    /// A contact side is empty and the other side is not a rigid endpoint.
    #[error("contact {contact} side {side} has no participants")]
    ContactSide {
        /// Soft-contact index.
        contact: usize,
        /// `"a"` or `"b"`.
        side: &'static str,
    },
    /// A contact side carries a non-finite weight.
    #[error("contact {contact} side {side} has non-finite weight {weight}")]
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

/// Unified-roster mapping of the deformable particles: rigid bodies first,
/// then particles in registry order.
///
/// Both the contact packing and the colouring walk the same mapping, so it
/// lives in one place instead of a repeated index formula.
pub(crate) struct ParticleRoster {
    n_rigid: usize,
    base: Vec<u32>,
}

impl ParticleRoster {
    /// Roster of `engine`'s current registry.
    pub(crate) fn new(engine: &AvbdEngine) -> Self {
        Self {
            n_rigid: engine.bodies.len(),
            base: engine.gpu_particle_base(),
        }
    }

    /// Staged vertex index of a registry particle.
    pub(crate) fn vertex(&self, p: ParticleRef) -> usize {
        self.n_rigid + self.base[p.body as usize] as usize + p.particle as usize
    }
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
    #[doc(hidden)]
    pub fn gpu_vertex_count(&self) -> usize {
        self.bodies.len() + self.gpu_particle_base().last().copied().unwrap_or(0) as usize
    }

    /// Why the current deformable roster cannot run on the device kernel.
    ///
    /// `None` means the projection is supported: every element is a ported
    /// kind (since M3: membrane, bending, tet and distance edges), mass-
    /// proportional damping is staged per particle (#628), every contact
    /// participant is in range with finite weights (a weighted side is ported
    /// since M4 and may face a rigid endpoint since #629), every referenced
    /// particle in range.
    pub(crate) fn gpu_deform_projection_error(&self) -> Option<GpuDeformUnsupported> {
        for (index, body) in self.deformables.iter().enumerate() {
            if body
                .elements
                .iter()
                .any(|element| !ornis_gpu_avbd::element_kind_ported(element.kind()))
            {
                return Some(GpuDeformUnsupported::Elements {
                    body: index,
                    elements: body.elements.len(),
                });
            }
        }
        self.soft_contacts
            .iter()
            .enumerate()
            .find_map(|(contact, c)| self.contact_projection_error(contact, c))
    }

    /// Why one soft contact is outside the device subset, if it is.
    // qual:allow(dry, boilerplate) reason: "an enum variant has no struct-update form; one closure is the shortest shared construction of the side error"
    fn contact_projection_error(
        &self,
        contact: usize,
        c: &SoftContact,
    ) -> Option<GpuDeformUnsupported> {
        for (side, entries, len) in [("a", &c.a, c.na), ("b", &c.b, c.nb)] {
            if len == 0 {
                // Side B may be a rigid endpoint instead.
                if side == "b" && c.rigid.is_some() {
                    continue;
                }
                return Some(GpuDeformUnsupported::ContactSide { contact, side });
            }
            for entry in &entries[..len as usize] {
                if !entry.w.is_finite() {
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
        }
        if c.na == 0 && c.nb == 0 && c.rigid.is_none() {
            return Some(GpuDeformUnsupported::ContactSide { contact, side: "a" });
        }
        None
    }

    /// Record the projection refusal, if any, as one counted fallback.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_deform_ready(&mut self) -> bool {
        match self.gpu_deform_projection_error() {
            None => true,
            Some(error) => {
                self.gpu_record_fallback(
                    crate::GpuFallbackReason::UnsupportedScene,
                    error.to_string(),
                );
                false
            }
        }
    }

    /// Particle vertex records appended after the rigid systems.
    ///
    /// Each record carries its element CSR range in `row_start`/`row_count`
    /// (the kernel's element walk), exactly the ranges
    /// [`GpuContactScene::attach_elements`](ornis_physics_gpu_avbd::GpuContactScene::attach_elements)
    /// produces for the packed scene.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_deform_particle_systems(&self) -> Vec<GpuAvbdMultiSystem> {
        let ranges = self.gpu_element_ranges();
        let mut systems = Vec::new();
        let mut vertex = self.bodies.len();
        for body in &self.deformables {
            for particle in 0..body.particle_count() {
                let inv_mass = body.inv_masses[particle];
                let mut system = GpuAvbdMultiSystem::from_particle(
                    inv_mass,
                    body.contact_radius,
                    body.velocities[particle].to_array(),
                    body.prev_positions[particle].to_array(),
                    body.inertial[particle].to_array(),
                )
                .with_particle_damping(body.damping);
                let (start, count) = ranges[vertex];
                system.row_start = start as f32;
                system.row_count = count as f32;
                if inv_mass <= 0.0 {
                    system.disable_solve();
                }
                systems.push(system);
                vertex += 1;
            }
        }
        systems
    }

    /// Unified pose staging: rigid bodies then particles, the particles with
    /// identity orientation (their quaternion lanes are never integrated).
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn gpu_vertex_poses(&self) -> Vec<GpuAvbdPose> {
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
    #[doc(hidden)]
    pub fn gpu_vertex_active(&self) -> Vec<bool> {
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
    /// Device pairs are single-particle endpoints, rigid-body endpoints or
    /// weighted particle sides (with or without a rigid endpoint, #629); the
    /// clique is written for every participant including the rigid body so
    /// the colouring stays correct for multi-participant rows.
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn gpu_vertex_edges(&self) -> Vec<GpuAvbdEdge> {
        let mut edges = self.gpu_avbd_edges();
        let roster = ParticleRoster::new(self);
        for contact in &self.soft_contacts {
            let mut participants: Vec<usize> = [&contact.a, &contact.b]
                .into_iter()
                .flatten()
                .filter(|entry| entry.w != 0.0)
                .map(|entry| roster.vertex(entry.p))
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
                    .map(|&v| {
                        roster.vertex(ParticleRef {
                            body: index as u32,
                            particle: v,
                        })
                    })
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
}

#[cfg(test)]
mod tests {
    use super::super::element::Element;
    use super::*;
    use crate::{ClothDesc, DeformableBody, TetDesc};
    use glam::Vec3;
    use ornis_physics_core::body::RigidBody;
    use ornis_physics_core::engine::PhysicsEngine;

    /// A cloth body's membrane and bending elements stage their per-kind
    /// payloads word for word (the kernel reads them by the ABI offsets) and
    /// keep the dual slots reserved.
    #[test]
    fn cloth_elements_stage_membrane_and_bending_payloads() {
        use ornis_gpu_avbd as abi;
        let mut desc = ClothDesc::new(Vec3::ZERO, 2, 2);
        desc.spacing = 0.25;
        desc.bending = 2.0;
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        engine.add_deformable(DeformableBody::cloth_grid(desc));
        let elements = engine.gpu_element_scene();
        let body = &engine.deformables[0];
        assert_eq!(elements.len(), body.elements.len());
        let (mut membranes, mut bends) = (0usize, 0usize);
        for (packed, element) in elements.iter().zip(&body.elements) {
            match element {
                Element::Membrane(m) => {
                    membranes += 1;
                    assert_eq!(packed.kind, abi::ELEMENT_KIND_MEMBRANE);
                    assert_eq!(packed.vertex_count, 3);
                    for (slot, expected) in [
                        m.dm_inv[0][0],
                        m.dm_inv[0][1],
                        m.dm_inv[1][0],
                        m.dm_inv[1][1],
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        assert_eq!(
                            packed.payload[abi::ELEMENT_MEMBRANE_DM_INV as usize + slot],
                            expected
                        );
                    }
                    assert_eq!(
                        packed.payload[abi::ELEMENT_MEMBRANE_REST_AREA as usize],
                        m.rest_area
                    );
                    assert_eq!(packed.payload[abi::ELEMENT_MEMBRANE_MU as usize], m.mu);
                    assert_eq!(
                        packed.payload[abi::ELEMENT_MEMBRANE_LAMBDA as usize],
                        m.lambda
                    );
                    assert_eq!(packed.lam, [0.0; abi::SCENE_ELEMENT_DUAL_SLOTS as usize]);
                    assert_eq!(packed.pen, [0.0; abi::SCENE_ELEMENT_DUAL_SLOTS as usize]);
                }
                Element::Bend(b) => {
                    bends += 1;
                    assert_eq!(packed.kind, abi::ELEMENT_KIND_BEND);
                    assert_eq!(packed.vertex_count, 4);
                    assert_eq!(
                        packed.payload[abi::ELEMENT_BEND_REST_ANGLE as usize],
                        b.rest_angle
                    );
                    assert_eq!(
                        packed.payload[abi::ELEMENT_BEND_STIFFNESS as usize],
                        b.stiffness
                    );
                }
                _ => panic!("cloth carries only membrane and bending elements"),
            }
        }
        assert_eq!(membranes, 2, "one cell is two triangles");
        assert_eq!(bends, 1, "one interior edge is one hinge");
    }

    /// A tet cube stages its Neo-Hookean payload word for word (the 3x3
    /// `Dm^-1`, rest volume, `mu`, `lambda`) with the damping word zero and the
    /// dual slots reserved.
    #[test]
    fn tet_elements_stage_the_neo_hookean_payload() {
        use ornis_gpu_avbd as abi;
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        engine.add_deformable(DeformableBody::tet_cube(TetDesc::new(Vec3::ZERO, 1.0, 1)));
        let elements = engine.gpu_element_scene();
        let body = &engine.deformables[0];
        assert_eq!(elements.len(), body.elements.len());
        let mut tets = 0usize;
        for (packed, element) in elements.iter().zip(&body.elements) {
            let Element::Tet(t) = element else {
                continue;
            };
            tets += 1;
            assert_eq!(packed.kind, abi::ELEMENT_KIND_TET);
            assert_eq!(packed.vertex_count, 4);
            let mut expected = [0.0f32; abi::ELEMENT_PAYLOAD_WORDS];
            for (slot, value) in t.dm_inv.iter().flatten().copied().enumerate() {
                expected[abi::ELEMENT_TET_DM_INV as usize + slot] = value;
            }
            expected[abi::ELEMENT_TET_REST_VOLUME as usize] = t.rest_volume;
            expected[abi::ELEMENT_TET_MU as usize] = t.mu;
            expected[abi::ELEMENT_TET_LAMBDA as usize] = t.lambda;
            assert_eq!(packed.payload, expected);
            assert_eq!(packed.lam, [0.0; abi::SCENE_ELEMENT_DUAL_SLOTS as usize]);
            assert_eq!(packed.pen, [0.0; abi::SCENE_ELEMENT_DUAL_SLOTS as usize]);
        }
        assert!(tets > 0, "a tet cube carries tets");
    }

    /// Damped deformable bodies pass the projection and stage their damping
    /// rate into word 39 (`pad[1]`) of every particle's system record; rigid
    /// records keep that lane zero (#628).
    #[test]
    fn damped_bodies_stage_particle_damping_without_refusal() {
        let mut cloth = DeformableBody::cloth_grid(ClothDesc::new(Vec3::ZERO, 4, 4));
        cloth.damping = 2.5;
        let mut solid = DeformableBody::tet_cube(TetDesc::new(Vec3::new(3.0, 0.0, 0.0), 0.5, 1));
        solid.damping = 4.0;
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        engine.add_body(RigidBody::new_box(
            Vec3::new(-3.0, 0.0, 0.0),
            Vec3::splat(0.5),
            1.0,
        ));
        engine.add_deformable(cloth);
        engine.add_deformable(solid);
        assert_eq!(engine.gpu_deform_projection_error(), None);
        let systems = engine.gpu_deform_particle_systems();
        let cloth_particles = engine.deformables[0].particle_count();
        for (index, system) in systems.iter().enumerate() {
            assert!(system.is_particle());
            let expected = if index < cloth_particles { 2.5 } else { 4.0 };
            assert_eq!(system.pad[1], expected, "particle {index} damping word");
        }
        let rigid = GpuAvbdMultiSystem::from_body_state(
            ornis_physics_gpu_avbd::GpuAvbdMass::from_body(&engine.bodies[0]),
            &engine.bodies[0],
            0,
            0,
        );
        assert_eq!(rigid.pad[1], 0.0, "rigid records keep pad[1] zero");
    }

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

    /// Weighted particle side against a rigid endpoint (#629): no projection
    /// refusal, rigid body in the contact's colour clique, side B range with
    /// `b_count == 0`, rigid body in `pair.b`, `rb` anchor in the point record
    /// and one dual-owner record per contact among its participant copies.
    #[test]
    fn weighted_rigid_contacts_stage_and_colour_without_refusal() {
        use ornis_gpu_avbd as abi;
        let mut engine = AvbdEngine::weighted_rigid_test_engine(true, [0.5, 0.5]);
        assert_eq!(engine.gpu_deform_projection_error(), None);
        engine.step_cpu(1.0 / 60.0);
        assert_eq!(
            engine.soft_contacts.len(),
            2,
            "only the two injected contacts"
        );
        assert!(engine.soft_contacts.iter().all(scene::contact_is_weighted));
        assert_eq!(engine.gpu_soft_pair_records(), 2 * (3 + 1));
        assert_eq!(engine.gpu_soft_contact_side_entries(), 2 * 3);

        let coloring = ornis_physics_gpu_avbd::GpuAvbdColoring::color(
            engine.gpu_vertex_count(),
            &engine.gpu_vertex_edges(),
        );
        let roster = ParticleRoster::new(&engine);
        for contact in &engine.soft_contacts {
            let rigid_vertex = contact.rigid.expect("rigid end").body as usize;
            let colour_of_rigid = coloring.colors()[rigid_vertex];
            for entry in &contact.a[..contact.na as usize] {
                let vertex = roster.vertex(entry.p);
                assert_ne!(
                    coloring.colors()[vertex],
                    colour_of_rigid,
                    "rigid endpoint must never share a colour with a contact participant"
                );
            }
        }

        let (scene, ranges, _) = engine.gpu_contact_scene().expect("scene stages");
        assert_eq!(
            scene.pairs, 8,
            "one pair record copy per participant (3 particles + 1 rigid body) per contact"
        );
        assert_eq!(
            scene.sides, 6,
            "only particle side entries live in the side list"
        );
        assert!(ranges[0].1 >= 1, "rigid 0 must have pair CSR incidence");
        assert!(ranges[1].1 >= 1, "rigid 1 must have pair CSR incidence");
        let point_words = abi::SCENE_POINT_WORDS as usize;
        let pair_words = abi::SCENE_PAIR_WORDS as usize;
        let rigid_points = scene.points - engine.soft_contacts.len();
        engine
            .gpu_validate_soft_dual_anchors(&scene, rigid_points)
            .expect("soft anchors and side entries validate");
        for (ci, contact) in engine.soft_contacts.iter().enumerate() {
            let rigid_vertex = contact.rigid.expect("rigid end").body;
            let point_index = rigid_points + ci;
            let point_base = scene.points_off + point_index * point_words;
            let rb = &scene.words[point_base + abi::SCENE_POINT_RB as usize..][..3];
            assert_eq!(rb, &contact.rigid.expect("rigid end").anchor.to_array());
            let mut copies = 0usize;
            let mut owners = 0usize;
            for pair in 0..scene.pairs {
                let base = pair * pair_words;
                let words = &scene.words[base..base + pair_words];
                if words[abi::SCENE_PAIR_POINT_START as usize] as usize != point_index {
                    continue;
                }
                copies += 1;
                if words[abi::SCENE_PAIR_DUAL_OWNER as usize] > 0.5 {
                    owners += 1;
                }
                assert_eq!(words[abi::SCENE_PAIR_B as usize] as u32, rigid_vertex);
                assert_eq!(words[abi::SCENE_PAIR_SIDE_B_COUNT as usize], 0.0);
                assert_eq!(words[abi::SCENE_PAIR_SIDE_A_COUNT as usize], 3.0);
            }
            assert_eq!(copies, 4, "contact {ci}: 3 particles + 1 rigid body copies");
            assert_eq!(owners, 1, "contact {ci}: exactly one dual owner");
        }
    }
}
