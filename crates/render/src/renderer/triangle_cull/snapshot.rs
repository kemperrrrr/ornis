//! Test-only readback of the triangle culling (#235): this frame's culled
//! copies and where each custom draw's copy starts, for the device gate
//! that checks the kernel against the CPU reference.

use std::ops::Range;

use super::super::Renderer3D;

/// One frame's culled copies, read back from the GPU after the frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TriangleCullSnapshot {
    /// Per custom draw of the pre-pass, in order: the first index of its
    /// copy in [`Self::indices`] and the source index range it copies, or
    /// `None` for a draw that was not culled.
    pub draws: Vec<Option<(u32, Range<u32>)>>,
    /// Every copy, back to back.
    pub indices: Vec<u32>,
    /// Custom draws the colour passes recorded from a copy this frame.
    pub drawn: u32,
}

impl Renderer3D {
    /// Reads back this frame's culled copies (after the frame was
    /// submitted); `None` when the frame culled nothing or the readback
    /// failed.
    ///
    /// `#[doc(hidden)]`: public only for the device gate, not a stable API.
    // qual:api — external consumer is the triangle-cull device gate (separate crate root).
    #[doc(hidden)]
    pub fn triangle_cull_snapshot(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<TriangleCullSnapshot> {
        let frame = self.triangle_cull_state().frame.clone()?;
        let draws: Vec<_> = frame
            .draws
            .iter()
            .map(|draw| draw.as_ref().map(|draw| (draw.first, draw.indices.clone())))
            .collect();
        let bytes = draws
            .iter()
            .flatten()
            .map(|(first, indices)| u64::from(first + indices.len() as u32) * super::INDEX_BYTES)
            .max()
            .unwrap_or(0);
        let raw = crate::read_bytes_back(device, queue, &frame.buffer, bytes)?;
        let indices = raw
            .chunks_exact(std::mem::size_of::<u32>())
            .filter_map(|chunk| chunk.try_into().ok().map(u32::from_ne_bytes))
            .collect();
        let drawn = frame.drawn.load(std::sync::atomic::Ordering::Relaxed);
        Some(TriangleCullSnapshot {
            draws,
            indices,
            drawn,
        })
    }
}
