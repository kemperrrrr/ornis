//! Structure-of-arrays sphere mirror and its vectorized frustum scan
//! ([`SphereLanes`]): the linear path of the renderer's frame culling
//! (#337 review F-04, F-05).
//!
//! The scan tests [`SPHERE_LANES`] spheres per step with a branch-free
//! mask the compiler turns into SIMD compares, and lists exactly the slots
//! [`Frustum::sphere_visible`] keeps: every input it treats as "never cull"
//! (a non-finite center or radius, a negative radius) is stored as an
//! always-visible lane, a non-finite plane is replaced by a plane every
//! stored lane passes, and the plane distance is evaluated in the same
//! operation order, so the lists are bit-for-bit those of the scalar test
//! (and of [`super::CullBvh`]).
//!
//! Every [`GROUP_SLOTS`] consecutive slots also keep a box over their
//! spheres ([`groups`]); the scan skips a group whose box lies outside one
//! plane (padded by the roundoff of the sphere test, so the lists do not
//! change) and, inside a block, stops at the plane that drops all eight
//! lanes.
//!
//! [`SphereLanes::scan_parallel`] splits a large scan into
//! [`PARALLEL_SCAN_CHUNK`]-slot ranges on the rayon pool and concatenates
//! them in order — the same list, the way production engines spread frustum
//! culling over worker threads. On wasm (no rayon threads, like the ECS
//! executor) the ranges run one after another.

use std::ops::Range;

use glam::{Vec3, Vec4};
#[cfg(not(target_family = "wasm"))]
use rayon::prelude::*;

use crate::camera::Frustum;

mod groups;

use groups::{GROUP_SLOTS, LaneGroups};

/// Spheres one scan step tests at once (one AVX or two SSE / NEON registers).
pub const SPHERE_LANES: usize = 8;

/// Kept slots [`SphereLanes::scan_parallel`] hands one task at the least
/// (a whole number of [`SPHERE_LANES`] blocks): about 10 µs of scan, well
/// above the cost of handing a task to the pool.
pub const PARALLEL_SCAN_CHUNK: usize = 16 * 1024;

/// Columns of one scan block: center x, y, z and radius.
const COLUMNS: usize = 4;

/// One scan block: [`COLUMNS`] columns of [`SPHERE_LANES`] lanes.
type Block = [[f32; SPHERE_LANES]; COLUMNS];

/// Planes of a frustum.
type Planes = [Vec4; 6];

/// The lane stored for `sphere`: the sphere itself, or the always-visible
/// lane (origin, infinite radius) for an input
/// [`Frustum::sphere_visible`] never culls.
fn lane_of((center, radius): (Vec3, f32)) -> [f32; COLUMNS] {
    let valid = center.is_finite() && radius.is_finite() && radius >= 0.0;
    match valid {
        true => [center.x, center.y, center.z, radius],
        false => [0.0, 0.0, 0.0, f32::INFINITY],
    }
}

/// `plane`, or the zero plane for a non-finite one: every stored lane has
/// a finite center and a non-negative radius, so it passes the zero plane
/// exactly like [`Frustum::sphere_visible`] skips the non-finite one.
fn scan_plane(plane: Vec4) -> Vec4 {
    match plane.is_finite() {
        true => plane,
        false => Vec4::ZERO,
    }
}

/// `range` clamped to `len`, split at the end of its whole
/// [`SPHERE_LANES`] blocks: `(start, full, end)`.
fn split_range(range: Range<usize>, len: usize) -> (usize, usize, usize) {
    let end = range.end.min(len);
    let start = range.start.min(end);
    (start, end - (end - start) % SPHERE_LANES, end)
}

/// The groups `range` (clamped to `len`) overlaps, each with its part of
/// `range`.
fn group_segments(range: Range<usize>, len: usize) -> impl Iterator<Item = (usize, Range<usize>)> {
    let end = range.end.min(len);
    let start = range.start.min(end);
    (start / GROUP_SLOTS..end.div_ceil(GROUP_SLOTS)).map(move |group| {
        let first = group * GROUP_SLOTS;
        (group, first.max(start)..end.min(first + GROUP_SLOTS))
    })
}

/// Appends the slots of `columns` (whole [`SPHERE_LANES`] blocks of center
/// x, y, z and radius, slot `first` at index `0`) that pass every plane.
/// A lane is dropped only when its signed distance to a plane lies below
/// `-radius`; a NaN distance keeps it, as the scalar `distance < -radius`
/// test does. The per-plane mask stays branch-free so it vectorizes; the
/// block stops at the first plane that drops every lane (about 40% faster
/// on a 1M-sphere scan than testing all six) and pushes its kept lanes
/// from a bit mask.
fn scan_blocks(planes: &Planes, columns: [&[f32]; COLUMNS], first: usize, out: &mut Vec<u32>) {
    let [x, y, z, r] = columns.map(|column| column.as_chunks::<SPHERE_LANES>().0);
    for block in 0..r.len() {
        let (x, y, z, r) = (&x[block], &y[block], &z[block], &r[block]);
        let mut keep = [true; SPHERE_LANES];
        for plane in planes {
            for lane in 0..SPHERE_LANES {
                let distance = plane.x * x[lane] + plane.y * y[lane] + plane.z * z[lane] + plane.w;
                keep[lane] &= distance >= -r[lane] || distance.is_nan();
            }
            if keep == [false; SPHERE_LANES] {
                break;
            }
        }
        let mut mask = keep.iter().enumerate().fold(0_u32, |mask, (lane, &keep)| {
            mask | (u32::from(keep) << lane)
        });
        let start = (first + block * SPHERE_LANES) as u32;
        while mask != 0 {
            out.push(start + mask.trailing_zeros());
            mask &= mask - 1;
        }
    }
}

/// Tasks of a scan whose kept groups hold `kept` slots on a pool of
/// `threads` threads: one per thread, each with a [`PARALLEL_SCAN_CHUNK`]
/// of kept slots at the least. Under two the scan stays on the calling
/// thread (one task would only add the hand-off). One task per thread,
/// not per chunk: a dense view of 100k slots in seven 16k tasks on four
/// threads lost to the serial scan (#233 review F1).
fn scan_tasks(kept: usize, threads: usize) -> usize {
    (kept / PARALLEL_SCAN_CHUNK).min(threads)
}

/// The cut ranges of the slots below `slots` in `parts`, one task each (on
/// the rayon pool off wasm), concatenated into `out`. The task lists
/// follow the task count, so they shrink with the pool and the view.
fn scan_cut(
    lanes: &SphereLanes,
    planes: &Planes,
    slots: usize,
    parts: &mut ScanParts,
    out: &mut Vec<u32>,
) {
    let ScanParts {
        kept, cuts, lists, ..
    } = parts;
    let (kept, cuts) = (&*kept, &*cuts);
    lists.resize_with(cuts.len() + 1, Vec::new);
    // Each task pushes into a list moved onto its own stack: the list
    // headers sit side by side in `lists`, and a push per kept slot to a
    // shared cache line (false sharing) cost a dense view more than the
    // pool saved.
    let task = |(index, slot): (usize, &mut Vec<u32>)| {
        let mut list = std::mem::take(slot);
        list.clear();
        let start = index.checked_sub(1).map_or(0, |cut| cuts[cut]);
        let end = cuts.get(index).copied().unwrap_or(slots);
        lanes.scan_kept(planes, start..end, kept, &mut list);
        *slot = list;
    };
    #[cfg(not(target_family = "wasm"))]
    lists.par_iter_mut().enumerate().for_each(task);
    #[cfg(target_family = "wasm")]
    lists.iter_mut().enumerate().for_each(task);
    lists.iter().for_each(|list| out.extend_from_slice(list));
}

/// Threads of the rayon pool the parallel scan runs on (the global pool
/// the ECS executor shares; `RAYON_NUM_THREADS` sizes it).
#[cfg(not(target_family = "wasm"))]
fn pool_threads() -> usize {
    rayon::current_num_threads()
}

/// No rayon threads on wasm: the parallel scan stays on the calling thread.
#[cfg(target_family = "wasm")]
fn pool_threads() -> usize {
    1
}

/// Reusable scratch of [`SphereLanes::scan_parallel`]: the groups a view
/// keeps, the task ranges, and the per-task slot lists.
#[derive(Debug, Clone, Default)]
pub struct ScanParts {
    /// Whether the view keeps each group (the group test runs once per
    /// view, for the decision and for every task).
    kept: Vec<bool>,
    /// First slot of every task after the first.
    cuts: Vec<usize>,
    /// Slot list of each task, concatenated in order.
    lists: Vec<Vec<u32>>,
    /// Tasks of the last [`SphereLanes::scan_parallel`] (`0` when it stayed
    /// on the calling thread).
    tasks: usize,
}

impl ScanParts {
    /// Tasks the last [`SphereLanes::scan_parallel`] handed to the rayon
    /// pool: `0` when it stayed on the calling thread (the view keeps under
    /// two [`PARALLEL_SCAN_CHUNK`]s or the pool has one thread), one per
    /// task range otherwise. The in-run wall-clock gate reads it to tell a
    /// real parallel scan from the identical single-thread one before it
    /// compares `auto` against `linear`.
    #[doc(hidden)]
    pub fn tasks(&self) -> usize {
        self.tasks
    }
}

/// Structure-of-arrays copy of a sphere array, scanned against frusta
/// [`SPHERE_LANES`] slots at a time (see the module docs).
#[derive(Debug, Clone, Default)]
pub struct SphereLanes {
    /// Center x of every slot.
    x: Vec<f32>,
    /// Center y of every slot.
    y: Vec<f32>,
    /// Center z of every slot.
    z: Vec<f32>,
    /// Radius of every slot (`+inf` for an always-visible slot).
    r: Vec<f32>,
    /// Box over every [`GROUP_SLOTS`] slots.
    groups: LaneGroups,
}

impl SphereLanes {
    /// Lanes of `spheres`.
    #[must_use]
    pub fn from_spheres(spheres: &[(Vec3, f32)]) -> Self {
        let mut lanes = Self::default();
        lanes.rebuild(spheres);
        lanes
    }

    /// Slots mirrored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.r.len()
    }

    /// Whether no slot is mirrored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.r.is_empty()
    }

    /// Replaces every lane with the spheres of `spheres`.
    pub fn rebuild(&mut self, spheres: &[(Vec3, f32)]) {
        let columns = [&mut self.x, &mut self.y, &mut self.z, &mut self.r];
        for column in columns {
            column.clear();
            column.reserve(spheres.len());
        }
        spheres.iter().for_each(|&sphere| {
            let [x, y, z, r] = lane_of(sphere);
            self.x.push(x);
            self.y.push(y);
            self.z.push(z);
            self.r.push(r);
        });
        self.groups.rebuild([&self.x, &self.y, &self.z, &self.r]);
    }

    /// Replaces the lane of `slot` (below [`Self::len`]) with `sphere`.
    /// Its group box widens at once; [`Self::tighten`] refits it.
    pub fn set(&mut self, slot: usize, sphere: (Vec3, f32)) {
        let lane = lane_of(sphere);
        let old = [self.x[slot], self.y[slot], self.z[slot], self.r[slot]];
        [self.x[slot], self.y[slot], self.z[slot], self.r[slot]] = lane;
        self.groups.replace(slot, old, lane);
    }

    /// Refits the group boxes [`Self::set`] widened, so groups a sphere
    /// left can be skipped again: the oldest first, at most a quarter of
    /// all groups per call (a frame that moves a little of everything
    /// pays a bounded refit; the rest follow on later calls). The lists
    /// never depend on it, only the scan time; call it once after a batch
    /// of updates.
    pub fn tighten(&mut self) {
        self.groups.tighten([&self.x, &self.y, &self.z, &self.r]);
    }

    /// Writes into `out` the ascending slots below `limit` (clamped to
    /// [`Self::len`]) whose sphere touches `frustum`: exactly the slots
    /// [`Frustum::sphere_visible`] keeps.
    pub fn scan(&self, frustum: &Frustum, limit: usize, out: &mut Vec<u32>) {
        out.clear();
        self.scan_range(frustum, 0..limit, out);
    }

    /// Appends to `out` the ascending slots of `range` (clamped to
    /// [`Self::len`]) whose sphere touches `frustum`; disjoint ranges can be
    /// scanned on separate threads and concatenated in order. Groups whose
    /// box lies outside a plane are skipped whole.
    pub fn scan_range(&self, frustum: &Frustum, range: Range<usize>, out: &mut Vec<u32>) {
        let planes = frustum.planes().map(scan_plane);
        group_segments(range, self.len())
            .filter(|&(group, _)| !self.groups.culls(group, &planes))
            .for_each(|(_, segment)| self.scan_segment(&planes, segment, out));
    }

    /// Appends the slots of `range` (clamped to [`Self::len`]) that pass
    /// every plane of `planes`, block by block.
    fn scan_segment(&self, planes: &Planes, range: Range<usize>, out: &mut Vec<u32>) {
        let (start, full, end) = split_range(range, self.len());
        let [x, y, z, r] = self.columns().map(|column| &column[start..full]);
        scan_blocks(planes, [x, y, z, r], start, out);
        (full..end).step_by(SPHERE_LANES).for_each(|first| {
            let [x, y, z, r] = self.tail_block(first, end);
            scan_blocks(planes, [&x, &y, &z, &r], first, out);
        });
    }

    /// [`Self::scan`] spread over the rayon pool: the slots below `limit`
    /// split into one range per thread, each holding about the same kept
    /// slots, scanned as separate tasks, then concatenated in order into
    /// `out` — exactly the list of [`Self::scan`]. The group test runs
    /// once, into `parts`; the scan stays on the calling thread unless the
    /// kept groups hold two [`PARALLEL_SCAN_CHUNK`]s and the pool has a
    /// second thread: a view of a corner of a large scene is a few
    /// microseconds of work, less than waking the pool.
    pub fn scan_parallel(
        &self,
        frustum: &Frustum,
        limit: usize,
        parts: &mut ScanParts,
        out: &mut Vec<u32>,
    ) {
        let slots = limit.min(self.len());
        let planes = frustum.planes().map(scan_plane);
        out.clear();
        let kept = self.keep_groups(&planes, slots, &mut parts.kept);
        match scan_tasks(kept, pool_threads()) {
            0 | 1 => {
                parts.tasks = 0;
                self.scan_kept(&planes, 0..slots, &parts.kept, out);
            }
            tasks => {
                parts.tasks = tasks;
                self.cut_tasks(slots, (kept, tasks), parts);
                scan_cut(self, &planes, slots, parts, out);
            }
        }
    }

    /// Flags in `kept` the groups below `slots` no plane of `planes` culls
    /// whole; returns the slots they hold.
    fn keep_groups(&self, planes: &Planes, slots: usize, kept: &mut Vec<bool>) -> usize {
        kept.clear();
        let groups = 0..slots.div_ceil(GROUP_SLOTS);
        kept.extend(groups.map(|group| !self.groups.culls(group, planes)));
        group_segments(0..slots, self.len())
            .filter(|&(group, _)| kept[group])
            .map(|(_, segment)| segment.len())
            .sum()
    }

    /// Appends the slots of `range` in the `kept` groups that pass every
    /// plane of `planes`.
    fn scan_kept(&self, planes: &Planes, range: Range<usize>, kept: &[bool], out: &mut Vec<u32>) {
        group_segments(range, self.len())
            .filter(|&(group, _)| kept[group])
            .for_each(|(_, segment)| self.scan_segment(planes, segment, out));
    }

    /// Cuts the slots below `slots`, whose kept groups hold `kept` slots,
    /// into `tasks` ranges at group bounds, each holding about
    /// `kept / tasks` kept slots.
    fn cut_tasks(&self, slots: usize, (kept, tasks): (usize, usize), parts: &mut ScanParts) {
        let share = kept.div_ceil(tasks);
        let ScanParts {
            kept: flags, cuts, ..
        } = parts;
        let mut held = 0;
        cuts.clear();
        cuts.extend(
            group_segments(0..slots, self.len()).filter_map(|(group, segment)| {
                let before = held / share;
                held += usize::from(flags[group]) * segment.len();
                (held / share > before).then_some(segment.end)
            }),
        );
        cuts.truncate(tasks - 1);
    }

    /// The four columns, in [`Block`] order.
    fn columns(&self) -> [&[f32]; COLUMNS] {
        [&self.x, &self.y, &self.z, &self.r]
    }

    /// The partial block of the slots `first..end` (fewer than
    /// [`SPHERE_LANES`]); the lanes past `end` get a radius of `-inf`,
    /// which every plane drops.
    fn tail_block(&self, first: usize, end: usize) -> Block {
        let mut block = [[0.0; SPHERE_LANES]; COLUMNS];
        block[COLUMNS - 1] = [f32::NEG_INFINITY; SPHERE_LANES];
        let count = end - first;
        let columns = [&self.x, &self.y, &self.z, &self.r];
        for (lanes, column) in block.iter_mut().zip(columns) {
            lanes[..count].copy_from_slice(&column[first..end]);
        }
        block
    }
}

#[cfg(test)]
mod tests {
    use glam::Mat4;
    use proptest::prelude::*;

    use super::*;

    /// 60° perspective view-projection from `eye` toward the origin.
    fn view_proj(eye: Vec3) -> Mat4 {
        let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        let projection =
            glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 1.5, 0.1, 50.0);
        projection * view
    }

    /// Slots of `spheres` the scalar test keeps.
    fn scalar(spheres: &[(Vec3, f32)], frustum: &Frustum, range: Range<usize>) -> Vec<u32> {
        range
            .filter(|&slot| frustum.sphere_visible(spheres[slot].0, spheres[slot].1))
            .map(|slot| slot as u32)
            .collect()
    }

    /// A line of spheres across the view, plus every degenerate input.
    fn spheres() -> Vec<(Vec3, f32)> {
        let mut spheres: Vec<(Vec3, f32)> = (0..61)
            .map(|index| {
                let x = index as f32 * 1.7 - 50.0;
                (
                    Vec3::new(x, (index % 5) as f32 - 2.0, -(index % 7) as f32),
                    0.4 + (index % 3) as f32,
                )
            })
            .collect();
        spheres.extend([
            (Vec3::new(f32::NAN, 0.0, 0.0), 1.0),
            (Vec3::new(0.0, f32::INFINITY, 0.0), 1.0),
            (Vec3::new(400.0, 0.0, 0.0), f32::NAN),
            (Vec3::new(400.0, 0.0, 0.0), -1.0),
            (Vec3::new(400.0, 0.0, 0.0), f32::INFINITY),
            (Vec3::new(3e38, -3e38, 3e38), 0.0),
        ]);
        spheres
    }

    #[test]
    fn scan_lists_exactly_what_the_scalar_test_keeps() {
        let spheres = spheres();
        let lanes = SphereLanes::from_spheres(&spheres);
        assert_eq!(lanes.len(), spheres.len());
        for eye in [
            Vec3::new(0.0, 3.0, 20.0),
            Vec3::new(-30.0, 2.0, 5.0),
            Vec3::new(0.0, 0.0, -90.0),
        ] {
            let frustum = Frustum::from_view_proj_padded(&view_proj(eye), 16.0);
            for limit in [0, 5, 8, 9, 40, spheres.len(), spheres.len() + 3] {
                let mut out = vec![u32::MAX];
                lanes.scan(&frustum, limit, &mut out);
                let expected = scalar(&spheres, &frustum, 0..limit.min(spheres.len()));
                assert_eq!(out, expected, "eye {eye}, limit {limit}");
            }
            let mut parts = Vec::new();
            lanes.scan_range(&frustum, 0..13, &mut parts);
            lanes.scan_range(&frustum, 13..spheres.len(), &mut parts);
            assert_eq!(parts, scalar(&spheres, &frustum, 0..spheres.len()));
        }
    }

    /// `count` spheres on a grid around the origin, every 37th degenerate.
    fn grid_spheres(count: usize) -> Vec<(Vec3, f32)> {
        (0..count)
            .map(|index| {
                let (x, z) = ((index % 400) as f32, (index / 400) as f32);
                match index % 37 {
                    0 => (Vec3::new(x, 0.0, z), f32::NAN),
                    _ => (Vec3::new(x * 0.5 - 100.0, 0.0, z * 0.5 - 100.0), 0.3),
                }
            })
            .collect()
    }

    #[test]
    fn parallel_scan_lists_exactly_what_the_scan_lists() {
        let spheres = grid_spheres(5 * PARALLEL_SCAN_CHUNK + 13);
        let lanes = SphereLanes::from_spheres(&spheres);
        let mut parts = ScanParts::default();
        for eye in [Vec3::new(0.0, 30.0, 20.0), Vec3::new(-90.0, 5.0, -90.0)] {
            let frustum = Frustum::from_view_proj_padded(&view_proj(eye), 16.0);
            for limit in [
                0,
                2 * PARALLEL_SCAN_CHUNK - 1,
                2 * PARALLEL_SCAN_CHUNK,
                3 * PARALLEL_SCAN_CHUNK + 5,
                spheres.len() + 8,
            ] {
                let mut expected = Vec::new();
                lanes.scan(&frustum, limit, &mut expected);
                let mut out = vec![u32::MAX];
                lanes.scan_parallel(&frustum, limit, &mut parts, &mut out);
                assert_eq!(out, expected, "eye {eye}, limit {limit}");
            }
        }
        if pool_threads() > 1 {
            assert!(parts.tasks() >= 2, "the pool scanned in tasks");
        }
    }

    /// A row-major grid of spheres around the origin (coherent groups),
    /// then a group of spheres grazing each plane of `frustum` from
    /// outside, a few float steps from the scalar test's threshold.
    fn grazing_scene(frustum: &Frustum) -> Vec<(Vec3, f32)> {
        let side = 128;
        let mut spheres: Vec<(Vec3, f32)> = (0..side * side)
            .map(|index| {
                let (x, z) = ((index % side) as f32, (index / side) as f32);
                let radius = [0.0, 0.25, 1.0][index % 3];
                (Vec3::new(x - 64.0, 0.0, z - 64.0), radius)
            })
            .collect();
        for plane in frustum.planes() {
            let normal = plane.truncate();
            let along = normal.any_orthonormal_vector();
            spheres.extend((0..GROUP_SLOTS).map(|index| {
                let radius = 0.5 + (index % 5) as f32;
                let gap = radius * (1.0 + (index % 7) as f32 * 1e-7);
                let center = -normal * (plane.w + gap) + along * (index / 7) as f32 * 0.01;
                (center, radius)
            }));
        }
        spheres
    }

    #[test]
    fn group_skips_keep_the_lists_exact() {
        let eye = Vec3::new(10.0, 30.0, 40.0);
        let frustum = Frustum::from_view_proj_padded(&view_proj(eye), 16.0);
        let mut spheres = grazing_scene(&frustum);
        let mut lanes = SphereLanes::from_spheres(&spheres);
        let planes = frustum.planes().map(scan_plane);
        let groups = spheres.len().div_ceil(GROUP_SLOTS);
        let culled = (0..groups).filter(|&group| lanes.groups.culls(group, &planes));
        assert!(culled.count() > 0, "the grid has groups to skip");
        let mut out = Vec::new();
        let mut check = |lanes: &SphereLanes, spheres: &[(Vec3, f32)], stage: &str| {
            for view in [eye, Vec3::new(-70.0, 5.0, 0.0), Vec3::new(0.0, 0.0, -90.0)] {
                let frustum = Frustum::from_view_proj_padded(&view_proj(view), 16.0);
                for range in [0..spheres.len(), 300..9000, 7..GROUP_SLOTS + 1] {
                    out.clear();
                    lanes.scan_range(&frustum, range.clone(), &mut out);
                    let expected = scalar(spheres, &frustum, range);
                    assert_eq!(out, expected, "{stage}: eye {view}");
                }
            }
        };
        check(&lanes, &spheres, "built");
        // Spheres leap into view from far groups and out of near ones.
        for slot in (0..spheres.len()).step_by(97) {
            let leap = Vec3::new(-spheres[slot].0.x, 0.0, -spheres[slot].0.z);
            spheres[slot] = (leap, 1.5);
            lanes.set(slot, spheres[slot]);
        }
        check(&lanes, &spheres, "widened");
        lanes.tighten();
        check(&lanes, &spheres, "refitted");
    }

    #[test]
    fn a_view_culled_to_under_two_chunks_stays_on_the_calling_thread() {
        // 102 400 spheres in rows of 320; the view keeps a band of rows.
        let side = 320;
        let spheres: Vec<(Vec3, f32)> = (0..side * side)
            .map(|index| {
                let (x, z) = ((index % side) as f32, (index / side) as f32);
                (Vec3::new(x - 160.0, 0.0, z - 160.0), 0.3)
            })
            .collect();
        let lanes = SphereLanes::from_spheres(&spheres);
        let frustum = Frustum::from_view_proj_padded(&view_proj(Vec3::new(0.0, 30.0, 40.0)), 16.0);
        let planes = frustum.planes().map(scan_plane);
        let mut kept = Vec::new();
        let kept_slots = lanes.keep_groups(&planes, spheres.len(), &mut kept);
        assert!(kept_slots < 2 * PARALLEL_SCAN_CHUNK, "{kept_slots}");
        assert!(kept.iter().any(|&kept| !kept), "groups were culled");
        let (mut parts, mut out) = (ScanParts::default(), Vec::new());
        lanes.scan_parallel(&frustum, spheres.len(), &mut parts, &mut out);
        assert_eq!(parts.tasks(), 0, "no task was handed to the pool");
        assert!(!out.is_empty());
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
    }

    #[test]
    fn the_pool_takes_two_kept_chunks_and_a_second_thread() {
        assert_eq!(scan_tasks(0, 4), 0);
        assert_eq!(scan_tasks(2 * PARALLEL_SCAN_CHUNK - 1, 4), 1);
        assert_eq!(scan_tasks(2 * PARALLEL_SCAN_CHUNK, 4), 2);
        assert_eq!(
            scan_tasks(100 * PARALLEL_SCAN_CHUNK, 4),
            4,
            "one per thread"
        );
        assert_eq!(
            scan_tasks(10 * PARALLEL_SCAN_CHUNK, 1),
            1,
            "one-thread pool"
        );
        #[cfg(target_family = "wasm")]
        assert_eq!(pool_threads(), 1);
    }

    #[test]
    fn task_lists_follow_the_view() {
        // Every sphere in view: the kept slots are the slots.
        let spheres = vec![(Vec3::ZERO, 1.0); 6 * PARALLEL_SCAN_CHUNK];
        let frustum = Frustum::from_view_proj_padded(&view_proj(Vec3::new(0.0, 3.0, 20.0)), 16.0);
        let (mut parts, mut out) = (ScanParts::default(), Vec::new());
        let lanes = SphereLanes::from_spheres(&spheres);
        lanes.scan_parallel(&frustum, spheres.len(), &mut parts, &mut out);
        let wide = scan_tasks(spheres.len(), pool_threads());
        assert_eq!(parts.tasks(), if wide > 1 { wide } else { 0 });
        assert!(out.iter().copied().eq(0..spheres.len() as u32));
        let small = 2 * PARALLEL_SCAN_CHUNK + 5;
        lanes.scan_parallel(&frustum, small, &mut parts, &mut out);
        assert!(out.iter().copied().eq(0..small as u32));
        if pool_threads() > 1 {
            assert_eq!(parts.tasks(), 2, "the lists shrank with the view");
        }
    }

    #[test]
    fn tasks_hold_about_equal_kept_slots() {
        // Groups alternate: one in view, then three far behind the eye.
        let spheres: Vec<(Vec3, f32)> = (0..64 * GROUP_SLOTS)
            .map(|slot| match slot / GROUP_SLOTS % 4 {
                0 => (Vec3::ZERO, 1.0),
                _ => (Vec3::new(0.0, 0.0, 900.0), 1.0),
            })
            .collect();
        let lanes = SphereLanes::from_spheres(&spheres);
        let frustum = Frustum::from_view_proj_padded(&view_proj(Vec3::new(0.0, 3.0, 20.0)), 16.0);
        let mut parts = ScanParts::default();
        let kept = lanes.keep_groups(
            &frustum.planes().map(scan_plane),
            spheres.len(),
            &mut parts.kept,
        );
        assert_eq!(kept, 16 * GROUP_SLOTS);
        lanes.cut_tasks(spheres.len(), (kept, 4), &mut parts);
        // Four kept groups per task: a cut after every 16th group.
        let expected: Vec<usize> = (1..4)
            .map(|task| task * 16 * GROUP_SLOTS - 3 * GROUP_SLOTS)
            .collect();
        assert_eq!(parts.cuts, expected);
        let mut out = Vec::new();
        scan_cut(
            &lanes,
            &frustum.planes().map(scan_plane),
            spheres.len(),
            &mut parts,
            &mut out,
        );
        let mut scanned = Vec::new();
        lanes.scan(&frustum, spheres.len(), &mut scanned);
        assert_eq!(out, scanned);
        assert!(parts.lists.iter().all(|list| list.len() == 4 * GROUP_SLOTS));
    }

    #[test]
    fn a_non_finite_center_inside_a_far_group_is_still_listed() {
        // One group of spheres far behind the view, with a NaN center and
        // an infinite one between finite lanes.
        let mut spheres: Vec<(Vec3, f32)> = (0..GROUP_SLOTS)
            .map(|slot| (Vec3::new(slot as f32, 0.0, 900.0), 0.5))
            .collect();
        spheres[100].0.y = f32::NAN;
        spheres[200].0.x = f32::INFINITY;
        let mut lanes = SphereLanes::from_spheres(&spheres);
        let frustum = Frustum::from_view_proj_padded(&view_proj(Vec3::new(0.0, 3.0, 20.0)), 16.0);
        let mut out = Vec::new();
        lanes.scan(&frustum, spheres.len(), &mut out);
        assert_eq!(out, [100, 200]);
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
        // The same after the lanes become non-finite through `set`.
        spheres[100].0.y = 0.0;
        spheres[50].0.z = f32::NAN;
        lanes.set(100, spheres[100]);
        lanes.set(50, spheres[50]);
        lanes.tighten();
        lanes.scan(&frustum, spheres.len(), &mut out);
        assert_eq!(out, [50, 200]);
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
    }

    /// One generated sphere: `kind` picks a free sphere, one grazing a
    /// plane of the view by `steps` float steps, a huge one, or a
    /// degenerate input; the floats place it.
    type Draw = (u8, [f32; 3], f32, i8);

    fn draw_strategy() -> impl Strategy<Value = Draw> {
        (
            0_u8..30,
            prop::array::uniform3(-100.0_f32..100.0),
            0.0_f32..8.0,
            -8_i8..8,
        )
    }

    fn sphere_of((kind, [a, b, c], radius, steps): Draw, planes: &[Vec4; 6]) -> (Vec3, f32) {
        let plane = planes[usize::from(kind) % 6];
        let normal = plane.truncate();
        match kind / 6 {
            0 | 1 => (Vec3::new(a, b, c), radius),
            2 => {
                let gap = radius * (1.0 + f32::from(steps) * f32::EPSILON);
                let along = normal.any_orthonormal_vector() * a * 0.05;
                (-normal * (plane.w + gap) + along, radius)
            }
            3 => (Vec3::new(a * 1e36, b * 1e36, c), radius * 1e36),
            _ => [
                (Vec3::new(f32::NAN, b, c), radius),
                (Vec3::new(a, f32::INFINITY, c), radius),
                (Vec3::new(a, b, c), f32::NAN),
                (Vec3::new(a, b, c), -radius - 1.0),
                (Vec3::new(a, b, c), f32::INFINITY),
            ][usize::from(kind) % 5],
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        /// Group skips, widened and refitted boxes, and the parallel scan
        /// list exactly the slots of the scalar test.
        #[test]
        fn every_scan_lists_what_the_scalar_test_keeps(
            eye in prop::array::uniform3(-60.0_f32..60.0),
            fov in 20.0_f32..120.0,
            draws in prop::collection::vec(draw_strategy(), 1..1500),
            moves in prop::collection::vec((0_usize..1500, draw_strategy()), 0..200),
        ) {
            let view = glam::camera::rh::view::look_at_mat4(Vec3::from(eye), Vec3::ZERO, Vec3::Y);
            let projection =
                glam::camera::rh::proj::directx::perspective(fov.to_radians(), 1.5, 0.1, 80.0);
            let frustum = Frustum::from_view_proj_padded(&(projection * view), 16.0);
            let planes = frustum.planes();
            let mut spheres: Vec<_> = draws.iter().map(|&draw| sphere_of(draw, &planes)).collect();
            let mut lanes = SphereLanes::from_spheres(&spheres);
            let (mut out, mut parts) = (Vec::new(), ScanParts::default());
            let all = 0..spheres.len();
            lanes.scan(&frustum, spheres.len(), &mut out);
            prop_assert_eq!(&out, &scalar(&spheres, &frustum, all.clone()));
            for (slot, draw) in moves {
                let slot = slot % spheres.len();
                spheres[slot] = sphere_of(draw, &planes);
                lanes.set(slot, spheres[slot]);
            }
            let expected = scalar(&spheres, &frustum, all.clone());
            lanes.scan(&frustum, spheres.len(), &mut out);
            prop_assert_eq!(&out, &expected, "widened");
            lanes.tighten();
            lanes.scan(&frustum, spheres.len(), &mut out);
            prop_assert_eq!(&out, &expected, "refitted");
            lanes.scan_parallel(&frustum, spheres.len(), &mut parts, &mut out);
            prop_assert_eq!(&out, &expected, "parallel");
        }
    }

    #[test]
    fn non_finite_planes_are_skipped_and_updates_land() {
        let mut spheres = spheres();
        let mut lanes = SphereLanes::from_spheres(&spheres);
        let mut broken = view_proj(Vec3::new(0.0, 3.0, 20.0));
        broken.x_axis.x = f32::NAN;
        let frustum = Frustum::from_view_proj(&broken);
        let mut out = Vec::new();
        lanes.scan(&frustum, spheres.len(), &mut out);
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
        spheres[3] = (Vec3::new(0.0, 0.0, 0.0), 1.0);
        spheres[62] = (Vec3::new(500.0, 0.0, 0.0), 1.0);
        lanes.set(3, spheres[3]);
        lanes.set(62, spheres[62]);
        let frustum = Frustum::from_view_proj(&view_proj(Vec3::new(0.0, 3.0, 20.0)));
        lanes.scan(&frustum, spheres.len(), &mut out);
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
        lanes.rebuild(&[]);
        assert!(lanes.is_empty());
        lanes.scan(&frustum, 10, &mut out);
        assert!(out.is_empty());
    }
}
