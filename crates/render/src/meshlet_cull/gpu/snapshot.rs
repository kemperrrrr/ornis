//! Test-only readback of the meshlet culling (#235): the draw record, the
//! slot records and the index blocks, for the device gate that checks the
//! kernel against the CPU reference.

use super::{INDEX_COUNT_WORD, MeshletCull, SLOT_COUNTER_WORD};
use crate::meshlet_cull::reference::MeshletPair;
use crate::meshlet_cull::{MESHLET_BLOCK_INDICES, MESHLET_SLOT_WORDS};

/// The output of one culling, read back from the GPU.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeshletSnapshot {
    /// Index count of the draw record.
    pub index_count: u32,
    /// Pairs the kernel kept, the ones dropped past the capacity included.
    pub kept: u32,
    /// The written slot records, in slot order.
    pub pairs: Vec<MeshletPair>,
    /// The written index blocks, as the draw reads them (back to back, in
    /// no fixed order).
    pub indices: Vec<u32>,
}

/// The snapshot of a draw record `draw` and an output `output` of
/// `capacity` slots.
fn decode(draw: &[u32], output: &[u32], capacity: u32) -> MeshletSnapshot {
    let kept = draw[SLOT_COUNTER_WORD];
    let written = kept.min(capacity) as usize;
    let record = MESHLET_SLOT_WORDS as usize;
    let block = MESHLET_BLOCK_INDICES as usize;
    let first_index = capacity as usize * record;
    // A broken kernel could count past the room; read no further.
    let index_count = (draw[INDEX_COUNT_WORD] as usize).min(written * block);
    MeshletSnapshot {
        index_count: draw[INDEX_COUNT_WORD],
        kept,
        pairs: output[..written * record]
            .chunks_exact(record)
            .map(|words| MeshletPair {
                object: words[0],
                meshlet: words[1],
            })
            .collect(),
        indices: output[first_index..first_index + index_count].to_vec(),
    }
}

impl MeshletCull {
    /// Reads back the last culling (after its submit); [`None`] when the
    /// readback failed.
    ///
    /// `#[doc(hidden)]`: public only for the device gate, not a stable API.
    // qual:api — external consumer is the meshlet parity gate (separate crate root).
    #[doc(hidden)]
    pub fn snapshot(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<MeshletSnapshot> {
        let draw = crate::read_bytes_back(device, queue, &self.draw, self.draw.size())?;
        let output = crate::read_bytes_back(device, queue, &self.output, self.output.size())?;
        let draw: Vec<u32> = bytemuck::pod_collect_to_vec(&draw);
        let output: Vec<u32> = bytemuck::pod_collect_to_vec(&output);
        Some(decode(&draw, &output, self.capacity))
    }
}
