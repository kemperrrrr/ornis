//! Test-util staging hooks of the record build and the cache's write
//! state: the hooks build without writing (the culling bench times the
//! two halves apart) and record the write they owe; the whole-frame
//! reference switch serves the frame A/B. Compiled only under `test` /
//! `test-util`; a production build has no such state, and every write
//! there is exactly the build's dirty runs.

use ornis_core::ComponentChanges;

use super::super::super::{Renderer3D, write_lock};
use super::{InstanceFrame, PerObjectGpu, RecordCache, upload_ranges};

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

/// The test-util write state of one [`RecordCache`].
#[derive(Debug, Default)]
pub(crate) struct TestWrites {
    /// Every write covers the whole frame, as before the dirty runs (the
    /// `off_full` reference of the frame A/B).
    pub(crate) force_full: bool,
    /// The unwritten part of the cache.
    pub(crate) debt: WriteDebt,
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

impl RecordCache {
    /// Whether this upload must write the whole frame instead of its
    /// dirty runs: the test-util reference switch, or a staging hook's
    /// unwritten build (settled by this write).
    pub(super) fn take_full_write(&mut self) -> bool {
        self.test_writes.take_full()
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
    /// production upload writes the whole frame), see [`RecordCache`].
    pub(in super::super) fn stage_instance_records(
        &self,
        device: &wgpu::Device,
        frame: InstanceFrame<'_>,
    ) -> Vec<PerObjectGpu> {
        let mut cache = write_lock(&self.record_cache);
        let dirty = self.stage_records(&mut cache, device, frame, None);
        cache.test_writes.owe(&dirty);
        cache.records.clone()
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
            records: cache.records.clone(),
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
        self.write_record_ranges(queue, &cache.records, &ranges);
    }
}
