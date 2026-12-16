//! Packed Ball/Fixed joint metadata and dual-state layout for AVBD scenes.
//!
//! Contacts and joints share one upload token and buffer. This module owns the
//! joint record ABI while `avbd_scene` owns the surrounding pair/point packing.

use super::avbd_scene::{GpuContactSceneError, f32_index};

/// Words per packed Ball/Fixed joint record.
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

/// Joint kinds whose complete dual state can be updated on the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuJointKind {
    /// Three linear anchor constraints; no angular equality rows.
    Ball,
    /// Three linear and three angular equality constraints.
    Fixed,
}

/// One Ball/Fixed joint and all metadata needed by its device dual update.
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
    /// Linear dual multipliers.
    pub lam_l: [f32; 3],
    /// Linear penalties.
    pub pen_l: [f32; 3],
    /// Angular dual multipliers.
    pub lam_a: [f32; 3],
    /// Angular penalties.
    pub pen_a: [f32; 3],
}

pub(super) fn validate_joint(joint: &GpuJoint) -> Result<(), GpuContactSceneError> {
    if joint.a == joint.b {
        return Err(GpuContactSceneError::SelfContact { body: joint.a });
    }
    f32_index(joint.a as usize, "joint.a")?;
    f32_index(joint.b as usize, "joint.b")?;
    Ok(())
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
        words[base + JOINT_KIND] = match joint.kind {
            GpuJointKind::Ball => 0.0,
            GpuJointKind::Fixed => 1.0,
        };
        for (offset, values) in [
            (JOINT_LA, joint.la),
            (JOINT_LB, joint.lb),
            (JOINT_DREF, joint.dref),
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
    }
    Ok(())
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
            lam_l: [-1.0, -2.0, -3.0],
            pen_l: [100.0, 200.0, 300.0],
            lam_a: [-4.0, -5.0, -6.0],
            pen_a: [400.0, 500.0, 600.0],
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
    }
}
