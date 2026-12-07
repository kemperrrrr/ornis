//! Group boxes of the sphere mirror ([`super::SphereLanes`]): one
//! axis-aligned box over the spheres of every [`GROUP_SLOTS`] consecutive
//! slots, so a frustum scan skips a whole group that lies outside one
//! plane — the two-level (group, then instance) culling of production
//! engines, without a tree to keep balanced. Slots that are near each
//! other in the instance order (a spawn loop, a tile, a level chunk) share
//! tight boxes: a 1M-sphere grid scans about 30x faster than lane by lane.
//! An incoherent (shuffled) order culls no group and costs about 6% more.
//!
//! A replaced lane widens its group box at once, so the boxes always hold
//! their spheres; [`LaneGroups::tighten`] refits the widened groups.

use glam::{Vec3, Vec4};

use super::Planes;

/// Slots per group: 32 scan blocks (of the group sizes 64, 128, and 256
/// the fastest on both the coherent and the shuffled benchmark layout).
pub(super) const GROUP_SLOTS: usize = 32 * super::SPHERE_LANES;

/// Group boxes of a sphere mirror (see the module docs).
#[derive(Debug, Clone, Default)]
pub(super) struct LaneGroups {
    /// Box of every group.
    boxes: Vec<GroupBox>,
    /// Groups widened since they were last fitted.
    loose: Vec<u32>,
    /// Whether each group is listed in [`Self::loose`].
    listed: Vec<bool>,
}

impl LaneGroups {
    /// Fits a box to every group of `columns` (center x, y, z, radius).
    pub(super) fn rebuild(&mut self, columns: [&[f32]; 4]) {
        let groups = columns[3].len().div_ceil(GROUP_SLOTS);
        self.boxes.clear();
        self.boxes
            .extend((0..groups).map(|group| fit(columns, group)));
        self.loose.clear();
        self.listed.clear();
        self.listed.resize(groups, false);
    }

    /// Widens the group of `slot` to hold `lane` (center x, y, z, radius).
    pub(super) fn widen(&mut self, slot: usize, lane: [f32; 4]) {
        let group = slot / GROUP_SLOTS;
        self.boxes[group] = self.boxes[group].union(GroupBox::of_lane(lane));
        self.list_loose(group);
    }

    /// Lists `group` as widened, once.
    fn list_loose(&mut self, group: usize) {
        if !std::mem::replace(&mut self.listed[group], true) {
            self.loose.push(group as u32);
        }
    }

    /// Refits the box of every group widened since its last fit.
    pub(super) fn tighten(&mut self, columns: [&[f32]; 4]) {
        let (boxes, listed) = (&mut self.boxes, &mut self.listed);
        self.loose.drain(..).for_each(|group| {
            boxes[group as usize] = fit(columns, group as usize);
            listed[group as usize] = false;
        });
    }

    /// Whether every sphere of `group` lies outside one of `planes` (as
    /// the scan gets them), so the scan can skip the group.
    pub(super) fn culls(&self, group: usize, planes: &Planes) -> bool {
        planes.iter().any(|&plane| self.boxes[group].outside(plane))
    }
}

/// The box of the lanes of `group` in `columns`.
fn fit(columns: [&[f32]; 4], group: usize) -> GroupBox {
    let first = group * GROUP_SLOTS;
    let end = columns[3].len().min(first + GROUP_SLOTS);
    GroupBox::of_lanes(columns.map(|column| &column[first..end]))
}

/// Units of `f32` roundoff a skipped box keeps between itself and the
/// plane, per unit of the magnitudes the test sums: covers the rounding of
/// this test, of the scalar sphere test of every member, and the `1 ± ulp`
/// length of a normalized plane normal, so every sphere of a skipped group
/// also fails [`crate::camera::Frustum::sphere_visible`].
const GROUP_PAD_ULPS: f32 = 16.0;

/// Axis-aligned box over the spheres of one group.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GroupBox {
    min: Vec3,
    max: Vec3,
}

impl GroupBox {
    /// The box of no sphere: the identity of [`Self::union`].
    const EMPTY: Self = Self {
        min: Vec3::INFINITY,
        max: Vec3::NEG_INFINITY,
    };

    /// The box of one stored lane (center x, y, z and radius; the
    /// always-visible lane has an infinite radius, so an infinite box that
    /// is never skipped).
    fn of_lane([x, y, z, radius]: [f32; 4]) -> Self {
        let center = Vec3::new(x, y, z);
        Self {
            min: center - radius,
            max: center + radius,
        }
    }

    /// The smallest box holding both.
    fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    /// Whether every point of the box lies outside `plane` (normalized, or
    /// the zero plane of a non-finite one) by more than the roundoff pad.
    /// A NaN anywhere (the infinite box, an overflowing center) keeps the
    /// group.
    fn outside(self, plane: Vec4) -> bool {
        let center = (self.min + self.max) * 0.5;
        let extent = (self.max - self.min) * 0.5;
        let normal = plane.truncate();
        let reach = normal.abs().dot(extent);
        let magnitude = normal.abs().dot(center.abs() + extent) + plane.w.abs();
        let pad = magnitude * f32::EPSILON * GROUP_PAD_ULPS;
        normal.dot(center) + plane.w + reach < -pad
    }

    /// The box of the lanes of `columns` (center x, y, z and radius).
    fn of_lanes(columns: [&[f32]; 4]) -> Self {
        let [x, y, z, r] = columns;
        (0..r.len())
            .map(|lane| Self::of_lane([x[lane], y[lane], z[lane], r[lane]]))
            .fold(Self::EMPTY, Self::union)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_grow_contain_and_skip_only_far_outside() {
        let a = GroupBox::of_lane([0.0, 0.0, 0.0, 1.0]);
        let b = GroupBox::of_lane([4.0, 0.0, 0.0, 0.5]);
        let both = a.union(b);
        assert_eq!(GroupBox::EMPTY.union(a), a);
        assert_eq!(
            GroupBox::of_lanes([&[0.0, 4.0], &[0.0, 0.0], &[0.0, 0.0], &[1.0, 0.5]]),
            both
        );
        // x >= 10 keeps nothing of the box (max x 4.5): skipped.
        assert!(both.outside(Vec4::new(1.0, 0.0, 0.0, -10.0)));
        // x >= 4.5 touches it: kept.
        assert!(!both.outside(Vec4::new(1.0, 0.0, 0.0, -4.5)));
        // The zero plane and the always-visible lane never skip.
        assert!(!both.outside(Vec4::ZERO));
        let infinite = GroupBox::of_lane([0.0, 0.0, 0.0, f32::INFINITY]);
        assert!(!infinite.outside(Vec4::new(1.0, 0.0, 0.0, -10.0)));
        assert!(
            !both
                .union(infinite)
                .outside(Vec4::new(1.0, 0.0, 0.0, -10.0))
        );
    }

    #[test]
    fn widened_groups_hold_their_spheres_until_refitted() {
        // Two groups of unit spheres along x: 0..GROUP_SLOTS, then the rest.
        let count = GROUP_SLOTS + 3;
        let mut x: Vec<f32> = (0..count).map(|slot| slot as f32).collect();
        let (y, z, r) = (vec![0.0; count], vec![0.0; count], vec![1.0; count]);
        let mut groups = LaneGroups::default();
        groups.rebuild([&x, &y, &z, &r]);
        assert_eq!(groups.boxes.len(), 2);
        let mut beyond = [Vec4::ZERO; 6];
        beyond[0] = Vec4::new(1.0, 0.0, 0.0, -(GROUP_SLOTS as f32 + 1.5));
        assert!(groups.culls(0, &beyond) && !groups.culls(1, &beyond));
        // Slot 5 jumps past the plane: its group is kept at once ...
        x[5] = 1000.0;
        groups.widen(5, [x[5], 0.0, 0.0, 1.0]);
        groups.widen(6, [x[6], 0.0, 0.0, 1.0]);
        assert_eq!(groups.loose, [0]);
        assert!(!groups.culls(0, &beyond));
        groups.tighten([&x, &y, &z, &r]);
        assert!(groups.loose.is_empty() && !groups.listed[0]);
        assert!(!groups.culls(0, &beyond));
        // ... and culled again once it is back and the group refitted.
        x[5] = 5.0;
        groups.widen(5, [x[5], 0.0, 0.0, 1.0]);
        assert!(!groups.culls(0, &beyond));
        groups.tighten([&x, &y, &z, &r]);
        assert!(groups.culls(0, &beyond));
    }
}
