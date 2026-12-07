//! `test-util` profiling hooks of the instance upload: the record build,
//! the change-feed upload, and the record write reached on their own by
//! the culling bench and the frame-culling A/B (separate crate roots).

use super::super::{Renderer3D, write_lock};
use super::{Entity, InstanceData, InstanceFrame, MotionValidity, PerObjectGpu};

impl Renderer3D {
    /// Test-only profiling hook: the record-building half of the upload
    /// (`stage_instance_records`) without the queue write, so the
    /// culling bench times the conversion on its own (plus one copy of the
    /// records out of the cache). Production frames go through
    /// `upload_instances_with_motion_flags`. The build owes its write:
    /// [`profile_write_records`](Self::profile_write_records) settles it,
    /// otherwise the next production upload writes the whole frame.
    // qual:api — external consumer is the culling criterion bench (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn profile_stage_records(
        &self,
        device: &wgpu::Device,
        instances: &[InstanceData],
        motion_valid: &[MotionValidity],
        entities: &[Entity],
    ) -> Vec<PerObjectGpu> {
        self.stage_instance_records(
            device,
            InstanceFrame::new(instances, motion_valid, entities),
        )
    }

    /// Test-only profiling hook: the incremental record build of
    /// [`upload_instances_with_changes`](Self::upload_instances_with_changes)
    /// without the queue write, so the culling bench times the changed-only
    /// conversion against the full one. Returns the records and the dirty
    /// record indices; the write is owed as for
    /// [`profile_stage_records`](Self::profile_stage_records).
    // qual:allow(test_quality, untested) reason: "test-util profiling hook reached only by the criterion culling bench (a separate crate), never under libtest"
    #[doc(hidden)]
    pub fn profile_stage_records_changed(
        &self,
        device: &wgpu::Device,
        instances: &[InstanceData],
        motion_valid: &[MotionValidity],
        entities: &[Entity],
        changed: &ornis_core::ComponentChanges,
    ) -> (Vec<PerObjectGpu>, Vec<u32>) {
        let staged = self.stage_instance_records_changed(
            device,
            InstanceFrame::new(instances, motion_valid, entities),
            changed,
        );
        (staged.records, staged.dirty)
    }

    /// Test-only profiling hook: the production change-feed upload
    /// ([`upload_instances_with_changes`](Self::upload_instances_with_changes):
    /// the changed-only record build, the write of its dirty runs, and the
    /// frame-cull mirror sync), so the frame-culling A/B (#337) drives
    /// the upload the ECS hosts run.
    // qual:api — external consumer is the frame-culling A/B test (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn profile_upload_changed(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (instances, entities): (&[InstanceData], &[Entity]),
        changed: &ornis_core::ComponentChanges,
    ) {
        let frame = InstanceFrame::new(instances, &[], entities);
        let _ = self.upload_instances_with_changes(device, queue, frame, changed);
    }

    /// Test-only reference switch: `true` makes every instance upload
    /// write the whole frame again, as before the dirty runs (#337), so
    /// the frame A/B times both uploads in one run.
    // qual:api — external consumer is the frame-culling A/B test (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn profile_force_full_upload(&self, full: bool) {
        write_lock(&self.record_cache).test_writes.force_full = full;
    }

    /// Test-only profiling hook: the instance write
    /// (`write_instance_records`) timed on its own by the culling bench
    /// — this is the `upload_per_objects` stage of the profile report.
    /// Writes what the staging hooks left unwritten, from the cache: the
    /// dirty runs of a changed build, as production does, or the whole
    /// frame after a full one.
    // qual:api — external consumer is the culling criterion bench (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn profile_write_records(&self, queue: &wgpu::Queue) {
        self.write_instance_records(queue);
    }
}
