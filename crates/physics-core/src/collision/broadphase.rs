//! Sequential-impulse broadphase backends: candidate-pair generation for the SI engine.
//!
//! The module keeps the candidate-pair contract separate from any one
//! spatial data structure. Sweep-and-Prune remains the compatibility baseline;
//! the opt-in uniform grid targets scenes where one large static AABB would
//! otherwise make the baseline quadratic.

use rustc_hash::{FxHashMap, FxHashSet};

use glam::{Quat, Vec3};

use crate::body::{BodyType, RigidBody};
use crate::broadphase_tree::DynamicAabbTree;
use crate::math::AABB;

/// Half speculative margin used for swept AABB padding.
pub const HALF_SPEC_MARGIN: f32 = 0.025;
/// Midpoint / half-extent scale.
const HALF: f32 = 0.5;
const DEFAULT_GRID_CELL_SIZE: f32 = 2.0;
const DEFAULT_MAX_CELLS_PER_BODY: usize = 4096;
/// Spatial axes for SAP sort-axis rotation (X→Y→Z).
const SPATIAL_AXES: usize = 3;
/// Reciprocal of the body-count change fraction that re-evaluates grid cell
/// size (`* 4 > last` ≡ change > 25%).
const CELL_REEVAL_COUNT_DENOM: usize = 4;

/// Summary of the last broadphase update.
///
/// The counters describe candidate generation before narrowphase/solver work;
/// they are intended for benchmark diagnostics rather than gameplay logic.
///
/// `pair_tests`, `filter_rejections`, `static_static_skips` and
/// `aabb_rejections` are honest totals comparable to a full rebuild and to
/// the `SweepAndPrune` baseline: after an incremental `UniformGrid` update
/// they equal `retained clean-clean` + `new dirty-involved` counts, while
/// `candidate_pairs` is always derived from the final de-duplicated active
/// set. If the backend ever emitted incremental-only counters, it would be
/// explicitly documented; the current implementation preserves totals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BroadPhaseStats {
    /// Number of bodies included in the update.
    pub body_count: usize,
    /// Number of raw pair checks before filtering and AABB rejection (honest total).
    pub pair_tests: usize,
    /// Pair checks rejected by mutual collision layers/masks (honest total).
    pub filter_rejections: usize,
    /// Raw pair checks skipped because both bodies are ordinary static bodies (honest total).
    pub static_static_skips: usize,
    /// Pair checks whose swept AABBs do not overlap (honest total).
    pub aabb_rejections: usize,
    /// Unique candidate pairs emitted for narrowphase processing.
    pub candidate_pairs: usize,
    /// Number of occupied cells for the grid backend.
    pub occupied_cells: usize,
    /// Number of bodies routed through the grid's large-body escape path.
    pub large_bodies: usize,
}

/// Wall-clock breakdown of a single `SequentialImpulseEngine::step` call
/// (the [`PhysicsEngine`](crate::engine::PhysicsEngine) trait method).
///
/// Diagnostics for benchmarks only; not part of the simulation contract.
/// Per-substep phases are summed across the substep loop, so totals reflect
/// the whole step rather than the last substep.
///
/// 100k verdict (`probe_100k` tiled Grid-8, `--release`, 2026-09-18):
/// the solver phase dominates — ~1.1 s of ~1.3 s/step at 100k candidates
/// × 4 substeps (broad ~6–42 ms, narrow ~74–125 ms, island/trigger ~15 ms
/// each; substeps shed to the floor by `StepBudget`). Broadphase is not
/// the bottle. Next: solver-per-pair cost under settled sleep (100k
/// dynamics stayed awake over the short probe; the 10k probe shows contact
/// jitter regrowing max_v 0.09→0.25 m/s, which gates sleep) —
/// island sleep + per-island iteration scaling, not candidate generation.
///
/// Active probe (`probe_100k` tiled Grid-8, `--release`, 6 steps,
/// 2026-09-20): all 100k dynamics awake (resting contact at max_v = 0 —
/// sleep needs 0.5 s quiet, so no sleeper fast path yet) and steps cost
/// ~1.21–1.40 s (mean steady 1243 ms/step over steps 1–5): broad 6–42 ms,
/// narrow 72–122 ms, solver 984–1037 ms, island/trigger ~10–15 ms each at
/// 4 substeps × 100k candidates. The solver phase is the top bottle (~80%
/// of the step); broadphase is not it. Confirms the 2026-09-18 verdict on
/// a fresh build. Honest fixation, no CPU real-time chase at 100k active:
/// the scaling story is the settled path below (steps drop 300–400x once
/// sleep takes the scene whole by step ~14). Next: solver-per-pair cost
/// under settled sleep — island sleep + per-island iteration scaling, not
/// candidate generation.
/// Settled probe (`probe_100k` tiled Grid-8, `--release`, 35 steps,
/// 2026-09-18): sleep is NOT jitter-gated on tiled scenes. 100k dynamics
/// sleep whole by step ~14 (104096/104096 asleep incl. statics, 0 awake
/// dynamics) and steps drop from ~0.8–1.9 s active to ~2–3 ms settled
/// (fully-sleeping fast path, zero phase work — a 300–400x settled
/// discount). The 10k probe sleeps 10240/10400; its 160 perpetual awake
/// (max_v ~4.4 m/s) are probe-scene edge overhang (even-sided grid tips
/// off tile coverage and falls forever), not contact jitter. The step-13
/// 6.9 s transition spike was `update_sleep`'s one-scan-per-island loop —
/// now a single pass. Pinned by `settled_grid_sleeps_and_costs_less_than_active`
/// (settled reports zero substeps, rest heights hold) plus the
/// `tall_stack_stands_still` / `fast_box_drop_does_not_tunnel` stability
/// guards (5-box tower stands; 6+ topple — pre-existing solver limit).
///
/// Sleep-latency update 2026-09-30 (frozen fast track + triggerless
/// rebuild gate + frozen-pair narrow filter, all trajectory-neutral):
/// pristine exact-rest islands (never moved, solver residues ~1e-8)
/// accumulate sleep 6x faster and rest whole in ~2–3 steps instead of
/// ~14 — the 100k 8-step probe now reports 104096/104096 asleep with
/// steps 3–7 on the fully-sleeping fast path (~2 ms, zero substeps), and
/// the 10k mean steady step roughly halves. Anything that ever moved
/// keeps the legacy 0.2–0.6 s timers bit-exactly (the determinism
/// snapshot is unaffected); post-wake grace keeps the old wakefulness
/// floor for teleport overlaps. The end-of-step broadphase rebuild is
/// skipped on triggerless worlds (same pair set: backends key their
/// incremental baseline off exact swept-box equality), which roughly
/// halves `trigger_ms` there.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StepTiming {
    /// Time spent rebuilding swept AABBs and candidate pairs.
    pub broad_phase_ms: f64,
    /// Time spent in narrowphase manifold generation over the pair list.
    pub narrow_phase_ms: f64,
    /// Time spent in velocity/position solving, joints and continuous pass.
    pub solver_ms: f64,
    /// Number of substeps the timings were summed over.
    pub substeps: u32,
    /// Time spent rebuilding islands and updating sleep state (once per step).
    pub island_ms: f64,
    /// Time spent rebuilding the broadphase at completed poses and
    /// reconciling trigger overlaps (once per step).
    pub trigger_ms: f64,
}

impl StepTiming {
    /// Per-substep average for a phase (0.0 when no substeps ran).
    pub fn per_substep_ms(&self) -> f64 {
        if self.substeps == 0 {
            0.0
        } else {
            (self.broad_phase_ms + self.narrow_phase_ms + self.solver_ms) / self.substeps as f64
        }
    }
}

/// Deterministic worst-case step budget: degradation by quality scaling.
///
/// After broadphase the engine knows the candidate-pair count `P` and the
/// speed-requested substep count `S`. When `P × S` exceeds
/// `max_pair_substeps`, substeps shed toward `P × S <= max` — never below
/// `min_substeps`, never below an already-low request. The shed is analytic
/// (counts only, no wall-clock), so it is deterministic for a given scene
/// trajectory, exactly like the adaptive-substep heuristic it follows.
///
/// The guarantee is deliberately narrow: candidate pairs are never dropped
/// (completeness is preserved; a shed step solves the same contacts with
/// fewer passes), and the solver-side per-island iteration scaling is
/// untouched. Calibration: tiled 10k settled runs ~14k × 4 = 56k and cold
/// ~14k × 12 = 170k, so the default 200k stays out of the way of every
/// measured ≤10k workload and only bites at 100k scale (where it sheds to
/// the floor instead of running away).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepBudget {
    /// Maximum candidate-pairs × substeps product per step before shedding.
    /// Zero means every multi-substep request sheds to the floor.
    pub max_pair_substeps: usize,
    /// Shedding floor. Requests at or below this are never shed, so
    /// explicit low-substep configurations are untouched.
    pub min_substeps: u32,
}

impl Default for StepBudget {
    fn default() -> Self {
        Self {
            max_pair_substeps: 200_000,
            min_substeps: 4,
        }
    }
}

/// Available candidate-pair backends for [`crate::SequentialImpulseEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadPhaseKind {
    /// Axis sweep baseline used by default for compatibility.
    SweepAndPrune,
    /// Uniform spatial grid with a large-body escape path.
    UniformGrid,
    /// Experimental persistent dynamic AABB tree.
    DynamicAabbTree,
    /// Analytic three-way routing with hysteresis (see `AdaptiveBroadphase`):
    /// small scenes go to `SweepAndPrune`, sparse large scenes to
    /// `DynamicAabbTree`, dense large scenes to `UniformGrid`. Deterministic
    /// for a given scene trajectory.
    Auto,
}

/// Internal broadphase contract: update world AABBs and expose deterministic
/// candidate pairs for the narrowphase. Backends do not solve contacts.
pub trait BroadPhase {
    /// Rebuild candidate pairs for the current body poses and substep motion.
    /// `prev` carries each body's pose at the previous step start so the
    /// swept volumes cover driver teleports of kinematic bodies; `None`
    /// keeps the legacy velocity-only sweep.
    fn update(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>);
    /// Candidate body pairs, canonicalized as `(lower_handle, higher_handle)`.
    fn active(&self) -> &[(usize, usize)];
    /// Diagnostics for the latest update.
    fn stats(&self) -> BroadPhaseStats;
}

/// Step-start pose of one body, parallel to the engine's body vector.
/// Lets the broadphase sweep cover kinematic teleports: drivers move
/// kinematic bodies by setting positions directly, so the velocity field
/// alone does not describe their motion between steps.
#[derive(Debug, Clone, Copy)]
pub struct PrevPose {
    /// World-space center of mass at the previous step start.
    pub pos: Vec3,
    /// Orientation at the previous step start.
    pub rot: Quat,
}

/// Runtime-selected broadphase backend.
pub enum BroadPhaseBackend {
    /// Compatibility Sweep-and-Prune implementation.
    SweepAndPrune(SweepAndPrune),
    /// Experimental uniform grid implementation.
    UniformGrid(UniformGrid),
    /// Experimental persistent dynamic AABB tree implementation.
    DynamicAabbTree(DynamicAabbTree),
    /// Analytic three-way routing (boxed: it holds all three backends).
    Auto(Box<AdaptiveBroadphase>),
}

impl BroadPhaseBackend {
    /// Creates the selected backend with its default tuning.
    pub fn new(kind: BroadPhaseKind) -> Self {
        match kind {
            BroadPhaseKind::SweepAndPrune => Self::SweepAndPrune(SweepAndPrune::new()),
            BroadPhaseKind::UniformGrid => Self::UniformGrid(UniformGrid::new()),
            BroadPhaseKind::DynamicAabbTree => Self::DynamicAabbTree(DynamicAabbTree::new()),
            BroadPhaseKind::Auto => Self::Auto(Box::new(AdaptiveBroadphase::new())),
        }
    }

    /// Returns the live dynamic tree for read-only query acceleration, or
    /// `None` when the active backend is not tree-backed. The reference
    /// borrows the live trees (no copy, no rebuild): query passes traverse
    /// the same nodes the pair pipeline maintains.
    pub fn as_query_tree(&self) -> Option<&DynamicAabbTree> {
        match self {
            Self::DynamicAabbTree(tree) => Some(tree),
            Self::Auto(adaptive) => adaptive.query_tree(),
            Self::SweepAndPrune(_) | Self::UniformGrid(_) => None,
        }
    }
    /// Returns the backend that served the latest update when `Auto` is
    /// selected, or `None` for explicit backend selections.
    pub fn auto_active_kind(&self) -> Option<BroadPhaseKind> {
        match self {
            Self::Auto(adaptive) => Some(adaptive.active_kind()),
            _ => None,
        }
    }

    /// Creates a uniform grid with an explicit cell size.
    pub fn uniform_grid(cell_size: f32) -> Self {
        Self::UniformGrid(UniformGrid::with_cell_size(cell_size))
    }

    /// Returns the selected backend kind.
    pub fn kind(&self) -> BroadPhaseKind {
        match self {
            Self::SweepAndPrune(_) => BroadPhaseKind::SweepAndPrune,
            Self::UniformGrid(_) => BroadPhaseKind::UniformGrid,
            Self::DynamicAabbTree(_) => BroadPhaseKind::DynamicAabbTree,
            Self::Auto(_) => BroadPhaseKind::Auto,
        }
    }
}

impl BroadPhase for BroadPhaseBackend {
    fn update(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) {
        match self {
            Self::SweepAndPrune(backend) => backend.update(bodies, sub_dt, prev),
            Self::UniformGrid(backend) => backend.update(bodies, sub_dt, prev),
            Self::DynamicAabbTree(backend) => backend.update(bodies, sub_dt, prev),
            Self::Auto(backend) => backend.update(bodies, sub_dt, prev),
        }
    }

    fn active(&self) -> &[(usize, usize)] {
        match self {
            Self::SweepAndPrune(backend) => backend.active(),
            Self::UniformGrid(backend) => backend.active(),
            Self::DynamicAabbTree(backend) => backend.active(),
            Self::Auto(backend) => backend.active(),
        }
    }

    fn stats(&self) -> BroadPhaseStats {
        match self {
            Self::SweepAndPrune(backend) => backend.stats(),
            Self::UniformGrid(backend) => backend.stats(),
            Self::DynamicAabbTree(backend) => backend.stats(),
            Self::Auto(backend) => backend.stats(),
        }
    }
}

/// Compute swept AABBs for all bodies over `sub_dt`.
pub fn swept_aabbs(bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) -> Vec<AABB> {
    bodies
        .iter()
        .enumerate()
        .map(|(h, body)| {
            let mut aabb = body.shape.aabb(body.position, body.orientation);
            // Kinematic teleport cover: drivers move kinematic bodies by
            // setting positions directly, so union the step-start pose.
            // Dynamics move inside the step via the velocity sweep below;
            // statics only ever need their rest pose.
            if body.body_type == BodyType::Kinematic
                && let Some(p) = prev.and_then(|p| p.get(h))
                && (p.pos != body.position || p.rot != body.orientation)
            {
                let prev_aabb = body.shape.aabb(p.pos, p.rot);
                aabb.expand(prev_aabb.min);
                aabb.expand(prev_aabb.max);
            }
            if body.body_type == BodyType::Dynamic {
                let displacement = body.velocity * sub_dt;
                aabb.expand(aabb.min + displacement);
                aabb.expand(aabb.max + displacement);
            }
            let margin = Vec3::splat(HALF_SPEC_MARGIN);
            aabb.expand(aabb.min - margin);
            aabb.expand(aabb.max + margin);
            aabb
        })
        .collect()
}

fn candidate_allowed(
    bodies: &[RigidBody],
    aabbs: &[AABB],
    stats: &mut BroadPhaseStats,
    first: usize,
    second: usize,
) -> bool {
    if !bodies[first].can_collide_with(&bodies[second]) {
        stats.filter_rejections += 1;
        return false;
    }
    if bodies[first].body_type == BodyType::Static
        && bodies[second].body_type == BodyType::Static
        && !bodies[first].is_trigger
        && !bodies[second].is_trigger
    {
        stats.static_static_skips += 1;
        return false;
    }
    if !aabbs[first].overlaps(&aabbs[second]) {
        stats.aabb_rejections += 1;
        return false;
    }
    true
}

fn add_pair(
    pairs: &mut FxHashSet<(usize, usize)>,
    bodies: &[RigidBody],
    aabbs: &[AABB],
    stats: &mut BroadPhaseStats,
    first: usize,
    second: usize,
) {
    if first == second {
        return;
    }
    stats.pair_tests += 1;
    let (a, b) = if first < second {
        (first, second)
    } else {
        (second, first)
    };
    if candidate_allowed(bodies, aabbs, stats, a, b) {
        pairs.insert((a, b));
    }
}

/// Baseline axis sweep-and-prune broadphase.
pub struct SweepAndPrune {
    aabbs: Vec<AABB>,
    active: Vec<(usize, usize)>,
    sort_axis: usize,
    stats: BroadPhaseStats,
}

impl SweepAndPrune {
    fn new() -> Self {
        Self {
            aabbs: Vec::new(),
            active: Vec::new(),
            sort_axis: 0,
            stats: BroadPhaseStats::default(),
        }
    }
}

impl BroadPhase for SweepAndPrune {
    fn update(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) {
        self.aabbs = swept_aabbs(bodies, sub_dt, prev);
        self.sort_axis = (self.sort_axis + 1) % SPATIAL_AXES;
        self.active.clear();

        self.stats = BroadPhaseStats {
            body_count: bodies.len(),
            ..BroadPhaseStats::default()
        };
        let n = self.aabbs.len();
        let mut starts: Vec<(f32, usize)> = self
            .aabbs
            .iter()
            .enumerate()
            .map(|(index, aabb)| match self.sort_axis {
                0 => (aabb.min.x, index),
                1 => (aabb.min.y, index),
                _ => (aabb.min.z, index),
            })
            .collect();
        starts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        for sweep_position in 0..n {
            let first = starts[sweep_position].1;
            let sweep_aabb = &self.aabbs[first];
            let end = match self.sort_axis {
                0 => sweep_aabb.max.x,
                1 => sweep_aabb.max.y,
                _ => sweep_aabb.max.z,
            };
            for &(_, second) in &starts[(sweep_position + 1)..] {
                let start = match self.sort_axis {
                    0 => self.aabbs[second].min.x,
                    1 => self.aabbs[second].min.y,
                    _ => self.aabbs[second].min.z,
                };
                if start > end {
                    break;
                }
                self.stats.pair_tests += 1;
                // Canonicalize to (lower, higher) — do NOT skip on `first < second`:
                // `first`/`second` are body indices, not sweep positions, so a
                // higher-index body that sorts earlier on the axis would otherwise
                // lose its pair (e.g. a large static floor vs lower-index dynamics).
                let (a, b) = if first < second {
                    (first, second)
                } else {
                    (second, first)
                };
                if candidate_allowed(bodies, &self.aabbs, &mut self.stats, a, b) {
                    self.active.push((a, b));
                }
            }
        }
    }

    fn active(&self) -> &[(usize, usize)] {
        &self.active
    }

    fn stats(&self) -> BroadPhaseStats {
        let mut stats = self.stats;
        stats.candidate_pairs = self.active.len();
        stats
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CellKey {
    x: i32,
    y: i32,
    z: i32,
}

impl CellKey {
    fn from_point(point: Vec3, cell_size: f32) -> Self {
        Self {
            x: (point.x / cell_size).floor() as i32,
            y: (point.y / cell_size).floor() as i32,
            z: (point.z / cell_size).floor() as i32,
        }
    }
}

/// Uniform grid broadphase. Bodies spanning too many cells use `large` and
/// are compared against all bodies once, avoiding an enormous cell expansion
/// while retaining correctness for large floors and environment pieces.
pub struct UniformGrid {
    aabbs: Vec<AABB>,
    active: Vec<(usize, usize)>,
    cells: FxHashMap<CellKey, Vec<usize>>,
    large: Vec<usize>,
    cell_size: f32,
    max_cells_per_body: usize,
    stats: BroadPhaseStats,
    scratch_pairs: FxHashSet<(usize, usize)>,
    body_cells: Vec<Vec<CellKey>>,
    body_is_large: Vec<bool>,
    prev_meta: Vec<(bool, u32, u32, BodyType)>,
}

impl UniformGrid {
    fn new() -> Self {
        Self::with_cell_size(DEFAULT_GRID_CELL_SIZE)
    }

    fn with_cell_size(cell_size: f32) -> Self {
        assert!(
            cell_size.is_finite() && cell_size > 0.0,
            "uniform grid cell size must be finite and positive, got {cell_size}"
        );
        Self {
            aabbs: Vec::new(),
            active: Vec::new(),
            cells: FxHashMap::default(),
            large: Vec::new(),
            cell_size,
            max_cells_per_body: DEFAULT_MAX_CELLS_PER_BODY,
            stats: BroadPhaseStats::default(),
            scratch_pairs: FxHashSet::default(),
            body_cells: Vec::new(),
            body_is_large: Vec::new(),
            prev_meta: Vec::new(),
        }
    }

    fn set_cell_size(&mut self, cell_size: f32) {
        assert!(
            cell_size.is_finite() && cell_size > 0.0,
            "uniform grid cell size must be finite and positive, got {cell_size}"
        );
        if self.cell_size != cell_size {
            self.cell_size = cell_size;
            // The spatial index and incremental state belong to the old cell
            // size: force a full rebuild on the next update.
            self.aabbs.clear();
        }
    }

    fn cell_bounds(&self, aabb: &AABB) -> (CellKey, CellKey, u64) {
        let minimum = CellKey::from_point(aabb.min, self.cell_size);
        let maximum = CellKey::from_point(aabb.max, self.cell_size);
        let span_x = (i64::from(maximum.x) - i64::from(minimum.x) + 1) as u64;
        let span_y = (i64::from(maximum.y) - i64::from(minimum.y) + 1) as u64;
        let span_z = (i64::from(maximum.z) - i64::from(minimum.z) + 1) as u64;
        (
            minimum,
            maximum,
            span_x.saturating_mul(span_y).saturating_mul(span_z),
        )
    }

    fn insert_body(&mut self, body: usize) {
        let (minimum, maximum, cell_count) = self.cell_bounds(&self.aabbs[body]);
        if cell_count > self.max_cells_per_body as u64 {
            self.large.push(body);
            if body < self.body_is_large.len() {
                self.body_is_large[body] = true;
            }
            if body < self.body_cells.len() {
                self.body_cells[body].clear();
            }
            return;
        }
        if body < self.body_is_large.len() {
            self.body_is_large[body] = false;
        }
        let mut keys = Vec::new();
        for x in minimum.x..=maximum.x {
            for y in minimum.y..=maximum.y {
                for z in minimum.z..=maximum.z {
                    let key = CellKey { x, y, z };
                    self.cells.entry(key).or_default().push(body);
                    keys.push(key);
                }
            }
        }
        if body < self.body_cells.len() {
            self.body_cells[body] = keys;
        }
    }

    fn full_rebuild(&mut self, bodies: &[RigidBody], new_aabbs: Vec<AABB>) {
        self.aabbs = new_aabbs;
        self.cells.clear();
        self.large.clear();
        self.scratch_pairs.clear();
        let n = self.aabbs.len();
        self.body_cells.resize(n, Vec::new());
        self.body_is_large.resize(n, false);
        for c in &mut self.body_cells {
            c.clear();
        }
        self.prev_meta.resize(n, (false, 0, 0, BodyType::Static));
        for (i, b) in bodies.iter().enumerate() {
            self.prev_meta[i] = (
                b.is_trigger,
                b.collision_layer,
                b.collision_mask,
                b.body_type,
            );
        }
        self.stats = BroadPhaseStats {
            body_count: bodies.len(),
            ..BroadPhaseStats::default()
        };
        for body in 0..n {
            self.insert_body(body);
        }
        self.stats.occupied_cells = self.cells.len();
        self.stats.large_bodies = self.large.len();
        for occupants in self.cells.values() {
            for (offset, &first) in occupants.iter().enumerate() {
                for &second in &occupants[(offset + 1)..] {
                    add_pair(
                        &mut self.scratch_pairs,
                        bodies,
                        &self.aabbs,
                        &mut self.stats,
                        first,
                        second,
                    );
                }
            }
        }
        for &large in &self.large.clone() {
            for body in 0..self.aabbs.len() {
                add_pair(
                    &mut self.scratch_pairs,
                    bodies,
                    &self.aabbs,
                    &mut self.stats,
                    large,
                    body,
                );
            }
        }
        self.active.clear();
        self.active.extend(self.scratch_pairs.iter().copied());
        self.active.sort_unstable();
    }
}

impl BroadPhase for UniformGrid {
    fn update(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) {
        let new_aabbs = swept_aabbs(bodies, sub_dt, prev);
        // First run or topology change -> full rebuild.
        if self.aabbs.len() != new_aabbs.len()
            || self.body_cells.len() != new_aabbs.len()
            || self.aabbs.is_empty()
        {
            self.full_rebuild(bodies, new_aabbs);
            return;
        }
        // Find dirty bodies (AABB or filter changed).
        let mut dirty = Vec::new();
        for i in 0..new_aabbs.len() {
            let meta = (
                bodies[i].is_trigger,
                bodies[i].collision_layer,
                bodies[i].collision_mask,
                bodies[i].body_type,
            );
            if new_aabbs[i].min != self.aabbs[i].min
                || new_aabbs[i].max != self.aabbs[i].max
                || self.prev_meta[i] != meta
            {
                dirty.push(i);
            }
        }
        if dirty.is_empty() {
            self.aabbs = new_aabbs;
            self.stats.body_count = bodies.len();
            self.stats.occupied_cells = self.cells.len();
            self.stats.large_bodies = self.large.len();
            return;
        }
        // Heuristic: >50% dirty -> full rebuild cheaper than incremental bookkeeping.
        if dirty.len() * 2 > new_aabbs.len() {
            self.full_rebuild(bodies, new_aabbs);
            return;
        }
        // Update prev_meta for dirty bodies before retaining pairs.
        for &d in &dirty {
            self.prev_meta[d] = (
                bodies[d].is_trigger,
                bodies[d].collision_layer,
                bodies[d].collision_mask,
                bodies[d].body_type,
            );
        }
        let dirty_set: FxHashSet<usize> = dirty.iter().copied().collect();
        // Remove dirty bodies from spatial index.
        for &d in &dirty {
            if self.body_is_large[d] {
                if let Some(pos) = self.large.iter().position(|&x| x == d) {
                    self.large.swap_remove(pos);
                }
            } else {
                // Clone keys to avoid borrow conflict.
                let keys = self.body_cells[d].clone();
                for key in keys {
                    if let Some(vec) = self.cells.get_mut(&key) {
                        if let Some(pos) = vec.iter().position(|&x| x == d) {
                            vec.swap_remove(pos);
                        }
                        if vec.is_empty() {
                            self.cells.remove(&key);
                        }
                    }
                }
            }
            self.body_cells[d].clear();
            self.body_is_large[d] = false;
        }
        // Keep only clean-clean pairs.
        self.scratch_pairs
            .retain(|(a, b)| !dirty_set.contains(a) && !dirty_set.contains(b));
        // Reset per-frame counters but keep honest totals: retained clean-clean
        // counts + new dirty-involved counts = total comparable to full rebuild.
        let retained_tests = self.stats.pair_tests;
        let retained_filter = self.stats.filter_rejections;
        let retained_static = self.stats.static_static_skips;
        let retained_aabb = self.stats.aabb_rejections;
        self.stats = BroadPhaseStats {
            body_count: bodies.len(),
            pair_tests: retained_tests,
            filter_rejections: retained_filter,
            static_static_skips: retained_static,
            aabb_rejections: retained_aabb,
            candidate_pairs: 0,
            occupied_cells: 0,
            large_bodies: 0,
        };
        // Update AABBs before reinsertion so cell_bounds uses new bounds.
        self.aabbs = new_aabbs;
        for &d in &dirty {
            self.insert_body(d);
        }
        self.stats.occupied_cells = self.cells.len();
        self.stats.large_bodies = self.large.len();
        // Generate pairs involving dirty bodies.
        for &d in &dirty {
            if self.body_is_large[d] {
                for o in 0..bodies.len() {
                    add_pair(
                        &mut self.scratch_pairs,
                        bodies,
                        &self.aabbs,
                        &mut self.stats,
                        d,
                        o,
                    );
                }
            } else {
                // Pairs within dirty's cells.
                let keys = self.body_cells[d].clone();
                for key in keys {
                    if let Some(occupants) = self.cells.get(&key).cloned() {
                        for o in occupants {
                            if o == d {
                                continue;
                            }
                            add_pair(
                                &mut self.scratch_pairs,
                                bodies,
                                &self.aabbs,
                                &mut self.stats,
                                d,
                                o,
                            );
                        }
                    }
                }
                // Pairs against large bodies.
                for &large in &self.large.clone() {
                    add_pair(
                        &mut self.scratch_pairs,
                        bodies,
                        &self.aabbs,
                        &mut self.stats,
                        d,
                        large,
                    );
                }
            }
        }
        // stats now holds honest total = retained clean-clean + new dirty-involved;
        // `candidate_pairs` derived from active len.
        self.active.clear();
        self.active.extend(self.scratch_pairs.iter().copied());
        self.active.sort_unstable();
    }

    fn active(&self) -> &[(usize, usize)] {
        &self.active
    }

    fn stats(&self) -> BroadPhaseStats {
        let mut stats = self.stats;
        stats.candidate_pairs = self.active.len();
        stats
    }
}

/// Analytic `SweepAndPrune` ↔ `UniformGrid` ↔ `DynamicAabbTree` routing with
/// hysteresis.
///
/// The vote is a cheap O(n) scan over body counts and coarse body extents
/// (no AABBs, no wall-clock), so routing is deterministic for a given scene
/// trajectory. Thresholds come from the 1k/10k/100k probes: small scenes go
/// to the sweep (sorting is trivial there), sparse large scenes to the tree
/// (ties-or-better vs the grid, no hash bookkeeping), dense large scenes to
/// the grid; the middle band uses the grid only with coarse bodies present.
///
/// Only the active backend updates each step; the idle ones resynchronize
/// on return (`UniformGrid` falls back to a full rebuild when everything
/// is dirty, `SweepAndPrune` rebuilds from scratch unconditionally, the
/// tree re-queries dirty bodies against its persistent buffer), so the
/// candidate-pair contract is identical to the explicitly selected backends.
/// A switch needs `AUTO_SWITCH_VOTES` consecutive votes plus
/// `AUTO_SWITCH_COOLDOWN` steps since the last switch, so oscillation never
/// thrashes incremental state. The first update snaps immediately
/// (no hysteresis) to avoid serving a huge scene from the wrong backend.
///
/// The grid cell is re-evaluated from scene density (never wall-clock):
/// `raw ≈ 2 · ∛(volume / n)` over non-coarse bodies. `8.0` is sticky: it is
/// the only cell with settled end-to-end validation (tiled 10k ~14–15 ms),
/// so the estimate moves only on a strong signal (`raw < 3` → `2.0`,
/// `raw > 12` → `16.0`). Coarse bodies ride the large-body escape path and
/// are excluded from the density estimate so a giant floor cannot inflate
/// the world volume. Re-evaluation runs at most every
/// `AUTO_CELL_REEVAL_INTERVAL` updates or when the body count moves >25%.
pub struct AdaptiveBroadphase {
    sweep: SweepAndPrune,
    grid: UniformGrid,
    tree: DynamicAabbTree,
    active: BroadPhaseKind,
    votes: u32,
    updates: u64,
    steps_since_switch: u64,
    last_cell_eval: u64,
    last_cell_n: usize,
}

/// Body counts at or below this use the sweep: sorting is trivial and the
/// grid's hash bookkeeping is not worth it (1k probes: both within noise).
const AUTO_SAP_MAX_N: usize = 512;
/// Body counts at or above this use the grid (10k tiled: ~4–6x over SAP).
const AUTO_GRID_MIN_N: usize = 1500;
/// A body wider than this in its longest axis counts as coarse: the sweep
/// degrades on axis-spanning AABBs, so the middle band routes to the grid
/// when at least one such body is present.
const AUTO_LARGE_EXTENT: f32 = 64.0;
/// Grid cell size for the adaptive backend: the measured tiled-10k optimum,
/// also the fallback when the density estimate has no bodies to work with.
const AUTO_GRID_CELL_SIZE: f32 = 8.0;
/// Raw density estimates below this select the small cell (truly dense
/// 3D packings); the tiled family sits at ~3.1 and stays on the default.
const AUTO_CELL_SMALL_RAW: f32 = 3.0;
/// Raw density estimates above this select the large cell (sparse worlds).
const AUTO_CELL_LARGE_RAW: f32 = 12.0;
/// Small adaptive cell for dense 3D packings.
const AUTO_CELL_SMALL: f32 = 2.0;
/// Large adaptive cell for sparse worlds.
const AUTO_CELL_LARGE: f32 = 16.0;
/// Minimum updates between grid cell re-evaluations.
const AUTO_CELL_REEVAL_INTERVAL: u64 = 60;
/// Consecutive dissenting votes required before switching backends.
const AUTO_SWITCH_VOTES: u32 = 3;
/// Minimum updates between backend switches (hysteresis against flapping).
const AUTO_SWITCH_COOLDOWN: u64 = 60;
/// Density raw above this routes large scenes to the tree (sparse worlds:
/// few pairs, cheap queries, no grid hash bookkeeping). May diverge from
/// the grid-cell large threshold later; kept separate on purpose.
const AUTO_TREE_MIN_RAW: f32 = 12.0;

fn body_max_extent(body: &RigidBody) -> f32 {
    shape_max_extent(&body.shape)
}

/// Longest axis span of one shape (routing heuristic, not a contact
/// query). Compounds take the worst child span plus its offset diameter
/// (empty unions span nothing); rounded shapes grow by the skin diameter;
/// half-spaces are unbounded — coarse by definition, so the grid takes the
/// large-body escape path and the density estimate skips them.
fn hull_max_extent(hull: &crate::shape::ConvexHull) -> f32 {
    let mut m = 0.0f32;
    for v in hull.vertices() {
        m = m.max(v.abs().max_element());
    }
    m * 2.0
}

fn heightfield_max_extent(hf: &crate::shape::Heightfield) -> f32 {
    let e = hf.local_extents();
    e.x.max(e.z).max(1.0) * 2.0
}

fn trimesh_max_extent(mesh: &crate::shape::TriMesh) -> f32 {
    let (lo, hi) = mesh.local_bounds();
    let e = (hi - lo) * HALF;
    e.x.max(e.y).max(e.z).max(HALF) * 2.0
}

fn compound_max_extent(shapes: &[(crate::shape::Shape, crate::shape::Pose)]) -> f32 {
    shapes
        .iter()
        .map(|(child, pose)| shape_max_extent(child) + pose.position.length() * 2.0)
        .fold(0.0f32, f32::max)
}

fn add_border_diameter(base: f32, border_radius: f32) -> f32 {
    base + border_radius.max(0.0) * 2.0
}

fn sphere_extent(radius: f32) -> f32 {
    radius * 2.0
}

fn box_extent(half_extents: Vec3) -> f32 {
    half_extents.max_element() * 2.0
}

fn axial_extent(radius: f32, half_height: f32) -> f32 {
    (half_height + radius) * 2.0
}

fn round_max_extent(inner: &crate::shape::Shape, border_radius: f32) -> f32 {
    add_border_diameter(shape_max_extent(inner), border_radius)
}

fn shape_max_extent(shape: &crate::shape::Shape) -> f32 {
    match shape {
        crate::shape::Shape::Sphere { radius } => sphere_extent(*radius),
        crate::shape::Shape::Box { half_extents } => box_extent(*half_extents),
        crate::shape::Shape::Capsule {
            radius,
            half_height,
        }
        | crate::shape::Shape::Cylinder {
            radius,
            half_height,
        }
        | crate::shape::Shape::Cone {
            radius,
            half_height,
        } => axial_extent(*radius, *half_height),
        crate::shape::Shape::ConvexHull(hull) => hull_max_extent(hull),
        crate::shape::Shape::Heightfield(hf) => heightfield_max_extent(hf),
        crate::shape::Shape::TriMesh(mesh) => trimesh_max_extent(mesh),
        crate::shape::Shape::Compound { shapes } => compound_max_extent(shapes),
        crate::shape::Shape::Round {
            inner,
            border_radius,
        } => round_max_extent(inner, *border_radius),
        crate::shape::Shape::HalfSpace { .. } => f32::INFINITY,
    }
}

impl AdaptiveBroadphase {
    fn new() -> Self {
        Self {
            sweep: SweepAndPrune::new(),
            grid: UniformGrid::with_cell_size(AUTO_GRID_CELL_SIZE),
            tree: DynamicAabbTree::new(),
            active: BroadPhaseKind::SweepAndPrune,
            votes: 0,
            updates: 0,
            steps_since_switch: 0,
            last_cell_eval: 0,
            last_cell_n: 0,
        }
    }

    fn classify_vote(n: usize, density: Option<f32>, coarse: bool) -> BroadPhaseKind {
        if n <= AUTO_SAP_MAX_N {
            return BroadPhaseKind::SweepAndPrune;
        }
        if density.is_some_and(|raw| raw > AUTO_TREE_MIN_RAW) {
            return BroadPhaseKind::DynamicAabbTree;
        }
        if n >= AUTO_GRID_MIN_N || coarse {
            BroadPhaseKind::UniformGrid
        } else {
            BroadPhaseKind::SweepAndPrune
        }
    }

    fn has_coarse_body(bodies: &[RigidBody]) -> bool {
        bodies
            .iter()
            .any(|body| body_max_extent(body) > AUTO_LARGE_EXTENT)
    }

    fn vote(bodies: &[RigidBody]) -> BroadPhaseKind {
        let density = Self::density_raw(bodies);
        let coarse = Self::has_coarse_body(bodies);
        Self::classify_vote(bodies.len(), density, coarse)
    }

    /// Backend that served the latest update (any of the three backends,
    /// never `Auto` itself).
    fn active_kind(&self) -> BroadPhaseKind {
        self.active
    }

    /// Live dynamic tree for read-only query acceleration: `Some` only
    /// while the tree is the active backend, otherwise the query pipeline
    /// takes the explicit brute-force path.
    fn query_tree(&self) -> Option<&DynamicAabbTree> {
        (self.active == BroadPhaseKind::DynamicAabbTree).then_some(&self.tree)
    }

    /// Grid cell size currently backing the adaptive grid.
    #[cfg(test)]
    fn grid_cell_size(&self) -> f32 {
        self.grid.cell_size
    }

    /// Desired grid cell from scene density: `8.0` is sticky (the only
    /// settled-validated cell); only a strong signal moves it. Falls back
    /// to `AUTO_GRID_CELL_SIZE` with no measurable bodies.
    fn select_cell_size(density: Option<f32>) -> f32 {
        match density {
            Some(raw) if raw < AUTO_CELL_SMALL_RAW => AUTO_CELL_SMALL,
            Some(raw) if raw > AUTO_CELL_LARGE_RAW => AUTO_CELL_LARGE,
            _ => AUTO_GRID_CELL_SIZE,
        }
    }

    fn desired_cell_size(bodies: &[RigidBody]) -> f32 {
        Self::select_cell_size(Self::density_raw(bodies))
    }

    /// Raw density estimate `2 · ∛(volume / n)` over non-coarse bodies
    /// (`None` when there is nothing measurable). Shared by the grid-cell
    /// policy and the backend vote: sparse worlds (high raw) favor the
    /// tree, dense packings the grid.
    fn density_from_bounds(minimum: Vec3, maximum: Vec3, count: usize) -> Option<f32> {
        if count == 0 {
            return None;
        }
        let span = (maximum - minimum).max(Vec3::new(1.0, 1.0, 1.0));
        let volume = span.x * span.y * span.z;
        Some(2.0 * (volume / count as f32).cbrt())
    }

    fn density_raw(bodies: &[RigidBody]) -> Option<f32> {
        let (minimum, maximum, count) = bodies
            .iter()
            .filter(|body| body_max_extent(body) <= AUTO_LARGE_EXTENT)
            .fold(
                (
                    Vec3::splat(f32::INFINITY),
                    Vec3::splat(f32::NEG_INFINITY),
                    0usize,
                ),
                |(lo, hi, c), body| (lo.min(body.position), hi.max(body.position), c + 1),
            );
        Self::density_from_bounds(minimum, maximum, count)
    }
}

impl AdaptiveBroadphase {
    fn record_vote(&mut self, want: BroadPhaseKind) {
        self.updates += 1;
        self.steps_since_switch += 1;
        if self.updates == 1 {
            self.active = want;
            self.votes = 0;
            self.steps_since_switch = 0;
        } else if want == self.active {
            self.votes = 0;
        } else {
            self.votes += 1;
            if self.votes >= AUTO_SWITCH_VOTES && self.steps_since_switch >= AUTO_SWITCH_COOLDOWN {
                self.active = want;
                self.votes = 0;
                self.steps_since_switch = 0;
            }
        }
    }

    fn needs_cell_reeval(&self, count: usize) -> bool {
        let count_moved =
            count.abs_diff(self.last_cell_n) * CELL_REEVAL_COUNT_DENOM > self.last_cell_n;
        self.updates == 1
            || self.updates - self.last_cell_eval >= AUTO_CELL_REEVAL_INTERVAL
            || count_moved
    }

    fn apply_cell_reeval(&mut self, bodies: &[RigidBody]) {
        let want_cell = Self::desired_cell_size(bodies);
        self.grid.set_cell_size(want_cell);
        self.last_cell_eval = self.updates;
        self.last_cell_n = bodies.len();
    }

    fn update_grid(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) {
        self.needs_cell_reeval(bodies.len())
            .then(|| self.apply_cell_reeval(bodies));
        self.grid.update(bodies, sub_dt, prev);
    }
}

impl BroadPhase for AdaptiveBroadphase {
    fn update(&mut self, bodies: &[RigidBody], sub_dt: f32, prev: Option<&[PrevPose]>) {
        let want = Self::vote(bodies);
        self.record_vote(want);
        match self.active {
            BroadPhaseKind::SweepAndPrune => self.sweep.update(bodies, sub_dt, prev),
            BroadPhaseKind::UniformGrid => self.update_grid(bodies, sub_dt, prev),
            _ => self.tree.update(bodies, sub_dt, prev),
        }
    }

    fn active(&self) -> &[(usize, usize)] {
        match self.active {
            BroadPhaseKind::SweepAndPrune => self.sweep.active(),
            BroadPhaseKind::UniformGrid => self.grid.active(),
            _ => self.tree.active(),
        }
    }

    fn stats(&self) -> BroadPhaseStats {
        match self.active {
            BroadPhaseKind::SweepAndPrune => self.sweep.stats(),
            BroadPhaseKind::UniformGrid => self.grid.stats(),
            _ => self.tree.stats(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> Vec<RigidBody> {
        vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(1.0), 0.0),
            RigidBody::new_sphere(Vec3::new(HALF, 0.0, 0.0), 0.75, 1.0),
            RigidBody::new_sphere(Vec3::new(4.0, 0.0, 0.0), HALF, 1.0),
            RigidBody::new_box(Vec3::new(-4.0, 0.0, 0.0), Vec3::splat(HALF), 1.0),
        ]
    }

    /// Kinematic teleport cover: a driver-moved kinematic spans its whole
    /// step segment in the swept volume, so a victim sitting mid-teleport
    /// pairs even though neither endpoint overlaps it. Without `prev` the
    /// same update reports no pair (legacy velocity-only sweep).
    #[test]
    fn kinematic_teleport_segment_pairs_mid_jump_victim() {
        let victim = RigidBody::new_box(Vec3::ZERO, Vec3::splat(HALF), 1.0);
        let mut wall = RigidBody::new_box(Vec3::new(3.0, 0.0, 0.0), Vec3::splat(HALF), 1.0);
        wall.body_type = BodyType::Kinematic;
        let bodies = vec![victim, wall];
        let prev = vec![
            PrevPose {
                pos: Vec3::ZERO,
                rot: Quat::IDENTITY,
            },
            PrevPose {
                pos: Vec3::new(-3.0, 0.0, 0.0),
                rot: Quat::IDENTITY,
            },
        ];
        let mut sweep = SweepAndPrune::new();
        sweep.update(&bodies, 1.0 / 60.0, None);
        assert!(
            sweep.active().is_empty(),
            "legacy sweep sees no pair across the jump"
        );
        sweep.update(&bodies, 1.0 / 60.0, Some(&prev));
        assert_eq!(
            sweep.active(),
            &[(0, 1)],
            "teleport union must span the segment"
        );
        let mut grid = UniformGrid::new();
        grid.update(&bodies, 1.0 / 60.0, Some(&prev));
        assert_eq!(grid.active(), &[(0, 1)], "grid must agree with SAP");
    }

    #[test]
    fn sweep_and_prune_keeps_pairs_where_higher_index_sorts_first() {
        // Regression: SAP must not skip a pair just because the body with the
        // higher index sorts earlier on the sweep axis. A large static floor
        // (index 2) sorts first by min.x but must still pair with lower-index
        // dynamics that overlap it.
        let bodies = vec![
            RigidBody::new_box(Vec3::new(0.0, HALF, 0.0), Vec3::splat(HALF), 1.0),
            RigidBody::new_box(Vec3::new(0.0, -HALF, 0.0), Vec3::splat(HALF), 1.0),
            RigidBody::new_box(Vec3::new(0.0, -10.0, 0.0), Vec3::splat(20.0), 0.0),
        ];
        let mut sweep = SweepAndPrune::new();
        sweep.update(&bodies, 0.0, None);
        let mut pairs = sweep.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, vec![(0, 1), (0, 2), (1, 2)]);
    }

    #[test]
    fn uniform_grid_matches_sweep_and_prune_candidate_pairs() {
        let bodies = scene();
        let mut sweep = SweepAndPrune::new();
        let mut grid = UniformGrid::new();
        sweep.update(&bodies, 1.0 / 60.0, None);
        grid.update(&bodies, 1.0 / 60.0, None);
        let mut sweep_pairs = sweep.active().to_vec();
        sweep_pairs.sort_unstable();
        assert_eq!(grid.active(), sweep_pairs.as_slice());
    }

    #[test]
    fn uniform_grid_deduplicates_bodies_spanning_multiple_cells() {
        let bodies = vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(4.0), 0.0),
            RigidBody::new_sphere(Vec3::new(HALF, 0.0, 0.0), 0.75, 1.0),
        ];
        let mut grid = UniformGrid::new();
        grid.update(&bodies, 0.0, None);
        assert_eq!(grid.active(), &[(0, 1)]);
        let stats = grid.stats();
        assert_eq!(stats.body_count, 2);
        assert_eq!(stats.candidate_pairs, 1);
        assert!(stats.occupied_cells > 1);
    }

    #[test]
    fn grid_cell_size_keeps_pairs_while_changing_cell_occupancy() {
        let bodies = scene();
        let mut fine = UniformGrid::with_cell_size(1.0);
        let mut coarse = UniformGrid::with_cell_size(4.0);
        fine.update(&bodies, 0.0, None);
        coarse.update(&bodies, 0.0, None);
        assert_eq!(fine.active(), coarse.active());
        assert_ne!(fine.stats().occupied_cells, coarse.stats().occupied_cells);
    }

    #[test]
    fn static_static_pairs_are_skipped_but_static_triggers_are_kept() {
        let ordinary = vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(1.0), 0.0),
            RigidBody::new_box(Vec3::new(HALF, 0.0, 0.0), Vec3::splat(1.0), 0.0),
        ];
        let mut grid = UniformGrid::new();
        grid.update(&ordinary, 0.0, None);
        assert!(grid.active().is_empty());
        assert!(grid.stats().static_static_skips > 0);

        let trigger = vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(1.0), 0.0).with_trigger(true),
            RigidBody::new_box(Vec3::new(HALF, 0.0, 0.0), Vec3::splat(1.0), 0.0),
        ];
        grid.update(&trigger, 0.0, None);
        assert_eq!(grid.active(), &[(0, 1)]);
    }

    #[test]
    fn large_body_escape_path_keeps_candidate_pairs_correct() {
        let bodies = vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(100.0), 0.0),
            RigidBody::new_sphere(Vec3::new(1.0, 0.0, 1.0), HALF, 1.0),
            RigidBody::new_sphere(Vec3::new(300.0, 0.0, 0.0), HALF, 1.0),
        ];
        let mut grid = UniformGrid::new();
        grid.update(&bodies, 0.0, None);
        assert_eq!(grid.active(), &[(0, 1)]);
    }

    #[test]
    fn filtered_pairs_are_not_emitted_by_either_backend() {
        let bodies = vec![
            RigidBody::new_sphere(Vec3::ZERO, 1.0, 1.0).with_collision_filter(0b0001, 0b0010),
            RigidBody::new_sphere(Vec3::new(HALF, 0.0, 0.0), 1.0, 1.0)
                .with_collision_filter(0b0010, 0b0100),
        ];
        let mut sweep = SweepAndPrune::new();
        let mut grid = UniformGrid::new();
        sweep.update(&bodies, 0.0, None);
        grid.update(&bodies, 0.0, None);
        assert!(sweep.active().is_empty());
        assert!(grid.active().is_empty());
    }

    fn giant_floor_bodies(dynamics: u32) -> Vec<RigidBody> {
        let mut bodies = vec![RigidBody::new_box(
            Vec3::new(0.0, -HALF, 0.0),
            Vec3::splat(500.0),
            0.0,
        )];
        let side = (dynamics as f32).sqrt().ceil() as u32;
        for i in 0..dynamics {
            let gx = i % side;
            let gz = i / side;
            bodies.push(RigidBody::new_box(
                Vec3::new(
                    (gx as f32 - side as f32 / 2.0) * 2.0,
                    1.0,
                    (gz as f32 - side as f32 / 2.0) * 2.0,
                ),
                Vec3::splat(0.4),
                1.0,
            ));
        }
        bodies
    }

    fn sparse_bodies(n: u32) -> Vec<RigidBody> {
        grid_bodies(n, 20.0)
    }

    fn grid_bodies(n: u32, spacing: f32) -> Vec<RigidBody> {
        let mut bodies = Vec::with_capacity(n as usize);
        let side = (n as f32).sqrt().ceil() as u32;
        for i in 0..n {
            bodies.push(RigidBody::new_box(
                Vec3::new(
                    (i % side) as f32 * spacing,
                    5.0,
                    (i / side) as f32 * spacing,
                ),
                Vec3::splat(0.4),
                1.0,
            ));
        }
        bodies
    }

    #[test]
    fn auto_selects_sweep_for_small_scenes_and_matches_it() {
        let bodies = scene();
        let mut auto = AdaptiveBroadphase::new();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::SweepAndPrune);
        let mut sweep = SweepAndPrune::new();
        sweep.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active(), sweep.active());
    }

    #[test]
    fn auto_selects_grid_for_giant_floor_and_matches_it() {
        let bodies = giant_floor_bodies(2000);
        let mut auto = AdaptiveBroadphase::new();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::UniformGrid);
        // Density raw ~3.1 sits in the sticky band around the validated
        // default; the coarse floor is excluded from the estimate.
        assert_eq!(auto.grid_cell_size(), 8.0);
        let mut grid = UniformGrid::with_cell_size(auto.grid_cell_size());
        grid.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active(), grid.active());
    }

    #[test]
    fn auto_selects_tree_for_sparse_worlds_and_matches_it() {
        let bodies = sparse_bodies(5000);
        let mut auto = AdaptiveBroadphase::new();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::DynamicAabbTree);
        let mut tree = DynamicAabbTree::new();
        tree.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active(), tree.active());
    }

    #[test]
    fn auto_selects_tree_for_middle_band_sparse_worlds() {
        // 600 bodies vote by density, not count: sparse middle band goes to
        // the tree, matching the explicit backend exactly.
        let bodies = sparse_bodies(600);
        let mut auto = AdaptiveBroadphase::new();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::DynamicAabbTree);
        let mut tree = DynamicAabbTree::new();
        tree.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active(), tree.active());
    }

    /// Truly dense 3D packing: 10x10x10 boxes at spacing 1.0.
    fn pile_bodies(side: u32) -> Vec<RigidBody> {
        let mut bodies = Vec::with_capacity((side * side * side) as usize);
        for x in 0..side {
            for y in 0..side {
                for z in 0..side {
                    bodies.push(RigidBody::new_box(
                        Vec3::new(x as f32, y as f32 + 5.0, z as f32),
                        Vec3::splat(0.4),
                        1.0,
                    ));
                }
            }
        }
        bodies
    }

    #[test]
    fn auto_cell_size_follows_scene_density() {
        // Tiled-family density (raw ~3.1): sticky default, the only
        // settled-validated cell.
        assert_eq!(
            AdaptiveBroadphase::desired_cell_size(&grid_bodies(2000, 2.0)),
            8.0
        );
        // Sparse world (raw ~14.6): large cell.
        assert_eq!(
            AdaptiveBroadphase::desired_cell_size(&sparse_bodies(5000)),
            16.0
        );
        // Dense 3D pile (raw ~1.8): small cell.
        assert_eq!(AdaptiveBroadphase::desired_cell_size(&pile_bodies(10)), 2.0);
        // No measurable bodies: default optimum.
        assert_eq!(AdaptiveBroadphase::desired_cell_size(&[]), 8.0);
        assert_eq!(
            AdaptiveBroadphase::desired_cell_size(&[RigidBody::new_box(
                Vec3::ZERO,
                Vec3::splat(500.0),
                0.0
            )]),
            8.0
        );
    }

    #[test]
    fn auto_routing_is_stable_across_updates() {
        // 70 updates cross the cell re-evaluation interval: neither the
        // backend nor the cell may move on a static scene.
        let bodies = giant_floor_bodies(2000);
        let mut auto = AdaptiveBroadphase::new();
        for _ in 0..70 {
            auto.update(&bodies, 1.0 / 60.0, None);
            assert_eq!(auto.active_kind(), BroadPhaseKind::UniformGrid);
            assert_eq!(auto.grid_cell_size(), 8.0);
        }
        let small = scene();
        let mut auto_small = AdaptiveBroadphase::new();
        for _ in 0..70 {
            auto_small.update(&small, 1.0 / 60.0, None);
            assert_eq!(auto_small.active_kind(), BroadPhaseKind::SweepAndPrune);
        }
    }

    #[test]
    fn auto_grows_into_grid_when_the_scene_scales_up() {
        let mut bodies = sparse_bodies(400);
        let mut auto = AdaptiveBroadphase::new();
        for _ in 0..70 {
            auto.update(&bodies, 1.0 / 60.0, None);
        }
        assert_eq!(auto.active_kind(), BroadPhaseKind::SweepAndPrune);
        bodies.extend(grid_bodies(3000, 2.0));
        for _ in 0..70 {
            auto.update(&bodies, 1.0 / 60.0, None);
        }
        assert_eq!(auto.active_kind(), BroadPhaseKind::UniformGrid);
        let mut grid = UniformGrid::with_cell_size(auto.grid_cell_size());
        grid.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active(), grid.active());
    }

    #[test]
    fn auto_does_not_flap_on_transient_middle_band_votes() {
        // 600 dense bodies vote SAP; a single coarse body briefly appears and
        // disappears. Fewer than 3 consecutive dissenting votes must not
        // switch the backend.
        let mut bodies = grid_bodies(600, 2.0);
        let mut auto = AdaptiveBroadphase::new();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::SweepAndPrune);
        bodies.push(RigidBody::new_box(Vec3::ZERO, Vec3::splat(100.0), 0.0));
        auto.update(&bodies, 1.0 / 60.0, None);
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::SweepAndPrune);
        bodies.pop();
        auto.update(&bodies, 1.0 / 60.0, None);
        assert_eq!(auto.active_kind(), BroadPhaseKind::SweepAndPrune);
    }
}
