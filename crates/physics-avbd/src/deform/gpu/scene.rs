use super::AvbdEngine;
use super::ParticleRoster;
use crate::ANGULAR_OFFSET;
use crate::deform::contact::SoftContact;
use glam::Vec3;
use ornis_gpu_avbd::MARGIN;
use ornis_physics_gpu_avbd::{
    GpuAvbdPose, GpuContactPair, GpuContactPoint, GpuContactSceneError, GpuContactSide,
    GpuPairSides,
};

/// One step's packed soft-contact staging: pair records, point records,
/// per-pair weighted side ranges and the shared participant side list.
#[cfg(feature = "gpu")]
pub(crate) type GpuSoftSceneRecords = (
    Vec<GpuContactPair>,
    Vec<GpuContactPoint>,
    Vec<GpuPairSides>,
    Vec<GpuContactSide>,
);

/// Whether the contact needs the weighted side-list form: more than one
/// participant on a side, or a non-unit weight (#350 M4).
// qual:allow(test_quality, untested) reason: "small ABI predicate reached only through GPU staging, which rustqual does not count as a caller"
pub(super) fn contact_is_weighted(contact: &SoftContact) -> bool {
    contact.na > 1
        || contact.nb > 1
        || [&contact.a, &contact.b]
            .into_iter()
            .any(|side| side.iter().any(|entry| entry.w != 0.0 && entry.w != 1.0))
}

impl AvbdEngine {
    /// Packed pair and point records of the soft contacts, in contact order,
    /// plus the weighted participant ranges and list (#350 M4).
    ///
    /// Precondition: [`Self::gpu_deform_projection_error`] is `None` (the
    /// ported subset). The engine checks it before staging; a low-level
    /// caller that skips the check gets a debug assertion, exactly like other
    /// packed-scene preconditions that the upload then validates.
    ///
    /// One pair record per contact (both endpoints still find it through the
    /// pair CSR), one point per contact. A single-participant unit-weight side
    /// keeps the legacy two-endpoint form (material anchors in the point
    /// record, `gap` encoding the CPU Taylor point exactly as M0). A weighted
    /// side stages its `[vertex, weight]` entries and stores the exact `c0` in
    /// `gap`; the kernel then rebuilds the weighted residual. When side B of a
    /// weighted contact is a rigid endpoint (#629), side B's range has
    /// `b_count == 0`, the pair's `b` names the rigid body vertex and the point
    /// record carries `rb = rigid.anchor` for the lever and residual.
    #[cfg(feature = "gpu")]
    // qual:allow(complexity, max_function_lines=88) reason: "one packing pass: legacy and weighted pair forms, side list and point anchors; the branches are the two staged forms"
    pub(crate) fn gpu_soft_scene_records(
        &self,
    ) -> Result<GpuSoftSceneRecords, GpuContactSceneError> {
        debug_assert!(
            self.gpu_deform_projection_error().is_none(),
            "soft contacts are packed only for the ported device subset: {:?}",
            self.gpu_deform_projection_error()
        );
        // Soft points follow every rigid point in the shared packed region:
        // the pair range must name the right record or the dual writes land on
        // a rigid point and the soft point stays unowned.
        let rigid_points: usize = self.pairs.iter().map(|pair| pair.points.len()).sum();
        let roster = ParticleRoster::new(self);
        let mut pairs = Vec::with_capacity(self.soft_contacts.len());
        let mut points = Vec::with_capacity(self.soft_contacts.len());
        let mut pair_sides = Vec::with_capacity(self.soft_contacts.len());
        let mut sides = Vec::new();
        for (contact, c) in self.soft_contacts.iter().enumerate() {
            let a: Vec<(usize, f32)> = c.a[..c.na as usize]
                .iter()
                .map(|entry| (roster.vertex(entry.p), entry.w))
                .collect();
            let b: Vec<(usize, f32)> = c.b[..c.nb as usize]
                .iter()
                .map(|entry| (roster.vertex(entry.p), entry.w))
                .collect();
            let weighted = contact_is_weighted(c);
            let (a_vertex, b_vertex, rb) = if weighted {
                let a_start = sides.len() as u32;
                sides.extend(a.iter().map(|&(vertex, weight)| GpuContactSide {
                    vertex: vertex as u32,
                    weight,
                }));
                let b_start = sides.len() as u32;
                sides.extend(b.iter().map(|&(vertex, weight)| GpuContactSide {
                    vertex: vertex as u32,
                    weight,
                }));
                pair_sides.push(GpuPairSides {
                    a_start,
                    a_count: a.len() as u32,
                    b_start,
                    b_count: b.len() as u32,
                });
                match c.rigid {
                    Some(rigid) => (a[0].0, rigid.body as usize, rigid.anchor.to_array()),
                    None => (a[0].0, b[0].0, [0.0; ANGULAR_OFFSET]),
                }
            } else {
                pair_sides.push(GpuPairSides::default());
                match c.rigid {
                    Some(rigid) => (a[0].0, rigid.body as usize, rigid.anchor.to_array()),
                    None => (a[0].0, b[0].0, [0.0; ANGULAR_OFFSET]),
                }
            };
            let c0 = c.taylor_c0();
            let gap = if weighted {
                // Exact Taylor point: the weighted kernel form adds the
                // `(1 - ALPHA) c0` blend itself.
                c0
            } else if c0 > 0.0 {
                c0
            } else {
                c0 - MARGIN
            };
            pairs.push(GpuContactPair {
                a: a_vertex as u32,
                b: b_vertex as u32,
                n: c.n.to_array(),
                mu: c.mu,
                gap,
                point_start: (rigid_points + contact) as u32,
                point_count: 1,
                t1: ornis_physics_core::math::tangent_basis(c.n).0.to_array(),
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
        Ok((pairs, points, pair_sides, sides))
    }

    /// Pair record copies the soft contacts occupy in the scene: one per
    /// participant for a weighted contact (the dual owner updates the shared
    /// point once), counting the rigid endpoint when present (#629), and two
    /// endpoint incidences for the legacy form.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_soft_pair_records(&self) -> usize {
        self.soft_contacts
            .iter()
            .map(|c| {
                if contact_is_weighted(c) {
                    c.na as usize + c.nb as usize + usize::from(c.rigid.is_some())
                } else {
                    2
                }
            })
            .sum()
    }

    /// Weighted participant entries the packed scene carries: `na + nb` for
    /// every contact with a weighted side, zero for the legacy two-endpoint
    /// form (#350 M4).
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_soft_contact_side_entries(&self) -> usize {
        self.soft_contacts
            .iter()
            .map(|c| {
                if contact_is_weighted(c) {
                    c.na as usize + c.nb as usize
                } else {
                    0
                }
            })
            .sum()
    }

    /// Write the device's final particle poses back into the registry.
    ///
    /// `poses` is the particle half of the pose buffer in roster order; pins
    /// (solve gate off) read back their uploaded pose unchanged.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_apply_particle_poses(&mut self, poses: &[GpuAvbdPose]) -> Result<(), String> {
        check_particle_count(poses.len(), self.deformable_particle_count())?;
        self.write_particle_poses(poses);
        Ok(())
    }

    /// Element records the packed scene carries: every element of every
    /// registered body, in body then element order.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_element_count(&self) -> usize {
        self.deformables
            .iter()
            .map(|body| body.elements.len())
            .sum()
    }

    /// Vertex→element incidence entries of the packed scene: one per vertex
    /// an element references.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_element_incidence_entries(&self) -> usize {
        self.deformables
            .iter()
            .flat_map(|body| &body.elements)
            .map(|element| element.vertices().len())
            .sum()
    }

    /// Validate the device element region against the registry.
    ///
    /// Element rows are primal-only through M2: the records carry no
    /// device-updated dual state, so this checks that the readback is the
    /// staged region (kind, vertices, rest data, material and penalty per
    /// record) instead of committing anything.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one validated readback transaction: the record walk and the per-record checks must not be split across a partial apply"
    pub(crate) fn gpu_validate_element_metadata(
        &self,
        words: &[f32],
        elements_off: usize,
    ) -> Result<(), String> {
        let element_words = ornis_gpu_avbd::SCENE_ELEMENT_WORDS as usize;
        let base_offsets = self.gpu_particle_base();
        let rigid = self.bodies.len() as u32;
        let mut index = 0usize;
        for (body_index, body) in self.deformables.iter().enumerate() {
            for element in &body.elements {
                let base = elements_off
                    .checked_add(index * element_words)
                    .ok_or_else(|| "device element region overflow".to_owned())?;
                let record = words
                    .get(base..base + element_words)
                    .ok_or_else(|| format!("device element {index} is truncated"))?;
                Self::validate_element(index, record, element, rigid + base_offsets[body_index])?;
                index += 1;
            }
        }
        Ok(())
    }

    /// Write `poses` into the registry particle by particle.
    // qual:allow(iosp) reason: "readback boundary: one transactional write of the pose buffer into the registry; the heuristic sees the loop plus the stdlib iterator, there is no second call graph to split"
    fn write_particle_poses(&mut self, poses: &[GpuAvbdPose]) {
        let mut flat = 0usize;
        for body in &mut self.deformables {
            for slot in &mut body.positions {
                if let Some(pose) = poses.get(flat) {
                    *slot = Vec3::from_array(pose.position);
                }
                flat += 1;
            }
        }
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
}

/// Check the invariant header words of one packed element record: kind,
/// vertex count, the unused vertex slots and the variadic extra-vertex pair.
/// Reject a particle pose staging whose length does not match the registry.
fn check_particle_count(staged: usize, expected: usize) -> Result<(), String> {
    if staged == expected {
        return Ok(());
    }
    Err(format!(
        "{staged} particle poses staged for {expected} particles"
    ))
}
