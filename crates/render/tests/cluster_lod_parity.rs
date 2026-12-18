//! Headless GPU gates for the cluster LOD selection (#385,
//! [`ClusterLodSelect`]) and the walk of the DAG's hierarchy
//! ([`ClusterDagWalk`]).
//!
//! A UV sphere is built into a cluster DAG, and a field of instances —
//! moved, rotated and scaled uniformly by different factors — is seen
//! from eyes at several distances, so the cuts run from level 0 to the
//! roots. For every pair of a cluster and an instance the kernel's verdict
//! must be the CPU reference's (`ClusterDag::select` with the eye carried
//! into the instance's object space) — but for clusters whose own or
//! parent error lies within a rounding band of the threshold or within
//! the kernel's lean toward keeping, the only ones they may differ on. The LOD records sit behind a prefix of
//! poisoned records (`NaN`), which the kernel must skip through
//! `first_cluster`. The matrix runs the field at the world origin and
//! 10⁴ m from it.
//!
//! The walk must draw the selection's pairs — but for the same rounding
//! band, the two kernels being separate shader modules — while testing
//! fewer nodes than the selection tests pairs once the eyes recede, and
//! at least the nodes the CPU walk (`ClusterDag::walk`) tests (the GPU
//! node test leans toward keeping).

#![cfg(feature = "test-util")]

use std::collections::BTreeSet;

use glam::{Mat4, Quat, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, DagView, GPU_LOD_WORDS, LodSphere};
use ornis_gpu_cluster_lod::KEEP_BAND;
use ornis_render::cluster_lod::{
    ClusterDagWalk, ClusterLodParams, ClusterLodSelect, DagWalkInput, cluster_lod_output_bytes,
};
use ornis_render::mesh::sphere_soup;
use ornis_render::{PerObjectGpu, read_bytes_back, try_headless_device};

/// Pixels one unit covers at distance one (a 60° view 1080 pixels tall).
const PIXELS_PER_UNIT: f32 = 935.3;
/// The largest error a drawn cluster may show, in pixels.
const THRESHOLD: f32 = 1.0;
/// Poisoned records before the mesh's in the LOD buffer.
const PREFIX: u32 = 3;
/// Distances of the eyes from the field's centre.
const DISTANCES: [f32; 5] = [2.0, 8.0, 40.0, 200.0, 1000.0];
/// The world offset of the far run.
const FAR_OFFSET: f32 = 1.0e4;
/// Relative rounding band of a verdict around the threshold.
const RELATIVE_BAND: f32 = 1.0e-4;
/// Rounding band per unit of world coordinate magnitude (a few `f32`
/// ulps of the eye and the translation).
const MAGNITUDE_BAND: f32 = 1.0e-6;

/// The instances of the field around `origin`: uniform scales, rotations
/// and offsets.
fn field(origin: Vec3) -> Vec<Mat4> {
    let placements = [
        (1.0, 0.0, Vec3::ZERO),
        (0.5, 0.7, Vec3::new(3.0, 0.0, 0.0)),
        (3.0, -1.9, Vec3::new(-6.0, 1.0, 2.0)),
        (1.5, 2.5, Vec3::new(0.0, -4.0, -9.0)),
        (0.25, 1.1, Vec3::new(1.0, 1.0, 12.0)),
    ];
    placements
        .iter()
        .map(|&(scale, angle, offset)| {
            let rotation = Quat::from_axis_angle(Vec3::new(1.0, 2.0, -0.5).normalize(), angle);
            Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, origin + offset)
        })
        .collect()
}

/// The eyes of the run around `origin`, one per [`DISTANCES`] entry.
fn eyes(origin: Vec3) -> Vec<Vec3> {
    let direction = Vec3::new(0.3, 0.4, 1.0).normalize();
    DISTANCES
        .iter()
        .map(|&distance| origin + direction * distance)
        .collect()
}

/// The DAG of the test sphere.
fn dag() -> ClusterDag {
    let (positions, indices) = sphere_soup(1.0, 96, 64);
    ClusterDag::build(&positions, &indices)
}

/// The CPU view of `model` seen from the world `eye`.
fn object_view(model: Mat4, eye: Vec3) -> DagView {
    DagView {
        eye: model.inverse().transform_point3(eye).to_array(),
        pixels_per_unit: PIXELS_PER_UNIT,
        threshold: THRESHOLD,
    }
}

/// Whether the error of `sphere` lies within the rounding band of the
/// threshold seen through `view`, or within the kernel's lean toward
/// keeping ([`KEEP_BAND`] of every term its margin sums: the reach, the
/// length, the radius, and per axis the model's terms and the eye and
/// translation, at most `magnitude` object units).
fn near_threshold(view: &DagView, sphere: &LodSphere, magnitude: f32) -> bool {
    /// Axes a margin sums the terms of.
    const AXES: f32 = 3.0;
    if sphere.error <= 0.0 || sphere.error.is_infinite() {
        return false;
    }
    let center = Vec3::from(sphere.center);
    let length = (center - Vec3::from(view.eye)).length();
    let distance = length - sphere.radius;
    let reach = sphere.error * view.pixels_per_unit / view.threshold;
    let terms = reach + length + sphere.radius + AXES * (center.length() + magnitude);
    let slack = MAGNITUDE_BAND * magnitude + KEEP_BAND * terms;
    (distance - reach).abs() <= slack + RELATIVE_BAND * (distance.abs() + reach)
}

/// The headless device and the pipelines on it.
struct Gpu {
    /// The device.
    device: wgpu::Device,
    /// Its queue.
    queue: wgpu::Queue,
    /// The selection under test.
    select: ClusterLodSelect,
    /// The walk under test.
    walk: ClusterDagWalk,
}

/// The device of a gate, `None` without an adapter.
fn gpu() -> Option<Gpu> {
    let (device, queue) = try_headless_device()?;
    let select = ClusterLodSelect::new(&device);
    let walk = ClusterDagWalk::new(&device);
    Some(Gpu {
        device,
        queue,
        select,
        walk,
    })
}

/// A storage buffer of `contents` on `device`.
fn storage(device: &wgpu::Device, label: &str, contents: &[u8]) -> wgpu::Buffer {
    wgpu::util::DeviceExt::create_buffer_init(
        device,
        &wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents,
            usage: wgpu::BufferUsages::STORAGE,
        },
    )
}

/// What both kernels read: the instances of `models`, the LOD records of
/// `dag` behind [`PREFIX`] poisoned ones, and its hierarchy.
struct Scene {
    /// The `PerObject` records, the model first and the rest zeroed (the
    /// kernels read the model alone).
    objects: wgpu::Buffer,
    /// The LOD records.
    lods: wgpu::Buffer,
    /// The hierarchy's node records.
    nodes: wgpu::Buffer,
    /// The hierarchy's tree.
    tree: wgpu::Buffer,
    /// Its nodes per depth.
    widths: Vec<u32>,
    /// The dispatch record of the view from the world-space eye (set per
    /// eye).
    params: ClusterLodParams,
}

impl Scene {
    /// The scene of `dag` and `models` on `device`, seen from the origin.
    fn new(device: &wgpu::Device, dag: &ClusterDag, models: &[Mat4]) -> Self {
        let words = std::mem::size_of::<PerObjectGpu>() / std::mem::size_of::<f32>();
        let records: Vec<f32> = models
            .iter()
            .flat_map(|model| {
                let mut record = vec![0.0; words];
                record[..16].copy_from_slice(&model.to_cols_array());
                record
            })
            .collect();
        let mut lods = vec![f32::NAN; PREFIX as usize * GPU_LOD_WORDS];
        lods.extend(dag.gpu_lods());
        let bvh = dag.gpu_bvh();
        Self {
            objects: storage(device, "objects", bytemuck::cast_slice(&records)),
            lods: storage(device, "lods", bytemuck::cast_slice(&lods)),
            nodes: storage(device, "nodes", bytemuck::cast_slice(&bvh.nodes)),
            tree: storage(device, "tree", bytemuck::cast_slice(&bvh.tree)),
            widths: bvh.widths,
            params: ClusterLodParams {
                eye: [0.0; 4],
                lod_scale: PIXELS_PER_UNIT / THRESHOLD,
                first_cluster: PREFIX,
                clusters: dag.lods().len() as u32,
                instances: models.len() as u32,
            },
        }
    }

    /// This scene seen from `eye`.
    fn seen_from(mut self, eye: Vec3) -> Self {
        self.params.eye = eye.extend(0.0).to_array();
        self
    }
}

/// Per instance, the clusters a dense map of `scene`'s pairs draws.
fn cuts(scene: &Scene, words: &[u32]) -> Vec<BTreeSet<u32>> {
    let clusters = scene.params.clusters;
    let cut = |row: &[u32]| -> BTreeSet<u32> {
        (0..clusters).filter(|&c| row[c as usize] == 1).collect()
    };
    words.chunks_exact(clusters as usize).map(cut).collect()
}

/// The selection's verdicts on `scene`: per instance, the clusters it
/// draws. `None` when the readback fails.
fn gpu_cuts(gpu: &Gpu, scene: &Scene) -> Option<Vec<BTreeSet<u32>>> {
    let Gpu {
        device,
        queue,
        select,
        ..
    } = gpu;
    let params = &scene.params;
    let mut encoder = device.create_command_encoder(&Default::default());
    let out = select
        .record(device, &mut encoder, (&scene.objects, &scene.lods), params)
        .expect("the field fits the device");
    queue.submit(std::iter::once(encoder.finish()));
    let bytes = read_bytes_back(device, queue, &out, cluster_lod_output_bytes(params))?;
    Some(cuts(scene, bytemuck::cast_slice(&bytes)))
}

/// The walk's verdicts on `scene` and the nodes it tested (all instances
/// together). `None` when a readback fails.
fn walk_cuts(gpu: &Gpu, scene: &Scene) -> Option<(Vec<BTreeSet<u32>>, u32)> {
    let Gpu {
        device,
        queue,
        walk,
        ..
    } = gpu;
    let params = &scene.params;
    let input = DagWalkInput {
        objects: &scene.objects,
        lods: &scene.lods,
        nodes: &scene.nodes,
        tree: &scene.tree,
        widths: &scene.widths,
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    let out = walk
        .record(device, &mut encoder, input, params)
        .expect("the walk fits the device");
    queue.submit(std::iter::once(encoder.finish()));
    let bytes = read_bytes_back(device, queue, &out.drawn, cluster_lod_output_bytes(params))?;
    let counts = read_bytes_back(device, queue, &out.counts, out.counts.size())?;
    let counts: &[u32] = bytemuck::cast_slice(&counts);
    let tested = counts[..scene.widths.len()].iter().sum();
    Some((cuts(scene, bytemuck::cast_slice(&bytes)), tested))
}

/// Checks the cuts `drawn` of `models` seen from `eye` against the CPU
/// reference: every difference near the threshold. Returns the
/// differences.
fn check_cuts(dag: &ClusterDag, models: &[Mat4], eye: Vec3, drawn: &[BTreeSet<u32>]) -> usize {
    let mut ties = 0;
    for (instance, (model, drawn)) in models.iter().zip(drawn).enumerate() {
        let view = object_view(*model, eye);
        let (scale, _, translation) = model.to_scale_rotation_translation();
        let magnitude = eye.abs().max_element() + translation.abs().max_element() + 1.0;
        let magnitude = magnitude / scale.x;
        let expected: BTreeSet<u32> = dag.select(&view).into_iter().collect();
        for cluster in expected.symmetric_difference(drawn) {
            let lod = &dag.lods()[*cluster as usize];
            assert!(
                near_threshold(&view, &lod.own, magnitude)
                    || near_threshold(&view, &lod.parent, magnitude),
                "instance {instance}, eye {eye}: cluster {cluster} off the reference ({lod:?})"
            );
            ties += 1;
        }
    }
    ties
}

/// The nodes the CPU walk (`ClusterDag::walk`) tests for `models` seen
/// from `eye`; the GPU walk leans toward keeping a node, so it tests at
/// least these.
fn cpu_walk_nodes(dag: &ClusterDag, models: &[Mat4], eye: Vec3) -> u32 {
    let nodes = |model: &Mat4| dag.walk(&object_view(*model, eye)).nodes as u32;
    models.iter().map(nodes).sum()
}

/// Runs the field around `origin` from every eye and checks each pair of
/// both kernels against the reference, and the walk against the
/// selection. Returns the distinct cuts seen, or `None` without a device.
fn check_field(origin: Vec3) -> Option<usize> {
    let gpu = gpu()?;
    let dag = dag();
    let models = field(origin);
    let mut scene = Scene::new(&gpu.device, &dag, &models);
    let mut cuts = BTreeSet::new();
    let (mut ties, mut apart, mut tested) = (0_usize, 0_usize, Vec::new());
    for eye in eyes(origin) {
        scene = scene.seen_from(eye);
        let drawn = gpu_cuts(&gpu, &scene)?;
        let (walked, nodes) = walk_cuts(&gpu, &scene)?;
        ties += check_cuts(&dag, &models, eye, &drawn);
        check_cuts(&dag, &models, eye, &walked);
        let both = drawn.iter().zip(&walked);
        apart += both
            .map(|(a, b)| a.symmetric_difference(b).count())
            .sum::<usize>();
        cuts.extend(
            drawn
                .iter()
                .map(|cut| cut.iter().copied().collect::<Vec<_>>()),
        );
        let floor = cpu_walk_nodes(&dag, &models, eye);
        assert!(
            nodes >= floor,
            "eye {eye}: the GPU walk tests {nodes} nodes, the CPU {floor}"
        );
        tested.push(nodes);
    }
    let pairs = DISTANCES.len() * models.len() * dag.lods().len();
    assert!(ties * 100 <= pairs, "{ties} ties of {pairs} pairs");
    assert!(
        apart * 1000 <= pairs,
        "the walk and the selection part on {apart} pairs"
    );
    // The farthest eye leaves the fine levels at their top nodes.
    let flat = (models.len() * dag.lods().len()) as u32;
    let farthest = tested.last().copied().unwrap_or(flat);
    assert!(
        farthest * 4 < flat,
        "the walk tests {tested:?} nodes, the selection {flat} pairs"
    );
    Some(cuts.len())
}

#[test]
fn gpu_parity_cluster_lod_matches_the_reference() {
    let Some(cuts) = check_field(Vec3::ZERO) else {
        return;
    };
    // The eyes and scales spread the cuts over the DAG.
    assert!(cuts >= DISTANCES.len(), "{cuts} distinct cuts");
}

#[test]
fn gpu_parity_cluster_lod_far_from_the_origin() {
    let origin = Vec3::new(FAR_OFFSET, 0.0, -FAR_OFFSET);
    let Some(cuts) = check_field(origin) else {
        return;
    };
    assert!(cuts >= DISTANCES.len(), "{cuts} distinct cuts");
}

/// An eye just off the surface draws level-0 clusters before it, a far
/// one only the roots: the cut spans the DAG, for the selection and the
/// walk alike.
#[test]
fn gpu_parity_cluster_lod_spans_level_zero_to_the_roots() {
    let Some(gpu) = gpu() else {
        return;
    };
    let dag = dag();
    assert!(dag.level(1).is_some(), "the sphere simplifies");
    let model = [Mat4::IDENTITY];
    let near_eye = Vec3::new(0.0, 0.0, 1.05);
    let scene = Scene::new(&gpu.device, &dag, &model).seen_from(near_eye);
    let near = gpu_cuts(&gpu, &scene).expect("a readback");
    let (near_walk, _) = walk_cuts(&gpu, &scene).expect("a readback");
    let leaves: BTreeSet<u32> = dag.level(0).expect("level 0").collect();
    assert!(
        near[0].intersection(&leaves).next().is_some(),
        "{:?}",
        near[0]
    );
    // Near the eye the cut is dense with ties: the walk must agree with the
    // reference, not bit for bit with the selection.
    check_cuts(&dag, &model, near_eye, &near_walk);
    assert!(near_walk[0].intersection(&leaves).next().is_some());
    let far_eye = Vec3::new(0.0, 0.0, 1.0e6);
    let scene = scene.seen_from(far_eye);
    let far = gpu_cuts(&gpu, &scene).expect("a readback");
    let (far_walk, tested) = walk_cuts(&gpu, &scene).expect("a readback");
    let roots: BTreeSet<u32> = (0..dag.lods().len() as u32)
        .filter(|&c| dag.lods()[c as usize].parent.error.is_infinite())
        .collect();
    assert_eq!(far[0], roots);
    assert_eq!(far_walk, far);
    assert!(near[0].len() > far[0].len());
    // From afar the walk stops at the top of every level but the roots'.
    let nodes = dag.bvh().nodes.len() as u32;
    assert!(tested < nodes, "{tested} of {nodes} nodes tested");
    let cpu = dag.walk(&object_view(Mat4::IDENTITY, far_eye));
    assert_eq!(
        far_walk[0],
        cpu.clusters.into_iter().collect::<BTreeSet<u32>>()
    );
    assert_eq!(
        tested as usize, cpu.nodes,
        "nothing lies near the threshold from afar"
    );
}
