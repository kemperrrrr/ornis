//! Fused multi-colour AVBD sweeps with one pose readback per iteration.
//!
//! Each colour owns a system/row slot in the shared buffers. Primal passes run
//! in colour order in one command encoder, followed by contact and joint duals
//! and a single final pose readback.

use super::{
    F32_BYTES, GpuAvbdColorInput, GpuAvbdPose, GpuAvbdSceneId, GpuDispatchError, GpuSweepProfile,
    MAX_COLOR_SLOTS, SceneMetadata, WgpuAvbdMultiSolver, multi_workgroups,
};
use crate::body::RigidBody;
use crate::gpu::GpuContactScene;

impl WgpuAvbdMultiSolver {
    // qual:allow(dry, boilerplate) reason: "typed capacity errors name resource/needed/capacity explicitly; struct-update syntax would obscure the failing slot contract"
    fn validate_color_inputs(
        &self,
        bodies: &[RigidBody],
        active: &[bool],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
    ) -> Result<usize, GpuDispatchError> {
        if colors.is_empty() {
            return Ok(0);
        }
        if colors.len() > MAX_COLOR_SLOTS {
            return Err(GpuDispatchError::CapacityExceeded {
                resource: "colour slots",
                needed: colors.len() as u64,
                capacity: MAX_COLOR_SLOTS as u64,
            });
        }
        let bodies_count = colors[0].systems.len();
        if poses.len() != bodies_count {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        for color in colors {
            if color.systems.len() != bodies_count {
                return Err(GpuDispatchError::SceneSnapshotMismatch);
            }
            if !self.can_stage(color.systems.len(), color.rows.len()) {
                return Err(GpuDispatchError::CapacityExceeded {
                    resource: "systems or rows",
                    needed: color.systems.len().max(color.rows.len()) as u64,
                    capacity: self.max_bodies.max(self.max_rows) as u64,
                });
            }
        }
        if bodies.len() != bodies_count || active.len() != bodies_count {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        // The slot `ok` reduction is a max: it only preserves a breakdown when
        // a body is solve-enabled in at most one colour. Staging the same body
        // in two slots could hide a real breakdown behind a neighbour's success.
        #[cfg(debug_assertions)]
        {
            let mut enabled = vec![false; bodies_count];
            for color in colors {
                for (body, system) in color.systems.iter().enumerate() {
                    if system.flags[0] <= super::GPU_BOOL_THRESHOLD {
                        continue;
                    }
                    debug_assert!(
                        !enabled[body],
                        "body {body} is solve-enabled in more than one colour slot"
                    );
                    enabled[body] = true;
                }
            }
        }
        Ok(bodies_count)
    }

    fn map_color_oks(&self, slots: usize, bodies: usize) -> Result<Vec<f32>, GpuDispatchError> {
        let color_slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let span = slots as u64 * self.max_bodies as u64 * F32_BYTES;
        let slice = color_slots.readback_ok.slice(0..span);
        super::super::await_map(&self.device, &slice)?;
        // `-1.0` is "skipped in this slot"; a real breakdown writes `0.0`, so a
        // body's own colour still clears the reduced flag.
        let mut oks = vec![-1.0f32; bodies];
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
                color_slots.readback_ok.unmap();
                return Err(error.into());
            }
        }
        color_slots.readback_ok.unmap();
        Ok(oks)
    }

    /// Stage every colour's systems metadata in one locked transition.
    // qual:allow(iosp) reason: "staging is one locked state transition over a short loop; splitting the loop from the lock would stage half a colour list"
    fn stage_colour_metadata(
        &self,
        colors: &[GpuAvbdColorInput<'_>],
    ) -> Result<(), GpuDispatchError> {
        let mut staged_systems = Vec::with_capacity(colors.len());
        let mut scene_pairs_staged = false;
        for color in colors {
            self.check_staging(color.systems, color.rows)?;
            scene_pairs_staged |= color.systems.iter().any(|system| system.pair_count != 0.0);
            staged_systems.push(Self::system_metadata(color.systems));
        }
        let mut staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        staged.systems = staged_systems;
        staged.scene_pairs_staged = scene_pairs_staged;
        Ok(())
    }

    /// Encode every colour's primal pass and `ok`-flag copy, then both duals.
    fn encode_colour_primals(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        colors: &[GpuAvbdColorInput<'_>],
        bodies_count: usize,
        groups: u32,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let mut slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        slots.ensure(&self.device, self.max_bodies, self.max_rows, colors.len())?;
        for (slot, color) in colors.iter().enumerate() {
            self.write_color_systems(&slots, slot, color.systems, color.rows);
            let bind_group = self.color_bind_group(&slots, slot);
            self.encode_primal_pass(encoder, bind_group, groups);
            encoder.copy_buffer_to_buffer(
                &self.ok_buf,
                0,
                &slots.readback_ok,
                slot as u64 * self.max_bodies as u64 * F32_BYTES,
                bodies_count as u64 * F32_BYTES,
            );
        }
        self.encode_contact_dual_readback(encoder, &slots, metadata)
    }

    /// Run every colour and both dual domains in one submission and one pose readback.
    ///
    /// All colours share one initial pose upload and one scene token. Systems and
    /// rows occupy per-colour slots, so no host pose download is needed between
    /// colours. Slots grow on demand with the colour count (up to 64) and are
    /// rejected with a typed capacity error when the device buffer limit cannot
    /// hold them. `ok` flags are reduced with max across slots before poses are
    /// adopted; a skipped slot stays neutral (`-1`) and a real breakdown (`0`)
    /// still keeps the body's original pose.
    ///
    /// # Errors
    /// Returns an error for mismatched rosters/poses, more than 64 colours,
    /// buffers beyond the device limits, stale scene tokens, invalid staged
    /// state, an exceeded workgroup limit, or device failures.
    // qual:allow(srp, max_parameters=6) reason: "the colour sweep is one public entry: bodies, poses, colours, scene token, activity mask and dt are all distinct caller inputs"
    pub fn sweep_body_deltas_dual_staged_colors(
        &self,
        bodies: &mut [RigidBody],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        self.sweep_colors_impl(bodies, poses, colors, scene_id, active, dt, None)
    }

    /// Profiling twin of [`Self::sweep_body_deltas_dual_staged_colors`]: the
    /// same work plus the [`GpuSweepProfile`] wall-clock split. Benchmarks only;
    /// errors are those of the ordinary sweep.
    #[doc(hidden)]
    // qual:allow(srp, max_parameters=6) reason: "profiling twin takes the same six caller inputs as the ordinary sweep"
    pub fn sweep_body_deltas_dual_staged_colors_profiled(
        &self,
        bodies: &mut [RigidBody],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
    ) -> Result<(GpuContactScene, GpuSweepProfile), GpuDispatchError> {
        let mut profile = GpuSweepProfile::default();
        let scene = self.sweep_colors_impl(
            bodies,
            poses,
            colors,
            scene_id,
            active,
            dt,
            Some(&mut profile),
        )?;
        Ok((scene, profile))
    }

    // qual:allow(srp, max_parameters=7) reason: "the implementation adds the optional profile sink to the six caller inputs"
    // qual:allow(iosp) reason: "the fused sweep is the integration boundary: it sequences upload, submit and readback of exactly one submission"
    #[allow(clippy::too_many_arguments)]
    fn sweep_colors_impl(
        &self,
        bodies: &mut [RigidBody],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
        mut profile: Option<&mut GpuSweepProfile>,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let started = std::time::Instant::now();
        let bodies_count = self.validate_color_inputs(bodies, active, poses, colors)?;
        if bodies_count == 0 {
            self.dual_update_scene(scene_id)?;
            return self.download_scene(scene_id);
        }
        self.upload_poses(poses);
        self.stage_colour_metadata(colors)?;
        let metadata = self.prepare_contact_dual(scene_id)?;
        self.write_packed_params(bodies_count as u32, metadata, dt)?;
        let groups = multi_workgroups(
            bodies_count as u32,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_fused_colour_loop"),
            });
        self.encode_colour_primals(&mut encoder, colors, bodies_count, groups, metadata)?;
        #[cfg(test)]
        self.pose_readback_copies
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        encoder.copy_buffer_to_buffer(
            &self.pose_buf,
            0,
            &self.readback_poses,
            0,
            bodies_count as u64 * GpuAvbdPose::STRIDE,
        );
        let staged = std::time::Instant::now();
        self.queue.submit([encoder.finish()]);
        super::super::wait_for_device(&self.device)?;
        let submitted = std::time::Instant::now();
        #[cfg(test)]
        if self
            .fail_after_submit
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            return Err(GpuDispatchError::CallbackLost);
        }
        let oks = self.map_color_oks(colors.len(), bodies_count)?;
        let scene = self.map_contact_dual_scene(metadata)?;
        self.apply_device_poses(bodies, bodies_count, &oks, active)?;
        if let Some(profile) = profile.as_mut() {
            profile.staging += staged.duration_since(started);
            profile.submit_wait += submitted.duration_since(staged);
            profile.readback_apply += std::time::Instant::now().duration_since(submitted);
        }
        Ok(scene)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_workgroups_cover_bodies_and_check_the_device_limit() {
        let size = ornis_gpu_avbd::MULTI_WORKGROUP;
        assert_eq!(multi_workgroups(0, u32::MAX).unwrap(), 0);
        assert_eq!(multi_workgroups(size, u32::MAX).unwrap(), 1);
        assert_eq!(multi_workgroups(size + 1, u32::MAX).unwrap(), 2);
        assert!(matches!(
            multi_workgroups(size + 1, 1),
            Err(GpuDispatchError::WorkgroupLimit {
                required: 2,
                actual: 1,
            })
        ));
    }

    #[test]
    fn generated_multi_workgroup_matches_the_host_dispatch_constant() {
        let declaration = format!("@workgroup_size({}, 1, 1)", ornis_gpu_avbd::MULTI_WORKGROUP);
        assert!(super::super::avbd_multi_wgsl().contains(&declaration));
    }
}
