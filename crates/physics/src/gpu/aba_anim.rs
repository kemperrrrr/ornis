//! Batched GPU→GPU copies of sample `anim_rotations` into ABA drive lanes.
//!
//! One [`AnimCopyBatch`] records every chain's copies and submits them
//! together. The host does not upload those quaternions.

use glam::Quat;

use super::{ANIM_QUAT_WORDS, S_ANIM, S_WORDS, WORD_BYTES, WgpuAbaSolver};
use crate::gpu::GpuDispatchError;

/// Anim copies of several ABA chains, submitted once.
pub struct AnimCopyBatch {
    encoder: wgpu::CommandEncoder,
    queue: std::sync::Arc<wgpu::Queue>,
    recorded: bool,
}

impl AnimCopyBatch {
    /// Records one chain's copies into this batch.
    pub fn record(
        &mut self,
        solver: &WgpuAbaSolver,
        source: &wgpu::Buffer,
        joint_offset: u32,
        joint_of: &[usize],
    ) {
        solver.record_anim_copy(&mut self.encoder, source, joint_offset, joint_of);
        self.recorded = true;
    }

    /// Submits the recorded copies. A batch with no copies submits nothing.
    pub fn submit(self) {
        if self.recorded {
            self.queue.submit([self.encoder.finish()]);
        }
    }
}

impl WgpuAbaSolver {
    /// Records the sample `anim_rotations` copies into `encoder` without
    /// submitting. The caller batches every chain into one submit.
    ///
    /// # Panics
    /// When `joint_of` is longer than [`Self::max_links`].
    pub fn record_anim_copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Buffer,
        joint_offset: u32,
        joint_of: &[usize],
    ) {
        assert!(
            joint_of.len() <= self.max_links,
            "anim copy exceeds max_links"
        );
        for (link, joint) in joint_of.iter().enumerate() {
            let src = (u64::from(joint_offset) + *joint as u64) * ANIM_QUAT_WORDS * WORD_BYTES;
            let dst = (link as u64 * u64::from(S_WORDS) + u64::from(S_ANIM)) * WORD_BYTES;
            encoder.copy_buffer_to_buffer(
                source,
                src,
                &self.state_buf,
                dst,
                ANIM_QUAT_WORDS * WORD_BYTES,
            );
        }
    }

    /// Reads each link's `S_ANIM` quaternion from the device state.
    // qual:test_helper
    pub fn download_anim_rotations(&self, links: usize) -> Result<Vec<Quat>, GpuDispatchError> {
        let state = self.try_download(links)?;
        let stride = S_WORDS as usize;
        let anim = S_ANIM as usize;
        Ok((0..links)
            .map(|link| {
                let at = link * stride + anim;
                Quat::from_xyzw(
                    f32::from_bits(state[at]),
                    f32::from_bits(state[at + 1]),
                    f32::from_bits(state[at + 2]),
                    f32::from_bits(state[at + 3]),
                )
            })
            .collect())
    }

    /// Uploads `words` (four quaternion lanes per joint) and copies them
    /// into this chain's `S_ANIM` lanes. Used by the sample-copy gate.
    // qual:test_helper
    pub fn copy_anim_words(&self, words: &[u32], joint_of: &[usize]) {
        let source = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sample anim words"),
            size: (words.len().max(1) as u64) * WORD_BYTES,
            usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !words.is_empty() {
            self.queue
                .write_buffer(&source, 0, bytemuck::cast_slice(words));
        }
        let mut batch = self.begin_anim_copies();
        batch.record(self, &source, 0, joint_of);
        batch.submit();
    }

    /// Opens a batch that records anim copies for several chains.
    pub fn begin_anim_copies(&self) -> AnimCopyBatch {
        AnimCopyBatch {
            encoder: self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("physics_aba_anim_copy"),
                }),
            queue: std::sync::Arc::clone(&self.queue),
            recorded: false,
        }
    }
}
