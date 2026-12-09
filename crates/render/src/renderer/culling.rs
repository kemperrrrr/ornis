//! Indirect-batch selection for the shared mesh batch: the opt-in
//! flag, the per-frame culler lifecycle, and the staged-batch handover
//! between the submit system and the record path (slice 2c).
use super::Culler;
use super::PerObjectGpu;
use super::Renderer3D;
use super::read_lock;
use super::write_lock;
use crate::gpu_culling::{DirtyRange, merge_ranges_within, ranges_from_sorted_indices};
use glam::Mat4;
use std::sync::Arc;

/// The shared sphere prefix of one record build (#345): the record cache's
/// records behind their `Arc` and the prefix length. Staging clones the
/// `Arc`, not the records; the next build writes in place once
/// [`Renderer3D::prepare_indirect_batch`] dropped the batch. A batch no
/// present consumed gives its records up before the next build
/// ([`Renderer3D::release_staged_records`]), so the frame systems never
/// copy them; only a record patch from outside them between submit and
/// present copies on write (the staged frame must keep its records).
#[derive(Clone, Default)]
pub(crate) struct SharedRecords {
    records: Arc<Vec<PerObjectGpu>>,
    count: usize,
}

impl SharedRecords {
    /// The first `count` of `records` (clipped to their length).
    pub(crate) fn new(records: Arc<Vec<PerObjectGpu>>, count: usize) -> Self {
        let count = count.min(records.len());
        Self { records, count }
    }
}

impl std::ops::Deref for SharedRecords {
    type Target = [PerObjectGpu];

    fn deref(&self) -> &[PerObjectGpu] {
        &self.records[..self.count]
    }
}

impl Renderer3D {
    /// Opt-in switch for indirect submission of the shared mesh batch:
    /// when set, `prepare_indirect_batch` compacts the frame and the
    /// gbuffer node submits it with one `draw_indexed_indirect` instead
    /// of `draw_indexed`. Default off (direct path — every existing
    /// frame is unchanged). Set from
    /// [`crate::render_backend::RenderBackendConfig::indirect_draw`].
    /// Opting out invalidates the culler's upload: the frames drawn
    /// meanwhile never reach it, so the first armed frame after opting
    /// back in uploads every record instead of only its own dirty runs
    /// (#362). Opting in leaves the upload alone, so a host re-applying
    /// the flag every frame costs nothing.
    pub fn set_indirect_draw(&self, enabled: bool) {
        self.indirect_draw
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
        read_lock(&self.culler)
            .iter()
            .filter(|_| !enabled)
            .for_each(Culler::invalidate_upload);
    }

    /// Whether indirect submission is opted in (read by the submit
    /// system to skip staging without the flag).
    pub fn indirect_draw(&self) -> bool {
        self.indirect_draw
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Grows the culler to `needed` instances (doubling, like the
    /// per-object buffer), creating it on first use. A re-created
    /// culler rebuilds its pipeline and bind groups — amortized over
    /// frames, like every other growable store here.
    fn ensure_culler_capacity(&self, device: &wgpu::Device, needed: usize) {
        let fits = read_lock(&self.culler)
            .as_ref()
            .is_some_and(|culler| culler.capacity as usize >= needed);
        if fits {
            return;
        }
        let current = read_lock(&self.culler)
            .as_ref()
            .map_or(1, |culler| culler.capacity.max(1));
        let mut grown = current;
        while (grown as usize) < needed {
            grown = grown.saturating_mul(2);
        }
        // `grown` is at least one by construction, so `try_new` cannot
        // fail; on the impossible error the old culler (if any) stays
        // and the frame falls back to direct in `prepare_indirect_batch`.
        // A new culler owns new buffers, so the cached indirect bind
        // group (bound over the old `visible_buffer`) is dropped and
        // rebuilt on the next indirect draw.
        if let Ok(culler) = Culler::try_new(device, grown) {
            *write_lock(&self.culler) = Some(culler);
            *write_lock(&self.indirect_bind_group) = None;
            *write_lock(&self.indirect_indices_bind_group) = None;
        }
    }

    /// Runs the culling dispatch for this frame (slice 2c selection):
    /// takes the converted batch staged by
    /// [`stage_batch_inputs`](Self::stage_batch_inputs), stages it
    /// without re-converting under its `view_proj`, and arms the
    /// indirect batch when opted in via
    /// [`set_indirect_draw`](Self::set_indirect_draw). A no-op resetting
    /// to direct when opted out or when no batch was staged. The
    /// compaction applies the distance and screen-size culling of
    /// [`set_detail_culling`](Self::set_detail_culling) (#233). When the
    /// staging reports
    /// [`CullerError::CapacityExceeded`](crate::gpu_culling::CullerError),
    /// the frame transparently falls back to the direct `draw_indexed`
    /// path ([`render_gbuffer`](Self::render_gbuffer) /
    /// [`render_shadows`](Self::render_shadows) — shadows always draw
    /// directly); the next frame retries. That branch is defensive:
    /// `ensure_culler_capacity` runs just before the compact with the
    /// same record count and grows the culler to fit (its `try_new`
    /// fails only on zero capacity, which the doubling rules out), so a
    /// staged frame never lands there in practice. An armed batch also
    /// writes the frame's Hi-Z occlusion args when
    /// [`set_occlusion_culling`](Self::set_occlusion_culling) is on.
    pub(crate) fn prepare_indirect_batch(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index_count: u32,
    ) {
        self.disarm_occlusion();
        if !self
            .indirect_draw
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.indirect_ready
                .store(false, std::sync::atomic::Ordering::Relaxed);
            // A batch staged before the opt-out would pin the shared
            // records and make every later record patch copy them.
            drop(write_lock(&self.staged_batch).take());
            return;
        }
        let staged = write_lock(&self.staged_batch).take();
        let Some((view_proj, records, dirty)) = staged else {
            self.indirect_ready
                .store(false, std::sync::atomic::Ordering::Relaxed);
            return;
        };
        self.ensure_culler_capacity(device, records.len());
        let detail = self.detail_culling();
        let ready = read_lock(&self.culler).as_ref().is_some_and(|culler| {
            culler.set_detail_culling(detail);
            culler
                .compact_changed(queue, &view_proj, index_count, &records, &dirty)
                .is_ok()
        });
        self.indirect_ready
            .store(ready, std::sync::atomic::Ordering::Relaxed);
        if ready {
            self.prepare_occlusion((device, queue), &view_proj, index_count);
        }
    }

    /// Stages the shared batch for a possible indirect submit: moves
    /// (`view_proj`, pre-converted `records`) in for the record path to
    /// take in [`prepare_indirect_batch`](Self::prepare_indirect_batch),
    /// the whole batch dirty. Unconditional — without the opt-in flag the
    /// staged batch is simply never consumed.
    #[cfg(test)]
    pub(crate) fn stage_batch_inputs(&self, view_proj: Mat4, records: Vec<PerObjectGpu>) {
        let count = records.len();
        let whole = [DirtyRange {
            start: 0,
            count: record_count(count),
        }];
        self.stage_batch(
            view_proj,
            SharedRecords::new(Arc::new(records), count),
            &whole,
        );
    }

    /// Stages the shared batch with the change feed's dirty record indices:
    /// the culler patches exactly those runs instead of diffing the frame.
    /// `dirty` must be ascending and within `records` (the record build
    /// yields it that way).
    pub(crate) fn stage_batch_inputs_changed(
        &self,
        view_proj: Mat4,
        records: SharedRecords,
        dirty: &[u32],
    ) {
        self.stage_batch(view_proj, records, &ranges_from_sorted_indices(dirty));
    }

    /// The staging write both entry points share. A batch no frame consumed
    /// (the present skipped) folds its runs into this one: its records were
    /// never uploaded, and the culler would otherwise keep their stale
    /// copies.
    fn stage_batch(&self, view_proj: Mat4, records: SharedRecords, fresh: &[DirtyRange]) {
        let mut staged = write_lock(&self.staged_batch);
        let unconsumed = staged.take().map(|(_, _, ranges)| ranges);
        let count = record_count(records.len());
        let ranges = merge_dirty_ranges(&unconsumed.unwrap_or_default(), fresh, count);
        *staged = Some((view_proj, records, ranges));
    }

    /// Called before the frame's record build: a batch no present consumed
    /// gives its records up and keeps only its dirty runs (the next staging
    /// folds them in), so the build patches the cache in place instead of
    /// copying it for a frame nobody draws (a minimized window).
    pub(crate) fn release_staged_records(&self) {
        write_lock(&self.staged_batch)
            .iter_mut()
            .for_each(|batch| batch.1 = SharedRecords::default());
    }

    /// Whether the last [`prepare_indirect_batch`](Self::prepare_indirect_batch)
    /// left an indirect batch ready to submit (read by the gbuffer node).
    pub(crate) fn indirect_batch_ready(&self) -> bool {
        self.indirect_ready
            .load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// A record count as the culler's `u32` (saturating: the per-object
/// buffer caps the records far below `u32::MAX`).
fn record_count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// The union of two run lists, clipped to the first `count` records:
/// ascending, non-overlapping, adjacent runs joined. The indirect staging
/// folds a batch that no frame consumed (the present skipped: no surface
/// texture) into the next one, so its runs still reach the culler.
fn merge_dirty_ranges(first: &[DirtyRange], second: &[DirtyRange], count: u32) -> Vec<DirtyRange> {
    let mut runs: Vec<DirtyRange> = first
        .iter()
        .chain(second)
        .filter_map(|range| {
            let end = range.start.saturating_add(range.count).min(count);
            let clipped = DirtyRange {
                start: range.start,
                count: end.saturating_sub(range.start),
            };
            (clipped.count > 0).then_some(clipped)
        })
        .collect();
    runs.sort_unstable_by_key(|range| range.start);
    merge_ranges_within(&runs, 0)
}

#[cfg(test)]
mod tests {
    use super::super::test_util;
    use super::super::{BatchDraw, select_shared_batch};
    use super::*;
    use crate::gpu_culling::CullerError;
    use crate::renderer::InstanceData;

    #[test]
    fn merge_dirty_ranges_joins_both_lists_within_the_records() {
        use super::{DirtyRange, merge_dirty_ranges};
        let run = |start, count| DirtyRange { start, count };
        assert_eq!(merge_dirty_ranges(&[], &[], 10), Vec::<DirtyRange>::new());
        assert_eq!(merge_dirty_ranges(&[], &[run(2, 3)], 10), vec![run(2, 3)]);
        assert_eq!(
            merge_dirty_ranges(&[run(0, 2), run(8, 4)], &[run(1, 3), run(6, 2)], 10),
            vec![run(0, 4), run(6, 4)],
            "overlapping and adjacent runs join; the tail clips to the records"
        );
        assert_eq!(
            merge_dirty_ranges(&[run(12, 3), run(u32::MAX, 5)], &[run(4, 0)], 10),
            Vec::<DirtyRange>::new(),
            "runs past the records and empty runs vanish, without overflow"
        );
    }

    /// Minimal surface config for renderer construction in these tests
    /// (no frame is ever presented through it).
    fn test_surface_config() -> wgpu::SurfaceConfiguration {
        wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: 64,
            height: 64,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        }
    }

    /// Over-capacity frames fall back to the direct path:
    /// [`Culler::compact`](crate::gpu_culling::Culler::compact) reports
    /// [`CullerError::CapacityExceeded`], and the frame selection maps
    /// every non-armed combination (opt-out, missed prepare, exhausted
    /// capacity) to `draw_indexed` — never to a partial indirect draw.
    #[test]
    fn capacity_exceeded_falls_back_to_direct() {
        let Some((device, queue)) = test_util::try_device() else {
            eprintln!("SKIPPED (capacity_exceeded_falls_back_to_direct): no wgpu adapter");
            return;
        };
        let culler = Culler::try_new(&device, 2).expect("non-zero capacity");
        let instances = (0..3)
            .map(|_| InstanceData {
                model_matrix: glam::Mat4::IDENTITY,
                normal_matrix: glam::Mat4::IDENTITY,
                material_index: crate::renderer::MaterialIdx::from_raw(0),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            culler.compact(&queue, &glam::Mat4::IDENTITY, 42, &instances),
            Err(CullerError::CapacityExceeded {
                count: 3,
                capacity: 2,
            })
        );
        assert!(matches!(
            select_shared_batch(true, None, 3),
            BatchDraw::Direct { .. }
        ));
        assert!(matches!(
            select_shared_batch(false, Some(&culler), 3),
            BatchDraw::Direct { .. }
        ));
        let renderer = Renderer3D::new(&device, &test_surface_config(), 1);
        renderer.prepare_indirect_batch(&device, &queue, 42);
        assert!(
            !renderer.indirect_batch_ready(),
            "an unarmed frame must stay on the direct fallback"
        );
    }
}
