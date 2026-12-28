//! Contact discovery for deformables: flat roster snapshots, the per-step
//! merge with warm start, and the CSRs the sweeps index.

use glam::Vec3;
use rustc_hash::{FxHashMap, FxHashSet};

use super::geometry::{CellGrid, flat_pair, within};
use super::{CONTACT_MARGIN, ContactCsr, ContactKey, FlatParticle, ParticleRef, SoftContact};
use crate::AvbdEngine;
use ornis_physics_core::constants::NEAR_ZERO;

impl AvbdEngine {
    /// Rebuild the flat base offsets of the deformable registry and size the
    /// position snapshots.
    fn rebuild_deform_base(&mut self) {
        let (deformables, base, positions, prev) = (
            &self.deformables,
            &mut self.deform_base,
            &mut self.deform_positions,
            &mut self.deform_prev,
        );
        base.clear();
        let mut total = 0u32;
        for body in deformables {
            base.push(total);
            total += body.particle_count() as u32;
        }
        base.push(total);
        positions.resize(total as usize, Vec3::ZERO);
        prev.resize(total as usize, Vec3::ZERO);
    }

    /// Copy live particle positions into the flat snapshot.
    pub(super) fn refresh_deform_positions(&mut self) {
        let (deformables, base, positions) = (
            &self.deformables,
            &self.deform_base,
            &mut self.deform_positions,
        );
        for (bi, body) in deformables.iter().enumerate() {
            let start = base[bi] as usize;
            let end = start + body.particle_count();
            if let Some(slot) = positions.get_mut(start..end) {
                slot.copy_from_slice(&body.positions);
            }
        }
    }

    /// Copy the step-start particle positions into the flat snapshot
    /// (constant for the step; the contact rows measure displacement from it).
    fn refresh_deform_prev(&mut self) {
        let (deformables, base, prev) =
            (&self.deformables, &self.deform_base, &mut self.deform_prev);
        for (bi, body) in deformables.iter().enumerate() {
            let start = base[bi] as usize;
            let end = start + body.particle_count();
            if let Some(slot) = prev.get_mut(start..end) {
                slot.copy_from_slice(&body.prev_positions);
            }
        }
    }

    /// Flat particle roster in registry order.
    fn flat_particles(&self) -> Vec<FlatParticle> {
        let mut out = Vec::new();
        for (bi, body) in self.deformables.iter().enumerate() {
            for (pi, &pos) in body.positions.iter().enumerate() {
                out.push(FlatParticle {
                    r: ParticleRef {
                        body: bi as u32,
                        particle: pi as u32,
                    },
                    pos,
                    radius: body.contact_radius,
                    friction: body.friction,
                });
            }
        }
        out
    }

    /// Topological adjacency: flat particle ids sharing at least one element.
    fn element_adjacency(&self) -> FxHashSet<(u32, u32)> {
        let mut set = FxHashSet::default();
        for (bi, body) in self.deformables.iter().enumerate() {
            let base = self.deform_base[bi];
            for element in &body.elements {
                let verts = element.vertices();
                for (a, &va) in verts.iter().enumerate() {
                    for &vb in &verts[a + 1..] {
                        set.insert(flat_pair(base + va, base + vb));
                    }
                }
            }
        }
        set
    }

    /// Generate, warm-start and index the contacts of this step.
    ///
    /// Called once per step after the inertial prediction. Built-in no-op
    /// without deformables (the rigid-only path stays bit-identical).
    // qual:allow(iosp) reason: "per-step orchestration of one broadphase plus the merge; the branches are the empty/pathological-scene guards"
    pub(crate) fn generate_soft_contacts(&mut self) {
        self.rebuild_deform_base();
        self.refresh_deform_positions();
        self.refresh_deform_prev();
        if self.deformables.is_empty() {
            self.soft_contacts.clear();
            self.soft_particle_csr = ContactCsr::default();
            self.soft_rigid_csr = ContactCsr::default();
            return;
        }
        let flat = self.flat_particles();
        let max_radius = flat.iter().map(|p| p.radius).fold(0.0f32, f32::max);
        let mut fresh = Vec::new();
        if max_radius > 0.0 && !flat.is_empty() {
            let adjacent = self.element_adjacency();
            let mut grid = CellGrid::new(2.0 * max_radius);
            for (i, p) in flat.iter().enumerate() {
                grid.insert(i as u32, p.pos, p.pos);
            }
            generate_particle_pairs(&flat, &adjacent, &grid, max_radius, &mut fresh);
            self.generate_vertex_triangles(&flat, &adjacent, max_radius, &mut fresh);
            self.generate_edge_edges(&flat, &adjacent, max_radius, &mut fresh);
            self.generate_particle_rigid(&flat, &grid, max_radius, &mut fresh);
        }
        // Production narrowphase still emits only unit-weight particle–rigid
        // contacts (`generate_particle_rigid`). Weighted sides against a rigid
        // endpoint currently enter the solver only through this test hook
        // (#629); generating them is a follow-up of #349 / #350.
        #[cfg(test)]
        #[cfg(feature = "gpu")]
        fresh.extend(self.extra_soft_contacts.iter().cloned());
        // Step-start residual, impact/rest classification and the initial
        // stiffness of every fresh row.
        for c in &mut fresh {
            c.c0 = c.step_start_gap(&self.deformables, &self.pos0, &self.rot0);
            c.touching = c.c0 <= 0.0;
            c.damper_pen = c.damper_penalty(&self.deformables, &self.bodies);
            // Fresh rows start at the exact one-step stopping stiffness of
            // their reduced mass, not at the rigid PENALTY_INIT ramp: a soft
            // contact has no TOI phase and must catch the arrival within the
            // step it first appears. The dual then holds the load as usual.
            c.pen[0] = c.pen[0].max(c.damper_pen);
        }
        // Canonical order; duplicates of one key keep the deepest contact.
        fresh.sort_by(|a, b| a.key.cmp(&b.key).then(a.gap.total_cmp(&b.gap)));
        fresh.dedup_by_key(|c| c.key);
        self.merge_soft_contacts(fresh);
    }

    /// Append a test-only weighted contact against a rigid endpoint, kept
    /// across steps through `generate_soft_contacts` and warm-started by its
    /// key (#629). `a` holds `(deformable_body, particle, weight)` triples.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    // qual:allow(srp, max_parameters=6) reason: "test fixture builder passes the weighted side, rigid body, anchor, normal, target and friction verbatim"
    pub(crate) fn add_weighted_rigid_test_contact(
        &mut self,
        a: &[(u32, u32, f32)],
        rigid_body: u32,
        anchor: Vec3,
        n: Vec3,
        target: f32,
        mu: [f32; 2],
    ) {
        let key_id = self.extra_soft_contacts.len() as u32 + 1;
        self.extra_soft_contacts
            .push(SoftContact::weighted_rigid_test(
                key_id, a, rigid_body, anchor, n, target, mu,
            ));
    }

    /// Snapshot rigid step-start poses and generate contacts without solving
    /// (#629). Used by GPU tests that must stage a still-separated weighted
    /// rigid damper: `generate_soft_contacts` reads `pos0`/`rot0`, which stay
    /// empty until the first `step`.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn prepare_soft_contacts_for_test(&mut self) {
        self.ensure_scratch();
        self.snapshot_rigid_baselines_for_test();
        self.snapshot_deform_prev_for_test();
        self.generate_soft_contacts();
    }

    /// Copy live rigid poses into the step-start baselines used by contact `c0`.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    fn snapshot_rigid_baselines_for_test(&mut self) {
        for h in 0..self.bodies.len() {
            self.pos0[h] = self.bodies[h].position;
            self.rot0[h] = self.bodies[h].orientation;
        }
    }

    /// Copy live particle positions into the deformable step-start baselines.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    fn snapshot_deform_prev_for_test(&mut self) {
        for body in &mut self.deformables {
            let count = body.positions.len();
            for i in 0..count {
                body.prev_positions[i] = body.positions[i];
            }
        }
    }

    /// Material anchor of the first soft contact (test inspection, #629).
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn soft_contacts_anchor_for_test(&self) -> glam::Vec3 {
        self.soft_contacts[0]
            .rigid
            .map(|r| r.anchor)
            .unwrap_or(glam::Vec3::ZERO)
    }

    /// Warm-start `fresh` from the previous step's contacts by key, wake
    /// sleeping rigid participants of new or deep contacts, and rebuild the
    /// CSRs.
    fn merge_soft_contacts(&mut self, mut fresh: Vec<SoftContact>) {
        let old = std::mem::take(&mut self.soft_contacts);
        let mut warm: FxHashMap<ContactKey, SoftContact> =
            old.into_iter().map(|c| (c.key, c)).collect();
        let mut wake: Vec<usize> = Vec::new();
        for c in &mut fresh {
            match warm.remove(&c.key) {
                Some(prev) => {
                    c.lam = prev.lam;
                    c.pen = prev.pen;
                    if c.gap < -crate::WAKE_PENETRATION
                        && let Some(r) = c.rigid
                    {
                        wake.push(r.body as usize);
                    }
                }
                None => {
                    if c.touching
                        && let Some(r) = c.rigid
                    {
                        wake.push(r.body as usize);
                    }
                }
            }
        }
        self.soft_contacts = fresh;
        self.rebuild_soft_csrs();
        for h in wake {
            self.wake_body(h);
        }
    }

    /// Rebuild the particle and rigid contact CSRs from the contact list.
    fn rebuild_soft_csrs(&mut self) {
        let mut particles: Vec<(u32, u32)> = Vec::new();
        let mut rigids: Vec<(u32, u32)> = Vec::new();
        {
            let base = &self.deform_base;
            for (ci, c) in self.soft_contacts.iter().enumerate() {
                let ci = ci as u32;
                for (entries, len) in [(&c.a, c.na), (&c.b, c.nb)] {
                    let mut last = u32::MAX;
                    for e in &entries[..len as usize] {
                        let gid = base[e.p.body as usize] + e.p.particle;
                        if gid != last {
                            particles.push((gid, ci));
                            last = gid;
                        }
                    }
                }
                if let Some(r) = c.rigid {
                    rigids.push((r.body, ci));
                }
            }
        }
        let owners = self.deform_positions.len();
        self.soft_particle_csr.rebuild(owners, &particles);
        self.soft_rigid_csr.rebuild(self.bodies.len(), &rigids);
    }
}

/// Particle-particle contacts within the summed contact radii.
// qual:allow(iosp) reason: "grid query, exact distance filter and contact record are one narrowphase step"
fn generate_particle_pairs(
    flat: &[FlatParticle],
    adjacent: &FxHashSet<(u32, u32)>,
    grid: &CellGrid,
    max_radius: f32,
    out: &mut Vec<SoftContact>,
) {
    let mut candidates: Vec<u32> = Vec::new();
    for (i, pi) in flat.iter().enumerate() {
        if pi.radius <= 0.0 || !pi.pos.is_finite() {
            continue;
        }
        let reach = pi.radius + max_radius + CONTACT_MARGIN;
        candidates.clear();
        grid.query(
            pi.pos - Vec3::splat(reach),
            pi.pos + Vec3::splat(reach),
            &mut candidates,
        );
        candidates.sort_unstable();
        candidates.dedup();
        for &j in &candidates {
            let j = j as usize;
            if j <= i {
                continue;
            }
            let pj = flat[j];
            let target = pi.radius + pj.radius;
            let d = pi.pos - pj.pos;
            let dist = d.length();
            if !within(dist, target + CONTACT_MARGIN) {
                continue;
            }
            if adjacent.contains(&flat_pair(i as u32, j as u32)) {
                continue;
            }
            let n = if dist > NEAR_ZERO { d / dist } else { Vec3::X };
            let mu = [pi.friction.max(pj.friction); 2];
            out.push(
                SoftContact::new(ContactKey::ParticlePair(pi.r, pj.r), n, target, mu)
                    .with_a(&[(pi.r, 1.0)])
                    .with_b(&[(pj.r, 1.0)])
                    .with_gap(dist - target),
            );
        }
    }
}
