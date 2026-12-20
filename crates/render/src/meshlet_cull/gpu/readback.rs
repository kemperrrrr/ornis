//! Asynchronous readback of the meshlet culling's draw records: the pairs
//! a frame kept, summed over the meshlets' instance counts
//! ([`MeshletStats`], #235 stage 2b).
//!
//! One frame copies the drawn meshlets' records into a mappable buffer, the
//! next frame (after that copy was submitted) starts the map, and a later
//! frame reads the sum once the map completed — never blocking on the GPU.
//! While one readback is in flight no other copy is recorded.
//!
//! The same machinery ([`MappedCopy`]) reads back the listed instance
//! count the hierarchy walk's switch decides by (`walk::switch`, #385).

use std::sync::{Arc, Mutex, PoisonError};

use super::wiring::buffer;
use super::{INSTANCE_COUNT_WORD, grown};
use crate::meshlet_cull::MESHLET_DRAW_WORDS;

/// What the last completed readback found: the pairs one frame kept and
/// the meshlet draws that frame issued (both from the copied frame).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MeshletStats {
    /// Pairs of a listed instance and a meshlet the frame kept.
    pub kept: u32,
    /// Meshlets of the culled levels: one indirect draw each.
    pub meshlets: u32,
}

/// Bytes of one draw record.
const RECORD_BYTES: u64 = (MESHLET_DRAW_WORDS * std::mem::size_of::<u32>()) as u64;

/// Where the readback stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Nothing in flight: the next record copies.
    Idle,
    /// The range was copied in a recorded encoder.
    Copied,
    /// The map was requested.
    Mapping,
    /// The map completed: the value can be read.
    Mapped,
    /// The map failed: the readback starts over.
    Failed,
}

/// One asynchronous readback: a mappable copy of a buffer range and its
/// phase. The draw records' ([`KeptReadback`]) and the walk switch's
/// listed count (`walk::switch`) both go through it.
pub(super) struct MappedCopy {
    /// `MAP_READ | COPY_DST`, grown to the bytes copied.
    buffer: wgpu::Buffer,
    /// Its label.
    label: &'static str,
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

/// Usage of a mappable buffer.
const USAGE: wgpu::BufferUsages = wgpu::BufferUsages::MAP_READ.union(wgpu::BufferUsages::COPY_DST);

impl MappedCopy {
    /// An idle readback into a buffer labelled `label`.
    pub(super) fn new(device: &wgpu::Device, label: &'static str) -> Self {
        Self {
            buffer: buffer(device, label, wgpu::MAP_ALIGNMENT, USAGE),
            label,
            copied: 0,
            phase: Arc::new(Mutex::new(Phase::Idle)),
        }
    }

    /// Records the copy of `bytes` (a multiple of four) of `source` from
    /// byte `offset` into `encoder`, growing the mappable buffer to them,
    /// unless a readback is in flight or `bytes` is zero. Whether it
    /// recorded.
    pub(super) fn copy(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (source, offset, bytes): (&wgpu::Buffer, u64, u64),
    ) -> bool {
        if *lock(&self.phase) != Phase::Idle || bytes == 0 {
            return false;
        }
        self.buffer = grown(device, (&self.buffer, bytes), (self.label, USAGE));
        encoder.copy_buffer_to_buffer(source, offset, &self.buffer, 0, bytes);
        self.copied = bytes;
        *lock(&self.phase) = Phase::Copied;
        true
    }

    /// Advances the readback; the copied words once a map completed. Call
    /// it after the encoder of the last [`copy`](Self::copy) was submitted
    /// (the next frame): a map requested before that submit would fail it.
    pub(super) fn poll(&self) -> Option<Vec<u32>> {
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

    /// The mapped words ([`None`] when the range cannot be read); unmaps
    /// the buffer.
    fn take(&self) -> Option<Vec<u32>> {
        let words = self
            .buffer
            .slice(..self.copied)
            .get_mapped_range()
            .ok()
            .map(|bytes| bytemuck::pod_collect_to_vec(&bytes));
        self.buffer.unmap();
        *lock(&self.phase) = Phase::Idle;
        words
    }
}

/// The mappable copy of the draw records.
pub(super) struct KeptReadback {
    /// The copy.
    copy: MappedCopy,
}

/// Label of the draw records' mappable buffer.
const LABEL: &str = "meshlet draws readback";

/// The stats of a frame's copied draw records (their words).
fn record_stats(records: &[u32]) -> MeshletStats {
    let records = records.chunks_exact(MESHLET_DRAW_WORDS);
    MeshletStats {
        meshlets: u32::try_from(records.len()).unwrap_or(u32::MAX),
        kept: records
            .map(|record| record[INSTANCE_COUNT_WORD])
            .fold(0, u32::saturating_add),
    }
}

impl KeptReadback {
    /// An idle readback.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            copy: MappedCopy::new(device, LABEL),
        }
    }

    /// Records the copy of the first `records` draw records of `draw` into
    /// `encoder`, unless a readback is in flight or there is no record.
    pub(super) fn copy(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        (draw, records): (&wgpu::Buffer, u32),
    ) {
        let bytes = RECORD_BYTES * u64::from(records);
        self.copy.copy(device, encoder, (draw, 0, bytes));
    }

    /// Advances the readback; the copied frame's stats once a map
    /// completed (see [`MappedCopy::poll`]).
    pub(super) fn poll(&self) -> Option<MeshletStats> {
        self.copy.poll().map(|records| record_stats(&records))
    }
}

#[cfg(test)]
mod tests {
    use super::{MeshletStats, record_stats};

    #[test]
    fn the_stats_count_the_records_and_sum_their_instance_counts() {
        let stats = |kept, meshlets| MeshletStats { kept, meshlets };
        assert_eq!(record_stats(&[]), stats(0, 0));
        assert_eq!(record_stats(&[6, 3, 0, 0, 0, 9, 4, 6, 0, 0]), stats(7, 2));
        let saturated = record_stats(&[0, u32::MAX, 0, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(saturated, stats(u32::MAX, 2));
    }
}
