//! A cluster DAG as meshlet geometry (#385): every cluster of an
//! `ornis_assets::cluster_dag::ClusterDag` in the first level, its LOD
//! records after the meshlet bounds, so the kernel's pair test draws each
//! listed instance's LOD cut of the DAG.
//!
//! The clusters index the DAG's source vertices: the mesh drawn through
//! them holds those vertices from vertex `0` (its finest level, the one
//! the DAG was built from). The coarser levels of such a mesh, when it has
//! any, are empty meshlet levels: their instances keep the instance draw
//! (the renderer culls only the first level through meshlets), so a mesh
//! of one level sends every instance through the DAG.

use ornis_assets::cluster_dag::{ClusterDag, ClusterLod, DagSkin, GpuBvh, JointMatrix};
use ornis_assets::meshlets::MeshletSet;
use wgpu::util::DeviceExt;

use super::{MESHLET_DRAW_WORDS, MeshletGeometry, meshlet_count, meshlet_draws};

/// Bytes of one index word (a `u32`).
const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;

use crate::cluster_lod::lod_scale_of;
use crate::detail_cull::perspective;
use seeds::walk_seeds;

/// The largest simplification error a drawn cluster may show, in pixels:
/// the renderer's LOD threshold (#385, one pixel).
pub const CLUSTER_LOD_THRESHOLD: f32 = 1.0;

/// The [`MeshletView::lod_scale`](super::MeshletView::lod_scale) of
/// `view_proj` for a target `height` pixels tall and clusters whose error
/// stays within `threshold` pixels ([`CLUSTER_LOD_THRESHOLD`] in the
/// renderer); [`None`] when there is none to give.
///
/// The pixels one unit covers at distance one come from the
/// view-projection's vertical scale (`crate::detail_cull::perspective`):
/// its clip-`y` row with the component along the clip-`w` row removed, so
/// a TAA jitter or an off-centre projection (a `y` row that also reads the
/// depth) changes nothing, over the length of the clip-`w` row. For a
/// perspective projection that is `1 / tan(fov_y / 2)`
/// (`ornis_render::cluster_lod::cluster_lod_scale` from the field of
/// view).
///
/// [`None`] for an orthographic projection (its `w` row ignores the
/// position): the LOD test divides the error by the distance, which such
/// a projection does not. Also [`None`] for a scale that is not finite
/// and positive (a zero height, a threshold of zero or below, a singular
/// or non-finite matrix). A DAG's geometry is not culled without a scale
/// (`MeshletCull::stage`), so no frame falls back to the DAG's roots.
#[must_use]
pub fn meshlet_lod_scale(view_proj: glam::Mat4, height: u32, threshold: f32) -> Option<f32> {
    let (_, y_scale) = perspective(&view_proj)?;
    let scale = lod_scale_of(y_scale as f32, height as f32, threshold);
    (scale.is_finite() && scale > 0.0).then_some(scale)
}

/// The meshlets of `dag` as a set of `levels` levels (at least one): every
/// cluster in the first, in cluster order (so meshlet `i` is cluster `i`),
/// the others empty; [`None`] when the clusters pass `u32` indices.
#[must_use]
pub fn cluster_dag_meshlets(dag: &ClusterDag, levels: usize) -> Option<MeshletSet> {
    let clusters = dag.clusters();
    let end = u32::try_from(clusters.meshlets.len()).ok()?;
    let mut ranges: Vec<_> = std::iter::repeat_n(end..end, levels.max(1)).collect();
    ranges[0].start = 0;
    Some(MeshletSet {
        levels: ranges,
        ..clusters.clone()
    })
}

impl MeshletGeometry {
    /// Uploads the clusters of `dag` as [`cluster_dag_meshlets`]`(dag,
    /// levels)` with the LOD records `words` after the bounds and the
    /// hierarchy `bvh`: the shared tail of the bind and posed uploads.
    fn upload_cluster_dag(
        device: &wgpu::Device,
        dag: &ClusterDag,
        levels: usize,
        words: Vec<f32>,
        bvh: &GpuBvh,
    ) -> Option<(Self, MeshletSet)> {
        let set = cluster_dag_meshlets(dag, levels).filter(meshlets_in_bounds)?;
        meshlet_count(&set)?;
        let mut geometry = Self::upload(device, &set, &words)?;
        geometry.tree = DagTree::upload(device, bvh);
        Some((geometry, set))
    }

    /// Uploads the clusters of `dag` as [`cluster_dag_meshlets`]`(dag,
    /// levels)` with their LOD records (`ClusterDag::gpu_lods`) after the
    /// bounds: the kernel then keeps a pair only when the instance's LOD
    /// cut for the view's eye ([`super::MeshletView::lod_scale`]) holds
    /// the cluster. The geometry and the set it was made of (built once:
    /// the renderer keeps it for the triangle stream); [`None`] where
    /// [`Self::new`] gives none (an empty DAG), the set does not fit `u32`
    /// indices, or the clusters are malformed (`meshlets_in_bounds`; a
    /// DAG from `ornis-assets` never is).
    #[must_use]
    pub fn of_cluster_dag(
        device: &wgpu::Device,
        dag: &ClusterDag,
        levels: usize,
    ) -> Option<(Self, MeshletSet)> {
        Self::upload_cluster_dag(device, dag, levels, dag.gpu_lods(), &dag.gpu_bvh())
    }

    /// Uploads the clusters of `dag` as [`cluster_dag_meshlets`]`(dag,
    /// levels)` with posed LOD records and hierarchy (`posed_lods` and
    /// `posed_gpu_bvh` under `palette`): one pose, refit on the CPU and
    /// uploaded whole, so the kernel's selection follows the pose. The
    /// indices and vertices stay the bind ones (skinning happens in the
    /// vertex stage). [`None`] where [`Self::of_cluster_dag`] gives
    /// none or the pose inputs fail closed.
    // qual:allow(srp, max_parameters=6) reason: "the device, the DAG and its level count upload the bind data; positions, skin and palette are the one pose, refit in one call"
    #[must_use]
    pub fn of_cluster_dag_posed(
        device: &wgpu::Device,
        dag: &ClusterDag,
        levels: usize,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> Option<(Self, MeshletSet)> {
        let posed = dag.posed_lods(positions, skin, palette)?;
        let words: Vec<f32> = posed.iter().flat_map(ClusterLod::gpu_record).collect();
        let bvh = dag.posed_gpu_bvh(positions, skin, palette)?;
        Self::upload_cluster_dag(device, dag, levels, words, &bvh)
    }

    /// Uploads the clusters of `dag` as [`cluster_dag_meshlets`]`(dag,
    /// levels)` into a paged index pool of `budget_bytes` (the
    /// residency streaming of #385): the bounds and LOD records upload
    /// whole, but the indices buffer is the budget-sized pool and
    /// starts empty — a cluster's indices are written into their pool
    /// slot only when loaded (`Renderer3D::load_shared_cluster`), with
    /// the draw template's `first_index` patched to the slot offset.
    /// The pool's word count rides along (its capacity, for the
    /// caller's slot bookkeeping). [`None`] where
    /// [`Self::of_cluster_dag`] gives none, or the budget holds not
    /// one index word.
    ///
    /// The geometry must only be culled once every cluster the culling
    /// may keep is resident (the host loads the frame's residency
    /// demand first; see `ornis_assets::cluster_dag::residency`): a
    /// non-resident cluster's template still points at its last slot,
    /// whose contents belong to whatever loaded there since.
    #[must_use]
    pub fn of_cluster_dag_paged(
        device: &wgpu::Device,
        dag: &ClusterDag,
        levels: usize,
        budget_bytes: u64,
    ) -> Option<(Self, MeshletSet, u32)> {
        let set = cluster_dag_meshlets(dag, levels).filter(meshlets_in_bounds)?;
        meshlet_count(&set)?;
        let (pool_words, pool_bytes) = paged_pool(budget_bytes)?;
        // The whole upload, with its indices buffer swapped for the
        // empty pool and its draw template zeroed at `first_index`
        // (patched per load; see the doc above).
        let (index_usage, draws_usage) = paged_usages();
        let mut geometry = Self::upload(device, &set, &dag.gpu_lods())?;
        geometry.indices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("meshlet indices (paged)"),
            size: pool_bytes,
            usage: index_usage,
            mapped_at_creation: false,
        });
        let mut draws = meshlet_draws(&set);
        draws
            .iter_mut()
            .skip(2)
            .step_by(MESHLET_DRAW_WORDS)
            .for_each(|word| *word = 0);
        geometry.draws = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("meshlet draws (paged)"),
            contents: bytemuck::cast_slice(&draws),
            usage: draws_usage,
        });
        geometry.tree = DagTree::upload(device, &dag.gpu_bvh());
        Some((geometry, set, pool_words))
    }

    /// Whether this geometry carries LOD records (a DAG's): its culling
    /// needs a view with a LOD cut ([`has_lod_cut`]).
    pub(crate) fn has_cluster_lod(&self) -> bool {
        self.lod_first > 0
    }
}

/// A cluster DAG's hierarchy on the device (`ClusterDag::gpu_bvh`): the
/// meshlet culling walks it from its seeds (see `seeds`) down instead of
/// testing every pair of a listed instance and a cluster
/// (`MeshletCull::set_dag_walk`).
pub(crate) struct DagTree {
    /// The nodes' links, the leaves' members, then at word
    /// [`Self::seeds_at`] the seed count and the seeds, then the node
    /// records' bits: the walk copies them to the head of its walk buffer
    /// (a walk stage binds the eight storage buffers it may already).
    pub(crate) words: wgpu::Buffer,
    /// Words of [`Self::words`].
    pub(crate) len: u32,
    /// The word of the seed count in [`Self::words`].
    pub(crate) seeds_at: u32,
    /// Entries per instance of each walk pass at most: the seeds, then
    /// the nodes of each depth below theirs.
    pub(crate) widths: Vec<u32>,
}

impl DagTree {
    /// Uploads `bvh` with its seeds; [`None`] unless it has one root,
    /// node `0`, or when its words pass `u32` indices — the culling then
    /// tests every pair.
    fn upload(device: &wgpu::Device, bvh: &GpuBvh) -> Option<Self> {
        let rooted = bvh.widths.first() == Some(&1) && !bvh.nodes.is_empty();
        let (seeds, widths) = walk_seeds(&bvh.widths, &bvh.tree).filter(|_| rooted)?;
        let seeds_at = u32::try_from(bvh.tree.len()).ok()?;
        let words = hierarchy_words(bvh, &seeds);
        let len = u32::try_from(words.len()).ok()?;
        let words = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("cluster DAG hierarchy"),
            contents: bytemuck::cast_slice(&words),
            usage: wgpu::BufferUsages::COPY_SRC,
        });
        Some(Self {
            words,
            len,
            seeds_at,
            widths,
        })
    }
}

/// The words of `bvh` with its `seeds` as the walk reads them (see
/// [`DagTree::words`]): the tree, the seed count, the seeds, then the node
/// records' bits.
fn hierarchy_words(bvh: &GpuBvh, seeds: &[u32]) -> Vec<u32> {
    let mut words = bvh.tree.clone();
    words.push(seeds.len() as u32);
    words.extend(seeds);
    words.extend(bvh.nodes.iter().map(|word| word.to_bits()));
    words
}

/// The paged buffers' usages: the indices are read by the culling's
/// indirect draw and written by the host per load; the draws template
/// is copied into the indirect buffer when the geometry is staged or
/// a load has patched it, and written by the host per load.
fn paged_usages() -> (wgpu::BufferUsages, wgpu::BufferUsages) {
    (
        super::INDEX_USAGE | wgpu::BufferUsages::COPY_DST,
        wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
    )
}

/// The paged pool's shape under `budget_bytes`: its index words and
/// their byte size; [`None`] when the budget holds not one word.
fn paged_pool(budget_bytes: u64) -> Option<(u32, u64)> {
    let words = u32::try_from(budget_bytes / WORD_BYTES).ok()?;
    (words > 0).then_some((words, u64::from(words) * WORD_BYTES))
}

/// Whether every meshlet of `set` lies within its arrays, so
/// [`super::meshlet_indices`] can flatten it: its triangles in
/// `set.triangles`, its `vertex_count` vertices in `set.vertices`, and
/// every local vertex of its triangles among those.
#[must_use]
pub(crate) fn meshlets_in_bounds(set: &MeshletSet) -> bool {
    set.meshlets.iter().all(|meshlet| {
        let triangles = set
            .triangles
            .get(meshlet.triangle_offset as usize..)
            .and_then(|tail| tail.get(..meshlet.triangle_count as usize));
        let vertices = set
            .vertices
            .get(meshlet.vertex_offset as usize..)
            .and_then(|tail| tail.get(..meshlet.vertex_count as usize));
        triangles
            .zip(vertices)
            .is_some_and(|(triangles, vertices)| {
                triangles
                    .iter()
                    .flatten()
                    .all(|&local| usize::from(local) < vertices.len())
            })
    })
}

/// Whether a cluster DAG's geometry can be culled under `view`: a finite
/// eye and a finite LOD scale of zero or more. The host checks it before a
/// DAG frame, so the kernel's LOD test never sees a NaN or an infinity it
/// would have to rely on (WGSL lets an implementation assume there are
/// none).
#[must_use]
pub(crate) fn has_lod_cut(view: &super::MeshletView) -> bool {
    let scale = view
        .lod_scale
        .filter(|scale| scale.is_finite() && *scale >= 0.0);
    view.eye.is_finite() && scale.is_some()
}

/// Whether `geometry` can be culled under `view`: geometry without LOD
/// records always, a DAG's only under a LOD cut ([`has_lod_cut`]).
#[must_use]
pub(crate) fn culls_under(geometry: &MeshletGeometry, view: &super::MeshletView) -> bool {
    !geometry.has_cluster_lod() || has_lod_cut(view)
}

mod seeds;
#[cfg(test)]
mod tests;
