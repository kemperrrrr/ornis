//! Headless GPU gates for the meshlet culling of the shared batch (#235,
//! stage 2a, [`MeshletCull`]).
//!
//! A two-level sphere (32 × 24 and 16 × 12) is split into meshlets, and a
//! field of instances runs through the instance culler with two LOD
//! regions and then through the meshlet kernel. The kept pairs must be the
//! CPU reference's ([`meshlet_cull_reference`]) over the same listed
//! instances — but for pairs within a rounding band of a test's threshold
//! ([`meshlet_cull_ties`]), the only ones they may differ on — each pair
//! listed once, and every meshlet's draw record must cover its own
//! triangles ([`meshlet_draws`]) with as many instances as its list holds,
//! from its list's first slot when one multi-draw draws every meshlet (a
//! device with [`MESHLET_DRAW_FEATURES`]), else from instance `0`.
//!
//! The field holds instances off-screen to every side, a mirrored one
//! (the cone test must leave it alone), a non-uniformly scaled and rotated
//! one, and both LOD levels. The matrix runs it with the cone test on and
//! off, 10⁴ m from the world origin, with the dispatches cut to a few
//! workgroup rows (each level culled in chunks of meshlets), and with the
//! culling limited to the finest level (the renderer's LOD split: the
//! coarse level is neither culled nor drawn through meshlets). Each run
//! culls two frames and checks the second: the args dispatches must reset
//! the counts the first left in the draw records.
//!
//! The two-phase Hi-Z culling (the `occlusion` module) runs the same field
//! against pyramids of a synthetic depth (a wall before the field over the
//! left of the screen, `hiz_reference_pyramid`): the early phase must defer the pairs the
//! early pyramid hides and list the rest, the late phase list the deferred
//! pairs the late pyramid (a narrower wall) does not hide — each verdict the
//! CPU reference's (`hiz_reference_sphere_occluded` on
//! `meshlet_reference_sphere`) but within a rounding band of the sphere's
//! reach — and without an early pyramid nothing is deferred.
//!
//! The DAG LOD of #385 (the `cluster_lod` module) runs the field over a
//! sphere's cluster DAG with the view's LOD scale set: the kernel must
//! keep exactly the reference's pairs, each instance drawing its LOD cut,
//! but for ties — through the hierarchy walk and through the fallback
//! testing every pair alike. The `dag_walk` module sends the walk's pairs
//! to the first Hi-Z phase and to the triangle stream: the sinks must
//! split the same cut as they split the flat test's pairs. The
//! `dag_switch` module gates the automatic choice between the walk and
//! the pair test: it must follow the listed count it reads back, and draw
//! the same cut either way.
//!
//! The pixel test (the `pixel` module) runs the field into a 16 × 12
//! target, where most meshlets cover no pixel centre: the kernel must drop
//! exactly the reference's, at the origin and 10⁴ m from it.

#![cfg(feature = "test-util")]

#[path = "meshlet_cull_parity/cluster_lod.rs"]
mod cluster_lod;
#[path = "meshlet_cull_parity/dag_switch.rs"]
mod dag_switch;
#[path = "meshlet_cull_parity/dag_walk.rs"]
mod dag_walk;
#[path = "meshlet_cull_parity/occlusion.rs"]
mod occlusion;
#[path = "meshlet_cull_parity/pixel.rs"]
mod pixel;
#[path = "meshlet_cull_parity/stream.rs"]
mod stream;

use std::collections::BTreeSet;

use glam::{Mat4, Quat, Vec3};
use ornis_assets::meshlets::MeshletSet;
use ornis_render::gpu_culling::lod::level_args_offset;
use ornis_render::gpu_culling::{Culler, LevelRanges};
use ornis_render::lod::LodSelection;
use ornis_render::mesh::sphere_soup;
use ornis_render::meshlet_cull::{
    DagWalkMode, MESHLET_DRAW_FEATURES, MESHLET_DRAW_WORDS, MeshletCull, MeshletGeometry,
    MeshletPair, MeshletSnapshot, MeshletView, meshlet_cull_reference, meshlet_cull_ties,
    meshlet_draws,
};
use ornis_render::{InstanceData, LodLevel, MaterialIdx, read_bytes_back, try_headless_device};

/// Tessellations of the two levels.
const LEVELS: [(u32, u32); 2] = [(32, 24), (16, 12)];
/// Projected size below which an instance draws the coarse level.
const LOD_SCREEN_SIZE: f32 = 0.15;
/// No cut of the device's workgroup rows per dispatch.
const ALL_ROWS: u32 = u32::MAX;
/// No level limit: every level the culler draws is culled.
const ALL_LEVELS: u32 = u32::MAX;
/// Workgroup rows per dispatch of the chunked run: fewer than either
/// level's meshlets.
const FEW_ROWS: u32 = 2;
/// Distance from the world origin of the far run (m).
const FAR_OFFSET: f32 = 1.0e4;
/// Frames of one run: the second culls into the first's draw records.
const FRAMES: usize = 2;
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
        screen: None,
        lod_scale: None,
        reverse_z: false,
    }
}

/// One run: the kernel's output and the instances the culler listed per
/// level.
struct Run {
    /// The meshlet kernel's output.
    snapshot: MeshletSnapshot,
    /// Per culled level, the `PerObject` indices the culler listed.
    listed: Vec<Vec<u32>>,
    /// Levels the culler drew (the culled ones and any past the limit).
    drawn: u32,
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

/// A device with the two-level sphere's meshlets and a two-region culler.
struct Bench {
    /// The device.
    device: wgpu::Device,
    /// Its queue.
    queue: wgpu::Queue,
    /// The meshlets.
    set: MeshletSet,
    /// The levels' index ranges.
    ranges: LevelRanges,
    /// The meshlets on the device.
    geometry: MeshletGeometry,
    /// The instance culler.
    culler: Culler,
}

impl Bench {
    /// The bench of `instances`; [`None`] (the gate skipped) without an
    /// adapter.
    fn new(instances: &[InstanceData]) -> Option<Self> {
        let Some((device, queue)) = try_headless_device() else {
            eprintln!("meshlet cull gate: no wgpu adapter — skipped");
            return None;
        };
        let (set, ranges) = sphere_meshlets();
        let geometry = MeshletGeometry::new(&device, &set).expect("the sphere splits");
        let culler = Culler::try_new_lod(&device, instances.len() as u32, 2).expect("non-empty");
        let selection = LodSelection {
            screen_sizes: [LOD_SCREEN_SIZE, 0.0, 0.0],
            hysteresis: 0.0,
        };
        culler.set_lod(selection, ranges);
        Some(Self {
            device,
            queue,
            set,
            ranges,
            geometry,
            culler,
        })
    }

    /// Compacts `instances` under `view` and stages `cull`'s culling of
    /// them; an encoder holding the compaction.
    fn stage(
        &self,
        cull: &mut MeshletCull,
        view: &MeshletView,
        instances: &[InstanceData],
    ) -> wgpu::CommandEncoder {
        let index_count = self.ranges.level(0).index_count;
        self.culler
            .compact(&self.queue, &view.view_proj, index_count, instances)
            .expect("the field fits");
        assert!(
            cull.stage(
                (&self.device, &self.queue),
                &self.culler,
                &self.geometry,
                view
            ),
            "the lists fit"
        );
        let descriptor = wgpu::CommandEncoderDescriptor::default();
        let mut encoder = self.device.create_command_encoder(&descriptor);
        self.culler.record_compact(&mut encoder);
        encoder
    }

    /// A meshlet culling of at most `rows` workgroup rows per dispatch and
    /// `levels` levels that walks a DAG's hierarchy whenever it has one
    /// ([`DagWalkMode::Walk`]: the walk's gates must not depend on the
    /// automatic choice, which the `dag_switch` module gates).
    fn cull(&self, (rows, levels): (u32, u32)) -> MeshletCull {
        let mut cull = MeshletCull::new(&self.device);
        cull.limit_rows(rows);
        cull.set_level_limit(levels);
        cull.set_dag_walk(DagWalkMode::Walk);
        cull
    }

    /// Runs [`FRAMES`] frames of `cull` over `instances` under `view`, each
    /// recorded by `record`; the last frame's output, [`None`] when a
    /// readback failed. The last frame is checked: the counts a frame
    /// left must be reset, not summed into.
    fn frames(
        &self,
        cull: &mut MeshletCull,
        (view, instances): (&MeshletView, &[InstanceData]),
        record: impl Fn(&mut MeshletCull, &mut wgpu::CommandEncoder) -> bool,
    ) -> Option<Run> {
        for _ in 0..FRAMES {
            let mut encoder = self.stage(cull, view, instances);
            assert!(record(cull, &mut encoder), "the staged frame records");
            self.queue.submit([encoder.finish()]);
        }
        let snapshot = cull.snapshot(&self.device, &self.queue)?;
        Some(Run {
            snapshot,
            listed: self.listed(cull)?,
            drawn: self.culler.drawn_levels(),
        })
    }

    /// The instances the culler listed per level `cull` culled.
    fn listed(&self, cull: &MeshletCull) -> Option<Vec<Vec<u32>>> {
        let read = |buffer: &wgpu::Buffer| {
            read_bytes_back(&self.device, &self.queue, buffer, buffer.size())
                .map(|bytes| bytemuck::pod_collect_to_vec::<u8, u32>(&bytes))
        };
        let visible = read(&self.culler.visible_indices)?;
        let args = read(&self.culler.args_buffer)?;
        let levels = cull.culled_levels();
        Some(listed(&self.culler, (&visible, &args), levels))
    }
}

/// Runs `instances` through a two-region culler and a meshlet culling of
/// at most `rows` workgroup rows per dispatch and `levels` levels, under
/// `view`; [`None`] without an adapter.
fn run(
    instances: &[InstanceData],
    view: &MeshletView,
    (rows, levels): (u32, u32),
) -> Option<(Run, MeshletSet)> {
    let bench = Bench::new(instances)?;
    let mut cull = bench.cull((rows, levels));
    let run = bench.frames(&mut cull, (view, instances), |cull, encoder| {
        cull.record((&bench.device, encoder), &bench.culler, &bench.geometry)
    })?;
    assert_eq!(
        run.snapshot.base_stride != 0,
        bench.device.features().contains(MESHLET_DRAW_FEATURES),
        "one multi-draw exactly on a device with the features"
    );
    assert_eq!(cull.culled_levels(), run.drawn.min(levels), "culled levels");
    Some((run, bench.set))
}

/// The models of `instances`, by `PerObject` index.
fn models(instances: &[InstanceData]) -> Vec<Mat4> {
    instances
        .iter()
        .map(|instance| instance.model_matrix)
        .collect()
}

/// Asserts every draw record of `snapshot` is its meshlet's template from
/// [`meshlet_draws`] but for the instance count, which is its list's
/// length, and the first instance, its list's first slot
/// (`meshlet · base_stride`).
fn assert_draws(snapshot: &MeshletSnapshot, set: &MeshletSet, drawn: usize) {
    let template = meshlet_draws(set);
    let templates: Vec<&[u32]> = template.chunks_exact(MESHLET_DRAW_WORDS).collect();
    let meshlets = set.levels[..drawn]
        .iter()
        .map(|meshlets| meshlets.end)
        .max();
    assert_eq!(
        snapshot.draws.len(),
        meshlets.unwrap_or(0) as usize,
        "one record per meshlet of the drawn levels"
    );
    for (meshlet, (record, template)) in (0..).zip(snapshot.draws.iter().zip(&templates)) {
        let listed = snapshot
            .pairs
            .iter()
            .filter(|pair| pair.meshlet == meshlet)
            .count();
        assert_eq!(record[1] as usize, listed, "meshlet {meshlet}: instances");
        let fixed = [record[0], record[2], record[3]];
        let expected = [template[0], template[2], template[3]];
        assert_eq!(fixed, expected, "meshlet {meshlet}: its own triangles");
        assert_eq!(template[4], 0, "the template starts every list at 0");
        assert_eq!(
            record[4],
            meshlet * snapshot.base_stride,
            "meshlet {meshlet}: its list's first slot"
        );
    }
}

/// The pairs of the `listed` instances within a rounding band of a
/// threshold.
fn ties(
    listed: &[Vec<u32>],
    set: &MeshletSet,
    instances: &[InstanceData],
    view: &MeshletView,
) -> BTreeSet<MeshletPair> {
    meshlet_cull_ties(set, &models(instances), listed, view)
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
    let ties = ties(&run.listed, set, instances, view);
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
    assert_draws(&run.snapshot, set, run.listed.len());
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
    let Some((run, set)) = run(&instances, &view, (rows, ALL_LEVELS)) else {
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
    let Some((run, set)) = run(&instances, &view, (ALL_ROWS, ALL_LEVELS)) else {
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
    let Some((run, set)) = run(&instances, &view, (ALL_ROWS, ALL_LEVELS)) else {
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

#[test]
fn gpu_parity_meshlet_cull_stops_at_the_level_limit() {
    let (instances, view) = (field(Vec3::ZERO), view(Vec3::ZERO, true));
    let Some((run, set)) = run(&instances, &view, (ALL_ROWS, 1)) else {
        return;
    };
    assert_eq!(run.drawn, 2, "premise: the culler draws both levels");
    assert_eq!(run.listed.len(), 1, "only the finest level is culled");
    assert!(
        !run.listed[0].is_empty(),
        "the finest level lists instances"
    );
    // One record per meshlet of the finest level, none of the coarse one.
    assert_parity(&run, &set, &instances, &view);
}
