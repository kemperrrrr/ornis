//! The culler's sphere source (#127): the compaction kernel reads one
//! 16-byte bounding sphere per instance (`vec4`: world center, radius)
//! instead of the 208-byte `PerObject` record it is derived from — the
//! pass is bound by the bytes it reads, and the sphere is all the tests
//! need. The host derives the sphere when it writes the record, so the
//! kernel no longer takes three square roots per instance either.
//!
//! An owning culler writes the spheres next to its records
//! ([`Culler::write_dirty`]); a resident culler keeps them in step with
//! the renderer's record writes ([`Culler::sync_spheres`]).

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;

use glam::Vec4;

use super::Culler;
use super::cull_storage_buffer;
use crate::gpu_culling::{DirtyRange, merge_ranges_within};
use crate::renderer::PerObjectGpu;

/// One instance's bounding sphere as the kernel reads it: the world
/// center in `xyz`, the radius in `w`.
pub(crate) type CullSphere = [f32; 4];

/// Bytes of one [`CullSphere`].
const SPHERE_BYTES: u64 = std::mem::size_of::<CullSphere>() as u64;

/// Longest clean gap (spheres) one sphere write spans instead of
/// splitting: the per-object upload's bound (256 records, the cost of one
/// `queue.write_buffer` call in bytes) re-expressed in spheres, which are
/// 13 times smaller — a gap is only worth a second call when rewriting it
/// costs more bytes than the call.
const MERGE_GAP_SPHERES: u32 =
    (256 * std::mem::size_of::<PerObjectGpu>() as u64 / SPHERE_BYTES) as u32;

/// The bounding sphere the cull kernel tests for `record`: the model
/// translation as the center and the longest model axis as the radius —
/// [`instance_sphere`](crate::extraction::instance_sphere)'s sphere, the
/// same axis lengths bit for bit, so the GPU pass and the CPU reference
/// test the same numbers. The longest axis picks with strict `>` selects,
/// as the kernel did when it derived the sphere itself: a NaN axis length
/// propagates the same way, and the kernel's NaN radius still fails open.
pub(crate) fn cull_sphere(record: &PerObjectGpu) -> CullSphere {
    let [x, y, z, translation] = record.model;
    let axis = |column| Vec4::from_array(column).length();
    let (rx, ry, rz) = (axis(x), axis(y), axis(z));
    let rxy = if rx > ry { rx } else { ry };
    let radius = if rxy > rz { rxy } else { rz };
    [translation[0], translation[1], translation[2], radius]
}

/// The sphere buffer of a culler with room for `capacity` instances.
pub(super) fn sphere_buffer(device: &wgpu::Device, capacity: u32) -> wgpu::Buffer {
    let usage =
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    cull_storage_buffer(
        device,
        "culler spheres",
        SPHERE_BYTES * u64::from(capacity),
        usage,
    )
}

/// The record runs whose spheres a resident culler of `capacity`
/// instances writes over `count` records: none while the compaction is
/// off or the records outgrew the culler (a frame that rewrites records
/// then leaves the spheres stale — the prepare replaces an outgrown
/// culler anyway), every record when they are stale, the frame's own
/// `dirty` runs otherwise.
fn resident_runs(
    current: &AtomicBool,
    (count, capacity): (usize, u32),
    dirty: &[DirtyRange],
    live: bool,
) -> Vec<DirtyRange> {
    if !live || count > capacity as usize {
        if !dirty.is_empty() {
            current.store(false, Relaxed);
        }
        Vec::new()
    } else if current.swap(true, Relaxed) {
        dirty.to_vec()
    } else {
        let count = u32::try_from(count).unwrap_or(u32::MAX);
        (count > 0)
            .then_some(DirtyRange { start: 0, count })
            .into_iter()
            .collect()
    }
}

impl Culler {
    /// Writes the spheres of `records` over `runs` (ascending record
    /// runs, merged across clean gaps up to [`MERGE_GAP_SPHERES`] first):
    /// one `queue.write_buffer` per merged run.
    pub(super) fn write_sphere_runs(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        runs: &[DirtyRange],
    ) {
        merge_ranges_within(runs, MERGE_GAP_SPHERES)
            .into_iter()
            .for_each(|run| self.write_sphere_run(queue, records, run));
    }

    /// One `queue.write_buffer` of the spheres of the records in `run`.
    fn write_sphere_run(&self, queue: &wgpu::Queue, records: &[PerObjectGpu], run: DirtyRange) {
        let (start, end) = (run.start as usize, (run.start + run.count) as usize);
        let spheres: Vec<CullSphere> = records[start..end].iter().map(cull_sphere).collect();
        queue.write_buffer(
            &self.spheres,
            u64::from(run.start) * SPHERE_BYTES,
            bytemuck::cast_slice(&spheres),
        );
    }

    /// Keeps a resident culler's spheres in step with the renderer's
    /// records: `dirty` are the record runs a frame just wrote into the
    /// per-object buffer (empty when it wrote none), `records` the whole
    /// record list, `live` whether the compaction is on.
    ///
    /// While it is on, only the dirty spheres are written. While it is
    /// off, nothing is written — the compaction does not read them — and a
    /// frame that rewrites records marks the spheres stale; the first
    /// call with the compaction on (an upload, or the prepare of the frame
    /// that switches it back on) rewrites every sphere. A new culler
    /// starts stale.
    pub(crate) fn sync_spheres(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        dirty: &[DirtyRange],
        live: bool,
    ) {
        let extent = (records.len(), self.capacity);
        let runs = resident_runs(&self.spheres_current, extent, dirty, live);
        self.write_sphere_runs(queue, records, &runs);
    }

    /// Marks `slots` as decided on the GPU: the slot gets the same
    /// always-visible radius the CPU frame culler pins with
    /// ([`PINNED_RADIUS`](crate::gpu_culling::PINNED_RADIUS)), so no
    /// gate (frustum, detail culling, LOD) can drop an attach object whose
    /// model the GPU-IK pass patches in place. The per-object history keeps
    /// the drawn matrix; the host only knows the slot number.
    ///
    /// Runs after every [`Self::sync_spheres`] of the frame (the pin must win
    /// over the CPU-derived sphere), one write per merged run.
    pub(crate) fn pin_spheres(&self, queue: &wgpu::Queue, slots: &[u32]) {
        if slots.is_empty() {
            return;
        }
        let mut slots = slots.to_vec();
        slots.sort_unstable();
        slots.dedup();
        // Same sentinel as the CPU mirror: a huge finite radius keeps every
        // culling gate open (a negative radius only bypasses the frustum
        // planes and would still lose the detail-culling and LOD gates).
        let sentinel = [0.0f32, 0.0, 0.0, crate::gpu_culling::PINNED_RADIUS];
        let capacity = self.capacity;
        let mut start = slots[0];
        let mut end = start + 1;
        let flush = |queue: &wgpu::Queue, range: std::ops::Range<u32>| {
            let end = range.end.min(capacity);
            if range.start >= end {
                return;
            }
            let words = vec![sentinel; (end - range.start) as usize];
            queue.write_buffer(
                &self.spheres,
                u64::from(range.start) * SPHERE_BYTES,
                bytemuck::cast_slice(&words),
            );
        };
        for &slot in &slots[1..] {
            if slot == end {
                end += 1;
            } else {
                flush(queue, start..end);
                start = slot;
                end = slot + 1;
            }
        }
        flush(queue, start..end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record whose model scales the axes by `scale` and translates by
    /// `center`.
    fn scaled_record(scale: [f32; 3], center: [f32; 3]) -> PerObjectGpu {
        let model = glam::Mat4::from_scale_rotation_translation(
            glam::Vec3::from(scale),
            glam::Quat::from_rotation_y(0.7),
            glam::Vec3::from(center),
        );
        let mut record = PerObjectGpu::default();
        record.model = model.to_cols_array_2d();
        record
    }

    #[test]
    fn cull_sphere_is_the_instance_sphere() {
        for (scale, center) in [
            ([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
            ([0.5, 3.0, 2.0], [4.0, -2.0, 7.5]),
            ([2.0, 0.25, 0.25], [-100.0, 3.0, 0.5]),
        ] {
            let record = scaled_record(scale, center);
            let instance = crate::renderer::InstanceData {
                model_matrix: glam::Mat4::from_cols_array_2d(&record.model),
                normal_matrix: glam::Mat4::IDENTITY,
                material_index: crate::renderer::MaterialIdx::from_raw(0),
            };
            let (expected_center, expected_radius) = crate::extraction::instance_sphere(&instance);
            let sphere = cull_sphere(&record);
            assert_eq!(sphere[..3], expected_center.to_array());
            assert_eq!(sphere[3], expected_radius);
        }
    }

    #[test]
    fn cull_sphere_keeps_a_nan_axis_as_a_nan_radius() {
        let mut nan = scaled_record([1.0, 1.0, 1.0], [1.0, 2.0, 3.0]);
        nan.model[2][0] = f32::NAN;
        assert!(
            cull_sphere(&nan)[3].is_nan(),
            "the kernel fails a NaN radius open"
        );
    }

    #[test]
    fn resident_runs_track_staleness() {
        let current = AtomicBool::new(false);
        let dirty = [DirtyRange { start: 3, count: 2 }];
        let full = vec![DirtyRange { start: 0, count: 8 }];
        let fits = (8, 16);
        let runs =
            |extent, dirty: &[DirtyRange], live| resident_runs(&current, extent, dirty, live);
        assert_eq!(runs(fits, &dirty, true), full, "a new culler writes all");
        assert_eq!(runs(fits, &dirty, true), dirty.to_vec());
        assert_eq!(runs(fits, &[], true), Vec::new());
        assert_eq!(
            runs(fits, &[], false),
            Vec::new(),
            "no write: still current"
        );
        assert_eq!(runs(fits, &[], true), Vec::new());
        assert_eq!(runs(fits, &dirty, false), Vec::new());
        assert_eq!(runs(fits, &[], true), full, "stale after an off write");
        assert_eq!(
            runs((32, 16), &dirty, true),
            Vec::new(),
            "outgrown: no write"
        );
        assert_eq!(runs(fits, &[], true), full, "stale after an outgrown write");
        let empty = AtomicBool::new(false);
        assert_eq!(resident_runs(&empty, (0, 16), &[], true), Vec::new());
    }
}
