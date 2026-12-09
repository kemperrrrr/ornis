//! Test-util staging hooks of the record build and the cache's write
//! state: the hooks build without writing (the culling bench times the
//! two halves apart) and record the write they owe; the whole-frame
//! reference switch serves the frame A/B. Compiled only under `test` /
//! `test-util`; a production build has no such state, and every write
//! there is exactly the build's dirty runs.

use ornis_core::ComponentChanges;

use super::super::super::{Renderer3D, write_lock};
use super::{DirtyRange, InstanceFrame, PerObjectGpu, upload_ranges};

/// What the per-object buffer may still lack of the cached records after
/// staging hooks built records without writing them.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) enum WriteDebt {
    /// The buffer holds every cached record.
    #[default]
    Settled,
    /// The buffer differs from the cache at most at these ascending
    /// indices (one unwritten build).
    Runs(Vec<u32>),
    /// The buffer may differ anywhere (two unwritten builds).
    Whole,
}

/// The test-util write state of one [`RecordCache`](super::RecordCache).
#[derive(Debug, Default)]
pub(crate) struct TestWrites {
    /// Every write covers the whole frame, as before the dirty runs (the
    /// `off_full` reference of the frame A/B).
    pub(crate) force_full: bool,
    /// The unwritten part of the cache.
    pub(crate) debt: WriteDebt,
    /// Every record write so far (#361).
    pub(crate) tally: WriteTally,
}

/// `queue.write_buffer` calls and bytes into the per-object buffer since
/// the renderer was created (#361): the frame A/B gates the dirty-run
/// upload on these instead of on runner time.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WriteTally {
    /// Record writes, one per run.
    pub(crate) calls: u64,
    /// Bytes those writes carried.
    pub(crate) bytes: u64,
}

impl WriteTally {
    /// Counts the writes of `ranges`, one call per run.
    pub(crate) fn add(&mut self, ranges: &[DirtyRange]) {
        let record_bytes = std::mem::size_of::<PerObjectGpu>() as u64;
        for range in ranges {
            self.calls += 1;
            self.bytes += u64::from(range.count) * record_bytes;
        }
    }
}

impl TestWrites {
    /// A staging hook built `dirty` without writing it: the buffer now
    /// lacks those records, or anything after a second unwritten build.
    pub(crate) fn owe(&mut self, dirty: &[u32]) {
        self.debt = match self.debt {
            WriteDebt::Settled => WriteDebt::Runs(dirty.to_vec()),
            WriteDebt::Runs(_) | WriteDebt::Whole => WriteDebt::Whole,
        };
    }

    /// Whether a production upload must write the whole frame: the
    /// reference switch, or any debt (the build's own dirty runs would
    /// not cover it). Settles the debt.
    pub(crate) fn take_full(&mut self) -> bool {
        let owed = std::mem::take(&mut self.debt) != WriteDebt::Settled;
        self.force_full || owed
    }
}

/// One staged frame's records plus the ascending record indices whose
/// content differs from the previously staged frame — the return value
/// of the staging hooks (tests and the culling bench); production frames
/// read the records from the cache instead of copying them out.
///
/// A full rebuild reports every index; an incremental one reports only
/// the rebuilt records (the changed entities and the movers that settled
/// last frame).
pub(crate) struct StagedRecords {
    /// This frame's per-object records, in dense instance order.
    pub(crate) records: Vec<PerObjectGpu>,
    /// Ascending, deduplicated record indices that changed this frame.
    pub(crate) dirty: Vec<u32>,
}

impl Renderer3D {
    /// Test-util hook: the record build alone, without a change feed (a
    /// full conversion). Returns a copy of the built records and owes
    /// their write ([`Self::write_instance_records`], or the next
    /// production upload writes the whole frame), see [`RecordCache`](super::RecordCache).
    /// The copy is the test's own (the production staging shares the
    /// records instead, #345).
    pub(in super::super) fn stage_instance_records(
        &self,
        device: &wgpu::Device,
        frame: InstanceFrame<'_>,
    ) -> Vec<PerObjectGpu> {
        let mut cache = write_lock(&self.record_cache);
        let dirty = self.stage_records(&mut cache, device, frame, None);
        cache.test_writes.owe(&dirty);
        cache.records.to_vec()
    }

    /// Test-util hook: [`Self::stage_instance_records`] driven by an ECS
    /// change feed, returning a copy of every record and the dirty
    /// indices.
    pub(in super::super) fn stage_instance_records_changed(
        &self,
        device: &wgpu::Device,
        frame: InstanceFrame<'_>,
        changed: &ComponentChanges,
    ) -> StagedRecords {
        let mut cache = write_lock(&self.record_cache);
        let dirty = self.stage_records(&mut cache, device, frame, Some(changed));
        cache.test_writes.owe(&dirty);
        StagedRecords {
            records: cache.records.to_vec(),
            dirty,
        }
    }

    /// Test-util hook: the write half of the hooks above — exactly what
    /// they left unwritten (the dirty runs of one build, the whole frame
    /// after two), straight from the cache, so the write can neither miss
    /// a record nor take indices from another build.
    pub(in super::super) fn write_instance_records(&self, queue: &wgpu::Queue) {
        let mut cache = write_lock(&self.record_cache);
        let len = cache.records.len();
        let full = cache.test_writes.force_full;
        let ranges = match std::mem::take(&mut cache.test_writes.debt) {
            WriteDebt::Settled => upload_ranges(len, Some(&[]), full),
            WriteDebt::Runs(dirty) => upload_ranges(len, Some(&dirty), full),
            WriteDebt::Whole => upload_ranges(len, None, full),
        };
        cache.test_writes.tally.add(&ranges);
        self.write_record_ranges(queue, &cache.records, &ranges);
        self.write_cull_spheres(queue, &cache.records, &ranges);
    }
}
