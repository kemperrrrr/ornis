//! Spine and tail curves (design §8.11): a chain-wide bend distributed by a
//! falloff curve, optionally shaped by a trilinear 3D table.
//!
//! [`SpineCurve`] rotates every joint of a chain (`root..=end`) around one
//! model-space axis, parent first, with the total `angle` split across the
//! chain by a normalized share profile. The profile is `t²` (a whip: the
//! tip moves most) or, when the root carries a [`SpineLut`], a trilinear
//! lookup at `(t, |angle|/π, 0.5)` clamped to `[0, 1]`.
//!
//! Both stages are deterministic, allocation-free when the caller reuses the
//! FK scratch, and strict no-ops for a degenerate axis, a non-finite angle,
//! a broken chain or weight `0`; the returned count names the joints that
//! were actually written.

use glam::{Quat, Vec3};

use crate::{FkScratch, JointId, JointTrs, MAX_JOINTS};

/// Squared length below which an axis counts as degenerate.
const EPSILON_SQUARED: f32 = 1e-12;
/// Middle coordinate of the LUT probe (the reserved z axis).
const LUT_MID: f32 = 0.5;

/// One spine/tail curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpineCurve {
    /// Chain base (spine root / tail base).
    pub root: JointId,
    /// Chain end, inclusive (head of the tail / neck).
    pub end: JointId,
    /// Bend axis in the model space of the skeleton root.
    pub axis: Vec3,
    /// Total bend over the whole chain, radians (the shares sum to it).
    pub angle: f32,
    /// Blend strength in `[0, 1]`.
    pub weight: crate::Clamped01,
}

/// The curves of one root, applied after [`JointLimits`](crate::JointLimits).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpineCurves {
    /// Curves in application order.
    pub curves: Vec<SpineCurve>,
}

impl SpineCurves {
    /// Whether no curve is authored.
    pub fn is_empty(&self) -> bool {
        self.curves.is_empty()
    }
}

/// A 3D lookup table sampled trilinearly by the curves of one root.
///
/// `values` is dense `x + dims[0]·(y + dims[1]·z)`, the layout the GPU kernel
/// reads from the effector word stream. Dimensions are clamped to at least
/// one and the sample is clamped to the table (never out of bounds).
#[derive(Debug, Clone, PartialEq)]
pub struct SpineLut {
    /// Table dimensions `[x, y, z]`.
    pub dims: [u32; 3],
    /// Dense table values (`dims[0]·dims[1]·dims[2]` entries).
    pub values: Vec<f32>,
}

impl SpineLut {
    /// Default table edge (a 4×4×4 table is 64 floats, small enough to ride
    /// the effector stream as four records).
    pub const DEFAULT_DIMS: [u32; 3] = [4, 4, 4];

    /// Builds a table with the default dimensions from dense values.
    pub fn new(values: Vec<f32>) -> Self {
        Self {
            dims: Self::DEFAULT_DIMS,
            values,
        }
    }

    /// Number of entries the dimensions describe.
    pub fn len(&self) -> usize {
        self.dims.iter().map(|d| *d as usize).product()
    }

    /// Whether the table holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// One entry, clamped to the table.
    fn at(&self, x: u32, y: u32, z: u32) -> f32 {
        let (dx, dy, dz) = (
            self.dims[0].max(1),
            self.dims[1].max(1),
            self.dims[2].max(1),
        );
        let index = x.min(dx - 1) + dx * (y.min(dy - 1) + dy * z.min(dz - 1));
        self.values.get(index as usize).copied().unwrap_or(0.0)
    }

    /// Trilinearly samples `point` in `[0, 1]³`, clamped.
    ///
    /// A table whose values do not cover the dimensions reads as zero
    /// outside the staged range (the extraction stages the dense table).
    pub fn sample(&self, point: Vec3) -> f32 {
        let (dx, dy, dz) = (
            self.dims[0].max(1),
            self.dims[1].max(1),
            self.dims[2].max(1),
        );
        let span = |axis: f32, size: u32| -> (u32, u32, f32) {
            let scaled = axis.clamp(0.0, 1.0) * (size - 1) as f32;
            let floor = scaled.floor();
            let low = (floor as u32).min(size - 1);
            let high = (low + 1).min(size - 1);
            (low, high, scaled - floor)
        };
        let (x0, x1, tx) = span(point.x, dx);
        let (y0, y1, ty) = span(point.y, dy);
        let (z0, z1, tz) = span(point.z, dz);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let below = mix(
            mix(self.at(x0, y0, z0), self.at(x1, y0, z0), tx),
            mix(self.at(x0, y1, z0), self.at(x1, y1, z0), tx),
            ty,
        );
        let above = mix(
            mix(self.at(x0, y0, z1), self.at(x1, y0, z1), tx),
            mix(self.at(x0, y1, z1), self.at(x1, y1, z1), tx),
            ty,
        );
        mix(below, above, tz)
    }
}

/// Applies every curve of `curves` to the local pose; returns how many
/// joints were written.
///
/// One curve at a time, parent first, FK refreshed before each joint (the
/// same order the GPU pass walks). `lut` (the root's table) shapes the share
/// profile; without it the profile is `t²`.
// qual:allow(iosp) reason: "the stage: walk every curve and write each chain, which is a call per curve between two guards"
pub fn apply_spine_curves(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    curves: &SpineCurves,
    lut: Option<&SpineLut>,
    fk: &mut FkScratch,
) -> u32 {
    let mut written = 0;
    for curve in &curves.curves {
        written += apply_curve(trs, parents, curve, lut, fk);
    }
    written
}

/// One curve: collect the chain root→end, normalize the shares and write
/// each joint in parent-first order.
// qual:allow(iosp) reason: "the curve: chain walk, share normalization and the parent-first write loop, each step a helper call"
fn apply_curve(
    trs: &mut [JointTrs],
    parents: &[Option<JointId>],
    curve: &SpineCurve,
    lut: Option<&SpineLut>,
    fk: &mut FkScratch,
) -> u32 {
    let axis = curve.axis;
    if !axis.is_finite()
        || axis.length_squared() <= EPSILON_SQUARED
        || !curve.angle.is_finite()
        || curve.weight.get() <= 0.0
    {
        return 0;
    }
    let axis = axis.normalize();
    let (root, end) = (curve.root.index(), curve.end.index());
    if root >= trs.len() || end >= trs.len() || root == end {
        return 0;
    }
    // The chain, end first (the parent walk), then reversed for the writes.
    let mut chain = [0usize; MAX_JOINTS];
    let mut count = 0usize;
    let mut cursor = Some(end);
    let mut found_root = false;
    while let Some(joint) = cursor {
        if joint >= trs.len() || count >= MAX_JOINTS {
            return 0;
        }
        chain[count] = joint;
        count += 1;
        if joint == root {
            found_root = true;
            break;
        }
        cursor = parents[joint].map(JointId::index);
    }
    if !found_root || count < 2 {
        return 0;
    }
    // Shares from the profile, normalized so the chain bends by `angle`.
    let mut shares = [0.0f32; MAX_JOINTS];
    let mut total = 0.0f32;
    for (slot, share) in shares.iter_mut().enumerate().take(count) {
        // `chain` is end-first: the tip is slot 0, the root slot count-1, so
        // `t` grows root → tip and the whip loads the far joints.
        let t = (count - slot) as f32 / count as f32;
        let raw = match lut {
            Some(lut) => lut
                .sample(Vec3::new(
                    t,
                    (curve.angle.abs() / std::f32::consts::PI).min(1.0),
                    LUT_MID,
                ))
                .max(0.0),
            None => t * t,
        };
        *share = raw;
        total += raw;
    }
    if total <= 0.0 || !total.is_finite() {
        return 0;
    }
    let weight = curve.weight.get();
    let mut written = 0;
    for slot in 0..count {
        // Parent first: `chain` is end-first, so walk it backwards.
        let joint = chain[count - 1 - slot];
        let share = shares[count - 1 - slot] / total;
        if share <= 0.0 {
            continue;
        }
        crate::ik_solve::fk_model(trs, parents, fk);
        let parent = crate::ik_solve::parent_model_rot(&fk.model_rot[..], parents, joint);
        let delta = Quat::from_axis_angle(axis, curve.angle * share);
        let solved = parent.inverse() * delta * parent * trs[joint].rotation;
        trs[joint].rotation = if weight >= 1.0 {
            solved
        } else {
            trs[joint].rotation.slerp(solved, weight)
        };
        written += 1;
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Clamped01;

    fn chain(joints: usize) -> (Vec<JointTrs>, Vec<Option<JointId>>) {
        (
            vec![JointTrs::IDENTITY; joints],
            (0..joints)
                .map(|index| {
                    if index == 0 {
                        None
                    } else {
                        Some(JointId::from_raw((index - 1) as u32))
                    }
                })
                .collect(),
        )
    }

    fn curve(angle: f32) -> SpineCurve {
        SpineCurve {
            root: JointId::from_raw(0),
            end: JointId::from_raw(3),
            axis: Vec3::Z,
            angle,
            weight: Clamped01::ONE,
        }
    }

    #[test]
    fn the_curve_distributes_the_total_bend_and_keeps_bone_lengths() {
        let (mut trs, parents) = chain(4);
        let mut fk = FkScratch::default();
        let curves = SpineCurves {
            curves: vec![curve(1.0)],
        };
        assert_eq!(
            apply_spine_curves(&mut trs, &parents, &curves, None, &mut fk),
            4
        );
        // Every joint took a share of the total: the rotations sum to the
        // angle in a straight chain (each local rotation is around +Z).
        let sum: f32 = trs
            .iter()
            .map(|trs| 2.0 * trs.rotation.z.atan2(trs.rotation.w))
            .sum();
        assert!((sum - 1.0).abs() < 1e-4, "distributed {sum} of 1.0");
        // The whip profile gives the tip the largest share.
        let angle = |trs: &JointTrs| 2.0 * trs.rotation.z.atan2(trs.rotation.w);
        assert!(angle(&trs[3]) > angle(&trs[0]));
    }

    #[test]
    fn a_lut_replaces_the_profile_and_clamps() {
        // A constant table: every joint gets the same share.
        let lut = SpineLut::new(vec![1.0; 64]);
        assert_eq!(lut.len(), 64);
        assert!(!lut.is_empty());
        assert_eq!(lut.sample(Vec3::splat(0.5)), 1.0);
        // Out-of-table samples clamp.
        assert_eq!(lut.sample(Vec3::splat(9.0)), 1.0);
        assert_eq!(lut.sample(Vec3::splat(-9.0)), 1.0);
        let (mut trs, parents) = chain(4);
        let mut fk = FkScratch::default();
        let curves = SpineCurves {
            curves: vec![curve(1.0)],
        };
        assert_eq!(
            apply_spine_curves(&mut trs, &parents, &curves, Some(&lut), &mut fk),
            4
        );
        let angle = |trs: &JointTrs| 2.0 * trs.rotation.z.atan2(trs.rotation.w);
        for index in 1..4 {
            assert!(
                (angle(&trs[index]) - angle(&trs[0])).abs() < 1e-5,
                "constant LUT gives equal shares"
            );
        }
    }

    #[test]
    fn degenerate_inputs_are_strict_no_ops() {
        let (mut trs, parents) = chain(4);
        let mut fk = FkScratch::default();
        let curves = SpineCurves {
            curves: vec![
                SpineCurve {
                    axis: Vec3::ZERO,
                    ..curve(1.0)
                },
                SpineCurve {
                    angle: f32::NAN,
                    ..curve(1.0)
                },
                SpineCurve {
                    weight: Clamped01::new(0.0),
                    ..curve(1.0)
                },
                SpineCurve {
                    end: JointId::from_raw(0),
                    ..curve(1.0)
                },
                SpineCurve {
                    end: JointId::from_raw(9),
                    ..curve(1.0)
                },
            ],
        };
        assert_eq!(
            apply_spine_curves(&mut trs, &parents, &curves, None, &mut fk),
            0
        );
        assert!(trs.iter().all(|trs| *trs == JointTrs::IDENTITY));
        assert!(SpineCurves::default().is_empty());
    }
}
