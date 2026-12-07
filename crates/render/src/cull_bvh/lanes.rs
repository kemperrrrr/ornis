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

/// Slots one task of [`SphereLanes::scan_parallel`] scans (a whole number
/// of [`SPHERE_LANES`] blocks): about 10 µs of scan, well above the cost
/// of handing a task to the pool.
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

/// Tasks of a parallel scan over `slots` slots: one per
/// [`PARALLEL_SCAN_CHUNK`], or none below two chunks (a single task would
/// only add the hand-off to the pool).
const fn parallel_chunks(slots: usize) -> usize {
    match slots >= 2 * PARALLEL_SCAN_CHUNK {
        true => slots.div_ceil(PARALLEL_SCAN_CHUNK),
        false => 0,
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
        let [x, y, z, r] = lane;
        self.x[slot] = x;
        self.y[slot] = y;
        self.z[slot] = z;
        self.r[slot] = r;
        self.groups.widen(slot, lane);
    }

    /// Refits the group boxes [`Self::set`] widened, so groups a sphere
    /// left can be skipped again. The lists never depend on it, only the
    /// scan time; call it once after a batch of updates.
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
    /// split into [`PARALLEL_SCAN_CHUNK`]-slot ranges scanned as separate
    /// tasks into `parts` (per-task lists, reused across calls), then
    /// concatenated in order into `out` — exactly the list of
    /// [`Self::scan`]. The scan stays on the calling thread unless the
    /// groups that survive the group test hold two chunks of slots: a
    /// view that sees a corner of a large scene is a few microseconds of
    /// work, less than waking the pool.
    pub fn scan_parallel(
        &self,
        frustum: &Frustum,
        limit: usize,
        parts: &mut Vec<Vec<u32>>,
        out: &mut Vec<u32>,
    ) {
        let slots = limit.min(self.len());
        let planes = frustum.planes().map(scan_plane);
        match parallel_chunks(self.kept_slots(&planes, slots)) {
            0 => self.scan(frustum, slots, out),
            _ => self.scan_chunks(frustum, (slots, parallel_chunks(slots)), parts, out),
        }
    }

    /// Slots below `slots` in groups no plane of `planes` culls whole.
    fn kept_slots(&self, planes: &Planes, slots: usize) -> usize {
        group_segments(0..slots, self.len())
            .filter(|&(group, _)| !self.groups.culls(group, planes))
            .map(|(_, segment)| segment.len())
            .sum()
    }

    /// The `chunks` ranges of the slots below `slots`, one task each (on
    /// the rayon pool off wasm), concatenated into `out`.
    fn scan_chunks(
        &self,
        frustum: &Frustum,
        (slots, chunks): (usize, usize),
        parts: &mut Vec<Vec<u32>>,
        out: &mut Vec<u32>,
    ) {
        if parts.len() < chunks {
            parts.resize_with(chunks, Vec::new);
        }
        let task = |(chunk, part): (usize, &mut Vec<u32>)| {
            part.clear();
            let start = chunk * PARALLEL_SCAN_CHUNK;
            let end = slots.min(start + PARALLEL_SCAN_CHUNK);
            self.scan_range(frustum, start..end, part);
        };
        #[cfg(not(target_family = "wasm"))]
        parts[..chunks].par_iter_mut().enumerate().for_each(task);
        #[cfg(target_family = "wasm")]
        parts[..chunks].iter_mut().enumerate().for_each(task);
        out.clear();
        parts[..chunks]
            .iter()
            .for_each(|part| out.extend_from_slice(part));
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
        let mut parts = Vec::new();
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
        assert!(parts.len() >= 5, "the pool scanned per chunk");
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
        assert!(lanes.kept_slots(&planes, spheres.len()) < 2 * PARALLEL_SCAN_CHUNK);
        let (mut parts, mut out) = (Vec::new(), Vec::new());
        lanes.scan_parallel(&frustum, spheres.len(), &mut parts, &mut out);
        assert!(parts.is_empty(), "no task was handed to the pool");
        assert!(!out.is_empty());
        assert_eq!(out, scalar(&spheres, &frustum, 0..spheres.len()));
    }

    #[test]
    fn chunking_starts_at_two_chunks() {
        assert_eq!(parallel_chunks(0), 0);
        assert_eq!(parallel_chunks(2 * PARALLEL_SCAN_CHUNK - 1), 0);
        assert_eq!(parallel_chunks(2 * PARALLEL_SCAN_CHUNK), 2);
        assert_eq!(parallel_chunks(2 * PARALLEL_SCAN_CHUNK + 1), 3);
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
