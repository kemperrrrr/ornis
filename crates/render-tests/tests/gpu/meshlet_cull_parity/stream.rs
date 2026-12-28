//! The triangle-stream gates of the meshlet culling (see the parent
//! module's docs): the field culled through the stream into a target where
//! some triangles cover pixel centres and some do not.
//!
//! The kept pairs — the stream's and, past its room, the lists' — must be
//! the reference's but for ties, each once; every streamed triangle must
//! be one of its pair's meshlet, once; and per pair the triangles the
//! kernel keeps must be the ones `triangle_cull_reference` keeps (the
//! per-triangle tests of the custom meshes, with the same slack), but for
//! at most one in [`TIE_RATIO`] (plus one) — the bound of the custom
//! meshes' own gate (`triangle_cull_parity`), whose reference has no
//! margin to list a triangle's ties by. The draw record must count the
//! written indices, within the room, with nothing written past it.
//! Without a pixel target the stream keeps every non-degenerate triangle
//! of its pairs.

use std::collections::BTreeSet;

use glam::Vec3;
use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MeshletSet};
use ornis_render::InstanceData;
use ornis_render::mesh::sphere_soup;
use ornis_render::meshlet_cull::{
    MeshletCull, MeshletPair, MeshletScreen, MeshletStreamSnapshot, MeshletView,
    TriangleStreamConfig, meshlet_cull_reference,
};
use ornis_render::triangle_cull_reference;
use wgpu::util::DeviceExt;

use super::{
    ALL_LEVELS, ALL_ROWS, Bench, FAR_OFFSET, LEVELS, Run, assert_draws, field, models, ties, view,
};

/// The target of the stream gates: a pixel spans about 8 cm 9 m away, so
/// the near spheres' triangles cover pixel centres and the far ones'
/// often do not.
pub(super) const TARGET: (u32, u32) = (160, 120);
/// Samples per pixel of the target (the pixel test needs one).
const SINGLE_SAMPLE: u32 = 1;
/// Words of one vertex row of the gate: the position only.
const POSITION_WORDS: u32 = 3;
/// A room for every kept pair of the field.
pub(super) const ROOMY: u32 = 4096;
/// A room for a few kept pairs only: the rest go to the lists.
const SMALL_ROOM: u32 = 16;
/// At most one triangle verdict in this many (plus one) may differ from
/// the reference's (a rounding tie of a test's threshold).
pub(super) const TIE_RATIO: usize = 1000;
/// Corners of one triangle.
const CORNERS: usize = 3;

/// Both levels' positions, in the meshlets' vertex numbering.
fn positions() -> Vec<[f32; 3]> {
    LEVELS
        .iter()
        .flat_map(|&(sectors, stacks)| sphere_soup(1.0, sectors, stacks).0)
        .collect()
}

/// The view of the field at `offset` with the cone test on and the pixel
/// test against [`TARGET`].
fn tested_view(offset: Vec3) -> MeshletView {
    let plain = view(offset, true);
    let screen = MeshletScreen {
        view_proj: plain.view_proj,
        size: TARGET,
    };
    plain.with_screen(screen)
}

/// One stream run: the culling's lists, the stream and the meshlets.
pub(super) struct StreamRun {
    /// The lists' output and the listed instances.
    pub(super) run: Run,
    /// The stream's output.
    pub(super) stream: MeshletStreamSnapshot,
    /// The meshlets.
    pub(super) set: MeshletSet,
    /// Whether the culling walked a DAG's hierarchy.
    pub(super) walked: bool,
}

/// Runs `instances` under `view` through the culling with a stream of
/// `room` pairs; [`None`] without an adapter.
fn run_stream(instances: &[InstanceData], view: &MeshletView, room: u32) -> Option<StreamRun> {
    let bench = Bench::new(instances)?;
    let cull = bench.cull((ALL_ROWS, ALL_LEVELS));
    stream_run((bench, cull), (instances, view, room), &positions())
}

/// [`run_stream`] on `bench` through `cull`, the drawn mesh's vertices at
/// `positions`; [`None`] when a readback failed.
pub(super) fn stream_run(
    (mut bench, mut cull): (Bench, MeshletCull),
    (instances, view, room): (&[InstanceData], &MeshletView, u32),
    positions: &[[f32; 3]],
) -> Option<StreamRun> {
    assert!(
        bench.geometry.upload_topology(&bench.device, &bench.set),
        "the meshlets fit the stream"
    );
    let vertices = bench
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("stream gate vertices"),
            contents: bytemuck::cast_slice(positions),
            usage: wgpu::BufferUsages::STORAGE,
        });
    cull.set_triangle_stream(Some(TriangleStreamConfig {
        room,
        stride: POSITION_WORDS,
    }));
    let run = bench.frames(&mut cull, (view, instances), |cull, encoder| {
        let geometry = (&bench.culler, &bench.geometry);
        cull.record_stream((&bench.device, encoder), geometry, &vertices)
    })?;
    let stream = cull.stream_snapshot(&bench.device, &bench.queue)?;
    Some(StreamRun {
        run,
        stream,
        set: bench.set,
        walked: cull.walked(),
    })
}

/// Asserts the stream's and the lists' pairs together are the reference's
/// but for ties, each once, the stream's at most its room; the stream's
/// pairs.
fn assert_pairs(
    run: &StreamRun,
    instances: &[InstanceData],
    (view, room): (&MeshletView, u32),
) -> Vec<MeshletPair> {
    let (lists, stream) = (&run.run.snapshot.pairs, &run.stream.pairs);
    let room = room as usize;
    assert!(stream.len() <= room, "the stream holds its room at most");
    assert!(
        lists.is_empty() || stream.len() == room,
        "a kept pair goes to its list only past the room"
    );
    assert!(!stream.is_empty(), "the stream holds pairs");
    let gpu: BTreeSet<MeshletPair> = lists.iter().chain(stream).copied().collect();
    assert_eq!(gpu.len(), lists.len() + stream.len(), "every pair once");
    let reference = meshlet_cull_reference(&run.set, &models(instances), &run.run.listed, view);
    let cpu: BTreeSet<MeshletPair> = reference.into_iter().collect();
    let ties = ties(&run.run.listed, &run.set, instances, view);
    let stray: Vec<&MeshletPair> = gpu
        .symmetric_difference(&cpu)
        .filter(|pair| !ties.contains(pair))
        .collect();
    assert!(stray.is_empty(), "pairs off the ties: {stray:?}");
    assert_draws(&run.run.snapshot, &run.set, run.run.listed.len());
    stream.clone()
}

/// The vertices of corners `corners` of `meshlet` in `set` (as
/// `meshlet_indices` numbers them).
fn global(set: &MeshletSet, meshlet: u32, corners: [u32; CORNERS]) -> [u32; CORNERS] {
    let first = set.meshlets[meshlet as usize].vertex_offset;
    corners.map(|corner| set.vertices[(first + corner) as usize])
}

/// The vertices of every triangle of `meshlet` in `set`.
fn meshlet_triangles(set: &MeshletSet, meshlet: u32) -> Vec<[u32; CORNERS]> {
    let source = &set.meshlets[meshlet as usize];
    let first = source.triangle_offset as usize;
    set.triangles[first..first + source.triangle_count as usize]
        .iter()
        .map(|triangle| global(set, meshlet, triangle.map(u32::from)))
        .collect()
}

/// Per stream pair, the kernel's kept triangles against the reference's
/// over the mesh's `positions`: `(triangles, dropped, differing)` over
/// the whole stream.
pub(super) fn triangle_verdicts(
    run: &StreamRun,
    (instances, positions): (&[InstanceData], &[[f32; 3]]),
    view: &MeshletView,
) -> (usize, usize, usize) {
    let mut kept: Vec<BTreeSet<[u32; CORNERS]>> = vec![BTreeSet::new(); run.stream.pairs.len()];
    for &(slot, corners) in &run.stream.triangles {
        let pair = run.stream.pairs[slot as usize];
        let triangle = global(&run.set, pair.meshlet, corners);
        assert!(kept[slot as usize].insert(triangle), "every triangle once");
    }
    let (mut triangles, mut dropped, mut differ) = (0, 0, 0);
    for (pair, kept) in run.stream.pairs.iter().zip(&kept) {
        let source = meshlet_triangles(&run.set, pair.meshlet);
        assert!(
            kept.iter().all(|triangle| source.contains(triangle)),
            "a streamed triangle is one of its meshlet's"
        );
        let indices: Vec<u32> = source.iter().flatten().copied().collect();
        let model = instances[pair.object as usize].model_matrix;
        let target = (TARGET, SINGLE_SAMPLE);
        let reference =
            triangle_cull_reference((positions, 0), &indices, (model, view.view_proj), target);
        triangles += source.len();
        dropped += source.len() - kept.len();
        differ += source
            .iter()
            .zip(&reference)
            .filter(|(triangle, keeps)| kept.contains(*triangle) != **keeps)
            .count();
    }
    (triangles, dropped, differ)
}

/// Asserts the draw record of `run`'s stream of `room` pairs: whole
/// triangles, at most its pairs' triangles and the room's slots, nothing
/// written past it (when nothing was listed), one instance from index 0.
pub(super) fn assert_record(run: &StreamRun, room: u32) {
    let stream = &run.stream;
    let [count, instances, first, base, first_instance] = stream.draw;
    let count = count as usize;
    assert_eq!(count % CORNERS, 0, "the record counts whole triangles");
    let room_slots = room as usize * MAX_MESHLET_TRIANGLES * CORNERS;
    assert_eq!(stream.index_words, room_slots, "the room's index slots");
    let source: usize = stream
        .pairs
        .iter()
        .map(|pair| run.set.meshlets[pair.meshlet as usize].triangle_count as usize)
        .sum();
    assert!(
        count <= source * CORNERS,
        "{count} indices of {source} triangles"
    );
    // Words an earlier frame left past the count read as strays unless
    // every frame wrote as many: true when the room took every kept pair
    // (the same pairs each frame), not when the pairs raced for a short
    // room.
    if run.run.snapshot.pairs.is_empty() {
        assert_eq!(stream.strays, 0, "nothing written past the count");
    }
    assert_eq!(stream.triangles.len() * CORNERS, count, "every index read");
    assert_eq!(
        [instances, first, base, first_instance],
        [1, 0, 0, 0],
        "one instance from index 0"
    );
}

/// What a stream field ran: its pairs (listed, streamed) and the
/// triangles the stream dropped.
struct FieldCounts {
    /// Pairs the lists drew past the room.
    listed: usize,
    /// Pairs the stream took.
    streamed: usize,
    /// Triangles of the streamed pairs the stream dropped.
    dropped: usize,
}

/// The field at `offset` through a stream of `room` pairs: parity of the
/// pairs and the triangles, and the draw record.
fn stream_field(offset: Vec3, room: u32) -> Option<FieldCounts> {
    let instances = field(offset);
    let view = tested_view(offset);
    let run = run_stream(&instances, &view, room)?;
    let streamed = assert_pairs(&run, &instances, (&view, room)).len();
    let (triangles, dropped, differ) = triangle_verdicts(&run, (&instances, &positions()), &view);
    assert!(
        differ <= triangles / TIE_RATIO + 1,
        "{differ} of {triangles} verdicts differ"
    );
    assert_record(&run, room);
    assert!(dropped < triangles, "the stream keeps triangles");
    Some(FieldCounts {
        listed: run.run.snapshot.pairs.len(),
        streamed,
        dropped,
    })
}

#[test]
fn gpu_parity_meshlet_stream_matches_the_reference() {
    let Some(counts) = stream_field(Vec3::ZERO, ROOMY) else {
        return;
    };
    assert_eq!(counts.listed, 0, "the room holds every kept pair");
    assert!(counts.dropped > 0, "the stream drops triangles");
}

#[test]
fn gpu_parity_meshlet_stream_far_from_the_origin() {
    // The rounding bound grows with the distance, so the tests keep more
    // there; the stream must still keep triangles (`stream_field`).
    stream_field(Vec3::new(FAR_OFFSET, 0.0, -FAR_OFFSET), ROOMY);
}

#[test]
fn gpu_parity_meshlet_stream_lists_the_pairs_past_its_room() {
    let Some(counts) = stream_field(Vec3::ZERO, SMALL_ROOM) else {
        return;
    };
    assert_eq!(counts.streamed, SMALL_ROOM as usize, "the room fills");
    assert!(counts.listed > 0, "the pairs past the room are listed");
}

#[test]
fn gpu_parity_meshlet_stream_keeps_every_triangle_without_a_target() {
    // A multisampled target sets no pixel target: no view-projection, so
    // no projection test may drop (the stream must not decide on the zero
    // matrix's inf or NaN), only a degenerate triangle.
    let instances = field(Vec3::ZERO);
    let view = view(Vec3::ZERO, true);
    let Some(run) = run_stream(&instances, &view, ROOMY) else {
        return;
    };
    let streamed = assert_pairs(&run, &instances, (&view, ROOMY));
    assert_record(&run, ROOMY);
    let kept: BTreeSet<(u32, [u32; CORNERS])> = run.stream.triangles.iter().copied().collect();
    assert_eq!(
        kept.len(),
        run.stream.triangles.len(),
        "every triangle once"
    );
    let expected: BTreeSet<(u32, [u32; CORNERS])> = (0..)
        .zip(&streamed)
        .flat_map(|(slot, pair)| {
            let source = &run.set.meshlets[pair.meshlet as usize];
            let first = source.triangle_offset as usize;
            run.set.triangles[first..first + source.triangle_count as usize]
                .iter()
                .map(move |triangle| (slot, triangle.map(u32::from)))
        })
        .filter(|(_, [a, b, c])| a != b && b != c && a != c)
        .collect();
    assert_eq!(kept, expected, "every non-degenerate triangle stays");
}
