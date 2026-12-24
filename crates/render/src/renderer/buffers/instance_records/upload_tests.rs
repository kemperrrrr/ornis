//! The dirty-run upload (#337). [`upload_ranges`] picks the write runs;
//! on a device the per-object buffer read back after every upload must
//! equal both the record cache and a reference renderer that rebuilds
//! every frame without a change feed. A skipped write, or a patch that
//! leaves the cache wrong, cannot hide behind a cache that only agrees
//! with itself.

use super::super::super::{Renderer3D, read_lock, test_util, write_lock};
use super::super::{InstanceData, MaterialIdx, MotionValidity, PerObjectGpu};
use super::test_hooks::WriteDebt;
use super::upload_runs::MERGE_GAP_RECORDS;
use super::{DirtyRange, InstanceFrame, upload_ranges};
use glam::{Mat4, Vec3};
use ornis_core::{ComponentChanges, Entity};

const RECORD_BYTES: usize = std::mem::size_of::<PerObjectGpu>();

/// A [`Rig`] of `slots`, or a loud skip (and return) on an adapter-less host.
macro_rules! rig_or_skip {
    ($slots:expr, $name:literal) => {
        match Rig::new($slots) {
            Some(rig) => rig,
            None => {
                eprintln!("SKIPPED ({}): no wgpu adapter", $name);
                return;
            }
        }
    };
}

fn run(start: u32, count: u32) -> DirtyRange {
    DirtyRange { start, count }
}

/// A static frame writes nothing; the reference switch still writes it.
#[test]
fn no_dirty_index_writes_nothing_unless_forced() {
    assert_eq!(upload_ranges(1000, Some(&[]), false), Vec::new());
    assert_eq!(upload_ranges(1000, Some(&[]), true), vec![run(0, 1000)]);
    assert_eq!(upload_ranges(0, None, true), Vec::new());
}

/// A rebuild (every index dirty) and a write without dirty indices are
/// one write over the frame.
#[test]
fn every_index_dirty_is_one_full_write() {
    let all: Vec<u32> = (0..64).collect();
    assert_eq!(upload_ranges(64, Some(&all), false), vec![run(0, 64)]);
    assert_eq!(upload_ranges(64, None, false), vec![run(0, 64)]);
}

/// A clean gap up to the call cost is rewritten, one record more splits
/// the write.
#[test]
fn runs_merge_across_gaps_up_to_the_call_cost() {
    let gap = MERGE_GAP_RECORDS;
    let len = 4 * (gap as usize + 2);
    assert_eq!(
        upload_ranges(len, Some(&[0, 1 + gap]), false),
        vec![run(0, 2 + gap)]
    );
    assert_eq!(
        upload_ranges(len, Some(&[0, 2 + gap]), false),
        vec![run(0, 1), run(2 + gap, 1)]
    );
}

/// Sparse runs far apart stay separate writes.
#[test]
fn sparse_runs_stay_apart() {
    let ranges = upload_ranges(100_000, Some(&[10, 11, 12, 20, 50_000]), false);
    assert_eq!(ranges, vec![run(10, 11), run(50_000, 1)]);
}

/// Movers closer than the call cost merge into one write from the first
/// to the last mover instead of one call each.
#[test]
fn close_movers_merge_into_one_write() {
    let stride = MERGE_GAP_RECORDS as usize / 2 + 1;
    let movers: Vec<u32> = (0..100_000).step_by(stride).collect();
    let last = *movers.last().expect("movers");
    assert_eq!(
        upload_ranges(100_000, Some(&movers), false),
        vec![run(0, last + 1)]
    );
}

/// Device, queue, the renderer under test, and the reference renderer
/// that rebuilds every frame without a change feed.
struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    reference: Renderer3D,
    instances: Vec<InstanceData>,
    entities: Vec<Entity>,
    motion_valid: Vec<MotionValidity>,
}

impl Rig {
    fn new(n: usize) -> Option<Self> {
        let (device, queue) = test_util::try_device()?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: 64,
            height: 64,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let mut rig = Self {
            renderer: Renderer3D::new(&device, &config, 1),
            reference: Renderer3D::new(&device, &config, 1),
            device,
            queue,
            instances: Vec::new(),
            entities: Vec::new(),
            motion_valid: Vec::new(),
        };
        rig.resize(n);
        Some(rig)
    }

    /// `n` instances in slot order, entity `i` at slot `i`, all valid.
    fn resize(&mut self, n: usize) {
        self.instances = (0..n)
            .map(|index| InstanceData {
                model_matrix: Mat4::from_translation(Vec3::new(index as f32, 0.0, 0.0)),
                normal_matrix: Mat4::IDENTITY,
                material_index: MaterialIdx::from_raw(0),
            })
            .collect();
        self.entities = (0..n as u32).map(Entity::new).collect();
        self.motion_valid = vec![MotionValidity::Valid; n];
    }

    fn frame(&self) -> InstanceFrame<'_> {
        InstanceFrame::new(&self.instances, &self.motion_valid, &self.entities)
    }

    /// Moves the instances at `indices` and returns their change feed
    /// (`exhaustive` for the first frame of a list).
    fn move_instances(&mut self, indices: &[usize], exhaustive: bool) -> ComponentChanges {
        for &index in indices {
            self.instances[index].model_matrix *= Mat4::from_translation(Vec3::Y);
        }
        ComponentChanges {
            ids: indices.iter().map(|&index| self.entities[index]).collect(),
            exhaustive,
        }
    }

    /// The reference renderer's frame: a full rebuild, no change feed.
    fn upload_reference(&self) {
        let _ = self
            .reference
            .upload_records(&self.device, &self.queue, self.frame(), None);
    }

    /// [`Self::move_instances`], then the production upload of the frame
    /// (and the reference's). Returns the dirty indices.
    fn upload_moved(&mut self, indices: &[usize], exhaustive: bool) -> Vec<u32> {
        let changes = self.move_instances(indices, exhaustive);
        let frame = self.frame();
        let dirty =
            self.renderer
                .upload_instances_with_changes(&self.device, &self.queue, frame, &changes);
        self.upload_reference();
        dirty
    }

    /// [`Self::move_instances`], then the test-util staging hook alone
    /// (no write; the reference uploads as usual).
    fn stage_moved(&mut self, indices: &[usize], exhaustive: bool) {
        let changes = self.move_instances(indices, exhaustive);
        let frame = self.frame();
        let _ = self
            .renderer
            .stage_instance_records_changed(&self.device, frame, &changes);
        self.upload_reference();
    }

    /// The history source header (slot count, order flag, publication
    /// generation) of the last upload.
    fn history_source(&self) -> [u32; 3] {
        let buffer = read_lock(&self.renderer.history_source);
        let bytes =
            crate::read_bytes_back(&self.device, &self.queue, &buffer, 12).expect("history source");
        let words: &[u32] = bytemuck::cast_slice(&bytes);
        [words[0], words[1], words[2]]
    }

    /// The slot mapping words of the last upload (empty when the order was
    /// kept and the upload wrote the header alone).
    fn history_mapping(&self) -> Vec<u32> {
        let [count, flag, _] = self.history_source();
        if flag == 0 || count == 0 {
            return Vec::new();
        }
        let buffer = read_lock(&self.renderer.history_source);
        let bytes =
            crate::read_bytes_back(&self.device, &self.queue, &buffer, u64::from(3 + count) * 4)
                .expect("history source");
        let words: &[u32] = bytemuck::cast_slice(&bytes);
        words[3..].iter().take(count as usize).copied().collect()
    }

    /// The per-object buffer's first `len` records, as bytes.
    fn resident(&self) -> Vec<u8> {
        let bytes = (self.instances.len() * RECORD_BYTES) as u64;
        let buffer = read_lock(&self.renderer.per_object_buffer);
        let resident = crate::read_bytes_back(&self.device, &self.queue, &buffer, bytes)
            .expect("per-object readback");
        drop(buffer);
        resident[..bytes as usize].to_vec()
    }

    /// The cached records of the renderer under test, as bytes, after
    /// checking them against the reference's full rebuild.
    fn expected(&self, label: &str) -> Vec<u8> {
        let n = self.instances.len();
        let records = self.renderer.cached_records(n);
        let reference = self.reference.cached_records(n);
        assert_eq!(records.len(), n, "{label}: cache size");
        let records: &[u8] = bytemuck::cast_slice(&records);
        assert!(
            records == bytemuck::cast_slice::<PerObjectGpu, u8>(&reference),
            "{label}: the patched cache differs from a full rebuild"
        );
        records.to_vec()
    }

    /// Panics unless the resident records equal the cache, and the cache
    /// equals the full rebuild.
    fn assert_resident(&self, label: &str) {
        assert!(
            self.resident() == self.expected(label),
            "{label}: the per-object buffer differs from the record cache"
        );
    }

    /// Overwrites record `index` in the per-object buffer behind the
    /// cache's back.
    fn corrupt(&self, index: usize) {
        let buffer = read_lock(&self.renderer.per_object_buffer);
        let garbage = [0xAB_u8; RECORD_BYTES];
        let offset = (index * RECORD_BYTES) as u64;
        self.queue.write_buffer(&buffer, offset, &garbage);
    }
}

/// Every upload kind leaves the buffer equal to the cache and to a full
/// rebuild: the first (exhaustive) frame, the settle frame, a static
/// frame, a sparse move (runs), close movers (one merged run), a feed
/// naming most of the frame, a reordered entity list of the same length
/// (both rebuild), growth (new buffer, full write), and a shrunk list.
#[test]
fn dirty_uploads_match_the_cache_and_a_full_rebuild() {
    let mut rig = rig_or_skip!(4096, "dirty_uploads_match_the_cache_and_a_full_rebuild");
    assert_eq!(rig.upload_moved(&[], true).len(), 4096, "first frame");
    rig.assert_resident("first frame");
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("settle frame");
    assert!(rig.upload_moved(&[], false).is_empty(), "static frame");
    rig.assert_resident("static frame");
    assert_eq!(rig.upload_moved(&[3, 4, 2000], false), vec![3, 4, 2000]);
    rig.assert_resident("sparse move");
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("sparse settle");
    let close: Vec<usize> = (7..4096).step_by(100).collect();
    let _ = rig.upload_moved(&close, false);
    rig.assert_resident("close movers");
    let most: Vec<usize> = (0..3000).collect();
    assert_eq!(
        rig.upload_moved(&most, false).len(),
        4096,
        "most of the frame"
    );
    rig.assert_resident("most of the frame");
    rig.entities.swap(0, 1);
    assert_eq!(rig.upload_moved(&[], false).len(), 4096, "reordered list");
    rig.assert_resident("reordered list");
    rig.resize(9000);
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("grown buffer");
    rig.resize(1000);
    let _ = rig.upload_moved(&[5], false);
    rig.assert_resident("shrunk list");
}

/// A publication pins the staged order: a second publication without a
/// reorder keeps the snapshot (only the generation moves), while a reorder
/// republishes the new entity list.
#[test]
fn publications_keep_a_same_order_snapshot_and_replace_a_reorder() {
    let mut rig = rig_or_skip!(
        4,
        "publications_keep_a_same_order_snapshot_and_replace_a_reorder"
    );
    rig.upload_moved(&[], true);
    rig.renderer.publish_history_for_test();
    let first = rig.renderer.published_history_for_test();
    assert_eq!(first.0, first.1, "the publication installs its generation");
    rig.renderer.publish_history_for_test();
    let second = rig.renderer.published_history_for_test();
    assert_eq!(
        second.0,
        first.0 + 1,
        "every publication bumps the generation"
    );
    assert_eq!(second.1, second.0);
    assert_eq!(second.2, first.2, "the same order keeps the snapshot");
    rig.entities.swap(0, 1);
    rig.upload_moved(&[], false);
    rig.renderer.publish_history_for_test();
    let reordered = rig.renderer.published_history_for_test();
    assert_eq!(
        reordered.2, rig.entities,
        "a reorder republishes the new order"
    );
}

/// The history source follows the publication, not the previous build: an
/// upload only claims the dense order when the history was published for it
/// (the generation matches), and a reorder maps entities instead of
/// dropping the history.
#[test]
fn history_source_tracks_the_published_order() {
    let mut rig = rig_or_skip!(4, "history_source_tracks_the_published_order");
    rig.upload_moved(&[0], true);
    assert_eq!(
        rig.history_source()[..2],
        [4, 1],
        "no history on the first upload"
    );
    // Two uploads before a render: the second cannot claim the first's
    // order, because no publish happened in between.
    rig.upload_moved(&[1], false);
    assert_eq!(
        rig.history_source()[..2],
        [4, 1],
        "no publish between the uploads"
    );
    rig.renderer.publish_history_for_test();
    rig.upload_moved(&[1], false);
    let published = rig.history_source();
    assert_eq!(
        published[..2],
        [4, 0],
        "the same dense order keeps the history"
    );
    assert_ne!(
        published[2], 0,
        "the source carries the publication generation"
    );
    // A reorder keeps the history through the entity mapping.
    rig.entities.swap(0, 1);
    rig.upload_moved(&[0], false);
    assert_eq!(
        rig.history_source()[..2],
        [4, 1],
        "a reorder reads the mapping"
    );
    assert_eq!(
        rig.history_mapping(),
        vec![1, 0, 2, 3],
        "slot i maps to the entity's slot at publication"
    );
    // Two uploads before the next publish: both map against the published
    // order, not against the first upload's order.
    rig.entities = vec![
        rig.entities[2],
        rig.entities[0],
        rig.entities[1],
        rig.entities[3],
    ];
    rig.upload_moved(&[0], false);
    assert_eq!(rig.history_mapping(), vec![2, 1, 0, 3]);
    rig.upload_moved(&[0], false);
    assert_eq!(
        rig.history_mapping(),
        vec![2, 1, 0, 3],
        "the second upload maps against the publication, not the first upload"
    );
    // After the publish the new order is the identity.
    rig.renderer.publish_history_for_test();
    rig.upload_moved(&[1], false);
    assert_eq!(
        rig.history_source()[..2],
        [4, 0],
        "the published order is kept"
    );
}

/// A frame whose entity list is shorter than the instance list maps the
/// tail slots to the sentinel: no history is borrowed for an identity the
/// frame does not name.
#[test]
fn history_mapping_never_borrows_for_unnamed_tail_slots() {
    let mut rig = rig_or_skip!(4, "history_mapping_never_borrows_for_unnamed_tail_slots");
    rig.upload_moved(&[], true);
    rig.renderer.publish_history_for_test();
    rig.entities.truncate(2);
    rig.renderer.upload_instances_with_motion_flags(
        &rig.device,
        &rig.queue,
        &rig.instances,
        &rig.motion_valid,
        &rig.entities,
    );
    assert_eq!(
        rig.history_mapping(),
        vec![0, 1, u32::MAX, u32::MAX],
        "named slots map, unnamed ones keep the staged previous model"
    );
}

/// A buffer growth recreates the history empty: every upload before the next
/// publish falls back to the CPU previous model, not only the upload that saw
/// the growth.
#[test]
fn history_growth_keeps_the_fallback_for_every_upload_before_a_publish() {
    let mut rig = rig_or_skip!(
        4,
        "history_growth_keeps_the_fallback_for_every_upload_before_a_publish"
    );
    rig.upload_moved(&[], true);
    rig.renderer.publish_history_for_test();
    rig.resize(9000);
    rig.upload_moved(&[], false);
    assert_eq!(
        rig.history_source()[..2],
        [9000, 1],
        "the growth invalidates the history"
    );
    assert!(
        rig.history_mapping().iter().all(|slot| *slot == u32::MAX),
        "no slot maps into a recreated empty history"
    );
    rig.upload_moved(&[], false);
    assert_eq!(
        rig.history_source()[..2],
        [9000, 1],
        "a second upload before a publish still cannot claim it"
    );
}

/// A motion-validity flip without a pose change (a custom mesh turning
/// CPU-deformed, a palette losing its history) rebuilds that record
/// alone, both ways.
#[test]
fn validity_flips_rebuild_their_record() {
    let mut rig = rig_or_skip!(512, "validity_flips_rebuild_their_record");
    let _ = rig.upload_moved(&[], true);
    let _ = rig.upload_moved(&[], false);
    rig.motion_valid[500] = MotionValidity::Invalid;
    assert_eq!(rig.upload_moved(&[], false), vec![500], "turned invalid");
    rig.assert_resident("turned invalid");
    rig.motion_valid[500] = MotionValidity::Valid;
    assert_eq!(rig.upload_moved(&[], false), vec![500], "valid again");
    rig.assert_resident("valid again");
}

/// A static frame really writes nothing (a record overwritten behind the
/// cache stays overwritten), and the reference switch writes the frame.
#[test]
fn static_frames_write_nothing_until_forced() {
    let mut rig = rig_or_skip!(1024, "static_frames_write_nothing_until_forced");
    let _ = rig.upload_moved(&[], true);
    let _ = rig.upload_moved(&[], false);
    rig.corrupt(7);
    assert!(rig.upload_moved(&[], false).is_empty(), "static frame");
    let (resident, expected) = (rig.resident(), rig.expected("static frame"));
    let record = 7 * RECORD_BYTES..8 * RECORD_BYTES;
    assert!(
        resident[record.clone()] != expected[record.clone()],
        "no write"
    );
    assert!(
        resident[record.end..] == expected[record.end..],
        "rest intact"
    );
    write_lock(&rig.renderer.record_cache)
        .test_writes
        .force_full = true;
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("forced full write");
}

/// The staging hooks owe their write: the hook write settles one build's
/// runs or, after two unwritten builds, the whole frame; a production
/// upload after an unwritten build writes the whole frame — even when
/// its own build has nothing to rebuild (here a validity flip the hook
/// build already took into the cache).
#[test]
fn staging_hooks_owe_their_write() {
    let mut rig = rig_or_skip!(512, "staging_hooks_owe_their_write");
    rig.stage_moved(&[], true);
    rig.renderer.write_instance_records(&rig.queue);
    rig.assert_resident("hook first frame");
    rig.stage_moved(&[9, 300], false);
    rig.renderer.write_instance_records(&rig.queue);
    rig.assert_resident("hook sparse move");
    rig.stage_moved(&[5], false);
    rig.stage_moved(&[7], false);
    assert_eq!(
        read_lock(&rig.renderer.record_cache).test_writes.debt,
        WriteDebt::Whole,
        "two unwritten builds"
    );
    rig.renderer.write_instance_records(&rig.queue);
    rig.assert_resident("hook write after two builds");
    rig.stage_moved(&[], false);
    rig.renderer.write_instance_records(&rig.queue);
    rig.motion_valid[11] = MotionValidity::Invalid;
    rig.stage_moved(&[], false);
    assert!(
        rig.upload_moved(&[], false).is_empty(),
        "nothing to rebuild"
    );
    rig.assert_resident("production upload after an unwritten build");
}

/// The write tally (#361) counts exactly the runs each upload writes: one
/// call over the frame for the first upload and under the reference
/// switch, the merged dirty runs for a sparse move, nothing for a static
/// frame.
#[test]
fn write_tally_counts_the_runs_of_every_upload() {
    let len = 4096;
    let mut rig = rig_or_skip!(len, "write_tally_counts_the_runs_of_every_upload");
    let tally = |rig: &Rig| {
        let tally = read_lock(&rig.renderer.record_cache).test_writes.tally;
        (tally.calls, tally.bytes)
    };
    let frame_bytes = (len * RECORD_BYTES) as u64;
    let _ = rig.upload_moved(&[], true);
    assert_eq!(tally(&rig), (1, frame_bytes), "first frame");
    // The first frame's records settle on the next one (a rebuild of
    // every record); the sparse move must come after that.
    while !rig.upload_moved(&[], false).is_empty() {}
    let before = tally(&rig);
    let dirty = rig.upload_moved(&[10, 20, 3000], false);
    assert_eq!(dirty, vec![10, 20, 3000], "sparse move");
    let runs = upload_ranges(len, Some(&dirty), false);
    let records: u64 = runs.iter().map(|range| u64::from(range.count)).sum();
    assert_eq!(runs.len(), 2, "10 and 20 merge, 3000 stays apart");
    assert_eq!(
        tally(&rig),
        (before.0 + 2, before.1 + records * RECORD_BYTES as u64),
        "sparse move"
    );
    while !rig.upload_moved(&[], false).is_empty() {}
    let settled = tally(&rig);
    assert!(rig.upload_moved(&[], false).is_empty(), "static frame");
    assert_eq!(tally(&rig), settled, "a static frame writes nothing");
    write_lock(&rig.renderer.record_cache)
        .test_writes
        .force_full = true;
    let _ = rig.upload_moved(&[], false);
    assert_eq!(
        tally(&rig),
        (settled.0 + 1, settled.1 + frame_bytes),
        "forced full write"
    );
}
