//! The triangle stream of the meshlet culling (#235): the pipelines of the
//! `ornis-gpu-meshlet-cull` kernel's `stream` entries, their uniform, the
//! stream's pairs and indices, and their recording into a frame's encoder.
//!
//! With the stream on ([`MeshletCull::set_triangle_stream`]), a frame
//! stages as without it, the stream's uniform written with the level
//! records. [`MeshletCull::record_stream`] then records the culling through
//! the stream entry — the kept pairs go to the stream's pairs, the ones
//! past the room to their meshlets' lists — followed in the same compute
//! pass by the stream's args (one workgroup: the pair count clamped and
//! reset, the stream's draw record reset, the triangle dispatch sized) and
//! the triangle culling dispatched from them, which appends every kept
//! triangle's corners to the stream's indices and counts them in the
//! stream's draw record.
//!
//! The draw buffer holds, after the meshlets' records and the deferred
//! count, the pair count and the stream's draw record (a
//! `DrawIndexedIndirectArgs` over the stream's indices, one instance). The
//! stream's indices have room for every triangle slot of the room's pairs;
//! the room is clamped so they fit one storage binding and their values
//! `u32`. The stream does not run with the two-phase occlusion.
//!
//! A culling that never turns the stream on pays for it only with the
//! stream's 24 bytes of the draw buffer and the larger shared shader
//! module: the meshlets' topology is uploaded on demand
//! ([`MeshletGeometry::upload_topology`](crate::meshlet_cull::MeshletGeometry::upload_topology)),
//! the pipelines and buffers at the first frame staged with the stream.

use std::num::NonZeroU64;

use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES};

use super::args::DISPATCH_BYTES;
use super::occlusion::PAIR_WORDS;
use super::stage::{GroupEntry, Stage, StorageBinding, UniformBinding};
use super::wiring::{buffer, grown, module};
use super::{BORROWED_COUNT, MeshletCull, PARAMS_BINDING, PARAMS_BYTES, WORD_BYTES};

/// Entry of the culling that fills the stream's pairs.
const STREAM_ENTRY: &str = "cs_main_meshlet_stream";
/// Entry sizing the triangle dispatch.
const ARGS_ENTRY: &str = "cs_main_meshlet_stream_args";
/// Entry of the triangle culling.
const TRIANGLES_ENTRY: &str = "cs_main_meshlet_triangles";
/// Binding of the stream's uniform.
const STREAM_BINDING: u32 = 4;
/// Binding of the culler's args (the listed counts).
const COUNTS_BINDING: u32 = 3;
/// Binding of the meshlet bounds.
const BOUNDS_BINDING: u32 = 5;
/// Binding of the draw buffer.
const DRAW_BINDING: u32 = 6;
/// Binding of the instance lists.
const OUTPUT_BINDING: u32 = 7;
/// Binding of the dispatch args the args entry writes.
const DISPATCH_BINDING: u32 = 8;
/// Binding of the stream's pairs.
const PAIRS_BINDING: u32 = 11;
/// Binding of the meshlets' topology.
const TOPOLOGY_BINDING: u32 = 12;
/// Binding of the vertex rows.
const VERTICES_BINDING: u32 = 13;
/// Binding of the stream's indices.
const INDICES_BINDING: u32 = 14;
/// Vertex slots of one pair in the stream's indices: a meshlet's most
/// vertices (the kernel's `MESHLET_VERTICES`).
pub(crate) const PAIR_VERTICES: u64 = MAX_MESHLET_VERTICES as u64;
/// Index slots of one pair: a triangle's corners per triangle of a
/// meshlet's most.
const PAIR_INDICES: u64 =
    MAX_MESHLET_TRIANGLES as u64 * crate::meshlet_cull::TRIANGLE_CORNERS as u64;
/// Words of a draw record (a `DrawIndexedIndirectArgs`).
const DRAW_RECORD_WORDS: u32 = 5;
/// Words the stream takes of the draw buffer after the deferred count: the
/// pair count, then its draw record.
pub(super) const STREAM_DRAW_WORDS: u64 = 1 + DRAW_RECORD_WORDS as u64;
/// Bytes of those words.
pub(super) const STREAM_TAIL_BYTES: u64 = STREAM_DRAW_WORDS * WORD_BYTES;
/// Bytes of the stream's uniform.
const STREAM_BYTES: u64 = std::mem::size_of::<StreamParams>() as u64;
/// Storage bindings of the stream entry: the culling's (records, visible
/// slots, culler args, bounds, draw buffer, lists), then the pairs.
const STREAM_STORAGE: [StorageBinding; 7] = [
    (1, false),
    (2, false),
    (COUNTS_BINDING, false),
    (BOUNDS_BINDING, false),
    (DRAW_BINDING, true),
    (OUTPUT_BINDING, true),
    (PAIRS_BINDING, true),
];
/// Storage bindings of the args entry: draw buffer, dispatch args, pairs.
const ARGS_STORAGE: [StorageBinding; 3] = [
    (DRAW_BINDING, true),
    (DISPATCH_BINDING, true),
    (PAIRS_BINDING, true),
];
/// Storage bindings of the triangle entry: records, draw buffer, pairs,
/// topology, vertex rows, indices. The entry only reads the pairs, but
/// the shared module declares binding 11 once, read-write for the stream
/// entry that appends them, so the layout must mark it writable.
const TRIANGLES_STORAGE: [StorageBinding; 6] = [
    (1, false),
    (DRAW_BINDING, true),
    (PAIRS_BINDING, true),
    (TOPOLOGY_BINDING, false),
    (VERTICES_BINDING, false),
    (INDICES_BINDING, true),
];
/// Uniforms of the stream and triangle entries: the stream's (static),
/// the level records (dynamic offset).
const RECORD_UNIFORMS: [UniformBinding; 2] = [
    (STREAM_BINDING, false, STREAM_BYTES),
    (PARAMS_BINDING, true, PARAMS_BYTES),
];
/// Uniforms of the args entry: the stream's.
const ARGS_UNIFORMS: [UniformBinding; 1] = [(STREAM_BINDING, false, STREAM_BYTES)];
/// Storage bindings the walk's stream pair entry adds to the pair entry's:
/// the stream's pairs.
pub(super) const PAIR_SINK_STORAGE: [StorageBinding; 1] = [(PAIRS_BINDING, true)];
/// The uniform it adds: the stream's.
pub(super) const PAIR_SINK_UNIFORM: UniformBinding = ARGS_UNIFORMS[0];
/// Usage of the stream's uniform.
const UNIFORM_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the pairs: the kernel writes and reads them, the stream's
/// vertex stage reads them, the gate reads them back.
const PAIRS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the indices: the kernel writes them, the stream's draw reads
/// them as its index buffer, the gate reads them back.
const INDICES_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDEX)
    .union(wgpu::BufferUsages::COPY_SRC);
/// Usage of the triangle dispatch's args.
const DISPATCH_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::INDIRECT);

/// The stream's uniform, laid out like the kernel's `MeshletStream`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct StreamParams {
    /// Pairs the stream has room for.
    pub(crate) room: u32,
    /// Word of the pair count in the draw buffer.
    pub(crate) count_word: u32,
    /// First word of the stream's draw record in the draw buffer.
    pub(crate) draw_word: u32,
    /// Dispatch record of the triangle dispatch.
    pub(crate) slot: u32,
    /// Word of the topology's first triangle.
    pub(crate) triangles_at: u32,
    /// Word of the topology's first meshlet vertex.
    pub(crate) vertices_at: u32,
    /// Words of one vertex row.
    pub(crate) stride: u32,
    /// Pairs per workgroup row of the triangle dispatch.
    pub(crate) row: u32,
}

/// What the triangle stream takes: the pairs' room and the vertex rows'
/// width in `f32` words (the position first).
///
/// The room costs 776 bytes per pair whether used or not (two words of
/// the pair, 192 index slots of 4 bytes): 16 384 pairs take about 12.7
/// MB. Pick it near the kept pairs of a typical frame — the pairs past it
/// are drawn whole through the lists, so a short room costs speed, not
/// correctness. The buffers grow with the room and are freed when the
/// stream is turned off or its room shrinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriangleStreamConfig {
    /// Pairs the stream holds; the culling lists the rest. `0` is off.
    pub room: u32,
    /// Words of one vertex row of the drawn mesh.
    pub stride: u32,
}

/// The stream's setting and, once a frame staged with it on, its
/// pipelines and buffers.
#[derive(Default)]
pub(super) struct StreamSlot {
    /// What the stream takes; [`None`] keeps it off.
    config: Option<TriangleStreamConfig>,
    /// The stream, built by the first frame staged with it on.
    pub(super) built: Option<TriangleStream>,
}

/// What a draw of the last recorded stream binds (see
/// [`MeshletCull::stream_draw`]).
#[derive(Debug, Clone, Copy)]
pub struct StreamDraw<'a> {
    /// The index buffer: each index is `pair · 64 + corner`, `corner` a
    /// vertex of the pair's meshlet.
    pub indices: &'a wgpu::Buffer,
    /// The pairs: per pair its `PerObject` index, then its meshlet.
    pub pairs: &'a wgpu::Buffer,
    /// The buffer of the draw record (a `DrawIndexedIndirectArgs`).
    pub draw: &'a wgpu::Buffer,
    /// Byte offset of the draw record in [`Self::draw`].
    pub draw_offset: u64,
}

/// The stream's pipelines, uniform and buffers.
pub(super) struct TriangleStream {
    /// `cs_main_meshlet_stream`.
    cull: Stage,
    /// `cs_main_meshlet_stream_args`.
    args: Stage,
    /// `cs_main_meshlet_triangles`.
    triangles: Stage,
    /// The uniform.
    params: wgpu::Buffer,
    /// The pairs, then their clamped count.
    pub(super) pairs: wgpu::Buffer,
    /// The kept triangles' corners.
    pub(super) indices: wgpu::Buffer,
    /// The triangle dispatch's args.
    dispatch: wgpu::Buffer,
    /// The staged frame's uniform, until it records.
    frame: Option<StreamParams>,
    /// The uniform of the last recorded frame.
    recorded: Option<StreamParams>,
}

/// The pipelines and groups of a recorded stream: the culling, then the
/// args and the triangle culling after it.
pub(super) struct StreamPasses {
    /// The culling through the stream entry.
    pub(super) cull: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The args entry.
    args: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The triangle entry.
    triangles: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The triangle dispatch's args.
    dispatch: wgpu::Buffer,
}

impl StreamPasses {
    /// Records the args (one workgroup) and the triangle culling dispatched
    /// from them into `pass`, after the culling.
    pub(super) fn record_tail(&self, pass: &mut wgpu::ComputePass<'_>) {
        let (args, args_group) = &self.args;
        pass.set_pipeline(args);
        pass.set_bind_group(0, args_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
        let (triangles, triangles_group) = &self.triangles;
        pass.set_pipeline(triangles);
        // Record 0: every level record carries the frame's projection,
        // target and cone switch, all the triangle test reads of it.
        pass.set_bind_group(0, triangles_group, &[0]);
        pass.dispatch_workgroups_indirect(&self.dispatch, 0);
    }
}

/// The stream's uniform for `config`, its room at most `limit`, its words
/// in the draw buffer after the deferred count `deferred_word`, `row`
/// pairs per workgroup row, the topology's triangles and vertices from
/// `topology_at`.
fn frame_params(
    config: TriangleStreamConfig,
    (limit, deferred_word, row): (u32, u32, u32),
    (triangles_at, vertices_at): (u32, u32),
) -> StreamParams {
    StreamParams {
        room: config.room.min(limit),
        count_word: deferred_word + 1,
        draw_word: deferred_word + 2,
        slot: 0,
        triangles_at,
        vertices_at,
        stride: config.stride,
        row,
    }
}

/// The most pairs a stream holds on `device`: their indices fit one
/// storage binding and their vertex numbers a `u32`.
pub(super) fn room_limit(device: &wgpu::Device) -> u32 {
    let binding = device.limits().max_storage_buffer_binding_size;
    let by_binding = binding / (PAIR_INDICES * WORD_BYTES);
    let by_values = u64::from(u32::MAX) / PAIR_VERTICES;
    u32::try_from(by_binding.min(by_values)).unwrap_or(u32::MAX)
}

impl TriangleStream {
    /// Builds the three pipelines; the buffers grow with the staged room.
    fn new(device: &wgpu::Device) -> Self {
        let shader = module(device);
        let stage = |entry, bindings: (&[StorageBinding], &[UniformBinding])| {
            Stage::new(device, (&shader, entry), bindings)
        };
        Self {
            cull: stage(STREAM_ENTRY, (&STREAM_STORAGE, &RECORD_UNIFORMS)),
            args: stage(ARGS_ENTRY, (&ARGS_STORAGE, &ARGS_UNIFORMS)),
            triangles: stage(TRIANGLES_ENTRY, (&TRIANGLES_STORAGE, &RECORD_UNIFORMS)),
            params: buffer(device, "meshlet stream", STREAM_BYTES, UNIFORM_USAGE),
            pairs: buffer(device, "meshlet stream pairs", WORD_BYTES, PAIRS_USAGE),
            indices: buffer(device, "meshlet stream indices", WORD_BYTES, INDICES_USAGE),
            dispatch: buffer(
                device,
                "meshlet stream dispatch",
                DISPATCH_BYTES,
                DISPATCH_USAGE,
            ),
            frame: None,
            recorded: None,
        }
    }

    /// Writes `frame`'s uniform, growing the pairs and indices to its room.
    fn stage(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), frame: StreamParams) {
        let room = u64::from(frame.room);
        let pairs = (room * PAIR_WORDS + 1) * WORD_BYTES;
        let label = ("meshlet stream pairs", PAIRS_USAGE);
        self.pairs = grown(device, (&self.pairs, pairs), label);
        let indices = (room * PAIR_INDICES).max(1) * WORD_BYTES;
        let label = ("meshlet stream indices", INDICES_USAGE);
        self.indices = grown(device, (&self.indices, indices), label);
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&frame));
        self.frame = Some(frame);
    }
}

impl StreamSlot {
    /// The group entries the walk's stream pair entry adds: the stream's
    /// uniform and pairs (see [`PAIR_SINK_STORAGE`] and
    /// [`PAIR_SINK_UNIFORM`]); [`None`] before the stream was built.
    pub(super) fn pair_sink(&self) -> Option<[GroupEntry<'_>; 2]> {
        let stream = self.built.as_ref()?;
        Some([
            (STREAM_BINDING, &stream.params, None),
            (PAIRS_BINDING, &stream.pairs, None),
        ])
    }
}

impl MeshletCull {
    /// Turns the triangle stream on with `config` (see the `stream` module
    /// docs), or off with [`None`] or a room of `0`. The room is clamped to
    /// what the device holds. Takes effect at the next
    /// [`stage`](Self::stage). Turning it off or shrinking its room frees
    /// its buffers (and pipelines, rebuilt by the next frame staged with
    /// it on).
    pub fn set_triangle_stream(&mut self, config: Option<TriangleStreamConfig>) {
        let config = config.filter(|config| config.room > 0);
        let room = |config: Option<TriangleStreamConfig>| config.map_or(0, |config| config.room);
        if room(config) < room(self.stream.config) {
            self.stream.built = None;
        }
        self.stream.config = config;
    }

    /// Stages the stream of the frame [`stage`](Self::stage) is staging
    /// over `geometry`: the draw buffer's words from `deferred_word` on and
    /// the geometry's topology sections. Forgets the last recorded stream
    /// (its buffers may grow here, and this frame may record without it),
    /// and stages none when the stream is off or `geometry` has no
    /// uploaded topology.
    pub(super) fn stage_stream(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        geometry: &super::MeshletGeometry,
    ) {
        self.stream.built.iter_mut().for_each(|stream| {
            stream.frame = None;
            stream.recorded = None;
        });
        let (Some(config), Some(topology)) = (self.stream.config, &geometry.topology) else {
            return;
        };
        let words = (room_limit(device), self.deferred_word, self.group_limit);
        let frame = frame_params(config, words, topology.at);
        let stream = self
            .stream
            .built
            .get_or_insert_with(|| TriangleStream::new(device));
        stream.stage((device, queue), frame);
    }

    /// Records the frame the last [`stage`](Self::stage) staged as
    /// [`record`](Self::record) does, the culling through the triangle
    /// stream over `vertices` (the drawn mesh's vertex rows, bound as
    /// storage): the kept pairs go to the stream, which keeps their
    /// triangles that can produce a fragment. Whether it recorded:
    /// [`false`] (nothing recorded) when `record` would not record, the
    /// stream is off or the geometry's topology was not uploaded
    /// ([`MeshletGeometry::upload_topology`](crate::meshlet_cull::MeshletGeometry::upload_topology)).
    #[must_use]
    pub fn record_stream(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (culler, geometry): (&crate::gpu_culling::Culler, &super::MeshletGeometry),
        vertices: &wgpu::Buffer,
    ) -> bool {
        let staged = self
            .stream
            .built
            .as_ref()
            .is_some_and(|stream| stream.frame.is_some());
        staged
            && self.record_with(
                (device, encoder),
                (culler, geometry),
                (None, Some(vertices)),
            )
    }

    /// What a draw of the stream [`record_stream`](Self::record_stream)
    /// recorded since the last [`stage`](Self::stage) binds; [`None`]
    /// without one (the stream off, the frame recorded without it or not
    /// at all). Its index count is the kept triangles' corners: draw it
    /// with `draw_indexed_indirect` after the culling's submit, the
    /// meshlets' lists drawing the pairs past the room as without the
    /// stream.
    ///
    /// The stream's order changes from frame to frame (atomic appends):
    /// draw it in opaque passes only, where depth testing makes the order
    /// irrelevant — not for blending.
    #[must_use]
    pub fn stream_draw(&self) -> Option<StreamDraw<'_>> {
        let stream = self.stream.built.as_ref()?;
        let frame = stream.recorded?;
        Some(StreamDraw {
            indices: &stream.indices,
            pairs: &stream.pairs,
            draw: &self.draw,
            draw_offset: u64::from(frame.draw_word) * WORD_BYTES,
        })
    }

    /// The uniform of the last recorded stream, for the gate's readback.
    #[cfg(feature = "test-util")]
    pub(super) fn recorded_stream(&self) -> Option<StreamParams> {
        self.stream.built.as_ref()?.recorded
    }

    /// The stream's passes over the culling's `borrowed` buffers, the
    /// geometry's topology and `vertices`; [`None`] without a staged
    /// stream. The returned passes are recorded: the stream is the
    /// [`stream_draw`](Self::stream_draw) from here on.
    pub(super) fn stream_passes(
        &mut self,
        device: &wgpu::Device,
        borrowed: [&wgpu::Buffer; BORROWED_COUNT],
        (geometry, vertices): (&super::MeshletGeometry, &wgpu::Buffer),
    ) -> Option<StreamPasses> {
        let topology = &geometry.topology.as_ref()?.buffer;
        let stream = self.stream.built.as_mut()?;
        stream.recorded = Some(stream.frame.take()?);
        let [objects, visible, counts, bounds] = borrowed;
        let params = (PARAMS_BINDING, &self.params, NonZeroU64::new(PARAMS_BYTES));
        let uniform = (STREAM_BINDING, &stream.params, None);
        let cull = [
            params,
            uniform,
            (1, objects, None),
            (2, visible, None),
            (COUNTS_BINDING, counts, None),
            (BOUNDS_BINDING, bounds, None),
            (DRAW_BINDING, &self.draw, None),
            (OUTPUT_BINDING, &self.output, None),
            (PAIRS_BINDING, &stream.pairs, None),
        ];
        let args = [
            uniform,
            (DRAW_BINDING, &self.draw, None),
            (DISPATCH_BINDING, &stream.dispatch, None),
            (PAIRS_BINDING, &stream.pairs, None),
        ];
        let triangles = [
            params,
            uniform,
            (1, objects, None),
            (DRAW_BINDING, &self.draw, None),
            (PAIRS_BINDING, &stream.pairs, None),
            (TOPOLOGY_BINDING, topology, None),
            (VERTICES_BINDING, vertices, None),
            (INDICES_BINDING, &stream.indices, None),
        ];
        Some(StreamPasses {
            cull: stream.cull.bind(device, &cull),
            args: stream.args.bind(device, &args),
            triangles: stream.triangles.bind(device, &triangles),
            dispatch: stream.dispatch.clone(),
        })
    }
}

#[cfg(test)]
mod tests;
