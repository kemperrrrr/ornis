//! Test-only readback of the meshlet culling (#235): the draw records, the
//! instance lists and the two-phase culling's deferred pairs, for the
//! device gates that check the kernel against the CPU reference.

use super::occlusion::PAIR_WORDS;
use super::{INSTANCE_COUNT_WORD, ListLayout, MeshletCull};
use crate::meshlet_cull::MESHLET_DRAW_WORDS;
use crate::meshlet_cull::reference::MeshletPair;

/// The output of one culling, read back from the GPU.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeshletSnapshot {
    /// The listed pairs, meshlet by meshlet (each list in no fixed order).
    pub pairs: Vec<MeshletPair>,
    /// The draw record of each meshlet of the culled levels
    /// (`DrawIndexedIndirectArgs` words).
    pub draws: Vec<[u32; MESHLET_DRAW_WORDS]>,
    /// Words between two meshlets' first instances: the list stride when
    /// one multi-draw draws every meshlet, `0` when each binds its own list.
    pub base_stride: u32,
    /// The pairs the last two-phase early phase deferred, in no fixed
    /// order; empty without one.
    pub deferred: Vec<MeshletPair>,
    /// The deferred count the early phase reached (past the room when
    /// pairs were drawn early instead); `0` without one.
    pub deferred_count: u32,
}

/// The deferred pairs of a deferred buffer `deferred` with room for
/// `room` pairs, `count` of them taken.
fn decode_deferred(deferred: &[u32], (room, count): (u32, u32)) -> Vec<MeshletPair> {
    let pair = PAIR_WORDS as usize;
    deferred
        .chunks_exact(pair)
        .take(count.min(room) as usize)
        .map(|words| MeshletPair {
            object: words[0],
            meshlet: words[1],
        })
        .collect()
}

/// The snapshot of a draw buffer `draw` and instance lists `output` laid
/// out by `lists`, the first instances `base_stride` words apart.
fn decode(
    draw: &[u32],
    output: &[u32],
    (lists, base_stride): (ListLayout, u32),
) -> MeshletSnapshot {
    let draws: Vec<[u32; MESHLET_DRAW_WORDS]> = draw
        .chunks_exact(MESHLET_DRAW_WORDS)
        .take(lists.drawn as usize)
        .map(|words| std::array::from_fn(|word| words[word]))
        .collect();
    let stride = lists.stride as usize;
    // A broken kernel could count past a list; read no further.
    let pairs = (0..)
        .zip(&draws)
        .flat_map(|(meshlet, record)| {
            let count = (record[INSTANCE_COUNT_WORD] as usize).min(stride);
            let first = meshlet as usize * stride;
            output[first..first + count]
                .iter()
                .map(move |&object| MeshletPair { object, meshlet })
        })
        .collect();
    MeshletSnapshot {
        pairs,
        draws,
        base_stride,
        deferred: Vec::new(),
        deferred_count: 0,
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
        let base_stride = self.list_limits.base_stride(self.lists.stride);
        let snapshot = decode(&draw, &output, (self.lists, base_stride));
        let Some((deferred, room, word)) = self.deferred_readback() else {
            return Some(snapshot);
        };
        let count = draw.get(word as usize).copied().unwrap_or(0);
        let deferred = crate::read_bytes_back(device, queue, deferred, deferred.size())?;
        let deferred: Vec<u32> = bytemuck::pod_collect_to_vec(&deferred);
        Some(MeshletSnapshot {
            deferred: decode_deferred(&deferred, (room, count)),
            deferred_count: count,
            ..snapshot
        })
    }
}
