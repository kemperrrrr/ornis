//! Cluster residency streaming (#385): which clusters' index payloads
//! are on the device, under a byte budget, and which of them a frame
//! needs loaded before it can draw.
//!
//! A cluster's payload is its triangles' indices in the meshlet index
//! stream (`ornis_render::meshlet_indices`): three `u32`s per triangle.
//! The bounds and LOD records every cluster also uploads are small and
//! stay resident; the payload is the bulk a stream pays per cluster.
//!
//! ## Demand
//!
//! [`demand`] is the set of clusters a frame may draw: every cluster
//! whose own error may show at a widened threshold and whose parent's
//! error may still show at the narrowed one — a superset of the cut
//! [`ClusterDag::select`](super::ClusterDag::select) makes for the same
//! views, widened past the GPU pair test's keep band (the kernel leans
//! toward keeping a cluster within rounding of the threshold, so it can
//! draw a cluster the CPU cut of the same view rejects). A host that
//! loads all of demand before culling therefore never draws through a
//! cluster that is not resident. The widening assumes the views the way
//! `select` does (see [`DagView`](super::DagView)): uniformly scaled
//! instances, eye in object space per instance.
//!
//! ## Tracking
//!
//! [`ResidencyTracker`] keeps the resident set under a byte budget:
//! [`update`](ResidencyTracker::update) touches the demanded clusters,
//! loads what fits in demand order, and otherwise evicts the
//! least-recently demanded non-demanded clusters (LRU) until the rest
//! fits. What still does not fit — a cluster larger than the budget, or
//! demand over budget with nothing left to evict — is reported `unmet`:
//! the caller must not cull through it (draw the coarser cut instead —
//! residency-aware selection is a later step), never a silent hole.
//! The plan is a recipe: execute `evict` first (frees pool slots), then
//! `load` (`update` already counts them resident).
//!
//! ## Payloads
//!
//! Loading a cluster reads its slice of the DAG's flat index stream
//! (words `3 * triangle_offset`, `3 * triangle_count` per cluster):
//! [`PayloadSource`] is that stream's home — resident in RAM, or a
//! stream file read by range on demand, so a DAG larger than RAM
//! still streams through the pool. A host that cannot source a
//! demanded cluster falls back whole, as for `unmet` above.

use std::collections::BTreeSet;

use super::{ClusterDag, DagView};

/// Bytes one cluster's payload costs per triangle: three `u32` indices.
const INDEX_BYTES_PER_TRIANGLE: u64 = 12;

/// Bytes of one index word (a `u32`) in a flat stream.
#[cfg(not(target_arch = "wasm32"))]
const WORD_BYTES: usize = 4;

/// Fraction of a view's threshold [`demand`] widens on both sides of
/// the cut: far above the GPU pair test's keep band and instance
/// transform rounding, so demand covers every cluster the kernel may
/// keep for the same views.
pub const DEMAND_MARGIN: f32 = 0.25;

/// Bytes of `cluster`'s index payload on the device; `0` outside the
/// DAG.
#[must_use]
pub fn payload_bytes(dag: &ClusterDag, cluster: u32) -> u64 {
    dag.clusters
        .meshlets
        .get(cluster as usize)
        .map_or(0, |meshlet| {
            u64::from(meshlet.triangle_count) * INDEX_BYTES_PER_TRIANGLE
        })
}

/// Bytes of the whole DAG's index payload: what residency at budget
/// `total_payload_bytes` (or above) always fits.
#[must_use]
pub fn total_payload_bytes(dag: &ClusterDag) -> u64 {
    dag.clusters
        .meshlets
        .iter()
        .map(|meshlet| u64::from(meshlet.triangle_count) * INDEX_BYTES_PER_TRIANGLE)
        .sum()
}

/// The clusters any of `views` may draw (see the module docs):
/// deduplicated, in first-seen order — the priority a tracker loads
/// them in when the budget is short. `views` are per-instance views
/// (the eye in each instance's object space), normally widened by
/// [`DEMAND_MARGIN`] inside.
#[must_use]
pub fn demand(dag: &ClusterDag, views: &[DagView]) -> Vec<u32> {
    let mut seen = vec![false; dag.lods.len()];
    let mut out = Vec::new();
    for view in views {
        let shows = view.threshold * (1.0 + DEMAND_MARGIN);
        let hides = view.threshold * (1.0 - DEMAND_MARGIN);
        for (index, lod) in dag.lods.iter().enumerate() {
            if seen[index]
                || view.projected_error(&lod.own) > shows
                || view.projected_error(&lod.parent) <= hides
            {
                continue;
            }
            seen[index] = true;
            if let Ok(cluster) = u32::try_from(index) {
                out.push(cluster);
            }
        }
    }
    out
}

/// Where a DAG's flat cluster index stream lives host-side: the
/// payloads a paged pool loads on demand, one cluster at a time by
/// word range. [`Memory`](PayloadSource::Memory) keeps the whole
/// stream resident; the file source reads each demanded range from a
/// stream file (little-endian `u32` words, as
/// [`write_file`](PayloadSource::write_file) writes them) so the
/// stream itself need not fit in RAM.
#[derive(Debug)]
pub enum PayloadSource {
    /// The whole flat stream, resident.
    Memory(Vec<u32>),
    /// A stream file read by word range on demand. Unavailable on
    /// wasm32 (no filesystem behind the viewport there).
    #[cfg(not(target_arch = "wasm32"))]
    File(std::sync::Mutex<std::fs::File>),
}

impl PayloadSource {
    /// A source holding `words` resident.
    #[must_use]
    pub fn memory(words: Vec<u32>) -> Self {
        Self::Memory(words)
    }

    /// Opens the stream file at `path` for reads by word range.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_file(path: &std::path::Path) -> std::io::Result<Self> {
        Ok(Self::File(std::sync::Mutex::new(std::fs::File::open(
            path,
        )?)))
    }

    /// Writes `words` as a stream file at `path` (little-endian
    /// `u32`s, creating or truncating), for
    /// [`open_file`](Self::open_file).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_file(path: &std::path::Path, words: &[u32]) -> std::io::Result<()> {
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        std::fs::write(path, bytes)
    }

    /// Words in the stream, whole words only (`0` for an unreadable
    /// file).
    #[must_use]
    pub fn word_count(&self) -> usize {
        match self {
            Self::Memory(words) => words.len(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(file) => {
                let file = file.lock().unwrap_or_else(|e| e.into_inner());
                let bytes = file.metadata().map_or(0, |m| m.len());
                usize::try_from(bytes / (WORD_BYTES as u64)).unwrap_or(usize::MAX)
            }
        }
    }

    /// The `count` words at `start`, or [`None`] outside the stream.
    #[must_use]
    pub fn words(&self, start: usize, count: usize) -> Option<Vec<u32>> {
        self.words_at(start, count, self.word_count())
    }

    /// The range check and the slice/stream read behind
    /// [`words`](Self::words), against a pre-read `total` word count:
    /// logic only — the stream file is read inline (never a sibling
    /// call), so the bounds `if` and the dispatch `match` stay one
    /// operation.
    fn words_at(&self, start: usize, count: usize, total: usize) -> Option<Vec<u32>> {
        let end = start.checked_add(count)?;
        if end > total {
            return None;
        }
        match self {
            Self::Memory(words) => words.get(start..end).map(<[u32]>::to_vec),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(file) => {
                use std::io::{Read, Seek, SeekFrom};
                let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
                file.seek(SeekFrom::Start((start * WORD_BYTES) as u64))
                    .ok()?;
                let mut bytes = vec![0u8; count * WORD_BYTES];
                file.read_exact(&mut bytes).ok()?;
                Some(
                    bytes
                        .chunks_exact(WORD_BYTES)
                        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                        .collect(),
                )
            }
        }
    }
}

/// What one [`ResidencyTracker::update`] decided: clusters to make
/// resident now, clusters to drop first (their pool slots), and demand
/// that could not be made resident (the caller falls back — see the
/// module docs).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResidencyPlan {
    /// Clusters to load (execute after `evict`).
    pub load: Vec<u32>,
    /// Resident clusters to evict (execute first).
    pub evict: Vec<u32>,
    /// Demanded clusters that could not be made resident.
    pub unmet: Vec<u32>,
}

/// The resident set of one DAG under a byte budget (see the module
/// docs). Sized lazily to the DAG it first sees; a tracker fed another
/// DAG only grows.
#[derive(Debug, Clone)]
pub struct ResidencyTracker {
    /// Byte budget for resident payloads.
    budget_bytes: u64,
    /// Payload bytes currently counted resident.
    resident_bytes: u64,
    /// Per cluster: the `update` tick that demanded it last (`0`:
    /// never) — the LRU clock.
    last_used: Vec<u64>,
    /// Per cluster: counted resident.
    resident: Vec<bool>,
    /// Monotone demand clock (`update` count).
    tick: u64,
}

impl ResidencyTracker {
    /// A tracker that keeps at most `budget_bytes` of payload resident.
    #[must_use]
    pub fn new(budget_bytes: u64) -> Self {
        Self {
            budget_bytes,
            resident_bytes: 0,
            last_used: Vec::new(),
            resident: Vec::new(),
            tick: 0,
        }
    }

    /// The byte budget.
    #[must_use]
    pub fn budget_bytes(&self) -> u64 {
        self.budget_bytes
    }

    /// Payload bytes currently counted resident (never over budget).
    #[must_use]
    pub fn resident_bytes(&self) -> u64 {
        self.resident_bytes
    }

    /// Whether `cluster` is counted resident.
    #[must_use]
    pub fn is_resident(&self, cluster: u32) -> bool {
        self.resident
            .get(cluster as usize)
            .copied()
            .unwrap_or(false)
    }

    /// Touches `demand`, loads what fits, evicts LRU non-demanded
    /// clusters under pressure, and reports the rest `unmet` (see the
    /// module docs). Demand outside the DAG is ignored; duplicates
    /// load and touch once, in first-seen order.
    pub fn update(&mut self, dag: &ClusterDag, demand: &[u32]) -> ResidencyPlan {
        self.ensure(dag.lods.len());
        self.tick += 1;
        let tick = self.tick;
        let mut wanted: BTreeSet<u32> = BTreeSet::new();
        let mut order: Vec<u32> = Vec::new();
        for &cluster in demand {
            if (cluster as usize) < dag.lods.len() && wanted.insert(cluster) {
                order.push(cluster);
                self.last_used[cluster as usize] = tick;
            }
        }
        let mut plan = ResidencyPlan::default();
        let mut queued: Vec<u32> = Vec::new();
        for cluster in order {
            if self.resident[cluster as usize] {
                continue;
            }
            let bytes = payload_bytes(dag, cluster);
            if bytes > self.budget_bytes {
                plan.unmet.push(cluster);
            } else if self.resident_bytes + bytes <= self.budget_bytes {
                self.mark_resident(cluster, bytes);
                plan.load.push(cluster);
            } else {
                queued.push(cluster);
            }
        }
        while !queued.is_empty() {
            let Some(victim) = self.lru_victim(&wanted) else {
                plan.unmet.append(&mut queued);
                break;
            };
            self.resident[victim as usize] = false;
            self.resident_bytes -= payload_bytes(dag, victim);
            plan.evict.push(victim);
            let mut rest: Vec<u32> = Vec::new();
            for cluster in queued.drain(..) {
                let bytes = payload_bytes(dag, cluster);
                if self.resident_bytes + bytes <= self.budget_bytes {
                    self.mark_resident(cluster, bytes);
                    plan.load.push(cluster);
                } else {
                    rest.push(cluster);
                }
            }
            queued = rest;
        }
        plan
    }

    /// Grows the per-cluster tables to `clusters`.
    fn ensure(&mut self, clusters: usize) {
        self.last_used.resize(clusters, 0);
        self.resident.resize(clusters, false);
    }

    /// Counts `cluster` resident at `bytes` payload.
    fn mark_resident(&mut self, cluster: u32, bytes: u64) {
        self.resident[cluster as usize] = true;
        self.resident_bytes += bytes;
    }

    /// The least-recently demanded resident cluster outside `wanted`
    /// (ties: the lowest cluster index), or `None` when every resident
    /// cluster is wanted.
    fn lru_victim(&self, wanted: &BTreeSet<u32>) -> Option<u32> {
        let mut victim: Option<(u32, u64)> = None;
        for (index, &resident) in self.resident.iter().enumerate() {
            let Ok(cluster) = u32::try_from(index) else {
                continue;
            };
            if !resident || wanted.contains(&cluster) {
                continue;
            }
            let tick = self.last_used[index];
            if victim.is_none_or(|(_, oldest)| tick < oldest) {
                victim = Some((cluster, tick));
            }
        }
        victim.map(|(cluster, _)| cluster)
    }
}
