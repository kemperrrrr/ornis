// qual:allow(srp, file_length=330) reason: "the shared meshlet uploads, the paged pool slots and the paged-share guards the animated refresh reads are one sharing seam"
//! The uploads of the shared batch's meshlets: their sharing, and a
//! cluster DAG's clusters as meshlets (#385).

use ornis_assets::cluster_dag::{ClusterDag, DagSkin, JointMatrix};
use ornis_assets::meshlets::MeshletSet;

use super::{SharedMeshlets, fits_mesh};
use crate::mesh::{Mesh, sphere_cluster_dag};
use crate::meshlet_cull::{
    DagWalkMode, MESHLET_DRAW_WORDS, MeshletGeometry, TRIANGLE_CORNERS, cluster_dag_meshlets,
    meshlet_indices,
};

/// Bytes of one index word (a `u32`): pool offsets are in words, the
/// queue writes in bytes.
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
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
        self.share_meshlets(mesh, MeshletGeometry::of_cluster_dag(device, dag, levels))
    }

    /// [`Self::set_shared_cluster_dag`] under one pose: the LOD records
    /// and hierarchy refit (see [`MeshletGeometry::of_cluster_dag_posed`])
    /// instead of the bind ones, so the culling selects for the pose.
    /// Whether the posed DAG took; [`false`] keeps the previous share.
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
        self.meshlet_state()
            .shared
            .as_ref()
            .is_some_and(|shared| shared.of(mesh))
    }

    /// Whether the meshlets shared for the batch are paged (their
    /// indices stream through the pool
    /// [`set_shared_paged_cluster_dag`](Self::set_shared_paged_cluster_dag)
    /// installed): a posed re-upload uploads them whole and would
    /// silently reset the pool, so the animated refresh skips paged
    /// geometry instead of re-sharing over it.
    pub(crate) fn shared_is_paged(&self) -> bool {
        self.meshlet_state()
            .shared
            .as_ref()
            .is_some_and(|shared| shared.pool.is_some())
    }

    /// Drops the shared meshlets when they are `mesh`'s, returning
    /// whether any stood: frames of `mesh` then draw through the
    /// instance path until a setter shares meshlets for it again
    /// (the animated refresh's fail-closed arm — never leave a
    /// previous pose's bounds culling a frame they do not bound),
    /// and every registration's refreshed pose is forgotten with
    /// them, so a later re-share refits instead of resurrecting the
    /// dropped pose from the cache.
    pub(crate) fn drop_shared_meshlets(&self, mesh: &Mesh) -> bool {
        let stood = {
            let mut state = self.meshlet_state();
            let stood = state.shared.as_ref().is_some_and(|shared| shared.of(mesh));
            if stood {
                state.shared = None;
            }
            stood
        };
        if stood {
            self.clear_refreshed_poses();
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
    /// every entry registration's refreshed pose (see
    /// `clear_refreshed_poses` in `meshes.rs`): the records the pose
    /// was uploaded into no longer stand.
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
            pool: None,
        });
        self.clear_refreshed_poses();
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
            .then(|| self.install_pool(pool_words, clusters))
            .is_some()
    }

    /// Installs the paged pool of `pool_words` for `clusters` clusters
    /// on the just-shared meshlets: whether a paged geometry is
    /// shared to install it on.
    fn install_pool(&self, pool_words: u32, clusters: usize) -> bool {
        self.meshlet_state().shared.as_mut().is_some_and(|shared| {
            shared.pool = Some(ClusterPool::new(pool_words, clusters));
            true
        })
    }

    /// Loads `cluster`'s indices into its pool slot and patches its
    /// draw template's `first_index` to the slot offset (#385):
    /// `flat_indices` is the shared set's index stream
    /// ([`crate::meshlet_cull::meshlet_indices`]).
    /// Whether the cluster is resident afterwards (already resident:
    /// a no-op `true`); `false` when nothing paged is shared, the
    /// cluster is outside the set or `flat_indices`, or no pool hole
    /// fits it (evict first).
    pub fn load_shared_cluster(
        &self,
        queue: &wgpu::Queue,
        flat_indices: &[u32],
        cluster: u32,
    ) -> bool {
        let Some(words) = self
            .shared_cluster_range(cluster)
            .and_then(|(start, count)| flat_indices.get(start..start + count))
        else {
            return false;
        };
        self.load_cluster_words(queue, cluster, words)
    }

    /// [`Self::load_shared_cluster`] with the cluster's words already
    /// sourced: a host whose flat stream is not resident (a
    /// [`PayloadSource`](ornis_assets::cluster_dag::PayloadSource)
    /// file, say) reads the cluster's range itself and hands the
    /// words here. Whether the cluster is resident afterwards, as
    /// for [`Self::load_shared_cluster`]; `false` also when `words`
    /// is not the cluster's word count.
    pub fn load_shared_cluster_words(
        &self,
        queue: &wgpu::Queue,
        cluster: u32,
        words: &[u32],
    ) -> bool {
        self.load_cluster_words(queue, cluster, words)
    }

    /// The word range (first word, word count) of `cluster` in the
    /// shared set's flat index stream, or [`None`] when nothing is
    /// shared or the cluster is outside the set.
    fn shared_cluster_range(&self, cluster: u32) -> Option<(usize, usize)> {
        let state = self.meshlet_state();
        let meshlet = state.shared.as_ref()?.set.meshlets.get(cluster as usize)?;
        let start = meshlet.triangle_offset as usize * TRIANGLE_CORNERS as usize;
        let count = meshlet.triangle_count as usize * TRIANGLE_CORNERS as usize;
        Some((start, count))
    }

    /// Loads `cluster`'s `words` into its pool slot and patches its
    /// draw template (the shared core of
    /// [`Self::load_shared_cluster`] and
    /// [`Self::load_shared_cluster_words`]).
    fn load_cluster_words(&self, queue: &wgpu::Queue, cluster: u32, words: &[u32]) -> bool {
        let mut state = self.meshlet_state();
        let Some(shared) = state.shared.as_mut() else {
            return false;
        };
        let Some(meshlet) = shared.set.meshlets.get(cluster as usize) else {
            return false;
        };
        if words.len() != meshlet.triangle_count as usize * TRIANGLE_CORNERS as usize {
            return false;
        }
        let Ok(word_count) = u32::try_from(words.len()) else {
            return false;
        };
        let Some(pool) = shared.pool.as_mut() else {
            return false;
        };
        if pool.is_resident(cluster) {
            return true;
        }
        let Some(offset) = pool.alloc(cluster, word_count) else {
            return false;
        };
        queue.write_buffer(
            &shared.geometry.indices,
            u64::from(offset) * WORD_BYTES,
            bytemuck::cast_slice(words),
        );
        let template = (u64::from(cluster) * MESHLET_DRAW_WORDS as u64 + 2) * WORD_BYTES;
        queue.write_buffer(
            &shared.geometry.draws,
            template,
            bytemuck::cast_slice(&[offset]),
        );
        // The staged culling pasted the template into its draw buffer
        // when it was first recorded; the patched `first_index` only
        // reaches the draws from here on a recopy. Invalidated under
        // the held state lock (a helper would relock it).
        if let Some(cull) = state.cull.as_mut() {
            cull.invalidate_template();
        }
        true
    }

    /// Drops `cluster` from the pool (its slot returns to the free
    /// list; the template keeps pointing at the slot until another
    /// cluster loads there — see
    /// [`MeshletGeometry::of_cluster_dag_paged`]). A no-op when nothing
    /// paged is shared or the cluster is not resident.
    pub fn evict_shared_cluster(&self, cluster: u32) {
        let mut state = self.meshlet_state();
        let Some(shared) = state.shared.as_mut() else {
            return;
        };
        if let Some(pool) = shared.pool.as_mut() {
            pool.release(cluster);
        }
    }

    /// Whether `cluster` is loaded in the shared paged pool.
    pub fn shared_cluster_resident(&self, cluster: u32) -> bool {
        self.meshlet_state()
            .shared
            .as_ref()
            .and_then(|shared| shared.pool.as_ref())
            .is_some_and(|pool| pool.is_resident(cluster))
    }

    /// Index words currently handed out of the shared pool (`0` when
    /// nothing paged is shared).
    pub fn shared_pool_used_words(&self) -> u32 {
        self.meshlet_state()
            .shared
            .as_ref()
            .and_then(|shared| shared.pool.as_ref())
            .map_or(0, ClusterPool::used_words)
    }
}

/// The paged index pool behind a shared DAG geometry (#385): the free
/// word ranges of the geometry's indices buffer and where each
/// cluster's indices currently live. Allocations are best-fit;
/// releases merge neighbours, so a fully evicted pool is one hole
/// again.
pub(crate) struct ClusterPool {
    /// Word offset and length handed to each cluster slot.
    slots: Vec<Option<(u32, u32)>>,
    /// Free ranges, disjoint and sorted by offset.
    free: Vec<(u32, u32)>,
    /// Words currently handed out.
    used_words: u32,
}

impl ClusterPool {
    /// An empty pool of `capacity_words` for `clusters` clusters.
    fn new(capacity_words: u32, clusters: usize) -> Self {
        Self {
            slots: vec![None; clusters],
            free: vec![(0, capacity_words)],
            used_words: 0,
        }
    }

    /// Whether `cluster` holds a slot.
    fn is_resident(&self, cluster: u32) -> bool {
        matches!(self.slots.get(cluster as usize), Some(Some(_)))
    }

    /// Words currently handed out.
    fn used_words(&self) -> u32 {
        self.used_words
    }

    /// Hands `cluster` the smallest free range holding `words` and
    /// returns its offset; `None` when no hole fits (or the slot is
    /// taken or outside the pool).
    fn alloc(&mut self, cluster: u32, words: u32) -> Option<u32> {
        let index = cluster as usize;
        if index >= self.slots.len() || self.slots[index].is_some() {
            return None;
        }
        if words == 0 {
            self.slots[index] = Some((0, 0));
            return Some(0);
        }
        let hole = self
            .free
            .iter()
            .enumerate()
            .filter(|&(_, &(_, len))| len >= words)
            .min_by_key(|&(_, &(_, len))| len)
            .map(|(hole, _)| hole)?;
        let (offset, len) = self.free[hole];
        if len == words {
            self.free.remove(hole);
        } else {
            self.free[hole] = (offset + words, len - words);
        }
        self.slots[index] = Some((offset, words));
        self.used_words += words;
        Some(offset)
    }

    /// Returns `cluster`'s range to the free list, merging neighbours
    /// (a release of a non-resident cluster is a no-op).
    fn release(&mut self, cluster: u32) {
        let Some((offset, len)) = self.slots.get_mut(cluster as usize).and_then(Option::take)
        else {
            return;
        };
        self.used_words -= len;
        let at = self.free.partition_point(|&(off, _)| off < offset);
        self.free.insert(at, (offset, len));
        if at + 1 < self.free.len() && self.free[at].0 + self.free[at].1 == self.free[at + 1].0 {
            let (_, next_len) = self.free.remove(at + 1);
            self.free[at].1 += next_len;
        }
        if at > 0 && self.free[at - 1].0 + self.free[at - 1].1 == self.free[at].0 {
            let (_, len) = self.free.remove(at);
            self.free[at - 1].1 += len;
        }
    }
}
