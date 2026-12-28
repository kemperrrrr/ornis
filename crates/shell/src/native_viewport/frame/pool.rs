//! The paged meshlet pool's host side (#385): per frame, the widened
//! residency demand of the applied instances streams the sphere DAG's
//! clusters through the renderer's pool before the indirect batch is
//! prepared. Armed only by `ORNIS_MESHLET_POOL_BYTES` (see
//! `ViewportFrame::arm_meshlet_culling`); any demand the pool cannot
//! cover falls back to the whole DAG — never a stale slot.
//!
//! The flat index stream the clusters load from need not squat in
//! RAM: `ORNIS_MESHLET_POOL_FILE` points the pool at a stream file
//! read by range on demand ([`PayloadSource`]), written through on
//! first arm when absent or stale-sized; any failure keeps the
//! stream resident instead.

use glam::{Mat4, Vec3};
use ornis_render::{
    CLUSTER_LOD_THRESHOLD, DagView, PayloadSource, ResidencyTracker, demand, meshlet_lod_scale,
};

use super::ViewportFrame;

/// Host state of the paged pool: the sphere's DAG, each cluster's
/// word range in its flat index stream, the stream's source, and
/// the residency tracker under the env budget.
pub(super) struct PoolState {
    /// The DAG whose clusters the pool streams.
    dag: ornis_render::ClusterDag,
    /// Word range (first word, word count) of every cluster in the
    /// flat stream, in cluster order.
    ranges: Vec<(u32, u32)>,
    /// Where the flat stream lives: resident, or read from disk by
    /// range per load.
    source: PayloadSource,
    /// The LRU tracker deciding loads and evictions per frame.
    tracker: ResidencyTracker,
}

impl PoolState {
    /// A fresh pool state over `dag`/`ranges`/`source` under
    /// `budget_bytes`: the tracker starts empty, so the first frame
    /// loads its whole demand.
    pub(super) fn new(
        dag: ornis_render::ClusterDag,
        ranges: Vec<(u32, u32)>,
        source: PayloadSource,
        budget_bytes: u64,
    ) -> Self {
        Self {
            dag,
            ranges,
            source,
            tracker: ResidencyTracker::new(budget_bytes),
        }
    }
}

/// Environment variable naming the pool payload stream file (the
/// sibling ask of the budget's `ORNIS_MESHLET_POOL_BYTES`): the flat
/// little-endian `u32` index stream of the armed DAG.
const POOL_FILE_ENV: &str = "ORNIS_MESHLET_POOL_FILE";

/// The env-named payload stream file, when set and non-empty.
fn pool_file_path() -> Option<std::path::PathBuf> {
    let value = std::env::var(POOL_FILE_ENV).ok()?;
    let path = value.trim();
    (!path.is_empty()).then(|| std::path::PathBuf::from(path))
}

/// The payload source for an armed pool: the env-named stream file
/// when it opens (written through from `flat` on first arm) and
/// holds exactly `flat`'s words, the resident stream otherwise.
pub(super) fn pool_source(flat: Vec<u32>) -> PayloadSource {
    let Some(path) = pool_file_path() else {
        return PayloadSource::memory(flat);
    };
    match pool_source_file(&path, &flat) {
        Some(source) => source,
        None => {
            eprintln!(
                "shell viewport: pool payload file {} unusable; keeping the stream in RAM",
                path.display()
            );
            PayloadSource::memory(flat)
        }
    }
}

/// Opens the stream file at `path`, (re)writing it from `words`
/// when missing or stale-sized; [`None`] on any failure, or when
/// the file does not hold exactly `words`.
fn pool_source_file(path: &std::path::Path, words: &[u32]) -> Option<PayloadSource> {
    let fresh = PayloadSource::open_file(path)
        .ok()
        .filter(|source| source.word_count() == words.len());
    if let Some(source) = fresh {
        return Some(source);
    }
    PayloadSource::write_file(path, words).ok()?;
    let source = PayloadSource::open_file(path).ok()?;
    (source.word_count() == words.len()).then_some(source)
}

impl ViewportFrame {
    /// Streams this frame's residency demand into the paged pool
    /// (#385), before `sync_camera` prepares the batch: every
    /// instance's object-space eye widens into a demand the tracker
    /// loads (evicting the least-recently demanded first). Demand
    /// the budget cannot meet, instances the demand cannot cover
    /// (non-uniform scale — `DagView` assumes uniform), or a load
    /// that does not take, falls back to the whole DAG for the
    /// session: a non-resident cluster must never reach the draw.
    pub(super) fn apply_pool_demand(&mut self, view_proj: Mat4, eye: Vec3) {
        if self.pool.is_none() {
            return;
        }
        let Some(scale) = meshlet_lod_scale(view_proj, self.size.1, CLUSTER_LOD_THRESHOLD) else {
            return;
        };
        if !self
            .instances
            .iter()
            .all(|instance| uniform_scale(instance.model_matrix))
        {
            self.fallback_full_pool("non-uniformly scaled instances");
            return;
        }
        let pixels_per_unit = scale * CLUSTER_LOD_THRESHOLD;
        let views: Vec<DagView> = self
            .instances
            .iter()
            .map(|instance| DagView {
                eye: (instance.model_matrix.inverse() * eye.extend(1.0))
                    .truncate()
                    .to_array(),
                pixels_per_unit,
                threshold: CLUSTER_LOD_THRESHOLD,
            })
            .collect();
        let plan = {
            let Some(pool) = self.pool.as_mut() else {
                return;
            };
            let demanded = demand(&pool.dag, &views);
            pool.tracker.update(&pool.dag, &demanded)
        };
        if !plan.unmet.is_empty() {
            self.fallback_full_pool("demand exceeds the pool budget");
            return;
        }
        let loaded = {
            let Some(pool) = self.pool.as_ref() else {
                return;
            };
            let mut loaded = true;
            for &cluster in &plan.evict {
                self.renderer.evict_shared_cluster(cluster);
            }
            for &cluster in &plan.load {
                let Some(&(start, count)) = pool.ranges.get(cluster as usize) else {
                    loaded = false;
                    break;
                };
                let Some(words) =
                    PayloadSource::words(&pool.source, start as usize, count as usize)
                else {
                    loaded = false;
                    break;
                };
                if !self
                    .renderer
                    .load_shared_cluster_words(&self.queue, cluster, &words)
                    || !self.renderer.shared_cluster_resident(cluster)
                {
                    loaded = false;
                    break;
                }
            }
            loaded
        };
        if !loaded {
            self.fallback_full_pool("a demanded cluster did not load");
            return;
        }
        let tracker_bytes = self
            .pool
            .as_ref()
            .map_or(0, |pool| pool.tracker.resident_bytes());
        // Index words to bytes: the pool and the tracker account the
        // same payload in different units.
        if u64::from(self.renderer.shared_pool_used_words()) * (std::mem::size_of::<u32>() as u64)
            != tracker_bytes
        {
            self.fallback_full_pool("the pool disagrees with the tracker");
        }
    }

    /// Gives the pool up for this session (#385): clears the host
    /// state and arms the sphere's DAG whole, so the draw never reads
    /// a pool slot whose cluster was evicted.
    fn fallback_full_pool(&mut self, reason: &str) {
        eprintln!(
            "shell viewport: paged meshlet pool disabled ({reason}); arming the sphere DAG whole"
        );
        self.pool = None;
        self.renderer.arm_sphere_meshlet_culling(
            &self.device,
            &self.mesh,
            1.0,
            self.mesh_params.0,
            self.mesh_params.1,
        );
    }
}

/// Relative tolerance of [`uniform_scale`]'s axis-length comparison.
const SCALE_TOLERANCE: f32 = 0.01;

/// Whether `model` scales uniformly — the assumption the residency
/// demand makes (as `DagView` does): its three axes keep one length
/// (within [`SCALE_TOLERANCE]`), none of them zero.
fn uniform_scale(model: Mat4) -> bool {
    let (x, y, z) = (
        model.x_axis.truncate(),
        model.y_axis.truncate(),
        model.z_axis.truncate(),
    );
    let (lx, ly, lz) = (x.length(), y.length(), z.length());
    lx > 0.0 && (ly - lx).abs() <= SCALE_TOLERANCE * lx && (lz - lx).abs() <= SCALE_TOLERANCE * lx
}
