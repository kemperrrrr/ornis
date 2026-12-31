//! The uploads of the shared meshes' meshlets: their sharing, and a
//! cluster DAG's clusters as meshlets (#385).

use ornis_assets::cluster_dag::{ClusterDag, DagSkin, JointMatrix};
use ornis_assets::meshlets::MeshletSet;

use super::{SharedMeshlets, fits_mesh};
use crate::mesh::{Mesh, sphere_cluster_dag};
use crate::meshlet_cull::{
    DagWalkMode, MeshletGeometry, TRIANGLE_CORNERS, cluster_dag_meshlets, meshlet_indices,
};

/// Bytes of one index word (a `u32`): pool offsets are in words, the
/// queue writes in bytes.
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
use crate::renderer::Renderer3D;

mod load;
mod pool;

pub(super) use pool::ClusterPool;

impl Renderer3D {
    /// Uploads the clusters of `dag` as the meshlets of `mesh`, one of
    /// the shared meshes (#385 — several may be shared at once, each
    /// matched by its own entry): the DAG of the mesh's finest level, whose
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
        self.share_meshlets(mesh, MeshletGeometry::of_cluster_dag(device, dag, levels))
    }

    /// [`Self::set_shared_cluster_dag`] under one pose: the LOD records
    /// and hierarchy refit (see [`MeshletGeometry::of_cluster_dag_posed`])
    /// instead of the bind ones, so the culling selects for the pose.
    /// Over a paged share of the same mesh (same topology) the pool
    /// carries over — only the bounds and LOD records refit (see
    /// `share_meshlets_posed`). Whether the posed DAG took;
    /// [`false`] keeps the previous share.
    // qual:allow(srp, max_parameters=6) reason: "the bind setter's device, mesh and DAG, plus positions, skin and palette: the one pose refit in one call"
    // qual:api — posed share entry; the animated host stage of #385 wires it per frame.
    pub fn set_shared_cluster_dag_posed(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        dag: &ClusterDag,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> bool {
        let levels = mesh.lods.len().max(1);
        let uploaded =
            MeshletGeometry::of_cluster_dag_posed(device, dag, levels, positions, skin, palette);
        self.share_meshlets_posed(mesh, uploaded)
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

    /// Arms the sphere's meshlet culling paged (#385): as
    /// [`arm_sphere_meshlet_culling`](Self::arm_sphere_meshlet_culling)
    /// at radius 1.0 (the placeholder sphere's), but the DAG's indices
    /// stream through a pool of `budget_bytes` instead of uploading
    /// whole. On success returns the DAG, its flat index stream
    /// (the [`meshlet_indices`] of its meshlets at the mesh's levels)
    /// and each cluster's word range in that stream (first word,
    /// word count, in cluster order) — the host drives the pool from
    /// them per frame ([`Self::load_shared_cluster`] under a
    /// `ResidencyTracker`, or [`Self::load_shared_cluster_words`]
    /// when the words come from a non-resident source such as a
    /// [`PayloadSource`](ornis_assets::cluster_dag::PayloadSource)
    /// file); [`None`] when the DAG was refused (the culling stays
    /// armed, as for the whole upload).
    #[allow(clippy::type_complexity)]
    pub fn arm_sphere_paged_meshlet_culling(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        sectors: u32,
        stacks: u32,
        budget_bytes: u64,
    ) -> Option<(ClusterDag, Vec<u32>, Vec<(u32, u32)>)> {
        self.set_indirect_draw(true);
        self.set_meshlet_culling(true);
        let dag = sphere_cluster_dag(1.0, sectors, stacks);
        if !self.set_shared_paged_cluster_dag(device, mesh, &dag, budget_bytes) {
            return None;
        }
        let set = cluster_dag_meshlets(&dag, mesh.lods.len().max(1))?;
        let mut ranges = Vec::with_capacity(set.meshlets.len());
        for meshlet in &set.meshlets {
            ranges.push((
                meshlet.triangle_offset * TRIANGLE_CORNERS,
                meshlet.triangle_count * TRIANGLE_CORNERS,
            ));
        }
        Some((dag, meshlet_indices(&set), ranges))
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
        let state = self.meshlet_state();
        super::shared_index(&state.shared, mesh).is_some()
    }

    /// Drops the shared meshlets when they are `mesh`'s, returning
    /// whether any stood: frames of `mesh` then draw through the
    /// instance path until a setter shares meshlets for it again
    /// (the animated refresh's fail-closed arm — never leave a
    /// previous pose's bounds culling a frame they do not bound),
    /// and the refreshed poses of the registrations refreshed for
    /// this mesh are forgotten with them, so a later re-share
    /// refits instead of resurrecting the dropped pose from the cache.
    pub(crate) fn drop_shared_meshlets(&self, mesh: &Mesh) -> bool {
        let stood = {
            let mut state = self.meshlet_state();
            match super::shared_index(&state.shared, mesh) {
                Some(at) => {
                    state.shared.remove(at);
                    true
                }
                None => false,
            }
        };
        if stood {
            self.clear_refreshed_poses_for(mesh);
        }
        stood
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
    /// `MeshletDrawStatus::OtherMesh`). A successful share forgets
    /// the refreshed poses of the registrations refreshed for this
    /// mesh (see `clear_refreshed_poses_for` in `meshes.rs`): the
    /// records the poses were uploaded into no longer stand.
    pub(in crate::renderer) fn share_meshlets(
        &self,
        mesh: &Mesh,
        uploaded: Option<(MeshletGeometry, MeshletSet)>,
    ) -> bool {
        let fitting = uploaded.filter(|(geometry, _)| fits_mesh(geometry, mesh));
        let Some((geometry, set)) = fitting else {
            return false;
        };
        let entry = SharedMeshlets {
            geometry,
            vertices: mesh.vertex_buffer.clone(),
            lods: mesh.lods.clone(),
            set,
            stream_uniform: None,
            pool: None,
        };
        let mut state = self.meshlet_state();
        match super::shared_index(&state.shared, mesh) {
            Some(at) => state.shared[at] = entry,
            None => state.shared.push(entry),
        }
        drop(state);
        self.clear_refreshed_poses_for(mesh);
        true
    }

    /// [`Self::share_meshlets`] for a posed re-share: when `mesh`'s
    /// current share is paged and the uploaded set has the same
    /// topology (the same DAG at the same levels poses to the same
    /// meshlets), the pool, the paged indices and draw buffers and
    /// the stream topology carry over — only the bounds and LOD
    /// records refit — so resident clusters stay resident and
    /// pointed at their slots. Otherwise the plain share (the pool
    /// resets), as for a bind share.
    pub(in crate::renderer) fn share_meshlets_posed(
        &self,
        mesh: &Mesh,
        uploaded: Option<(MeshletGeometry, MeshletSet)>,
    ) -> bool {
        let fitting = uploaded.filter(|(geometry, _)| fits_mesh(geometry, mesh));
        let Some((mut geometry, set)) = fitting else {
            return false;
        };
        let mut state = self.meshlet_state();
        let at = super::shared_index(&state.shared, mesh);
        let previous = at.map(|at| state.shared.remove(at));
        let carry = previous
            .as_ref()
            .is_some_and(|old| old.pool.is_some() && old.of(mesh) && same_topology(&old.set, &set));
        let (stream_uniform, pool) = match (previous, carry) {
            (Some(mut old), true) => {
                geometry.indices = old.geometry.indices.clone();
                geometry.draws = old.geometry.draws.clone();
                geometry.topology = old.geometry.topology.take();
                (old.stream_uniform.take(), old.pool.take())
            }
            _ => (None, None),
        };
        state.shared.push(SharedMeshlets {
            geometry,
            vertices: mesh.vertex_buffer.clone(),
            lods: mesh.lods.clone(),
            set,
            stream_uniform,
            pool,
        });
        state.entry.posed_uploads += 1;
        drop(state);
        self.clear_refreshed_poses_for(mesh);
        true
    }

    /// Shares `dag` as the meshlets of `mesh` into a paged index pool
    /// of `budget_bytes` (#385 residency streaming): the bounds and LOD
    /// records upload whole, the indices start unloaded and stream in
    /// per cluster ([`Self::load_shared_cluster`])
    /// under the host's residency budget
    /// (`ornis_assets::cluster_dag::ResidencyTracker`). Whether they
    /// took, as for [`set_shared_cluster_dag`](Self::set_shared_cluster_dag);
    /// a refused share keeps the previous meshlets (and pool) shared.
    /// No triangle-stream topology is uploaded for a paged geometry;
    /// enabling the stream later uploads it whole (and then draws every
    /// cluster regardless of residency).
    pub fn set_shared_paged_cluster_dag(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        dag: &ClusterDag,
        budget_bytes: u64,
    ) -> bool {
        let levels = mesh.lods.len().max(1);
        let Some((geometry, set, pool_words)) =
            MeshletGeometry::of_cluster_dag_paged(device, dag, levels, budget_bytes)
        else {
            return false;
        };
        let clusters = set.meshlets.len();
        self.share_meshlets(mesh, Some((geometry, set)))
            .then(|| self.install_pool(pool_words, clusters, mesh))
            .is_some()
    }

    /// Installs the paged pool of `pool_words` for `clusters` clusters
    /// on `mesh`'s just-shared meshlets: whether they are shared to
    /// install it on.
    fn install_pool(&self, pool_words: u32, clusters: usize, mesh: &Mesh) -> bool {
        let mut state = self.meshlet_state();
        match super::shared_index(&state.shared, mesh) {
            Some(at) => {
                state.shared[at].pool = Some(ClusterPool::new(pool_words, clusters));
                true
            }
            None => false,
        }
    }
}

/// Whether two meshlet sets have the same clusters and ranges (every
/// meshlet's vertex and triangle offsets and counts, and the level
/// ranges): bounds and cones may differ (a pose refit), the indices
/// do not.
fn same_topology(a: &MeshletSet, b: &MeshletSet) -> bool {
    a.levels == b.levels
        && a.meshlets.len() == b.meshlets.len()
        && a.meshlets.iter().zip(&b.meshlets).all(|(x, y)| {
            x.vertex_offset == y.vertex_offset
                && x.vertex_count == y.vertex_count
                && x.triangle_offset == y.triangle_offset
                && x.triangle_count == y.triangle_count
        })
}
