//! The `entry` scene of the frame A/B (#385): GPU-skinned custom
//! entries over one shared sphere soup, their cluster DAG shared onto
//! each staged mesh and registered per entity, through the production
//! staging of the custom-entry meshlet draw (`stage_custom_meshes_at`,
//! `stage_entry_candidates`, and the g-buffer with the recorded entry
//! meshlets). Three arms interleave: `whole` (the meshlet culling off:
//! every entry drawn whole), `cull` (the culling on: every entry staged
//! and recorded through its clusters, then drawn whole — the culling's
//! cost without the per-meshlet draws) and `meshlet` (the culling on and
//! drawn: the back-facing and off-screen clusters dropped and the DAG cut
//! drawn). All three stage the same scene; `whole` and `cull` rasterize
//! the entries' full level-0 geometry, so `cull − whole` is the culling's
//! cost; the `meshlet` arm rasterizes only the DAG cut, so `meshlet −
//! cull` is the per-meshlet draws **net** of the rasterization they save
//! (negative where the cut is much cheaper than the whole draw, as on a
//! CPU rasterizer), not the draws' gross cost. The palettes are static
//! identities, so the staging refresh poses each shared DAG once and the
//! arms measure the draw, not the deformation. The `triangles` lines give
//! the drawn level-0 triangles and the entry culls recorded by the block's
//! last frame; the `meshlets` lines give the meshlets listed (the draws a
//! per-meshlet pass would issue) and the draws the pass **issued** — `0`
//! in the `whole` and `cull` arms, which is what says the switch took
//! effect.
//!
//! Measured on the CI runners with the three arms (the table, the six runs
//! and their spread are `docs/quality/cluster-dag-entry-metal.md`): on
//! macos-latest (Apple Paravirtual Metal) the culling costs 180.4 ms of the
//! arm's 259.0 ms extra (`cull − whole`, 0.70 ms per entry) against a net
//! 78.7 ms for 54 016 per-meshlet draws (`meshlet − cull`, 1.46 µs each —
//! the net is a lower bound of the draws' gross cost, which also carries the
//! rasterization the meshlet arm saves); on llvmpipe the culling is 76.9 ms
//! and the meshlet arm is 119.9 ms *faster* than `whole`. Seven runs spread
//! the culling's magnitude by 1.8× and its share over seventeen points
//! (66.8–84.3 %), so what repeats is the ordering (culling over the net
//! draws on that runner, the meshlet arm winning on llvmpipe), not any
//! number. The scene only reports; the custom-entry meshlet draw stays
//! opt-in and off by default.

use std::sync::Arc;
use std::time::Instant;

use ornis_animation::SkinningMode;
use ornis_assets::cluster_dag::{ClusterDag, DagAttributes, DagSkin};
use ornis_core::Entity;
use ornis_render::antialias::MotionValidity;
use ornis_render::extraction::{CustomLod, CustomMeshEntry, MeshPose, SkinInfluences};
use ornis_render::mesh_upload::custom_vertices;
use ornis_render::{FrameCulling, Renderer3D, StagedCustomMesh, custom_draw_items, sphere_soup};

use super::bench::timed_sample;
use super::report::{Sample, Series, report};
use super::scene::{grid, lit_renderer};
use super::stamps::Stamps;
use super::{BLOCK_FRAMES, ROUNDS, WARM_FRAMES};

/// Skinned custom entities of the scene.
const ENTRY_COUNT: usize = 256;
/// Sectors and stacks of the entry sphere (radius 1, scaled to the
/// grid's 0.5 by each instance): the posed gates' tessellation, whose
/// DAG holds ~210 clusters per entry (the scene reports the exact count).
const ENTRY_TESSELLATION: (u32, u32) = (64, 48);
/// Camera far plane (m): past the farthest grid corner.
const ENTRY_FAR: f32 = 400.0;
/// The arms: name, whether the meshlet culling is on, and whether the
/// g-buffer draws the kept meshlets. The `cull` arm stages and records the
/// culling, then draws each entry whole — the same geometry `whole` draws —
/// so `cull − whole` is the culling's cost; `meshlet` draws only the DAG
/// cut, so `meshlet − cull` is the per-meshlet draws net of the
/// rasterization they save.
const ENTRY_ARMS: [(&str, bool, bool); 3] = [
    ("whole", false, true),
    ("cull", true, false),
    ("meshlet", true, true),
];

/// GPU objects and scene state of the entry A/B.
struct EntryBench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    entries: Vec<CustomMeshEntry>,
    view_proj: glam::Mat4,
    stamps: Option<Stamps>,
    /// Triangles, recorded entry culls, listed entry meshlets and the
    /// per-meshlet draws actually issued in the latest frame.
    triangles: usize,
    recorded: u32,
    listed: u32,
    drawn: u32,
}

/// The scene's entries and their shared cluster DAG: one GPU-skinned
/// entry per grid instance over the shared soup, the DAG built over
/// the two-bone skin the entries stage (the posed gates' fixture
/// skinning: each vertex hard-bound to one joint), the identity
/// palette (the static pose).
fn skinned_scene() -> (Vec<CustomMeshEntry>, ClusterDag) {
    let (sectors, stacks) = ENTRY_TESSELLATION;
    let (positions, indices) = sphere_soup(1.0, sectors, stacks);
    let joints: Vec<[u16; 4]> = positions
        .iter()
        .map(|position| {
            if position[0] < 0.0 {
                [0, 0, 0, 0]
            } else {
                [1, 0, 0, 0]
            }
        })
        .collect();
    let weights: Vec<[f32; 4]> = positions.iter().map(|_| [1.0, 0.0, 0.0, 0.0]).collect();
    let dag = ClusterDag::build_with_attributes(
        &positions,
        &indices,
        &DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(DagSkin {
                joints: &joints,
                weights: &weights,
            }),
        },
    );
    let (vertices, indices) = custom_vertices(&positions, &indices).expect("valid sphere soup");
    let (vertices, indices): (Arc<[_]>, Arc<[u32]>) = (vertices.into(), indices.into());
    let entry_joints: Vec<[u32; 4]> = joints.iter().map(|joint| joint.map(u32::from)).collect();
    let palette = vec![glam::Mat4::IDENTITY.to_cols_array_2d(); 2];
    let entries = grid(ENTRY_COUNT, 1.0)
        .into_iter()
        .enumerate()
        .map(|(index, instance)| CustomMeshEntry {
            entity: Entity::new(index as u32),
            vertices: Arc::clone(&vertices),
            indices: Arc::clone(&indices),
            instance,
            motion_valid: MotionValidity::Valid,
            skinning: SkinningMode::Gpu,
            joint_palette: Some(palette.clone()),
            ik: None,
            pose: MeshPose::Bind(SkinInfluences {
                joints: entry_joints.clone(),
                weights: weights.clone(),
            }),
            morph_targets: Vec::new().into(),
            morph_stage: None,
            lod: CustomLod::Off,
        })
        .collect();
    (entries, dag)
}

impl EntryBench {
    fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let (renderer, view_proj) = lit_renderer(&device, &queue, ENTRY_FAR, false);
        renderer.set_frame_culling(FrameCulling::Off);
        // The entry staging rides the indirect batch's preparation
        // (the gates arm it the same way).
        renderer.set_indirect_draw(true);
        let (entries, dag) = skinned_scene();
        let instances: Vec<_> = entries.iter().map(|entry| entry.instance).collect();
        renderer.upload_instances(&device, &queue, &instances);
        // Share the soup's cluster DAG onto each staged mesh and
        // register it per entity: the entry culling's eligibility.
        let staged = renderer.stage_custom_meshes_at(&device, &queue, &entries, &[], 0);
        for staged_mesh in &staged {
            assert!(
                renderer.set_shared_cluster_dag(&device, &staged_mesh.mesh, &dag),
                "the entry DAG takes"
            );
            renderer.share_entry_cluster_dag(staged_mesh.entity, dag.clone());
        }
        Self {
            stamps: Stamps::new(&device, &queue),
            entries,
            device,
            queue,
            renderer,
            view_proj,
            triangles: 0,
            recorded: 0,
            listed: 0,
            drawn: 0,
        }
    }

    /// One frame: staging and candidate capture (`upload`), the batch
    /// preparation, both encodes (`cpu` with the staging), then the
    /// timed submissions. The entries' LOD is off, so no selection
    /// runs (the gates stage the same way).
    fn frame(&mut self) -> Sample {
        let (device, queue, renderer) = (&self.device, &self.queue, &self.renderer);
        let stamps = self.stamps.as_ref();
        let clock = Instant::now();
        let staged: Vec<StagedCustomMesh> =
            renderer.stage_custom_meshes_at(device, queue, &self.entries, &[], 0);
        renderer.stage_entry_candidates(&self.entries, &staged);
        let upload = clock.elapsed();
        let batch = &staged[0].mesh;
        assert!(
            renderer.prepare_indirect_batch_frame(device, queue, self.view_proj, 0, batch),
            "the compaction is armed"
        );
        let customs = custom_draw_items(&staged, 0);
        let sample = timed_sample(
            device,
            queue,
            renderer,
            stamps,
            self.view_proj,
            batch,
            &customs,
            upload,
            clock,
        );
        self.triangles = staged
            .iter()
            .map(|entry| entry.color_level().triangles() as usize)
            .sum();
        self.recorded = renderer.entry_meshlet_draws_recorded();
        self.listed = renderer.entry_meshlets_listed();
        self.drawn = renderer.entry_meshlets_drawn();
        sample
    }

    /// A block of [`BLOCK_FRAMES`] frames under `arm`, the warm-up (the
    /// first posing of every shared DAG) left out.
    fn block(&mut self, (_, culling, draws): (&str, bool, bool), series: &mut Series) {
        self.renderer.set_meshlet_culling(culling);
        self.renderer.set_entry_meshlet_draws(draws);
        for index in 0..BLOCK_FRAMES {
            let sample = self.frame();
            if index >= WARM_FRAMES {
                series.samples.push(sample);
            }
        }
    }
}

/// Runs both arms of the `entry` scene and prints their lines.
pub(super) fn run_entry(device: wgpu::Device, queue: wgpu::Queue) {
    let mut bench = EntryBench::new(device, queue);
    let mut series: [Series; ENTRY_ARMS.len()] = std::array::from_fn(|_| Series::default());
    let mut last = [(0, 0, 0, 0); ENTRY_ARMS.len()];
    for round in 0..ROUNDS {
        for slot in 0..ENTRY_ARMS.len() {
            // Rotate the arms per round, mirroring the odd rounds: no arm
            // keeps one position across rounds, and neither end always runs
            // first.
            let rotated = (slot + round) % ENTRY_ARMS.len();
            let index = match round.is_multiple_of(2) {
                true => rotated,
                false => ENTRY_ARMS.len() - 1 - rotated,
            };
            bench.block(ENTRY_ARMS[index], &mut series[index]);
            last[index] = (bench.triangles, bench.recorded, bench.listed, bench.drawn);
        }
    }
    for (&(name, ..), series) in ENTRY_ARMS.iter().zip(&series) {
        assert!(series.occlusion.is_none());
        println!("{}", report("entry", name, series));
    }
    for (&(name, ..), (triangles, recorded, listed, drawn)) in ENTRY_ARMS.iter().zip(last) {
        println!("frame ab entry {name} triangles: camera {triangles} recorded {recorded}");
        println!("frame ab entry {name} meshlets: listed {listed} drawn {drawn}");
    }
    assert_entry(last);
}

/// Panics unless only the meshlet arms record an entry per entry, both
/// list the same entry meshlets, only the `meshlet` arm draws them (the
/// switch's own gate: `listed` alone cannot tell `cull` from `meshlet`),
/// and every arm stages the same level-0 triangles.
fn assert_entry([whole, cull, meshlet]: [(usize, u32, u32, u32); ENTRY_ARMS.len()]) {
    assert_eq!(whole.1, 0, "the whole draw records no entry meshlets");
    assert_eq!(whole.2, 0, "the whole arm lists no entry meshlets");
    assert_eq!(whole.3, 0, "the whole arm draws no entry meshlets");
    assert_eq!(
        cull.1, ENTRY_COUNT as u32,
        "the cull arm recorded every entry"
    );
    assert_eq!(
        meshlet.1, ENTRY_COUNT as u32,
        "the meshlet arm recorded every entry"
    );
    assert!(cull.2 > 0, "the cull arm lists entry meshlets");
    assert_eq!(cull.2, meshlet.2, "the arms list the same meshlets");
    assert_eq!(cull.3, 0, "the cull arm draws the entries whole");
    assert_eq!(meshlet.3, meshlet.2, "the meshlet arm draws what it lists");
    assert!(
        whole.0 == cull.0 && whole.0 == meshlet.0,
        "the arms stage one scene"
    );
    assert!(whole.0 > 0, "the entries draw triangles");
}

#[test]
#[ignore = "frame A/B on a GPU; run with --release --features test-util --ignored --nocapture"]
fn frame_ab_reports_the_entry_meshlet_draw() {
    let Some((device, queue)) = super::bench_headless("entry") else {
        return;
    };
    run_entry(device, queue);
}
