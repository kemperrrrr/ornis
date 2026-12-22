//! The hierarchy walk of the meshlet culling (#385): the pipelines of the
//! `ornis-gpu-meshlet-cull` kernel's `walk` entries, their pass records,
//! the walk's buffers, and their recording into a frame's encoder.
//!
//! Over a cluster DAG's geometry with its hierarchy
//! ([`MeshletGeometry::of_cluster_dag`]), a frame staged with the walk on
//! ([`MeshletCull::set_dag_walk`]; by default when enough pairs make it
//! pay, see `switch`) culls the first level not
//! by one invocation per pair of a listed instance and a cluster but by a
//! walk from the hierarchy's seeds down (the nodes of its deepest narrow
//! depth and the leaves above, see `dag::seeds`): one pass per depth, whose
//! leaves test the clusters of the instances' LOD cuts as the culling
//! entry does (frustum, cone, pixel) and append them to the lists — or,
//! with the two Hi-Z phases or the triangle stream, one more pass over the
//! pairs the walk found, which defers or streams them as their entries
//! do. The args entry (one
//! workgroup) counts and sizes the first pass; each pass is then one
//! indirect dispatch, sized by the workgroups of the pass before as they
//! queue (the dispatch records zeroed with the counts), all in the
//! culling's compute pass after the args dispatches that reset the
//! instance counts. See the kernel's `walk` module docs for the passes and
//! the walk buffer, whose head the hierarchy is copied to before each
//! walk (`DagTree::words`).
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
use layout::{
    ARGS_ENTRY, ARGS_STORAGE, BOUNDS_BINDING, COUNTS_BINDING, DISPATCH_BINDING, DRAW_BINDING,
    DRAW_WALK_ENTRY, DRAW_WALK_STORAGE, EARLY_ENTRY, LISTED_BINDING, OUTPUT_BINDING,
    PAIR_COUNTS_BINDING, PAIRS_STORAGE, STREAM_ENTRY, UNIFORMS, WALK_BINDING, WALK_ENTRY,
    WALK_STORAGE, WALKED_BINDING,
};
use passes::WalkPasses;
use plan::{WALK_BYTES, WalkPlan, walk_plan, walk_records};
use switch::WalkSwitch;
pub use switch::{AUTO_WALK_PAIRS, DagWalkMode};

mod layout;
mod passes;
mod plan;
mod switch;

/// Usage of the pass records.
const PARAMS_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::UNIFORM.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the walk buffer: the host copies the hierarchy to its head,
/// the kernel writes and reads the rest.
const WALKED_USAGE: wgpu::BufferUsages =
    wgpu::BufferUsages::STORAGE.union(wgpu::BufferUsages::COPY_DST);
/// Usage of the walk's counts: the kernel counts into them (and grows the
/// pair pass's dispatch args after them), the host zeroes them before
/// every walk, and with `test-util` the device gates read them back.
const COUNTS_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDIRECT)
    .union(wgpu::BufferUsages::COPY_DST)
    .union(if cfg!(feature = "test-util") {
        wgpu::BufferUsages::COPY_SRC
    } else {
        wgpu::BufferUsages::empty()
    });
/// Label of the dispatch args.
const DISPATCH_LABEL: &str = "meshlet walk dispatch";
/// Usage of the passes' dispatch args: the kernel grows them, the host
/// zeroes them before every walk.
const DISPATCH_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::INDIRECT)
    .union(wgpu::BufferUsages::COPY_DST);

/// Where the walk sends the pairs it keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PairSink {
    /// The meshlets' lists, from the walk's leaves: no pair pass.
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

    /// Whether a pair pass follows the walk (whose leaves append the pairs
    /// for it), or the walk's leaves append to the lists themselves.
    pub(super) fn pair_pass(self) -> bool {
        self != Self::Lists
    }
}

/// The walk's switch and, once a frame staged it, its pipelines and
/// buffers.
#[derive(Default)]
pub(super) struct WalkSlot {
    /// Whether frames walk a DAG's hierarchy ([`MeshletCull::set_dag_walk`]
    /// and the automatic choice).
    switch: WalkSwitch,
    /// Whether the last [`MeshletCull::record`] walked.
    walked: bool,
    /// The walk, built by the first frame staged with it.
    built: Option<DagWalk>,
}

/// The walk's pipelines and buffers.
pub(super) struct DagWalk {
    /// `cs_main_meshlet_walk_args`.
    args: Stage,
    /// `cs_main_meshlet_walk`, for the even passes and the odd ones (each
    /// caches its own group).
    walk: [Stage; 2],
    /// `cs_main_meshlet_walk_draw`, likewise.
    draw: [Stage; 2],
    /// The pair entries: early, stream.
    pairs: [Stage; 2],
    /// The pass records, `stride` apart.
    params: wgpu::Buffer,
    /// Bytes between two pass records.
    stride: u64,
    /// The hierarchy, the pairs and the queue regions.
    walked: wgpu::Buffer,
    /// The walk's counts, then (from record `passes`) the pair pass's
    /// dispatch record.
    counts: wgpu::Buffer,
    /// The passes' dispatch records: the even passes', the odd passes' (one
    /// per pass, at the pass's index) — a pass may not write the buffer it
    /// is dispatched from.
    dispatch: [wgpu::Buffer; 2],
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
            walk: std::array::from_fn(|_| stage(WALK_ENTRY, &WALK_STORAGE, &UNIFORMS)),
            draw: std::array::from_fn(|_| stage(DRAW_WALK_ENTRY, &DRAW_WALK_STORAGE, &UNIFORMS)),
            pairs: [
                stage(EARLY_ENTRY, &early.0, &early.1),
                stage(STREAM_ENTRY, &streamed.0, &streamed.1),
            ],
            params: buffer(device, "meshlet walk records", stride, PARAMS_USAGE),
            stride,
            walked: buffer(device, "meshlet walk", WORD_BYTES, WALKED_USAGE),
            counts: buffer(device, "meshlet walk counts", WORD_BYTES, COUNTS_USAGE),
            dispatch: std::array::from_fn(|_| {
                buffer(device, DISPATCH_LABEL, DISPATCH_BYTES, DISPATCH_USAGE)
            }),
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
        // A record per pass: the counts' words, then the pair pass's
        // record at its index, from word `3 · (passes - 1)`, past them.
        let dispatch = passes * DISPATCH_BYTES;
        self.counts = grow(&self.counts, dispatch, "meshlet walk counts", COUNTS_USAGE);
        for parity in &mut self.dispatch {
            *parity = grow(parity, dispatch, DISPATCH_LABEL, DISPATCH_USAGE);
        }
        queue.write_buffer(&self.params, 0, &bytes);
        self.staged = Some(plan.record.passes);
    }

    /// Binds the walk entry of `sink` for the even passes and the odd ones
    /// over `reads` (the level records, the instance records, the visible
    /// slots, the bounds), the pass records and the walk's buffers — the
    /// drawing walk ([`PairSink::Lists`]) with the `lists` too. A pass
    /// grows the other parity's dispatch records.
    fn bind_walk(
        &mut self,
        device: &wgpu::Device,
        sink: PairSink,
        (reads, lists): ([GroupEntry<'_>; 4], [GroupEntry<'_>; 2]),
    ) -> [(wgpu::ComputePipeline, wgpu::BindGroup); 2] {
        let record = (WALK_BINDING, &self.params, NonZeroU64::new(WALK_BYTES));
        let walked = (WALKED_BINDING, &self.walked, None);
        let counts = (COUNTS_BINDING, &self.counts, None);
        let appends: &[GroupEntry<'_>] = if sink.pair_pass() { &[] } else { &lists };
        let entries = |next| {
            let own = [record, walked, counts, (DISPATCH_BINDING, next, None)];
            let all = reads.into_iter().chain(own).chain(appends.iter().copied());
            all.collect::<Vec<_>>()
        };
        let [even, odd] = &self.dispatch;
        let (odd, even) = (entries(odd), entries(even));
        let stages = match sink.pair_pass() {
            true => &mut self.walk,
            false => &mut self.draw,
        };
        [stages[0].bind(device, &odd), stages[1].bind(device, &even)]
    }
}

impl MeshletCull {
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
        let (Some(tree), Some(_), true) = (&geometry.tree, first, self.walk.switch.walks()) else {
            return;
        };
        let clusters = geometry
            .levels
            .first()
            .map_or(0, |level| level.len() as u32);
        let max_bytes = device.limits().max_storage_buffer_binding_size;
        let limits = (self.rows, self.group_limit);
        let hierarchy = (tree.widths.as_slice(), clusters, (tree.seeds_at, tree.len));
        let Some(plan) = walk_plan(region, hierarchy, limits, max_bytes) else {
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
    /// the walk's counts and dispatch args zeroed in `encoder`; [`None`]
    /// without a staged walk, and the frame tests every pair.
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
        for dispatch in &built.dispatch {
            encoder.clear_buffer(dispatch, 0, None);
        }
        let hierarchy = u64::from(tree.len) * WORD_BYTES;
        encoder.copy_buffer_to_buffer(&tree.words, 0, &built.walked, 0, hierarchy);
        let [objects, visible, listed, bounds] = borrowed;
        let level = (PARAMS_BINDING, &*params, NonZeroU64::new(PARAMS_BYTES));
        let args = [
            level,
            (WALK_BINDING, &built.params, NonZeroU64::new(WALK_BYTES)),
            (LISTED_BINDING, listed, None),
            (WALKED_BINDING, &built.walked, None),
            (COUNTS_BINDING, &built.counts, None),
            (DISPATCH_BINDING, &built.dispatch[0], None),
        ];
        let args = built.args.bind(device, &args);
        let reads = [
            level,
            (1, objects, None),
            (2, visible, None),
            (BOUNDS_BINDING, bounds, None),
        ];
        let lists = [
            (DRAW_BINDING, &*draw, None),
            (OUTPUT_BINDING, &*output, None),
        ];
        let walking = built.bind_walk(device, sink, (reads, lists));
        let shared = [
            level,
            (WALK_BINDING, &built.params, NonZeroU64::new(WALK_BYTES)),
            (1, objects, None),
            (BOUNDS_BINDING, bounds, None),
            lists[0],
            lists[1],
            (WALKED_BINDING, &built.walked, None),
            (PAIR_COUNTS_BINDING, &built.counts, None),
        ];
        let pairs: Vec<GroupEntry<'_>> = shared.into_iter().chain(sink_entries).collect();
        let pair_stage = match sink {
            PairSink::Lists => None,
            PairSink::Early => Some(&mut built.pairs[0]),
            PairSink::Stream => Some(&mut built.pairs[1]),
        };
        let passes = WalkPasses {
            args,
            walk: walking,
            pairs: pair_stage.map(|stage| stage.bind(device, &pairs)),
            dispatch: built.dispatch.clone(),
            counts: built.counts.clone(),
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
