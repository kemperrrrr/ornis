use super::AvbdEngine;
use super::ParticleRoster;
use crate::avbd::ANGULAR_OFFSET;
use crate::avbd::deform::element::Element;
use crate::gpu::{GpuAvbdPose, GpuContactPair, GpuContactPoint, GpuContactSceneError};
use glam::Vec3;
use ornis_gpu_avbd::MARGIN;

impl AvbdEngine {
    /// Packed pair and point records of the soft contacts, in contact order.
    ///
    /// Precondition: [`Self::gpu_deform_projection_error`] is `None` (the
    /// ported subset). The engine checks it before staging; a low-level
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
        for (contact, c) in self.soft_contacts.iter().enumerate() {
            let a_vertex = roster.vertex(c.a[0].p);
            let (b_vertex, rb) = match c.rigid {
                Some(rigid) => (rigid.body as usize, rigid.anchor.to_array()),
                None => (roster.vertex(c.b[0].p), [0.0; ANGULAR_OFFSET]),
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

    /// Check one packed element record against its registry element.
    fn validate_element(
        index: usize,
        record: &[f32],
        element: &Element,
        vertex_base: u32,
    ) -> Result<(), String> {
        use ornis_gpu_avbd as abi;
        match element {
            Element::Membrane(m) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_MEMBRANE,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_MEMBRANE),
                )?;
                validate_element_vertices(index, record, &m.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[
                        (abi::ELEMENT_MEMBRANE_DM_INV, m.dm_inv[0][0]),
                        (abi::ELEMENT_MEMBRANE_DM_INV + 1, m.dm_inv[0][1]),
                        (abi::ELEMENT_MEMBRANE_DM_INV + 2, m.dm_inv[1][0]),
                        (abi::ELEMENT_MEMBRANE_DM_INV_LAST, m.dm_inv[1][1]),
                        (abi::ELEMENT_MEMBRANE_REST_AREA, m.rest_area),
                        (abi::ELEMENT_MEMBRANE_MU, m.mu),
                        (abi::ELEMENT_MEMBRANE_LAMBDA, m.lambda),
                    ],
                )?;
                validate_element_duals(index, record, 0.0)
            }
            Element::Bend(b) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_BEND,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_BEND),
                )?;
                validate_element_vertices(index, record, &b.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[
                        (abi::ELEMENT_BEND_REST_ANGLE, b.rest_angle),
                        (abi::ELEMENT_BEND_STIFFNESS, b.stiffness),
                    ],
                )?;
                validate_element_duals(index, record, 0.0)
            }
            Element::Edge(e) => {
                validate_element_header(
                    index,
                    record,
                    abi::ELEMENT_KIND_EDGE,
                    abi::element_kind_vertices(abi::ELEMENT_KIND_EDGE),
                )?;
                validate_element_vertices(index, record, &e.v, vertex_base)?;
                validate_element_payload(
                    index,
                    record,
                    &[(abi::ELEMENT_EDGE_REST, e.rest_length)],
                )?;
                // The edge row is the one penalty row: its first penalty slot
                // carries the stiffness, every multiplier stays reserved.
                validate_element_duals(index, record, e.stiffness)
            }
            Element::Tet(_) => Ok(()),
        }
    }

    /// Total particles of the registry.
    fn deformable_particle_count(&self) -> usize {
        self.deformables
            .iter()
            .map(|body| body.positions.len())
            .sum()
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

/// Check the invariant header words of one packed element record: kind,
/// vertex count, the unused vertex slots and the variadic extra-vertex pair.
fn validate_element_header(
    index: usize,
    record: &[f32],
    kind: u32,
    vertex_count: u32,
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    let word = |offset: u32| record[offset as usize];
    if word(abi::SCENE_ELEMENT_KIND) as u32 != kind
        || word(abi::SCENE_ELEMENT_VERTEX_COUNT) as u32 != vertex_count
    {
        return Err(format!(
            "device element kind/count mismatch at element {index}: kind {}, count {}",
            word(abi::SCENE_ELEMENT_KIND),
            word(abi::SCENE_ELEMENT_VERTEX_COUNT),
        ));
    }
    for slot in vertex_count..abi::SCENE_ELEMENT_VERTEX_SLOTS {
        if word(abi::SCENE_ELEMENT_V0 + slot) != 0.0 {
            return Err(format!(
                "device element vertex slot {slot} is set at element {index}"
            ));
        }
    }
    for offset in [
        abi::SCENE_ELEMENT_VERTEX_COUNT + 1,
        abi::SCENE_ELEMENT_VERTEX_COUNT + 2,
    ] {
        if word(offset) != 0.0 {
            return Err(format!(
                "device element header word {offset} is set at element {index}"
            ));
        }
    }
    Ok(())
}

/// Check the staged vertex slots against the registry element's local indices
/// shifted by `vertex_base` (rigid prefix + this body's particle base).
fn validate_element_vertices(
    index: usize,
    record: &[f32],
    vertices: &[u32],
    vertex_base: u32,
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for (slot, &v) in vertices.iter().enumerate() {
        let expected = (vertex_base + v) as f32;
        let actual = record[abi::SCENE_ELEMENT_V0 as usize + slot];
        if actual != expected {
            return Err(format!(
                "device element vertex mismatch at element {index} slot {slot}: {actual} != {expected}"
            ));
        }
    }
    Ok(())
}

/// Check payload words `(payload offset, expected value)` of one record.
fn validate_element_payload(
    index: usize,
    record: &[f32],
    entries: &[(u32, f32)],
) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for &(offset, expected) in entries {
        let actual = record[abi::SCENE_ELEMENT_PAYLOAD as usize + offset as usize];
        if actual != expected {
            return Err(format!(
                "device element payload mismatch at element {index} word {offset}: {actual} != {expected}"
            ));
        }
    }
    Ok(())
}

/// Check the reserved dual slots: every multiplier is zero and only the first
/// penalty slot may carry `pen0` (the stiffness of a penalty-row kind).
fn validate_element_duals(index: usize, record: &[f32], pen0: f32) -> Result<(), String> {
    use ornis_gpu_avbd as abi;
    for slot in 0..abi::SCENE_ELEMENT_DUAL_SLOTS {
        let expected_pen = if slot == 0 { pen0 } else { 0.0 };
        if record[(abi::SCENE_ELEMENT_LAM + slot) as usize] != 0.0
            || record[(abi::SCENE_ELEMENT_PEN + slot) as usize] != expected_pen
        {
            return Err(format!(
                "device element dual slot {slot} mismatch at element {index}"
            ));
        }
    }
    Ok(())
}

/// Reject a particle pose staging whose length does not match the registry.
fn check_particle_count(staged: usize, expected: usize) -> Result<(), String> {
    if staged == expected {
        return Ok(());
    }
    Err(format!(
        "{staged} particle poses staged for {expected} particles"
    ))
}
