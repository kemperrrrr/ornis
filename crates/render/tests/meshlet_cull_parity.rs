//! Headless GPU gates for the meshlet culling of the shared batch (#235,
//! stage 2a, [`MeshletCull`]).
//!
//! A two-level sphere (32 × 24 and 16 × 12) is split into meshlets, and a
//! field of instances runs through the instance culler with two LOD
//! regions and then through the meshlet kernel. The kept pairs must be the
//! CPU reference's ([`meshlet_cull_reference`]) over the same listed
//! instances — but for pairs within a rounding band of a test's threshold
//! ([`meshlet_cull_ties`]), the only ones they may differ on — and the
//! index blocks, back to back in no fixed order, must be exactly one
//! reference block ([`meshlet_block`]) per written slot.
//!
//! The field holds instances off-screen to every side, a mirrored one
//! (the cone test must leave it alone), a non-uniformly scaled and rotated
//! one, and both LOD levels. The matrix runs it with the cone test on and
//! off, 10⁴ m from the world origin, into an output too small for the
//! kept pairs (the overflow is dropped and the draw does not grow), and
//! with the dispatches cut to a few workgroup rows (each level culled in
//! chunks of meshlets).

#![cfg(feature = "test-util")]

use std::collections::BTreeSet;

use glam::{Mat4, Quat, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_render::gpu_culling::lod::level_args_offset;
use ornis_render::gpu_culling::{Culler, LevelRanges};
use ornis_render::lod::LodSelection;
use ornis_render::mesh::sphere_soup;
use ornis_render::meshlet_cull::{
    MESHLET_BLOCK_INDICES, MESHLET_SLOT_VERTICES, MeshletCull, MeshletGeometry, MeshletPair,
    MeshletSnapshot, MeshletView, meshlet_block, meshlet_cull_reference, meshlet_cull_ties,
};
use ornis_render::{InstanceData, LodLevel, MaterialIdx, read_bytes_back, try_headless_device};

/// Tessellations of the two levels.
const LEVELS: [(u32, u32); 2] = [(32, 24), (16, 12)];
/// Output slots that hold every kept pair of the field.
const ROOMY: u32 = 4096;
/// Output slots far fewer than the field keeps.
const TIGHT: u32 = 8;
/// Projected size below which an instance draws the coarse level.
const LOD_SCREEN_SIZE: f32 = 0.15;
/// No cut of the device's workgroup rows per dispatch.
const ALL_ROWS: u32 = u32::MAX;
/// Workgroup rows per dispatch of the chunked run: fewer than either
/// level's meshlets.
const FEW_ROWS: u32 = 2;
/// Distance from the world origin of the far run (m).
const FAR_OFFSET: f32 = 1.0e4;
/// Words per `u32`.
const WORD: u64 = 4;
/// Word of the instance count in a level's args record.
const INSTANCE_COUNT_WORD: usize = 1;

/// The two-level sphere: its meshlets and the levels' index ranges.
fn sphere_meshlets() -> (MeshletSet, LevelRanges) {
    let mut set = MeshletSet::default();
    let mut levels = Vec::new();
    let (mut first_index, mut base_vertex) = (0, 0);
    for (sectors, stacks) in LEVELS {
        let (positions, indices) = sphere_soup(1.0, sectors, stacks);
        set.push_level(&positions, &indices, base_vertex);
        levels.push(LodLevel {
            first_index,
            index_count: indices.len() as u32,
            base_vertex: base_vertex as i32,
        });
        first_index += indices.len() as u32;
        base_vertex += positions.len() as u32;
    }
    let ranges = LevelRanges::from_levels(&levels).expect("two levels");
    (set, ranges)
}

/// An instance placed by `model`.
fn instance(model: Mat4) -> InstanceData {
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// The field, shifted by `offset`: a grid running off every side of the
/// view and into the coarse level's distance, a mirrored sphere and a
/// squashed, rotated one.
fn field(offset: Vec3) -> Vec<InstanceData> {
    let mut models: Vec<Mat4> = (-5..=5)
        .flat_map(|x| (-4..=1).map(move |z| (x, z)))
        .map(|(x, z)| {
            Mat4::from_translation(offset + Vec3::new(x as f32 * 2.5, 0.0, z as f32 * 4.0))
        })
        .collect();
    models.push(
        Mat4::from_translation(offset + Vec3::new(1.0, 0.5, 3.0))
            * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
    );
    models.push(Mat4::from_scale_rotation_translation(
        Vec3::new(2.0, 0.5, 1.0),
        Quat::from_rotation_y(0.7),
        offset + Vec3::new(-2.0, 1.0, 1.0),
    ));
    models.push(Mat4::from_translation(offset + Vec3::new(0.0, 40.0, 0.0)));
    models.into_iter().map(instance).collect()
}

/// The view of the field shifted by `offset`.
fn view(offset: Vec3, backface: bool) -> MeshletView {
    let eye = offset + Vec3::new(0.0, 2.5, 9.0);
    let look =
        glam::camera::rh::view::look_at_mat4(eye, offset + Vec3::new(0.5, 0.0, 0.0), Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(55.0_f32.to_radians(), 4.0 / 3.0, 0.1, 100.0);
    MeshletView {
        view_proj: proj * look,
        eye,
        backface,
    }
}

/// One run: the kernel's output and the instances the culler listed per
/// level.
struct Run {
    /// The meshlet kernel's output.
    snapshot: MeshletSnapshot,
    /// Per level, the `PerObject` indices the culler listed.
    listed: Vec<Vec<u32>>,
}

/// The listed instances of each of `levels` levels from the culler's
/// read-back `visible` slots and `args` records.
fn listed(culler: &Culler, (visible, args): (&[u32], &[u32]), levels: u32) -> Vec<Vec<u32>> {
    let region = culler.region();
    (0..levels)
        .map(|level| {
            let record = (level_args_offset(level) / WORD) as usize;
            let count = args[record + INSTANCE_COUNT_WORD].min(region);
            let first = (level * region) as usize;
            visible[first..first + count as usize].to_vec()
        })
        .collect()
}

/// Runs `instances` through a two-region culler and a meshlet culling of
/// `capacity` slots, at most `rows` workgroup rows per dispatch, under
/// `view`; [`None`] without an adapter.
fn run(
    instances: &[InstanceData],
    view: &MeshletView,
    (capacity, rows): (u32, u32),
) -> Option<(Run, MeshletSet)> {
    let (device, queue) = try_headless_device()?;
    let (set, ranges) = sphere_meshlets();
    let geometry = MeshletGeometry::new(&device, &set).expect("the sphere splits");
    let culler = Culler::try_new_lod(&device, instances.len() as u32, 2).expect("non-empty");
    let selection = LodSelection {
        screen_sizes: [LOD_SCREEN_SIZE, 0.0, 0.0],
        hysteresis: 0.0,
    };
    culler.set_lod(selection, ranges);
    culler
        .compact(
            &queue,
            &view.view_proj,
            ranges.level(0).index_count,
            instances,
        )
        .expect("the field fits");
    let mut cull = MeshletCull::new(&device, capacity);
    cull.limit_rows(rows);
    cull.stage((&device, &queue), &culler, &geometry, view);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    culler.record_compact(&mut encoder);
    cull.record((&device, &mut encoder), &culler, &geometry);
    queue.submit([encoder.finish()]);
    let snapshot = cull.snapshot(&device, &queue)?;
    let visible = read_bytes_back(
        &device,
        &queue,
        &culler.visible_indices,
        culler.visible_indices.size(),
    )?;
    let args = read_bytes_back(
        &device,
        &queue,
        &culler.args_buffer,
        culler.args_buffer.size(),
    )?;
    let (visible, args): (Vec<u32>, Vec<u32>) = (
        bytemuck::pod_collect_to_vec(&visible),
        bytemuck::pod_collect_to_vec(&args),
    );
    let listed = listed(&culler, (&visible, &args), culler.drawn_levels());
    Some((Run { snapshot, listed }, set))
}

/// The models of `instances`, by `PerObject` index.
fn models(instances: &[InstanceData]) -> Vec<Mat4> {
    instances
        .iter()
        .map(|instance| instance.model_matrix)
        .collect()
}

/// Asserts the index blocks of `snapshot` are, back to back, exactly one
/// reference block per written slot: each block's first index names its
/// slot (`slot · 64 + local`), whose meshlet gives the block's length.
fn assert_blocks(snapshot: &MeshletSnapshot, set: &MeshletSet) {
    let expected: usize = snapshot
        .pairs
        .iter()
        .map(|pair| meshlet_block(set, pair.meshlet, 0).len())
        .sum();
    assert_eq!(
        snapshot.index_count as usize, expected,
        "the draw covers exactly the written meshlets' triangles"
    );
    assert_eq!(snapshot.indices.len(), expected);
    let mut seen = BTreeSet::new();
    let mut rest = snapshot.indices.as_slice();
    while let Some(&first) = rest.first() {
        let slot = first / MESHLET_SLOT_VERTICES;
        let pair = snapshot.pairs[slot as usize];
        let block = meshlet_block(set, pair.meshlet, slot);
        assert!((1..=MESHLET_BLOCK_INDICES as usize).contains(&block.len()));
        assert_eq!(&rest[..block.len()], block, "slot {slot}: {pair:?}");
        assert!(seen.insert(slot), "slot {slot} written once");
        rest = &rest[block.len()..];
    }
    assert_eq!(seen.len(), snapshot.pairs.len(), "every slot has its block");
}

/// The pairs of `run` within a rounding band of a threshold.
fn ties(
    run: &Run,
    set: &MeshletSet,
    instances: &[InstanceData],
    view: &MeshletView,
) -> BTreeSet<MeshletPair> {
    meshlet_cull_ties(set, &models(instances), &run.listed, view)
        .into_iter()
        .collect()
}

/// The reference's kept pairs of `run`, and asserts the kernel's differ
/// from them on ties only.
fn assert_parity(
    run: &Run,
    set: &MeshletSet,
    instances: &[InstanceData],
    view: &MeshletView,
) -> Vec<MeshletPair> {
    let reference = meshlet_cull_reference(set, &models(instances), &run.listed, view);
    let gpu: BTreeSet<MeshletPair> = run.snapshot.pairs.iter().copied().collect();
    assert_eq!(
        gpu.len(),
        run.snapshot.pairs.len(),
        "every pair is written once"
    );
    let cpu: BTreeSet<MeshletPair> = reference.iter().copied().collect();
    let ties = ties(run, set, instances, view);
    let stray: Vec<&MeshletPair> = gpu
        .symmetric_difference(&cpu)
        .filter(|pair| !ties.contains(pair))
        .collect();
    assert!(
        stray.is_empty(),
        "{} of {} pairs differ off the {} ties: {stray:?}",
        stray.len(),
        cpu.len(),
        ties.len()
    );
    assert_blocks(&run.snapshot, set);
    reference
}

/// Every pair the culler's listed instances form, unculled.
fn all_pairs(run: &Run, set: &MeshletSet) -> usize {
    run.listed
        .iter()
        .zip(&set.levels)
        .map(|(objects, meshlets)| objects.len() * meshlets.len())
        .sum()
}

/// The field at `offset` with the cone test on, at most `rows` workgroup
/// rows per dispatch: parity, and both tests drop pairs.
fn field_with_backface(offset: Vec3, rows: u32) {
    let (instances, view) = (field(offset), view(offset, true));
    let Some((run, set)) = run(&instances, &view, (ROOMY, rows)) else {
        return;
    };
    assert!(
        run.listed.iter().all(|objects| !objects.is_empty()),
        "both levels list instances: {:?}",
        run.listed
    );
    let kept = assert_parity(&run, &set, &instances, &view);
    let frustum_only = MeshletView {
        backface: false,
        ..view
    };
    let unculled = meshlet_cull_reference(&set, &models(&instances), &run.listed, &frustum_only);
    assert!(kept.len() < unculled.len(), "the cone test drops pairs");
    assert!(
        unculled.len() < all_pairs(&run, &set),
        "the frustum test drops pairs"
    );
    assert_eq!(
        run.snapshot.kept as usize,
        run.snapshot.pairs.len(),
        "the output holds every kept pair"
    );
}

#[test]
fn gpu_parity_meshlet_cull_matches_the_reference() {
    field_with_backface(Vec3::ZERO, ALL_ROWS);
}

#[test]
fn gpu_parity_meshlet_cull_far_from_the_origin() {
    field_with_backface(Vec3::new(FAR_OFFSET, 0.0, -FAR_OFFSET), ALL_ROWS);
}

#[test]
fn gpu_parity_meshlet_cull_keeps_back_faces_when_both_are_drawn() {
    let (instances, view) = (field(Vec3::ZERO), view(Vec3::ZERO, false));
    let Some((run, set)) = run(&instances, &view, (ROOMY, ALL_ROWS)) else {
        return;
    };
    assert_parity(&run, &set, &instances, &view);
    let backface = MeshletView {
        backface: true,
        ..view
    };
    let culled = meshlet_cull_reference(&set, &models(&instances), &run.listed, &backface);
    assert!(
        run.snapshot.pairs.len() > culled.len(),
        "the switch turns the cone test off"
    );
}

#[test]
fn gpu_parity_meshlet_cull_leaves_the_mirrored_instance_alone() {
    let (instances, view) = (field(Vec3::ZERO), view(Vec3::ZERO, true));
    let Some((run, set)) = run(&instances, &view, (ROOMY, ALL_ROWS)) else {
        return;
    };
    assert_parity(&run, &set, &instances, &view);
    let mirrored = instances.len() as u32 - 3;
    let level = run
        .listed
        .iter()
        .position(|objects| objects.contains(&mirrored))
        .expect("the mirrored sphere is on-screen");
    let drawn = run
        .snapshot
        .pairs
        .iter()
        .filter(|pair| pair.object == mirrored)
        .count();
    assert_eq!(
        drawn,
        set.levels[level].len(),
        "every meshlet of the on-screen mirrored sphere stays"
    );
}

#[test]
fn gpu_parity_meshlet_cull_drops_the_overflow() {
    let (instances, view) = (field(Vec3::ZERO), view(Vec3::ZERO, true));
    let Some((run, set)) = run(&instances, &view, (TIGHT, ALL_ROWS)) else {
        return;
    };
    let reference = meshlet_cull_reference(&set, &models(&instances), &run.listed, &view);
    assert_eq!(
        run.snapshot.pairs.len(),
        TIGHT as usize,
        "the output fills up"
    );
    assert!(
        run.snapshot.kept as usize > TIGHT as usize,
        "more pairs were kept than fit"
    );
    let ties = ties(&run, &set, &instances, &view);
    let counted = (run.snapshot.kept as usize).abs_diff(reference.len());
    assert!(counted <= ties.len(), "every kept pair is counted");
    let cpu: BTreeSet<MeshletPair> = reference.into_iter().collect();
    assert!(
        run.snapshot
            .pairs
            .iter()
            .all(|pair| cpu.contains(pair) || ties.contains(pair)),
        "{:?}",
        run.snapshot.pairs
    );
    assert_blocks(&run.snapshot, &set);
}

#[test]
fn gpu_parity_meshlet_cull_splits_levels_into_chunks() {
    let (set, _) = sphere_meshlets();
    assert!(
        set.levels
            .iter()
            .all(|meshlets| meshlets.len() > FEW_ROWS as usize),
        "every level takes several dispatches"
    );
    field_with_backface(Vec3::ZERO, FEW_ROWS);
}
