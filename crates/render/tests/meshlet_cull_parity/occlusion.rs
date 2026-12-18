//! The two-phase Hi-Z gates of the meshlet culling (see the parent
//! module's docs): the field against pyramids of a synthetic wall.

use std::collections::BTreeSet;

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_render::meshlet_cull::{
    MeshletCull, MeshletOcclusionView, MeshletPair, MeshletSnapshot, MeshletView,
    meshlet_cull_reference, meshlet_reference_sphere,
};
use ornis_render::{InstanceData, hiz_reference_pyramid, hiz_reference_sphere_occluded};
use wgpu::util::DeviceExt;

use super::{Bench, FRAMES, assert_draws, field, models, ties, view};

/// Pixels of the synthetic depth the two-phase runs' pyramids reduce.
const DEPTH_SIZE: (u32, u32) = (64, 48);
/// Depth of the synthetic wall: about 1 m from the eye, before every
/// instance of the field (the nearest lies about 5 m away).
const WALL_DEPTH: f32 = 0.9;
/// Share of the screen's columns the early pyramid's wall covers.
pub(super) const EARLY_WALL: f32 = 0.5;
/// Share the late pyramid's wall covers: some deferred pairs show.
pub(super) const LATE_WALL: f32 = 0.25;
/// Relative change of a sphere's reach inside which the Hi-Z test may
/// decide either way (the kernel's and the reference's centres differ by
/// roundings).
const HIZ_BAND: f32 = 1.0 / 256.0;

/// What one two-phase run left: the early phase's output (its lists and
/// the deferred pairs), the late phase's (its lists), and the instances
/// the culler listed per level.
pub(super) struct Phases {
    /// After the early phase.
    pub(super) early: MeshletSnapshot,
    /// After the late phase.
    pub(super) late: MeshletSnapshot,
    /// Per culled level, the `PerObject` indices the culler listed.
    pub(super) listed: Vec<Vec<u32>>,
}

/// Levels of the pyramid of a `size` depth: halved (rounded up) down to
/// 1 × 1.
fn level_count((mut width, mut height): (u32, u32)) -> u32 {
    let mut levels = 0;
    while width > 1 || height > 1 {
        (width, height) = (width.div_ceil(2), height.div_ceil(2));
        levels += 1;
    }
    levels
}

/// The pyramid of a [`DEPTH_SIZE`] depth holding the wall at
/// [`WALL_DEPTH`] over the share `edge` of its columns from the left,
/// nothing (`1`) elsewhere.
pub(super) fn wall_pyramid(edge: f32) -> Vec<f32> {
    let (width, height) = DEPTH_SIZE;
    let wall = edge * width as f32;
    let depth: Vec<f32> = (0..height)
        .flat_map(|_| (0..width).map(move |x| if (x as f32) < wall { WALL_DEPTH } else { 1.0 }))
        .collect();
    hiz_reference_pyramid(&depth, DEPTH_SIZE)
}

/// `pyramid` in a storage buffer of `device`.
fn upload(device: &wgpu::Device, pyramid: &[f32]) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("test pyramid"),
        contents: bytemuck::cast_slice(pyramid),
        usage: wgpu::BufferUsages::STORAGE,
    })
}

/// Runs `instances` under `view` through the two-phase culling against the
/// `early` pyramid (none: no previous frame, every pair listed early) and
/// the `late` one, two frames; [`None`] without an adapter.
fn run_occluded(
    instances: &[InstanceData],
    view: &MeshletView,
    pyramids: (Option<&[f32]>, &[f32]),
) -> Option<(Phases, MeshletSet)> {
    let bench = Bench::new(instances)?;
    let mut cull = MeshletCull::new(&bench.device);
    let phases = two_phases((&bench, &mut cull), (instances, view), pyramids)?;
    Some((phases, bench.set))
}

/// [`run_occluded`] on `bench` through `cull`; [`None`] when a readback
/// failed.
pub(super) fn two_phases(
    (bench, cull): (&Bench, &mut MeshletCull),
    (instances, view): (&[InstanceData], &MeshletView),
    (early, late): (Option<&[f32]>, &[f32]),
) -> Option<Phases> {
    let levels = level_count(DEPTH_SIZE);
    let early_buffer = upload(&bench.device, early.unwrap_or(late));
    let late_buffer = upload(&bench.device, late);
    let occlusion = MeshletOcclusionView {
        view_proj: view.view_proj,
        size: DEPTH_SIZE,
        early_levels: early.map_or(0, |_| levels),
        late_levels: levels,
    };
    let (device, queue) = (&bench.device, &bench.queue);
    let mut after_early = None;
    for _ in 0..FRAMES {
        let mut encoder = bench.stage(cull, view, instances);
        assert!(cull.stage_occlusion((device, queue), &occlusion), "staged");
        let scene = (&bench.culler, &bench.geometry);
        let recorded = cull.record_early((device, &mut encoder), scene, &early_buffer);
        assert!(recorded, "the early phase records");
        queue.submit([encoder.finish()]);
        after_early = cull.snapshot(device, queue);
        let descriptor = wgpu::CommandEncoderDescriptor::default();
        let mut encoder = device.create_command_encoder(&descriptor);
        let recorded = cull.record_late((device, &mut encoder), &late_buffer);
        assert!(recorded, "the late phase records");
        queue.submit([encoder.finish()]);
    }
    Some(Phases {
        early: after_early?,
        late: cull.snapshot(device, queue)?,
        listed: bench.listed(cull)?,
    })
}

/// Whether the reference's Hi-Z test hides `pair` of the scene (`set`
/// under `models`) behind `pyramid` under `view`, its sphere's reach
/// scaled by `1 + band`.
fn hidden(
    pair: MeshletPair,
    (set, models): (&MeshletSet, &[Mat4]),
    view: &MeshletView,
    (pyramid, band): (&[f32], f32),
) -> bool {
    let model = &models[pair.object as usize];
    let (centre, reach) = meshlet_reference_sphere(model, &set.meshlets[pair.meshlet as usize]);
    let sphere = (centre, reach * (1.0 + band));
    hiz_reference_sphere_occluded(&view.view_proj, (pyramid, DEPTH_SIZE), sphere)
}

/// Asserts the GPU kept no pair of `kept` the reference (`verdict`) hides
/// even with a grown sphere, and hid no pair of `hid` it keeps even with
/// a shrunk one.
fn assert_split(
    (kept, hid): (&BTreeSet<MeshletPair>, &BTreeSet<MeshletPair>),
    verdict: impl Fn(MeshletPair, f32) -> bool,
    phase: &str,
) {
    let wrong: Vec<&MeshletPair> = kept
        .iter()
        .filter(|&&pair| verdict(pair, HIZ_BAND))
        .collect();
    assert!(
        wrong.is_empty(),
        "{phase}: kept pairs the reference hides: {wrong:?}"
    );
    let wrong: Vec<&MeshletPair> = hid
        .iter()
        .filter(|&&pair| !verdict(pair, -HIZ_BAND))
        .collect();
    assert!(
        wrong.is_empty(),
        "{phase}: hid pairs the reference keeps: {wrong:?}"
    );
}

/// The pairs of `pairs`, asserting none repeats.
fn unique(pairs: &[MeshletPair]) -> BTreeSet<MeshletPair> {
    let set: BTreeSet<MeshletPair> = pairs.iter().copied().collect();
    assert_eq!(set.len(), pairs.len(), "every pair is written once");
    set
}

/// The reference's survivors of the frustum and cone tests among the pairs
/// `phases` listed, and their ties.
fn plain_reference(
    phases: &Phases,
    (set, instances, view): (&MeshletSet, &[InstanceData], &MeshletView),
) -> (BTreeSet<MeshletPair>, BTreeSet<MeshletPair>) {
    let reference = meshlet_cull_reference(set, &models(instances), &phases.listed, view);
    let ties = ties(&phases.listed, set, instances, view);
    (reference.into_iter().collect(), ties)
}

/// Asserts both phases of `phases` match the reference against the
/// `early` (none: no previous frame) and the `late` pyramid, the early
/// phase's survivors `reference` but for `ties`; the deferred pairs and
/// those the late phase listed.
pub(super) fn assert_two_phases(
    phases: &Phases,
    (set, instances, view): (&MeshletSet, &[InstanceData], &MeshletView),
    (early, late): (Option<&[f32]>, &[f32]),
    (reference, ties): (&BTreeSet<MeshletPair>, &BTreeSet<MeshletPair>),
) -> (usize, usize) {
    let models: &[Mat4] = &models(instances);
    let listed = unique(&phases.early.pairs);
    let deferred = unique(&phases.early.deferred);
    assert_eq!(
        phases.early.deferred_count as usize,
        deferred.len(),
        "the room holds them"
    );
    assert!(
        listed.is_disjoint(&deferred),
        "a pair is listed or deferred"
    );
    // Together they are the frustum and cone tests' survivors.
    let survivors: BTreeSet<MeshletPair> = listed.union(&deferred).copied().collect();
    let stray: Vec<&MeshletPair> = survivors
        .symmetric_difference(reference)
        .filter(|pair| !ties.contains(pair))
        .collect();
    assert!(stray.is_empty(), "the frustum and cone tests: {stray:?}");
    let verdict = |pyramid: &[f32]| {
        let pyramid = pyramid.to_vec();
        move |pair: MeshletPair, band: f32| hidden(pair, (set, models), view, (&pyramid, band))
    };
    match early {
        Some(pyramid) => assert_split((&listed, &deferred), verdict(pyramid), "early"),
        None => assert!(deferred.is_empty(), "no previous pyramid defers nothing"),
    }
    let shown = unique(&phases.late.pairs);
    assert!(
        shown.is_subset(&deferred),
        "the late phase lists deferred pairs"
    );
    let dropped: BTreeSet<MeshletPair> = deferred.difference(&shown).copied().collect();
    assert_split((&shown, &dropped), verdict(late), "late");
    assert_draws(&phases.early, set, phases.listed.len());
    assert_draws(&phases.late, set, phases.listed.len());
    (deferred.len(), shown.len())
}

/// Runs both phases over the field against `pyramids` and asserts them
/// ([`assert_two_phases`]); the phases and the deferred and shown counts,
/// [`None`] without an adapter.
fn checked_field(pyramids: (Option<&[f32]>, &[f32])) -> Option<(Phases, (usize, usize))> {
    let (instances, view) = (field(Vec3::ZERO), view(Vec3::ZERO, true));
    let (phases, set) = run_occluded(&instances, &view, pyramids)?;
    let scene = (&set, instances.as_slice(), &view);
    let (reference, ties) = plain_reference(&phases, scene);
    let counts = assert_two_phases(&phases, scene, pyramids, (&reference, &ties));
    Some((phases, counts))
}

#[test]
fn gpu_parity_meshlet_occlusion_matches_the_reference_in_both_phases() {
    let (early, late) = (wall_pyramid(EARLY_WALL), wall_pyramid(LATE_WALL));
    let pyramids = (Some(early.as_slice()), late.as_slice());
    let Some((phases, (deferred, shown))) = checked_field(pyramids) else {
        return;
    };
    assert!(deferred > 0, "the early wall hides pairs");
    assert!(shown > 0, "the narrower late wall shows some of them");
    assert!(shown < deferred, "and still hides others");
    assert!(
        !phases.early.pairs.is_empty(),
        "pairs right of the wall draw early"
    );
}

#[test]
fn gpu_parity_meshlet_occlusion_without_a_previous_pyramid_lists_every_pair_early() {
    let late = wall_pyramid(LATE_WALL);
    let Some((phases, (deferred, shown))) = checked_field((None, late.as_slice())) else {
        return;
    };
    assert_eq!((deferred, shown), (0, 0), "nothing deferred, nothing late");
    assert!(!phases.early.pairs.is_empty(), "every survivor draws early");
}
