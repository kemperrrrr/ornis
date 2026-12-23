use super::AvbdEngine;
use super::ParticleRoster;
use crate::avbd::ANGULAR_OFFSET;
use crate::gpu::{
    GpuAvbdPose, GpuContactPair, GpuContactPoint, GpuContactSceneError, GpuContactSide,
    GpuPairSides,
};
use glam::Vec3;
use ornis_gpu_avbd::MARGIN;

/// One step's packed soft-contact staging: pair records, point records,
/// per-pair weighted side ranges and the shared participant side list.
#[cfg(feature = "gpu")]
pub(crate) type GpuSoftSceneRecords = (
    Vec<GpuContactPair>,
    Vec<GpuContactPoint>,
    Vec<GpuPairSides>,
    Vec<GpuContactSide>,
);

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
    /// `gap`; the kernel then rebuilds the weighted residual.
    #[cfg(feature = "gpu")]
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
            let weighted = c.is_weighted();
            let (a_vertex, b_vertex, rb) = if weighted {
                debug_assert!(
                    c.rigid.is_none(),
                    "the projection refuses weighted contacts with a rigid endpoint"
                );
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
                (a[0].0, b[0].0, [0.0; ANGULAR_OFFSET])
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
        Ok((pairs, points, pair_sides, sides))
    }

    /// Pair record copies the soft contacts occupy in the scene:
    /// - legacy scene (no weighted contact): two endpoint copies per contact;
    /// - weighted scene: one copy per participant for a weighted contact, and
    ///   the legacy two-copy form (four incidences) for the rest.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_soft_pair_records(&self) -> usize {
        let weighted_scene = self.soft_contacts.iter().any(|c| c.is_weighted());
        self.soft_contacts
            .iter()
            .map(|c| {
                if !weighted_scene {
                    2
                } else if c.is_weighted() {
                    c.na as usize + c.nb as usize
                } else {
                    4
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
                if c.is_weighted() {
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
    ///
    /// Also checks the weighted participant entries (#350 M4): every weighted
    /// contact's pair range must name exactly its side vertices and weights in
    /// order, so a kernel row can never read another contact's participants.
    #[cfg(feature = "gpu")]
    // qual:allow(iosp) reason: "one validated readback transaction over the soft tail; splitting anchors from sides would re-walk the same records"
    pub(crate) fn gpu_validate_soft_dual_anchors(
        &self,
        scene: &crate::gpu::GpuContactScene,
        point_base: usize,
    ) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        let pair_words = ornis_gpu_avbd::SCENE_PAIR_WORDS as usize;
        let side_words = ornis_gpu_avbd::SCENE_SIDE_WORDS as usize;
        let mut side_cursor = 0usize;
        let roster = ParticleRoster::new(self);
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
            let expected_point = point_base + index;
            let mut pair_base = None;
            for candidate in 0..scene.pairs {
                let base = candidate * pair_words;
                let point_start =
                    scene.words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize] as usize;
                let has_sides = scene.words
                    [base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize]
                    + scene.words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize]
                    > 0.0;
                if point_start == expected_point && has_sides {
                    pair_base = Some(base);
                }
            }
            let Some(pair_base) = pair_base else {
                continue;
            };
            let a_count = scene.words[pair_base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize];
            let b_count = scene.words[pair_base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize];
            let mut expected: Vec<(u32, f32)> = Vec::new();
            for (entries, len) in [(&contact.a, contact.na), (&contact.b, contact.nb)] {
                for entry in &entries[..len as usize] {
                    expected.push((roster.vertex(entry.p) as u32, entry.w));
                }
            }
            let mut entries: Vec<(u32, f32)> = Vec::new();
            for (start_offset, count) in [
                (ornis_gpu_avbd::SCENE_PAIR_SIDE_A, a_count),
                (ornis_gpu_avbd::SCENE_PAIR_SIDE_B, b_count),
            ] {
                let count = count as usize;
                let start = scene.words[pair_base + start_offset as usize] as usize;
                for entry in 0..count {
                    let word = scene.sides_off + (start + entry) * side_words;
                    entries.push((
                        scene.words[word + ornis_gpu_avbd::SCENE_SIDE_VERTEX as usize] as u32,
                        scene.words[word + ornis_gpu_avbd::SCENE_SIDE_WEIGHT as usize],
                    ));
                }
            }
            if entries != expected {
                return Err(format!(
                    "device side list mismatch at contact {index}: {entries:?} != {expected:?}"
                ));
            }
            side_cursor += entries.len();
        }
        if side_cursor != scene.sides {
            return Err(format!(
                "device side list has {} entries, {} weighted participants staged",
                scene.sides, side_cursor
            ));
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
