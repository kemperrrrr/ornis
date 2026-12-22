//! Headless gates of the cluster DAG's meshlet draw in the g-buffer pass
//! (#385, [`Renderer3D::set_shared_cluster_dag`]).
//!
//! The meshlet draw's batch (`meshlet_draw_gpu`: the three-level LOD
//! sphere on the armed GPU compaction) with the DAG of its finest level
//! uploaded as its meshlets:
//!
//! * under the perspective camera every frame is drawn through the
//!   meshlets ([`MeshletDrawStatus::Drawn`]), and the LOD cut keeps far
//!   fewer pairs than the same clusters uploaded without their LOD
//!   records, which draws every DAG level over each other;
//! * under an orthographic camera there is no LOD scale: the frame keeps
//!   the instance draw ([`MeshletDrawStatus::NoLodScale`]), pixel for
//!   pixel, instead of drawing a guessed cut.

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;

use super::indirect_draw_gpu::offscreen_frame;
use super::meshlet_draw_gpu::{
    EYE, FIELD_LOD, TARGET, TESSELLATION, camera_vp, field, renderer, sphere_batch,
};
use super::{InstanceData, MeshletDrawStatus, Renderer3D, test_util};
use crate::gpu_culling::LevelRanges;
use crate::mesh::{Mesh, sphere_soup};
use crate::meshlet_cull::cluster_dag_meshlets;

/// Frames of a run: the third reads the first readback back.
const FRAMES: usize = 4;

/// A device and the meshlet draw's batch on it.
struct DagBench {
    /// The device.
    device: wgpu::Device,
    /// Its queue.
    queue: wgpu::Queue,
    /// The batch mesh: the three-level sphere.
    mesh: Mesh,
    /// Its meshlets.
    set: MeshletSet,
}

impl DagBench {
    /// The bench on the test device; [`None`] (gate `name` skipped)
    /// without an adapter.
    fn new(name: &str) -> Option<Self> {
        let Some((device, queue)) = test_util::try_device() else {
            eprintln!("SKIPPED ({name}): no wgpu adapter");
            return None;
        };
        let (mesh, set) = sphere_batch(&device);
        Some(Self {
            device,
            queue,
            mesh,
            set,
        })
    }

    /// The meshlet renderer of the batch's own meshlets, culling `on` or
    /// off.
    fn renderer(&self, on: bool) -> Renderer3D {
        renderer(
            (&self.device, &self.queue),
            FIELD_LOD,
            (&self.mesh, &self.set, on),
        )
    }
}

/// The DAG of the batch sphere's finest level, whose vertices the batch
/// mesh holds from vertex `0`.
fn finest_dag() -> ClusterDag {
    let (positions, indices) = sphere_soup(1.0, TESSELLATION.0, TESSELLATION.1);
    ClusterDag::build(&positions, &indices)
}

/// One frame of `instances` over the batch `mesh` through `renderer`,
/// culled under `view_proj`.
pub(super) fn frame_under(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
    view_proj: Mat4,
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    renderer.stage_batch_inputs(view_proj, instances.len());
    renderer.prepare_indirect_batch(device, queue, LevelRanges::of(mesh));
    assert!(renderer.indirect_batch_ready(), "the compaction is armed");
    let count = instances.len() as u32;
    offscreen_frame(device, queue, renderer, |encoder, g| {
        renderer.render_gbuffer_with_custom(device, encoder, g, mesh, count, &[]);
    })
}

/// The pairs the last of [`FRAMES`] frames of the field kept through
/// `culled` under the perspective camera, each frame asserted drawn
/// through the meshlets.
fn kept_pairs(gpu: (&wgpu::Device, &wgpu::Queue), culled: &Renderer3D, mesh: &Mesh) -> u32 {
    let instances = field();
    for index in 0..FRAMES {
        let pixels = frame_under(gpu, culled, (mesh, &instances), camera_vp());
        let status = culled.meshlet_draw_status();
        assert_eq!(status, MeshletDrawStatus::Drawn, "frame {index}");
        assert!(
            pixels.iter().any(|&channel| channel > 0),
            "frame {index} renders"
        );
    }
    culled.meshlet_stats().expect("a readback completed").kept
}

#[test]
fn meshlet_draw_culls_the_cluster_dag_lod_cut() {
    let Some(bench) = DagBench::new("meshlet_draw_culls_the_cluster_dag_lod_cut") else {
        return;
    };
    let (gpu, mesh) = ((&bench.device, &bench.queue), &bench.mesh);
    let dag = finest_dag();
    let lod = bench.renderer(true);
    assert!(
        lod.set_shared_cluster_dag(&bench.device, mesh, &dag),
        "the DAG takes"
    );
    let cut = kept_pairs(gpu, &lod, mesh);
    let empty = ClusterDag::build(&[], &[]);
    assert!(
        !lod.set_shared_cluster_dag(&bench.device, mesh, &empty),
        "an empty DAG is refused"
    );
    assert_eq!(
        kept_pairs(gpu, &lod, mesh),
        cut,
        "a refused upload keeps the DAG shared"
    );
    let every_level = bench.renderer(true);
    let clusters = cluster_dag_meshlets(&dag, mesh.lods.len()).expect("the clusters fit");
    assert!(
        every_level.set_shared_meshlets(&bench.device, mesh, &clusters),
        "the clusters take as plain meshlets"
    );
    let all = kept_pairs(gpu, &every_level, mesh);
    assert!(
        cut > 0 && cut * 2 < all,
        "the cut keeps far fewer pairs than every DAG level: {cut} of {all}"
    );
}

#[test]
fn meshlet_draw_keeps_the_instance_draw_of_a_dag_without_lod_scale() {
    let name = "meshlet_draw_keeps_the_instance_draw_of_a_dag_without_lod_scale";
    let Some(bench) = DagBench::new(name) else {
        return;
    };
    let (gpu, mesh) = ((&bench.device, &bench.queue), &bench.mesh);
    let look = glam::camera::rh::view::look_at_mat4(Vec3::from(EYE), Vec3::from(TARGET), Vec3::Y);
    let ortho = glam::camera::rh::proj::directx::orthographic(-8.0, 8.0, -4.5, 4.5, 0.1, 100.0);
    let view_proj = ortho * look;
    let instances = field();
    let unculled = bench.renderer(false);
    unculled.set_camera(&bench.queue, &view_proj.to_cols_array_2d(), EYE);
    let reference = frame_under(gpu, &unculled, (mesh, &instances), view_proj);
    assert!(
        reference.iter().any(|&channel| channel > 0),
        "the field renders"
    );
    let culled = bench.renderer(true);
    culled.set_camera(&bench.queue, &view_proj.to_cols_array_2d(), EYE);
    let dag = finest_dag();
    assert!(
        culled.set_shared_cluster_dag(&bench.device, mesh, &dag),
        "the DAG takes"
    );
    for index in 0..FRAMES {
        let pixels = frame_under(gpu, &culled, (mesh, &instances), view_proj);
        let status = culled.meshlet_draw_status();
        assert_eq!(status, MeshletDrawStatus::NoLodScale, "frame {index}");
        assert!(pixels == reference, "frame {index}: the instance draw");
    }
}
