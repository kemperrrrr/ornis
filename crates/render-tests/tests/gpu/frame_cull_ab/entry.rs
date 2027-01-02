//! The `entry` scene of the frame A/B (#385): GPU-skinned custom
//! entries over one shared sphere soup, their cluster DAG shared onto
//! each staged mesh and registered per entity, through the production
//! staging of the custom-entry meshlet draw (`stage_custom_meshes_at`,
//! `stage_entry_candidates`, and the g-buffer with the recorded entry
//! meshlets). Two arms interleave: `whole` (the meshlet culling off:
//! every entry drawn whole) and `meshlet` (the culling on: every entry
//! through its meshlets, the back-facing and off-screen clusters
//! dropped and the DAG cut drawn). The palettes are static identities,
//! so the staging refresh poses each shared DAG once and the arms
//! measure the draw, not the deformation. The `triangles` lines give
//! the drawn level-0 triangles and the entry meshlets recorded by the
//! block's last frame.
//!
//! Measured on the CI runners (medians; triangles equal in both
//! arms, recorded 256 vs 0): on ubuntu/lavapipe the meshlet arm
//! wins (gbuffer 191.7 ms vs whole 312.1 ms); on macos-latest
//! (Apple Paravirtual Metal) it loses badly (gbuffer 272.9 ms vs
//! whole 11.0 ms, cpu 52.2 ms vs 27.2 ms) — one indirect draw and
//! bind group per meshlet/entry costs far more there than the
//! whole draw's multi-draw. The scene only reports; the
//! custom-entry meshlet draw stays opt-in and off by default.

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
/// DAG holds ~140 clusters per entry.
const ENTRY_TESSELLATION: (u32, u32) = (64, 48);
/// Camera far plane (m): past the farthest grid corner.
const ENTRY_FAR: f32 = 400.0;
/// The arms: name and whether the meshlet culling is on.
const ENTRY_ARMS: [(&str, bool); 2] = [("whole", false), ("meshlet", true)];

/// GPU objects and scene state of the entry A/B.
struct EntryBench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    entries: Vec<CustomMeshEntry>,
    view_proj: glam::Mat4,
    stamps: Option<Stamps>,
    /// Triangles and recorded entry meshlets of the latest frame.
    triangles: usize,
    recorded: u32,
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
    let entry_joints: Arc<[[u32; 4]]> = joints
        .iter()
        .map(|joint| joint.map(u32::from))
        .collect::<Vec<_>>()
        .into();
    let entry_weights: Arc<[[f32; 4]]> = weights.into();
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
                joints: Arc::clone(&entry_joints),
                weights: Arc::clone(&entry_weights),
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
        sample
    }

    /// A block of [`BLOCK_FRAMES`] frames under `arm`, the warm-up (the
    /// first posing of every shared DAG) left out.
    fn block(&mut self, (_, culling): (&str, bool), series: &mut Series) {
        self.renderer.set_meshlet_culling(culling);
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
    let mut last = [(0, 0); ENTRY_ARMS.len()];
    for round in 0..ROUNDS {
        for slot in 0..ENTRY_ARMS.len() {
            // Alternate the order per round: neither end always runs first.
            let index = match round.is_multiple_of(2) {
                true => slot,
                false => ENTRY_ARMS.len() - 1 - slot,
            };
            bench.block(ENTRY_ARMS[index], &mut series[index]);
            last[index] = (bench.triangles, bench.recorded);
        }
    }
    for (&(name, ..), series) in ENTRY_ARMS.iter().zip(&series) {
        assert!(series.occlusion.is_none());
        println!("{}", report("entry", name, series));
    }
    for (&(name, ..), (triangles, recorded)) in ENTRY_ARMS.iter().zip(last) {
        println!("frame ab entry {name} triangles: camera {triangles} recorded {recorded}");
    }
    assert_entry(last);
}

/// Panics unless the whole arm drew no entry meshlets, the meshlet arm
/// recorded one per entry, and both staged the same triangles.
fn assert_entry([whole, meshlet]: [(usize, u32); ENTRY_ARMS.len()]) {
    assert_eq!(whole.1, 0, "the whole draw records no entry meshlets");
    assert_eq!(
        meshlet.1, ENTRY_COUNT as u32,
        "every entry took the meshlet path"
    );
    assert_eq!(
        whole.0, meshlet.0,
        "both arms stage the same level-0 triangles"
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
