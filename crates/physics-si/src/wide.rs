//! Sequential-impulse SIMD-wide contact solver (G7).
//!
//! Models Box3D's `b3ContactConstraintWide` (bepu-inspired): up to 4
//! single-point contact constraints are packed into one batch in SoA
//! (structure-of-arrays) layout — every component is a contiguous `[f32; 4]`
//! — so the inner solver loop walks 4 contacts with cache-friendly stride-1
//! loads, and LLVM can vectorize the lane-wise arithmetic into SSE/AVX/NEON.
//!
//! The module is the target of the **P2 narrow-cache follow-up**: after the
//! incremental broadphase (P1), the per-pair SAT work it consumes is the
//! remaining ~8 ms bottleneck. A persistent `NarrowCacheEntry`/`SatCacheEntry`
//! cache is in progress; the wide path itself stays opt-in via
//! `set_wide_solver` and the GPU variant via `gpu` feature.
//!
//! # Determinism (Strong Confluence)
//!
//! Batches are formed greedily over **consecutive** single-point manifolds
//! whose body sets are **disjoint**. The global Gauss-Seidel order is
//! therefore preserved exactly: every contact is solved in its original
//! relative position in the sequence, and lanes inside one batch never share
//! a body — the simultaneous lane solve equals the sequential solve, so the
//! wide path is bit-deterministic for any thread count.
//!
//! The wide path is *not* guaranteed bit-identical to the scalar solver:
//! effective masses and inertia applications are precomputed (world-space
//! inverse inertia tensors instead of per-call quaternion rotations), which
//! may round ±1 ulp differently. Physically equivalent, deterministic, but
//! numerically a distinct variant — keep the scalar path
//! (`set_wide_solver(false)`) when bit-exact reproduction of the old
//! numbers is required.

use glam::{Mat3, Vec3};

use crate::body::RigidBody;
use crate::constants::{DEGENERATE_LEN2, FRICTION_IMPULSE_DUST, MIN_EFFECTIVE_MASS};
use crate::engine::{Manifold, ManifoldState};
use ornis_gpu_si::row::{contact_friction_clamp, contact_normal_step};

/// SIMD contact batch width (lanes per SoA pack).
const WIDE_LANES: usize = 4;
/// Body-index slots reserved while packing a batch (2 bodies × lanes).
const WIDE_BODY_SLOTS: usize = WIDE_LANES * 2;
/// Spatial axes for world-inertia matrix rows.
const SPATIAL_AXES: usize = 3;

// ---------------------------------------------------------------------------
// 4-lane SoA primitives
// ---------------------------------------------------------------------------

/// One 4-wide scalar in SoA layout: lane `l` is `.0[l]`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Fx4(pub [f32; WIDE_LANES]);

impl Fx4 {
    #[inline]
    pub fn zero() -> Self {
        Self([0.0; WIDE_LANES])
    }

    #[inline]
    pub fn lane(&self, l: usize) -> f32 {
        self.0[l]
    }

    #[inline]
    pub fn set_lane(&mut self, l: usize, v: f32) {
        self.0[l] = v;
    }
}

/// One 4-wide Vec3 in SoA layout: lane `l` is `(x[l], y[l], z[l])`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Vec3x4 {
    pub x: Fx4,
    pub y: Fx4,
    pub z: Fx4,
}

impl Vec3x4 {
    #[inline]
    pub fn zero() -> Self {
        Self {
            x: Fx4::zero(),
            y: Fx4::zero(),
            z: Fx4::zero(),
        }
    }

    #[inline]
    pub fn lane(&self, l: usize) -> Vec3 {
        Vec3::new(self.x.lane(l), self.y.lane(l), self.z.lane(l))
    }

    #[inline]
    pub fn set_lane(&mut self, l: usize, v: Vec3) {
        self.x.set_lane(l, v.x);
        self.y.set_lane(l, v.y);
        self.z.set_lane(l, v.z);
    }
}

// ---------------------------------------------------------------------------
// Wide batch
// ---------------------------------------------------------------------------

/// Batch of up to 4 single-point contact constraints with DISJOINT body
/// sets (guaranteed by `build_solver_steps`), solved in SoA lanes.
pub struct WideBatch {
    /// Active lane count (1..=[`WIDE_LANES`]); lanes >= count are masked to body 0.
    count: usize,
    /// Manifold-state index per lane, for writing accumulated impulses back.
    state_idx: [usize; WIDE_LANES],
    /// Island-local body indices per lane.
    idx_a: [usize; WIDE_LANES],
    idx_b: [usize; WIDE_LANES],

    // --- Constant per-solve geometry (precomputed at build time) ---
    n: Vec3x4,
    ra: Vec3x4,
    rb: Vec3x4,
    /// Precomputed `ra × n`, `rb × n`.
    ra_n: Vec3x4,
    rb_n: Vec3x4,
    /// Fixed tangent basis per lane (from ManifoldState).
    t1: Vec3x4,
    t2: Vec3x4,

    // --- Constant per-solve scalars ---
    inv_ma: Fx4,
    inv_mb: Fx4,
    /// 1 / effective normal mass (0 for inert lanes).
    inv_k_n: Fx4,
    /// 1 / effective friction mass per tangent axis.
    inv_k_t1: Fx4,
    inv_k_t2: Fx4,
    /// `n * inv_mass` — linear impulse application factors.
    apply_n_a: Vec3x4,
    apply_n_b: Vec3x4,
    /// `I⁻¹_world · (ra×n)` — angular impulse application factors.
    apply_w_a: Vec3x4,
    apply_w_b: Vec3x4,
    /// World-space inverse inertia matrix rows per lane: `w_mat[lane][row]`.
    wa_mat: [[Vec3; SPATIAL_AXES]; WIDE_LANES],
    wb_mat: [[Vec3; SPATIAL_AXES]; WIDE_LANES],
    target: Fx4,
    mu: Fx4,
    /// Transverse Coulomb coefficient per lane (ODE `mu2` parity).
    mu2: Fx4,
    /// Rolling / torsional coefficients per lane in meters (MuJoCo parity).
    mu_r: Fx4,
    mu_s: Fx4,
    /// 1 / pure-angular effective mass about the rolling/spin axes
    /// (0 for lanes with no rolling pair).
    inv_k_r1: Fx4,
    inv_k_r2: Fx4,
    inv_k_s: Fx4,

    // --- Solver state (mutated per iteration) ---
    acc: Fx4,
    acc_f1: Fx4,
    acc_f2: Fx4,
    /// Accumulated rolling (about t1/t2) and spin (about n) impulses.
    acc_r1: Fx4,
    acc_r2: Fx4,
    acc_s: Fx4,
    va: Vec3x4,
    vb: Vec3x4,
    wa: Vec3x4,
    wb: Vec3x4,
}

impl WideBatch {
    /// World-space inverse inertia tensor rows for one body:
    /// `I⁻¹_world = R · diag(1/Ix, 1/Iy, 1/Iz) · Rᵀ`, as 3 row vectors.
    #[inline]
    fn world_inertia(rot: glam::Quat, inertia: Vec3) -> [Vec3; SPATIAL_AXES] {
        let inv = Vec3::new(
            if inertia.x > 0.0 {
                1.0 / inertia.x
            } else {
                0.0
            },
            if inertia.y > 0.0 {
                1.0 / inertia.y
            } else {
                0.0
            },
            if inertia.z > 0.0 {
                1.0 / inertia.z
            } else {
                0.0
            },
        );
        let m = Mat3::from_quat(rot);
        let col_x = m.x_axis * inv.x;
        let col_y = m.y_axis * inv.y;
        let col_z = m.z_axis * inv.z;
        // rows of R · (D·Rᵀ)
        [
            m.x_axis * col_x.x + m.y_axis * col_y.x + m.z_axis * col_z.x,
            m.x_axis * col_x.y + m.y_axis * col_y.y + m.z_axis * col_z.y,
            m.x_axis * col_x.z + m.y_axis * col_y.z + m.z_axis * col_z.z,
        ]
    }

    #[inline]
    #[allow(dead_code)]
    fn matvec(m: &[Vec3; SPATIAL_AXES], v: Vec3) -> Vec3 {
        Vec3::new(m[0].dot(v), m[1].dot(v), m[2].dot(v))
    }

    /// Build a wide batch from 1..=4 single-point manifolds with disjoint
    /// body sets. `items` = (state index, manifold, state) triples.
    /// Lanes beyond `count` are masked to body 0 (a static placeholder).
    fn empty(count: usize) -> Self {
        WideBatch {
            count,
            state_idx: [0; WIDE_LANES],
            idx_a: [0; WIDE_LANES],
            idx_b: [0; WIDE_LANES],
            n: Vec3x4::zero(),
            ra: Vec3x4::zero(),
            rb: Vec3x4::zero(),
            ra_n: Vec3x4::zero(),
            rb_n: Vec3x4::zero(),
            t1: Vec3x4::zero(),
            t2: Vec3x4::zero(),
            inv_ma: Fx4::zero(),
            inv_mb: Fx4::zero(),
            inv_k_n: Fx4::zero(),
            inv_k_t1: Fx4::zero(),
            inv_k_t2: Fx4::zero(),
            apply_n_a: Vec3x4::zero(),
            apply_n_b: Vec3x4::zero(),
            apply_w_a: Vec3x4::zero(),
            apply_w_b: Vec3x4::zero(),
            wa_mat: [[Vec3::ZERO; SPATIAL_AXES]; WIDE_LANES],
            wb_mat: [[Vec3::ZERO; SPATIAL_AXES]; WIDE_LANES],
            target: Fx4::zero(),
            mu: Fx4::zero(),
            mu2: Fx4::zero(),
            mu_r: Fx4::zero(),
            mu_s: Fx4::zero(),
            inv_k_r1: Fx4::zero(),
            inv_k_r2: Fx4::zero(),
            inv_k_s: Fx4::zero(),
            acc: Fx4::zero(),
            acc_f1: Fx4::zero(),
            acc_f2: Fx4::zero(),
            acc_r1: Fx4::zero(),
            acc_r2: Fx4::zero(),
            acc_s: Fx4::zero(),
            va: Vec3x4::zero(),
            vb: Vec3x4::zero(),
            wa: Vec3x4::zero(),
            wb: Vec3x4::zero(),
        }
    }

    fn mask_inactive_lanes(&mut self, count: usize) {
        for l in count..WIDE_LANES {
            self.idx_a[l] = 0;
            self.idx_b[l] = 0;
        }
    }

    pub fn build(items: &[(usize, &Manifold, &ManifoldState)], bodies: &[RigidBody]) -> Self {
        let count = items.len();
        debug_assert!((1..=WIDE_LANES).contains(&count));
        let mut b = Self::empty(count);
        for (l, item) in items.iter().enumerate() {
            b.fill_lane(l, *item, bodies);
        }
        b.mask_inactive_lanes(count);
        b
    }

    /// Fill one lane from a single-point manifold (state index, manifold,
    /// state) and its two bodies. All per-lane constant factors are
    /// precomputed here so the hot iteration loop stays branch-light.
    #[inline]
    fn contact_levers(p: Vec3, a: &RigidBody, bb: &RigidBody) -> (Vec3, Vec3) {
        (p - a.position, p - bb.position)
    }

    fn fill_lane(
        &mut self,
        l: usize,
        (si, m, st): (usize, &Manifold, &ManifoldState),
        bodies: &[RigidBody],
    ) {
        debug_assert_eq!(st.count, 1, "wide batch takes single-point manifolds only");
        let (a, bb) = (&bodies[st.i], &bodies[st.j]);
        let levers = Self::contact_levers(m.points[0].world_point, a, bb);
        self.fill_lane_contact_data(l, (si, m.normal, st), (a, bb), levers);
        let wa = Self::world_inertia(a.orientation, a.inertia);
        let wb = Self::world_inertia(bb.orientation, bb.inertia);
        self.wa_mat[l] = wa;
        self.wb_mat[l] = wb;
        self.fill_lane_linear_masses(
            l,
            (m.normal, st, levers.0, levers.1),
            (a.inv_mass, bb.inv_mass),
            (&wa, &wb),
        );
        self.fill_lane_rolling_masses(l, (m.normal, st.t1, st.t2), (a, bb), (&wa, &wb));
    }

    fn fill_lane_contact_data(
        &mut self,
        l: usize,
        (si, n, st): (usize, Vec3, &ManifoldState),
        (a, bb): (&RigidBody, &RigidBody),
        (ra, rb): (Vec3, Vec3),
    ) {
        self.state_idx[l] = si;
        self.idx_a[l] = st.i;
        self.idx_b[l] = st.j;
        self.n.set_lane(l, n);
        self.ra.set_lane(l, ra);
        self.rb.set_lane(l, rb);
        self.t1.set_lane(l, st.t1);
        self.t2.set_lane(l, st.t2);
        self.target.set_lane(l, st.target[0]);
        self.mu.set_lane(l, st.mu);
        self.mu2.set_lane(l, st.mu2);
        self.acc.set_lane(l, st.acc[0]);
        self.inv_ma.set_lane(l, a.inv_mass);
        self.inv_mb.set_lane(l, bb.inv_mass);
        self.va.set_lane(l, a.velocity);
        self.vb.set_lane(l, bb.velocity);
        self.wa.set_lane(l, a.angular_velocity);
        self.wb.set_lane(l, bb.angular_velocity);
    }

    fn inv_angular_axis_mass(
        axis: Vec3,
        mu: f32,
        (wa, wb): (&[Vec3; SPATIAL_AXES], &[Vec3; SPATIAL_AXES]),
    ) -> f32 {
        let k = axis.dot(Vec3::new(wa[0].dot(axis), wa[1].dot(axis), wa[2].dot(axis)))
            + axis.dot(Vec3::new(wb[0].dot(axis), wb[1].dot(axis), wb[2].dot(axis)));
        if mu > 0.0 && k >= MIN_EFFECTIVE_MASS {
            1.0 / k
        } else {
            0.0
        }
    }

    fn fill_lane_linear_masses(
        &mut self,
        l: usize,
        (n, st, ra, rb): (Vec3, &ManifoldState, Vec3, Vec3),
        (inv_ma, inv_mb): (f32, f32),
        (wa, wb): (&[Vec3; SPATIAL_AXES], &[Vec3; SPATIAL_AXES]),
    ) {
        let ra_n = ra.cross(n);
        let rb_n = rb.cross(n);
        let total_inv = inv_ma + inv_mb;
        let inv_k = |axis: Vec3| {
            let ca = ra.cross(axis);
            let cb = rb.cross(axis);
            let k = total_inv
                + ca.dot(Vec3::new(wa[0].dot(ca), wa[1].dot(ca), wa[2].dot(ca)))
                + cb.dot(Vec3::new(wb[0].dot(cb), wb[1].dot(cb), wb[2].dot(cb)));
            if k >= MIN_EFFECTIVE_MASS {
                1.0 / k
            } else {
                0.0
            }
        };
        self.ra_n.set_lane(l, ra_n);
        self.rb_n.set_lane(l, rb_n);
        self.inv_k_n.set_lane(l, inv_k(n));
        self.inv_k_t1.set_lane(l, inv_k(st.t1));
        self.inv_k_t2.set_lane(l, inv_k(st.t2));
        self.apply_n_a.set_lane(l, n * inv_ma);
        self.apply_n_b.set_lane(l, n * inv_mb);
        self.apply_w_a.set_lane(
            l,
            Vec3::new(wa[0].dot(ra_n), wa[1].dot(ra_n), wa[2].dot(ra_n)),
        );
        self.apply_w_b.set_lane(
            l,
            Vec3::new(wb[0].dot(rb_n), wb[1].dot(rb_n), wb[2].dot(rb_n)),
        );
    }

    fn fill_lane_rolling_masses(
        &mut self,
        l: usize,
        (n, t1, t2): (Vec3, Vec3, Vec3),
        (a, bb): (&RigidBody, &RigidBody),
        (wa, wb): (&[Vec3; SPATIAL_AXES], &[Vec3; SPATIAL_AXES]),
    ) {
        let mu_r = a.rolling_friction.max(bb.rolling_friction);
        let mu_s = a.torsion_friction.max(bb.torsion_friction);
        self.mu_r.set_lane(l, mu_r);
        self.mu_s.set_lane(l, mu_s);
        self.inv_k_r1
            .set_lane(l, Self::inv_angular_axis_mass(t1, mu_r, (wa, wb)));
        self.inv_k_r2
            .set_lane(l, Self::inv_angular_axis_mass(t2, mu_r, (wa, wb)));
        self.inv_k_s
            .set_lane(l, Self::inv_angular_axis_mass(n, mu_s, (wa, wb)));
    }

    /// Refresh velocities from the body array (called at the start of every
    /// solver step, so lanes see the updates of all earlier steps).
    pub fn gather(&mut self, bodies: &[RigidBody]) {
        for l in 0..self.count {
            let (i, j) = (self.idx_a[l], self.idx_b[l]);
            self.va.set_lane(l, bodies[i].velocity);
            self.wa.set_lane(l, bodies[i].angular_velocity);
            self.vb.set_lane(l, bodies[j].velocity);
            self.wb.set_lane(l, bodies[j].angular_velocity);
        }
    }

    /// Write velocities back to the body array. Only lanes with positive
    /// inverse mass move (statics and masked lanes are untouched).
    pub fn scatter(&self, bodies: &mut [RigidBody]) {
        for l in 0..self.count {
            if self.inv_ma.lane(l) > 0.0 {
                bodies[self.idx_a[l]].velocity = self.va.lane(l);
                bodies[self.idx_a[l]].angular_velocity = self.wa.lane(l);
            }
            if self.inv_mb.lane(l) > 0.0 {
                bodies[self.idx_b[l]].velocity = self.vb.lane(l);
                bodies[self.idx_b[l]].angular_velocity = self.wb.lane(l);
            }
        }
    }

    /// Write the accumulated normal impulses back into `states` (the warm
    /// cache persistence reads them after the iterations).
    pub fn write_back_acc(&self, states: &mut [ManifoldState]) {
        for l in 0..self.count {
            states[self.state_idx[l]].acc[0] = self.acc.lane(l);
        }
    }

    /// One Gauss-Seidel iteration over all lanes: normal impulse (projected
    /// Gauss-Seidel, scalar form) then Coulomb friction in the fixed tangent
    /// basis. Mirrors the scalar single-point code in
    /// `solve_island_velocity`, lane by lane, with the precomputed factors.
    pub fn solve_iteration(&mut self) {
        for l in 0..self.count {
            self.solve_lane(l);
        }
    }

    fn lane_max_friction(&self, l: usize) -> f32 {
        self.mu.lane(l) * self.acc.lane(l)
    }

    fn solve_lane(&mut self, l: usize) {
        let max_friction = self.lane_max_friction(l);
        self.solve_lane_normal(l);
        let f_imp = self.solve_lane_friction(l, max_friction);
        self.apply_lane_friction_impulse(l, f_imp);
        self.solve_lane_rolling(l);
    }

    fn apply_lane_friction_impulse(&mut self, l: usize, f_imp: Vec3) {
        if f_imp.length_squared() <= FRICTION_IMPULSE_DUST {
            return;
        }
        let inv_ma = self.inv_ma.lane(l);
        let inv_mb = self.inv_mb.lane(l);
        let ta = self.ra.lane(l).cross(f_imp);
        let tb = self.rb.lane(l).cross(f_imp);
        let ma = &self.wa_mat[l];
        let mb = &self.wb_mat[l];
        let dwa = Vec3::new(ma[0].dot(ta), ma[1].dot(ta), ma[2].dot(ta));
        let dwb = Vec3::new(mb[0].dot(tb), mb[1].dot(tb), mb[2].dot(tb));
        self.va.set_lane(l, self.va.lane(l) - f_imp * inv_ma);
        self.vb.set_lane(l, self.vb.lane(l) + f_imp * inv_mb);
        self.wa.set_lane(l, self.wa.lane(l) - dwa);
        self.wb.set_lane(l, self.wb.lane(l) + dwb);
    }

    /// Normal-direction projected Gauss-Seidel update for one lane using the
    /// precomputed effective-mass inverses and application factors.
    fn solve_lane_normal(&mut self, l: usize) {
        let n = self.n.lane(l);
        let ra = self.ra.lane(l);
        let rb = self.rb.lane(l);
        let rel = point_velocity(self.vb.lane(l), self.wb.lane(l), rb)
            - point_velocity(self.va.lane(l), self.wa.lane(l), ra);
        let vn = rel.dot(n);
        // Shared isotropic row (ornis_gpu_si::row): bit-identical ops, one source.
        let new_acc = contact_normal_step(
            vn,
            self.target.lane(l),
            self.inv_k_n.lane(l),
            self.acc.lane(l),
        );
        let delta = new_acc - self.acc.lane(l);
        self.acc.set_lane(l, new_acc);
        if delta.abs() > DEGENERATE_LEN2 {
            // apply_impulse: linear + angular, using the precomputed
            // factors (n·inv_mass and I⁻¹_world·(ra×n)).
            self.va
                .set_lane(l, self.va.lane(l) - self.apply_n_a.lane(l) * delta);
            self.vb
                .set_lane(l, self.vb.lane(l) + self.apply_n_b.lane(l) * delta);
            self.wa
                .set_lane(l, self.wa.lane(l) - self.apply_w_a.lane(l) * delta);
            self.wb
                .set_lane(l, self.wb.lane(l) + self.apply_w_b.lane(l) * delta);
        }
    }

    /// Coulomb friction for one lane along both fixed tangents; returns the
    /// total friction impulse to apply. Isotropic lanes (`mu == mu2`) run
    /// the legacy sequential circular-cone clamp verbatim; anisotropic
    /// lanes take the joint elliptical projection (mirrors the scalar
    /// solver).
    fn solve_lane_friction(&mut self, l: usize, max_friction: f32) -> Vec3 {
        let rb = self.rb.lane(l);
        let rel = point_velocity(self.vb.lane(l), self.wb.lane(l), rb)
            - point_velocity(self.va.lane(l), self.wa.lane(l), self.ra.lane(l));
        let mut f_imp = Vec3::ZERO;

        if self.mu.lane(l) == self.mu2.lane(l) {
            // Axis 1.
            if self.inv_k_t1.lane(l) != 0.0 {
                let t = self.t1.lane(l);
                let vt = rel.dot(t);
                let lambda_t = -vt * self.inv_k_t1.lane(l);
                let new_t = clamp_friction_impulse_wide(
                    self.acc_f1.lane(l) + lambda_t,
                    self.acc_f2.lane(l),
                    max_friction,
                );
                f_imp += t * (new_t - self.acc_f1.lane(l));
                self.acc_f1.set_lane(l, new_t);
            }
            // Axis 2.
            if self.inv_k_t2.lane(l) != 0.0 {
                let t = self.t2.lane(l);
                let vt = rel.dot(t);
                let lambda_t = -vt * self.inv_k_t2.lane(l);
                let new_t = clamp_friction_impulse_wide(
                    self.acc_f2.lane(l) + lambda_t,
                    self.acc_f1.lane(l),
                    max_friction,
                );
                f_imp += t * (new_t - self.acc_f2.lane(l));
                self.acc_f2.set_lane(l, new_t);
            }
            return f_imp;
        }

        // Elliptical cone (see the scalar solver for the rationale).
        let mu1 = self.mu.lane(l);
        let mu2 = self.mu2.lane(l);
        let lam1 = if self.inv_k_t1.lane(l) != 0.0 {
            -rel.dot(self.t1.lane(l)) * self.inv_k_t1.lane(l)
        } else {
            0.0
        };
        let lam2 = if self.inv_k_t2.lane(l) != 0.0 {
            -rel.dot(self.t2.lane(l)) * self.inv_k_t2.lane(l)
        } else {
            0.0
        };
        let mut u1 = self.acc_f1.lane(l) + lam1;
        let mut u2 = self.acc_f2.lane(l) + lam2;
        if mu1 <= 0.0 {
            u1 = 0.0;
        }
        if mu2 <= 0.0 {
            u2 = 0.0;
        }
        let r1 = if mu1 > 0.0 { u1 / mu1 } else { 0.0 };
        let r2 = if mu2 > 0.0 { u2 / mu2 } else { 0.0 };
        let r_len = r1.hypot(r2);
        let cap = self.acc.lane(l);
        if r_len > cap && r_len > DEGENERATE_LEN2 {
            let s = cap / r_len;
            u1 *= s;
            u2 *= s;
        }
        f_imp += self.t1.lane(l) * (u1 - self.acc_f1.lane(l));
        f_imp += self.t2.lane(l) * (u2 - self.acc_f2.lane(l));
        self.acc_f1.set_lane(l, u1);
        self.acc_f2.set_lane(l, u2);
        f_imp
    }

    /// Rolling / torsional resistance for one lane (MuJoCo parity): pure
    /// couples about t1/t2 (rolling) and n (spin), capped by the lane
    /// coefficient × normal impulse. Zero inverse masses skip silently.
    fn solve_lane_rolling_axis(
        &mut self,
        l: usize,
        axis: Vec3,
        inv_k: f32,
        cur: f32,
        cap: f32,
    ) -> f32 {
        if inv_k == 0.0 {
            return cur;
        }
        let wrel = self.wb.lane(l) - self.wa.lane(l);
        let new = (cur + (-wrel.dot(axis) * inv_k)).clamp(-cap, cap);
        let delta = new - cur;
        if delta != 0.0 {
            let ma = &self.wa_mat[l];
            let mb = &self.wb_mat[l];
            let da = Vec3::new(ma[0].dot(axis), ma[1].dot(axis), ma[2].dot(axis));
            let db = Vec3::new(mb[0].dot(axis), mb[1].dot(axis), mb[2].dot(axis));
            self.wa.set_lane(l, self.wa.lane(l) - da * delta);
            self.wb.set_lane(l, self.wb.lane(l) + db * delta);
        }
        new
    }

    fn lane_rolling_caps(&self, l: usize) -> (f32, f32) {
        let acc = self.acc.lane(l);
        (self.mu_r.lane(l) * acc, self.mu_s.lane(l) * acc)
    }

    fn solve_lane_rolling(&mut self, l: usize) {
        let (cap_r, cap_s) = self.lane_rolling_caps(l);
        let r1 = self.solve_lane_rolling_axis(
            l,
            self.t1.lane(l),
            self.inv_k_r1.lane(l),
            self.acc_r1.lane(l),
            cap_r,
        );
        self.acc_r1.set_lane(l, r1);
        let r2 = self.solve_lane_rolling_axis(
            l,
            self.t2.lane(l),
            self.inv_k_r2.lane(l),
            self.acc_r2.lane(l),
            cap_r,
        );
        self.acc_r2.set_lane(l, r2);
        let s = self.solve_lane_rolling_axis(
            l,
            self.n.lane(l),
            self.inv_k_s.lane(l),
            self.acc_s.lane(l),
            cap_s,
        );
        self.acc_s.set_lane(l, s);
    }
}

/// Coulomb cone projection for one wide-batch friction axis given the
/// accumulated impulse on the perpendicular axis. Thin alias over the
/// shared isotropic row ([`ornis_gpu_si::row`]); kept so lane call sites
/// stay unchanged.
fn clamp_friction_impulse_wide(new_t: f32, other: f32, max_friction: f32) -> f32 {
    contact_friction_clamp(new_t, other, max_friction)
}

/// Velocity of a body at a world-space point (linear + angular part).
#[inline]
fn point_velocity(v: Vec3, w: Vec3, r: Vec3) -> Vec3 {
    v + w.cross(r)
}

/// One step of the solver sequence: either a SIMD-wide batch (single-point
/// manifolds, disjoint bodies) or a scalar manifold (multi-point block LCP).
/// Steps are ordered exactly like the scalar Gauss-Seidel sequence.
// `WideBatch` is ~1.5 KB of SoA state while `Scalar` is a usize — the lint
// fires, but the batch is built once per solve and moved, so boxing it
// would only add indirection to the hot iteration loop.
#[allow(clippy::large_enum_variant)]
pub(crate) enum SolverStep {
    Wide(WideBatch),
    Scalar(usize),
}

/// Pack the manifold states into a solver-step sequence (G7):
/// consecutive single-point manifolds whose body sets are disjoint are
/// grouped into 4-lane wide batches; everything else stays scalar. The
/// global manifold order is preserved — a contact is never moved past
/// another, so the Gauss-Seidel semantics are unchanged.
pub(crate) fn build_solver_steps(
    bodies: &[RigidBody],
    manifolds: &[Manifold],
    states: &[ManifoldState],
) -> Vec<SolverStep> {
    let mut steps: Vec<SolverStep> = Vec::with_capacity(states.len());
    let mut cur: Vec<(usize, &Manifold, &ManifoldState)> = Vec::with_capacity(WIDE_LANES);
    // Body set of the current batch (up to 2 bodies × lanes).
    let mut cur_bodies: [usize; WIDE_BODY_SLOTS] = [usize::MAX; WIDE_BODY_SLOTS];
    let mut cur_n = 0usize;

    let flush = |steps: &mut Vec<SolverStep>,
                 cur: &mut Vec<(usize, &Manifold, &ManifoldState)>,
                 cur_bodies: &mut [usize; WIDE_BODY_SLOTS],
                 cur_n: &mut usize| {
        if cur.is_empty() {
            return;
        }
        let batch = WideBatch::build(cur, bodies);
        steps.push(SolverStep::Wide(batch));
        cur.clear();
        *cur_n = 0;
        *cur_bodies = [usize::MAX; WIDE_BODY_SLOTS];
    };

    for (si, st) in states.iter().enumerate() {
        if st.count != 1 {
            flush(&mut steps, &mut cur, &mut cur_bodies, &mut cur_n);
            steps.push(SolverStep::Scalar(si));
            continue;
        }
        // Check disjointness against the current batch.
        let (i, j) = (st.i, st.j);
        let conflicts = cur_bodies[..cur_n].contains(&i) || cur_bodies[..cur_n].contains(&j);
        if cur.len() >= WIDE_LANES || conflicts {
            flush(&mut steps, &mut cur, &mut cur_bodies, &mut cur_n);
        }
        cur.push((si, &manifolds[st.mi], st));
        cur_bodies[cur_n] = i;
        cur_bodies[cur_n + 1] = j;
        cur_n += 2;
    }
    flush(&mut steps, &mut cur, &mut cur_bodies, &mut cur_n);
    steps
}

// Helper for the tests below: attach a manifold index to a state.
impl ManifoldState {
    #[cfg(test)]
    fn with_mi(mut self, mi: usize) -> Self {
        self.mi = mi;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Manifold, ManifoldPoint};

    fn body_at(pos: Vec3) -> RigidBody {
        RigidBody::new_sphere(pos, 0.5, 1.0)
    }

    fn single_state(i: usize, j: usize, _normal: Vec3, _point: Vec3, target: f32) -> ManifoldState {
        ManifoldState {
            mi: 0,
            i,
            j,
            count: 1,
            acc: [0.0; 4],
            acc_friction: [0.0; 4],
            acc_friction2: [0.0; 4],
            bias: [0.0; 4],
            target: [target; 4],
            mu: 0.3,
            mu2: 0.3,
            mu_roll: 0.0,
            mu_spin: 0.0,
            acc_roll: [0.0; 4],
            acc_roll2: [0.0; 4],
            acc_spin: [0.0; 4],
            t1: Vec3::X,
            t2: Vec3::Z,
            surface_velocity: Vec3::ZERO,
            la: [Vec3::ZERO; 4],
            lb: [Vec3::ZERO; 4],
            pen0: [0.0; 4],
        }
    }

    fn manifold(i: usize, j: usize, normal: Vec3, point: Vec3) -> Manifold {
        let mut points = [ManifoldPoint {
            world_point: Vec3::ZERO,
            penetration: 0.0,
        }; 4];
        points[0] = ManifoldPoint {
            world_point: point,
            penetration: 0.01,
        };
        Manifold::from_parts(
            crate::body::BodyHandle::from(i),
            crate::body::BodyHandle::from(j),
            normal,
            points,
            1,
        )
        .expect("single-point test manifold satisfies 1..=4")
    }

    /// The wide lane solver must produce the same velocities and accumulated
    /// impulses as the scalar single-point code path for the same inputs.
    #[test]
    fn wide_batch_matches_scalar_single_point() {
        // Two independent sphere pairs with an approach velocity — the
        // simplest wide scene (2 lanes).
        let mut bodies = vec![
            body_at(Vec3::new(-1.0, 0.0, 0.0)),
            body_at(Vec3::new(1.0, 0.0, 0.0)),
            body_at(Vec3::new(2.0, 0.0, 0.0)),
            body_at(Vec3::new(4.0, 0.0, 0.0)),
        ];
        bodies[0].velocity = Vec3::new(1.0, 0.0, 0.0);
        bodies[2].velocity = Vec3::new(0.5, 0.0, 0.0);

        let n = Vec3::X;
        let manifolds = vec![
            manifold(0, 1, n, Vec3::new(0.0, 0.0, 0.0)),
            manifold(2, 3, n, Vec3::new(3.0, 0.0, 0.0)),
        ];
        let states = vec![
            single_state(0, 1, n, Vec3::ZERO, 0.0),
            single_state(2, 3, n, Vec3::new(3.0, 0.0, 0.0), 0.0),
        ];

        // Reference: run the scalar single-point solve by hand on clones.
        let mut scalar_bodies = bodies.clone();
        let mut scalar_states = states.clone();
        run_scalar(
            &mut scalar_bodies,
            &manifolds,
            &mut scalar_states,
            8,
            crate::flags::RestitutionGate::Suppressed,
        );

        // Wide path.
        let items: Vec<(usize, &Manifold, &ManifoldState)> = states
            .iter()
            .enumerate()
            .map(|(si, s)| (si, &manifolds[s.mi], s))
            .collect();
        let mut batch = WideBatch::build(&items, &bodies);
        let mut bodies2 = bodies.clone();
        for _ in 0..8 {
            batch.gather(&bodies2);
            batch.solve_iteration();
            batch.scatter(&mut bodies2);
        }
        let mut states2 = states.clone();
        batch.write_back_acc(&mut states2);

        for (h, (wide, scalar)) in bodies2.iter().zip(scalar_bodies.iter()).enumerate() {
            let dv = (wide.velocity - scalar.velocity).length();
            let dw = (wide.angular_velocity - scalar.angular_velocity).length();
            // The wide path uses matrix inertia vs quaternion rotations —
            // allow a small epsilon, well below any physical threshold.
            assert!(dv < 1e-4, "body {h} velocity diverged: {dv}");
            assert!(dw < 1e-4, "body {h} angular velocity diverged: {dw}");
        }
        assert!(
            bodies2[0].velocity.x < 1.0 && bodies2[3].velocity.x > 0.0,
            "impulses must slow the approach: v0.x = {}, v3.x = {}",
            bodies2[0].velocity.x,
            bodies2[3].velocity.x
        );
    }

    /// Anisotropic parity: the wide elliptical-cone path must match the
    /// scalar one lane-for-lane, and the free axis must stay untouched
    /// while the grippy axis bites (mu along X, mu2 = 0 along Z).
    #[test]
    fn wide_batch_matches_scalar_anisotropic() {
        let mut bodies = vec![
            body_at(Vec3::new(0.0, 0.0, 0.0)),
            body_at(Vec3::new(0.0, 1.0, 0.0)),
        ];
        bodies[0].velocity = Vec3::new(1.0, 0.5, 0.6);
        bodies[1].velocity = Vec3::new(-1.0, -0.5, -0.6);

        let n = Vec3::Y;
        let manifolds = vec![manifold(0, 1, n, Vec3::new(0.0, 0.5, 0.0))];
        let mut aniso = single_state(0, 1, n, Vec3::new(0.0, 0.5, 0.0), 0.0);
        aniso.t1 = Vec3::X;
        aniso.t2 = Vec3::Z;
        aniso.mu = 0.5;
        aniso.mu2 = 0.0;
        let states = vec![aniso];

        let mut scalar_bodies = bodies.clone();
        let mut scalar_states = states.clone();
        run_scalar(
            &mut scalar_bodies,
            &manifolds,
            &mut scalar_states,
            8,
            crate::flags::RestitutionGate::Suppressed,
        );

        let items: Vec<(usize, &Manifold, &ManifoldState)> = vec![(0, &manifolds[0], &states[0])];
        let mut batch = WideBatch::build(&items, &bodies);
        let mut bodies2 = bodies.clone();
        for _ in 0..8 {
            batch.gather(&bodies2);
            batch.solve_iteration();
            batch.scatter(&mut bodies2);
        }

        for (h, (wide, scalar)) in bodies2.iter().zip(scalar_bodies.iter()).enumerate() {
            let dv = (wide.velocity - scalar.velocity).length();
            assert!(dv < 1e-4, "body {h} velocity diverged: {dv}");
        }
        // Free axis (Z, mu2 = 0) preserves the slip; grippy axis (X)
        // kills it — in both paths (parity above ties them together).
        assert!(
            (bodies2[0].velocity.z - 0.6).abs() < 1e-3,
            "free axis must not bite: v0.z = {}",
            bodies2[0].velocity.z
        );
        assert!(
            bodies2[0].velocity.x.abs() < 1.0,
            "grippy axis must bite: v0.x = {}",
            bodies2[0].velocity.x
        );
    }

    /// Runs the exact scalar single-point code used in solve_island_velocity.
    #[allow(clippy::needless_range_loop)]
    fn run_scalar(
        bodies: &mut [RigidBody],
        manifolds: &[Manifold],
        states: &mut [ManifoldState],
        iterations: u32,
        _gate: crate::flags::RestitutionGate,
    ) {
        // Delegate to the PRODUCTION scalar single-point step so the parity
        // test compares the wide path against the exact code it must match
        // (single-point branch of the island velocity solver).
        for _ in 0..iterations {
            for st in states.iter_mut() {
                if st.count == 1 {
                    crate::engine::SequentialImpulseEngine::solve_scalar_velocity_step(
                        bodies, manifolds, st,
                    );
                }
            }
        }
    }

    #[test]
    fn batch_groups_disjoint_consecutive_contacts() {
        // (0,1), (0,2), (3,4), (5,6) — the second shares body 0 with the
        // first, so the batch must split: [0,1] + [3,4,5,6] → batches of
        // 1 and 3 lanes (the 1-lane batch preserves GS order).
        let bodies = vec![
            body_at(Vec3::ZERO),
            body_at(Vec3::new(1.0, 0.0, 0.0)),
            body_at(Vec3::new(0.0, 1.0, 0.0)),
            body_at(Vec3::new(2.0, 0.0, 0.0)),
            body_at(Vec3::new(3.0, 0.0, 0.0)),
            body_at(Vec3::new(4.0, 0.0, 0.0)),
            body_at(Vec3::new(5.0, 0.0, 0.0)),
        ];
        let n = Vec3::X;
        let manifolds = vec![
            manifold(0, 1, n, Vec3::new(0.5, 0.0, 0.0)),
            manifold(0, 2, n, Vec3::new(0.0, 0.5, 0.0)),
            manifold(3, 4, n, Vec3::new(2.5, 0.0, 0.0)),
            manifold(5, 6, n, Vec3::new(4.5, 0.0, 0.0)),
        ];
        let states: Vec<ManifoldState> = manifolds
            .iter()
            .enumerate()
            .map(|(mi, m)| {
                single_state(
                    m.body_a.index(),
                    m.body_b.index(),
                    m.normal,
                    m.points[0].world_point,
                    0.0,
                )
                .with_mi(mi)
            })
            .collect();

        let steps = build_solver_steps(&bodies, &manifolds, &states);
        assert_eq!(steps.len(), 2, "expected [Wide(1)] then [Wide(3)]");
        match (&steps[0], &steps[1]) {
            (SolverStep::Wide(b0), SolverStep::Wide(b1)) => {
                assert_eq!(b0.count, 1);
                assert_eq!(b1.count, 3);
            }
            _ => panic!("both steps must be wide"),
        }
    }

    /// Rolling under inertia rotated 45° about Y: the wide lane must match
    /// the scalar sweep, and the Z component the first tangent writes must
    /// not survive the second axis.
    #[test]
    fn wide_rolling_matches_scalar_anisotropic_inertia() {
        let mut floor = RigidBody::new_box(Vec3::ZERO, Vec3::splat(1.0), 0.0);
        floor.rolling_friction = 1.0;
        floor.torsion_friction = 1.0;
        let mut body = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0);
        body.inertia = Vec3::new(1.0, 1.0, 0.01);
        body.orientation = glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
        body.angular_velocity = Vec3::X;
        body.rolling_friction = 1.0;
        body.torsion_friction = 1.0;
        let bodies = vec![floor, body];
        let n = Vec3::Y;
        let manifolds = vec![manifold(0, 1, n, Vec3::ZERO)];
        let mut st = single_state(0, 1, n, Vec3::ZERO, 0.0);
        st.t1 = Vec3::X;
        st.t2 = Vec3::Z;
        st.mu = 0.0;
        st.mu2 = 0.0;
        st.mu_roll = 1.0;
        st.mu_spin = 1.0;
        st.acc[0] = 1.0e3;
        let states = vec![st];

        let mut scalar_bodies = bodies.clone();
        let mut scalar_states = states.clone();
        run_scalar(
            &mut scalar_bodies,
            &manifolds,
            &mut scalar_states,
            1,
            crate::flags::RestitutionGate::Suppressed,
        );

        let items: Vec<(usize, &Manifold, &ManifoldState)> = vec![(0, &manifolds[0], &states[0])];
        let mut batch = WideBatch::build(&items, &bodies);
        let mut bodies2 = bodies.clone();
        batch.gather(&bodies2);
        batch.solve_iteration();
        batch.scatter(&mut bodies2);

        let dw = (bodies2[1].angular_velocity - scalar_bodies[1].angular_velocity).length();
        assert!(dw < 1e-3, "wide/scalar rolling diverged by {dw}");
        assert!(
            bodies2[1].angular_velocity.z.abs() < 0.15,
            "wide path left a coupled Z spin {:?}",
            bodies2[1].angular_velocity
        );
    }
}
