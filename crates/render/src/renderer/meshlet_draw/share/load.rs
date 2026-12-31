//! The paged share's cluster loading (#385): loading, evicting and
//! addressing the clusters resident in the pool's word ranges.

use super::super::paged_index;
use super::{ClusterPool, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_DRAW_WORDS, TRIANGLE_CORNERS};
use crate::renderer::Renderer3D;

impl Renderer3D {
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
        let at = paged_index(&state.shared)?;
        let meshlet = state.shared[at].set.meshlets.get(cluster as usize)?;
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
        let Some(at) = paged_index(&state.shared) else {
            return false;
        };
        let shared = &mut state.shared[at];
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
    /// [`crate::meshlet_cull::MeshletGeometry::of_cluster_dag_paged`]). A no-op when nothing
    /// paged is shared or the cluster is not resident.
    pub fn evict_shared_cluster(&self, cluster: u32) {
        let mut state = self.meshlet_state();
        if let Some(at) = paged_index(&state.shared)
            && let Some(pool) = state.shared[at].pool.as_mut()
        {
            pool.release(cluster);
        }
    }

    /// Whether `cluster` is loaded in the shared paged pool.
    pub fn shared_cluster_resident(&self, cluster: u32) -> bool {
        let state = self.meshlet_state();
        paged_index(&state.shared)
            .and_then(|at| state.shared[at].pool.as_ref())
            .is_some_and(|pool| pool.is_resident(cluster))
    }

    /// Index words currently handed out of the shared pool (`0` when
    /// nothing paged is shared).
    pub fn shared_pool_used_words(&self) -> u32 {
        let state = self.meshlet_state();
        paged_index(&state.shared)
            .and_then(|at| state.shared[at].pool.as_ref())
            .map_or(0, ClusterPool::used_words)
    }
}
