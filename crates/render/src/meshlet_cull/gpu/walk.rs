//! The hierarchy walk of the meshlet culling (#385): the pipelines of the
//! `ornis-gpu-meshlet-cull` kernel's `walk` entries, their pass records,
//! the walk's buffers, and their recording into a frame's encoder.
//!
//! Over a cluster DAG's geometry with its hierarchy
//! ([`MeshletGeometry::of_cluster_dag`]), a frame staged with the walk on
//! ([`MeshletCull::set_dag_walk`], the default) culls the first level not
//! by one invocation per pair of a listed instance and a cluster but by a
//! walk from the hierarchy's root down: one pass per depth, then one pass
//! over the pairs of the instances' LOD cuts it found, which the pair
//! entry tests as the culling entry does (frustum, cone, pixel) and
//! appends to the lists — or, with the two Hi-Z phases or the triangle
//! stream, defers or streams as their entries do. Each pass is the args
//! entry (one workgroup: the pass's count clamped and its dispatch sized)
//! and the pass's entry dispatched from it, in the culling's compute pass
//! after the args dispatches that reset the instance counts. See the
//! kernel's `walk` module docs for the passes and the walk buffer.
//!
//! A region of the queue holds an entry per instance of a culler region
//! and node of the widest depth, the pairs one per instance and cluster,
//! so neither overflows. The culling falls back to the pair test (and so
//! draws the same) without a hierarchy, with the walk off, and when the
//! walk buffer would pass one storage binding or a pass's dispatch the
//! device's workgroups ([`walk_plan`]).

use std::num::NonZeroU64;

use super::args::DISPATCH_BYTES;
use super::stage::{GroupEntry, Stage, StorageBinding, UniformBinding};
use super::wiring::{buffer, grown, module};
use super::{BORROWED_COUNT, MeshletCull, PARAMS_BINDING, PARAMS_BYTES, WORD_BYTES};
use crate::meshlet_cull::MeshletGeometry;
use passes::WalkPasses;
use plan::{WALK_BYTES, WalkPlan, walk_plan, walk_records};

mod passes;
mod plan;

/// Entry sizing each pass's dispatch.
const ARGS_ENTRY: &str = "cs_main_meshlet_walk_args";
/// Entry of the walk's passes.
const WALK_ENTRY: &str = "cs_main_meshlet_walk";
/// Entry of the pair pass into the lists.
const PAIRS_ENTRY: &str = "cs_main_meshlet_pairs";
/// Entry of the pair pass with the first Hi-Z phase.
const EARLY_ENTRY: &str = "cs_main_meshlet_pairs_early";
/// Entry of the pair pass into the triangle stream.
const STREAM_ENTRY: &str = "cs_main_meshlet_pairs_stream";
/// Binding of the culler's args (the listed counts).
const LISTED_BINDING: u32 = 3;
/// Binding of the meshlet bounds and LOD records.
const BOUNDS_BINDING: u32 = 5;
/// Binding of the draw buffer.
const DRAW_BINDING: u32 = 6;
/// Binding of the instance lists.
const OUTPUT_BINDING: u32 = 7;
/// Binding of the passes' dispatch args.
const DISPATCH_BINDING: u32 = 8;
/// Binding of the pass records.
const WALK_BINDING: u32 = 15;
/// Binding of the node records.
const NODES_BINDING: u32 = 16;
/// Binding of the tree.
const TREE_BINDING: u32 = 17;
/// Binding of the walk buffer.
const WALKED_BINDING: u32 = 18;
/// Binding of the walk's counts.
const COUNTS_BINDING: u32 = 19;
/// Uniforms of every walk entry: the level records and the pass records
/// (both at a dynamic offset).
const UNIFORMS: [UniformBinding; 2] = [
    (PARAMS_BINDING, true, PARAMS_BYTES),
    (WALK_BINDING, true, WALK_BYTES),
];
/// Storage bindings of the args entry: the culler's args, the dispatch
/// args, the walk buffer, the walk's counts.
const ARGS_STORAGE: [StorageBinding; 4] = [
    (LISTED_BINDING, false),
    (DISPATCH_BINDING, true),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
];
/// Storage bindings of the walk entry: records, visible slots, bounds,
/// nodes, tree, walk buffer, walk's counts.
const WALK_STORAGE: [StorageBinding; 7] = [
    (1, false),
    (2, false),
    (BOUNDS_BINDING, false),
    (NODES_BINDING, false),
    (TREE_BINDING, false),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
];
/// Storage bindings of the pair entry: records, bounds, draw buffer,
/// lists, walk buffer (the entries only read it, but the shared module
/// declares it read-write for the walk entry).
const PAIRS_STORAGE: [StorageBinding; 5] = [
    (1, false),
    (BOUNDS_BINDING, false),
    (DRAW_BINDING, true),
    (OUTPUT_BINDING, true),
    (WALKED_BINDING, true),
];
/// Usage of the pass records.
const PARAMS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the walk buffer: only the kernel writes and reads it.
const WALKED_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE;
/// Usage of the walk's counts: the kernel counts into them, the host
/// zeroes them before every walk, and with `test-util` the device gates
/// read them back.
const COUNTS_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::COPY_DST)
    .union(if cfg!(feature = "test-util") {
        wgpu::BufferUsages::COPY_SRC
    } else {
        wgpu::BufferUsages::empty()
    });
/// Usage of the passes' dispatch args.
const DISPATCH_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::INDIRECT);

/// Where the pair pass sends the pairs it keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PairSink {
    /// The meshlets' lists.
    Lists,
    /// The lists or the deferred pairs (the first Hi-Z phase).
    Early,
    /// The triangle stream or the lists.
    Stream,
}

impl PairSink {
    /// The sink of a frame recording the first Hi-Z phase (`early`) or
    /// the triangle stream (`streamed`): the two never run together, the
    /// phase first.
    pub(super) fn of(early: bool, streamed: bool) -> Self {
        match (early, streamed) {
            (true, _) => Self::Early,
            (false, true) => Self::Stream,
            (false, false) => Self::Lists,
        }
    }
}

/// The walk's switch and, once a frame staged it, its pipelines and
/// buffers.
pub(super) struct WalkSlot {
    /// Whether frames walk a DAG's hierarchy ([`MeshletCull::set_dag_walk`]).
    on: bool,
    /// Whether the last [`MeshletCull::record`] walked.
    walked: bool,
    /// The walk, built by the first frame staged with it.
    built: Option<DagWalk>,
}

impl Default for WalkSlot {
    fn default() -> Self {
        Self {
            on: true,
            walked: false,
            built: None,
        }
    }
}

/// The walk's pipelines and buffers.
pub(super) struct DagWalk {
    /// `cs_main_meshlet_walk_args`.
    args: Stage,
    /// `cs_main_meshlet_walk`.
    walk: Stage,
    /// The pair entries, by [`PairSink`]: lists, early, stream.
    pairs: [Stage; 3],
    /// The pass records, `stride` apart.
    params: wgpu::Buffer,
    /// Bytes between two pass records.
    stride: u64,
    /// The queue regions, the pairs, the passes' counts.
    walked: wgpu::Buffer,
    /// The walk's counts.
    counts: wgpu::Buffer,
    /// One dispatch record per pass.
    dispatch: wgpu::Buffer,
    /// The passes of the staged frame (the pair pass's index), until the
    /// record.
    staged: Option<u32>,
    /// The passes of the last recorded walk, for its counts' readback.
    #[cfg(feature = "test-util")]
    recorded: Option<u32>,
}

impl DagWalk {
    /// Builds the pipelines; the buffers grow with the staged frames.
    fn new(device: &wgpu::Device, stride: u64) -> Self {
        let shader = module(device);
        let stage = |entry, storage: &[StorageBinding], uniforms: &[UniformBinding]| {
            Stage::new(device, (&shader, entry), (storage, uniforms))
        };
        let with = |sink: &[StorageBinding], uniform: UniformBinding| {
            let storage: Vec<_> = PAIRS_STORAGE.iter().chain(sink).copied().collect();
            let uniforms = [UNIFORMS[0], UNIFORMS[1], uniform];
            (storage, uniforms)
        };
        let early = with(
            &super::occlusion::PAIR_SINK_STORAGE,
            super::occlusion::PAIR_SINK_UNIFORM,
        );
        let streamed = with(
            &super::stream::PAIR_SINK_STORAGE,
            super::stream::PAIR_SINK_UNIFORM,
        );
        Self {
            args: stage(ARGS_ENTRY, &ARGS_STORAGE, &UNIFORMS),
            walk: stage(WALK_ENTRY, &WALK_STORAGE, &UNIFORMS),
            pairs: [
                stage(PAIRS_ENTRY, &PAIRS_STORAGE, &UNIFORMS),
                stage(EARLY_ENTRY, &early.0, &early.1),
                stage(STREAM_ENTRY, &streamed.0, &streamed.1),
            ],
            params: buffer(device, "meshlet walk records", stride, PARAMS_USAGE),
            stride,
            walked: buffer(device, "meshlet walk", WORD_BYTES, WALKED_USAGE),
            counts: buffer(device, "meshlet walk counts", WORD_BYTES, COUNTS_USAGE),
            dispatch: buffer(
                device,
                "meshlet walk dispatch",
                DISPATCH_BYTES,
                DISPATCH_USAGE,
            ),
            staged: None,
            #[cfg(feature = "test-util")]
            recorded: None,
        }
    }

    /// Writes `plan`'s pass records, growing the buffers to it.
    fn stage(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), plan: &WalkPlan) {
        let records = walk_records(plan);
        let passes = records.len() as u64;
        let mut bytes = vec![0; (self.stride * passes) as usize];
        for (record, chunk) in records.iter().zip(bytes.chunks_mut(self.stride as usize)) {
            chunk[..WALK_BYTES as usize].copy_from_slice(bytemuck::bytes_of(record));
        }
        let grow = |current: &wgpu::Buffer, size: u64, label: &str, usage| {
            grown(device, (current, size), (label, usage))
        };
        self.params = grow(
            &self.params,
            bytes.len() as u64,
            "meshlet walk records",
            PARAMS_USAGE,
        );
        let walked = u64::from(plan.words) * WORD_BYTES;
        self.walked = grow(&self.walked, walked, "meshlet walk", WALKED_USAGE);
        let counts = passes * WORD_BYTES;
        self.counts = grow(&self.counts, counts, "meshlet walk counts", COUNTS_USAGE);
        let dispatch = passes * DISPATCH_BYTES;
        self.dispatch = grow(
            &self.dispatch,
            dispatch,
            "meshlet walk dispatch",
            DISPATCH_USAGE,
        );
        queue.write_buffer(&self.params, 0, &bytes);
        self.staged = Some(plan.record.passes);
    }
}

impl MeshletCull {
    /// Walks a cluster DAG's hierarchy instead of testing every pair of a
    /// listed instance and a cluster (see the `walk` module docs), or
    /// tests every pair with `false` (the in-run reference of the frame
    /// A/B). Default on; geometry without a hierarchy tests every pair
    /// either way. Takes effect at the next [`stage`](Self::stage).
    pub fn set_dag_walk(&mut self, on: bool) {
        self.walk.on = on;
    }

    /// Whether the last [`record`](Self::record) (or its occlusion or
    /// stream variant) culled through the hierarchy walk.
    #[must_use]
    pub fn walked(&self) -> bool {
        self.walk.walked
    }

    /// Stages the walk of the frame [`stage`](Self::stage) is staging over
    /// `geometry` for a culler region of `region` slots: the pass records
    /// and the buffers. Stages none (the frame tests every pair) with the
    /// walk off, without a hierarchy or records, or without a
    /// [`walk_plan`].
    pub(super) fn stage_walk(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        geometry: &MeshletGeometry,
        region: u32,
    ) {
        self.walk.walked = false;
        self.walk
            .built
            .iter_mut()
            .for_each(|walk| walk.staged = None);
        let first = self.records.first().filter(|record| record.meshlets > 0);
        let (Some(tree), Some(_), true) = (&geometry.tree, first, self.walk.on) else {
            return;
        };
        let clusters = geometry
            .levels
            .first()
            .map_or(0, |level| level.len() as u32);
        let max_bytes = device.limits().max_storage_buffer_binding_size;
        let limits = (self.rows, self.group_limit);
        let Some(plan) = walk_plan(region, (&tree.widths, clusters), limits, max_bytes) else {
            return;
        };
        let stride = self.stride;
        let walk = self
            .walk
            .built
            .get_or_insert_with(|| DagWalk::new(device, stride));
        walk.stage((device, queue), &plan);
    }

    /// The walk's passes over the culling's `borrowed` buffers and
    /// `geometry`'s hierarchy into `sink` (`pyramid` for the early one),
    /// the walk's counts zeroed in `encoder`; [`None`] without a staged
    /// walk, and the frame tests every pair.
    pub(super) fn walk_passes(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (borrowed, geometry): ([&wgpu::Buffer; BORROWED_COUNT], &MeshletGeometry),
        (sink, pyramid): (PairSink, Option<&wgpu::Buffer>),
    ) -> Option<WalkPasses> {
        self.walk.walked = false;
        let Self {
            walk,
            occlusion,
            stream,
            params,
            draw,
            output,
            ..
        } = self;
        let tree = geometry.tree.as_ref()?;
        let built = walk.built.as_mut()?;
        let passes = built.staged.take()?;
        let sink_entries: Vec<GroupEntry<'_>> = match (sink, pyramid) {
            (PairSink::Lists, _) => Vec::new(),
            (PairSink::Early, Some(pyramid)) => occlusion.as_ref()?.pair_sink(pyramid).to_vec(),
            (PairSink::Early, None) => return None,
            (PairSink::Stream, _) => stream.pair_sink()?.to_vec(),
        };
        encoder.clear_buffer(&built.counts, 0, None);
        let [objects, visible, listed, bounds] = borrowed;
        let level = (PARAMS_BINDING, &*params, NonZeroU64::new(PARAMS_BYTES));
        let record = (WALK_BINDING, &built.params, NonZeroU64::new(WALK_BYTES));
        let walked = (WALKED_BINDING, &built.walked, None);
        let counts = (COUNTS_BINDING, &built.counts, None);
        let args = [
            level,
            record,
            (LISTED_BINDING, listed, None),
            (DISPATCH_BINDING, &built.dispatch, None),
            walked,
            counts,
        ];
        let walking = [
            level,
            record,
            (1, objects, None),
            (2, visible, None),
            (BOUNDS_BINDING, bounds, None),
            (NODES_BINDING, &tree.nodes, None),
            (TREE_BINDING, &tree.links, None),
            walked,
            counts,
        ];
        let lists = [
            level,
            record,
            (1, objects, None),
            (BOUNDS_BINDING, bounds, None),
            (DRAW_BINDING, &*draw, None),
            (OUTPUT_BINDING, &*output, None),
            walked,
        ];
        let pairs: Vec<GroupEntry<'_>> = lists.into_iter().chain(sink_entries).collect();
        let passes = WalkPasses {
            args: built.args.bind(device, &args),
            walk: built.walk.bind(device, &walking),
            pairs: built.pairs[sink as usize].bind(device, &pairs),
            dispatch: built.dispatch.clone(),
            passes,
            stride: built.stride,
        };
        #[cfg(feature = "test-util")]
        {
            built.recorded = Some(passes.passes);
        }
        walk.walked = true;
        Some(passes)
    }

    /// The walk's counts and the last walk's passes (the pair pass's
    /// index); [`None`] when the last culling did not walk.
    #[cfg(feature = "test-util")]
    pub(super) fn walk_readback(&self) -> Option<(&wgpu::Buffer, u32)> {
        let built = self.walk.built.as_ref().filter(|_| self.walk.walked)?;
        Some((&built.counts, built.recorded?))
    }
}

#[cfg(test)]
mod tests;
