//! Particle contacts for deformable bodies in the AVBD engine (issue #349).
//!
//! # Scope
//!
//! Self-collision of a deformable body (particle-particle, vertex-triangle,
//! edge-edge) and contacts between deformable particles and rigid bodies,
//! solved as AVBD rows inside the same iteration loop as the rigid sweep: a
//! push-only normal row with a warm-started multiplier and a ramped penalty,
//! plus two Coulomb friction rows on a tangent frame derived from the contact
//! normal.
//!
//! # Generation
//!
//! Once per step, after the inertial prediction, a uniform spatial hash over
//! the flat particle roster finds near pairs; surface triangles and edges are
//! hashed the same way ([`detect`]). The narrowphase keeps particle-particle
//! pairs within the summed contact radii, vertex-triangle pairs within the
//! vertex radius of a triangle, edge-edge pairs within the summed edge radii
//! and particle-rigid pairs within the particle radius of the rigid shape
//! (through [`shape_distance`](ornis_physics_core::distance::shape_distance)). Pairs that
//! share an element (topological neighbours) are filtered out: the elastic
//! row owns their distance, exactly like the XPBD self-collision pass skips
//! constraint-linked particles.
//!
//! # Solve
//!
//! Each contact is one row group over weighted particle participants (a
//! triangle side is a barycentric combination) and at most one rigid body.
//! The particle block sweep stamps the rows of its own particles into the
//! 3x3 block; [`AvbdEngine::solve_body`] stamps the rigid side with the
//! existing 6x6 row machinery. The dual pass ([`solve`]) updates
//! `lambda`/penalty like the rigid pair dual, so contacts warm-start across
//! steps through a stable topology key. Contacts are generated in a
//! canonical key order and solved in that order: the CPU sweep is
//! deterministic Gauss-Seidel, and the element/contact cliques the GPU path
//! colours (#350) are not needed here.
//!
//! # Support matrix
//!
//! - Self-collision: particle-particle, vertex-triangle and edge-edge over
//!   the collision faces (cloth surface, tet boundary faces) with friction.
//! - Particle-rigid: sphere-vs-shape through `shape_distance` with friction;
//!   the particle side stamps the 3x3 block, the rigid side the 6x6 row.
//!   `generate_particle_rigid` emits only a unit-weight single-particle
//!   contact. Weighted vertex–triangle / edge–edge sides against a rigid
//!   endpoint are solved when present, but the production narrowphase does
//!   not generate them yet (follow-up of #349 / #350 after #629).
//! - Not yet: edge-edge against rigid meshes, attachment joints, CCD, and
//!   the DAT step-truncation guarantee (C5a/C5b). Contacts are
//!   penalty/dual rows, so non-penetration is enforced to solver tolerance,
//!   not guaranteed by construction; `ITERS = 10` at `dt = 1/60` is the
//!   measured regime.
//! - Deterministic: canonical contact order, warm start by topology key, no
//!   atomics or threading in the soft sweep.

mod detect;
mod geometry;
mod rigid;
mod solve;
mod surfaces;

#[cfg(test)]
mod tests;

use glam::Vec3;

use super::DeformableBody;
use crate::rows::{outer, row_live};
use crate::{AvbdEngine, DT_STEP, PENALTY_INIT};
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::constants::NEAR_ZERO;
use ornis_physics_core::math::tangent_basis;

/// Maximum weighted particles on one contact side (a triangle).
pub(super) const MAX_SIDE: usize = 3;
/// Extra search distance beyond the interaction distance (m), mirroring the
/// rigid pair creation margin.
pub(super) const CONTACT_MARGIN: f32 = 0.01;

/// A particle inside the deformable registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct ParticleRef {
    /// Index into [`AvbdEngine`]'s deformable registry.
    pub(super) body: u32,
    /// Particle index inside that body.
    pub(super) particle: u32,
}

/// One weighted particle participant of a contact row.
#[derive(Clone, Copy, Debug)]
pub(super) struct WeightedParticle {
    /// Which particle.
    pub(super) p: ParticleRef,
    /// Row weight (barycentric coordinate, edge parameter or 1).
    pub(super) w: f32,
}

impl WeightedParticle {
    /// Zero-weight placeholder for the fixed-size side arrays.
    const EMPTY: Self = Self {
        p: ParticleRef {
            body: 0,
            particle: 0,
        },
        w: 0.0,
    };
}

/// Rigid endpoint of a particle-rigid contact: the body plus the material
/// anchor in body-local space (frozen at detection, like pair anchors).
#[derive(Clone, Copy, Debug)]
pub(super) struct RigidEnd {
    /// Index into the engine's rigid body table.
    pub(super) body: u32,
    /// Contact point in the body's local frame.
    pub(super) anchor: Vec3,
}

/// Stable identity of one contact across steps (the warm-start key).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum ContactKey {
    /// Two particles.
    ParticlePair(ParticleRef, ParticleRef),
    /// A particle against a triangle (triangle refs sorted).
    VertexTriangle(ParticleRef, [ParticleRef; MAX_SIDE]),
    /// Two edges, each sorted, the edges sorted against each other.
    EdgeEdge([ParticleRef; 2], [ParticleRef; 2]),
    /// A particle against a rigid body index.
    ParticleRigid(ParticleRef, u32),
}

/// One particle of the flat roster with the data generation needs.
#[derive(Clone, Copy)]
pub(super) struct FlatParticle {
    /// Registry reference.
    pub(super) r: ParticleRef,
    /// Current position.
    pub(super) pos: Vec3,
    /// Contact radius (0 disables contacts for this particle).
    pub(super) radius: f32,
    /// Friction coefficient of the owning body.
    pub(super) friction: f32,
}

/// One deformable contact: two weighted particle sides and/or one rigid
/// body, one normal frame and the AVBD dual state.
#[derive(Clone, Debug)]
pub(crate) struct SoftContact {
    /// Warm-start identity.
    pub(super) key: ContactKey,
    /// Side A (moves along `+n` when the normal force pushes).
    pub(super) a: [WeightedParticle; MAX_SIDE],
    /// Number of live entries in [`Self::a`].
    pub(super) na: u8,
    /// Side B.
    pub(super) b: [WeightedParticle; MAX_SIDE],
    /// Number of live entries in [`Self::b`].
    pub(super) nb: u8,
    /// Rigid endpoint replacing side B when present.
    pub(super) rigid: Option<RigidEnd>,
    /// Unit contact normal, from side B toward side A.
    pub(super) n: Vec3,
    /// Interaction distance (summed radii; the rigid distance carries its own).
    target: f32,
    /// Coulomb coefficients along the two frame tangents.
    pub(super) mu: [f32; 2],
    /// Normal + two tangential multipliers.
    pub(super) lam: [f32; 3],
    /// Per-axis penalties (same discipline as the rigid pair point).
    pub(super) pen: [f32; 3],
    /// Last measured normal residual (diagnostics and test evidence).
    pub(super) gap: f32,
    /// Step-start normal residual `n.(pa0-pb0) - target` (positive when
    /// separated). The primal and dual use the AVBD Taylor form around it.
    c0: f32,
    /// The contact was already touching at the step start (`c0 <= 0`): it
    /// runs the AVBD dual ramp. A contact born separated is an impact and
    /// runs the one-step damper instead (rigid pair rule).
    pub(super) touching: bool,
    /// Damper stiffness `2 m_red / h^2` for a separated impact, from the
    /// participant inverse masses; `0` when both sides are pinned.
    pub(super) damper_pen: f32,
}

impl SoftContact {
    /// Contact with an empty participant set and fresh dual state.
    fn new(key: ContactKey, n: Vec3, target: f32, mu: [f32; 2]) -> Self {
        Self {
            key,
            a: [WeightedParticle::EMPTY; MAX_SIDE],
            na: 0,
            b: [WeightedParticle::EMPTY; MAX_SIDE],
            nb: 0,
            rigid: None,
            n,
            target,
            mu,
            lam: [0.0; 3],
            pen: [PENALTY_INIT; 3],
            gap: 0.0,
            c0: 0.0,
            touching: true,
            damper_pen: 0.0,
        }
    }

    /// Fill side A.
    fn with_a(mut self, entries: &[(ParticleRef, f32)]) -> Self {
        Self::fill(&mut self.a, &mut self.na, entries);
        self
    }

    /// Fill side B.
    fn with_b(mut self, entries: &[(ParticleRef, f32)]) -> Self {
        Self::fill(&mut self.b, &mut self.nb, entries);
        self
    }

    /// Put a rigid body on side B.
    fn with_rigid(mut self, body: u32, anchor: Vec3) -> Self {
        self.rigid = Some(RigidEnd { body, anchor });
        self
    }

    /// Test-only weighted particle side A against a rigid endpoint on side B
    /// (#629): `(deformable_body, particle, weight)` triples, a collision-free
    /// sentinel key and production builders for everything else.
    #[cfg(test)]
    #[cfg(feature = "gpu")]
    // qual:allow(srp, max_parameters=7) reason: "test contact record mirrors production fields plus the deterministic warm-start key"
    fn weighted_rigid_test(
        key_id: u32,
        a: &[(u32, u32, f32)],
        rigid_body: u32,
        anchor: Vec3,
        n: Vec3,
        target: f32,
        mu: [f32; 2],
    ) -> Self {
        let entries: Vec<(ParticleRef, f32)> = a
            .iter()
            .map(|&(body, particle, w)| (ParticleRef { body, particle }, w))
            .collect();
        Self::new(
            ContactKey::ParticleRigid(
                ParticleRef {
                    body: u32::MAX,
                    particle: key_id,
                },
                rigid_body,
            ),
            n,
            target,
            mu,
        )
        .with_a(&entries)
        .with_rigid(rigid_body, anchor)
    }

    /// Record the normal residual measured at creation (dedupe order).
    fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Step-start normal residual `c0` stored at generation (positive when
    /// separated, the AVBD Taylor point of the primal and dual).
    ///
    /// Read by the GPU projection: it encodes `c0` into the packed signed gap.
    #[cfg(feature = "gpu")]
    pub(super) fn taylor_c0(&self) -> f32 {
        self.c0
    }

    /// Copy up to [`MAX_SIDE`] weighted entries into a side array.
    fn fill(
        slots: &mut [WeightedParticle; MAX_SIDE],
        len: &mut u8,
        entries: &[(ParticleRef, f32)],
    ) {
        for (slot, &(p, w)) in slots.iter_mut().zip(entries) {
            *slot = WeightedParticle { p, w };
        }
        *len = entries.len().min(MAX_SIDE) as u8;
    }

    /// Weighted world point of one side.
    fn side_point(entries: &[WeightedParticle], pos: &mut impl FnMut(ParticleRef) -> Vec3) -> Vec3 {
        entries
            .iter()
            .fold(Vec3::ZERO, |acc, e| acc + pos(e.p) * e.w)
    }

    /// Normal residual at the step start (pre-step particle positions and
    /// rigid baselines): `c0` of the AVBD Taylor form.
    // qual:allow(iosp) reason: "material point of both sides at the step start: one weighted sum per side around the rigid branch"
    fn step_start_gap(
        &self,
        deformables: &[DeformableBody],
        pos0: &[Vec3],
        rot0: &[glam::Quat],
    ) -> f32 {
        let mut pos =
            |p: ParticleRef| deformables[p.body as usize].prev_positions[p.particle as usize];
        let pa = Self::side_point(&self.a[..self.na as usize], &mut pos);
        let pb = match self.rigid {
            Some(r) => pos0[r.body as usize] + rot0[r.body as usize] * r.anchor,
            None => Self::side_point(&self.b[..self.nb as usize], &mut pos),
        };
        self.n.dot(pa - pb) - self.target
    }

    /// Damper stiffness for a separated impact: `2 m_red / h^2`, the exact
    /// one-step stopping force of the reduced mass along the normal.
    fn damper_penalty(&self, deformables: &[DeformableBody], bodies: &[RigidBody]) -> f32 {
        let mut w = 0.0f32;
        for (entries, len) in [(&self.a, self.na), (&self.b, self.nb)] {
            for e in &entries[..len as usize] {
                w += e.w * e.w * deformables[e.p.body as usize].inv_masses[e.p.particle as usize];
            }
        }
        if let Some(r) = self.rigid {
            let body = &bodies[r.body as usize];
            w += rigid_inverse_mass(body, self.n, body.orientation * r.anchor);
        }
        if w > NEAR_ZERO {
            2.0 / (w * DT_STEP * DT_STEP)
        } else {
            0.0
        }
    }

    /// Normal and tangential residuals `(cn, ct1, ct2)` at the current
    /// state, in the AVBD Taylor form around the step start.
    ///
    /// `pos`/`pos0` are particle positions now and at step start; `rigid`
    /// returns the world contact point now and at step start.
    pub(super) fn residuals(
        &self,
        mut pos: impl FnMut(ParticleRef) -> Vec3,
        mut pos0: impl FnMut(ParticleRef) -> Vec3,
        mut rigid: impl FnMut(u32) -> (Vec3, Vec3),
    ) -> (f32, f32, f32) {
        let mut da = Vec3::ZERO;
        for e in &self.a[..self.na as usize] {
            da += (pos(e.p) - pos0(e.p)) * e.w;
        }
        let mut db = Vec3::ZERO;
        match self.rigid {
            Some(r) => {
                let (now, start) = rigid(r.body);
                db = now - start;
            }
            None => {
                for e in &self.b[..self.nb as usize] {
                    db += (pos(e.p) - pos0(e.p)) * e.w;
                }
            }
        }
        let d = da - db;
        let (t1, t2) = contact_tangents(self.n);
        let cn = if self.touching {
            self.c0 * (1.0 - crate::ALPHA) + self.n.dot(d)
        } else {
            self.n.dot(d)
        };
        (cn, t1.dot(d), t2.dot(d))
    }
}

impl AvbdEngine {
    /// Diagnostic penetration summary of the current soft contacts: how many
    /// have a negative normal gap and the deepest `|gap|` (m).
    ///
    /// Read after a completed step: the CPU dual writes `gap` as it commits,
    /// the device path refreshes it from the solved poses. Never a solver
    /// input.
    #[cfg(feature = "gpu")]
    pub fn soft_penetration_stats(&self) -> (usize, f32) {
        self.soft_contacts
            .iter()
            .filter(|contact| contact.gap < -PENETRATION_TOL)
            .fold((0, 0.0), |(count, deepest), contact| {
                (count + 1, deepest.max(-contact.gap))
            })
    }
}

/// Normal gap below which a soft contact counts as penetrating (m).
#[cfg(feature = "gpu")]
const PENETRATION_TOL: f32 = 1e-4;

/// Orthonormal tangent frame of a contact normal.
fn contact_tangents(n: Vec3) -> (Vec3, Vec3) {
    let t1 = tangent_basis(n).0;
    (t1, t1.cross(n))
}

/// Body-indexed CSR over contact slots (particle or rigid owner).
#[derive(Clone, Debug, Default)]
pub(crate) struct ContactCsr {
    /// `offsets[o]..offsets[o + 1]` slices [`Self::indices`] for owner `o`.
    offsets: Vec<u32>,
    /// Contact indices grouped by owner, ascending inside an owner.
    indices: Vec<u32>,
}

impl ContactCsr {
    /// Counting-sort `(owner, contact)` entries. Entries are expected in
    /// ascending contact order, which keeps each owner's slice ascending.
    fn rebuild(&mut self, owners: usize, entries: &[(u32, u32)]) {
        self.offsets.clear();
        self.offsets.resize(owners + 1, 0);
        for &(owner, _) in entries {
            if let Some(slot) = self.offsets.get_mut(owner as usize + 1) {
                *slot += 1;
            }
        }
        for i in 0..owners {
            self.offsets[i + 1] += self.offsets[i];
        }
        self.indices.clear();
        self.indices.resize(entries.len(), 0);
        let mut cursor = self.offsets.clone();
        for &(owner, contact) in entries {
            let slot = &mut cursor[owner as usize];
            self.indices[*slot as usize] = contact;
            *slot += 1;
        }
    }

    /// Contact slots of `owner`.
    fn range(&self, owner: usize) -> &[u32] {
        let Some(&start) = self.offsets.get(owner) else {
            return &[];
        };
        let end = self.offsets.get(owner + 1).copied().unwrap_or(start);
        &self.indices[start as usize..end as usize]
    }
}

/// Read-only contact context for one deformable body's particle sweep.
///
/// Positions of the body being solved come from its live array; positions of
/// other bodies come from the flat per-iteration snapshot (Gauss-Seidel
/// across bodies, exact inside one body).
pub(crate) struct SoftContactView<'a> {
    /// All live contacts.
    pub(super) contacts: &'a [SoftContact],
    /// Particle -> contact CSR over the flat roster.
    pub(super) csr: &'a ContactCsr,
    /// Body being swept.
    pub(super) body: usize,
    /// Flat snapshot of all particle positions.
    pub(super) positions: &'a [Vec3],
    /// Flat snapshot of all particle step-start positions.
    pub(super) prev: &'a [Vec3],
    /// Flat base of each deformable body.
    pub(super) base: &'a [u32],
    /// Rigid bodies (read-only during the particle sweep).
    pub(super) rigid: &'a [RigidBody],
    /// Rigid step-start positions.
    pub(super) pos0: &'a [Vec3],
    /// Rigid step-start orientations.
    pub(super) rot0: &'a [glam::Quat],
}

impl SoftContactView<'_> {
    /// World position of a participant at the current sweep state.
    fn position(&self, p: ParticleRef, live: &[Vec3]) -> Vec3 {
        if p.body as usize == self.body {
            live.get(p.particle as usize).copied().unwrap_or(Vec3::ZERO)
        } else {
            let flat = self.base[p.body as usize] as usize + p.particle as usize;
            self.positions.get(flat).copied().unwrap_or(Vec3::ZERO)
        }
    }

    /// Step-start position of a participant (snapshot; constant per step).
    fn start_position(&self, p: ParticleRef) -> Vec3 {
        let flat = self.base[p.body as usize] as usize + p.particle as usize;
        self.prev.get(flat).copied().unwrap_or(Vec3::ZERO)
    }

    /// Stamp every contact row that names particle `v` into its 3x3 block.
    // qual:allow(dry, boilerplate) reason: "ParticleRow is a throwaway row tuple: the damper and the cone rows differ in three fields, a shared base keeps the weight/sign pair written once"
    pub(super) fn stamp_particle(
        &self,
        v: usize,
        live: &[Vec3],
        hess: &mut [[f32; 3]; 3],
        grad: &mut Vec3,
    ) {
        let flat = self.base[self.body] as usize + v;
        for &ci in self.csr.range(flat) {
            let c = &self.contacts[ci as usize];
            let anchor = c.rigid.map(|r| r.anchor).unwrap_or(Vec3::ZERO);
            let (cn, ct1, ct2) = c.residuals(
                |p| self.position(p, live),
                |p| self.start_position(p),
                |id| {
                    let b = &self.rigid[id as usize];
                    (
                        b.position + b.orientation * anchor,
                        self.pos0[id as usize] + self.rot0[id as usize] * anchor,
                    )
                },
            );
            let (weight, sign) = match participant(&c.a, c.na, self.body, v).map(|w| (w, 1.0f32)) {
                Some(found) => found,
                None => match participant(&c.b, c.nb, self.body, v) {
                    Some(w) => (w, -1.0f32),
                    None => continue,
                },
            };
            if !c.touching {
                // Impact damper: one-step stopping force, no friction, no
                // dual memory (the rigid pair separated-damper rule).
                let pen = c.damper_pen;
                let f = (pen * cn).min(0.0);
                if pen > 0.0 && f != 0.0 {
                    let row = ParticleRow {
                        axis: c.n,
                        pen,
                        force: f,
                        weight,
                        sign,
                    };
                    stamp_particle_row(hess, grad, row);
                }
                continue;
            }
            let f = AvbdEngine::contact_force(cn, c.pen, c.lam, [ct1, ct2], c.mu);
            let (t1, t2) = contact_tangents(c.n);
            // Active-set rows: a warm force keeps acting at zero or positive
            // residual (row_live), exactly like the rigid pair rows.
            let base = ParticleRow {
                axis: Vec3::ZERO,
                pen: 0.0,
                force: 0.0,
                weight,
                sign,
            };
            for (axis, pen, force, cv) in [
                (c.n, c.pen[0], f[0], cn),
                (t1, c.pen[1], f[1], ct1),
                (t2, c.pen[2], f[2], ct2),
            ] {
                if row_live(cv, force) {
                    let row = ParticleRow {
                        axis,
                        pen,
                        force,
                        ..base
                    };
                    stamp_particle_row(hess, grad, row);
                }
            }
        }
    }
}

/// Weight of particle `v` of `body` on one contact side, if it participates.
fn participant(side: &[WeightedParticle], len: u8, body: usize, v: usize) -> Option<f32> {
    side[..len as usize]
        .iter()
        .find(|e| e.p.body as usize == body && e.p.particle as usize == v)
        .map(|e| e.w)
}

/// Inverse effective mass of a rigid body along `n` at lever `r`:
/// `inv_m + n . ((I^-1 (r x n)) x r)`; static and kinematic bodies are
/// infinitely heavy (0).
fn rigid_inverse_mass(body: &RigidBody, n: Vec3, r: Vec3) -> f32 {
    if body.body_type != ornis_physics_core::body::BodyType::Dynamic {
        return 0.0;
    }
    let diag = body.inertia;
    let iw = crate::rows::world_inertia(diag, body.orientation);
    let iw_inv = crate::rows::inverse_symmetric(iw, diag);
    let torque = r.cross(n);
    body.inv_mass + n.dot(crate::rows::mat3_vec(iw_inv, torque).cross(r))
}

/// One weighted particle-side row: axis, penalty, force and the
/// participant's weight/sign.
struct ParticleRow {
    axis: Vec3,
    pen: f32,
    force: f32,
    weight: f32,
    sign: f32,
}

/// Stamp one weighted particle-side row into a 3x3 block: PSD normal term
/// plus the gradient along the row axis.
fn stamp_particle_row(hess: &mut [[f32; 3]; 3], grad: &mut Vec3, row: ParticleRow) {
    let o = outer(row.axis, row.axis);
    for (i, hrow) in hess.iter_mut().enumerate() {
        for (j, slot) in hrow.iter_mut().enumerate() {
            *slot += row.pen * row.weight * row.weight * o[i][j];
        }
    }
    *grad += row.axis * (row.force * row.weight * row.sign);
}
