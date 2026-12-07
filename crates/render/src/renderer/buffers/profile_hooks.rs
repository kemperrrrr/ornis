//! `test-util` profiling hooks of the instance upload: the record build,
//! the change-feed upload, and the record write reached on their own by
//! the culling bench and the frame-culling A/B (separate crate roots).

use super::super::Renderer3D;
use super::{Entity, InstanceData, InstanceFrame, MotionValidity, PerObjectGpu};

impl Renderer3D {
    /// Test-only profiling hook: the record-building half of the upload
    /// (`stage_instance_records`) without the queue write, so the
    /// culling bench times the conversion on its own. Production frames
    /// go through `upload_instances_with_motion_flags`.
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
    /// record indices.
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
    /// the changed-only record build, the full write, and the frame-cull
    /// mirror sync), so the frame-culling A/B (#337 review F-02) drives the
    /// upload the ECS hosts run.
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

    /// Test-only profiling hook: the full-frame instance write
    /// (`write_instance_records`) timed on its own by the culling bench
    /// — this is the `upload_per_objects` stage of the profile report.
    // qual:api — external consumer is the culling criterion bench (separate crate root), invisible to the in-crate call graph.
    #[doc(hidden)]
    pub fn profile_write_records(&self, queue: &wgpu::Queue, records: &[PerObjectGpu]) {
        self.write_instance_records(queue, records);
    }
}
