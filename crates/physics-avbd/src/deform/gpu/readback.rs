//! Device readback of the soft-contact tail: gap refresh, anchor/side-list
//! validation and the dual-state commit back into the registry (#350 M4).

use super::AvbdEngine;
use super::ParticleRoster;
use crate::ANGULAR_OFFSET;
use crate::deform::contact::SoftContact;
use glam::Vec3;

impl AvbdEngine {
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
        let deepest = self.soft_penetration_stats().1;
        if let Some(profile) = self.gpu_profile.as_mut() {
            profile.deepest_soft_penetration = deepest;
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
    pub(crate) fn gpu_validate_soft_dual_anchors(
        &self,
        scene: &ornis_physics_gpu_avbd::GpuContactScene,
        point_base: usize,
    ) -> Result<(), String> {
        let point_words = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
        let mut side_cursor = 0usize;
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
            side_cursor += self.validate_soft_side_entries(scene, index, contact, point_base)?;
        }
        if side_cursor != scene.sides {
            return Err(format!(
                "device side list has {} entries, {} weighted participants staged",
                scene.sides, side_cursor
            ));
        }
        Ok(())
    }

    /// Validate the weighted side entries of one contact against its packed
    /// pair range; returns how many side entries the pair references.
    #[cfg(feature = "gpu")]
    fn validate_soft_side_entries(
        &self,
        scene: &ornis_physics_gpu_avbd::GpuContactScene,
        index: usize,
        contact: &SoftContact,
        point_base: usize,
    ) -> Result<usize, String> {
        let pair_words = ornis_gpu_avbd::SCENE_PAIR_WORDS as usize;
        let side_words = ornis_gpu_avbd::SCENE_SIDE_WORDS as usize;
        let roster = ParticleRoster::new(self);
        let Some(pair_base) = scene_pair_of_point(scene, pair_words, point_base + index) else {
            return Ok(0);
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
        Ok(entries.len())
    }

    /// Commit the device dual state (normal + tangential multipliers and
    /// penalties) of the soft-contact point tail back into the registry.
    #[cfg(feature = "gpu")]
    pub(crate) fn gpu_apply_soft_duals(
        &mut self,
        scene: &ornis_physics_gpu_avbd::GpuContactScene,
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

/// Pair record of the point at `point_index`, preferring the one carrying a
/// weighted side list; `None` for a legacy pair without sides.
fn scene_pair_of_point(
    scene: &ornis_physics_gpu_avbd::GpuContactScene,
    pair_words: usize,
    point_index: usize,
) -> Option<usize> {
    let mut found = None;
    for candidate in 0..scene.pairs {
        let base = candidate * pair_words;
        let point_start =
            scene.words[base + ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize] as usize;
        let has_sides = scene.words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize]
            + scene.words[base + ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize]
            > 0.0;
        if point_start == point_index && has_sides {
            found = Some(base);
        }
    }
    found
}
