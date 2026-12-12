//! Asynchronous readback of the meshlet culling's slot counter: the pairs
//! a frame kept, past the output's capacity included, so the next frames
//! can grow the output (#235, stage 2b).
//!
//! One frame copies the counter into a mappable buffer, the next frame
//! (after that copy was submitted) starts the map, and a later frame reads
//! the value once the map completed — never blocking on the GPU. While one
//! readback is in flight no other copy is recorded.

use std::sync::{Arc, Mutex, PoisonError};

/// Bytes of the counter.
const COUNTER_BYTES: u64 = std::mem::size_of::<u32>() as u64;
/// Bytes of the mappable buffer (one map-aligned block).
const READBACK_BYTES: u64 = wgpu::MAP_ALIGNMENT;

/// Where the readback stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Nothing in flight: the next record copies the counter.
    Idle,
    /// The counter was copied in a recorded encoder.
    Copied,
    /// The map was requested.
    Mapping,
    /// The map completed: the value can be read.
    Mapped,
    /// The map failed: the readback starts over.
    Failed,
}

/// The mappable copy of the slot counter and its phase.
pub(super) struct KeptReadback {
    /// `MAP_READ | COPY_DST`, [`READBACK_BYTES`] long.
    buffer: wgpu::Buffer,
    /// Shared with the map callback.
    phase: Arc<Mutex<Phase>>,
}

/// Locks `phase`, recovering from a poisoned lock (a phase is always
/// valid).
fn lock(phase: &Mutex<Phase>) -> std::sync::MutexGuard<'_, Phase> {
    phase.lock().unwrap_or_else(PoisonError::into_inner)
}

impl KeptReadback {
    /// An idle readback.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        Self {
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("meshlet kept readback"),
                size: READBACK_BYTES,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            phase: Arc::new(Mutex::new(Phase::Idle)),
        }
    }

    /// Records the copy of the counter at byte `offset` of `draw` into
    /// `encoder`, unless a readback is in flight.
    pub(super) fn copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        (draw, offset): (&wgpu::Buffer, u64),
    ) {
        let mut phase = lock(&self.phase);
        if *phase == Phase::Idle {
            encoder.copy_buffer_to_buffer(draw, offset, &self.buffer, 0, COUNTER_BYTES);
            *phase = Phase::Copied;
        }
    }

    /// Advances the readback; the counter once a map completed. Call it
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

    /// Requests the map; its callback moves the phase on.
    fn request_map(&self) {
        *lock(&self.phase) = Phase::Mapping;
        let phase = Arc::clone(&self.phase);
        self.buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                *lock(&phase) = match result {
                    Ok(()) => Phase::Mapped,
                    Err(_) => Phase::Failed,
                };
            });
    }

    /// Reads the mapped counter ([`None`] when the range cannot be read)
    /// and unmaps the buffer.
    fn take(&self) -> Option<u32> {
        let kept = self
            .buffer
            .slice(..COUNTER_BYTES)
            .get_mapped_range()
            .ok()
            .map(|bytes| bytemuck::pod_read_unaligned::<u32>(&bytes));
        self.buffer.unmap();
        *lock(&self.phase) = Phase::Idle;
        kept
    }
}
