//! Headless gate of posed LOD selection over the shared-batch DAG
//! (#385): a skinned sphere DAG under a stretching pose (one
//! hemisphere scaled and turned) keeps, on the CPU oracle, a
//! different cut than the bind records; the renderer's posed upload
//! matches the CPU oracle's kept pairs on the posed records and
//! draws meshlets pixel-identical across two posed uploads; and
//! under the identity pose the posed upload draws the bind frame.
//! The gate runs on the field's uniform prefix (see the residency
//! gate in [`super::meshlet_dag_gpu`]).

use glam::{Mat4, Quat, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, ClusterLod, DagAttributes, DagSkin, JointMatrix};

use super::meshlet_dag_gpu::{
    bench_device, camera_vp_at, demand_views, frame_under, pixels_per_unit,
};
use super::meshlet_draw_gpu::{EYE, camera_vp, field, lit_renderer};
use super::{InstanceData, MeshletDrawStatus, Renderer3D};
use crate::mesh::{Mesh, create_sphere_lods, sphere_lod_chain, sphere_soup};

/// The gate's skinned sphere DAG and its skinning lanes: joint 0 on
/// the `x < 0` hemisphere, joint 1 on the rest.
struct PosedFixture {
    /// The DAG under its two-bone skinning.
    dag: ClusterDag,
    /// The mesh positions.
    positions: Vec<[f32; 3]>,
    /// Per-vertex dominant joints.
    joints: Vec<[u16; 4]>,
    /// Per-vertex skinning weights.
    weights: Vec<[f32; 4]>,
}

impl PosedFixture {
    /// The fixture's skinning lanes.
    fn skin(&self) -> DagSkin<'_> {
        DagSkin {
            joints: &self.joints,
            weights: &self.weights,
        }
    }
}

/// The skinned sphere DAG of the gate.
fn posed_fixture() -> PosedFixture {
    let (positions, indices) = sphere_soup(1.0, 64, 48);
    let joints: Vec<[u16; 4]> = positions
        .iter()
        .map(|p| {
            if p[0] < 0.0 {
                [0, 0, 0, 0]
            } else {
                [1, 0, 0, 0]
            }
        })
        .collect();
    let weights: Vec<[f32; 4]> = positions.iter().map(|_| [1.0, 0.0, 0.0, 0.0]).collect();
    let skin = DagSkin {
        joints: &joints,
        weights: &weights,
    };
    let dag = ClusterDag::build_with_attributes(
        &positions,
        &indices,
        &DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(skin),
        },
    );
    PosedFixture {
        dag,
        positions,
        joints,
        weights,
    }
}

/// The gate's instances: the field's uniform prefix (see the
/// residency gate in [`super::meshlet_dag_gpu`]).
fn posed_instances() -> Vec<InstanceData> {
    field().into_iter().take(9).collect()
}

/// The gate's batch mesh.
fn posed_mesh(device: &wgpu::Device) -> Mesh {
    create_sphere_lods(device, 1.0, &sphere_lod_chain((64, 48)))
}

/// The stretching pose: joint 0 identity; joint 1 stretched and
/// turned, so its hemisphere's posed errors grow by the stretch.
fn stretch_palette() -> Vec<JointMatrix> {
    vec![
        Mat4::IDENTITY.to_cols_array_2d(),
        Mat4::from_scale_rotation_translation(
            Vec3::new(1.6, 0.7, 1.0),
            Quat::from_rotation_y(0.9),
            Vec3::ZERO,
        )
        .to_cols_array_2d(),
    ]
}

/// Posed LOD selection (#385): the stretching pose moves the CPU
/// oracle's cut, the posed upload's kept pairs match the oracle on
/// the posed records, and two posed uploads draw the same frame.
#[test]
fn posed_dag_selection_matches_posed_upload() {
    let name = "posed_dag_selection_matches_posed_upload";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
    let fixture = posed_fixture();
    let skin = fixture.skin();
    assert!(
        !fixture.dag.lods().is_empty(),
        "the skinned sphere DAG built"
    );
    // Joint 0 identity; joint 1 stretched and turned: the posed
    // errors of its hemisphere grow by the stretch, moving the cut.
    let palette = stretch_palette();
    let posed = fixture
        .dag
        .posed_lods(&fixture.positions, &skin, &palette)
        .expect("the pose inputs are valid");
    let instances = posed_instances();
    let kept_at = |eye: Vec3, vp: Mat4, lods: &[ClusterLod]| -> Vec<u32> {
        let views = demand_views(&instances, eye, pixels_per_unit(vp));
        (0..lods.len())
            .filter(|&c| views.iter().any(|view| view.draws(&lods[c])))
            .map(|c| u32::try_from(c).expect("cluster count fits u32"))
            .collect()
    };
    let eye_near = Vec3::from(EYE);
    let eye_close = Vec3::new(0.0, 1.25, 4.75);
    let vp_near = camera_vp();
    let vp_close = camera_vp_at(eye_close);
    let differs = [(eye_near, vp_near), (eye_close, vp_close)]
        .iter()
        .any(|&(eye, vp)| kept_at(eye, vp, fixture.dag.lods()) != kept_at(eye, vp, &posed));
    assert!(differs, "the stretching pose moves the CPU LOD cut");

    let mesh = posed_mesh(&device);
    let arm_posed = |renderer: &Renderer3D| {
        renderer.set_indirect_draw(true);
        renderer.set_meshlet_culling(true);
        renderer.set_meshlet_stats(true);
        assert!(
            renderer.set_shared_cluster_dag_posed(
                &device,
                &mesh,
                &fixture.dag,
                &fixture.positions,
                &skin,
                &palette
            ),
            "the posed DAG takes"
        );
    };
    let posed_a = lit_renderer(&device, &queue);
    arm_posed(&posed_a);
    // The GPU kept pairs of the posed upload against the CPU oracle
    // on the posed records, over the single centered instance (no
    // frustum culling to differ by).
    let single = field().into_iter().take(1).collect::<Vec<_>>();
    for _ in 0..instances.len() {
        frame_under(gpu, &posed_a, (&mesh, &single), vp_near);
    }
    let kept = posed_a.meshlet_stats().expect("a readback completed").kept;
    let views = demand_views(&single, eye_near, pixels_per_unit(vp_near));
    let oracle_count: usize = views
        .iter()
        .map(|view| posed.iter().filter(|lod| view.draws(lod)).count())
        .sum();
    let oracle = u32::try_from(oracle_count).expect("pair count fits u32");
    assert_eq!(
        kept, oracle,
        "the GPU kept {kept} pairs, the posed oracle {oracle}"
    );
    let posed_b = lit_renderer(&device, &queue);
    arm_posed(&posed_b);
    let pixels_a = frame_under(gpu, &posed_a, (&mesh, &instances), vp_near);
    assert_eq!(
        posed_a.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the posed upload draws meshlets"
    );
    let pixels_b = frame_under(gpu, &posed_b, (&mesh, &instances), vp_near);
    assert_eq!(pixels_a, pixels_b, "two posed uploads draw the same frame");
}

/// Posed LOD selection (#385) in the identity pose: the posed upload
/// draws the bind frame, so the refit is the identity on the records
/// the kernel reads.
#[test]
fn posed_identity_upload_matches_bind_upload() {
    let name = "posed_identity_upload_matches_bind_upload";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
    let fixture = posed_fixture();
    let skin = fixture.skin();
    let identity: Vec<JointMatrix> = vec![
        Mat4::IDENTITY.to_cols_array_2d(),
        Mat4::IDENTITY.to_cols_array_2d(),
    ];
    let instances = posed_instances();
    let mesh = posed_mesh(&device);
    let bind = lit_renderer(&device, &queue);
    bind.set_indirect_draw(true);
    bind.set_meshlet_culling(true);
    assert!(
        bind.set_shared_cluster_dag(&device, &mesh, &fixture.dag),
        "the bind DAG takes"
    );
    let pixels_bind = frame_under(gpu, &bind, (&mesh, &instances), camera_vp());
    assert_eq!(
        bind.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the bind upload draws meshlets"
    );
    let posed = lit_renderer(&device, &queue);
    posed.set_indirect_draw(true);
    posed.set_meshlet_culling(true);
    assert!(
        posed.set_shared_cluster_dag_posed(
            &device,
            &mesh,
            &fixture.dag,
            &fixture.positions,
            &skin,
            &identity
        ),
        "the identity-posed DAG takes"
    );
    let pixels_posed = frame_under(gpu, &posed, (&mesh, &instances), camera_vp());
    assert_eq!(
        pixels_posed, pixels_bind,
        "the identity pose draws the bind frame"
    );
}
