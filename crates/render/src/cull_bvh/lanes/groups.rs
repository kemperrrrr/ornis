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
//! their spheres. The widened box is already the exact fit unless the old
//! lane held a face of the box that the new lane does not reach; only then
//! is the group listed, and [`LaneGroups::tighten`] refits it. Objects that
//! move inside their group's box, or slide along a shared face (equal
//! spheres on a floor), therefore list nothing.
//!
//! A box never holds a NaN: a lane with a non-finite center or radius gets
//! the open box (`-inf..+inf`), whose center is NaN, so
//! [`GroupBox::outside`] keeps it, and no `min`/`max` of a union sees a NaN
//! operand (their NaN handling differs between the scalar and SIMD paths).

use glam::{Vec3, Vec4};

use super::{Planes, SPHERE_LANES};

/// Slots per group: 32 scan blocks. The scan microbenchmark tried 64, 128,
/// and 256 slots; 256 was the fastest on both the coherent and the
/// shuffled layout.
pub(super) const GROUP_SLOTS: usize = 32 * SPHERE_LANES;

/// Inverse share of the groups one [`LaneGroups::tighten`] call refits at
/// most: a 1M-slot mirror whose every group was listed refits in about
/// 1 ms, so one call stays near a quarter of that.
const REFIT_SHARE: usize = 4;

/// Groups one [`LaneGroups::tighten`] call may always refit.
const REFIT_MIN: usize = 64;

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

    /// Widens the group of `slot` to hold `lane` (center x, y, z, radius),
    /// which replaces `old`; lists the group for a refit unless the
    /// widened box is still the exact fit.
    pub(super) fn replace(&mut self, slot: usize, old: [f32; 4], lane: [f32; 4]) {
        let group = slot / GROUP_SLOTS;
        let (held, new) = (self.boxes[group], GroupBox::of_lane(lane));
        self.boxes[group] = held.union(new);
        self.list_loose(group, held.keeps_faces(GroupBox::of_lane(old), new));
    }

    /// Lists `group` for a refit, once, unless its box `fits` already.
    fn list_loose(&mut self, group: usize, fits: bool) {
        if !fits && !std::mem::replace(&mut self.listed[group], true) {
            self.loose.push(group as u32);
        }
    }

    /// Refits the listed groups, oldest first: at most a
    /// [`REFIT_SHARE`]-th of all groups (and at least [`REFIT_MIN`]) per
    /// call, so a frame that moves a little of everything pays a bounded
    /// share of a full refit; the rest stay correct, only wider, until a
    /// later call.
    pub(super) fn tighten(&mut self, columns: [&[f32]; 4]) {
        let budget = (self.boxes.len() / REFIT_SHARE).max(REFIT_MIN);
        let refits = budget.min(self.loose.len());
        let (boxes, listed) = (&mut self.boxes, &mut self.listed);
        self.loose.drain(..refits).for_each(|group| {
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
    #[cfg(test)]
    const EMPTY: Self = Self {
        min: Vec3::INFINITY,
        max: Vec3::NEG_INFINITY,
    };

    /// The box of every point: its center is NaN, so it is never skipped.
    const OPEN: Self = Self {
        min: Vec3::NEG_INFINITY,
        max: Vec3::INFINITY,
    };

    /// The box of one lane (center x, y, z and radius), or [`Self::OPEN`]
    /// for a non-finite center or radius (the always-visible lane of the
    /// mirror has an infinite radius).
    fn of_lane([x, y, z, radius]: [f32; 4]) -> Self {
        let center = Vec3::new(x, y, z);
        match center.is_finite() && radius.is_finite() {
            true => Self {
                min: center - radius,
                max: center + radius,
            },
            false => Self::OPEN,
        }
    }

    /// Whether this fitted box, widened by `new`, is still the exact fit
    /// once `new` replaces the lane box `old`: every face `old` reached,
    /// `new` reaches too (the faces `old` did not reach are held by other
    /// lanes).
    fn keeps_faces(self, old: Self, new: Self) -> bool {
        let low = old.min.cmpgt(self.min) | new.min.cmple(self.min);
        let high = old.max.cmplt(self.max) | new.max.cmpge(self.max);
        (low & high).all()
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
        let center = self.min.midpoint(self.max);
        let extent = self.max - center;
        let normal = plane.truncate();
        let reach = normal.abs().dot(extent);
        let magnitude = normal.abs().dot(center.abs() + extent) + plane.w.abs();
        let pad = magnitude * f32::EPSILON * GROUP_PAD_ULPS;
        normal.dot(center) + plane.w + reach < -pad
    }

    /// The box of the mirror lanes of `columns` (center x, y, z and
    /// radius): the union of their [`Self::of_lane`] boxes. Mirror lanes
    /// have a finite center and a radius that is finite or `+inf` (the
    /// always-visible lane), so `center ± radius` is never NaN and the
    /// per-axis bounds equal that union exactly.
    fn of_lanes(columns: [&[f32]; 4]) -> Self {
        let [x, y, z, r] = columns.map(|column| column.as_chunks::<SPHERE_LANES>());
        let blocks =
            (0..r.0.len()).map(|block| [&x.0[block], &y.0[block], &z.0[block], &r.0[block]]);
        let mut bounds = LaneBounds::EMPTY;
        blocks.for_each(|block| bounds.add(block));
        let fitted = bounds.reduce();
        let tail = columns.map(|column| &column[r.0.len() * SPHERE_LANES..]);
        (0..r.1.len())
            .map(|lane| Self::of_lane(tail.map(|column| column[lane])))
            .fold(fitted, Self::union)
    }
}

/// Running per-lane bounds of a box fit: the least `center - radius` and
/// the greatest `center + radius` of each axis, [`SPHERE_LANES`] lanes at
/// a time (compare-and-select on NaN-free mirror lanes, so one pass over
/// the four columns vectorizes).
struct LaneBounds {
    /// Least `center - radius` per axis and lane.
    low: [[f32; SPHERE_LANES]; 3],
    /// Greatest `center + radius` per axis and lane.
    high: [[f32; SPHERE_LANES]; 3],
}

impl LaneBounds {
    /// The bounds of no lane.
    const EMPTY: Self = Self {
        low: [[f32::INFINITY; SPHERE_LANES]; 3],
        high: [[f32::NEG_INFINITY; SPHERE_LANES]; 3],
    };

    /// Grows the bounds by one block of center x, y, z and radius lanes.
    fn add(&mut self, [x, y, z, r]: [&[f32; SPHERE_LANES]; 4]) {
        for (axis, center) in [x, y, z].into_iter().enumerate() {
            let (low, high) = (&mut self.low[axis], &mut self.high[axis]);
            for lane in 0..SPHERE_LANES {
                let (near, far) = (center[lane] - r[lane], center[lane] + r[lane]);
                low[lane] = if near < low[lane] { near } else { low[lane] };
                high[lane] = if far > high[lane] { far } else { high[lane] };
            }
        }
    }

    /// The box over every lane added.
    fn reduce(&self) -> GroupBox {
        let least = self
            .low
            .map(|lanes| lanes.into_iter().fold(f32::INFINITY, f32::min));
        let most = self
            .high
            .map(|lanes| lanes.into_iter().fold(f32::NEG_INFINITY, f32::max));
        GroupBox {
            min: Vec3::from_array(least),
            max: Vec3::from_array(most),
        }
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

    /// Columns (x, y, z, radius) of `count` unit spheres along x, one per
    /// unit.
    fn unit_row(count: usize) -> [Vec<f32>; 4] {
        let x = (0..count).map(|slot| slot as f32).collect();
        [x, vec![0.0; count], vec![0.0; count], vec![1.0; count]]
    }

    #[test]
    fn widened_groups_hold_their_spheres_until_refitted() {
        // Two groups of unit spheres along x: 0..GROUP_SLOTS, then the rest.
        let [mut x, y, z, r] = unit_row(GROUP_SLOTS + 3);
        let mut groups = LaneGroups::default();
        groups.rebuild([&x, &y, &z, &r]);
        assert_eq!(groups.boxes.len(), 2);
        let mut beyond = [Vec4::ZERO; 6];
        beyond[0] = Vec4::new(1.0, 0.0, 0.0, -(GROUP_SLOTS as f32 + 1.5));
        assert!(groups.culls(0, &beyond) && !groups.culls(1, &beyond));
        // Slot 5 jumps past the plane: its group is kept at once. The
        // widened box is the exact fit (slot 5 held no face, and the new
        // lane holds the new max face), so nothing is listed; slot 6 slides
        // along the y and z faces every lane shares and lists nothing.
        let lane = |x: f32| [x, 0.0, 0.0, 1.0];
        x[5] = 1000.0;
        groups.replace(5, lane(5.0), lane(x[5]));
        groups.replace(6, lane(6.0), lane(x[6]));
        assert!(groups.loose.is_empty());
        assert_eq!(groups.boxes[0], fit([&x, &y, &z, &r], 0));
        assert!(!groups.culls(0, &beyond));
        // Back home, slot 5 leaves the max face it held: the group stays
        // kept until it is refitted, then it is culled again.
        x[5] = 5.0;
        groups.replace(5, lane(1000.0), lane(x[5]));
        groups.replace(5, lane(x[5]), lane(x[5]));
        assert_eq!(groups.loose, [0], "listed once");
        assert!(!groups.culls(0, &beyond));
        groups.tighten([&x, &y, &z, &r]);
        assert!(groups.loose.is_empty() && !groups.listed[0]);
        assert_eq!(groups.boxes[0], fit([&x, &y, &z, &r], 0));
        assert!(groups.culls(0, &beyond));
        // The lane holding the min x face lists the group when it moves in.
        x[0] = 50.0;
        groups.replace(0, lane(0.0), lane(x[0]));
        assert_eq!(groups.loose, [0]);
    }

    #[test]
    fn a_tighten_call_refits_a_bounded_share_oldest_first() {
        let groups = 8 * REFIT_MIN;
        let [mut x, y, z, r] = unit_row(groups * GROUP_SLOTS);
        let mut lanes = LaneGroups::default();
        lanes.rebuild([&x, &y, &z, &r]);
        // The first lane of every group (it holds the min x face) moves in.
        for group in (0..groups).rev() {
            let slot = group * GROUP_SLOTS;
            x[slot] += 2.0;
            lanes.replace(
                slot,
                [x[slot] - 2.0, 0.0, 0.0, 1.0],
                [x[slot], 0.0, 0.0, 1.0],
            );
        }
        assert_eq!(lanes.loose.len(), groups);
        let budget = (groups / REFIT_SHARE).max(REFIT_MIN);
        lanes.tighten([&x, &y, &z, &r]);
        assert_eq!(lanes.loose.len(), groups - budget);
        let oldest = (groups - budget..groups).map(|group| group as u32);
        assert!(oldest.clone().all(|group| !lanes.listed[group as usize]));
        let refitted = oldest.map(|group| group as usize);
        assert!(
            refitted
                .into_iter()
                .all(|g| lanes.boxes[g] == fit([&x, &y, &z, &r], g))
        );
        while !lanes.loose.is_empty() {
            lanes.tighten([&x, &y, &z, &r]);
        }
        assert!((0..groups).all(|g| lanes.boxes[g] == fit([&x, &y, &z, &r], g)));
    }

    #[test]
    fn the_column_fit_is_the_union_of_the_lane_boxes() {
        for count in [1, 7, 8, 9, 100, GROUP_SLOTS] {
            let x: Vec<f32> = (0..count).map(|i| (i * 37 % 101) as f32 - 50.0).collect();
            let y: Vec<f32> = (0..count).map(|i| (i * 13 % 17) as f32).collect();
            let z: Vec<f32> = (0..count).map(|i| -((i * 7 % 23) as f32)).collect();
            let mut r: Vec<f32> = (0..count).map(|i| (i % 5) as f32 * 0.5).collect();
            let union = |r: &[f32]| {
                (0..count)
                    .map(|i| GroupBox::of_lane([x[i], y[i], z[i], r[i]]))
                    .fold(GroupBox::EMPTY, GroupBox::union)
            };
            assert_eq!(GroupBox::of_lanes([&x, &y, &z, &r]), union(&r), "{count}");
            // The always-visible lane (origin, +inf) opens the fit too.
            r[count / 2] = f32::INFINITY;
            assert_eq!(GroupBox::of_lanes([&x, &y, &z, &r]), union(&r), "{count}");
            assert_eq!(union(&r), GroupBox::OPEN);
        }
    }

    #[test]
    fn non_finite_lanes_open_their_group() {
        let plane = Vec4::new(1.0, 0.0, 0.0, -10.0);
        let far = GroupBox::of_lane([0.0, 0.0, 0.0, 1.0]);
        assert!(far.outside(plane));
        for lane in [
            [f32::NAN, 0.0, 0.0, 1.0],
            [0.0, f32::INFINITY, 0.0, 1.0],
            [0.0, 0.0, f32::NEG_INFINITY, 1.0],
            [0.0, 0.0, 0.0, f32::NAN],
            [0.0, 0.0, 0.0, f32::INFINITY],
        ] {
            let open = GroupBox::of_lane(lane);
            assert_eq!(open, GroupBox::OPEN, "{lane:?}");
            // In any position of a group, before or after finite lanes.
            for boxes in [[far, open, far], [open, far, far], [far, far, open]] {
                let group = boxes.into_iter().fold(GroupBox::EMPTY, GroupBox::union);
                assert!(!group.outside(plane), "{lane:?} {boxes:?}");
            }
        }
        // Overflowing finite lanes give infinite faces, never NaN ones.
        let huge = GroupBox::of_lane([3e38, -3e38, 3e38, 1e38]);
        assert!(!huge.min.is_nan() && !huge.max.is_nan());
        assert!(!far.union(huge).outside(Vec4::new(1.0, 0.0, 0.0, 0.0)));
    }
}
