//! Headless gate of the animated DAG host seam (#385): staging a
//! GPU-skinned entry that registered its cluster DAG refreshes the
//! shared meshlet records from the frame palette inside staging, so
//! the kept pairs move from the bind oracle to the posed oracle
//! without the host re-sharing by hand. The fixture and its oracles
//! are the posed gate's ([`super::meshlet_dag_posed_gpu`]).

use glam::Mat4;
use ornis_animation::SkinningMode;
use ornis_core::Entity;

use super::meshlet_dag_gpu::{bench_device, frame_under};
use super::meshlet_dag_posed_gpu::{
    assert_pairs_match, gate_renderer, oracle_pairs, posed_fixture, posed_instances,
    rendered_pairs, stretch_palette,
};
use super::meshlet_draw_gpu::camera_vp;
use super::{InstanceData, MaterialIdx, MeshletDrawStatus};
use crate::antialias::MotionValidity;
use crate::extraction::{CustomLod, CustomMeshEntry, MeshPose, SkinInfluences};
use crate::mesh::sphere_soup;
use crate::mesh_upload::custom_vertices;
use crate::meshlet_cull::DagWalkMode;

/// A GPU-skinned entry of `entity` over `soup` under `palette`:
/// bind rows, the widened influences, one identity instance.
fn animated_entry(
    entity: Entity,
    soup: &(Vec<[f32; 3]>, Vec<u32>),
    joints: &[[u16; 4]],
    weights: &[[f32; 4]],
    palette: Vec<[[f32; 4]; 4]>,
) -> CustomMeshEntry {
    let (vertices, indices) = custom_vertices(&soup.0, &soup.1).expect("the soup converts");
    CustomMeshEntry {
        entity,
        vertices: vertices.into(),
        indices: indices.into(),
        instance: InstanceData {
            model_matrix: Mat4::IDENTITY,
            normal_matrix: Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        },
        motion_valid: MotionValidity::Valid,
        skinning: SkinningMode::Gpu,
        joint_palette: Some(palette),
        pose: MeshPose::Bind(SkinInfluences {
            joints: joints.iter().map(|joint| joint.map(u32::from)).collect(),
            weights: weights.to_vec(),
        }),
        morph_targets: Vec::new().into(),
        morph_stage: None,
        lod: CustomLod::Off,
        ik: None,
    }
}

/// Animated host wiring (#385): the bind share keeps the bind cut;
/// registering the entry's DAG and staging the stretching palette
/// refreshes the records in staging, and the walk then keeps the
/// posed oracle's pairs.
#[test]
fn staged_palette_refreshes_the_shared_dag_records() {
    let name = "staged_palette_refreshes_the_shared_dag_records";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let fixture = posed_fixture();
    let soup = sphere_soup(1.0, 64, 48);
    assert_eq!(
        soup.0.len(),
        fixture.positions.len(),
        "the entry soup is the fixture soup"
    );
    let entity = Entity::new(7);
    let identity = vec![Mat4::IDENTITY.to_cols_array_2d(); 2];
    let renderer = gate_renderer(&device, &queue, DagWalkMode::Walk);
    let vp = camera_vp();
    let entry = |palette| animated_entry(entity, &soup, &fixture.joints, &fixture.weights, palette);
    let bind_entry = entry(identity);
    let instances = posed_instances();
    // Stage the bind pose and share its DAG: the bind cut keeps.
    let staged = renderer.stage_custom_meshes_at(&device, &queue, &[bind_entry], &[], 0);
    let staged_mesh = staged.into_iter().next().expect("the entry stages");
    assert!(
        renderer.set_shared_cluster_dag(&device, &staged_mesh.mesh, &fixture.dag),
        "the bind DAG takes"
    );
    let (bind_kept, bind_ties) = oracle_pairs(
        &fixture,
        fixture.dag.lods(),
        &instances,
        vp,
        renderer.height,
    );
    let (pairs, _) = rendered_pairs(
        (&device, &queue),
        &renderer,
        &staged_mesh.mesh,
        &instances,
        vp,
    );
    assert_pairs_match(&pairs, &bind_kept, &bind_ties, "bind records");
    // Register the DAG, then stage the stretch: staging refreshes.
    renderer.share_entry_cluster_dag(entity, fixture.dag.clone());
    let stretch = stretch_palette();
    let posed = fixture
        .dag
        .posed_lods(&fixture.positions, &fixture.skin(), &stretch)
        .expect("the pose inputs are valid");
    let staged = renderer.stage_custom_meshes_at(&device, &queue, &[entry(stretch)], &[], 0);
    let staged_mesh = staged.into_iter().next().expect("the entry stages again");
    let (kept, ties) = oracle_pairs(&fixture, &posed, &instances, vp, renderer.height);
    assert_ne!(
        kept, bind_kept,
        "the stretching palette moves the reference cut on this instance"
    );
    let (pairs, _) = rendered_pairs(
        (&device, &queue),
        &renderer,
        &staged_mesh.mesh,
        &instances,
        vp,
    );
    assert_pairs_match(&pairs, &kept, &ties, "palette-refreshed records");
    // Fail-closed: a posed refit that refuses (here a palette too
    // short for the skin's joints) drops the shared meshlets, so
    // the frame draws unculled instead of under the previous
    // pose's bounds.
    let short = entry(vec![Mat4::IDENTITY.to_cols_array_2d(); 1]);
    let staged = renderer.stage_custom_meshes_at(&device, &queue, &[short], &[], 0);
    let short_mesh = staged.into_iter().next().expect("the entry stages");
    frame_under(
        (&device, &queue),
        &renderer,
        (&short_mesh.mesh, &instances),
        vp,
    );
    assert_ne!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "a refused posed refresh drops the shared records"
    );
    // Cache invalidation: re-share the bind DAG and stage the same
    // stretching palette again — the pose the dropped records were
    // refreshed from must not be resurrected from the cache over
    // the bind share; staging refits posed.
    assert!(
        renderer.set_shared_cluster_dag(&device, &staged_mesh.mesh, &fixture.dag),
        "the bind DAG takes again"
    );
    renderer.stage_custom_meshes_at(&device, &queue, &[entry(stretch_palette())], &[], 0);
    let (pairs, _) = rendered_pairs(
        (&device, &queue),
        &renderer,
        &staged_mesh.mesh,
        &instances,
        vp,
    );
    assert_pairs_match(
        &pairs,
        &kept,
        &ties,
        "refreshed again after the drop and the bind re-share",
    );
    // A staged mesh that is not the shared one refreshes nothing:
    // another registered entry staging its own mesh (the mesh
    // cache keys by entity, so its buffers are fresh ones behind
    // the same soup) leaves the posed records standing for the
    // shared mesh. Last, so staging it cannot evict this entry's
    // mesh buffers from the cache under the phases above (an
    // eviction would rebind the entry to fresh buffers the shared
    // records no longer match).
    let other_entity = Entity::new(8);
    renderer.share_entry_cluster_dag(other_entity, fixture.dag.clone());
    let other = animated_entry(
        other_entity,
        &soup,
        &fixture.joints,
        &fixture.weights,
        stretch_palette(),
    );
    renderer.stage_custom_meshes_at(&device, &queue, &[other], &[], 0);
    let (pairs, _) = rendered_pairs(
        (&device, &queue),
        &renderer,
        &staged_mesh.mesh,
        &instances,
        vp,
    );
    assert_pairs_match(
        &pairs,
        &kept,
        &ties,
        "records untouched by the unshared staging",
    );
}
