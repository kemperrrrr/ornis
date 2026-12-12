//! Asynchronous readback of the meshlet culling's draw records: the pairs
//! a frame kept, summed over the meshlets' instance counts
//! ([`MeshletStats`], #235 stage 2b).
//!
//! One frame copies the drawn meshlets' records into a mappable buffer, the
//! next frame (after that copy was submitted) starts the map, and a later
//! frame reads the sum once the map completed — never blocking on the GPU.
//! While one readback is in flight no other copy is recorded.

use std::sync::{Arc, Mutex, PoisonError};

use super::INSTANCE_COUNT_WORD;
use crate::meshlet_cull::MESHLET_DRAW_WORDS;

/// What the last completed readback found: the pairs one frame kept and
/// the meshlet draws it issued.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MeshletStats {
    /// Pairs of a listed instance and a meshlet the frame kept.
    pub kept: u32,
    /// Meshlets of the drawn levels: one indirect draw each.
    pub meshlets: u32,
}

/// Bytes of one draw record.
const RECORD_BYTES: u64 = (MESHLET_DRAW_WORDS * std::mem::size_of::<u32>()) as u64;

/// Where the readback stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Nothing in flight: the next record copies the draw records.
    Idle,
    /// The records were copied in a recorded encoder.
    Copied,
    /// The map was requested.
    Mapping,
    /// The map completed: the value can be read.
    Mapped,
    /// The map failed: the readback starts over.
    Failed,
}

/// The mappable copy of the draw records and its phase.
pub(super) struct KeptReadback {
    /// `MAP_READ | COPY_DST`, grown to the records copied.
    buffer: wgpu::Buffer,
    /// Bytes the last copy wrote.
    copied: u64,
    /// Shared with the map callback.
    phase: Arc<Mutex<Phase>>,
}

/// Locks `phase`, recovering from a poisoned lock (a phase is always
/// valid).
fn lock(phase: &Mutex<Phase>) -> std::sync::MutexGuard<'_, Phase> {
    phase.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A mappable buffer of `bytes`.
fn mappable(device: &wgpu::Device, bytes: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("meshlet draws readback"),
        size: bytes.max(wgpu::MAP_ALIGNMENT),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The pairs `records` (draw records' words) count.
fn kept_pairs(records: &[u32]) -> u32 {
    records
        .chunks_exact(MESHLET_DRAW_WORDS)
        .map(|record| record[INSTANCE_COUNT_WORD])
        .fold(0, u32::saturating_add)
}

impl KeptReadback {
    /// An idle readback.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            buffer: mappable(device, wgpu::MAP_ALIGNMENT),
            copied: 0,
            phase: Arc::new(Mutex::new(Phase::Idle)),
        }
    }

    /// Records the copy of the first `records` draw records of `draw` into
    /// `encoder` (growing the mappable buffer to them), unless a readback
    /// is in flight or there is no record.
    pub(super) fn copy(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (draw, records): (&wgpu::Buffer, u32),
    ) {
        let bytes = RECORD_BYTES * u64::from(records);
        if *lock(&self.phase) != Phase::Idle || bytes == 0 {
            return;
        }
        self.fit(device, bytes);
        encoder.copy_buffer_to_buffer(draw, 0, &self.buffer, 0, bytes);
        self.copied = bytes;
        *lock(&self.phase) = Phase::Copied;
    }

    /// Grows the mappable buffer to `bytes`.
    fn fit(&mut self, device: &wgpu::Device, bytes: u64) {
        let grown = Some(bytes)
            .filter(|&bytes| self.buffer.size() < bytes)
            .map(|bytes| mappable(device, bytes));
        grown.into_iter().for_each(|buffer| self.buffer = buffer);
    }

    /// Advances the readback; the kept pairs once a map completed. Call it
    /// after the encoder of the last [`copy`](Self::copy) was submitted
    /// (the next frame): a map requested before that submit would fail it.
    pub(super) fn poll(&self) -> Option<u32> {
        let phase = *lock(&self.phase);
        match phase {
            Phase::Copied => {
                self.request_map();
                None
            }
            Phase::Mapped => self.take(),
            Phase::Failed => {
                *lock(&self.phase) = Phase::Idle;
                None
            }
            Phase::Idle | Phase::Mapping => None,
        }
    }

    /// Requests the map of the copied bytes; its callback moves the phase
    /// on.
    fn request_map(&self) {
        *lock(&self.phase) = Phase::Mapping;
        let phase = Arc::clone(&self.phase);
        self.buffer
            .slice(..self.copied)
            .map_async(wgpu::MapMode::Read, move |result| {
                *lock(&phase) = match result {
                    Ok(()) => Phase::Mapped,
                    Err(_) => Phase::Failed,
                };
            });
    }

    /// Sums the mapped records ([`None`] when the range cannot be read) and
    /// unmaps the buffer.
    fn take(&self) -> Option<u32> {
        let kept = self
            .buffer
            .slice(..self.copied)
            .get_mapped_range()
            .ok()
            .map(|bytes| kept_pairs(&bytemuck::pod_collect_to_vec(&bytes)));
        self.buffer.unmap();
        *lock(&self.phase) = Phase::Idle;
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::kept_pairs;

    #[test]
    fn the_kept_pairs_sum_the_instance_counts() {
        assert_eq!(kept_pairs(&[]), 0);
        assert_eq!(kept_pairs(&[6, 3, 0, 0, 0, 9, 4, 6, 0, 0]), 7);
        assert_eq!(kept_pairs(&[0, u32::MAX, 0, 0, 0, 0, 1, 0, 0, 0]), u32::MAX);
    }
}
