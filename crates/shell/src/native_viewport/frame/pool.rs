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
//! first arm when absent or stale (its header counts and checksums
//! the stream, and the pool compares the payload whole against the
//! resident stream before reusing it, so a same-sized foreign or
//! stale file is never mistaken for this DAG's; a foreign file
//! without the header is left untouched); any failure keeps the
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
/// when it opens (written through from `flat` on first arm), its
/// validated header counts exactly `flat`'s words and its payload
/// compares equal to `flat` whole, the resident stream otherwise.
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

/// The stream file at `path` for `words`: reused only when it
/// provably holds `words` — its validated header (magic, version,
/// count, checksum) counts exactly `words` AND its payload compares
/// equal to `words` whole (the resident stream is at hand at arm,
/// so the comparison costs one read of the file; the header alone
/// cannot tell this DAG's stream from another same-sized one's).
/// (Re)written when missing or stale — ours by magic but
/// wrong-sized, wrong-version, corrupt or holding another stream,
/// replaced by rename. [`None`] when the file is foreign (no
/// header of ours: left untouched), unusable, or still mismatches
/// after writing, so the caller keeps the stream resident.
fn pool_source_file(path: &std::path::Path, words: &[u32]) -> Option<PayloadSource> {
    match PayloadSource::open_file(path) {
        Ok(source)
            if source.word_count() == words.len()
                && source
                    .words(0, words.len())
                    .is_some_and(|held| held == words) =>
        {
            return Some(source);
        }
        Ok(_) => {}
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::Unsupported
            ) => {}
        Err(_) => return None,
    }
    PayloadSource::write_file(path, words).ok()?;
    let source = PayloadSource::open_file(path).ok()?;
    (source.word_count() == words.len()).then_some(source)
}

impl ViewportFrame {
    /// Streams this frame's residency demand into the paged pool
    /// (#385), before `sync_camera` prepares the batch: every
    /// instance's object-space eye widens into a demand the tracker
    /// loads (evicting the least-recently demanded first; a
    /// file-backed load reads synchronously — seek + `read_exact`
    /// under the source lock — inside this call, so the frame pays
    /// its demanded clusters' IO). Demand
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
                let Some(words) = pool.source.words(start as usize, count as usize) else {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A per-test stream path in the temp dir.
    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("ornis-pool-{}-{name}.bin", std::process::id()))
    }

    #[test]
    fn foreign_file_is_left_untouched() {
        let path = temp_path("foreign");
        let _ = std::fs::remove_file(&path);
        // Exactly the byte size a valid stream of these words would
        // occupy (header plus payload), other bytes: size alone must
        // never pass for the stream.
        let words = [10, 11, 12, 13];
        let foreign = vec![0xABu8; 16 + words.len() * 4];
        std::fs::write(&path, &foreign).expect("the foreign file writes");
        assert!(
            pool_source_file(&path, &words).is_none(),
            "a foreign file is no stream source"
        );
        assert_eq!(
            std::fs::read(&path).expect("the foreign file reads"),
            foreign,
            "and is left untouched"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn stale_stream_is_rewritten_not_reused() {
        let path = temp_path("stale");
        let _ = std::fs::remove_file(&path);
        let first = vec![10, 11, 12, 13];
        let second = vec![20, 21, 22, 23];
        PayloadSource::write_file(&path, &first).expect("the first stream writes");
        let source = pool_source_file(&path, &second).expect("the stale stream rewrites");
        assert_eq!(source.word_count(), second.len());
        assert_eq!(source.words(0, second.len()).as_deref(), Some(&second[..]));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_stream_is_written() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        let words = vec![5, 6, 7];
        let source = pool_source_file(&path, &words).expect("the missing stream writes");
        assert_eq!(source.words(0, words.len()).as_deref(), Some(&words[..]));
        let _ = std::fs::remove_file(&path);
    }
}
