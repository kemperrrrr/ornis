//! Per-frame command buffer handover shared across render crates.

use std::sync::Mutex;

/// Recorded command buffers of the current frame, waiting for a single
/// ordered submit (`queue.submit`) before present.
///
/// `Vec<wgpu::CommandBuffer>` behind a `Mutex` (interior mutability,
/// as in `GpuSurface`/`GpuFrameState`).
#[derive(Debug, Default)]
pub struct FrameCommandBuffers(pub Mutex<Vec<wgpu::CommandBuffer>>);

impl FrameCommandBuffers {
    /// E2 (S5e): drains the recorded buffers in registration order and
    /// submits them with a single ordered submit — the flush half of the
    /// encoder-as-frame-resource handover (the runtime's `RenderFlush`
    /// system). Empty handover is a no-op submit.
    pub fn flush(&self, queue: &wgpu::Queue) {
        let mut guard = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        queue.submit(guard.drain(..));
    }
}
