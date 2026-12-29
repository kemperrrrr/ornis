//! Headless gate of posed LOD selection over the shared-batch DAG
//! (#385): a skinned sphere DAG under a stretching pose keeps, on
//! the CPU reference of the cull kernel, a different cut than the
//! bind records; the renderer's posed upload keeps — flat and
//! through the hierarchical walk alike — the pairs the reference
//! keeps on the posed records (within the pairs it allows to tie)
//! and draws a different frame than the bind upload; under the
//! identity pose the posed upload likewise matches the reference
//! on its own records. The kernel runs with the pixel test off —
//! the pair of tests the reference mirrors — over the field's
//! uniform prefix (see the residency gate in
//! [`super::meshlet_dag_gpu`]).

use std::collections::BTreeSet;

use glam::{Mat4, Quat, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, ClusterLod, DagAttributes, DagSkin, JointMatrix};

use super::meshlet_dag_gpu::{bench_device, frame_under};
use super::meshlet_draw_gpu::{EYE, TARGET, camera_vp, field, lit_renderer};
use super::triangle_cull::{CUSTOM_CULL_MODE, CUSTOM_FRONT_FACE};
use super::{InstanceData, MaterialIdx, MeshletDrawStatus, Renderer3D};
use crate::mesh::{Mesh, create_sphere_lods, sphere_lod_chain, sphere_soup};
use crate::meshlet_cull::{
    CLUSTER_LOD_THRESHOLD, DagWalkMode, MeshletPair, MeshletReferenceInput, MeshletView,
    cluster_dag_meshlets, meshlet_cull_dag_reference, meshlet_cull_dag_ties, meshlet_lod_scale,
};

/// Whether every colour pipeline drawing the meshlets culls
/// counter-clockwise back faces, so the cone test may drop meshlets
/// facing away (as in `meshlet_draw`).
const BACKFACE: bool = matches!(CUSTOM_CULL_MODE, Some(wgpu::Face::Back))
    && matches!(CUSTOM_FRONT_FACE, wgpu::FrontFace::Ccw);

/// The gate's skinned sphere DAG and its skinning lanes: joint 0 on
/// the `x < 0` hemisphere, joint 1 on the rest.
pub(super) struct PosedFixture {
    /// The DAG under its two-bone skinning.
    pub(super) dag: ClusterDag,
    /// The mesh positions.
    pub(super) positions: Vec<[f32; 3]>,
    /// Per-vertex dominant joints.
    pub(super) joints: Vec<[u16; 4]>,
    /// Per-vertex skinning weights.
    pub(super) weights: Vec<[f32; 4]>,
}

impl PosedFixture {
    /// The fixture's skinning lanes.
    pub(super) fn skin(&self) -> DagSkin<'_> {
        DagSkin {
            joints: &self.joints,
            weights: &self.weights,
        }
    }
}

/// The skinned sphere DAG of the gate.
pub(super) fn posed_fixture() -> PosedFixture {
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
pub(super) fn posed_instances() -> Vec<InstanceData> {
    field().into_iter().take(9).collect()
}

/// The gate's batch mesh.
fn posed_mesh(device: &wgpu::Device) -> Mesh {
    create_sphere_lods(device, 1.0, &sphere_lod_chain((64, 48)))
}

/// The stretching pose: joint 0 identity; joint 1 stretched and
/// turned, so its hemisphere's posed errors grow by the stretch.
pub(super) fn stretch_palette() -> Vec<JointMatrix> {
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

/// The pairs the reference keeps of `lods` over `instances` under
/// `vp` at the renderer's `height`, and the pairs it allows the
/// kernel to decide either way: the view the renderer stages (the
/// backface cone test and the LOD scale), its screen off because
/// the gate turns the kernel's pixel test off.
pub(super) fn oracle_pairs(
    fixture: &PosedFixture,
    lods: &[ClusterLod],
    instances: &[InstanceData],
    vp: Mat4,
    height: u32,
) -> (Vec<MeshletPair>, Vec<MeshletPair>) {
    let set = cluster_dag_meshlets(&fixture.dag, 1).expect("the clusters fit");
    let view = MeshletView {
        lod_scale: meshlet_lod_scale(vp, height, CLUSTER_LOD_THRESHOLD),
        ..MeshletView::of_camera_ex(vp, BACKFACE, false)
    };
    let mut models = Vec::with_capacity(instances.len());
    for instance in instances.iter() {
        models.push(instance.model_matrix);
    }
    let mut only = Vec::with_capacity(instances.len());
    for index in 0..instances.len() {
        let index = u32::try_from(index).expect("the instance count fits u32");
        only.push(index);
    }
    let listed = vec![only];
    let input = MeshletReferenceInput {
        set: &set,
        lods,
        models: &models,
        listed: &listed,
        view: &view,
    };
    (
        meshlet_cull_dag_reference(&input),
        meshlet_cull_dag_ties(&input),
    )
}

/// A lit renderer armed for the gate: indirect meshlet draws, the
/// DAG path under `walk` and the pixel test off.
pub(super) fn gate_renderer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    walk: DagWalkMode,
) -> Renderer3D {
    let renderer = lit_renderer(device, queue);
    renderer.set_indirect_draw(true);
    renderer.set_meshlet_culling(true);
    renderer.set_meshlet_pixel_culling(false);
    renderer.set_meshlet_dag_walk(walk);
    renderer
}

/// Four frames of `instances` over `mesh` through `renderer` under
/// `vp`: the pairs the last culling kept (read back from the draw
/// records) and the last frame's pixels.
pub(super) fn rendered_pairs(
    gpu: (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    mesh: &Mesh,
    instances: &[InstanceData],
    vp: Mat4,
) -> (BTreeSet<MeshletPair>, Vec<u8>) {
    let mut pixels = Vec::new();
    for _ in 0..4 {
        pixels = frame_under(gpu, renderer, (mesh, instances), vp);
    }
    assert_eq!(
        renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "the upload draws meshlets"
    );
    let (device, queue) = gpu;
    let snapshot = renderer
        .read_meshlet_snapshot(device, queue)
        .expect("a snapshot read back");
    (snapshot.pairs.into_iter().collect(), pixels)
}

/// The GPU's `gpu` pairs against the reference's `kept` pairs and
/// its `ties`: off the ties the kernel keeps exactly the pairs the
/// reference does.
pub(super) fn assert_pairs_match(
    gpu: &BTreeSet<MeshletPair>,
    kept: &[MeshletPair],
    ties: &[MeshletPair],
    what: &str,
) {
    let kept_set: BTreeSet<MeshletPair> = kept.iter().copied().collect();
    let tie_set: BTreeSet<MeshletPair> = ties.iter().copied().collect();
    let stray: Vec<MeshletPair> = gpu
        .iter()
        .filter(|pair| !kept_set.contains(pair) && !tie_set.contains(pair))
        .copied()
        .collect();
    assert!(
        stray.is_empty(),
        "{what}: the GPU kept pairs off the reference: {stray:?}"
    );
    let missing: Vec<MeshletPair> = kept_set
        .iter()
        .filter(|pair| !tie_set.contains(pair) && !gpu.contains(pair))
        .copied()
        .collect();
    assert!(
        missing.is_empty(),
        "{what}: the GPU dropped pairs the reference keeps: {missing:?}"
    );
}

/// Posed LOD selection (#385): the stretching pose moves the
/// reference's cut, the posed upload's kept pairs match the
/// reference on the posed records, and the posed upload draws a
/// different frame than the bind upload.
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
    let mesh = posed_mesh(&device);
    let vp = camera_vp();

    let bind = gate_renderer(&device, &queue, DagWalkMode::Flat);
    assert!(
        bind.set_shared_cluster_dag(&device, &mesh, &fixture.dag),
        "the bind DAG takes"
    );
    let (bind_pairs, bind_ties) =
        oracle_pairs(&fixture, fixture.dag.lods(), &instances, vp, bind.height);
    let (kept_bind, pixels_bind) = rendered_pairs(gpu, &bind, &mesh, &instances, vp);
    assert!(!bind.meshlet_dag_walked(), "the flat path ran");
    assert_pairs_match(&kept_bind, &bind_pairs, &bind_ties, "the bind upload");

    let (posed_pairs, posed_ties) = oracle_pairs(&fixture, &posed, &instances, vp, bind.height);
    assert_ne!(
        posed_pairs, bind_pairs,
        "the stretching pose moves the reference cut"
    );

    let posed_upload = gate_renderer(&device, &queue, DagWalkMode::Flat);
    assert!(
        posed_upload.set_shared_cluster_dag_posed(
            &device,
            &mesh,
            &fixture.dag,
            &fixture.positions,
            &skin,
            &palette
        ),
        "the posed DAG takes"
    );
    let (kept_posed, pixels_posed) = rendered_pairs(gpu, &posed_upload, &mesh, &instances, vp);
    assert!(!posed_upload.meshlet_dag_walked(), "the flat path ran");
    assert_pairs_match(&kept_posed, &posed_pairs, &posed_ties, "the posed upload");
    assert_ne!(
        pixels_posed, pixels_bind,
        "the posed upload draws a different frame than the bind upload"
    );
}

/// Posed LOD selection (#385) in the identity pose: the posed
/// upload matches the reference on the identity refit's records.
#[test]
fn posed_identity_upload_matches_its_oracle() {
    let name = "posed_identity_upload_matches_its_oracle";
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
    let posed = fixture
        .dag
        .posed_lods(&fixture.positions, &skin, &identity)
        .expect("the identity pose inputs are valid");
    let instances = posed_instances();
    let mesh = posed_mesh(&device);
    let vp = camera_vp();

    let renderer = gate_renderer(&device, &queue, DagWalkMode::Flat);
    assert!(
        renderer.set_shared_cluster_dag_posed(
            &device,
            &mesh,
            &fixture.dag,
            &fixture.positions,
            &skin,
            &identity
        ),
        "the identity-posed DAG takes"
    );
    let (pairs, ties) = oracle_pairs(&fixture, &posed, &instances, vp, renderer.height);
    let (kept, _) = rendered_pairs(gpu, &renderer, &mesh, &instances, vp);
    assert!(!renderer.meshlet_dag_walked(), "the flat path ran");
    assert_pairs_match(&kept, &pairs, &ties, "the identity-posed upload");
}

/// Posed LOD selection (#385) through the hierarchical walk: the
/// posed upload's walk keeps the pairs the reference keeps on the
/// posed records (within its ties), as the flat path does — the
/// walk reads the posed node bounds `posed_node_lods` packs, over
/// the single centered instance.
#[test]
fn posed_dag_walk_matches_the_posed_oracle() {
    let name = "posed_dag_walk_matches_the_posed_oracle";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
    let fixture = posed_fixture();
    let skin = fixture.skin();
    let palette = stretch_palette();
    let posed = fixture
        .dag
        .posed_lods(&fixture.positions, &skin, &palette)
        .expect("the pose inputs are valid");
    let instances = posed_instances();
    let single = &instances[..1];
    let mesh = posed_mesh(&device);
    let vp = camera_vp();

    let flat = gate_renderer(&device, &queue, DagWalkMode::Flat);
    assert!(
        flat.set_shared_cluster_dag_posed(
            &device,
            &mesh,
            &fixture.dag,
            &fixture.positions,
            &skin,
            &palette
        ),
        "the posed DAG takes"
    );
    let (flat_pairs, _) = rendered_pairs(gpu, &flat, &mesh, single, vp);
    assert!(!flat.meshlet_dag_walked(), "the flat path ran");
    let (oracle, ties) = oracle_pairs(&fixture, &posed, single, vp, flat.height);
    assert_pairs_match(&flat_pairs, &oracle, &ties, "the posed flat upload");

    let walked = gate_renderer(&device, &queue, DagWalkMode::Walk);
    assert!(
        walked.set_shared_cluster_dag_posed(
            &device,
            &mesh,
            &fixture.dag,
            &fixture.positions,
            &skin,
            &palette
        ),
        "the posed DAG takes"
    );
    let (walk_pairs, _) = rendered_pairs(gpu, &walked, &mesh, single, vp);
    assert!(walked.meshlet_dag_walked(), "the walk ran");
    assert_pairs_match(&walk_pairs, &oracle, &ties, "the posed walk upload");
    let tie_set: BTreeSet<MeshletPair> = ties.iter().copied().collect();
    let drift: Vec<MeshletPair> = walk_pairs
        .symmetric_difference(&flat_pairs)
        .filter(|pair| !tie_set.contains(pair))
        .copied()
        .collect();
    assert!(
        drift.is_empty(),
        "the walk and the flat path differ off ties: {drift:?}"
    );
}

/// A uniformly scaled, unrotated instance at `translation` (see
/// the field's `placed` in `meshlet_draw_gpu`).
fn placed_at(translation: Vec3, scale: f32) -> InstanceData {
    let model =
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::IDENTITY, translation);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// Posed LOD selection (#385) through the walk under Hi-Z
/// occlusion: beside a far sphere, a near occluder first builds
/// the previous frame's pyramid, then hides the far sphere (the
/// walk defers its pairs and the late phase drops them), and
/// moving it aside brings the far sphere back through the late
/// list — the image matches the unoccluded render every frame.
#[test]
fn posed_dag_walk_occludes() {
    let name = "posed_dag_walk_occludes";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let gpu = (&device, &queue);
    let fixture = posed_fixture();
    let skin = fixture.skin();
    let palette = stretch_palette();
    let posed = fixture
        .dag
        .posed_lods(&fixture.positions, &skin, &palette)
        .expect("the pose inputs are valid");
    let mesh = posed_mesh(&device);
    let vp = camera_vp();
    let eye = Vec3::from(EYE);
    let target = Vec3::from(TARGET);
    let axis = (target - eye).normalize();
    let in_front = eye.lerp(target, 0.5);
    let aside = in_front + axis.cross(Vec3::Y).normalize() * 6.0;
    let frames: [Vec<InstanceData>; 3] = [
        vec![placed_at(in_front, 1.6), placed_at(Vec3::ZERO, 1.0)],
        vec![placed_at(in_front, 1.6), placed_at(Vec3::ZERO, 1.0)],
        vec![placed_at(aside, 1.6), placed_at(Vec3::ZERO, 1.0)],
    ];
    let arm = |occlusion: bool| {
        let renderer = gate_renderer(&device, &queue, DagWalkMode::Walk);
        renderer.set_occlusion_culling(occlusion);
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
        renderer
    };
    let plain = arm(false);
    let occluded = arm(true);
    for (index, instances) in frames.iter().enumerate() {
        let pixels_plain = frame_under(gpu, &plain, (&mesh, instances), vp);
        let pixels_occluded = frame_under(gpu, &occluded, (&mesh, instances), vp);
        assert_eq!(
            pixels_occluded, pixels_plain,
            "frame {index}: occlusion changes no pixel"
        );
        assert_eq!(
            occluded.meshlet_draw_status(),
            MeshletDrawStatus::Drawn,
            "frame {index}: the walk draws"
        );
        assert!(occluded.meshlet_dag_walked(), "frame {index}: the walk ran");
        let snapshot = occluded
            .read_meshlet_snapshot(&device, &queue)
            .expect("a snapshot read back");
        // The snapshot reads back after the late phase: its lists hold
        // only the pairs the late phase listed, `deferred` the pairs the
        // early phase deferred (see `read_meshlet_snapshot`). A pair the
        // early phase listed draws and is then reset away, so what each
        // frame drew is read off the deferred list against the
        // reference's survivors of the unoccluded walk.
        let (oracle, ties) = oracle_pairs(&fixture, &posed, instances, vp, occluded.height);
        let kept: BTreeSet<MeshletPair> = oracle.iter().copied().collect();
        let tie_set: BTreeSet<MeshletPair> = ties.iter().copied().collect();
        let deferred: BTreeSet<MeshletPair> = snapshot.deferred.iter().copied().collect();
        let late: BTreeSet<MeshletPair> = snapshot.pairs.iter().copied().collect();
        let far_kept = kept.iter().filter(|pair| pair.object == 1).count();
        match index {
            0 => {
                assert!(far_kept > 0, "frame 0: the far sphere faces the camera");
                assert!(
                    deferred.is_empty(),
                    "frame 0: no pyramid yet, nothing is deferred"
                );
            }
            1 => {
                let far_deferred = kept
                    .iter()
                    .filter(|pair| pair.object == 1 && deferred.contains(pair))
                    .count();
                assert_eq!(
                    far_deferred, far_kept,
                    "frame 1: the pyramid hides the far sphere"
                );
                assert!(
                    late.iter().all(|pair| pair.object != 1),
                    "frame 1: the late phase drops the far sphere"
                );
            }
            _ => {
                assert!(
                    late.iter().any(|pair| pair.object == 1),
                    "frame 2: the late phase brings the far sphere back"
                );
                let mut far_missing: Vec<MeshletPair> = Vec::new();
                for pair in &kept {
                    if pair.object == 1 && !tie_set.contains(pair) && !late.contains(pair) {
                        far_missing.push(*pair);
                    }
                }
                assert!(
                    far_missing.is_empty(),
                    "frame 2: far pairs the late phase did not bring back: {far_missing:?}"
                );
                assert!(
                    late.is_subset(&deferred),
                    "frame 2: the late phase lists deferred pairs only"
                );
                let stray: Vec<MeshletPair> = late
                    .union(&deferred)
                    .filter(|pair| !kept.contains(pair) && !tie_set.contains(pair))
                    .copied()
                    .collect();
                assert!(
                    stray.is_empty(),
                    "frame 2: pairs off the reference: {stray:?}"
                );
            }
        }
    }
}
