//! The uploads of the shared batch's meshlets: their sharing, and a
//! cluster DAG's clusters as meshlets (#385).

use ornis_assets::cluster_dag::ClusterDag;
use ornis_assets::meshlets::MeshletSet;

use super::{SharedMeshlets, fits_mesh};
use crate::mesh::{Mesh, sphere_cluster_dag};
use crate::meshlet_cull::{DagWalkMode, MeshletGeometry};
use crate::renderer::Renderer3D;

impl Renderer3D {
    /// Uploads the clusters of `dag` as the meshlets of `mesh`, the shared
    /// batch's mesh (#385): the DAG of the mesh's finest level, whose
    /// vertices the mesh holds from vertex `0`
    /// ([`MeshletGeometry::of_cluster_dag`]: every cluster in the first
    /// meshlet level, the coarser levels empty). The culling then draws
    /// each listed instance's LOD cut of the DAG for the camera (see the
    /// module docs); only the instances the culler lists at the mesh's
    /// first level go through the meshlets, so a mesh of one level sends
    /// them all. Whether they took, as for
    /// [`set_shared_meshlets`](Self::set_shared_meshlets) (an empty or
    /// malformed DAG does not); when they do not, the previous meshlets
    /// stay shared.
    /// `ClusterDag::select` stays the CPU selection.
    ///
    /// A camera without a LOD scale (an orthographic one, a zero-sized
    /// target: see `meshlet_lod_scale`) does not cull the DAG: such frames
    /// keep the instance draw of the mesh's own LOD levels
    /// ([`MeshletDrawStatus::NoLodScale`](super::MeshletDrawStatus::NoLodScale)).
    // qual:api — public upload; the production hosts arm it through
    // `arm_sphere_meshlet_culling` (runner, shell viewport) and the DAG
    // pixel gates (`meshlet_dag_gpu`) share it directly.
    pub fn set_shared_cluster_dag(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        dag: &ClusterDag,
    ) -> bool {
        let levels = mesh.lods.len().max(1);
        let uploaded = MeshletGeometry::of_cluster_dag(device, dag, levels);
        self.share_meshlets(mesh, uploaded)
    }

    /// Arms the meshlet culling over the shared batch's sphere `mesh`
    /// (#385): the indirect batch, the culling itself, and the sphere's
    /// cluster DAG at `(sectors, stacks)` ([`sphere_cluster_dag`])
    /// shared for `mesh` — [`create_sphere_lods`](crate::create_sphere_lods)
    /// with this tessellation heading its chain, or
    /// [`create_sphere`](crate::create_sphere) alone. Whether the DAG
    /// took; the culling stays armed either way and falls back to the
    /// instance draw until a mesh it fits is shared.
    pub fn arm_sphere_meshlet_culling(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        radius: f32,
        sectors: u32,
        stacks: u32,
    ) -> bool {
        self.set_indirect_draw(true);
        self.set_meshlet_culling(true);
        let dag = sphere_cluster_dag(radius, sectors, stacks);
        self.set_shared_cluster_dag(device, mesh, &dag)
    }

    /// Whether the meshlet culling is on (the armed state, whatever
    /// the last frame drew): the present systems rebind a rebuilt
    /// shared mesh only while it holds.
    pub(crate) fn meshlet_culling_enabled(&self) -> bool {
        self.meshlet_state().enabled
    }

    /// Whether the meshlets shared for the batch are `mesh`'s
    /// ([`SharedMeshlets::of`]): a rebuilt shared mesh (new vertex
    /// buffer or levels) makes this false until the meshlets are
    /// shared for it again, and its frames keep the instance draw
    /// ([`MeshletDrawStatus::OtherMesh`]) meanwhile.
    pub(crate) fn shared_meshlets_match(&self, mesh: &Mesh) -> bool {
        self.meshlet_state()
            .shared
            .as_ref()
            .is_some_and(|shared| shared.of(mesh))
    }

    /// Whether the meshlet culling of a cluster DAG shared with
    /// [`set_shared_cluster_dag`](Self::set_shared_cluster_dag) walks the
    /// DAG's hierarchy from the root down, testing only the pairs of each
    /// instance's LOD cut, or tests every pair of a listed instance and a
    /// cluster (`MeshletCull::set_dag_walk`): the same pairs either way.
    /// Default [`DagWalkMode::Auto`]: the walk once enough pairs make it
    /// pay; [`DagWalkMode::Flat`] is the in-run reference of the frame A/B.
    // qual:api — public switch; the frame A/B (separate crate root) sets each arm's mode.
    pub fn set_meshlet_dag_walk(&self, mode: DagWalkMode) {
        self.meshlet_state().dag_walk = mode;
    }

    /// Whether the last frame's meshlet culling walked a cluster DAG's
    /// hierarchy (`MeshletCull::walked`): off under
    /// [`DagWalkMode::Flat`] or while [`DagWalkMode::Auto`] chose the pair
    /// test (see [`set_meshlet_dag_walk`](Self::set_meshlet_dag_walk)), without
    /// a DAG shared, and when the walk did not fit the device (the
    /// culling then tests every pair).
    // qual:api — public status; the frame A/B (separate crate root) checks it.
    pub fn meshlet_dag_walked(&self) -> bool {
        self.meshlet_state()
            .cull
            .as_ref()
            .is_some_and(crate::meshlet_cull::MeshletCull::walked)
    }

    /// Test-only readback of the counts of the last frame's hierarchy walk
    /// (`MeshletCull::walk_counts`): per pass its entries (the first's
    /// the listed instances times the seeds), the last the pairs the walk
    /// found; [`None`] when the frame did not
    /// walk ([`meshlet_dag_walked`](Self::meshlet_dag_walked)).
    // qual:api — the external consumer is the frame A/B (a separate crate root), invisible to the in-crate call graph.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn read_meshlet_walk_counts(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<Vec<u32>> {
        self.meshlet_state()
            .cull
            .as_ref()?
            .walk_counts(device, queue)
    }

    /// Shares `uploaded` — a geometry and the set it was uploaded from —
    /// as the meshlets of `mesh` when it fits the mesh; whether it did.
    /// When it does not, the previous meshlets stay: a refused upload
    /// changes nothing (frames of another mesh keep the instance draw,
    /// `MeshletDrawStatus::OtherMesh`).
    pub(in crate::renderer) fn share_meshlets(
        &self,
        mesh: &Mesh,
        uploaded: Option<(MeshletGeometry, MeshletSet)>,
    ) -> bool {
        let fitting = uploaded.filter(|(geometry, _)| fits_mesh(geometry, mesh));
        let Some((geometry, set)) = fitting else {
            return false;
        };
        self.meshlet_state().shared = Some(SharedMeshlets {
            geometry,
            vertices: mesh.vertex_buffer.clone(),
            lods: mesh.lods.clone(),
            set,
            stream_uniform: None,
        });
        true
    }
}
