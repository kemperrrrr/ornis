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
    PosedFixture, assert_pairs_match, gate_renderer, oracle_pairs, posed_fixture, posed_instances,
    rendered_pairs, stretch_palette,
};
use super::meshlet_draw_gpu::camera_vp;
use super::{InstanceData, MaterialIdx, MeshletDrawStatus, Renderer3D, StagedCustomMesh};
use crate::antialias::MotionValidity;
use crate::extraction::{CustomLod, CustomMeshEntry, MeshPose, SkinInfluences};
use crate::mesh::{Mesh, sphere_soup};
use crate::mesh_upload::custom_vertices;
use crate::meshlet_cull::DagWalkMode;
use crate::meshlet_cull::{MeshletPair, cluster_dag_meshlets, meshlet_indices};

/// A GPU-skinned entry of `entity` over `soup` under `palette`:
/// bind rows, the widened influences, one identity instance.
pub(super) fn animated_entry(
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
            joints: joints
                .iter()
                .map(|joint| joint.map(u32::from))
                .collect::<Vec<_>>()
                .into(),
            weights: weights.to_vec().into(),
        }),
        morph_targets: Vec::new().into(),
        morph_stage: None,
        lod: CustomLod::Off,
        ik: None,
    }
}

/// Stages one entry and returns its staged mesh (the gates stage
/// one entry at a time outside the multi-mesh phases).
fn stage_one(
    renderer: &Renderer3D,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    entry: CustomMeshEntry,
) -> StagedCustomMesh {
    renderer
        .stage_custom_meshes_at(device, queue, &[entry], &[], 0)
        .into_iter()
        .next()
        .expect("the entry stages")
}

/// Renders the batch over `mesh` and asserts its kept pairs match
/// the oracle's `kept` and `ties`.
fn check_records(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    mesh: &Mesh,
    instances: &[InstanceData],
    vp: Mat4,
    (kept, ties): (&[MeshletPair], &[MeshletPair]),
    label: &str,
) {
    let (pairs, _) = rendered_pairs((device, queue), renderer, mesh, instances, vp);
    assert_pairs_match(&pairs, kept, ties, label);
}

/// The animated and entry gates' shared rig: the posed fixture over
/// the gate soup, the walk renderer and camera, and one rig entity.
pub(super) struct GateRig {
    pub(super) renderer: Renderer3D,
    fixture: PosedFixture,
    soup: (Vec<[f32; 3]>, Vec<u32>),
    pub(super) entity: Entity,
    pub(super) vp: Mat4,
}

impl GateRig {
    /// The rig over `entity`: fixture and soup asserted one soup.
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, entity: u32) -> Self {
        let fixture = posed_fixture();
        let soup = sphere_soup(1.0, 64, 48);
        assert_eq!(
            soup.0.len(),
            fixture.positions.len(),
            "the entry soup is the fixture soup"
        );
        Self {
            renderer: gate_renderer(device, queue, DagWalkMode::Walk),
            fixture,
            soup,
            entity: Entity::new(entity),
            vp: camera_vp(),
        }
    }

    /// The skin's two-joint identity palette.
    pub(super) fn identity() -> Vec<[[f32; 4]; 4]> {
        vec![Mat4::IDENTITY.to_cols_array_2d(); 2]
    }

    /// An entry of `entity` over the rig soup under `palette`.
    fn entry_of(&self, entity: Entity, palette: Vec<[[f32; 4]; 4]>) -> CustomMeshEntry {
        animated_entry(
            entity,
            &self.soup,
            &self.fixture.joints,
            &self.fixture.weights,
            palette,
        )
    }

    /// An entry of the rig entity under `palette`.
    pub(super) fn entry(&self, palette: Vec<[[f32; 4]; 4]>) -> CustomMeshEntry {
        self.entry_of(self.entity, palette)
    }

    /// Stages `entity`'s entry under `palette`; its staged mesh.
    fn stage_of(
        &self,
        device_queue: (&wgpu::Device, &wgpu::Queue),
        entity: Entity,
        palette: Vec<[[f32; 4]; 4]>,
    ) -> StagedCustomMesh {
        stage_one(&self.renderer, device_queue, self.entry_of(entity, palette))
    }

    /// Stages the rig entity's entry under `palette`.
    pub(super) fn stage(
        &self,
        device_queue: (&wgpu::Device, &wgpu::Queue),
        palette: Vec<[[f32; 4]; 4]>,
    ) -> StagedCustomMesh {
        self.stage_of(device_queue, self.entity, palette)
    }

    /// Shares the fixture DAG bind over `mesh` (asserted).
    pub(super) fn share_bind(&self, device: &wgpu::Device, mesh: &Mesh, label: &str) {
        assert!(
            self.renderer
                .set_shared_cluster_dag(device, mesh, &self.fixture.dag),
            "{label}"
        );
    }

    /// Registers `entity` for the fixture DAG (the posed seam).
    pub(super) fn register(&self, entity: Entity) {
        self.renderer
            .share_entry_cluster_dag(entity, self.fixture.dag.clone());
    }

    /// The bind oracle pairs over `instances`.
    fn bind_pairs(&self, instances: &[InstanceData]) -> (Vec<MeshletPair>, Vec<MeshletPair>) {
        oracle_pairs(
            &self.fixture,
            self.fixture.dag.lods(),
            instances,
            self.vp,
            self.renderer.height,
        )
    }

    /// Asserts `mesh`'s records match `kept`/`ties` under `label`.
    fn check(
        &self,
        device_queue: (&wgpu::Device, &wgpu::Queue),
        mesh: &Mesh,
        instances: &[InstanceData],
        kept_ties: (&[MeshletPair], &[MeshletPair]),
        label: &str,
    ) {
        check_records(
            device_queue,
            &self.renderer,
            mesh,
            instances,
            self.vp,
            kept_ties,
            label,
        );
    }

    /// The stretched pose's oracle pairs over `mesh`: asserted moved
    /// from the bind cut, its records checked. Returns the pairs.
    fn check_posed(
        &self,
        device_queue: (&wgpu::Device, &wgpu::Queue),
        mesh: &Mesh,
        instances: &[InstanceData],
        stretch: &[[[f32; 4]; 4]],
        bind_kept: &[MeshletPair],
        label: &str,
    ) -> (Vec<MeshletPair>, Vec<MeshletPair>) {
        let posed = self
            .fixture
            .dag
            .posed_lods(&self.fixture.positions, &self.fixture.skin(), stretch)
            .expect("the pose inputs are valid");
        let (kept, ties) = oracle_pairs(
            &self.fixture,
            &posed,
            instances,
            self.vp,
            self.renderer.height,
        );
        assert_ne!(
            kept.as_slice(),
            bind_kept,
            "the stretching palette moves the reference cut on this instance"
        );
        self.check(device_queue, mesh, instances, (&kept, &ties), label);
        (kept, ties)
    }
}

/// Stages the rig entity and `other` together under the stretch
/// palette: both meshes, in entry order.
fn stage_both(
    rig: &GateRig,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    other: Entity,
) -> (StagedCustomMesh, StagedCustomMesh) {
    let both = [
        rig.entry(stretch_palette()),
        rig.entry_of(other, stretch_palette()),
    ];
    let staged = rig
        .renderer
        .stage_custom_meshes_at(device, queue, &both, &[], 0);
    let mut iter = staged.into_iter();
    (
        iter.next().expect("the entry stages"),
        iter.next().expect("the other entry stages"),
    )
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
    let rig = GateRig::new(&device, &queue, 7);
    let entity = rig.entity;
    let instances = posed_instances();
    // Stage the bind pose and share its DAG: the bind cut keeps.
    let staged_mesh = rig.stage((&device, &queue), GateRig::identity());
    rig.share_bind(&device, &staged_mesh.mesh, "the bind DAG takes");
    let (bind_kept, bind_ties) = rig.bind_pairs(&instances);
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&bind_kept, &bind_ties),
        "bind records",
    );
    // Register the DAG, then stage the stretch: staging refreshes.
    rig.register(entity);
    let stretch = stretch_palette();
    let staged_mesh = rig.stage((&device, &queue), stretch.clone());
    let (kept, ties) = rig.check_posed(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        &stretch,
        &bind_kept,
        "palette-refreshed records",
    );
    // Fail-closed: a posed refit that refuses (here a palette too
    // short for the skin's joints) drops the shared meshlets, so
    // the frame draws unculled instead of under the previous
    // pose's bounds.
    let short_mesh = rig.stage(
        (&device, &queue),
        vec![Mat4::IDENTITY.to_cols_array_2d(); 1],
    );
    frame_under(
        (&device, &queue),
        &rig.renderer,
        (&short_mesh.mesh, &instances),
        rig.vp,
    );
    assert_ne!(
        rig.renderer.meshlet_draw_status(),
        MeshletDrawStatus::Drawn,
        "a refused posed refresh drops the shared records"
    );
    // Cache invalidation: re-share the bind DAG and stage the same
    // stretching palette again — the pose the dropped records were
    // refreshed from must not be resurrected from the cache over
    // the bind share; staging refits posed.
    rig.share_bind(&device, &staged_mesh.mesh, "the bind DAG takes again");
    rig.stage((&device, &queue), stretch_palette());
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&kept, &ties),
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
    rig.register(other_entity);
    rig.stage_of((&device, &queue), other_entity, stretch_palette());
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&kept, &ties),
        "records untouched by the unshared staging",
    );
    // Registration lifecycle: the other-entity staging above evicted
    // entity 7 from the mesh cache, and its registration with its
    // buffers — restaging on fresh buffers and re-sharing bind, the
    // stretch no longer refreshes.
    let staged_mesh = rig.stage((&device, &queue), stretch_palette());
    rig.share_bind(
        &device,
        &staged_mesh.mesh,
        "the bind DAG takes on the fresh buffers",
    );
    let staged_mesh = rig.stage((&device, &queue), stretch_palette());
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&bind_kept, &bind_ties),
        "the evicted registration does not refresh",
    );
    // Re-registering revives the refresh on the same buffers.
    rig.register(entity);
    let staged_mesh = rig.stage((&device, &queue), stretch_palette());
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&kept, &ties),
        "the re-registered entry refreshes again",
    );
    // Multi-mesh batch: both entries stage together (neither evicts
    // the other), the second mesh shares bind beside the first's
    // posed records, and each refreshes posed at its own staging.
    // Entity 8's registration went with its eviction above (entity 7
    // staged alone), so re-register it here.
    rig.register(other_entity);
    let (_staged_first, other_mesh) = stage_both(&rig, (&device, &queue), other_entity);
    rig.share_bind(
        &device,
        &other_mesh.mesh,
        "the second mesh's bind DAG takes",
    );
    rig.check(
        (&device, &queue),
        &other_mesh.mesh,
        &instances,
        (&bind_kept, &bind_ties),
        "the second mesh draws bind beside the first's posed share",
    );
    let (staged_mesh, other_mesh) = stage_both(&rig, (&device, &queue), other_entity);
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&kept, &ties),
        "the first mesh stays posed beside the second share",
    );
    rig.check(
        (&device, &queue),
        &other_mesh.mesh,
        &instances,
        (&kept, &ties),
        "the second mesh refreshes posed beside the first",
    );
}

/// Paged posed refresh (#385 follow-up): a paged share's pool
/// survives the posed re-share — only the bounds and LOD records
/// refit — so a paged host culls for the pose instead of staying
/// bind-culled, and its resident clusters stay resident.
#[test]
fn paged_posed_refresh_keeps_the_pool() {
    let name = "paged_posed_refresh_keeps_the_pool";
    let Some((device, queue)) = bench_device(name) else {
        return;
    };
    let rig = GateRig::new(&device, &queue, 7);
    let staged_mesh = rig.stage((&device, &queue), GateRig::identity());
    let set = cluster_dag_meshlets(&rig.fixture.dag, 1).expect("the DAG's clusters");
    let flat = meshlet_indices(&set);
    let budget = u64::try_from(flat.len()).expect("the words fit u64") * 8;
    assert!(
        rig.renderer.set_shared_paged_cluster_dag(
            &device,
            &staged_mesh.mesh,
            &rig.fixture.dag,
            budget,
        ),
        "the paged DAG takes"
    );
    let clusters = u32::try_from(set.meshlets.len()).expect("the clusters fit u32");
    for cluster in 0..clusters {
        assert!(
            rig.renderer.load_shared_cluster(&queue, &flat, cluster),
            "cluster {cluster} loads"
        );
    }
    let instances = posed_instances();
    let (bind_kept, bind_ties) = rig.bind_pairs(&instances);
    rig.check(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        (&bind_kept, &bind_ties),
        "paged bind records",
    );
    // Register and stage the stretch: the posed refit keeps the pool.
    rig.register(rig.entity);
    let stretch = stretch_palette();
    let staged_mesh = rig.stage((&device, &queue), stretch.clone());
    rig.check_posed(
        (&device, &queue),
        &staged_mesh.mesh,
        &instances,
        &stretch,
        &bind_kept,
        "paged posed records",
    );
    assert!(
        rig.renderer.shared_cluster_resident(0),
        "the pool survives the posed refit"
    );
    assert!(
        rig.renderer.shared_pool_used_words() > 0,
        "the pool words stay handed out"
    );
}
