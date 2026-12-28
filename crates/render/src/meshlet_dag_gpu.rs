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
use ornis_assets::cluster_dag::{
    ClusterDag, DagView, ResidencyPlan, ResidencyTracker, demand, payload_bytes,
    total_payload_bytes,
};
use ornis_assets::meshlets::MeshletSet;

use super::indirect_draw_gpu::offscreen_frame;
use super::meshlet_draw_gpu::{
    EYE, FIELD_LOD, TARGET, TESSELLATION, camera_vp, field, lit_renderer, renderer, sphere_batch,
};
use super::{InstanceData, MeshletDrawStatus, Renderer3D, test_util};

use crate::mesh::{
    Mesh, create_sphere, create_sphere_lods, sphere_cluster_dag, sphere_lod_chain, sphere_soup,
};
use crate::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, cluster_dag_meshlets, meshlet_indices, meshlet_lod_scale,
};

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

/// The test device, or `None` (gate `name` skipped) without an adapter.
pub(super) fn bench_device(name: &str) -> Option<(wgpu::Device, wgpu::Queue)> {
    test_util::try_device().or_else(|| {
        eprintln!("SKIPPED ({name}): no wgpu adapter");
        None
    })
}

impl DagBench {
    /// The bench on the test device; [`None`] (gate `name` skipped)
    /// without an adapter.
    fn new(name: &str) -> Option<Self> {
        let (device, queue) = bench_device(name)?;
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
/// culled under `view_proj`: the records uploaded, the batch staged
/// and prepared through the public one-shot
/// [`Renderer3D::prepare_indirect_batch_frame`] — the step a host
/// outside the ECS present systems (the shell viewport) runs per
/// frame.
pub(super) fn frame_under(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    (mesh, instances): (&Mesh, &[InstanceData]),
    view_proj: Mat4,
) -> Vec<u8> {
    renderer.upload_instances(device, queue, instances);
    assert!(
        renderer.prepare_indirect_batch_frame(device, queue, view_proj, instances.len(), mesh),
        "the compaction is armed"
    );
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

/// The shell viewport's host path: a plain single-level sphere armed
/// through [`Renderer3D::arm_sphere_meshlet_culling`] draws its kept
/// meshlets when each frame is prepared through the public one-shot.
/// Without that prepare step the armed batch never becomes ready and
/// the status stays `Off` — the DAG upload alone draws nothing.
#[test]
fn armed_sphere_host_path_draws_meshlets() {
    let name = "armed_sphere_host_path_draws_meshlets";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let mesh = create_sphere(&device, 1.0, TESSELLATION.0, TESSELLATION.1);
    let renderer = lit_renderer(&device, &queue);
    assert!(
        renderer.arm_sphere_meshlet_culling(&device, &mesh, 1.0, TESSELLATION.0, TESSELLATION.1,),
        "the sphere DAG takes"
    );
    let instances = field();
    for index in 0..FRAMES {
        let pixels = frame_under(
            (&device, &queue),
            &renderer,
            (&mesh, &instances),
            camera_vp(),
        );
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
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
    let renderer = lit_renderer(&device, &queue);
    let instances = field();
    let first = create_sphere_lods(&device, 1.0, &sphere_lod_chain(TESSELLATION));
    assert!(
        renderer.arm_sphere_meshlet_culling(&device, &first, 1.0, TESSELLATION.0, TESSELLATION.1,),
        "the sphere DAG takes"
    );
    frame_under(gpu, &renderer, (&first, &instances), camera_vp());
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
    frame_under(gpu, &renderer, (&rebuilt, &instances), camera_vp());
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::OtherMesh,
        "an unrebound rebuild keeps the instance draw"
    );

    // The rebind RenderPresent now runs before preparing the batch.
    assert!(renderer.arm_sphere_meshlet_culling(&device, &rebuilt, 1.0, 32, 24));
    assert!(renderer.shared_meshlets_match(&rebuilt));
    frame_under(gpu, &renderer, (&rebuilt, &instances), camera_vp());
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the rebound mesh draws meshlets again"
    );
}

/// Height of the gates' offscreen frame in pixels (320 × 180).
const FRAME_HEIGHT: u32 = 180;

/// The gates' perspective view-projection from `eye` (the
/// [`camera_vp`] framing at another eye).
pub(super) fn camera_vp_at(eye: Vec3) -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::from(TARGET), Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(55.0f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
    proj * view
}

/// Pixels one object unit covers at distance one for `view_proj` at the
/// gates' threshold: the value a [`DagView`] carries.
pub(super) fn pixels_per_unit(view_proj: Mat4) -> f32 {
    meshlet_lod_scale(view_proj, FRAME_HEIGHT, CLUSTER_LOD_THRESHOLD)
        .expect("a perspective view has a lod scale")
        * CLUSTER_LOD_THRESHOLD
}

/// One [`DagView`] per instance for the world-space `eye`: the eye in
/// each instance's object space (the instances are uniformly scaled,
/// as `DagView` assumes).
pub(super) fn demand_views(
    instances: &[InstanceData],
    eye: Vec3,
    pixels_per_unit: f32,
) -> Vec<DagView> {
    instances
        .iter()
        .map(|instance| {
            let object_eye = (instance.model_matrix.inverse() * eye.extend(1.0)).truncate();
            DagView {
                eye: object_eye.to_array(),
                pixels_per_unit,
                threshold: CLUSTER_LOD_THRESHOLD,
            }
        })
        .collect()
}

/// The paged gate's fixture: the references and bands its steps need.
struct PagedGate<'a> {
    /// The test device.
    device: &'a wgpu::Device,
    /// The queue loads write through.
    queue: &'a wgpu::Queue,
    /// The batch mesh (the three-level sphere).
    mesh: &'a Mesh,
    /// The DAG under test.
    dag: &'a ClusterDag,
    /// The DAG's flattened index stream.
    flat: &'a [u32],
    /// The field instances the demand views are built for.
    instances: &'a [InstanceData],
    /// The near band the phases stream.
    demanded_near: &'a [u32],
    /// The close band (the budget's band).
    demanded_close: &'a [u32],
    /// The far band.
    demanded_far: &'a [u32],
    /// The near phase's view-projection.
    vp_near: Mat4,
    /// The far phase's view-projection.
    vp_far: Mat4,
    /// The near eye (the reload phase's camera).
    eye_near: Vec3,
    /// The DAG's cluster count (its `lods` are crate-private).
    cluster_count: u32,
}

/// Applies one residency step's `demanded` clusters to `renderer`:
/// tracker update, evict then load, and the pool-versus-tracker
/// accounting check; returns the plan applied.
fn apply_paged_plan(
    renderer: &Renderer3D,
    gate: &PagedGate<'_>,
    demanded: &[u32],
    tracker: &mut ResidencyTracker,
) -> ResidencyPlan {
    let plan = tracker.update(gate.dag, demanded);
    assert!(
        plan.unmet.is_empty(),
        "demand unmet {:?} (budget {}B of {}B)",
        plan.unmet,
        tracker.budget_bytes(),
        total_payload_bytes(gate.dag)
    );
    for &cluster in &plan.evict {
        renderer.evict_shared_cluster(cluster);
    }
    for &cluster in &plan.load {
        assert!(
            renderer.load_shared_cluster(gate.queue, gate.flat, cluster),
            "cluster {cluster} loads"
        );
        assert!(
            renderer.shared_cluster_resident(cluster),
            "cluster {cluster} is resident"
        );
    }
    assert_eq!(
        u64::from(renderer.shared_pool_used_words()),
        tracker.resident_bytes() / 4,
        "the pool holds exactly the tracker's resident payload"
    );
    plan
}

/// Draws `FRAMES` paged frames and one full frame under `vp`, asserting
/// each paged frame draws meshlets and the last matches the full upload.
fn assert_paged_parity(
    gate: &PagedGate<'_>,
    full: &Renderer3D,
    paged: &Renderer3D,
    vp: Mat4,
    label: &str,
) {
    let gpu = (gate.device, gate.queue);
    let mut pixels_paged = Vec::new();
    for index in 0..FRAMES {
        pixels_paged = frame_under(gpu, paged, (gate.mesh, gate.instances), vp);
        assert_eq!(
            paged.meshlet_draw_status(),
            MeshletDrawStatus::Drawn,
            "paged {label} frame {index}"
        );
    }
    let pixels_full = frame_under(gpu, full, (gate.mesh, gate.instances), vp);
    assert_eq!(
        pixels_paged, pixels_full,
        "the streamed subset draws the full {label} frame"
    );
}

/// The evict transition: loads a spare non-resident cluster over
/// verifiable victims bounded by near-minus-far (the close-only band
/// stays demanded, so it cannot be evicted), checks the far frames
/// still match, then reloads the near band into the freed slots and
/// checks the near frames. Runs after the phase loop, whose last
/// camera is the far one.
fn evict_spare_and_reload(
    gate: &PagedGate<'_>,
    full: &Renderer3D,
    paged: &Renderer3D,
    tracker: &mut ResidencyTracker,
) {
    let near_far: u64 = gate
        .demanded_near
        .iter()
        .filter(|c| !gate.demanded_far.contains(c))
        .map(|&c| payload_bytes(gate.dag, c))
        .sum();
    let spare = (0..gate.cluster_count)
        .find(|&c| !tracker.is_resident(c) && payload_bytes(gate.dag, c) > 0)
        .expect("a cluster is non-resident under the close budget");
    let spare_bytes = payload_bytes(gate.dag, spare);
    let payload =
        |clusters: &[u32]| -> u64 { clusters.iter().map(|&c| payload_bytes(gate.dag, c)).sum() };
    let need_gap = payload(gate.demanded_close) - payload(gate.demanded_near);
    assert!(
        spare_bytes <= near_far && spare_bytes <= need_gap,
        "spare cluster {spare} ({spare_bytes}B) fits the slack          (near-far {near_far}B, band gap {need_gap}B)"
    );
    let mut evict_demand = gate.demanded_far.to_vec();
    evict_demand.extend(
        gate.demanded_close
            .iter()
            .copied()
            .filter(|c| !gate.demanded_near.contains(c)),
    );
    evict_demand.push(spare);
    let plan = apply_paged_plan(paged, gate, &evict_demand, tracker);
    assert!(
        !plan.evict.is_empty() && plan.load.contains(&spare),
        "the spare load evicts verifiable victims ({} evict, {} load)",
        plan.evict.len(),
        plan.load.len()
    );
    assert_paged_parity(gate, full, paged, gate.vp_far, "far");

    let mut reload_demand = gate.demanded_near.to_vec();
    reload_demand.push(spare);
    let plan = apply_paged_plan(paged, gate, &reload_demand, tracker);
    assert!(
        !plan.load.is_empty(),
        "evicted near clusters reload ({} clusters load)",
        plan.load.len()
    );
    for renderer in [full, paged] {
        renderer.set_camera(
            gate.queue,
            &gate.vp_near.to_cols_array_2d(),
            gate.eye_near.to_array(),
        );
    }
    assert_paged_parity(gate, full, paged, gate.vp_near, "near");
}

/// Residency streaming (#385): under a pool budget below the DAG's
/// whole payload, the demanded clusters — and only they — load, and
/// the frames draw meshlets pixel-identical to the full upload: the
/// demand from the CPU cut (widened) covers every pair the GPU culling
/// keeps. The eye moves happen after frames have already drawn, so a
/// load's `first_index` patch must reach the draws the culling
/// dispatches through. The demand bands nest along the path (far
/// inside near inside close), so the evict transition is driven
/// explicitly: a spare non-resident cluster loads over verifiable
/// victims, which then reload — evicted pool slots reused correctly.
#[test]
fn paged_dag_streams_demand_and_matches_full_upload() {
    let name = "paged_dag_streams_demand_and_matches_full_upload";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let mesh = create_sphere_lods(&device, 1.0, &sphere_lod_chain((64, 48)));
    let dag = sphere_cluster_dag(1.0, 64, 48);
    let set = cluster_dag_meshlets(&dag, 3).expect("the DAG fits meshlets");
    let flat = meshlet_indices(&set);
    // Residency parity is the uniform-scale contract (the shell falls
    // back to the whole DAG otherwise): the shared field's rotated
    // non-uniform instance keeps clusters its widened demand cannot
    // cover, so the gate streams the uniform prefix of the field.
    let instances: Vec<InstanceData> = field().into_iter().take(9).collect();
    let total = total_payload_bytes(&dag);

    // The path's eyes: near (the gate camera), close (a finer band —
    // loads landing after frames have drawn), far (the coarse band).
    let eye_near = Vec3::from(EYE);
    let eye_close = Vec3::new(0.0, 1.25, 4.75);
    let eye_far = Vec3::new(0.0, 6.0, 45.0);
    let vp_near = camera_vp();
    let vp_close = camera_vp_at(eye_close);
    let vp_far = camera_vp_at(eye_far);
    let demanded =
        |vp: Mat4, eye: Vec3| demand(&dag, &demand_views(&instances, eye, pixels_per_unit(vp)));
    let need = |clusters: &[u32]| -> u64 { clusters.iter().map(|&c| payload_bytes(&dag, c)).sum() };
    let demanded_near = demanded(vp_near, eye_near);
    let demanded_close = demanded(vp_close, eye_close);
    let demanded_far = demanded(vp_far, eye_far);
    let need_near = need(&demanded_near);
    let need_close = need(&demanded_close);
    // The budget holds the close band exactly: after the close move
    // the resident set is that band alone, so loading a spare cluster
    // can only evict from it.
    let budget = need_close;
    assert!(
        need_near > 0 && need_close >= need_near && budget < total,
        "bands fit a streaming budget: near {need_near}B, close {need_close}B of {total}B"
    );
    assert!(
        demanded_near.iter().all(|c| demanded_close.contains(c))
            && demanded_far.iter().all(|c| demanded_near.contains(c)),
        "bands nest: far {} inside near {} inside close {}",
        demanded_far.len(),
        demanded_near.len(),
        demanded_close.len()
    );

    let full = lit_renderer(&device, &queue);
    full.set_indirect_draw(true);
    full.set_meshlet_culling(true);
    assert!(
        full.set_shared_cluster_dag(&device, &mesh, &dag),
        "the full DAG takes"
    );
    let paged = lit_renderer(&device, &queue);
    paged.set_indirect_draw(true);
    paged.set_meshlet_culling(true);
    assert!(
        paged.set_shared_paged_cluster_dag(&device, &mesh, &dag, budget),
        "the paged DAG shares"
    );
    let gate = PagedGate {
        device: &device,
        queue: &queue,
        mesh: &mesh,
        dag: &dag,
        flat: &flat,
        instances: &instances,
        demanded_near: &demanded_near,
        demanded_close: &demanded_close,
        demanded_far: &demanded_far,
        vp_near,
        vp_far,
        eye_near,
        cluster_count: u32::try_from(set.meshlets.len()).expect("the DAG's clusters fit u32"),
    };
    let mut tracker = ResidencyTracker::new(budget);

    let phases: [(Mat4, Vec3, &str, &[u32]); 3] = [
        (vp_near, eye_near, "near", &demanded_near),
        (vp_close, eye_close, "close", &demanded_close),
        (vp_far, eye_far, "far", &demanded_far),
    ];
    for (step, (vp, eye, label, band)) in phases.iter().enumerate() {
        for renderer in [&full, &paged] {
            renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
        }
        let plan = apply_paged_plan(&paged, &gate, band, &mut tracker);
        if step == 1 {
            assert!(
                !plan.load.is_empty(),
                "the {label} move loads after drawn frames ({} clusters load)",
                plan.load.len()
            );
        }
        assert_paged_parity(&gate, &full, &paged, *vp, label);
    }
    evict_spare_and_reload(&gate, &full, &paged, &mut tracker);
}
