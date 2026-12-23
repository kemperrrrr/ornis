//! Indirect-batch selection for the shared mesh batch: the opt-in
//! flag, the per-frame culler lifecycle, and the staged-batch handover
//! between the submit system and the record path (slice 2c). The culler
//! is resident (#127): it reads the records in place from the per-object
//! buffer, so the staged batch is only the camera and the record count.
use super::Culler;
use super::PerObjectGpu;
use super::Renderer3D;
use super::read_lock;
use super::write_lock;
use crate::gpu_culling::DirtyRange;
use crate::gpu_culling::LevelRanges;
use glam::Mat4;

impl Renderer3D {
    /// Opt-in switch for indirect submission of the shared mesh batch:
    /// when set, `prepare_indirect_batch` compacts the frame and the
    /// gbuffer node submits it with one `draw_indexed_indirect` instead
    /// of `draw_indexed`. Default off (direct path — every existing
    /// frame is unchanged). Set from
    /// [`crate::render_backend::RenderBackendConfig::indirect_draw`].
    /// The resident culler reads the per-object buffer the frames write
    /// whatever the flag, so switching it back on finds every record
    /// current (#362); its spheres, written only while the flag is on,
    /// are rewritten in full by the first prepare that finds them stale.
    pub fn set_indirect_draw(&self, enabled: bool) {
        self.indirect_draw
            .store(enabled, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether indirect submission is opted in.
    pub fn indirect_draw(&self) -> bool {
        self.indirect_draw
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Grows the culler to `needed` instances (doubling, like the
    /// per-object buffer), creating it on first use over the current
    /// per-object buffer (a growth of that buffer drops the culler, see
    /// `ensure_instance_capacity`), and re-creates it at its capacity when
    /// it holds room for another count of LOD `regions` (#126: one while
    /// the selection is off, so a batch without LOD keeps the single-list
    /// buffers). A re-created culler rebuilds its pipeline and bind groups
    /// — amortized over frames, like every other growable store here.
    fn ensure_culler_capacity(&self, device: &wgpu::Device, needed: usize, regions: u32) {
        let fits = read_lock(&self.culler).as_ref().is_some_and(|culler| {
            culler.capacity as usize >= needed && culler.regions() == regions
        });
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
        // `grown` is at least one by construction, so `try_new_over`
        // cannot fail; on the impossible error the old culler (if any) stays
        // and the frame falls back to direct in `prepare_indirect_batch`.
        // A new culler owns new buffers, so the cached indirect bind
        // group (bound over the old `visible_buffer`) is dropped and
        // rebuilt on the next indirect draw. The per-object read lock is
        // held over the swap (per-object, then culler: the growth in
        // `ensure_instance_capacity` takes them in the same order).
        let records = read_lock(&self.per_object_buffer);
        if let Ok(culler) = Culler::try_new_over(device, (grown, regions), &records) {
            *write_lock(&self.culler) = Some(culler);
            *write_lock(&self.indirect_bind_group) = None;
            write_lock(&self.indirect_indices_bind_group).clear();
        }
    }

    /// Runs the culling dispatch for this frame (slice 2c selection):
    /// takes the batch staged by
    /// [`stage_batch_inputs`](Self::stage_batch_inputs), stages its
    /// records in place under its `view_proj`, and arms the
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
    /// [`set_occlusion_culling`](Self::set_occlusion_culling) is on, and
    /// stages the meshlet culling when
    /// [`set_meshlet_culling`](Self::set_meshlet_culling) is (#235).
    ///
    /// `ranges` are the index ranges of the batch mesh's levels
    /// ([`LevelRanges::of`], or a bare index count for one level): with
    /// [`set_lod_selection`](Self::set_lod_selection) on and more than one
    /// level, the compaction sorts the kept instances into levels the
    /// way the CPU frame culler does (#126), and the g-buffer, forward
    /// and occlusion draws issue one indirect draw per level.
    pub(crate) fn prepare_indirect_batch(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ranges: impl Into<LevelRanges>,
    ) {
        let ranges = ranges.into();
        if !self
            .indirect_draw
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            self.disarm_indirect_batch();
            return;
        }
        let staged = write_lock(&self.staged_batch).take();
        let Some((view_proj, count)) = staged else {
            self.disarm_indirect_batch();
            return;
        };
        self.disarm_occlusion();
        self.disarm_meshlets();
        let selection = self.lod_selection();
        let regions = match selection.is_off() {
            true => 1,
            false => ranges.levels() as u32,
        };
        self.ensure_culler_capacity(device, count as usize, regions);
        self.refresh_cull_spheres(queue);
        // Attached objects are posed on the GPU after the host mirror was
        // built: pin their slots so the compaction decides them on the
        // written record, never on the CPU reference (no pose readback).
        self.pin_attach_spheres(queue);
        let detail = self.detail_culling();
        let index_count = ranges.level(0).index_count;
        let ready = read_lock(&self.culler).as_ref().is_some_and(|culler| {
            culler.set_detail_culling(detail);
            culler.set_lod(selection, ranges);
            culler
                .compact_resident(queue, &view_proj, index_count, count)
                .is_ok()
        });
        self.indirect_ready
            .store(ready, std::sync::atomic::Ordering::Relaxed);
        if ready {
            self.prepare_occlusion((device, queue), &view_proj);
            self.stage_meshlets((device, queue), view_proj);
        }
    }

    /// Stages the shared batch for a possible indirect submit: the camera
    /// `view_proj` and the first `count` records of the per-object buffer,
    /// which the record path compacts in place in
    /// [`prepare_indirect_batch`](Self::prepare_indirect_batch). The
    /// records must be written before that (the frame's record build).
    /// Unconditional — without the opt-in flag the prepare drops it; a
    /// batch no present consumed is simply replaced by the next one (the
    /// buffer holds every frame's writes either way).
    pub(crate) fn stage_batch_inputs(&self, view_proj: Mat4, count: usize) {
        *write_lock(&self.staged_batch) = Some((view_proj, record_count(count)));
    }

    /// Writes the spheres of the record runs `dirty` an upload just wrote
    /// into the per-object buffer (see [`Culler::sync_spheres`]): a culler
    /// with the compaction on writes them, one with it off marks its
    /// spheres stale, no culler writes nothing (a new culler starts
    /// stale).
    pub(super) fn write_cull_spheres(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        dirty: &[DirtyRange],
    ) {
        let live = self.indirect_draw();
        read_lock(&self.culler)
            .iter()
            .for_each(|culler| culler.sync_spheres(queue, records, dirty, live));
    }

    /// Rewrites every sphere of the culler from the record cache when they
    /// are stale (a new culler, or frames written with the compaction off),
    /// nothing otherwise — so a prepare always compacts current spheres.
    fn refresh_cull_spheres(&self, queue: &wgpu::Queue) {
        let cache = read_lock(&self.record_cache);
        read_lock(&self.culler)
            .iter()
            .for_each(|culler| culler.sync_spheres(queue, cache.records(), &[], true));
    }

    /// The per-object slots of the attached objects staged this frame:
    /// their model is written by the GPU-IK pass, so the host cannot derive
    /// their sphere and the culler must not guess one.
    fn attach_slots(&self) -> Vec<u32> {
        read_lock(&self.staged_attach_slots)
            .values()
            .copied()
            .collect()
    }

    /// Pins the attach slots of the culler (see [`Culler::pin_spheres`]):
    /// the kernel keeps them whatever the host sphere said.
    fn pin_attach_spheres(&self, queue: &wgpu::Queue) {
        let slots = self.attach_slots();
        read_lock(&self.culler)
            .iter()
            .for_each(|culler| culler.pin_spheres(queue, &slots));
    }

    /// Whether the last [`prepare_indirect_batch`](Self::prepare_indirect_batch)
    /// left an indirect batch ready to submit (read by the gbuffer node).
    pub(crate) fn indirect_batch_ready(&self) -> bool {
        self.indirect_ready
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Drops the armed indirect batch so the next frame draws directly.
    ///
    /// A multi-view frame re-records the plan once per camera with a
    /// filtered instance batch; the compacted indirect list belongs to the
    /// full batch of the first view, so it must not be submitted from a
    /// later one. Also the reset of [`prepare_indirect_batch`] when it finds
    /// nothing to arm.
    pub(crate) fn disarm_indirect_batch(&self) {
        self.disarm_occlusion();
        self.disarm_meshlets();
        self.indirect_ready
            .store(false, std::sync::atomic::Ordering::Relaxed);
        *write_lock(&self.staged_batch) = None;
    }
}

/// A record count as the culler's `u32` (saturating: the per-object
/// buffer caps the records far below `u32::MAX`, and the capacity check
/// of the prepare rejects a saturated count).
fn record_count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::super::test_util;
    use super::super::{BatchDraw, select_shared_batch};
    use super::*;
    use crate::gpu_culling::CullerError;
    use crate::renderer::InstanceData;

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
