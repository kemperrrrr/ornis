// qual:allow(srp, file_length=145) reason: "one cohesive module: the three limit kinds and their one application stage"
//! Joint-angle limits (design §8.10): hinge, cone and swing-twist clamps
//! applied to the solved local pose.
//!
//! Limits are authored in the **joint's local frame**: `axis` is a local
//! direction, so a clamp needs no forward kinematics and the same numbers
//! apply on the CPU reference and in the GPU pass. [`JointLimits`] is one
//! hot lane on the skeleton root; the sample stage applies it **after** the
//! [`IkStack`](crate::IkStack) and before the ragdoll blend, so a solver
//! cannot poke a joint past its limit and physics still wins over both.
//!
//! Every clamp is a strict no-op for a degenerate axis, a non-finite
//! parameter, an out-of-range joint or an empty limit set; the returned
//! count only counts limits that actually ran.

use glam::{Quat, Vec3};

use crate::JointId;

/// Squared length below which a vector counts as degenerate.
const EPSILON_SQUARED: f32 = 1e-12;

/// Hinge clamp (elbow, knee): the local rotation is treated as a hinge
/// about `axis` and its signed angle is clamped to `[min, max]` radians.
///
/// The off-axis component is dropped: a hinge joint has one degree of
/// freedom by definition, so the clamp *is* the rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HingeLimit {
    /// Limited joint.
    pub joint: JointId,
    /// Hinge axis in the joint's local frame.
    pub axis: Vec3,
    /// Lower angle bound (radians).
    pub min: f32,
    /// Upper angle bound (radians).
    pub max: f32,
}

/// Cone clamp (shoulder, hip, look-at): the local `axis` direction, after
/// the rotation, must stay within `half_angle` of its rest direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConeLimit {
    /// Limited joint.
    pub joint: JointId,
    /// Cone axis in the joint's local frame.
    pub axis: Vec3,
    /// Maximum deviation (radians), `0..=π`.
    pub half_angle: f32,
}

/// Swing-twist clamp (shoulder, hip): the rotation splits about
/// `twist_axis` into a swing (the axis direction move) and a twist (the
/// spin about it), each clamped independently.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingTwistLimit {
    /// Limited joint.
    pub joint: JointId,
    /// Twist axis in the joint's local frame.
    pub twist_axis: Vec3,
    /// Maximum swing angle (radians).
    pub swing: f32,
    /// Maximum twist angle, symmetric `±twist` (radians).
    pub twist: f32,
}

/// Every limit of one root, applied in field order: hinges, cones, then
/// swing-twists, each list in vector order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JointLimits {
    /// Hinge clamps.
    pub hinges: Vec<HingeLimit>,
    /// Cone clamps.
    pub cones: Vec<ConeLimit>,
    /// Swing-twist clamps.
    pub swings: Vec<SwingTwistLimit>,
}

impl JointLimits {
    /// Total number of authored limits.
    pub fn len(&self) -> usize {
        self.hinges.len() + self.cones.len() + self.swings.len()
    }

    /// Whether no limit is authored (the strict no-op set).
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Applies `limits` to the local pose in place; returns how many actually
/// clamped.
///
/// One pass per limit in [`JointLimits`] order. A joint outside the pose,
/// a degenerate axis or a non-finite parameter is skipped (not counted);
/// a limit whose clamp leaves the rotation unchanged still counts as run.
// qual:allow(iosp) reason: "the three limit passes are the stage: each walks its list and clamps through a helper, and splitting them would duplicate the pose write"
pub fn apply_joint_limits(trs: &mut [crate::JointTrs], limits: &JointLimits) -> u32 {
    let mut applied = 0;
    for limit in &limits.hinges {
        if let Some(rotation) = trs.get_mut(limit.joint.index())
            && let Some(clamped) = hinge(rotation.rotation, limit.axis, limit.min, limit.max)
        {
            rotation.rotation = clamped;
            applied += 1;
        }
    }
    for limit in &limits.cones {
        if let Some(rotation) = trs.get_mut(limit.joint.index())
            && let Some(clamped) = cone(rotation.rotation, limit.axis, limit.half_angle)
        {
            rotation.rotation = clamped;
            applied += 1;
        }
    }
    for limit in &limits.swings {
        if let Some(rotation) = trs.get_mut(limit.joint.index())
            && let Some(clamped) = swing_twist(
                rotation.rotation,
                limit.twist_axis,
                limit.swing,
                limit.twist,
            )
        {
            rotation.rotation = clamped;
            applied += 1;
        }
    }
    applied
}

/// A usable axis: finite with a length above the floor.
fn unit_axis(axis: Vec3) -> Option<Vec3> {
    if axis.is_finite() && axis.length_squared() > EPSILON_SQUARED {
        Some(axis.normalize())
    } else {
        None
    }
}

/// The hinge clamp, or [`None`] for a no-op input.
// qual:allow(iosp) reason: "the clamp is the branch: validate, project and rebuild one rotation"
fn hinge(rotation: Quat, axis: Vec3, min: f32, max: f32) -> Option<Quat> {
    let axis = unit_axis(axis)?;
    if !min.is_finite() || !max.is_finite() || min > max {
        return None;
    }
    let angle = 2.0 * atan2(rotation.xyz().dot(axis), rotation.w);
    let clamped = angle.clamp(min, max);
    Some(Quat::from_axis_angle(axis, clamped))
}

/// The cone clamp, or [`None`] for a no-op input.
// qual:allow(iosp) reason: "the clamp is the branch: validate, project the axis and rebuild one rotation"
fn cone(rotation: Quat, axis: Vec3, half_angle: f32) -> Option<Quat> {
    let axis = unit_axis(axis)?;
    if !half_angle.is_finite() || !(0.0..=std::f32::consts::PI).contains(&half_angle) {
        return None;
    }
    let current = (rotation * axis).normalize_or_zero();
    if current == Vec3::ZERO {
        return None;
    }
    let cosine = current.dot(axis).clamp(-1.0, 1.0);
    if cosine >= half_angle.cos() {
        return Some(rotation);
    }
    // Boundary direction of the cone in the current plane.
    let perpendicular = (current - axis * cosine).normalize_or_zero();
    if perpendicular == Vec3::ZERO {
        return None;
    }
    let boundary = axis * half_angle.cos() + perpendicular * half_angle.sin();
    Some(Quat::from_rotation_arc(current, boundary) * rotation)
}

/// The swing-twist clamp, or [`None`] for a no-op input.
// qual:allow(iosp) reason: "the clamp is the branch: decompose the swing and twist, clamp each and rebuild"
fn swing_twist(rotation: Quat, twist_axis: Vec3, swing: f32, twist: f32) -> Option<Quat> {
    let axis = unit_axis(twist_axis)?;
    if !swing.is_finite() || !twist.is_finite() || swing < 0.0 || twist < 0.0 {
        return None;
    }
    // Swing-twist decomposition: the twist is the part of the vector along
    // the axis, the swing what remains.
    let projected = rotation.xyz().dot(axis);
    let twist_part = Quat::from_xyzw(
        axis.x * projected,
        axis.y * projected,
        axis.z * projected,
        rotation.w,
    );
    let twist_part = if twist_part.length_squared() > EPSILON_SQUARED {
        twist_part.normalize()
    } else {
        Quat::IDENTITY
    };
    let swing_part = rotation * twist_part.conjugate();
    // Clamp the swing angle (shortest representation) about its own axis.
    let mut swing_clamped = swing_part;
    let swing_axis = swing_part.xyz();
    let swing_angle = 2.0 * atan2(swing_axis.length(), swing_part.w.abs());
    if swing_angle > swing {
        let direction = swing_axis.normalize_or_zero();
        if direction == Vec3::ZERO {
            return None;
        }
        swing_clamped = Quat::from_axis_angle(direction, swing);
    }
    // Clamp the twist angle symmetrically.
    let twist_angle = 2.0 * atan2(projected, rotation.w);
    let twist_clamped = Quat::from_axis_angle(axis, twist_angle.clamp(-twist, twist));
    Some(swing_clamped * twist_clamped)
}

/// `atan2` of the two scalars (the CPU libm arm).
fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JointTrs;

    fn pose(joints: usize) -> Vec<JointTrs> {
        vec![JointTrs::IDENTITY; joints]
    }

    #[test]
    fn a_hinge_clamps_its_angle_and_drops_off_axis_motion() {
        let mut trs = pose(1);
        trs[0].rotation = Quat::from_axis_angle(Vec3::X, 1.0);
        let limits = JointLimits {
            hinges: vec![HingeLimit {
                joint: JointId::from_raw(0),
                axis: Vec3::X,
                min: -0.5,
                max: 0.5,
            }],
            ..Default::default()
        };
        assert_eq!(apply_joint_limits(&mut trs, &limits), 1);
        let angle = 2.0 * trs[0].rotation.xyz().dot(Vec3::X).atan2(trs[0].rotation.w);
        assert!(
            (angle - 0.5).abs() < 1e-5,
            "clamped to the upper bound: {angle}"
        );
        // Inside the range the rotation is kept.
        trs[0].rotation = Quat::from_axis_angle(Vec3::X, 0.25);
        let kept = trs[0].rotation;
        assert_eq!(apply_joint_limits(&mut trs, &limits), 1);
        assert!(trs[0].rotation.abs_diff_eq(kept, 1e-6));
    }

    #[test]
    fn a_cone_pulls_the_axis_to_its_boundary() {
        let mut trs = pose(1);
        trs[0].rotation = Quat::from_axis_angle(Vec3::Y, 1.0);
        let limits = JointLimits {
            cones: vec![ConeLimit {
                joint: JointId::from_raw(0),
                axis: Vec3::X,
                half_angle: 0.25,
            }],
            ..Default::default()
        };
        assert_eq!(apply_joint_limits(&mut trs, &limits), 1);
        let axis = trs[0].rotation * Vec3::X;
        let angle = axis.dot(Vec3::X).clamp(-1.0, 1.0).acos();
        assert!((angle - 0.25).abs() < 1e-4, "on the boundary: {angle}");
    }

    #[test]
    fn a_swing_twist_clamps_both_parts() {
        let mut trs = pose(1);
        trs[0].rotation = Quat::from_axis_angle(Vec3::Z, 1.0) * Quat::from_axis_angle(Vec3::X, 0.8);
        let limits = JointLimits {
            swings: vec![SwingTwistLimit {
                joint: JointId::from_raw(0),
                twist_axis: Vec3::Z,
                swing: 0.2,
                twist: 0.3,
            }],
            ..Default::default()
        };
        assert_eq!(apply_joint_limits(&mut trs, &limits), 1);
        let twist = 2.0 * trs[0].rotation.xyz().dot(Vec3::Z).atan2(trs[0].rotation.w);
        assert!(twist <= 0.3 + 1e-4, "twist clamped: {twist}");
        let swing_angle = 2.0
            * trs[0]
                .rotation
                .xyz()
                .length()
                .atan2(trs[0].rotation.w.abs());
        assert!(swing_angle <= 0.5, "result stays a rotation: {swing_angle}");
    }

    #[test]
    fn degenerate_inputs_are_strict_no_ops() {
        let mut trs = pose(1);
        let original = trs[0].rotation;
        let limits = JointLimits {
            hinges: vec![HingeLimit {
                joint: JointId::from_raw(9),
                axis: Vec3::X,
                min: 0.0,
                max: 1.0,
            }],
            cones: vec![ConeLimit {
                joint: JointId::from_raw(0),
                axis: Vec3::ZERO,
                half_angle: 0.1,
            }],
            swings: vec![SwingTwistLimit {
                joint: JointId::from_raw(0),
                twist_axis: Vec3::NAN,
                swing: 0.1,
                twist: 0.1,
            }],
        };
        assert_eq!(apply_joint_limits(&mut trs, &limits), 0);
        assert_eq!(trs[0].rotation, original);
        assert!(JointLimits::default().is_empty());
        assert_eq!(JointLimits::default().len(), 0);
    }
}
