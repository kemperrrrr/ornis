//! Headless gate of posed LOD selection over the shared-batch DAG
//! (#385): a skinned sphere DAG under a stretching pose (one
//! hemisphere scaled and turned) keeps, on the CPU oracle, a
//! different cut than the bind records — and the renderer's posed
//! upload draws meshlets pixel-identical across two posed uploads,
//! so the GPU selection reads the posed bounds and errors. The gate
//! runs on the field's uniform prefix (see the residency gate in
//! [`super::meshlet_dag_gpu`]).

use glam::{Mat4, Quat, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, ClusterLod, DagAttributes, DagSkin};

use super::meshlet_dag_gpu::{
    bench_device, camera_vp_at, demand_views, frame_under, pixels_per_unit,
};
use super::meshlet_draw_gpu::{EYE, camera_vp, field, lit_renderer};
use super::{InstanceData, MeshletDrawStatus, Renderer3D};
use crate::mesh::{create_sphere_lods, sphere_lod_chain, sphere_soup};

/// Posed LOD selection (#385): the stretching pose moves the CPU
/// oracle's cut, and two posed uploads draw the same frame.
#[test]
fn posed_dag_selection_matches_posed_upload() {
    let name = "posed_dag_selection_matches_posed_upload";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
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
    assert!(!dag.lods().is_empty(), "the skinned sphere DAG built");
    // Joint 0 identity; joint 1 stretched and turned: the posed
    // errors of its hemisphere grow by the stretch, moving the cut.
    let palette = [
        Mat4::IDENTITY.to_cols_array_2d(),
        Mat4::from_scale_rotation_translation(
            Vec3::new(1.6, 0.7, 1.0),
            Quat::from_rotation_y(0.9),
            Vec3::ZERO,
        )
        .to_cols_array_2d(),
    ];
    let posed = dag
        .posed_lods(&positions, &skin, &palette)
        .expect("the pose inputs are valid");
    let instances: Vec<InstanceData> = field().into_iter().take(9).collect();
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
        .any(|&(eye, vp)| kept_at(eye, vp, dag.lods()) != kept_at(eye, vp, &posed));
    assert!(differs, "the stretching pose moves the CPU LOD cut");

    let mesh = create_sphere_lods(&device, 1.0, &sphere_lod_chain((64, 48)));
    let arm_posed = |renderer: &Renderer3D| {
        renderer.set_indirect_draw(true);
        renderer.set_meshlet_culling(true);
        assert!(
            renderer
                .set_shared_cluster_dag_posed(&device, &mesh, &dag, &positions, &skin, &palette),
            "the posed DAG takes"
        );
    };
    let posed_a = lit_renderer(&device, &queue);
    arm_posed(&posed_a);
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
