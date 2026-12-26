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
//!   pixel, instead of drawing a guessed cut;
//! * the production arming ([`Renderer3D::arm_sphere_meshlet_culling`])
//!   through the public host prepare draws meshlets on a plain sphere,
//!   and a rebuilt shared sphere rebinds its DAG instead of falling
//!   back to the instance draw for good.

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;

use super::indirect_draw_gpu::offscreen_frame;
use super::meshlet_draw_gpu::{
    EYE, FIELD_LOD, TARGET, TESSELLATION, camera_vp, field, lit_renderer, renderer, sphere_batch,
};
use super::{InstanceData, MeshletDrawStatus, Renderer3D, test_util};
use crate::gpu_culling::LevelRanges;
use crate::mesh::{Mesh, create_sphere, create_sphere_lods, sphere_lod_chain, sphere_soup};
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

/// One host frame of `instances` over `mesh` through `renderer`: the
/// records uploaded, the batch staged and prepared through the public
/// one-shot [`Renderer3D::prepare_indirect_batch_frame`] — the step a
/// host outside the ECS present systems (the shell viewport) runs per
/// frame — then the g-buffer recorded.
fn host_frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
    view_proj: Mat4,
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    assert!(
        renderer.prepare_indirect_batch_frame(device, queue, view_proj, instances.len(), mesh),
        "the host prepare arms the indirect batch"
    );
    let count = instances.len() as u32;
    offscreen_frame(device, queue, renderer, |encoder, g| {
        renderer.render_gbuffer_with_custom(device, encoder, g, mesh, count, &[]);
    })
}

/// The shell viewport's host path: a plain single-level sphere armed
/// through [`Renderer3D::arm_sphere_meshlet_culling`] draws its kept
/// meshlets when each frame is prepared through the public one-shot.
/// Without that prepare step the armed batch never becomes ready and
/// the status stays `Off` — the DAG upload alone draws nothing.
#[test]
fn armed_sphere_host_path_draws_meshlets() {
    let name = "armed_sphere_host_path_draws_meshlets";
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED ({name}): no wgpu adapter");
        return;
    };
    let mesh = create_sphere(&device, 1.0, TESSELLATION.0, TESSELLATION.1);
    let renderer = lit_renderer(&device, &queue);
    assert!(
        renderer.arm_sphere_meshlet_culling(
            &device,
            &mesh,
            1.0,
            TESSELLATION.0,
            TESSELLATION.1,
        ),
        "the sphere DAG takes"
    );
    let instances = field();
    for index in 0..FRAMES {
        let pixels = host_frame((&device, &queue), &renderer, (&mesh, &instances), camera_vp());
        assert_eq!(
            renderer.meshlet_draw_status(),
            MeshletDrawStatus::Drawn,
            "frame {index}"
        );
        assert!(
            pixels.iter().any(|&channel| channel > 0),
            "frame {index} renders"
        );
    }
}

/// A rebuilt shared sphere keeps the meshlet draw: `RenderMesh`
/// recreates the batch mesh at new tessellation under an armed
/// culling, and until the DAG is rebound to the live mesh every frame
/// falls back (`MeshletDrawStatus::OtherMesh`). The present path's
/// rebind — culling on, the shared meshlets not this mesh's — re-arms
/// the DAG under the live mesh's params and the meshlets draw again,
/// also back at the original tessellation's mesh.
#[test]
fn armed_sphere_rebinds_after_mesh_rebuild() {
    let name = "armed_sphere_rebinds_after_mesh_rebuild";
    let Some((device, queue)) = test_util::try_device() else {
        eprintln!("SKIPPED ({name}): no wgpu adapter");
        return;
    };
    let gpu = (&device, &queue);
    let renderer = lit_renderer(&device, &queue);
    let instances = field();
    let first = create_sphere_lods(&device, 1.0, &sphere_lod_chain(TESSELLATION));
    assert!(
        renderer.arm_sphere_meshlet_culling(
            &device,
            &first,
            1.0,
            TESSELLATION.0,
            TESSELLATION.1,
        ),
        "the sphere DAG takes"
    );
    host_frame(gpu, &renderer, (&first, &instances), camera_vp());
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the armed mesh draws meshlets"
    );

    // `RenderPresent`'s rebind condition, before the rebuild: the
    // shared meshlets are this mesh's, so nothing is re-armed.
    assert!(renderer.meshlet_culling_enabled());
    assert!(renderer.shared_meshlets_match(&first));

    // The rebuild at new tessellation, not yet rebound.
    let rebuilt = create_sphere_lods(&device, 1.0, &sphere_lod_chain((32, 24)));
    assert!(!renderer.shared_meshlets_match(&rebuilt));
    host_frame(gpu, &renderer, (&rebuilt, &instances), camera_vp());
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::OtherMesh,
        "an unrebound rebuild keeps the instance draw"
    );

    // The rebind RenderPresent now runs before preparing the batch.
    assert!(renderer.arm_sphere_meshlet_culling(&device, &rebuilt, 1.0, 32, 24));
    assert!(renderer.shared_meshlets_match(&rebuilt));
    host_frame(gpu, &renderer, (&rebuilt, &instances), camera_vp());
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the rebound mesh draws meshlets again"
    );
}
