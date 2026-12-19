//! Device contact-dual dispatch and packed-scene readback for the multi solver.
//!
//! The primal and dual entries share systems, poses, scene and uniforms. Dual
//! dispatches change only packed contact-point and Ball/Fixed joint dual state;
//! body poses and compatibility rows are untouched. Every operation validates
//! the staged scene token so a stale upload cannot be mutated or downloaded.

use super::{
    ColorSlots, F32_BYTES, GpuAvbdSceneId, GpuAvbdStagedInput, GpuDispatchError, MultiSweepMode,
    SceneMetadata, WgpuAvbdMultiSolver,
};
use crate::body::RigidBody;
use crate::gpu::{GpuContactScene, GpuContactSceneError, JOINT_WORDS};

/// Entry point of the translated contact-dual kernel.
pub const AVBD_CONTACT_DUAL_ENTRY: &str = "cs_main_contact_dual";

/// Contact-dual WGSL translated from Rust through LLVM IR.
pub fn avbd_contact_dual_wgsl() -> &'static str {
    include_str!("../avbd_contact_dual_generated.wgsl")
}

/// Entry point of the translated Ball/Fixed joint-dual kernel.
pub const AVBD_JOINT_DUAL_ENTRY: &str = "cs_main_joint_dual";

/// Joint-dual WGSL translated from Rust through LLVM IR.
pub fn avbd_joint_dual_wgsl() -> &'static str {
    include_str!("../avbd_joint_dual_generated.wgsl")
}

fn dual_workgroups(items: u32, size: u32, limit: u32) -> Result<u32, GpuDispatchError> {
    let required = items.div_ceil(size);
    if required > limit {
        return Err(GpuDispatchError::WorkgroupLimit {
            required,
            actual: limit,
        });
    }
    Ok(required)
}

fn contact_dual_workgroups(pairs: u32, limit: u32) -> Result<u32, GpuDispatchError> {
    dual_workgroups(pairs, ornis_gpu_avbd::CONTACT_DUAL_WORKGROUP, limit)
}

fn joint_dual_workgroups(joints: u32, limit: u32) -> Result<u32, GpuDispatchError> {
    dual_workgroups(joints, ornis_gpu_avbd::JOINT_DUAL_WORKGROUP, limit)
}

impl SceneMetadata {
    pub(super) fn byte_len(self) -> Result<u64, GpuDispatchError> {
        (self.words as u64)
            .checked_mul(F32_BYTES)
            .ok_or(GpuDispatchError::SceneTooLarge {
                words: self.words,
                capacity_words: usize::MAX,
            })
    }

    fn dual_byte_range(self) -> Result<std::ops::Range<u64>, GpuDispatchError> {
        let start = self.points_off as u64 * F32_BYTES;
        let end = self.byte_len()?;
        if start > end {
            return Err(crate::gpu::GpuContactSceneError::MalformedPointRegion {
                points_off: self.points_off as usize,
                words: self.words,
            }
            .into());
        }
        Ok(start..end)
    }

    fn pairs_u32(self) -> Result<u32, GpuDispatchError> {
        u32::try_from(self.pairs).map_err(|_| {
            GpuContactSceneError::IndexOverflow {
                field: "pairs",
                value: self.pairs,
            }
            .into()
        })
    }

    pub(super) fn joints_u32(self) -> Result<u32, GpuDispatchError> {
        u32::try_from(self.joints).map_err(|_| {
            GpuContactSceneError::IndexOverflow {
                field: "joints",
                value: self.joints,
            }
            .into()
        })
    }
}

impl WgpuAvbdMultiSolver {
    pub(super) fn prepare_contact_dual(
        &self,
        scene_id: GpuAvbdSceneId,
    ) -> Result<SceneMetadata, GpuDispatchError> {
        let metadata = self.staged_scene_metadata(scene_id)?;
        let pairs = metadata.pairs_u32()?;
        let joints = metadata.joints_u32()?;
        self.queue.write_buffer(
            &self.count_buf,
            self.device.limits().min_uniform_buffer_offset_alignment as u64,
            bytemuck::cast_slice(&[pairs, joints, metadata.points_off, metadata.joints_off]),
        );
        Ok(metadata)
    }

    /// Record the contact-dual dispatch into an already open compute pass.
    pub(super) fn encode_contact_dual_dispatch(
        &self,
        cpass: &mut wgpu::ComputePass<'_>,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let pairs = metadata.pairs_u32()?;
        if pairs == 0 {
            return Ok(());
        }
        let groups = contact_dual_workgroups(
            pairs,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        cpass.set_pipeline(&self.contact_dual_pipeline);
        cpass.set_bind_group(0, self.contact_dual_bind_group(slots), &[]);
        cpass.dispatch_workgroups(groups, 1, 1);
        Ok(())
    }

    /// Record the joint-dual dispatch into an already open compute pass.
    fn encode_joint_dual_dispatch(
        &self,
        cpass: &mut wgpu::ComputePass<'_>,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let joints = metadata.joints_u32()?;
        if joints == 0 {
            return Ok(());
        }
        let groups = joint_dual_workgroups(
            joints,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        cpass.set_pipeline(&self.joint_dual_pipeline);
        cpass.set_bind_group(0, self.contact_dual_bind_group(slots), &[]);
        cpass.dispatch_workgroups(groups, 1, 1);
        Ok(())
    }

    /// Record contact and joint duals into one already open compute pass.
    pub(super) fn encode_dual_dispatch(
        &self,
        cpass: &mut wgpu::ComputePass<'_>,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        self.encode_contact_dual_dispatch(cpass, slots, metadata)?;
        self.encode_joint_dual_dispatch(cpass, slots, metadata)
    }

    /// Encode contact and joint duals in one compute pass of their own.
    pub(super) fn encode_dual(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_avbd_dual_pass"),
            timestamp_writes: None,
        });
        self.encode_dual_dispatch(&mut cpass, slots, metadata)
    }

    pub(super) fn encode_dual_state_readback(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let range = metadata.dual_byte_range()?;
        if range.is_empty() {
            return Ok(());
        }
        encoder.copy_buffer_to_buffer(
            &self.scene_buf,
            range.start,
            &self.readback_scene,
            range.start,
            range.end - range.start,
        );
        Ok(())
    }

    pub(super) fn encode_contact_dual_readback(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        slots: &ColorSlots,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        self.encode_dual(encoder, slots, metadata)?;
        self.encode_dual_state_readback(encoder, metadata)
    }

    pub(super) fn map_contact_dual_scene(
        &self,
        metadata: SceneMetadata,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let mut words = self.staged_pair_words(metadata.id)?;
        let range = metadata.dual_byte_range()?;
        if !range.is_empty() {
            let slice = self.readback_scene.slice(range);
            if let Err(error) = super::super::await_map(&self.device, &slice) {
                self.readback_scene.unmap();
                return Err(error);
            }
            match slice.get_mapped_range() {
                Ok(view) => {
                    words.extend_from_slice(bytemuck::cast_slice(&view));
                    drop(view);
                }
                Err(error) => {
                    self.readback_scene.unmap();
                    return Err(error.into());
                }
            }
            self.readback_scene.unmap();
        }
        // The mutable region runs to the end of the packed scene, so it also
        // carries the CSR incidence list when the upload attached one
        // (`attach_joint_incidence`); without it the list is empty and the
        // offset is the end of the joint records.
        let joint_incidence_off = metadata
            .joints
            .checked_mul(JOINT_WORDS)
            .and_then(|words| (metadata.joints_off as usize).checked_add(words))
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        let joint_incidence = metadata.words.checked_sub(joint_incidence_off).ok_or(
            GpuContactSceneError::MalformedPointRegion {
                points_off: joint_incidence_off,
                words: metadata.words,
            },
        )?;
        Ok(GpuContactScene {
            words,
            points_off: metadata.points_off as usize,
            pairs: metadata.pairs,
            points: metadata.points,
            joints_off: metadata.joints_off as usize,
            joints: metadata.joints,
            joint_incidence_off,
            joint_incidence,
        })
    }

    /// Update every owned contact point in an uploaded scene on the device.
    ///
    /// Directed pair records share point ranges. The packed ownership flag makes
    /// exactly one record write each range, preserving the CPU dual semantics.
    /// Contact and supported Ball/Fixed joint records update in one compute
    /// pass with two dispatches over the same staged scene and uniform
    /// snapshot.
    ///
    /// # Errors
    /// Returns an error for a stale token, invalid staged CSR state, a pair
    /// count that cannot cross the shader `u32` ABI, an exceeded workgroup
    /// limit, or a failed device poll.
    pub fn dual_update_scene(&self, scene_id: GpuAvbdSceneId) -> Result<(), GpuDispatchError> {
        let metadata = self.prepare_contact_dual(scene_id)?;
        if metadata.pairs == 0 && metadata.joints == 0 {
            return Ok(());
        }
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_contact_dual"),
            });
        self.encode_dual(&mut encoder, &slots, metadata)?;
        drop(slots);
        self.queue.submit([encoder.finish()]);
        super::super::wait_for_device(&self.device)?;
        Ok(())
    }

    /// Download the current packed scene, including device-updated dual state.
    ///
    /// Only the mutable point/joint region is copied from the device. The
    /// returned pair prefix comes from the immutable staged upload, preserving
    /// the full packed-scene result without a second pair-prefix round trip.
    ///
    /// # Errors
    /// Returns an error for a stale token, invalid staged CSR state, or a failed
    /// mutable-region readback or device poll.
    pub fn download_scene(
        &self,
        scene_id: GpuAvbdSceneId,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let metadata = self.staged_scene_metadata(scene_id)?;
        if metadata.words == 0 {
            return Ok(GpuContactScene::default());
        }
        if metadata.points == 0 && metadata.joints == 0 {
            return self.map_contact_dual_scene(metadata);
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_contact_dual_scene_download"),
            });
        self.encode_dual_state_readback(&mut encoder, metadata)?;
        self.queue.submit([encoder.finish()]);
        super::super::wait_for_device(&self.device)?;
        self.map_contact_dual_scene(metadata)
    }

    // qual:api — public single-colour staged device entry used by low-level callers and parity tests.
    /// Run the last colour's primal and the contact-dual update in one submission.
    ///
    /// The compute-pass boundary makes the integrated poses visible to the dual
    /// entry. Deltas, poses and the updated scene are copied back by that same
    /// submission, avoiding a separate dual submit/poll round trip.
    ///
    /// # Errors
    /// Returns an error for invalid staged state, a stale scene token, or any
    /// dispatch/readback failure. Poses are adopted only after readback succeeds.
    pub fn sweep_body_deltas_dual_staged_scene(
        &self,
        bodies: &mut [RigidBody],
        input: GpuAvbdStagedInput<'_>,
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        if input.systems.is_empty() {
            self.dual_update_scene(scene_id)?;
            return self.download_scene(scene_id);
        }
        let output = self.sweep_round_trip_impl(
            input.systems,
            input.rows,
            input.poses,
            MultiSweepMode::StagedWithDual(scene_id),
            dt,
        )?;
        self.apply_device_poses(bodies, input.systems.len(), &output.oks, active)?;
        output.dual_scene.ok_or(GpuDispatchError::SceneRequired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_dual_dispatch_covers_pairs_and_checks_the_device_limit() {
        let size = ornis_gpu_avbd::CONTACT_DUAL_WORKGROUP;
        assert_eq!(contact_dual_workgroups(0, u32::MAX).unwrap(), 0);
        assert_eq!(contact_dual_workgroups(size, u32::MAX).unwrap(), 1);
        assert_eq!(contact_dual_workgroups(size + 1, u32::MAX).unwrap(), 2);
        assert!(matches!(
            contact_dual_workgroups(size + 1, 1),
            Err(GpuDispatchError::WorkgroupLimit {
                required: 2,
                actual: 1,
            })
        ));
        let joint_size = ornis_gpu_avbd::JOINT_DUAL_WORKGROUP;
        assert_eq!(joint_dual_workgroups(joint_size, u32::MAX).unwrap(), 1);
        assert_eq!(joint_dual_workgroups(joint_size + 1, u32::MAX).unwrap(), 2);
        assert!(matches!(
            joint_dual_workgroups(joint_size + 1, 1),
            Err(GpuDispatchError::WorkgroupLimit {
                required: 2,
                actual: 1,
            })
        ));
    }

    #[test]
    fn generated_dual_workgroup_matches_the_host_dispatch_constant() {
        let declaration = format!(
            "@workgroup_size({}, 1, 1)",
            ornis_gpu_avbd::CONTACT_DUAL_WORKGROUP
        );
        assert!(avbd_contact_dual_wgsl().contains(&declaration));
        let joint_declaration = format!(
            "@workgroup_size({}, 1, 1)",
            ornis_gpu_avbd::JOINT_DUAL_WORKGROUP
        );
        assert!(avbd_joint_dual_wgsl().contains(&joint_declaration));
    }
}
