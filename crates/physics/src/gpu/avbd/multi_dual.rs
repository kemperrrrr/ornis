//! Device contact-dual dispatch and packed-scene readback for the multi solver.
//!
//! The primal and dual entries share systems, poses, scene and uniforms. A dual
//! dispatch changes only contact-point dual state; body poses and host-stamped
//! joint rows are untouched. Every operation validates the staged scene token so
//! a stale upload cannot be mutated or downloaded accidentally.

use super::{
    F32_BYTES, GpuAvbdSceneId, GpuAvbdStagedInput, GpuDispatchError, MIN_BUFFER_CAP,
    MultiSweepMode, SceneMetadata, WgpuAvbdMultiSolver,
};
use crate::body::RigidBody;
use crate::gpu::{GpuContactScene, GpuContactSceneError};

/// Entry point of the translated isotropic contact-dual kernel.
pub const AVBD_CONTACT_DUAL_ENTRY: &str = "cs_main_contact_dual";

/// Contact-dual WGSL translated from Rust through LLVM IR.
pub fn avbd_contact_dual_wgsl() -> String {
    include_str!("../avbd_contact_dual_generated.wgsl").to_owned()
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

    fn pairs_u32(self) -> Result<u32, GpuDispatchError> {
        u32::try_from(self.pairs).map_err(|_| {
            GpuContactSceneError::IndexOverflow {
                field: "pairs",
                value: self.pairs,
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
        self.queue.write_buffer(
            &self.count_buf,
            self.device.limits().min_uniform_buffer_offset_alignment as u64,
            bytemuck::cast_slice(&[pairs, 0, metadata.points_off, 0]),
        );
        Ok(metadata)
    }

    pub(super) fn encode_contact_dual(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        let pairs = metadata.pairs_u32()?;
        if pairs == 0 {
            return Ok(());
        }
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_avbd_contact_dual_pass"),
            timestamp_writes: None,
        });
        cpass.set_pipeline(&self.contact_dual_pipeline);
        cpass.set_bind_group(0, &self.contact_dual_bind_group, &[]);
        cpass.dispatch_workgroups(pairs.div_ceil(MIN_BUFFER_CAP as u32), 1, 1);
        Ok(())
    }

    pub(super) fn encode_contact_dual_readback(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        metadata: SceneMetadata,
    ) -> Result<(), GpuDispatchError> {
        self.encode_contact_dual(encoder, metadata)?;
        encoder.copy_buffer_to_buffer(
            &self.scene_buf,
            0,
            &self.readback_scene,
            0,
            metadata.byte_len()?,
        );
        Ok(())
    }

    pub(super) fn map_contact_dual_scene(
        &self,
        metadata: SceneMetadata,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let byte_len = metadata.byte_len()?;
        if byte_len == 0 {
            return Ok(GpuContactScene::default());
        }
        let slice = self.readback_scene.slice(0..byte_len);
        super::super::await_map(&self.device, &slice)?;
        let words = match slice.get_mapped_range() {
            Ok(view) => {
                let words = bytemuck::cast_slice(&view).to_vec();
                drop(view);
                words
            }
            Err(_) => {
                self.readback_scene.unmap();
                return Err(GpuDispatchError::CallbackLost);
            }
        };
        self.readback_scene.unmap();
        Ok(GpuContactScene {
            words,
            points_off: metadata.points_off as usize,
            pairs: metadata.pairs,
            points: metadata.points,
        })
    }

    fn wait_for_device(&self) {
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
    }

    /// Update every owned contact point in an uploaded scene on the device.
    ///
    /// Directed pair records share point ranges. The packed ownership flag makes
    /// exactly one record write each range, preserving the CPU dual semantics.
    /// Joint dual state is not part of this entry.
    ///
    /// # Errors
    /// Returns an error for a stale token, invalid staged CSR state, or a pair
    /// count that cannot cross the shader `u32` ABI.
    pub fn dual_update_scene(&self, scene_id: GpuAvbdSceneId) -> Result<(), GpuDispatchError> {
        let metadata = self.prepare_contact_dual(scene_id)?;
        if metadata.pairs == 0 {
            return Ok(());
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_contact_dual"),
            });
        self.encode_contact_dual(&mut encoder, metadata)?;
        self.queue.submit([encoder.finish()]);
        self.wait_for_device();
        Ok(())
    }

    /// Download the current packed scene, including device-updated dual state.
    ///
    /// # Errors
    /// Returns an error for a stale token, invalid staged CSR state, or a failed
    /// readback mapping.
    pub fn download_scene(
        &self,
        scene_id: GpuAvbdSceneId,
    ) -> Result<GpuContactScene, GpuDispatchError> {
        let metadata = self.staged_scene_metadata(scene_id)?;
        let byte_len = metadata.byte_len()?;
        if byte_len == 0 {
            return Ok(GpuContactScene::default());
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_contact_dual_scene_download"),
            });
        encoder.copy_buffer_to_buffer(&self.scene_buf, 0, &self.readback_scene, 0, byte_len);
        self.queue.submit([encoder.finish()]);
        self.wait_for_device();
        self.map_contact_dual_scene(metadata)
    }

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
