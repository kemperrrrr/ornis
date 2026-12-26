//! Per-object record conversion phases of one frame: the build half
//! (capacity growth, per-entity previous-transform refresh, record
//! conversion) and the write half (the dirty runs of the frame, see the
//! `upload_runs` submodule). The test-util staging hooks and write state
//! live in the `test_hooks` submodule.
//!
//! The records live in the [`RecordCache`] only: a build patches or
//! refills the cached records in place, the write reads them from there,
//! and the frame-cull mirror syncs from the same slice, all under one
//! cache lock ([`Renderer3D::upload_records`]). No frame copies the record
//! list: the indirect culler reads the written records in place from the
//! per-object buffer (#127).
//! The test-util staging hooks reach the two halves apart so the
//! culling profile bench can time the conversion and `upload_per_objects`
//! on their own.
//!
//! Incremental build: the record cache of the previous frame lets a frame
//! with an ECS change feed ([`ComponentChanges`]) rebuild only the records
//! an entity mutation invalidated, instead of converting the whole scene.
//! A full rebuild still happens whenever the cache cannot be trusted — a
//! different entity list, an exhaustive change set (late enable, log
//! overflow), or no change feed at all.
use std::collections::HashMap;

use ornis_core::ComponentChanges;

use super::super::{Renderer3D, read_lock, write_lock};
use super::Entity;
use super::InstanceData;
use super::MotionValidity;
use super::PerObjectGpu;
use super::previous_instance_state;
use super::staging_capacity_for_instances;
use crate::gpu_culling::DirtyRange;
use crate::ik::{
    HISTORY_SLOT_NONE, HISTORY_SOURCE_COUNT, HISTORY_SOURCE_GENERATION, HISTORY_SOURCE_MAPPING,
    HISTORY_SOURCE_ORDER_KEPT, HISTORY_SOURCE_WORDS,
};
use upload_runs::upload_ranges;

#[cfg(any(test, feature = "test-util"))]
mod test_hooks;
mod upload_runs;

/// The per-frame inputs of a record build: the instances, their motion
/// validity and their ECS identities — three parallel slices that always
/// travel together, bundled so the build functions take one value instead
/// of growing a parameter list per input.
#[derive(Clone, Copy)]
pub(crate) struct InstanceFrame<'a> {
    /// This frame's instances, in dense instance order.
    pub(crate) instances: &'a [InstanceData],
    /// Per-instance motion validity; `[]` means "every instance is valid".
    pub(crate) motion_valid: &'a [MotionValidity],
    /// Entity per instance, same order; a shorter list leaves the tail
    /// without identity (no temporal reuse).
    pub(crate) entities: &'a [Entity],
}

impl<'a> InstanceFrame<'a> {
    /// Bundles the three per-frame slices.
    pub(crate) fn new(
        instances: &'a [InstanceData],
        motion_valid: &'a [MotionValidity],
        entities: &'a [Entity],
    ) -> Self {
        Self {
            instances,
            motion_valid,
            entities,
        }
    }
}

/// The previous frame's record build, keyed by the entity list it was
/// built for: the records themselves, the entity → record index map the
/// change feed resolves through, and the indices that moved last frame
/// (their `previous_model` must settle to their own model this frame).
///
/// Invariant: the per-object buffer holds exactly [`Self::records`] once
/// a build's dirty records are written, so the next build only has to
/// upload what it rebuilds. [`Renderer3D::upload_records`] keeps it by
/// writing under the same lock. The test-util staging hooks (the
/// `test_hooks` submodule) build without writing; they record what they
/// left unwritten, and the next write — the paired hook write or a
/// production upload — covers it.
#[derive(Default)]
pub(crate) struct RecordCache {
    /// Entity identities the cached records were built from, in record
    /// order. A mismatch with the frame's list forces a full rebuild.
    entities: Vec<Entity>,
    /// Cached records, one per entry of [`Self::entities`], patched or
    /// refilled in place by every build.
    records: Vec<PerObjectGpu>,
    /// Entity → record index; only the change feed and the settling
    /// refresh resolve through it, so a frame without changes touches no
    /// entry.
    index_by_entity: HashMap<Entity, u32>,
    /// Record indices that need one more rebuild: the records a change
    /// feed rebuilt last frame (their `previous_model` still holds the
    /// pre-move transform) plus the records built without any history
    /// (first appearance — their motion flag is still `Invalid`). Both
    /// settle exactly one frame later, against the then-known history.
    pending: Vec<u32>,
    /// The motion validity each record was built with (the frame's
    /// `motion_valid`, clipped to the record count; empty when the frame
    /// passes none). A patch also rebuilds the records whose validity
    /// changed without a pose change — a CPU-deformed custom mesh, a
    /// skinned palette that lost or regained its history — so no stale
    /// motion flag survives in the cache, and with it on the GPU.
    motion_valid: Vec<MotionValidity>,
    /// Eyes the cached camera-relative records were built against:
    /// `(current, previous)`. A moved camera, or a camera that stopped
    /// after a move, invalidates every relative model even when the
    /// instances themselves did not change.
    relative_eyes: Option<([f64; 3], [f64; 3])>,
    /// The test-util write state: the whole-frame reference switch and
    /// the staging hooks' write debt. Absent from production builds.
    #[cfg(any(test, feature = "test-util"))]
    pub(super) test_writes: test_hooks::TestWrites,
}

impl RecordCache {
    /// The entity identities of the cached records, in record order (the
    /// history alignment reads them at publication).
    pub(crate) fn entities(&self) -> &[Entity] {
        &self.entities
    }
}

impl Renderer3D {
    /// Test-util upload keyed by dense entity ids `0..instances.len()`.
    ///
    /// The first call rebuilds; later calls reuse the record cache unless
    /// the camera-relative eye pair changed. `#[doc(hidden)]`: GPU gates
    /// only, not a stable API.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn upload_instances_cached(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[InstanceData],
        exhaustive: bool,
    ) {
        let entities: Vec<Entity> = (0..instances.len() as u32).map(Entity::new).collect();
        let motion = vec![MotionValidity::Valid; instances.len()];
        let frame = InstanceFrame::new(instances, &motion, &entities);
        let changed = ComponentChanges {
            ids: Vec::new(),
            exhaustive,
        };
        let _ = self.upload_instances_with_changes(device, queue, frame, &changed);
    }

    /// One frame's instance upload: build the records into the cache
    /// (patching only what `changed` names when the cache can be trusted,
    /// see [`Self::stage_records`]), write their dirty runs into the
    /// per-object buffer, and sync the frame-cull mirror from the same
    /// records — all under one cache lock, so the buffer never falls
    /// behind the cache. `changed: None` (no change feed) rebuilds and
    /// re-mirrors the whole frame. Returns the ascending dirty indices.
    ///
    /// The cache write lock spans the whole upload: buffer growth and
    /// rebind, the queue writes, and the frame-cull sync (on a 1M scene
    /// that can be a BVH build or an O(N) audit). Nothing else takes the
    /// lock today (the test hooks run on the same thread, after the
    /// upload); a reader added later waits for the
    /// sync, by design — releasing it early would let the mirror sync
    /// from records another build already replaced.
    pub(super) fn upload_records(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: InstanceFrame<'_>,
        changed: Option<&ComponentChanges>,
    ) -> Vec<u32> {
        let mut cache = write_lock(&self.record_cache);
        // The build first: buffer growth inside it recreates the per-object
        // history and invalidates the alignment, which the source below must
        // observe.
        let dirty = self.stage_records(&mut cache, device, frame, changed);
        let slots = record_slots(&cache);
        self.ensure_history_source_capacity(device, slots);
        self.write_history_source(queue, &frame, slots);
        // A production upload writes exactly the dirty runs; a test-util
        // build may owe the whole frame (reference switch, hook debt).
        #[cfg(any(test, feature = "test-util"))]
        let full = cache.test_writes.take_full();
        #[cfg(not(any(test, feature = "test-util")))]
        let full = false;
        let ranges = upload_ranges(cache.records.len(), Some(&dirty), full);
        #[cfg(any(test, feature = "test-util"))]
        cache.test_writes.tally.add(&ranges);
        self.write_record_ranges(queue, &cache.records, &ranges);
        self.sync_frame_cull(queue, &cache.records, changed.map(|_| dirty.as_slice()));
        self.rewind_triangle_cull();
        dirty
    }

    /// Writes this upload's history source block: the mapping of the frame's
    /// dense order against the last publication (the header alone when the
    /// order is unchanged) and the slot count the history passes cover.
    ///
    /// The mapping is only meaningful against the order the history was
    /// actually published for: an upload whose generation does not match the
    /// publication (a growth invalidated the history) writes the sentinel
    /// instead. A history recreated empty by buffer growth must not reproject
    /// from zeros: the frame after the growth falls back to the CPU previous
    /// model and its publish re-fills the history.
    fn write_history_source(&self, queue: &wgpu::Queue, frame: &InstanceFrame<'_>, slots: u32) {
        let generation = self
            .history_generation
            .load(std::sync::atomic::Ordering::Relaxed);
        let alignment = read_lock(&self.published_history);
        let source = history_source_words(&alignment, generation, frame.entities, slots);
        drop(alignment);
        queue.write_buffer(
            &read_lock(&self.history_source),
            0,
            bytemuck::cast_slice(&source),
        );
        self.history_slots
            .store(slots, std::sync::atomic::Ordering::Relaxed);
    }

    /// Ensure the history source buffer fits the header plus `slots` mapping
    /// words, recreating it (the history pass builds its bind groups per
    /// dispatch, so a replacement is safe) when it does not.
    // qual:allow(iosp) reason: "buffer sizing: one size comparison, then at most one replacement; the branch is the decision itself"
    fn ensure_history_source_capacity(&self, device: &wgpu::Device, slots: u32) {
        let needed = history_source_bytes(slots);
        let current = read_lock(&self.history_source).size();
        if history_source_too_small(current, needed) {
            *write_lock(&self.history_source) = Self::create_history_source_buffer(device, slots);
        }
    }

    /// A copy of the first `count` records of the last build (clipped to
    /// the build), for the gates that compare them.
    #[cfg(test)]
    pub(crate) fn cached_records(&self, count: usize) -> Vec<PerObjectGpu> {
        let cache = read_lock(&self.record_cache);
        cache.records[..count.min(cache.records.len())].to_vec()
    }

    /// The single record build every entry point shares: buffer growth,
    /// then a patch of the changed records when the cache can be trusted
    /// (same entity list, a non-exhaustive feed naming less than half the
    /// frame, no buffer reallocation), a full rebuild otherwise. Returns
    /// the ascending indices of the records that changed.
    // qual:allow(iosp) reason: "Keep instance identities, previous transforms, and GPU staging aligned in one frame transition"
    fn stage_records(
        &self,
        cache: &mut RecordCache,
        device: &wgpu::Device,
        frame: InstanceFrame<'_>,
        changed: Option<&ComponentChanges>,
    ) -> Vec<u32> {
        let grew = self.ensure_instance_capacity(device, frame.instances.len());
        let count = frame
            .instances
            .len()
            .min(self.max_objects.load(std::sync::atomic::Ordering::Relaxed) as usize);
        let identity_complete = frame.entities.len() >= count;
        let eyes = (
            self.world_camera_eye().to_array(),
            self.previous_world_camera_eye().to_array(),
        );
        let relative_stale = self.camera_relative() && cache.relative_eyes != Some(eyes);
        let reusable = !grew
            && identity_complete
            && !relative_stale
            && cache.records.len() == count
            && cache.entities.len() == count
            && cache.motion_valid.len() == frame.motion_valid.len().min(count)
            && cache.entities == frame.entities[..count];
        let dirty = match changed {
            Some(changed)
                if reusable && !changed.exhaustive && !names_most_of_the_frame(changed, count) =>
            {
                self.patch_instance_records(cache, frame, changed)
            }
            _ => self.rebuild_instance_records(cache, count, frame, identity_complete),
        };
        cache.relative_eyes = Some(eyes);
        dirty
    }

    /// Full rebuild of every record: the pre-change-detection path, the
    /// first frame, and every frame whose cache cannot be trusted. Also
    /// refreshes the whole previous-transform map.
    fn rebuild_instance_records(
        &self,
        cache: &mut RecordCache,
        count: usize,
        frame: InstanceFrame<'_>,
        identity_complete: bool,
    ) -> Vec<u32> {
        let InstanceFrame {
            instances,
            motion_valid,
            entities,
        } = frame;
        let previous_by_entity = read_lock(&self.previous_instance_models);
        let mut next_by_entity = HashMap::with_capacity(count);
        let mut without_history: Vec<u32> = Vec::new();
        let records = &mut cache.records;
        records.clear();
        records.reserve(staging_capacity_for_instances(count));
        for (index, inst) in instances.iter().take(count).enumerate() {
            let entity = entities.get(index).copied();
            let has_history = identity_complete
                && entity.is_some_and(|entity| previous_by_entity.contains_key(&entity));
            if !has_history {
                without_history.push(index as u32);
            }
            let (previous, validity) = previous_instance_state(
                inst,
                entity,
                &previous_by_entity,
                motion_valid
                    .get(index)
                    .copied()
                    .unwrap_or(MotionValidity::Valid),
                identity_complete,
            );
            if identity_complete && let Some(entity) = entity {
                next_by_entity.insert(entity, inst.model_matrix);
            }
            records.push(self.record_for(inst, previous, validity));
        }
        drop(previous_by_entity);
        *write_lock(&self.previous_instance_models) = if identity_complete {
            next_by_entity
        } else {
            HashMap::new()
        };
        cache.entities.clear();
        cache.index_by_entity.clear();
        cache.pending.clear();
        if identity_complete {
            cache.entities.extend_from_slice(&entities[..count]);
            cache.index_by_entity.extend(
                cache
                    .entities
                    .iter()
                    .enumerate()
                    .map(|(index, entity)| (*entity, index as u32)),
            );
        }
        cache.pending = without_history;
        cache.motion_valid.clear();
        cache
            .motion_valid
            .extend_from_slice(&motion_valid[..motion_valid.len().min(count)]);
        (0..count as u32).collect()
    }

    /// Incremental rebuild: patch the cached records of the entities the
    /// change feed names and the ones that settled last frame, in place,
    /// and return their indices.
    fn patch_instance_records(
        &self,
        cache: &mut RecordCache,
        frame: InstanceFrame<'_>,
        changed: &ComponentChanges,
    ) -> Vec<u32> {
        let InstanceFrame {
            instances,
            motion_valid,
            entities,
        } = frame;
        let mut changed_indices: Vec<u32> = Vec::with_capacity(changed.ids.len());
        for entity in &changed.ids {
            if let Some(&index) = cache.index_by_entity.get(entity) {
                changed_indices.push(index);
            }
        }
        changed_indices.sort_unstable();
        changed_indices.dedup();
        let mut dirty: Vec<u32> = Vec::with_capacity(changed_indices.len() + cache.pending.len());
        dirty.extend_from_slice(&changed_indices);
        dirty.extend_from_slice(&cache.pending);
        let motion_valid = &motion_valid[..cache.motion_valid.len()];
        if cache.motion_valid != motion_valid {
            dirty.extend(validity_changes(&cache.motion_valid, motion_valid));
            cache.motion_valid.copy_from_slice(motion_valid);
        }
        dirty.sort_unstable();
        dirty.dedup();
        if dirty.is_empty() {
            return dirty;
        }
        let previous_by_entity = read_lock(&self.previous_instance_models);
        let mut next_by_entity = HashMap::with_capacity(dirty.len());
        let records = &mut cache.records;
        for &index in &dirty {
            let inst = &instances[index as usize];
            let entity = entities[index as usize];
            let (previous, validity) = previous_instance_state(
                inst,
                Some(entity),
                &previous_by_entity,
                motion_valid
                    .get(index as usize)
                    .copied()
                    .unwrap_or(MotionValidity::Valid),
                true,
            );
            next_by_entity.insert(entity, inst.model_matrix);
            records[index as usize] = self.record_for(inst, previous, validity);
        }
        drop(previous_by_entity);
        {
            let mut previous_models = write_lock(&self.previous_instance_models);
            for (entity, model) in next_by_entity {
                previous_models.insert(entity, model);
            }
        }
        cache.pending = changed_indices;
        dirty
    }

    /// Writes `ranges` of `records` into the per-object buffer, one
    /// `queue.write_buffer` per range (the `upload_per_objects` stage of
    /// the profile report).
    fn write_record_ranges(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        ranges: &[DirtyRange],
    ) {
        let buffer = read_lock(&self.per_object_buffer);
        let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
        for range in ranges {
            let (start, end) = (range.start as usize, (range.start + range.count) as usize);
            debug_assert!(
                end <= records.len(),
                "write run {start}..{end} past the {} cached records",
                records.len()
            );
            queue.write_buffer(
                &buffer,
                start as u64 * record_bytes,
                bytemuck::cast_slice(&records[start..end]),
            );
        }
    }
}

/// Whether the feed names so many records that resolving, sorting and
/// deduplicating their indices would cost more than rebuilding the frame
/// outright. Half the frame is the crossover on the 1M scene (a dense
/// feed is a sort of a million `u32`s, a rebuild is one linear pass).
fn names_most_of_the_frame(changed: &ComponentChanges, count: usize) -> bool {
    changed.ids.len().saturating_mul(2) >= count
}

/// Per-object slots one build covers.
fn record_slots(cache: &RecordCache) -> u32 {
    cache.records.len() as u32
}

/// Bytes of the history source block for `slots` mapping words.
fn history_source_bytes(slots: u32) -> u64 {
    (u64::from(HISTORY_SOURCE_WORDS) + u64::from(slots)) * crate::ik::WORD_BYTES
}

/// Whether `current` bytes cannot hold the history source block.
fn history_source_too_small(current: u64, needed: u64) -> bool {
    current < needed
}

/// The history source words of one upload: the header, then the mapping of
/// current dense slot → dense slot at publication when the order changed
/// (the sentinel for a slot whose entity has no published history).
///
/// The mapping is only claimed against the publication generation it was
/// computed for; the generation word itself is diagnostic (the kernel only
/// reads the order flag), the host decides alignment with its own counter.
fn history_source_words(
    alignment: &crate::ik::HistoryAlignment,
    generation: u32,
    entities: &[Entity],
    slots: u32,
) -> Vec<u32> {
    let aligned = alignment.generation == generation;
    let count = slots as usize;
    let identity = aligned
        && entities.len() >= count
        && alignment.entities.len() == count
        && alignment.entities == entities[..count];
    // The mapping is only read when the order flag is set, so an unchanged
    // order writes the header alone. Every mapping word starts at the
    // sentinel: a slot whose entity is missing from the frame list keeps the
    // CPU-staged previous model instead of borrowing slot 0's history.
    let mut source =
        vec![HISTORY_SLOT_NONE; HISTORY_SOURCE_WORDS as usize + if identity { 0 } else { count }];
    source[HISTORY_SOURCE_COUNT as usize] = slots;
    source[HISTORY_SOURCE_ORDER_KEPT as usize] = u32::from(!identity);
    source[HISTORY_SOURCE_GENERATION as usize] = if aligned { alignment.generation } else { 0 };
    if !identity {
        for (index, entity) in entities.iter().take(count).enumerate() {
            source[HISTORY_SOURCE_MAPPING as usize + index] = if aligned {
                alignment
                    .index
                    .get(entity)
                    .copied()
                    .unwrap_or(HISTORY_SLOT_NONE)
            } else {
                HISTORY_SLOT_NONE
            };
        }
    }
    source
}

/// The record indices whose requested motion validity (`frame`) differs
/// from the one their record was built with (`cached`); both slices
/// cover the same records. A frame-long byte compare finds no difference
/// on almost every frame, so the scan runs only when one exists.
fn validity_changes(cached: &[MotionValidity], frame: &[MotionValidity]) -> Vec<u32> {
    cached
        .iter()
        .zip(frame)
        .enumerate()
        .filter(|(_, (cached, requested))| cached != requested)
        .map(|(index, _)| index as u32)
        .collect()
}

impl Renderer3D {
    /// One record for `inst` with its already-resolved temporal history.
    ///
    /// Camera-relative renderers subtract the current (and previous) eye
    /// in `f64` so kilometre-scale translations stay millimetre-stable.
    /// Compatibility uploads the world matrix unchanged.
    fn record_for(
        &self,
        inst: &InstanceData,
        previous: glam::Mat4,
        validity: MotionValidity,
    ) -> PerObjectGpu {
        let model = self.uploaded_model(inst.model_matrix, false);
        let previous = self.uploaded_model(previous, true);
        PerObjectGpu {
            model: model.to_cols_array_2d(),
            normal_matrix: inst.normal_matrix.to_cols_array_2d(),
            previous_model: previous.to_cols_array_2d(),
            material_index: inst.material_index,
            motion_valid: validity.shader_flag(),
            _padding: [0; 2],
        }
    }
}

#[cfg(test)]
mod upload_tests;

#[cfg(test)]
mod tests {
    use super::super::MaterialIdx;
    use super::super::test_util;
    use super::test_hooks::StagedRecords;
    use super::{InstanceData, InstanceFrame, MotionValidity, PerObjectGpu, history_source_words};
    use glam::{Mat4, Vec3};
    use ornis_core::{ComponentChanges, Entity};

    /// A test frame: the device and renderer that stage it, `n` instances
    /// in slot order, and the entity list that keys them. The staging
    /// helpers below are methods so every test reads as frame steps
    /// instead of repeating the same five arguments.
    struct TestFrame {
        device: wgpu::Device,
        renderer: super::super::super::Renderer3D,
        instances: Vec<InstanceData>,
        entities: Vec<Entity>,
    }

    impl TestFrame {
        /// `None` on a host without an adapter.
        fn new(n: usize) -> Option<Self> {
            let (device, renderer) = renderer()?;
            Some(Self {
                device,
                renderer,
                instances: (0..n).map(|i| instance(i as f32)).collect(),
                entities: (0..n as u32).map(Entity::new).collect(),
            })
        }

        /// Stage without a change feed — the full-rebuild path.
        fn stage(&self) -> Vec<PerObjectGpu> {
            self.renderer.stage_instance_records(
                &self.device,
                InstanceFrame::new(&self.instances, &[], &self.entities),
            )
        }

        /// Stage driven by a change feed — the incremental path.
        fn stage_changed(&self, changed: &ComponentChanges) -> StagedRecords {
            self.renderer.stage_instance_records_changed(
                &self.device,
                InstanceFrame::new(&self.instances, &[], &self.entities),
                changed,
            )
        }

        /// A non-exhaustive feed naming the entities at `indices`.
        fn changed_at(&self, indices: &[usize]) -> ComponentChanges {
            let ids: Vec<Entity> = indices.iter().map(|&index| self.entities[index]).collect();
            changed(&ids)
        }

        /// The steady state the incremental tests start from: build, let
        /// the first-seen records settle, and return the settled records.
        fn primed(&self) -> Vec<PerObjectGpu> {
            let _ = self.stage();
            let settled = self.stage_changed(&no_changes());
            assert_eq!(
                settled.dirty.len(),
                self.instances.len(),
                "premise: every first-seen record settles once"
            );
            self.stage()
        }
    }

    /// One instance at translation `x`; record-identity only cares about
    /// the model matrix, so the normal matrix stays the identity.
    fn instance(x: f32) -> InstanceData {
        InstanceData {
            model_matrix: Mat4::from_translation(Vec3::new(x, 0.0, 0.0)),
            normal_matrix: Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        }
    }

    /// A non-exhaustive feed naming `ids`, in feed order.
    fn changed(ids: &[Entity]) -> ComponentChanges {
        ComponentChanges {
            ids: ids.to_vec(),
            exhaustive: false,
        }
    }

    /// An exhaustive feed: the id list cannot be trusted (log overflow,
    /// tracking enabled late).
    fn exhaustive() -> ComponentChanges {
        ComponentChanges {
            ids: Vec::new(),
            exhaustive: true,
        }
    }

    fn no_changes() -> ComponentChanges {
        changed(&[])
    }

    fn headless_config() -> wgpu::SurfaceConfiguration {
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

    fn renderer() -> Option<(wgpu::Device, super::super::super::Renderer3D)> {
        let (device, _queue) = test_util::try_device()?;
        let config = headless_config();
        Some((
            device.clone(),
            super::super::super::Renderer3D::new(&device, &config, 1),
        ))
    }

    /// A feed that names half the frame or more is a rebuild, not a
    /// patch: resolving and sorting that many indices costs more than one
    /// linear pass, so every record is reported dirty.
    #[test]
    fn a_dense_feed_rebuilds_the_whole_frame() {
        let Some(frame) = TestFrame::new(4) else {
            return;
        };
        let _ = frame.primed();
        let staged = frame.stage_changed(&frame.changed_at(&[0, 1]));
        assert_eq!(
            staged.dirty,
            vec![0, 1, 2, 3],
            "half the frame clears the density crossover"
        );
    }

    /// A frame with no reported changes rebuilds nothing: every record is
    /// byte-identical to the previous build and no dirty index is
    /// reported, so the culler uploads nothing for a static scene.
    #[test]
    fn unchanged_frame_rebuilds_nothing() {
        let Some(frame) = TestFrame::new(4) else {
            return;
        };
        let first = frame.primed();
        let second = frame.stage_changed(&no_changes());
        assert!(
            second.dirty.is_empty(),
            "nothing changed: nothing to upload"
        );
        assert_eq!(second.records, first, "a static frame keeps every record");
    }

    /// A reported entity change rebuilds only that record — the others are
    /// reused verbatim, and only the changed index is reported dirty.
    #[test]
    fn changed_entity_rebuilds_only_its_record() {
        let Some(mut frame) = TestFrame::new(4) else {
            return;
        };
        let base = frame.primed();
        frame.instances[2].model_matrix = Mat4::from_translation(Vec3::new(50.0, 0.0, 0.0));
        let moved = frame.stage_changed(&frame.changed_at(&[2]));
        assert_eq!(moved.dirty, vec![2], "only record 2 was mutated");
        assert_eq!(
            moved.records[2].model,
            frame.instances[2].model_matrix.to_cols_array_2d()
        );
        assert_eq!(moved.records[0], base[0]);
        assert_eq!(moved.records[1], base[1]);
        assert_eq!(moved.records[3], base[3]);
    }

    /// The frame after a move settles the mover: its record is rebuilt
    /// once more without a change-feed entry, so `previous_model` falls
    /// back to its own model (zero motion) instead of reporting last
    /// frame's displacement forever.
    #[test]
    fn settling_frame_zeroes_the_motion_of_the_moved_record() {
        let Some(mut frame) = TestFrame::new(3) else {
            return;
        };
        let _ = frame.primed();
        frame.instances[1].model_matrix = Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0));
        let moved = frame.stage_changed(&frame.changed_at(&[1]));
        assert_eq!(moved.dirty, vec![1]);

        let settled = frame.stage_changed(&no_changes());
        assert_eq!(settled.dirty, vec![1], "the mover settles one frame later");
        assert_eq!(
            settled.records[1].previous_model, settled.records[1].model,
            "a settled record reports zero motion"
        );
        assert_eq!(
            settled.records[1].motion_valid,
            MotionValidity::Valid.shader_flag()
        );

        let after_settle = frame.stage_changed(&no_changes());
        assert!(
            after_settle.dirty.is_empty(),
            "settling happens exactly once"
        );
    }

    /// A different entity list (spawn, despawn, reorder) invalidates the
    /// cache: every record is rebuilt and reported dirty, whatever the
    /// change feed claims.
    #[test]
    fn entity_list_change_forces_a_full_rebuild() {
        let Some(frame) = TestFrame::new(3) else {
            return;
        };
        let _ = frame.stage();
        let reordered = [frame.entities[2], frame.entities[0], frame.entities[1]];
        let full = frame.renderer.stage_instance_records_changed(
            &frame.device,
            InstanceFrame::new(&frame.instances, &[], &reordered),
            &no_changes(),
        );
        assert_eq!(full.dirty, vec![0, 1, 2], "a new order rebuilds all");
        assert_eq!(
            full.records[0].model,
            frame.instances[0].model_matrix.to_cols_array_2d(),
            "records stay in instance order — the entity list only keys them"
        );
    }

    /// An exhaustive change set (log overflow, tracking enabled late) also
    /// rebuilds everything — the feed itself says the id list cannot be
    /// trusted.
    #[test]
    fn exhaustive_change_set_forces_a_full_rebuild() {
        let Some(frame) = TestFrame::new(3) else {
            return;
        };
        let _ = frame.stage();
        let full = frame.stage_changed(&exhaustive());
        assert_eq!(full.dirty, vec![0, 1, 2]);
    }

    /// A full build (no change feed) still primes the cache, so the next
    /// frame with a feed goes incremental — the feed does not have to be
    /// present from the very first frame.
    #[test]
    fn full_build_primes_the_cache_for_a_later_feed() {
        let Some(mut frame) = TestFrame::new(3) else {
            return;
        };
        let base = frame.primed();
        frame.instances[0].model_matrix = Mat4::from_translation(Vec3::new(-7.0, 0.0, 0.0));
        let patched = frame.stage_changed(&frame.changed_at(&[0]));
        assert_eq!(patched.dirty, vec![0]);
        assert_eq!(
            patched.records[0].model,
            frame.instances[0].model_matrix.to_cols_array_2d()
        );
        assert_eq!(patched.records[1], base[1]);
        assert_eq!(patched.records[2], base[2]);
    }

    /// A published alignment over `entities`, pinned to `generation`.
    fn alignment(entities: &[Entity], generation: u32) -> crate::ik::HistoryAlignment {
        crate::ik::HistoryAlignment {
            entities: entities.to_vec(),
            index: entities
                .iter()
                .enumerate()
                .map(|(index, entity)| (*entity, index as u32))
                .collect(),
            generation,
        }
    }

    /// The source header: slot count, order flag, generation word.
    fn header(source: &[u32]) -> [u32; 3] {
        [source[0], source[1], source[2]]
    }

    /// The same dense order in the same generation needs no mapping: the
    /// source is the header alone and the kernel takes the identity path.
    #[test]
    fn history_source_keeps_a_same_order_to_the_header() {
        let entities = [Entity::new(1), Entity::new(2), Entity::new(3)];
        let source = history_source_words(&alignment(&entities, 7), 7, &entities, 3);
        assert_eq!(header(&source), [3, 0, 7]);
        assert_eq!(
            source.len(),
            crate::ik::HISTORY_SOURCE_WORDS as usize,
            "an unchanged order writes no mapping word"
        );
    }

    /// A reordered dense order maps every slot to the slot its entity held at
    /// publication.
    #[test]
    fn history_source_maps_a_reordered_order() {
        let published = [Entity::new(1), Entity::new(2), Entity::new(3)];
        let current = [published[2], published[0], published[1]];
        let source = history_source_words(&alignment(&published, 7), 7, &current, 3);
        assert_eq!(
            header(&source),
            [3, 1, 7],
            "the order flag turns the mapping on"
        );
        assert_eq!(&source[3..], &[2, 0, 1]);
    }

    /// An upload that did not follow the publication (a growth bumped the
    /// generation) maps nothing: every slot keeps its CPU-staged previous
    /// model instead of borrowing history that was never written.
    #[test]
    fn history_source_drops_a_stale_generation() {
        let entities = [Entity::new(1), Entity::new(2)];
        let source = history_source_words(&alignment(&entities, 7), 8, &entities, 2);
        assert_eq!(header(&source), [2, 1, 0], "a stale mapping is discarded");
        assert_eq!(&source[3..], &[crate::ik::HISTORY_SLOT_NONE; 2]);
    }

    /// Slots naming an entity the publication does not know, or naming no
    /// entity at all, keep the sentinel: no history is borrowed for them.
    #[test]
    fn history_source_maps_unknown_and_unlisted_slots_to_the_sentinel() {
        let published = [Entity::new(1), Entity::new(2)];
        let current = [Entity::new(9), published[1], Entity::new(8)];
        let source = history_source_words(&alignment(&published, 3), 3, &current, 3);
        assert_eq!(header(&source), [3, 1, 3]);
        assert_eq!(
            &source[3..],
            &[
                crate::ik::HISTORY_SLOT_NONE,
                1,
                crate::ik::HISTORY_SLOT_NONE
            ]
        );
    }

    /// A shorter frame entity list than the slot count leaves the tail at the
    /// sentinel instead of reading past the list.
    #[test]
    fn history_source_clips_a_short_entity_list() {
        let published = [Entity::new(1), Entity::new(2)];
        let current = [published[0]];
        let source = history_source_words(&alignment(&published, 3), 3, &current, 3);
        assert_eq!(header(&source), [3, 1, 3]);
        assert_eq!(
            &source[3..],
            &[
                0,
                crate::ik::HISTORY_SLOT_NONE,
                crate::ik::HISTORY_SLOT_NONE
            ]
        );
    }

    /// A camera-relative static instance rebuilds when the camera moves
    /// and again when it stops, so `previous_model` matches the previous
    /// eye even if the host does not re-upload a changed pose.
    #[test]
    fn camera_relative_records_rebuild_when_the_camera_moves_then_stops() {
        let Some((device, queue)) = test_util::try_device() else {
            return;
        };
        let renderer = super::super::super::Renderer3D::new_with_large_world(
            &device,
            &headless_config(),
            1,
            crate::LargeWorldConfig::LARGE_WORLD,
        );
        let model = Mat4::from_translation(Vec3::new(20_000.0, 0.0, -8.0));
        let instances = [InstanceData {
            model_matrix: model,
            normal_matrix: Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        }];
        let entities = [Entity::new(0)];
        let frame = InstanceFrame::new(&instances, &[], &entities);
        let eye_a = [20_000.0, 0.0, 0.0];
        let eye_b = [20_000.0, 0.0, 0.001];
        renderer.set_camera_f64(&queue, &Mat4::IDENTITY.to_cols_array_2d(), eye_a);
        let _ = renderer.stage_instance_records(&device, frame);
        renderer.set_camera_f64(&queue, &Mat4::IDENTITY.to_cols_array_2d(), eye_b);
        let moved = renderer.stage_instance_records_changed(&device, frame, &no_changes());
        assert!(
            !moved.dirty.is_empty(),
            "a camera move must rebuild camera-relative records"
        );
        let after_move = renderer.cached_records(1);
        renderer.set_camera_f64(&queue, &Mat4::IDENTITY.to_cols_array_2d(), eye_b);
        let stopped = renderer.stage_instance_records_changed(&device, frame, &no_changes());
        assert!(
            !stopped.dirty.is_empty(),
            "a camera that stops after a move must rebuild previous_model"
        );
        let after_stop = renderer.cached_records(1);
        assert_eq!(
            after_stop[0].previous_model, after_move[0].model,
            "previous_model after the stop must be the model relative to the stopped eye"
        );
        let stale_previous =
            crate::large_world::camera_relative_model(model, glam::DVec3::from_array(eye_a));
        assert_ne!(
            after_stop[0].previous_model,
            stale_previous.to_cols_array_2d(),
            "previous_model must not stay relative to the eye before the move"
        );
    }
}
