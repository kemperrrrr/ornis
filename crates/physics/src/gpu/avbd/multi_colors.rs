//! Fused multi-colour AVBD sweeps with one pose readback per iteration.
//!
//! Each colour owns a system/row slot in the shared buffers. Primal passes run
//! in colour order in one command encoder, followed by contact and joint duals
//! and a single final pose readback.

use super::{
    F32_BYTES, GpuAvbdPose, GpuAvbdSceneId, GpuAvbdStagedInput, GpuDispatchError, MAX_COLOR_SLOTS,
    MIN_BUFFER_CAP, WgpuAvbdMultiSolver,
};
use crate::body::RigidBody;
use crate::gpu::GpuContactScene;

impl WgpuAvbdMultiSolver {
    // qual:allow(dry, boilerplate) reason: "typed capacity errors name resource/needed/capacity explicitly; struct-update syntax would obscure the failing slot contract"
    fn validate_color_inputs(
        &self,
        bodies: &[RigidBody],
        active: &[bool],
        inputs: &[GpuAvbdStagedInput<'_>],
    ) -> Result<usize, GpuDispatchError> {
        if inputs.is_empty() {
            return Ok(0);
        }
        if inputs.len() > MAX_COLOR_SLOTS {
            return Err(GpuDispatchError::CapacityExceeded {
                resource: "colour slots",
                needed: inputs.len() as u64,
                capacity: MAX_COLOR_SLOTS as u64,
            });
        }
        let bodies_count = inputs[0].systems.len();
        for input in inputs {
            if input.systems.len() != bodies_count
                || input.poses.len() != bodies_count
                || input.poses != inputs[0].poses
            {
                return Err(GpuDispatchError::SceneSnapshotMismatch);
            }
            if !self.can_stage(input.systems.len(), input.rows.len()) {
                return Err(GpuDispatchError::CapacityExceeded {
                    resource: "systems or rows",
                    needed: input.systems.len().max(input.rows.len()) as u64,
                    capacity: self.max_bodies.max(self.max_rows) as u64,
                });
            }
        }
        if bodies.len() != bodies_count || active.len() != bodies_count {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        Ok(bodies_count)
    }

    fn map_color_oks(&self, slots: usize, bodies: usize) -> Result<Vec<f32>, GpuDispatchError> {
        let span = slots as u64 * self.max_bodies as u64 * F32_BYTES;
        let slice = self.readback_ok.slice(0..span);
        super::super::await_map(&self.device, &slice)?;
        let mut oks = vec![0.0f32; bodies];
        match slice.get_mapped_range() {
            Ok(view) => {
                let staged: &[f32] = bytemuck::cast_slice(&view);
                for slot in 0..slots {
                    for (body, ok) in oks.iter_mut().enumerate() {
                        *ok = ok.max(staged[slot * self.max_bodies + body]);
                    }
                }
                drop(view);
            }
            Err(error) => {
                self.readback_ok.unmap();
                return Err(error.into());
            }
        }
        self.readback_ok.unmap();
        Ok(oks)
    }

    /// Run every colour and both dual domains in one submission and one pose readback.
    ///
    /// All inputs share one initial pose upload and one scene token. Systems and
    /// rows occupy per-colour slots, so no host pose download is needed between
    /// colours. `ok` flags are reduced with max across slots before poses are
    /// adopted, preserving breakdown handling for every colour.
    ///
    /// # Errors
    /// Returns an error for mismatched rosters/initial poses, more than 64
    /// colours, stale scene tokens, invalid staged state, or device failures.
    pub fn sweep_body_deltas_dual_staged_colors(
        &self,
        bodies: &mut [RigidBody],
        inputs: &[GpuAvbdStagedInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let bodies_count = self.validate_color_inputs(bodies, active, inputs)?;
        if bodies_count == 0 {
            self.dual_update_scene(scene_id)?;
            return self.download_scene(scene_id);
        }
        self.upload_poses(inputs[0].poses);
        for (slot, input) in inputs.iter().enumerate() {
            self.upload_color_systems(slot, input.systems, input.rows)?;
            self.validate_staged_scene(scene_id)?;
        }
        let metadata = self.prepare_contact_dual(scene_id)?;
        self.write_packed_params(bodies_count as u32, metadata, dt)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_fused_colour_loop"),
            });
        for (slot, _) in inputs.iter().enumerate() {
            let bind_group = self.multi_bind_group_for_slot(slot)?;
            {
                let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("physics_avbd_colour_primal_pass"),
                    timestamp_writes: None,
                });
                cpass.set_pipeline(&self.pipeline);
                cpass.set_bind_group(0, &bind_group, &[]);
                cpass.dispatch_workgroups(
                    (bodies_count as u32).div_ceil(MIN_BUFFER_CAP as u32),
                    1,
                    1,
                );
            }
            encoder.copy_buffer_to_buffer(
                &self.ok_buf,
                0,
                &self.readback_ok,
                slot as u64 * self.max_bodies as u64 * F32_BYTES,
                bodies_count as u64 * F32_BYTES,
            );
        }
        self.encode_contact_dual_readback(&mut encoder, metadata)?;
        self.pose_readback_copies
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        encoder.copy_buffer_to_buffer(
            &self.pose_buf,
            0,
            &self.readback_poses,
            0,
            bodies_count as u64 * GpuAvbdPose::STRIDE,
        );
        self.queue.submit([encoder.finish()]);
        super::super::wait_for_device(&self.device)?;
        #[cfg(test)]
        if self
            .fail_after_primal
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            return Err(GpuDispatchError::CallbackLost);
        }
        let oks = self.map_color_oks(inputs.len(), bodies_count)?;
        let scene = self.map_contact_dual_scene(metadata)?;
        self.apply_device_poses(bodies, bodies_count, &oks, active)?;
        Ok(scene)
    }
}
