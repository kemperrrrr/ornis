//! Deformable bodies for the AVBD engine (issue #348): 3-DOF particles with
//! FEM elastic elements solved by vertex block descent (VBD) in the same
//! iteration loop as the rigid AVBD sweep.
//!
//! # Representation
//!
//! A [`DeformableBody`] is a flat particle array (position, BDF1 baseline,
//! velocity, inertial target, inverse mass) plus elements referencing
//! particles by index. `inv_mass == 0` pins a particle: the block solve skips
//! it and it is never integrated, so the pin is exact (a hard constraint
//! without an ALM row). Pins are per-particle, not per-body, so one body can
//! mix free and anchored vertices.
//!
//! # Elements
//!
//! - **Cloth membrane** (StVK): per triangle, the 2x3 deformation gradient
//!   `F = Ds * Dm^-1`; Green strain `E = (F^T F - I)/2`; energy
//!   `rest_area * (mu ||E||_F^2 + lambda/2 tr(E)^2)`. The per-vertex block
//!   uses the exact gradient and the material tangent
//!   `S = 2 mu E + lambda tr(E) I` clamped to PSD (StVK's full element
//!   Hessian is indefinite under compression; VBD needs a PSD block).
//! - **Bending**: one dihedral-angle hinge per interior edge (pair of
//!   adjacent triangles), energy `k/2 (theta - theta0)^2`. The angle gradient
//!   is analytic (`theta = atan2(S, C)` over the face normals); the block is
//!   the Gauss-Newton `k g g^T`, PSD without eigenvalue work. Newton's
//!   `edge_ke`/`edge_kd` is the same model; the VBD paper leaves the concrete
//!   bending formula open, so this is the chosen, documented one. The exact
//!   angle Hessian is not assembled: at bending stiffness far above the
//!   vertex mass scale the GN step can slowly gain energy (measured: k = 1
//!   N m/rad at 0.1 m spacing and 0.02 kg particles over hundreds of steps),
//!   so the validated range is the physical cloth range (k = 1e-3 settles
//!   cleanly). The exact angle Hessian is a candidate follow-up.
//! - **Distance (edge)**: one row `C = |x1 - x0| - rest` per pair of
//!   particles, solved as a primal penalty row with fixed `stiffness`. M1 is
//!   primal-only: the packed record reserves its `lam`/`pen` slots and writes
//!   `pen = stiffness`, `lam = 0`; element duals are a #348 design decision
//!   (a fixed-penalty ALM update measured unstable on an underdamped chain).
//!   The gradient and Gauss-Newton block are the shared
//!   `ornis_gpu_avbd::edge_vertex_terms`, the exact function the device
//!   kernel calls.
//! - **Volume**: Neo-Hookean tets,
//!   `Psi = mu/2 (I_C - 3) - mu ln J + lambda/2 (J - 1)^2`. The deviatoric log
//!   term keeps the rest state stress-free and the energy rotation-invariant;
//!   the volumetric term is the VBD quadratic penalty (no log in the volume
//!   term). `det F` is clamped for inversion handling (inversion-free
//!   formulations are a measured option from `avbd-deform-2`), and the exact
//!   per-vertex block is projected to PSD. The gradient, block and energy are
//!   the shared `ornis_gpu_avbd` tet math the device kernel runs.
//!
//! # Solver
//!
//! One reverse-index Gauss-Seidel sweep per AVBD iteration (inside
//! [`AvbdEngine::step_inner`](super::AvbdEngine)): each free particle solves
//! its 3x3 block `(m/h^2 I + sum_e H_e + c/h I) dx = -g`, with the inertial
//! term and element rows evaluated at the live positions. Pinned particles
//! are skipped. Mass-proportional (Rayleigh) damping `c` enters both the
//! block (`c/h`) and the gradient (`c/h (x - x0)`). Velocities are BDF1 from
//! the solved positions.
//!
//! Elastic elements are primal rows; contact rows carry AVBD duals
//! (`lambda`/penalty, warm-started by topology key) and are solved in the
//! same sweep (#349): particle-particle, vertex-triangle, edge-edge and
//! particle-rigid with friction. Attachment joints between a particle and a
//! rigid body are still absent (S4). Sleep is an `Engine`-level concern (S6).
//! Membrane, bending, tet and distance rows run on the GPU device path since
//! #350 M3; weighted self-collision sides (vertex-triangle, edge-edge) and the
//! particle-rigid coupling rows since M4; mass-proportional damping since #628.
//! The CPU sweep stays authoritative and is what a declined scene falls back
//! to.

mod api;
mod bend;
mod builder;
mod contact;
mod edge;
mod element;
#[cfg(feature = "gpu")]
mod gpu;
mod math;
mod membrane;
mod strand;
mod tet;

#[cfg(test)]
mod tests;

pub(crate) use self::contact::{ContactCsr, SoftContact};

use glam::Vec3;

use self::contact::SoftContactView;
use self::element::Element;
use super::rows::{inverse_symmetric, mat3_vec};

pub use builder::{ClothDesc, TetDesc};
pub use strand::StrandDesc;

/// Cartesian axes per particle block (3 translational DOF).
const AXES: usize = 3;
/// Vertices of a cloth membrane triangle.
const TRI_VERTS: usize = 3;
/// Vertices of a tetrahedron (and of a bending hinge).
const TET_VERTS: usize = 4;
/// Half factor (midpoints, symmetric split).
const HALF: f32 = 0.5;
/// Determinant/length below which a rest element is degenerate.
const DEGENERATE: f32 = 1e-12;

/// Handle of a deformable body inside an [`AvbdEngine`](super::AvbdEngine).
///
/// Deformables live in their own dense registry, parallel to (and independent
/// of) the rigid [`BodyHandle`](ornis_physics_core::body::BodyHandle) table. Removing a
/// body swaps the last one into its slot, exactly like rigid handles, so only
/// the removed and moved handles change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeformHandle(u32);

impl DeformHandle {
    /// Dense index in the engine's deformable registry.
    pub fn index(self) -> usize {
        self.0 as usize
    }

    /// Handle for a dense registry index.
    pub(crate) fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
}

/// A deformable body: particles plus FEM elastic elements.
///
/// Built by [`DeformableBody::cloth_grid`] or [`DeformableBody::tet_cube`],
/// registered on an [`AvbdEngine`](super::AvbdEngine) with
/// [`AvbdEngine::add_deformable`](super::AvbdEngine::add_deformable).
#[derive(Clone, Debug)]
pub struct DeformableBody {
    /// Live positions (solved state).
    positions: Vec<Vec3>,
    /// Step-start positions (BDF1 velocity baseline).
    prev_positions: Vec<Vec3>,
    /// Particle velocities (m/s).
    velocities: Vec<Vec3>,
    /// Inertial target `x0 + h v + h^2 g` (block-descent reference).
    inertial: Vec<Vec3>,
    /// `1/m`; `0` pins the particle.
    inv_masses: Vec<f32>,
    /// Elastic elements (membrane, bending, tet, edge).
    elements: Vec<Element>,
    /// Particle -> element CSR values, grouped by particle.
    element_indices: Vec<u32>,
    /// CSR offsets: particle `v` owns
    /// `element_indices[element_offsets[v]..element_offsets[v + 1]]`.
    element_offsets: Vec<u32>,
    /// Element topology changed since the last CSR rebuild; the sweep
    /// rebuilds lazily (builders finalize eagerly).
    topology_dirty: bool,
    /// Render-only cloth triangles (CCW from +Z); drives bending adjacency
    /// too, so it is the body's surface topology, not just an upload list.
    surface: Vec<[u32; TRI_VERTS]>,
    /// Collision faces: the cloth surface, or the boundary faces of a tet
    /// mesh. Two-sided; orientation is only inherited, never trusted.
    faces: Vec<[u32; TRI_VERTS]>,
    /// Contact sphere radius per particle (m, `0` disables contacts for this
    /// body). Builders derive a default from the element size; the XPBD soft
    /// path uses the same idea in `SoftBody::contact_radius`.
    pub contact_radius: f32,
    /// Coulomb friction coefficient of this body's contacts.
    pub friction: f32,
    /// Mass-proportional damping rate (1/s, `0` = undamped). Enters the
    /// vertex block implicitly (`c/h` on the diagonal and `c/h (x - x0)` in
    /// the gradient), so it is timestep-independent and cannot overshoot.
    pub damping: f32,
}

impl DeformableBody {
    /// Empty body (no particles, no elements).
    pub(super) fn empty() -> Self {
        Self {
            positions: Vec::new(),
            prev_positions: Vec::new(),
            velocities: Vec::new(),
            inertial: Vec::new(),
            inv_masses: Vec::new(),
            elements: Vec::new(),
            element_indices: Vec::new(),
            element_offsets: Vec::new(),
            topology_dirty: false,
            surface: Vec::new(),
            faces: Vec::new(),
            contact_radius: 0.0,
            friction: 0.0,
            damping: 0.0,
        }
    }

    /// Inertial prediction of one step: refresh the BDF1 baseline, predict
    /// free particles to `x0 + h v + h^2 g`, freeze pinned ones.
    pub(super) fn begin_step(&mut self, h: f32, gravity: Vec3) {
        for i in 0..self.positions.len() {
            self.prev_positions[i] = self.positions[i];
            if self.inv_masses[i] > 0.0 {
                self.inertial[i] = self.positions[i] + self.velocities[i] * h + gravity * (h * h);
                self.positions[i] = self.inertial[i];
            } else {
                self.velocities[i] = Vec3::ZERO;
                self.inertial[i] = self.positions[i];
            }
        }
    }

    /// One reverse-index VBD sweep: every free particle solves its 3x3 block
    /// against the live element rows.
    pub(super) fn solve_sweep(&mut self, h: f32) {
        self.solve_sweep_inner(h, None);
    }

    /// Sweep with the contact rows of this body's particles stamped into
    /// each block (see [`SoftContactView`]). Without contacts this is the
    /// plain element sweep, bit-identically.
    pub(super) fn solve_sweep_with_contacts(&mut self, h: f32, contacts: &SoftContactView<'_>) {
        self.solve_sweep_inner(h, Some(contacts));
    }

    /// Shared sweep body: element terms plus optional contact rows.
    fn solve_sweep_inner(&mut self, h: f32, contacts: Option<&SoftContactView<'_>>) {
        if self.topology_dirty {
            self.rebuild_element_csr();
        }
        let inv_h2 = 1.0 / (h * h);
        let damp_over_h = ornis_gpu_avbd::particle_damping_over_h(self.damping, h);
        for v in (0..self.positions.len()).rev() {
            let inv_mass = self.inv_masses[v];
            if inv_mass <= 0.0 {
                continue;
            }
            let mass_over_h2 = inv_h2 / inv_mass;
            let (mut hess, mut grad) = self.vertex_terms(v);
            if let Some(view) = contacts {
                view.stamp_particle(v, &self.positions, &mut hess, &mut grad);
            }
            for (i, row) in hess.iter_mut().enumerate() {
                row[i] += mass_over_h2 + damp_over_h;
            }
            grad += (self.positions[v] - self.inertial[v]) * mass_over_h2
                + (self.positions[v] - self.prev_positions[v]) * damp_over_h;
            let diag = Vec3::new(hess[0][0], hess[1][1], hess[2][2]);
            let inv = inverse_symmetric(hess, diag);
            self.positions[v] += mat3_vec(inv, -grad);
        }
    }

    /// BDF1 velocity update from the solved positions.
    pub(super) fn end_step(&mut self, h: f32) {
        for i in 0..self.positions.len() {
            if self.inv_masses[i] > 0.0 {
                self.velocities[i] = (self.positions[i] - self.prev_positions[i]) / h;
            }
        }
    }

    /// Summed element gradient and Hessian block for particle `v` (no
    /// inertial or damping terms) -- the shared core of the sweep and the
    /// finite-difference correctness tests.
    fn vertex_terms(&self, v: usize) -> ([[f32; AXES]; AXES], Vec3) {
        let mut hess = [[0.0f32; AXES]; AXES];
        let mut grad = Vec3::ZERO;
        let start = self.element_offsets[v] as usize;
        let end = self.element_offsets[v + 1] as usize;
        for &ei in &self.element_indices[start..end] {
            let ei = ei as usize;
            let local = self.elements[ei].local_index(v);
            let (block, g) = self.elements[ei].vertex_terms(&self.positions, local);
            for (i, row) in hess.iter_mut().enumerate() {
                for (j, slot) in row.iter_mut().enumerate() {
                    *slot += block[i][j];
                }
            }
            grad += g;
        }
        (hess, grad)
    }

    /// Rebuild the particle -> element CSR from the element list.
    ///
    /// Runs once after construction (and lazily on the first sweep after a
    /// manual element append); the CSR is the GPU-facing fixed payload
    /// `(start, count)` per particle, not a per-particle `Vec`.
    fn rebuild_element_csr(&mut self) {
        let n = self.positions.len();
        let mut offsets = vec![0u32; n + 1];
        for element in &self.elements {
            for &v in element.vertices() {
                offsets[v as usize + 1] += 1;
            }
        }
        for i in 0..n {
            offsets[i + 1] += offsets[i];
        }
        let mut cursor = offsets.clone();
        let mut indices = vec![0u32; offsets[n] as usize];
        for (ei, element) in self.elements.iter().enumerate() {
            for &v in element.vertices() {
                let slot = &mut cursor[v as usize];
                indices[*slot as usize] = ei as u32;
                *slot += 1;
            }
        }
        self.element_offsets = offsets;
        self.element_indices = indices;
        self.topology_dirty = false;
    }
}

#[cfg(test)]
#[cfg(feature = "gpu")]
mod weighted_rigid_fixture {
    use super::{ClothDesc, DeformableBody, TetDesc};

    /// Shared test fixture for #629: two weighted triangles (`na = 3`, weights
    /// summing to 1) in sustained touching contact with rigid bodies (index 0
    /// sphere on a two-edge-pinned horizontal membrane, index 1 box against a tet
    /// face) through off-centre material anchors. Gravity holds both contacts in
    /// compression so normal multipliers and off-centre rigid torque stay non-zero.
    /// Narrowphase contact radii are zeroed so only these two soft contacts run.
    fn weighted_rigid_test_body(
        center: glam::Vec3,
        box_body: bool,
        dynamic: bool,
    ) -> ornis_physics_core::body::RigidBody {
        let mut body = if box_body {
            ornis_physics_core::body::RigidBody::new_box(center, glam::Vec3::splat(0.09), 1.2)
        } else {
            ornis_physics_core::body::RigidBody::new_sphere(center, 0.09, 1.5)
        };
        body.orientation = glam::Quat::from_rotation_y(0.4) * glam::Quat::from_rotation_z(0.3);
        body.friction = 0.6;
        if dynamic {
            body.angular_velocity = glam::Vec3::new(0.2, 0.25, -0.1);
        } else {
            body.body_type = ornis_physics_core::body::BodyType::Static;
            body.inv_mass = 0.0;
        }
        body
    }

    impl crate::AvbdEngine {
        /// Build the weighted rigid-endpoint scene; `mu` sets contact friction.
        #[doc(hidden)]
        pub fn weighted_rigid_test_engine(dynamic_rigid: bool, mu: [f32; 2]) -> Self {
            weighted_rigid_scene(dynamic_rigid, mu, 0.004, 0.0, 0.0)
        }

        /// Same scene as [`Self::weighted_rigid_test_engine`], with a positive
        /// step-start gap (`c0 > 0`), a closing particle velocity and an
        /// off-axis material anchor so the separated damper's rigid lever
        /// inertia is non-zero (#629). The touching fixture places
        /// `pb = pa + n·0.004`, which makes `c0` negative.
        #[doc(hidden)]
        pub fn weighted_rigid_separated_test_engine() -> Self {
            weighted_rigid_scene(true, [0.5, 0.5], -0.03, 3.0, 0.04)
        }
    }

    /// Shared builder for the touching and separated weighted-rigid fixtures.
    fn weighted_rigid_scene(
        dynamic_rigid: bool,
        mu: [f32; 2],
        gap: f32,
        approach_speed: f32,
        lever_offset: f32,
    ) -> crate::AvbdEngine {
        let mut engine = crate::AvbdEngine::new(glam::Vec3::new(0.0, -9.81, 0.0));
        let mut cloth_desc = ClothDesc::new(glam::Vec3::new(0.0, 1.4, 0.0), 5, 5);
        cloth_desc.spacing = 0.12;
        cloth_desc.bending = 0.02;
        cloth_desc.pin = ornis_physics_xpbd::soft::ClothPin::None;
        let mut cloth = DeformableBody::cloth_grid(cloth_desc);
        for r in 0..5 {
            for c in 0..5 {
                let index = r * 5 + c;
                cloth.set_position(
                    index,
                    glam::Vec3::new(c as f32 * 0.12, 1.4, r as f32 * 0.12),
                );
                if r == 0 || r == 4 {
                    cloth.pin(index);
                }
            }
        }
        cloth.contact_radius = 0.0;
        cloth.friction = 0.6;
        engine.add_deformable(cloth);
        let mut tet =
            DeformableBody::tet_cube(TetDesc::new(glam::Vec3::new(1.7, 1.1, -0.15), 0.2, 1));
        tet.contact_radius = 0.0;
        tet.friction = 0.6;
        engine.add_deformable(tet);

        let pa1 = {
            let p = |i: usize| engine.deformables[0].positions[i];
            p(11) * 0.4 + p(12) * 0.4 + p(16) * 0.2
        };
        let pa2 = {
            let p = |i: usize| engine.deformables[1].positions[i];
            p(0) * 0.3 + p(1) * 0.4 + p(2) * 0.3
        };
        let sides = [
            &[(0, 11, 0.4), (0, 12, 0.4), (0, 16, 0.2)][..],
            &[(1, 0, 0.3), (1, 1, 0.4), (1, 2, 0.3)][..],
        ];
        for (idx, (pa, n)) in [
            (pa1, glam::Vec3::new(0.15, -0.98, 0.1).normalize()),
            (pa2, glam::Vec3::new(0.2, -0.96, 0.15).normalize()),
        ]
        .into_iter()
        .enumerate()
        {
            let pb = pa + n * gap;
            let mut tangent = n.cross(glam::Vec3::Y);
            if tangent.length_squared() < 1.0e-8 {
                tangent = n.cross(glam::Vec3::X);
            }
            let center = pb - n * 0.09 + tangent.normalize() * lever_offset;
            let body = weighted_rigid_test_body(center, idx == 1, dynamic_rigid);
            let anchor = body.orientation.inverse() * (pb - center);
            let body_index = engine.bodies.len() as u32;
            ornis_physics_core::engine::PhysicsEngine::add_body(&mut engine, body);
            engine.add_weighted_rigid_test_contact(sides[idx], body_index, anchor, n, 0.0, mu);
            if approach_speed > 0.0 {
                let closing = -n * approach_speed;
                for &(body, particle, _) in sides[idx] {
                    engine.deformables[body as usize].set_velocity(particle as usize, closing);
                }
            }
        }
        engine
    }
}
