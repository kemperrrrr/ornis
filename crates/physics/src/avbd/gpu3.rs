//! Rung-3 host task assembly for the GPU AVBD sweep.
//!
//! Packs the post-warm-start scene into [`GpuAvbdScene3`]: body roster +
//! contact pairs + joints (with dual state), exactly what
//! [`super::assembly::AvbdEngine::solve_body`] reads, laid out for the
//! `avbd3.wgsl` kernel. Discovery (contacts/joints) stays on the host; this
//! is the "host assembly, device solve" seam of rung 3. Graph coloring for
//! the parallel primal sweep is computed here (greedy, no two same-color
//! bodies share a contact/joint edge).
//!
//! Gear joints are not ported to the GPU kernel yet; scenes containing them
//! report `false` from [`gpu_scene_supported`] so the engine keeps the CPU
//! sweep.

use super::rows::eff_inv_mass;
use super::*;
use crate::gpu::{
    self, AX_FREE, AX_LIMITED, AX_LOCKED, BODY_ASLEEP, BODY_EFF_INV_MASS, BODY_FDIR, BODY_FRICTION,
    BODY_FRICTION_T, BODY_HAS_FDIR, BODY_INERTIA, BODY_INERTIAL, BODY_INERTIAL_ROT, BODY_INV_MASS,
    BODY_IS_SPHERE, BODY_POS, BODY_POS0, BODY_RADIUS, BODY_ROLLING, BODY_ROT, BODY_ROT0,
    BODY_SOLVABLE, BODY_TORSION, BODY_VEL, BODY_WORDS, CONTACT_A, CONTACT_B, CONTACT_GAP,
    CONTACT_MU, CONTACT_N, CONTACT_NPOINTS, CONTACT_POINT_OFFSET, CONTACT_WORDS, GpuAvbdScene3,
    JK_BALL, JK_DISTANCE, JK_FIXED, JK_MOTOR, JK_PRISMATIC, JK_REVOLUTE, JK_ROPE, JK_SIXDOF,
    JK_SPRING, JK_WHEEL, JOINT_A, JOINT_ACC_LIM, JOINT_AX_A, JOINT_AX_B, JOINT_B, JOINT_BX_A,
    JOINT_BX_B, JOINT_DREF, JOINT_GB0, JOINT_GB1, JOINT_GEAR_MEM, JOINT_GRATIO, JOINT_KIND,
    JOINT_LA, JOINT_LAM_A, JOINT_LAM_L, JOINT_LB, JOINT_LIM_DUAL, JOINT_LIM_HAS, JOINT_LIM_HI,
    JOINT_LIM_LO, JOINT_PEN_A, JOINT_PEN_L, JOINT_Q_REF, JOINT_REF_VAL, JOINT_SACC, JOINT_SIX_ANG,
    JOINT_SIX_LIN, JOINT_SPIN_REF, JOINT_SPRING_ACCEL, JOINT_SPRING_DAMP, JOINT_SPRING_REST,
    JOINT_SPRING_STIFF, JOINT_SUSP, JOINT_WORDS, POINT_LAM, POINT_PEN, POINT_ROLL_LAM, POINT_STUCK,
    POINT_WORDS,
};

/// Whether the GPU rung-3 sweep can handle this scene exactly.
pub(crate) fn gpu_scene_supported(engine: &AvbdEngine) -> bool {
    // Gear reads other joints while stamping; not yet ported to the kernel.
    !engine.joints.iter().any(|j| j.kind == AvbdJointKind::Gear)
}

fn kind_code(k: AvbdJointKind) -> u32 {
    match k {
        AvbdJointKind::Ball => JK_BALL,
        AvbdJointKind::Revolute => JK_REVOLUTE,
        AvbdJointKind::Prismatic => JK_PRISMATIC,
        AvbdJointKind::Fixed => JK_FIXED,
        AvbdJointKind::Distance => JK_DISTANCE,
        AvbdJointKind::Rope => JK_ROPE,
        AvbdJointKind::Spring => JK_SPRING,
        AvbdJointKind::Wheel => JK_WHEEL,
        AvbdJointKind::Gear => gpu::JK_GEAR,
        AvbdJointKind::SixDof => JK_SIXDOF,
        AvbdJointKind::Motor => JK_MOTOR,
    }
}

fn axis_cfg(c: AxisConfig, out: &mut [f32], base: usize) {
    match c {
        AxisConfig::Free => {
            out[base] = AX_FREE as f32;
            out[base + 1] = 0.0;
            out[base + 2] = 0.0;
        }
        AxisConfig::Locked => {
            out[base] = AX_LOCKED as f32;
            out[base + 1] = 0.0;
            out[base + 2] = 0.0;
        }
        AxisConfig::Limited { min, max } => {
            out[base] = AX_LIMITED as f32;
            out[base + 1] = min;
            out[base + 2] = max;
        }
    }
}

/// Step-start pose snapshot + scratch needed for capture (already warm-started
/// on entry). Returns `None` when nothing is solvable-awake.
pub(crate) fn capture_scene(engine: &AvbdEngine, _dt: f32) -> Option<GpuAvbdScene3> {
    let n = engine.bodies.len();

    // ---- bodies ----
    let mut words = vec![0.0f32; n * BODY_WORDS];
    let mut solvable_awake = Vec::new();
    for h in 0..n {
        let b = &engine.bodies[h];
        let base = h * BODY_WORDS;
        let o = &mut words[base..base + BODY_WORDS];
        o[BODY_POS] = b.position.x;
        o[BODY_POS + 1] = b.position.y;
        o[BODY_POS + 2] = b.position.z;
        o[BODY_ROT] = b.orientation.x;
        o[BODY_ROT + 1] = b.orientation.y;
        o[BODY_ROT + 2] = b.orientation.z;
        o[BODY_ROT + 3] = b.orientation.w;
        o[BODY_VEL] = b.velocity.x;
        o[BODY_VEL + 1] = b.velocity.y;
        o[BODY_VEL + 2] = b.velocity.z;
        o[BODY_POS0] = engine.pos0[h].x;
        o[BODY_POS0 + 1] = engine.pos0[h].y;
        o[BODY_POS0 + 2] = engine.pos0[h].z;
        o[BODY_ROT0] = engine.rot0[h].x;
        o[BODY_ROT0 + 1] = engine.rot0[h].y;
        o[BODY_ROT0 + 2] = engine.rot0[h].z;
        o[BODY_ROT0 + 3] = engine.rot0[h].w;
        o[BODY_INERTIAL] = engine.inertial[h].x;
        o[BODY_INERTIAL + 1] = engine.inertial[h].y;
        o[BODY_INERTIAL + 2] = engine.inertial[h].z;
        o[BODY_INERTIAL_ROT] = engine.inertial_rot[h].x;
        o[BODY_INERTIAL_ROT + 1] = engine.inertial_rot[h].y;
        o[BODY_INERTIAL_ROT + 2] = engine.inertial_rot[h].z;
        o[BODY_INERTIAL_ROT + 3] = engine.inertial_rot[h].w;
        let eff = eff_inv_mass(b);
        o[BODY_INV_MASS] = b.inv_mass;
        o[BODY_EFF_INV_MASS] = eff;
        o[BODY_INERTIA] = b.inertia.x;
        o[BODY_INERTIA + 1] = b.inertia.y;
        o[BODY_INERTIA + 2] = b.inertia.z;
        let solvable = engine.solvable(h);
        let asleep = engine.asleep.get(h).copied().unwrap_or(false);
        o[BODY_SOLVABLE] = if solvable { 1.0 } else { 0.0 };
        o[BODY_ASLEEP] = if asleep { 1.0 } else { 0.0 };
        let (is_sphere, radius) = match b.shape {
            Shape::Sphere { radius } => (1.0, radius),
            _ => (0.0, 0.0),
        };
        o[BODY_IS_SPHERE] = is_sphere;
        o[BODY_RADIUS] = radius;
        o[BODY_ROLLING] = b.rolling_friction;
        o[BODY_TORSION] = b.torsion_friction;
        o[BODY_FRICTION] = b.friction;
        o[BODY_FRICTION_T] = b.friction_transverse;
        // valid anisotropy axis only (mirrors RigidBody::friction_frame)
        let fdir = b
            .friction_frame()
            .ok()
            .and_then(|f| f.axis())
            .map(|u| u.get());
        match fdir {
            Some(d) => {
                o[BODY_HAS_FDIR] = 1.0;
                o[BODY_FDIR] = d.x;
                o[BODY_FDIR + 1] = d.y;
                o[BODY_FDIR + 2] = d.z;
            }
            None => o[BODY_HAS_FDIR] = 0.0,
        }
        if solvable && !asleep {
            solvable_awake.push(h as u32);
        }
    }

    // ---- contacts ----
    let contacts_off = words.len();
    let contacts_count = engine.pairs.len();
    let mut points: Vec<f32> = Vec::new();
    // two-pass: emit contacts with placeholder, collect points
    let mut point_offsets = Vec::with_capacity(contacts_count);
    let mut contact_words = vec![0.0f32; contacts_count * CONTACT_WORDS];
    for (pi, p) in engine.pairs.iter().enumerate() {
        let c = pi * CONTACT_WORDS;
        contact_words[c + CONTACT_A] = p.a as f32;
        contact_words[c + CONTACT_B] = p.b as f32;
        contact_words[c + CONTACT_N] = p.n.x;
        contact_words[c + CONTACT_N + 1] = p.n.y;
        contact_words[c + CONTACT_N + 2] = p.n.z;
        contact_words[c + CONTACT_MU] = p.mu[0];
        contact_words[c + CONTACT_MU + 1] = p.mu[1];
        contact_words[c + CONTACT_GAP] = p.gap;
        point_offsets.push((points.len() / POINT_WORDS) as u32);
        contact_words[c + CONTACT_NPOINTS] = p.points.len() as f32;
        for pt in &p.points {
            points.push(pt.ra.x);
            points.push(pt.ra.y);
            points.push(pt.ra.z);
            points.push(pt.rb.x);
            points.push(pt.rb.y);
            points.push(pt.rb.z);
            points.push(pt.lam[0]);
            points.push(pt.lam[1]);
            points.push(pt.lam[2]);
            points.push(pt.pen[0]);
            points.push(pt.pen[1]);
            points.push(pt.pen[2]);
            points.push(if pt.stuck { 1.0 } else { 0.0 });
            points.push(pt.roll_lam[0]);
            points.push(pt.roll_lam[1]);
            points.push(pt.roll_lam[2]);
        }
    }
    for (pi, off) in point_offsets.iter().enumerate() {
        contact_words[pi * CONTACT_WORDS + CONTACT_POINT_OFFSET] = *off as f32;
    }
    words.extend_from_slice(&contact_words);

    // ---- points ----
    let points_off = words.len();
    words.extend_from_slice(&points);

    // ---- joints ----
    let joints_off = words.len();
    let joints_count = engine.joints.len();
    let mut joint_words = vec![0.0f32; joints_count * JOINT_WORDS];
    for (ji, j) in engine.joints.iter().enumerate() {
        let base = ji * JOINT_WORDS;
        let w = &mut joint_words[base..base + JOINT_WORDS];
        w[JOINT_A] = j.a as f32;
        w[JOINT_B] = j.b as f32;
        w[JOINT_KIND] = kind_code(j.kind) as f32;
        if let Some([lo, hi]) = j.lim {
            w[JOINT_LIM_HAS] = 1.0;
            w[JOINT_LIM_LO] = lo;
            w[JOINT_LIM_HI] = hi;
        }
        w[JOINT_REF_VAL] = j.ref_val;
        w[JOINT_SPIN_REF] = j.spin_ref;
        w[JOINT_GRATIO] = j.gratio;
        w[JOINT_GB0] = j.gb[0] as f32;
        w[JOINT_GB1] = j.gb[1] as f32;
        w[JOINT_LA] = j.la.x;
        w[JOINT_LA + 1] = j.la.y;
        w[JOINT_LA + 2] = j.la.z;
        w[JOINT_LB] = j.lb.x;
        w[JOINT_LB + 1] = j.lb.y;
        w[JOINT_LB + 2] = j.lb.z;
        w[JOINT_AX_A] = j.ax_a.x;
        w[JOINT_AX_A + 1] = j.ax_a.y;
        w[JOINT_AX_A + 2] = j.ax_a.z;
        w[JOINT_AX_B] = j.ax_b.x;
        w[JOINT_AX_B + 1] = j.ax_b.y;
        w[JOINT_AX_B + 2] = j.ax_b.z;
        w[JOINT_BX_A] = j.bx_a.x;
        w[JOINT_BX_A + 1] = j.bx_a.y;
        w[JOINT_BX_A + 2] = j.bx_a.z;
        w[JOINT_BX_B] = j.bx_b.x;
        w[JOINT_BX_B + 1] = j.bx_b.y;
        w[JOINT_BX_B + 2] = j.bx_b.z;
        w[JOINT_SUSP] = j.susp[0];
        w[JOINT_SUSP + 1] = j.susp[1];
        w[JOINT_Q_REF] = j.q_ref.x;
        w[JOINT_Q_REF + 1] = j.q_ref.y;
        w[JOINT_Q_REF + 2] = j.q_ref.z;
        w[JOINT_Q_REF + 3] = j.q_ref.w;
        w[JOINT_DREF] = j.dref.x;
        w[JOINT_DREF + 1] = j.dref.y;
        w[JOINT_DREF + 2] = j.dref.z;
        for i in 0..ANGULAR_OFFSET {
            axis_cfg(j.six_lin[i], w, JOINT_SIX_LIN + i * 3);
            axis_cfg(j.six_ang[i], w, JOINT_SIX_ANG + i * 3);
        }
        w[JOINT_ACC_LIM] = j.acc_lim;
        w[JOINT_LIM_DUAL] = j.lim_dual;
        w[JOINT_SACC..JOINT_SACC + SPATIAL_DOF].copy_from_slice(&j.sacc);
        w[JOINT_LAM_L..JOINT_LAM_L + ANGULAR_OFFSET].copy_from_slice(&j.lam_l);
        w[JOINT_LAM_A..JOINT_LAM_A + ANGULAR_OFFSET].copy_from_slice(&j.lam_a);
        w[JOINT_PEN_L..JOINT_PEN_L + ANGULAR_OFFSET].copy_from_slice(&j.pen_l);
        w[JOINT_PEN_A..JOINT_PEN_A + ANGULAR_OFFSET].copy_from_slice(&j.pen_a);
        // Spring motor inline in spec (JointKind::Spring).
        if let Some(motor) = j.spec.spring_motor() {
            w[JOINT_SPRING_REST] = motor.target_position;
            w[JOINT_SPRING_STIFF] = motor.stiffness;
            w[JOINT_SPRING_DAMP] = motor.damping;
            w[JOINT_SPRING_ACCEL] = match motor.model {
                crate::joint::MotorModel::AccelerationBased => 1.0,
                crate::joint::MotorModel::ForceBased => 0.0,
            };
        }
        if let Some(mem) = j.gear_mem {
            w[JOINT_GEAR_MEM] = mem.0[0];
            w[JOINT_GEAR_MEM + 1] = mem.0[1];
            w[JOINT_GEAR_MEM + 2] = mem.1[0];
            w[JOINT_GEAR_MEM + 3] = mem.1[1];
        }
    }
    words.extend_from_slice(&joint_words);

    // ---- graph coloring over solvable-awake bodies ----
    let (color_bodies, color_offsets) =
        color_graph(n, &engine.pairs, &engine.joints, &solvable_awake);
    if color_bodies.is_empty() {
        return None;
    }

    Some(GpuAvbdScene3 {
        words,
        contacts_off,
        points_off,
        joints_off,
        bodies: n,
        contacts: contacts_count,
        joints: joints_count,
        color_bodies,
        color_offsets,
    })
}

/// Apply device output back into the engine (poses + dual state).
pub(crate) fn apply_scene(
    engine: &mut AvbdEngine,
    out: &[f32],
    bodies: usize,
    contacts_off: usize,
    points_off: usize,
    joints_off: usize,
) {
    let n = engine.bodies.len().min(bodies);
    for h in 0..n {
        let base = h * BODY_WORDS;
        // Only solvable, awake bodies are updated on device; others read back
        // unchanged. Skip write-back so static/kinematic/sleeping poses (and
        // their normalization) are never perturbed.
        let solvable = out[base + BODY_SOLVABLE] > 0.5;
        let asleep = out[base + BODY_ASLEEP] > 0.5;
        if !solvable || asleep {
            continue;
        }
        let b = &mut engine.bodies[h];
        b.position = Vec3::new(
            out[base + BODY_POS],
            out[base + BODY_POS + 1],
            out[base + BODY_POS + 2],
        );
        b.orientation = glam::Quat::from_xyzw(
            out[base + BODY_ROT],
            out[base + BODY_ROT + 1],
            out[base + BODY_ROT + 2],
            out[base + BODY_ROT + 3],
        )
        .normalize();
    }
    // contacts dual
    for (pi, p) in engine.pairs.iter_mut().enumerate() {
        let pt_base = {
            let c = contacts_off + pi * CONTACT_WORDS;
            if c + CONTACT_WORDS > out.len() {
                continue;
            }
            out[c + CONTACT_POINT_OFFSET] as usize
        };
        for (qi, pt) in p.points.iter_mut().enumerate() {
            let po = points_off + (pt_base + qi) * POINT_WORDS;
            if po + POINT_WORDS > out.len() {
                continue;
            }
            pt.lam = [
                out[po + POINT_LAM],
                out[po + POINT_LAM + 1],
                out[po + POINT_LAM + 2],
            ];
            pt.pen = [
                out[po + POINT_PEN],
                out[po + POINT_PEN + 1],
                out[po + POINT_PEN + 2],
            ];
            pt.stuck = out[po + POINT_STUCK] > 0.5;
            pt.roll_lam = [
                out[po + POINT_ROLL_LAM],
                out[po + POINT_ROLL_LAM + 1],
                out[po + POINT_ROLL_LAM + 2],
            ];
        }
    }
    // joints dual
    for (ji, j) in engine.joints.iter_mut().enumerate() {
        let base = joints_off + ji * JOINT_WORDS;
        if base + JOINT_WORDS > out.len() {
            continue;
        }
        j.acc_lim = out[base + JOINT_ACC_LIM];
        j.lim_dual = out[base + JOINT_LIM_DUAL];
        for k in 0..SPATIAL_DOF {
            j.sacc[k] = out[base + JOINT_SACC + k];
        }
        for k in 0..ANGULAR_OFFSET {
            j.lam_l[k] = out[base + JOINT_LAM_L + k];
            j.lam_a[k] = out[base + JOINT_LAM_A + k];
            j.pen_l[k] = out[base + JOINT_PEN_L + k];
            j.pen_a[k] = out[base + JOINT_PEN_A + k];
        }
    }
}

/// Greedy graph coloring (no two same-color bodies share an edge).
fn color_graph(
    n: usize,
    pairs: &[AvbdPair],
    joints: &[AvbdJoint],
    solvable_awake: &[u32],
) -> (Vec<u32>, Vec<u32>) {
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut add_edge = |a: usize, b: usize| {
        if a == b {
            return;
        }
        adj[a].push(b);
        adj[b].push(a);
    };
    for p in pairs {
        add_edge(p.a, p.b);
    }
    for j in joints {
        add_edge(j.a, j.b);
    }
    // color only solvable-awake bodies; order by handle.
    let mut color: Vec<i32> = vec![-1; n];
    let mut buckets: Vec<Vec<u32>> = Vec::new();
    for &h in solvable_awake {
        let h = h as usize;
        // used colors by neighbours
        let mut used = vec![false; n + 1];
        for &nb in &adj[h] {
            if color[nb] >= 0 {
                used[color[nb] as usize] = true;
            }
        }
        let mut c = 0usize;
        while c < used.len() && used[c] {
            c += 1;
        }
        color[h] = c as i32;
        if buckets.len() <= c {
            buckets.resize(c + 1, Vec::new());
        }
        buckets[c].push(h as u32);
    }
    // flatten
    let mut color_bodies = Vec::new();
    let mut offsets = vec![0u32];
    for b in &buckets {
        color_bodies.extend_from_slice(b);
        offsets.push(color_bodies.len() as u32);
    }
    (color_bodies, offsets)
}

/// pt4a BDF1-GPU apply: `bdf1_out` per body `BDF1_OUT_WORDS=6` linear(3)+angular(3).
pub(crate) fn apply_bdf1(engine: &mut AvbdEngine, bdf1: &[f32]) {
    let n = engine.bodies.len();
    for h in 0..n {
        let base = h * 6;
        if base + 6 > bdf1.len() {
            continue;
        }
        let solvable = engine.solvable(h);
        let asleep = engine.asleep.get(h).copied().unwrap_or(false);
        if !solvable || asleep {
            continue;
        }
        let b = &mut engine.bodies[h];
        b.velocity = Vec3::new(bdf1[base], bdf1[base + 1], bdf1[base + 2]);
        b.angular_velocity = Vec3::new(bdf1[base + 3], bdf1[base + 4], bdf1[base + 5]);
    }
}
