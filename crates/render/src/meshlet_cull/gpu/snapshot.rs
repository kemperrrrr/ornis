//! Test-only readback of the meshlet culling (#235): the draw records, the
//! instance lists and the two-phase culling's deferred pairs, for the
//! device gates that check the kernel against the CPU reference.

use super::occlusion::PAIR_WORDS;
use super::stream::PAIR_VERTICES;
use super::{INSTANCE_COUNT_WORD, ListLayout, MeshletCull, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_DRAW_WORDS, TRIANGLE_CORNERS};

/// Corners of one stream triangle.
const CORNERS: usize = TRIANGLE_CORNERS as usize;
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

/// The output of one triangle stream, read back from the GPU.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeshletStreamSnapshot {
    /// The stream's pairs, in no fixed order.
    pub pairs: Vec<MeshletPair>,
    /// The kept triangles, in no fixed order: the pair's slot in
    /// [`Self::pairs`] and the three corners (vertices within the meshlet).
    pub triangles: Vec<(u32, [u32; CORNERS])>,
    /// The stream's draw record (`DrawIndexedIndirectArgs` words).
    pub draw: [u32; MESHLET_DRAW_WORDS],
    /// Words of the index buffer: the room's index slots.
    pub index_words: usize,
    /// Index words past the record's count that are not `0` (the buffer's
    /// initial contents): writes past the count.
    pub strays: usize,
}

/// The triangles of `indices`, `count` of them taken: per triangle the
/// pair's slot and its corners (each index is `slot · PAIR_VERTICES +
/// corner`).
fn decode_triangles(indices: &[u32], count: u32) -> Vec<(u32, [u32; CORNERS])> {
    let vertices = PAIR_VERTICES as u32;
    indices
        .chunks_exact(CORNERS)
        .take(count as usize / CORNERS)
        .map(|corners| {
            let slot = corners[0] / vertices;
            (slot, std::array::from_fn(|at| corners[at] % vertices))
        })
        .collect()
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

impl MeshletCull {
    /// Reads back the last triangle stream (after its submit); [`None`]
    /// without one or when the readback failed.
    ///
    /// `#[doc(hidden)]`: public only for the device gate, not a stable API.
    // qual:api — external consumer is the meshlet parity gate (separate crate root).
    #[doc(hidden)]
    pub fn stream_snapshot(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<MeshletStreamSnapshot> {
        let (stream, frame) = (self.stream_draw()?, self.recorded_stream()?);
        let read = |buffer: &wgpu::Buffer| {
            let bytes = crate::read_bytes_back(device, queue, buffer, buffer.size())?;
            Some(bytemuck::pod_collect_to_vec::<u8, u32>(&bytes))
        };
        let (draw, pairs, indices) = (
            read(&self.draw)?,
            read(stream.pairs)?,
            read(stream.indices)?,
        );
        let record = draw.get(frame.draw_word as usize..)?;
        let record: [u32; MESHLET_DRAW_WORDS] = std::array::from_fn(|word| record[word]);
        let listed = pairs
            .get((u64::from(frame.room) * PAIR_WORDS) as usize)
            .copied()?;
        Some(MeshletStreamSnapshot {
            pairs: decode_deferred(&pairs, (frame.room, listed)),
            triangles: decode_triangles(&indices, record[0]),
            draw: record,
            index_words: indices.len(),
            strays: indices
                .iter()
                .skip(record[0] as usize)
                .filter(|&&word| word != 0)
                .count(),
        })
    }
}

impl MeshletCull {
    /// Reads back the counts of the last hierarchy walk (after its
    /// submit): entry `depth` the queue entries the pass before queued
    /// for pass `depth` (`0` at the root: that pass reads the listed
    /// instances), the last the pairs the walk found, each before the
    /// clamp to its room. [`None`] when the last culling did not walk
    /// ([`Self::walked`]) or the readback failed.
    ///
    /// `#[doc(hidden)]`: public only for the device gate, not a stable API.
    // qual:api — external consumer is the meshlet parity gate (separate crate root).
    #[doc(hidden)]
    pub fn walk_counts(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Vec<u32>> {
        let (counts, passes) = self.walk_readback()?;
        let bytes = u64::from(passes + 1) * WORD_BYTES;
        let read = crate::read_bytes_back(device, queue, counts, bytes)?;
        Some(bytemuck::pod_collect_to_vec(&read))
    }
}
