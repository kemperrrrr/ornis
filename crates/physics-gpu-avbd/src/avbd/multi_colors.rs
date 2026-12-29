//! Fused multi-colour AVBD sweeps with one pose readback per sweep.
//!
//! Each colour owns a system/row slot in the shared buffers. One compute pass
//! per iteration records the primal dispatches in colour order, then the
//! scene dual (contact pairs and joint records in one dispatch); a sweep
//! repeats that pass for every solver
//! iteration inside **one** submission, followed by a single final pose
//! readback. Poses and dual state stay in their device buffers, so the host
//! pays no per-iteration round trip.

use super::{
    GpuAvbdColorInput, GpuAvbdPose, GpuAvbdSceneId, GpuDispatchError, GpuSweepProfile,
    MAX_COLOR_SLOTS, SceneMetadata, WgpuAvbdMultiSolver, multi_workgroups,
};
use crate::avbd_scene::GpuContactScene;
use crate::types::{AvbdBodyMut, AvbdBodyRef};

/// Host-side vertex data of one fused colour sweep.
struct SweepRoster<'a, 'b, B> {
    /// Rigid prefix of the vertex roster.
    bodies: &'a mut [B],
    /// Particle pose sink (`bodies.len()..count`), when the caller wants it.
    particles: Option<&'a mut [GpuAvbdPose]>,
    /// Live pose of every vertex.
    poses: &'a [GpuAvbdPose],
    /// One staged colour (systems plus compatibility rows).
    colors: &'a [GpuAvbdColorInput<'b>],
}

/// Scene and timestep of one fused colour sweep.
struct SweepScene<'a> {
    scene_id: GpuAvbdSceneId,
    active: &'a [bool],
    dt: f32,
}

impl WgpuAvbdMultiSolver {
    // qual:allow(dry, boilerplate) reason: "typed capacity errors name resource/needed/capacity explicitly; struct-update syntax would obscure the failing slot contract"
    fn validate_color_inputs<B: AvbdBodyRef>(
        &self,
        bodies: &[B],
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
            if color.indices.len() > bodies_count {
                return Err(GpuDispatchError::CapacityExceeded {
                    resource: "colour index list",
                    needed: color.indices.len() as u64,
                    capacity: bodies_count as u64,
                });
            }
            if color
                .indices
                .iter()
                .any(|&index| index as usize >= bodies_count)
            {
                return Err(GpuDispatchError::SceneSnapshotMismatch);
            }
        }
        if bodies.len() > bodies_count || active.len() != bodies_count {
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

    /// Encode `iters` rounds of every colour's primal pass plus both duals.
    ///
    /// Systems, rows and the packed scene are staged once: between iterations
    /// the kernel carries its whole mutable state in the pose buffer and the
    /// scene dual region, so re-staging the same words would only repeat
    /// uploads. Each iteration is one compute pass; wgpu-core drains the
    /// storage barriers between its dispatches (colour by colour, then contact
    /// and joint duals) exactly as it did between the former per-dispatch
    /// passes, so dispatch order and bind groups are unchanged and only the
    /// pass floor disappears.
    fn encode_color_iterations(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        colors: &[GpuAvbdColorInput<'_>],
        metadata: SceneMetadata,
        iters: u32,
    ) -> Result<(), GpuDispatchError> {
        let mut slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        slots.ensure(&self.device, self.max_bodies, self.max_rows, colors.len())?;
        let limit = self.device.limits().max_compute_workgroups_per_dimension;
        let mut groups = Vec::with_capacity(colors.len());
        for (slot, color) in colors.iter().enumerate() {
            self.write_color_systems(&slots, slot, color.systems, color.rows, color.indices);
            // A compacted colour dispatches exactly its vertex list; the
            // identity list keeps the whole-roster dispatch of M0-M3.
            let count = if color.indices.is_empty() {
                color.systems.len()
            } else {
                color.indices.len()
            };
            groups.push(multi_workgroups(count as u32, limit)?);
        }
        for _ in 0..iters {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_fused_colour_iteration"),
                timestamp_writes: None,
            });
            for (slot, &groups) in groups.iter().enumerate() {
                let bind_group = self.color_bind_group(&slots, slot);
                self.encode_primal_dispatch(&mut cpass, bind_group, groups);
            }
            self.encode_dual_dispatch(&mut cpass, &slots, metadata)?;
        }
        // End-of-step gear phase: the final poses are in the pose buffer after
        // the last primal dispatch, so the phase memory advances in the same
        // submission and comes back with the dual-scene readback.
        self.encode_gear_phase_pass(encoder, &slots, metadata)
    }

    /// Run `iters` fused colour iterations in **one** submission.
    ///
    /// Device-resident iteration loop: every iteration's colours, contact dual
    /// and joint dual are encoded back to back, poses stay in the pose buffer
    /// and dual state stays in the packed scene. The host pays one submission,
    /// one device wait, one pose readback and one dual-scene readback per call
    /// instead of one round trip per iteration. `iters = 1` is one fused
    /// colour sweep.
    ///
    /// # Errors
    /// Returns an error for mismatched rosters/poses, more than 64 colours,
    /// buffers beyond the device limits, stale scene tokens, invalid staged
    /// state, an exceeded workgroup limit, or device failures.
    // qual:allow(srp, max_parameters=7) reason: "the loop entry adds the iteration count to the six sweep inputs"
    #[allow(clippy::too_many_arguments)]
    // The rigid-only entry is kept as the low-level API of the same loop; the
    // engine drives the vertex entry, the integration tests pin this one.
    #[allow(dead_code)]
    pub fn sweep_color_iterations<B: AvbdBodyMut>(
        &self,
        bodies: &mut [B],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
        iters: u32,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        self.sweep_colors_impl(
            SweepRoster {
                bodies,
                particles: None,
                poses,
                colors,
            },
            SweepScene {
                scene_id,
                active,
                dt,
            },
            iters,
            None,
        )
    }

    /// Unified-roster twin of [`Self::sweep_color_iterations`] (#350).
    ///
    /// `bodies` is the rigid prefix of the vertex roster; `particles` receives
    /// the final pose of every particle vertex (`bodies.len()..count`), in
    /// roster order. Particle poses integrate position only, so their
    /// orientation lanes stay what the caller uploaded.
    ///
    /// # Errors
    /// Same contract as [`Self::sweep_color_iterations`]; additionally a
    /// particle slice shorter than the staged particle count is a
    /// [`GpuDispatchError::SceneSnapshotMismatch`].
    // qual:allow(srp, max_parameters=8) reason: "the vertex entry adds the particle pose sink to the loop inputs"
    #[allow(clippy::too_many_arguments)]
    pub fn sweep_color_iterations_vertices<B: AvbdBodyMut>(
        &self,
        bodies: &mut [B],
        particles: &mut [GpuAvbdPose],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
        iters: u32,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        self.sweep_colors_impl(
            SweepRoster {
                bodies,
                particles: Some(particles),
                poses,
                colors,
            },
            SweepScene {
                scene_id,
                active,
                dt,
            },
            iters,
            None,
        )
    }

    /// Profiling twin of [`Self::sweep_color_iterations_vertices`].
    #[doc(hidden)]
    // qual:allow(srp, max_parameters=8) reason: "profiling twin takes the same vertex inputs plus the profile sink"
    #[allow(clippy::too_many_arguments)]
    pub fn sweep_color_iterations_vertices_profiled<B: AvbdBodyMut>(
        &self,
        bodies: &mut [B],
        particles: &mut [GpuAvbdPose],
        poses: &[GpuAvbdPose],
        colors: &[GpuAvbdColorInput<'_>],
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
        iters: u32,
    ) -> Result<(GpuContactScene, GpuSweepProfile), GpuDispatchError> {
        let mut profile = GpuSweepProfile::default();
        let scene = self.sweep_colors_impl(
            SweepRoster {
                bodies,
                particles: Some(particles),
                poses,
                colors,
            },
            SweepScene {
                scene_id,
                active,
                dt,
            },
            iters,
            Some(&mut profile),
        )?;
        Ok((scene, profile))
    }

    // qual:allow(iosp) reason: "the fused sweep is the integration boundary: it sequences upload, submit and readback of exactly one submission"
    fn sweep_colors_impl<B: AvbdBodyMut>(
        &self,
        roster: SweepRoster<'_, '_, B>,
        scene: SweepScene<'_>,
        iters: u32,
        mut profile: Option<&mut GpuSweepProfile>,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let SweepRoster {
            bodies,
            particles,
            poses,
            colors,
        } = roster;
        let SweepScene {
            scene_id,
            active,
            dt,
        } = scene;
        let started = std::time::Instant::now();
        let bodies_count = self.validate_color_inputs(bodies, active, poses, colors)?;
        let particle_count = bodies_count.saturating_sub(bodies.len());
        if particles.as_ref().map_or(0, |slice| slice.len()) < particle_count {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        if bodies_count == 0 {
            // Degenerate roster: nothing to fuse, but every iteration still
            // advances the packed dual state, so run the dual loop iters times.
            for _ in 0..iters.max(1) {
                self.dual_update_scene(scene_id)?;
            }
            return self.download_scene(scene_id);
        }
        self.upload_poses(poses);
        self.stage_colour_metadata(colors)?;
        let metadata = self.prepare_contact_dual(scene_id)?;
        self.write_packed_params(bodies_count as u32, metadata, dt)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_fused_colour_loop"),
            });
        self.encode_color_iterations(&mut encoder, colors, metadata, iters)?;
        self.encode_dual_state_readback(&mut encoder, metadata)?;
        #[cfg(any(test, feature = "test-util"))]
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
        #[cfg(any(test, feature = "test-util"))]
        if self
            .fail_after_submit
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            return Err(GpuDispatchError::CallbackLost);
        }
        let scene = self.map_contact_dual_scene(metadata)?;
        // No `ok` gate: the pose buffer holds the pose accumulated over every
        // iteration, and the kernel never writes a body whose LDL broke.
        self.apply_device_poses(bodies, particles, bodies_count, &[], active)?;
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
