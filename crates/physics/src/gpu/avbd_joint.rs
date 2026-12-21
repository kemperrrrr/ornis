// qual:allow(srp, file_length=309) reason: "one packed-joint ABI module: every kind's lanes, its layout constants and the incidence attach live together because they are one record format"
//! Packed joint metadata and dual-state layout for AVBD scenes.
//!
//! Contacts and joints share one upload token and buffer. This module owns the
//! joint record ABI while `avbd_scene` owns the surrounding pair/point packing.
//! The kernel assembles every joint kind from these, including Gear: a gear
//! record references the two coordinated joint records and carries the
//! step-start phase memory that unwraps a multi-turn hinge coordinate.

use super::avbd_scene::{GpuContactScene, GpuContactSceneError, f32_index};

/// Words per packed joint record.
pub(crate) const JOINT_WORDS: usize = ornis_gpu_avbd::SCENE_JOINT_WORDS as usize;
/// Offset of body A's index in a joint record.
pub(crate) const JOINT_A: usize = ornis_gpu_avbd::SCENE_JOINT_A as usize;
/// Offset of body B's index in a joint record.
pub(crate) const JOINT_B: usize = ornis_gpu_avbd::SCENE_JOINT_B as usize;
/// Offset of the joint kind (`0` = Ball, `1` = Fixed).
pub(crate) const JOINT_KIND: usize = ornis_gpu_avbd::SCENE_JOINT_KIND as usize;
/// Offset of body A's local anchor.
pub(crate) const JOINT_LA: usize = ornis_gpu_avbd::SCENE_JOINT_LA as usize;
/// Offset of body B's local anchor.
pub(crate) const JOINT_LB: usize = ornis_gpu_avbd::SCENE_JOINT_LB as usize;
/// Offset of the Fixed local anchor separation.
pub(crate) const JOINT_DREF: usize = ornis_gpu_avbd::SCENE_JOINT_DREF as usize;
/// Offset of the Fixed assembly quaternion.
pub(crate) const JOINT_QREF: usize = ornis_gpu_avbd::SCENE_JOINT_QREF as usize;
/// Offset of linear dual multipliers.
pub(crate) const JOINT_LAM_L: usize = ornis_gpu_avbd::SCENE_JOINT_LAM_L as usize;
/// Offset of linear penalties.
pub(crate) const JOINT_PEN_L: usize = ornis_gpu_avbd::SCENE_JOINT_PEN_L as usize;
/// Offset of angular dual multipliers.
pub(crate) const JOINT_LAM_A: usize = ornis_gpu_avbd::SCENE_JOINT_LAM_A as usize;
/// Offset of angular penalties.
pub(crate) const JOINT_PEN_A: usize = ornis_gpu_avbd::SCENE_JOINT_PEN_A as usize;
/// Offset of the travel reference (hinge twist / slide length).
pub(crate) const JOINT_REF: usize = ornis_gpu_avbd::SCENE_JOINT_REF as usize;
/// Offset of the limit window lower bound.
pub(crate) const JOINT_LIM_LO: usize = ornis_gpu_avbd::SCENE_JOINT_LIM_LO as usize;
/// Offset of the limit window upper bound.
pub(crate) const JOINT_LIM_HI: usize = ornis_gpu_avbd::SCENE_JOINT_LIM_HI as usize;
/// Offset of body A's local hinge/slide axis.
pub(crate) const JOINT_AX_A: usize = ornis_gpu_avbd::SCENE_JOINT_AX_A as usize;
/// Offset of body B's local hinge/slide axis.
pub(crate) const JOINT_AX_B: usize = ornis_gpu_avbd::SCENE_JOINT_AX_B as usize;
/// Offset of the motor target speed.
pub(crate) const JOINT_MOT_TARGET: usize = ornis_gpu_avbd::SCENE_JOINT_MOT_TARGET as usize;
/// Offset of the motor force/torque budget.
pub(crate) const JOINT_MOT_MAX: usize = ornis_gpu_avbd::SCENE_JOINT_MOT_MAX as usize;
/// Offset of the per-kind linear equality row count.
pub(crate) const JOINT_LIN_ROWS: usize = ornis_gpu_avbd::SCENE_JOINT_LIN_ROWS as usize;
/// Offset of the per-kind angular equality row count.
pub(crate) const JOINT_ANG_ROWS: usize = ornis_gpu_avbd::SCENE_JOINT_ANG_ROWS as usize;
/// Offset of the one-sided limit accumulator.
pub(crate) const JOINT_LIMIT_DUAL: usize = ornis_gpu_avbd::SCENE_JOINT_LIMIT_DUAL as usize;
/// Offset of the spring stiffness.
pub(crate) const JOINT_SPRING_STIFFNESS: usize =
    ornis_gpu_avbd::SCENE_JOINT_SPRING_STIFFNESS as usize;
/// Offset of the spring damping coefficient.
pub(crate) const JOINT_SPRING_DAMPING: usize = ornis_gpu_avbd::SCENE_JOINT_SPRING_DAMPING as usize;
/// Offset of the spring model selector.
pub(crate) const JOINT_SPRING_MODEL: usize = ornis_gpu_avbd::SCENE_JOINT_SPRING_MODEL as usize;
/// Offset of the wheel spin axle on body A.
pub(crate) const JOINT_BX_A: usize = ornis_gpu_avbd::SCENE_JOINT_BX_A as usize;
/// Offset of the wheel spin axle on body B.
pub(crate) const JOINT_BX_B: usize = ornis_gpu_avbd::SCENE_JOINT_BX_B as usize;
/// Offset of the wheel suspension frequency.
pub(crate) const JOINT_SUSP_FREQ: usize = ornis_gpu_avbd::SCENE_JOINT_SUSP_FREQ as usize;
/// Offset of the wheel suspension damping ratio.
pub(crate) const JOINT_SUSP_DAMPING: usize = ornis_gpu_avbd::SCENE_JOINT_SUSP_DAMPING as usize;
/// Offset of the SixDof linear axis config codes.
pub(crate) const JOINT_SIX_LIN_CODE: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_CODE as usize;
/// Offset of the SixDof linear limit minima.
pub(crate) const JOINT_SIX_LIN_MIN: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_MIN as usize;
/// Offset of the SixDof linear limit maxima.
pub(crate) const JOINT_SIX_LIN_MAX: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_LIN_MAX as usize;
/// Offset of the SixDof angular axis config codes.
pub(crate) const JOINT_SIX_ANG_CODE: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_CODE as usize;
/// Offset of the SixDof angular limit minima.
pub(crate) const JOINT_SIX_ANG_MIN: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_MIN as usize;
/// Offset of the SixDof angular limit maxima.
pub(crate) const JOINT_SIX_ANG_MAX: usize = ornis_gpu_avbd::SCENE_JOINT_SIX_ANG_MAX as usize;
/// Offset of the SixDof one-sided limit forces.
pub(crate) const JOINT_SACC: usize = ornis_gpu_avbd::SCENE_JOINT_SACC as usize;
/// Offset of the gear's two coordinated joint indices.
pub(crate) const JOINT_GB: usize = ornis_gpu_avbd::SCENE_JOINT_GB as usize;
/// Offset of the gear transmission ratio.
pub(crate) const JOINT_RATIO: usize = ornis_gpu_avbd::SCENE_JOINT_RATIO as usize;
/// Offset of the gear's step-start raw side coordinates.
pub(crate) const JOINT_PHASE_RAW: usize = ornis_gpu_avbd::SCENE_JOINT_PHASE_RAW as usize;
/// Offset of the gear's step-start continuous side coordinates.
pub(crate) const JOINT_PHASE_CONT: usize = ornis_gpu_avbd::SCENE_JOINT_PHASE_CONT as usize;

/// Joint kinds whose complete primal/dual state is handled on the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuJointKind {
    /// Three linear anchor constraints; no angular equality rows.
    Ball,
    /// Three linear and three angular equality constraints.
    Fixed,
    /// Hinge: three linear anchor rows, two angular rows perpendicular to the
    /// hinge axis, and an optional one-sided angular limit.
    Revolute,
    /// Slider: two linear rows perpendicular to the slide axis, two angular
    /// rows, and an optional one-sided linear limit.
    Prismatic,
    /// Distance rod: one linear equality row along the anchor delta.
    Distance,
    /// Rope: one one-sided linear row that pulls only past the maximum.
    Rope,
    /// Spring: one fixed-penalty linear row about the rest length, no dual.
    Spring,
    /// Wheel: two perpendicular linear rows, two axle angular rows and a
    /// suspension spring (or a rigid slide row at zero frequency).
    Wheel,
    /// SixDof: per-axis free/locked/limited linear and angular rows in body
    /// A's assembly frame.
    SixDof,
    /// Free 6-DOF motor: no position rows; its deadbeat velocity impulse runs
    /// on the host before the sweep.
    Motor,
    /// Gear: one shared row coupling the coordinates of two coordinated
    /// revolute/prismatic joint records, with step-start phase memory.
    Gear,
}

/// Rows of the three-lane constraint domains (anchor linear, weld angular).
const FULL_ROWS: f32 = 3.0;
/// Rows in the plane perpendicular to a hinge/slide axis.
const TANGENT_ROWS: f32 = 2.0;

impl GpuJointKind {
    /// Device kind code (`SCENE_JOINT_KIND`).
    // qual:allow(dry, boilerplate) reason: "one arm per kind is the ABI mapping itself; a table would not be shorter"
    fn code(self) -> f32 {
        let code = match self {
            Self::Ball => ornis_gpu_avbd::JOINT_KIND_BALL,
            Self::Fixed => ornis_gpu_avbd::JOINT_KIND_FIXED,
            Self::Revolute => ornis_gpu_avbd::JOINT_KIND_REVOLUTE,
            Self::Prismatic => ornis_gpu_avbd::JOINT_KIND_PRISMATIC,
            Self::Distance => ornis_gpu_avbd::JOINT_KIND_DISTANCE,
            Self::Rope => ornis_gpu_avbd::JOINT_KIND_ROPE,
            Self::Spring => ornis_gpu_avbd::JOINT_KIND_SPRING,
            Self::Wheel => ornis_gpu_avbd::JOINT_KIND_WHEEL,
            Self::SixDof => ornis_gpu_avbd::JOINT_KIND_SIXDOF,
            Self::Motor => ornis_gpu_avbd::JOINT_KIND_MOTOR,
            Self::Gear => ornis_gpu_avbd::JOINT_KIND_GEAR,
        };
        code as f32
    }

    /// Linear equality rows this kind stamps (`SCENE_JOINT_LIN_ROWS`).
    fn linear_rows(self) -> f32 {
        match self {
            Self::Ball | Self::Fixed | Self::Revolute => FULL_ROWS,
            // Two perpendicular rows plus the suspension/rigid-slide row.
            Self::Wheel => FULL_ROWS,
            Self::Prismatic => TANGENT_ROWS,
            Self::Distance | Self::Rope | Self::Spring => 1.0,
            Self::SixDof => FULL_ROWS,
            Self::Motor => 0.0,
            // One shared row that may stamp in the linear domain, the angular
            // domain or both, depending on the coordinated joints' kinds.
            Self::Gear => 1.0,
        }
    }

    /// Angular equality rows this kind stamps (`SCENE_JOINT_ANG_ROWS`).
    fn angular_rows(self) -> f32 {
        match self {
            Self::Ball | Self::Distance | Self::Rope | Self::Spring | Self::Motor => 0.0,
            Self::Fixed | Self::SixDof => FULL_ROWS,
            Self::Revolute | Self::Prismatic | Self::Wheel => TANGENT_ROWS,
            // See the linear count: the gear row's domain follows its sides.
            Self::Gear => 1.0,
        }
    }
}

/// One packed joint and all metadata needed by its device primal/dual update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuJoint {
    /// Body A index.
    pub a: u32,
    /// Body B index.
    pub b: u32,
    /// Joint constraint kind.
    pub kind: GpuJointKind,
    /// Local anchor on body A.
    pub la: [f32; 3],
    /// Local anchor on body B.
    pub lb: [f32; 3],
    /// Fixed assembly anchor separation in A's local frame.
    pub dref: [f32; 3],
    /// Fixed assembly relative quaternion `qa⁻¹qb` (`xyzw`).
    pub q_ref: [f32; 4],
    /// Hinge/slide axis on body A, in A's local frame.
    pub ax_a: [f32; 3],
    /// Hinge/slide axis on body B, in B's local frame.
    pub ax_b: [f32; 3],
    /// Travel reference: hinge twist (rad), slide length (m), distance rest
    /// length (m), rope maximum (m) or spring rest length (m).
    pub ref_val: f32,
    /// Travel window `[min, max]`; `None` = unlimited.
    pub lim: Option<[f32; 2]>,
    /// Motor `[target_speed, max_force]`; `None` = unpowered. Host-only
    /// metadata: the deadbeat impulse runs on the host before the sweep, so
    /// the kernel never reads it; it is packed so the host can validate a
    /// downloaded record against the live joint.
    pub motor: Option<[f32; 2]>,
    /// One-sided limit accumulator (`acc_lim` for a hinge, `lim_dual` for a
    /// slider).
    pub limit_dual: f32,
    /// Spring stiffness (force/length or 1/s² depending on the model).
    pub spring_stiffness: f32,
    /// Spring damping coefficient.
    pub spring_damping: f32,
    /// Spring stiffness/damping interpretation.
    pub spring_model: crate::joint::MotorModel,
    /// Wheel spin axle on body A, in A's local frame.
    pub bx_a: [f32; 3],
    /// Wheel spin axle on body B, in B's local frame.
    pub bx_b: [f32; 3],
    /// Wheel suspension `[frequency_hz, damping_ratio]`.
    pub susp: [f32; 2],
    /// SixDof linear axis configs (body A's assembly frame).
    pub six_lin: [crate::joint::AxisConfig; 3],
    /// SixDof angular axis configs.
    pub six_ang: [crate::joint::AxisConfig; 3],
    /// SixDof one-sided limit forces (linear XYZ, angular XYZ).
    pub sacc: [f32; 6],
    /// Linear dual multipliers.
    pub lam_l: [f32; 3],
    /// Linear penalties.
    pub pen_l: [f32; 3],
    /// Angular dual multipliers.
    pub lam_a: [f32; 3],
    /// Angular penalties.
    pub pen_a: [f32; 3],
    /// Gear only: indices of the two coordinated joint records.
    pub gb: [u32; 2],
    /// Gear only: transmission ratio of `coord_a + ratio * coord_b = const`.
    pub ratio: f32,
    /// Gear only: step-start raw side coordinates (the unwrap reference).
    pub phase_raw: [f32; 2],
    /// Gear only: step-start continuous side coordinates (multi-turn aware).
    pub phase_cont: [f32; 2],
}

/// Check one joint's own invariants.
///
/// The body roster is not known at packing time, so endpoint bounds are
/// checked where it is: [`GpuContactScene::attach_joint_incidence`] builds the
/// CSR body→joint list (rejecting endpoints outside the roster), and
/// `validate_staged_systems` rejects a staged sweep whose joint endpoints or
/// CSR ranges do not match the systems (`JointBodyIndexOutOfBounds`,
/// `JointBodyMismatch`).
pub(super) fn validate_joint(joint: &GpuJoint) -> Result<(), GpuContactSceneError> {
    if joint.a == joint.b {
        return Err(GpuContactSceneError::SelfContact { body: joint.a });
    }
    f32_index(joint.a as usize, "joint.a")?;
    f32_index(joint.b as usize, "joint.b")?;
    Ok(())
}

impl GpuJoint {
    /// Bodies this record's row acts on.
    ///
    /// Every ordinary joint acts on its two endpoints. A gear holds no bodies
    /// of its own: its row coordinates two other joint records, so it acts on
    /// the deduplicated union of both sides' endpoints (up to four bodies).
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::GearReferenceOutOfRange`] when a gear
    /// references a missing joint record, or
    /// [`GpuContactSceneError::GearReferenceKind`] when a referenced record is
    /// not a revolute/prismatic joint.
    pub(crate) fn device_bodies(
        &self,
        joint: usize,
        joints: &[GpuJoint],
    ) -> Result<Vec<u32>, GpuContactSceneError> {
        if self.kind != GpuJointKind::Gear {
            return Ok(vec![self.a, self.b]);
        }
        let mut bodies = Vec::new();
        for (side, referenced) in self.gb.iter().copied().enumerate() {
            let record = joints.get(referenced as usize).ok_or(
                GpuContactSceneError::GearReferenceOutOfRange {
                    joint,
                    side,
                    referenced,
                },
            )?;
            if !matches!(
                record.kind,
                GpuJointKind::Revolute | GpuJointKind::Prismatic
            ) {
                return Err(GpuContactSceneError::GearReferenceKind {
                    joint,
                    side,
                    referenced,
                });
            }
            for body in [record.a, record.b] {
                if !bodies.contains(&body) {
                    bodies.push(body);
                }
            }
        }
        Ok(bodies)
    }
}

pub(super) fn write_joints(
    words: &mut [f32],
    joints_off: usize,
    joints: &[GpuJoint],
) -> Result<(), GpuContactSceneError> {
    for (index, joint) in joints.iter().enumerate() {
        let base = joints_off + index * JOINT_WORDS;
        words[base + JOINT_A] = f32_index(joint.a as usize, "joint.a")?;
        words[base + JOINT_B] = f32_index(joint.b as usize, "joint.b")?;
        words[base + JOINT_KIND] = joint.kind.code();
        for (offset, values) in [
            (JOINT_LA, joint.la),
            (JOINT_LB, joint.lb),
            (JOINT_DREF, joint.dref),
            (JOINT_AX_A, joint.ax_a),
            (JOINT_AX_B, joint.ax_b),
            (JOINT_BX_A, joint.bx_a),
            (JOINT_BX_B, joint.bx_b),
            (JOINT_LAM_L, joint.lam_l),
            (JOINT_PEN_L, joint.pen_l),
            (JOINT_LAM_A, joint.lam_a),
            (JOINT_PEN_A, joint.pen_a),
        ] {
            for lane in 0..values.len() {
                words[base + offset + lane] = values[lane];
            }
        }
        for lane in 0..joint.q_ref.len() {
            words[base + JOINT_QREF + lane] = joint.q_ref[lane];
        }
        let [lim_lo, lim_hi] = joint.lim.unwrap_or([0.0, -1.0]);
        let [mot_target, mot_max] = joint.motor.unwrap_or([0.0, 0.0]);
        words[base + JOINT_REF] = joint.ref_val;
        words[base + JOINT_LIM_LO] = lim_lo;
        words[base + JOINT_LIM_HI] = lim_hi;
        words[base + JOINT_MOT_TARGET] = mot_target;
        words[base + JOINT_MOT_MAX] = mot_max;
        words[base + JOINT_LIN_ROWS] = joint.kind.linear_rows();
        words[base + JOINT_ANG_ROWS] = joint.kind.angular_rows();
        words[base + JOINT_LIMIT_DUAL] = joint.limit_dual;
        words[base + JOINT_SPRING_STIFFNESS] = joint.spring_stiffness;
        words[base + JOINT_SPRING_DAMPING] = joint.spring_damping;
        words[base + JOINT_SPRING_MODEL] = match joint.spring_model {
            crate::joint::MotorModel::ForceBased => ornis_gpu_avbd::SPRING_MODEL_FORCE as f32,
            crate::joint::MotorModel::AccelerationBased => {
                ornis_gpu_avbd::SPRING_MODEL_ACCEL as f32
            }
        };
        words[base + JOINT_SUSP_FREQ] = joint.susp[0];
        words[base + JOINT_SUSP_DAMPING] = joint.susp[1];
        for (axis, config) in joint.six_lin.into_iter().enumerate() {
            write_axis_config(
                words,
                base + JOINT_SIX_LIN_CODE + axis,
                base + JOINT_SIX_LIN_MIN + axis,
                base + JOINT_SIX_LIN_MAX + axis,
                config,
            );
        }
        for (axis, config) in joint.six_ang.into_iter().enumerate() {
            write_axis_config(
                words,
                base + JOINT_SIX_ANG_CODE + axis,
                base + JOINT_SIX_ANG_MIN + axis,
                base + JOINT_SIX_ANG_MAX + axis,
                config,
            );
        }
        for (lane, value) in joint.sacc.iter().enumerate() {
            words[base + JOINT_SACC + lane] = *value;
        }
        write_gear_tail(words, base, joint)?;
    }
    Ok(())
}

/// Write the gear reference tail: coordinated joint indices, ratio and the
/// step-start phase memory. Zeroed for every other kind (fixed layout).
fn write_gear_tail(
    words: &mut [f32],
    base: usize,
    joint: &GpuJoint,
) -> Result<(), GpuContactSceneError> {
    for (lane, value) in joint.gb.iter().enumerate() {
        words[base + JOINT_GB + lane] = f32_index(*value as usize, "gear.gb")?;
    }
    words[base + JOINT_RATIO] = joint.ratio;
    for (lane, value) in joint.phase_raw.iter().enumerate() {
        words[base + JOINT_PHASE_RAW + lane] = *value;
    }
    for (lane, value) in joint.phase_cont.iter().enumerate() {
        words[base + JOINT_PHASE_CONT + lane] = *value;
    }
    Ok(())
}

/// Write one SixDof axis config: code plus the limit window (meaningful only
/// for limited axes, written anyway so the record layout is fixed).
fn write_axis_config(
    words: &mut [f32],
    code: usize,
    min: usize,
    max: usize,
    config: crate::joint::AxisConfig,
) {
    let (code_value, lo, hi) = match config {
        crate::joint::AxisConfig::Free => (ornis_gpu_avbd::SIX_AXIS_FREE, 0.0, 0.0),
        crate::joint::AxisConfig::Locked => (ornis_gpu_avbd::SIX_AXIS_LOCKED, 0.0, 0.0),
        crate::joint::AxisConfig::Limited { min, max } => {
            (ornis_gpu_avbd::SIX_AXIS_LIMITED, min, max)
        }
    };
    words[code] = code_value as f32;
    words[min] = lo;
    words[max] = hi;
}

impl GpuContactScene {
    /// Append the CSR body→joint incidence list after the joint records.
    ///
    /// `joints` must be exactly the records packed into this scene. Returns
    /// `(start, count)` per body, the range the kernel reads from each system
    /// record. The list is ordered by body; a joint appears once in the range
    /// of every body its row acts on (two endpoints, or up to four for a gear).
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::Adjacency`] when a joint endpoint is
    /// outside `bodies`, [`GpuContactSceneError::IndexNotExact`] when a joint
    /// index does not fit an exact `f32` lane, and the gear reference errors of
    /// [`GpuJoint::device_bodies`] for a malformed gear.
    pub fn attach_joint_incidence(
        &mut self,
        bodies: usize,
        joints: &[GpuJoint],
    ) -> Result<Vec<(u32, u32)>, GpuContactSceneError> {
        let mut incidences = Vec::new();
        for (index, joint) in joints.iter().enumerate() {
            for body in joint.device_bodies(index, joints)? {
                incidences.push((body, index as u32));
            }
        }
        let (order, ranges) =
            ornis_wgpu_backend::payload_adjacency(bodies, &incidences)?.into_parts();
        self.joint_incidence_off = self.words.len();
        self.joint_incidence = order.len();
        for index in order {
            self.words
                .push(f32_index(index as usize, "joint incidence")?);
        }
        // The element region is the tail of the scene (#350). M0 stages it
        // empty, so it starts where the joint incidence list ends.
        self.elements_off = self.words.len();
        self.element_incidence_off = self.words.len();
        Ok(ranges
            .into_iter()
            .map(|range| (range.start, range.count))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::avbd_scene::POINT_WORDS;
    use crate::gpu::{GpuContactPair, GpuContactScene, PAIR_WORDS};

    fn pair() -> GpuContactPair {
        GpuContactPair {
            a: 0,
            b: 1,
            n: [0.0, 1.0, 0.0],
            mu: [0.5, 0.5],
            gap: -0.01,
            point_start: 0,
            point_count: 1,
            t1: [1.0, 0.0, 0.0],
            mu_roll: 0.0,
            mu_spin: 0.0,
        }
    }

    use crate::gpu::avbd_scene::tests::point;

    fn joint(kind: GpuJointKind) -> GpuJoint {
        GpuJoint {
            a: 0,
            b: 1,
            kind,
            la: [0.1, 0.2, 0.3],
            lb: [-0.1, -0.2, -0.3],
            dref: [0.4, 0.5, 0.6],
            q_ref: [0.1, 0.2, 0.3, 0.9],
            ax_a: [0.0, 1.0, 0.0],
            ax_b: [0.0, 0.0, 1.0],
            ref_val: 0.25,
            lim: Some([-0.5, 0.75]),
            motor: Some([2.0, 30.0]),
            limit_dual: -7.0,
            spring_stiffness: 42.0,
            spring_damping: 3.0,
            spring_model: crate::joint::MotorModel::ForceBased,
            bx_a: [0.0, 0.0, 1.0],
            bx_b: [1.0, 0.0, 0.0],
            susp: [2.0, 0.5],
            six_lin: [
                crate::joint::AxisConfig::Locked,
                crate::joint::AxisConfig::Free,
                crate::joint::AxisConfig::Limited {
                    min: -1.0,
                    max: 2.0,
                },
            ],
            six_ang: [
                crate::joint::AxisConfig::Free,
                crate::joint::AxisConfig::Limited {
                    min: -0.2,
                    max: 0.4,
                },
                crate::joint::AxisConfig::Locked,
            ],
            sacc: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            lam_l: [-1.0, -2.0, -3.0],
            pen_l: [100.0, 200.0, 300.0],
            lam_a: [-4.0, -5.0, -6.0],
            pen_a: [400.0, 500.0, 600.0],
            gb: [0, 1],
            ratio: 2.5,
            phase_raw: [0.3, -0.4],
            phase_cont: [6.5, -6.9],
        }
    }

    #[test]
    fn pack_with_joints_preserves_metadata_and_dual_layout() {
        let scene =
            GpuContactScene::pack_with_joints(&[pair()], &[point()], &[joint(GpuJointKind::Fixed)])
                .expect("valid joint scene");
        let base = scene.joints_off;
        assert_eq!(base, PAIR_WORDS + POINT_WORDS);
        assert_eq!(scene.joints, 1);
        assert_eq!(scene.words.len(), base + JOINT_WORDS);
        assert_eq!(scene.words[base + JOINT_A], 0.0);
        assert_eq!(scene.words[base + JOINT_B], 1.0);
        assert_eq!(scene.words[base + JOINT_KIND], 1.0);
        for (offset, expected) in [
            (JOINT_LA, [0.1, 0.2, 0.3]),
            (JOINT_LB, [-0.1, -0.2, -0.3]),
            (JOINT_DREF, [0.4, 0.5, 0.6]),
            (JOINT_AX_A, [0.0, 1.0, 0.0]),
            (JOINT_AX_B, [0.0, 0.0, 1.0]),
            (JOINT_LAM_L, [-1.0, -2.0, -3.0]),
            (JOINT_PEN_L, [100.0, 200.0, 300.0]),
            (JOINT_LAM_A, [-4.0, -5.0, -6.0]),
            (JOINT_PEN_A, [400.0, 500.0, 600.0]),
        ] {
            for (lane, expected) in expected.iter().enumerate() {
                assert_eq!(scene.words[base + offset + lane], *expected);
            }
        }
        for lane in 0..joint(GpuJointKind::Fixed).q_ref.len() {
            assert_eq!(
                scene.words[base + JOINT_QREF + lane],
                joint(GpuJointKind::Fixed).q_ref[lane]
            );
        }
        assert_eq!(scene.words[base + JOINT_REF], 0.25);
        assert_eq!(scene.words[base + JOINT_LIM_LO], -0.5);
        assert_eq!(scene.words[base + JOINT_LIM_HI], 0.75);
        assert_eq!(scene.words[base + JOINT_MOT_TARGET], 2.0);
        assert_eq!(scene.words[base + JOINT_MOT_MAX], 30.0);
        assert_eq!(scene.words[base + JOINT_LIMIT_DUAL], -7.0);
        assert_eq!(scene.words[base + JOINT_SPRING_STIFFNESS], 42.0);
        assert_eq!(scene.words[base + JOINT_SPRING_DAMPING], 3.0);
        assert_eq!(
            scene.words[base + JOINT_SPRING_MODEL],
            ornis_gpu_avbd::SPRING_MODEL_FORCE as f32
        );
        assert_eq!(scene.words[base + JOINT_SUSP_FREQ], 2.0);
        assert_eq!(scene.words[base + JOINT_SUSP_DAMPING], 0.5);
        for (axis, expected) in [0.0, 0.0, 1.0].into_iter().enumerate() {
            assert_eq!(scene.words[base + JOINT_BX_A + axis], expected);
        }
        for (axis, expected) in [1.0, 0.0, 0.0].into_iter().enumerate() {
            assert_eq!(scene.words[base + JOINT_BX_B + axis], expected);
        }
        // Axis configs: locked/free/limited linear, free/limited/locked angular.
        for (axis, code) in [1.0, 0.0, 2.0].into_iter().enumerate() {
            assert_eq!(scene.words[base + JOINT_SIX_LIN_CODE + axis], code);
            assert_eq!(
                scene.words[base + JOINT_SIX_ANG_CODE + axis],
                [0.0, 2.0, 1.0][axis]
            );
        }
        assert_eq!(scene.words[base + JOINT_SIX_LIN_MIN + 2], -1.0);
        assert_eq!(scene.words[base + JOINT_SIX_LIN_MAX + 2], 2.0);
        assert_eq!(scene.words[base + JOINT_SIX_ANG_MIN + 1], -0.2);
        assert_eq!(scene.words[base + JOINT_SIX_ANG_MAX + 1], 0.4);
        for (lane, expected) in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].into_iter().enumerate() {
            assert_eq!(scene.words[base + JOINT_SACC + lane], expected);
        }
        assert_eq!(scene.words[base + JOINT_GB], 0.0);
        assert_eq!(scene.words[base + JOINT_GB + 1], 1.0);
        assert_eq!(scene.words[base + JOINT_RATIO], 2.5);
        assert_eq!(scene.words[base + JOINT_PHASE_RAW], 0.3);
        assert_eq!(scene.words[base + JOINT_PHASE_RAW + 1], -0.4);
        assert_eq!(scene.words[base + JOINT_PHASE_CONT], 6.5);
        assert_eq!(scene.words[base + JOINT_PHASE_CONT + 1], -6.9);
        // The gear tail occupies the record up to its last used lane; the
        // final word stays reserved for the next extension.
        assert_eq!(JOINT_PHASE_CONT + 1, JOINT_WORDS - 2);
    }

    #[test]
    fn kind_codes_row_counts_and_absent_slots_are_explicit() {
        let expected = [
            (GpuJointKind::Ball, 0.0, 3.0, 0.0),
            (GpuJointKind::Fixed, 1.0, 3.0, 3.0),
            (GpuJointKind::Revolute, 2.0, 3.0, 2.0),
            (GpuJointKind::Prismatic, 3.0, 2.0, 2.0),
            (GpuJointKind::Distance, 4.0, 1.0, 0.0),
            (GpuJointKind::Rope, 5.0, 1.0, 0.0),
            (GpuJointKind::Spring, 6.0, 1.0, 0.0),
            (GpuJointKind::Motor, 7.0, 0.0, 0.0),
            (GpuJointKind::Wheel, 8.0, 3.0, 2.0),
            (GpuJointKind::SixDof, 9.0, 3.0, 3.0),
            (
                GpuJointKind::Gear,
                ornis_gpu_avbd::JOINT_KIND_GEAR as f32,
                1.0,
                1.0,
            ),
        ];
        for (kind, code, linear, angular) in expected {
            let record = GpuJoint {
                lim: None,
                motor: None,
                ..joint(kind)
            };
            // A gear references two live joint records; give it one revolute
            // record for both sides so the reference validation has a target.
            let joints = if kind == GpuJointKind::Gear {
                vec![
                    GpuJoint {
                        kind: GpuJointKind::Revolute,
                        ..joint(GpuJointKind::Revolute)
                    },
                    GpuJoint {
                        gb: [0, 0],
                        ..record
                    },
                ]
            } else {
                vec![record]
            };
            let scene =
                GpuContactScene::pack_with_joints(&[], &[], &joints).expect("valid joint scene");
            let base = scene.joints_off + (joints.len() - 1) * JOINT_WORDS;
            assert_eq!(scene.words[base + JOINT_KIND], code, "{kind:?} kind code");
            assert_eq!(
                scene.words[base + JOINT_LIN_ROWS],
                linear,
                "{kind:?} linear rows"
            );
            assert_eq!(
                scene.words[base + JOINT_ANG_ROWS],
                angular,
                "{kind:?} angular rows"
            );
            // `lo > hi` encodes "no limit"; a zeroed motor carries no budget.
            assert!(scene.words[base + JOINT_LIM_LO] > scene.words[base + JOINT_LIM_HI]);
            assert_eq!(scene.words[base + JOINT_MOT_MAX], 0.0);
        }
    }

    #[test]
    fn joint_incidence_is_csr_indexed_per_body() {
        let joints = [
            joint(GpuJointKind::Ball),
            GpuJoint {
                a: 1,
                b: 2,
                ..joint(GpuJointKind::Fixed)
            },
            GpuJoint {
                a: 1,
                b: 2,
                ..joint(GpuJointKind::Ball)
            },
        ];
        let mut scene =
            GpuContactScene::pack_with_joints(&[], &[], &joints).expect("valid joint scene");
        let ranges = scene
            .attach_joint_incidence(3, &joints)
            .expect("endpoints are in the roster");
        assert_eq!(scene.joint_incidence, 2 * joints.len());
        let counts: Vec<_> = ranges.iter().map(|(_, count)| *count).collect();
        assert_eq!(counts, [1, 3, 2], "body 1 owns all three of its joints");
        for (body, &(start, count)) in ranges.iter().enumerate() {
            for entry in start..start + count {
                let index = scene.words[scene.joint_incidence_off + entry as usize] as usize;
                assert!(
                    joints[index].a as usize == body || joints[index].b as usize == body,
                    "body {body} entry {entry} names joint {index}"
                );
            }
        }
    }

    #[test]
    fn joint_incidence_rejects_endpoints_outside_the_roster() {
        let joints = [joint(GpuJointKind::Ball)];
        let mut scene =
            GpuContactScene::pack_with_joints(&[], &[], &joints).expect("valid joint scene");
        assert!(matches!(
            scene.attach_joint_incidence(1, &joints),
            Err(GpuContactSceneError::Adjacency(_))
        ));
    }
}
