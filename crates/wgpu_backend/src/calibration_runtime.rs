// qual:allow(srp, file_length=531) reason: "one calibration runtime: manager facade, background job execution, stepped job state machine, the shared measurement lock and cache fallback share the generation and window invariants"
use super::BTreeMap;
use super::cache::CalibrationCache;
use super::load::{PlatformLoad, SharedLoadSource, SystemLoadSource};
use super::{
    Calibration, CalibrationAdapter, CalibrationBenchmark, CalibrationKey, CalibrationMetadata,
    CalibrationSample, ClassCalibration, MAX_RECALIBRATIONS,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// Why automatic calibration was postponed instead of measuring now.
#[derive(Clone, Debug, PartialEq)]
pub enum DeferredReason {
    /// The host has not opened a calibration window.
    OutsideWindow,
    /// Foreign system load exceeded the configured threshold before measuring.
    Load {
        /// Measured foreign CPU load fraction.
        busy_fraction: f64,
        /// Configured threshold.
        threshold: f64,
    },
    /// Foreign system load exceeded the threshold during measurement; the
    /// result was discarded instead of being stored as stable.
    LoadDuringMeasurement {
        /// Measured foreign CPU load fraction.
        busy_fraction: f64,
        /// Configured threshold.
        threshold: f64,
    },
}

/// Default foreign CPU load threshold for automatic calibration.
pub const DEFAULT_LOAD_THRESHOLD: f64 = 0.30;

struct LoadConfig {
    threshold: f64,
    source: SharedLoadSource,
}

impl std::fmt::Debug for LoadConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadConfig")
            .field("threshold", &self.threshold)
            .field("source", &self.source.source())
            .finish()
    }
}

/// State of a calibration attempt.
#[derive(Clone, Debug, PartialEq)]
pub enum CalibrationStatus {
    /// Calibration is running or waiting for a calibration window.
    Pending,
    /// Calibration is ready.
    Ready(Arc<Calibration>),
    /// Calibration failed; automatic execution remains on CPU.
    Failed(String),
    /// Calibration was not performed; automatic execution stays on CPU or
    /// keeps the previous result until the next allowed window.
    Deferred(DeferredReason),
}

impl CalibrationStatus {
    /// Whether the attempt finished without a ready calibration.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn is_deferred(&self) -> bool {
        matches!(self, Self::Deferred(_))
    }
}

/// Shared permission state for calibration measurements.
///
/// Hosts open a window while calibration may run (loading screen, menu,
/// pause, idle) and close it when gameplay starts. Closing waits until the
/// pass that is currently running finishes, and prevents any new pass.
#[derive(Debug, Default)]
struct ScheduleState {
    allowed: bool,
    window: u64,
    generation: u64,
    active_passes: usize,
}

#[derive(Debug, Default)]
struct Schedule {
    state: Mutex<ScheduleState>,
    changed: Condvar,
}

impl Schedule {
    fn allow(&self) -> u64 {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if !state.allowed {
            state.allowed = true;
            state.window = state.window.wrapping_add(1);
        }
        self.changed.notify_all();
        state.window
    }

    fn close(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.allowed = false;
        state.generation = state.generation.wrapping_add(1);
        while state.active_passes > 0 {
            state = self.changed.wait(state).unwrap_or_else(|e| e.into_inner());
        }
        self.changed.notify_all();
    }

    fn is_allowed(&self) -> bool {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).allowed
    }

    fn window(&self) -> u64 {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).window
    }

    fn generation(&self) -> u64 {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .generation
    }

    fn begin_pass(&self, generation: u64) -> Result<(), ()> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if !state.allowed || state.generation != generation {
            return Err(());
        }
        state.active_passes += 1;
        Ok(())
    }

    fn end_pass(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.active_passes = state.active_passes.saturating_sub(1);
        if state.active_passes == 0 {
            self.changed.notify_all();
        }
    }
}

#[derive(Clone)]
struct PassContext {
    schedule: Arc<Schedule>,
    generation: u64,
}

/// Context of the single calibration job that is allowed to measure.
/// Calibration jobs are serialized by [`MEASURE_LOCK`], so one global slot is
/// enough and it is visible to the rayon workers that run the measured closure.
static PASS_CONTEXT: Mutex<Option<PassContext>> = Mutex::new(None);

/// Thread count a stepped calibration can truthfully be keyed to: the host
/// drives one synchronous step at a time and no worker pool is entered.
pub(crate) const STEPPED_EXECUTION_THREADS: usize = 1;

/// Serializes every calibration measurement across background jobs, explicitly
/// stepped jobs and managers. Besides avoiding timing distortion, this keeps
/// the process-global [`PASS_CONTEXT`] from being overwritten or cleared by a
/// second measurement running on another thread. The stepped driver takes it
/// for one step; a background job holds it for its whole measurement.
pub(crate) static MEASURE_LOCK: Mutex<()> = Mutex::new(());

/// Keeps the current pass counted until it finishes.
pub(crate) struct PassGuard {
    schedule: Arc<Schedule>,
}

impl Drop for PassGuard {
    fn drop(&mut self) {
        self.schedule.end_pass();
    }
}

/// Mark the beginning of one measured pass. Returns None outside a
/// calibration job (unit tests of the measurement helpers).
pub(crate) fn begin_pass() -> Result<Option<PassGuard>, ()> {
    let context = PASS_CONTEXT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(context) = context else {
        return Ok(None);
    };
    context.schedule.begin_pass(context.generation)?;
    Ok(Some(PassGuard {
        schedule: context.schedule.clone(),
    }))
}

/// Check that the calibration window is still open and was not replaced.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn checkpoint() -> Result<(), ()> {
    let context = PASS_CONTEXT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(context) = context else {
        return Ok(());
    };
    let state = context
        .schedule
        .state
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if state.allowed && state.generation == context.generation {
        Ok(())
    } else {
        Err(())
    }
}

struct ContextGuard;

impl Drop for ContextGuard {
    fn drop(&mut self) {
        *PASS_CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

fn with_pass_context<T>(schedule: Arc<Schedule>, generation: u64, job: impl FnOnce() -> T) -> T {
    *PASS_CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(PassContext {
        schedule,
        generation,
    });
    let _reset = ContextGuard;
    job()
}

#[derive(Debug)]
struct Shared {
    status: Mutex<CalibrationStatus>,
    completed: OnceLock<CalibrationStatus>,
    changed: Condvar,
    latest: Mutex<Option<Arc<Calibration>>>,
    revision: std::sync::atomic::AtomicU32,
    window: AtomicU64,
}

/// Shared handle to one calibration, including cache loading.
#[derive(Clone, Debug)]
pub struct CalibrationHandle {
    shared: Arc<Shared>,
}

impl CalibrationHandle {
    fn new(window: u64) -> Self {
        Self {
            shared: Arc::new(Shared {
                status: Mutex::new(CalibrationStatus::Pending),
                completed: OnceLock::new(),
                changed: Condvar::new(),
                latest: Mutex::new(None),
                revision: std::sync::atomic::AtomicU32::new(0),
                window: AtomicU64::new(window),
            }),
        }
    }

    /// Return the current status without waiting or locking.
    pub fn status(&self) -> CalibrationStatus {
        self.shared
            .completed
            .get()
            .cloned()
            .unwrap_or(CalibrationStatus::Pending)
    }

    /// Completed calibration, without cloning or locking.
    pub fn completed(&self) -> Option<&Arc<Calibration>> {
        match self.shared.completed.get() {
            Some(CalibrationStatus::Ready(c)) => Some(c),
            _ => None,
        }
    }

    /// Whether this calibration attempt has finished.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn is_finished(&self) -> bool {
        self.shared.completed.get().is_some()
    }

    /// Calibration window in which this attempt was created or deferred.
    pub fn window(&self) -> u64 {
        self.shared.window.load(Ordering::Acquire)
    }

    /// Wait for completion, for command-line tools and tests only.
    /// Returns the last status if the timeout expires.
    pub fn wait(&self, timeout: Duration) -> CalibrationStatus {
        let status = self.shared.status.lock().unwrap_or_else(|e| e.into_inner());
        let (status, _) = self
            .shared
            .changed
            .wait_timeout_while(status, timeout, |s| matches!(s, CalibrationStatus::Pending))
            .unwrap_or_else(|e| e.into_inner());
        status.clone()
    }

    fn finish(&self, status: CalibrationStatus) {
        let mut current = self.shared.status.lock().unwrap_or_else(|e| e.into_inner());
        let _ = self.shared.completed.set(status.clone());
        *current = status;
        self.shared.changed.notify_all();
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Request {
    path: PathBuf,
    subsystem: &'static str,
    version: u32,
    adapter: CalibrationAdapter,
    threads: usize,
}

/// Write that must not run inside a game frame: online corrections and
/// recalibration marks are kept in memory and flushed in an allowed window
/// or at shutdown.
#[derive(Debug)]
enum PendingWrite {
    Correction {
        base: Calibration,
        correction: super::OnlineCorrection,
    },
    MarkRecalibration {
        key: CalibrationKey,
    },
}

/// Registered subsystem with weak references, so the manager never keeps a
/// benchmark or the GPU resources it owns alive after its engine is dropped.
struct RegisteredSubsystem {
    benchmark: Weak<dyn CalibrationBenchmark>,
    adapter: CalibrationAdapter,
    local: Weak<Mutex<BTreeMap<usize, CalibrationHandle>>>,
    generation: Arc<std::sync::atomic::AtomicU32>,
}

impl RegisteredSubsystem {
    fn is_alive(&self) -> bool {
        self.benchmark.strong_count() > 0 && self.local.strong_count() > 0
    }
}

impl std::fmt::Debug for RegisteredSubsystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegisteredSubsystem")
            .field("adapter", &self.adapter)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
struct ManagerInner {
    cache: CalibrationCache,
    jobs: Mutex<std::collections::HashMap<Request, CalibrationHandle>>,
    schedule: Arc<Schedule>,
    pending: Mutex<Vec<PendingWrite>>,
    load: Mutex<LoadConfig>,
    registry: Mutex<Vec<RegisteredSubsystem>>,
    preloaded: Mutex<std::collections::HashMap<CalibrationKey, Calibration>>,
}

impl Drop for ManagerInner {
    fn drop(&mut self) {
        flush_pending_writes(self);
    }
}

/// Process-wide or isolated registry of background calibrations.
#[derive(Clone, Debug)]
// qual:allow(srp, god_struct) reason: "manager facade: window control, load gate configuration, registration and status queries share one Arc<ManagerInner>"
pub struct CalibrationManager {
    inner: Arc<ManagerInner>,
}

impl CalibrationManager {
    /// Create an isolated manager using the given cache. Calibration is
    /// disabled until the host opens a window with
    /// [`Self::allow_calibration`].
    pub fn new(cache: CalibrationCache) -> Self {
        Self {
            inner: Arc::new(ManagerInner {
                cache,
                jobs: Mutex::new(std::collections::HashMap::new()),
                schedule: Arc::new(Schedule::default()),
                pending: Mutex::new(Vec::new()),
                load: Mutex::new(LoadConfig {
                    threshold: DEFAULT_LOAD_THRESHOLD,
                    source: Arc::new(PlatformLoad::new()),
                }),
                registry: Mutex::new(Vec::new()),
                preloaded: Mutex::new(std::collections::HashMap::new()),
            }),
        }
    }

    /// Register a subsystem benchmark. No measurement starts until the
    /// subsystem requests a calibration in an allowed window.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn register(
        &self,
        benchmark: Arc<dyn CalibrationBenchmark>,
        adapter: CalibrationAdapter,
    ) -> CalibratedSubsystem {
        let local = Arc::new(Mutex::new(BTreeMap::new()));
        let generation = Arc::new(std::sync::atomic::AtomicU32::new(0));
        {
            let mut registry = self
                .inner
                .registry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            registry.retain(RegisteredSubsystem::is_alive);
            registry.push(RegisteredSubsystem {
                benchmark: Arc::downgrade(&benchmark),
                adapter: adapter.clone(),
                local: Arc::downgrade(&local),
                generation: generation.clone(),
            });
        }
        CalibratedSubsystem {
            manager: self.clone(),
            benchmark,
            adapter,
            local,
            generation,
        }
    }

    /// Cache used by this manager.
    pub fn cache(&self) -> &CalibrationCache {
        &self.inner.cache
    }

    /// Loads reusable calibration results from the cache into memory once and
    /// publishes them to registered subsystems for `threads`, without
    /// measuring and without opening the calibration window.
    ///
    /// A later [`CalibratedSubsystem::request`] in a closed window consults
    /// this in-memory snapshot instead of reading the disk, so a game step
    /// uses the saved result even for a subsystem registered after startup.
    /// Returns the number of reusable cache entries loaded.
    pub fn preload_cache(&self, threads: usize) -> usize {
        let entries = self.inner.cache.load_reusable();
        let loaded = entries.len();
        {
            let mut preloaded = self
                .inner
                .preloaded
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            preloaded.clear();
            for entry in entries {
                preloaded.insert(entry.key.clone(), entry);
            }
        }
        for subsystem in self.live_registered() {
            subsystem.publish_cached(threads);
        }
        loaded
    }

    /// Reusable calibration known in memory for `key`: a process-local
    /// fallback result or an entry loaded by [`Self::preload_cache`]. Never
    /// reads the disk and never measures.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn cached(&self, key: &CalibrationKey) -> Option<Arc<Calibration>> {
        if let Some(entry) = fallback::peek(&self.inner.cache, key)
            && entry.metadata.reusable()
        {
            return Some(Arc::new(entry));
        }
        let preloaded = self
            .inner
            .preloaded
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        preloaded
            .get(key)
            .filter(|entry| entry.metadata.reusable())
            .cloned()
            .map(Arc::new)
    }

    /// Requests calibration for every registered subsystem for `threads` in
    /// the current window. A ready or cached result is reused without
    /// measuring; otherwise the job measures in the background (natively) or
    /// in the stepped queue (WebAssembly). Returns the number of live
    /// registered subsystems.
    pub fn request_registered(&self, threads: usize) -> usize {
        let registered = self.live_registered();
        let count = registered.len();
        for subsystem in registered {
            let _ = subsystem.request(threads);
        }
        count
    }

    /// Like [`Self::request_registered`], but queues explicitly stepped jobs
    /// on every platform. Hosts without background threads (WebAssembly)
    /// drive the queue with [`Self::step_calibration`]. Returns the number of
    /// live registered subsystems.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn request_registered_stepped(&self, threads: usize) -> usize {
        let registered = self.live_registered();
        let count = registered.len();
        for subsystem in registered {
            subsystem.request_stepped(threads);
        }
        count
    }

    fn live_registered(&self) -> Vec<CalibratedSubsystem> {
        let mut registry = self
            .inner
            .registry
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        registry.retain(RegisteredSubsystem::is_alive);
        registry
            .iter()
            .filter_map(|entry| {
                let benchmark = entry.benchmark.upgrade()?;
                let local = entry.local.upgrade()?;
                Some(CalibratedSubsystem {
                    manager: self.clone(),
                    benchmark,
                    adapter: entry.adapter.clone(),
                    local,
                    generation: entry.generation.clone(),
                })
            })
            .collect()
    }

    /// Allow calibration measurements, for example while a loading screen,
    /// menu, pause or idle state is shown. Pending corrections from the
    /// previous game session are written to disk here.
    pub fn allow_calibration(&self) {
        self.inner.schedule.allow();
        self.flush_pending();
    }

    /// Close the calibration window: gameplay has started. No new
    /// calibration pass starts; the pass already running is allowed to
    /// finish before this returns, and its incomplete calibration is
    /// discarded.
    pub fn disallow_calibration(&self) {
        self.inner.schedule.close();
    }

    /// Whether a calibration window is open.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn calibration_allowed(&self) -> bool {
        self.inner.schedule.is_allowed()
    }

    /// Current calibration window number. It changes whenever the host
    /// opens a window, so a deferred calibration is retried once per window.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn calibration_window(&self) -> u64 {
        self.inner.schedule.window()
    }

    /// Set the maximum foreign CPU load fraction allowed for automatic
    /// calibration. Values are clamped to `0.0..=1.0`.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn set_load_threshold(&self, threshold: f64) {
        let threshold = if threshold.is_finite() {
            threshold.clamp(0.0, 1.0)
        } else {
            DEFAULT_LOAD_THRESHOLD
        };
        self.inner
            .load
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .threshold = threshold;
    }

    /// Configured maximum foreign CPU load fraction.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn load_threshold(&self) -> f64 {
        self.inner
            .load
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .threshold
    }

    /// Replace the system load probe, for example in tests or tools.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn set_load_source(&self, source: Arc<dyn SystemLoadSource>) {
        self.inner
            .load
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .source = source;
    }

    fn sample_load(&self) -> (Option<f64>, String, f64) {
        let (source, threshold) = {
            let load = self.inner.load.lock().unwrap_or_else(|e| e.into_inner());
            (load.source.clone(), load.threshold)
        };
        let sample = source.sample();
        (sample, source.source().to_owned(), threshold)
    }

    /// Number of calibration jobs waiting for explicit
    /// [`Self::step_calibration`] calls.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn pending_steps(&self) -> usize {
        stepped::pending(self)
    }

    /// Advance the oldest explicitly stepped calibration by one short unit of
    /// work. Hosts without background threads (WebAssembly) call this during
    /// loading and yield to the event loop between calls; native builds use
    /// background workers unless a subsystem requests stepped calibration.
    pub fn step_calibration(&self) -> stepped::CalibrationStep {
        stepped::step(self)
    }

    /// Write queued online corrections and recalibration marks to disk.
    /// Called when a calibration window opens, at shutdown, and by tools.
    pub fn flush_pending(&self) {
        flush_pending_writes(&self.inner);
    }

    fn queue_correction(&self, base: Calibration, correction: super::OnlineCorrection) {
        self.inner
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(PendingWrite::Correction { base, correction });
    }

    fn queue_mark_recalibration(&self, key: CalibrationKey) {
        self.inner
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(PendingWrite::MarkRecalibration { key });
    }
}

fn flush_pending_writes(inner: &ManagerInner) {
    let ops = {
        let mut pending = inner.pending.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *pending)
    };
    for op in ops {
        match op {
            PendingWrite::Correction { base, correction } => {
                report_cache(fallback::correct(&inner.cache, &base, &correction));
            }
            PendingWrite::MarkRecalibration { key } => {
                report_cache(inner.cache.mark_for_recalibration(&key));
            }
        }
    }
}

/// A registered subsystem and its calibrations for different thread counts.
#[derive(Clone)]
pub struct CalibratedSubsystem {
    manager: CalibrationManager,
    benchmark: Arc<dyn CalibrationBenchmark>,
    adapter: CalibrationAdapter,
    local: Arc<Mutex<BTreeMap<usize, CalibrationHandle>>>,
    generation: Arc<std::sync::atomic::AtomicU32>,
}

impl std::fmt::Debug for CalibratedSubsystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CalibratedSubsystem")
            .field("subsystem", &self.benchmark.subsystem())
            .field("adapter", &self.adapter)
            .finish_non_exhaustive()
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct Job {
    manager: CalibrationManager,
    benchmark: Arc<dyn CalibrationBenchmark>,
    adapter: CalibrationAdapter,
    threads: usize,
    recalibrate: bool,
    forced: bool,
    schedule: Arc<Schedule>,
    generation: u64,
}

#[cfg(not(target_arch = "wasm32"))]
enum JobError {
    Cancelled,
    Deferred(DeferredReason),
    Failed(String),
}

/// Manager with a deterministic unknown-load probe for unit tests.
#[cfg(test)]
pub(crate) fn test_manager(cache: CalibrationCache) -> CalibrationManager {
    let manager = CalibrationManager::new(cache);
    manager.set_load_source(Arc::new(super::load::UnknownLoad));
    manager
}

/// Manager using the user's configuration directory.
pub fn global_calibration_manager() -> CalibrationManager {
    static GLOBAL: OnceLock<CalibrationManager> = OnceLock::new();
    GLOBAL
        .get_or_init(|| CalibrationManager::new(CalibrationCache::user()))
        .clone()
}

impl CalibratedSubsystem {
    /// Start calibration for an exact thread count if needed, without waiting.
    ///
    /// Outside a calibration window this never reads the cache file or starts
    /// a measurement: it returns a ready result preloaded into memory by
    /// [`CalibrationManager::preload_cache`], or a handle deferred until the
    /// next allowed window, so automatic mode stays on CPU (or keeps a
    /// previous result). Returns None only if another thread currently holds
    /// the registry lock; the caller should use CPU and try again on the next
    /// pass.
    pub fn request(&self, threads: usize) -> Option<CalibrationHandle> {
        let threads = threads.max(1);
        let mut local = self.local.try_lock().ok()?;
        let allowed = self.manager.inner.schedule.is_allowed();
        let window = self.manager.inner.schedule.window();
        if let Some(handle) = local.get(&threads) {
            match handle.status() {
                CalibrationStatus::Pending => return Some(handle.clone()),
                CalibrationStatus::Ready(calibration) => {
                    let needs_retry = calibration.metadata.needs_recalibration
                        && calibration.metadata.recalibrations < MAX_RECALIBRATIONS;
                    if !needs_retry || !allowed || handle.window() == window {
                        return Some(handle.clone());
                    }
                }
                CalibrationStatus::Failed(_) => {
                    if !allowed || handle.window() == window {
                        return Some(handle.clone());
                    }
                }
                CalibrationStatus::Deferred(_) => {
                    if !allowed || handle.window() == window {
                        return Some(handle.clone());
                    }
                }
            }
        } else if !allowed {
            let handle = CalibrationHandle::new(window);
            if let Some(calibration) = self.cached_result(threads) {
                handle.finish(CalibrationStatus::Ready(calibration));
            } else {
                handle.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
            }
            local.insert(threads, handle.clone());
            return Some(handle);
        }
        let handle = self.start(threads, false, false);
        local.insert(threads, handle.clone());
        Some(handle)
    }

    /// Reusable calibration known in memory for `threads`, without reading
    /// the cache file or measuring.
    fn cached_result(&self, threads: usize) -> Option<Arc<Calibration>> {
        let key = CalibrationKey::current(self.benchmark.as_ref(), self.adapter.clone(), threads);
        self.manager.cached(&key)
    }

    /// Publishes a reusable in-memory result for `threads` unless a job is
    /// already pending or a result is already ready.
    fn publish_cached(&self, threads: usize) -> bool {
        let Some(calibration) = self.cached_result(threads) else {
            return false;
        };
        let mut local = self.local.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(handle) = local.get(&threads)
            && matches!(
                handle.status(),
                CalibrationStatus::Ready(_) | CalibrationStatus::Pending
            )
        {
            return false;
        }
        let handle = CalibrationHandle::new(self.manager.inner.schedule.window());
        handle.finish(CalibrationStatus::Ready(calibration));
        local.insert(threads, handle);
        true
    }

    /// Discard the in-memory result for this thread count and measure again
    /// in the background when a calibration window is open. Outside a window
    /// the request is deferred and the previous result stays active.
    pub fn recalibrate(&self, threads: usize) -> CalibrationHandle {
        self.force_recalibration(threads, false)
    }

    /// Measure again even if the machine is busy; the result is marked as
    /// forced in its metadata. Still requires an open calibration window.
    pub fn recalibrate_forced(&self, threads: usize) -> CalibrationHandle {
        self.force_recalibration(threads, true)
    }

    /// Restart the background calibration, discarding the in-memory result.
    fn force_recalibration(&self, threads: usize, forced: bool) -> CalibrationHandle {
        let threads = threads.max(1);
        let handle = if self.manager.inner.schedule.is_allowed() {
            let handle = self.start(threads, true, forced);
            self.generation.fetch_add(1, Ordering::Release);
            handle
        } else {
            let handle = CalibrationHandle::new(self.manager.inner.schedule.window());
            handle.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
            handle
        };
        self.local
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(threads, handle.clone());
        handle
    }

    /// Start or reuse a calibration advanced only by explicit
    /// [`CalibrationManager::step_calibration`] calls, without a background
    /// thread. Used by hosts without threads (WebAssembly); returns a handle
    /// that stays pending until the host drives it. Outside a calibration
    /// window this never measures or reads the cache file: it returns a ready
    /// result preloaded into memory by [`CalibrationManager::preload_cache`],
    /// or a handle deferred until the next allowed window.
    pub fn request_stepped(&self, threads: usize) -> CalibrationHandle {
        let threads = threads.max(1);
        // Stepped jobs execute one kernel pass per host call on the driving
        // thread and never enter a worker pool (`CalibrationKernel` may be
        // `!Send` on wasm), so they cannot honor a larger rayon pool. Reject a
        // mismatched count instead of measuring on the host and storing the
        // result under the requested pool size. The browser host is single
        // threaded and always requests one thread.
        if threads != STEPPED_EXECUTION_THREADS {
            let handle = CalibrationHandle::new(self.manager.inner.schedule.window());
            handle.finish(CalibrationStatus::Failed(format!(
                "stepped calibration runs on the single host thread; requested {threads} threads"
            )));
            self.local
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(threads, handle.clone());
            return handle;
        }
        let handle = if self.manager.inner.schedule.is_allowed() {
            self.start_with(threads, false, false, true)
        } else {
            let handle = CalibrationHandle::new(self.manager.inner.schedule.window());
            if let Some(calibration) = self.cached_result(threads) {
                handle.finish(CalibrationStatus::Ready(calibration));
            } else {
                handle.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
            }
            handle
        };
        self.local
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(threads, handle.clone());
        handle
    }

    /// Changes whenever this subsystem starts a recalibration.
    pub fn generation(&self) -> u32 {
        self.generation.load(Ordering::Acquire)
    }

    /// Whether the manager currently allows calibration measurements.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn calibration_allowed(&self) -> bool {
        self.manager.inner.schedule.is_allowed()
    }

    /// Current calibration window number of the manager.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn calibration_window(&self) -> u64 {
        self.manager.inner.schedule.window()
    }

    fn start(&self, threads: usize, recalibrate: bool, forced: bool) -> CalibrationHandle {
        #[cfg(target_arch = "wasm32")]
        let stepped = true;
        #[cfg(not(target_arch = "wasm32"))]
        let stepped = false;
        self.start_with(threads, recalibrate, forced, stepped)
    }

    fn start_with(
        &self,
        threads: usize,
        recalibrate: bool,
        forced: bool,
        stepped_mode: bool,
    ) -> CalibrationHandle {
        let request = Request {
            path: self.manager.inner.cache.path().to_path_buf(),
            subsystem: self.benchmark.subsystem(),
            version: self.benchmark.version(),
            adapter: self.adapter.clone(),
            threads,
        };
        let mut jobs = self
            .manager
            .inner
            .jobs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if !recalibrate && let Some(handle) = jobs.get(&request) {
            let reuse = match handle.status() {
                CalibrationStatus::Pending => true,
                CalibrationStatus::Ready(calibration) => {
                    !calibration.metadata.needs_recalibration
                        || calibration.metadata.recalibrations >= MAX_RECALIBRATIONS
                }
                CalibrationStatus::Failed(_) | CalibrationStatus::Deferred(_) => {
                    handle.window() == self.manager.inner.schedule.window()
                }
            };
            if reuse {
                return handle.clone();
            }
        }
        let schedule = self.manager.inner.schedule.clone();
        let window = schedule.window();
        let generation = schedule.generation();
        let handle = CalibrationHandle::new(window);
        jobs.insert(request, handle.clone());
        if stepped_mode {
            let job = stepped::SteppedJob::new(
                self.manager.clone(),
                self.benchmark.clone(),
                self.adapter.clone(),
                threads,
                recalibrate,
                forced,
                schedule,
                generation,
                handle.clone(),
            );
            stepped::enqueue(job);
            return handle;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let job = Job {
                manager: self.manager.clone(),
                benchmark: self.benchmark.clone(),
                adapter: self.adapter.clone(),
                threads,
                recalibrate,
                forced,
                schedule,
                generation,
            };
            let worker = handle.clone();
            let spawned = std::thread::Builder::new()
                .name("ornis-calibration".to_owned())
                .spawn(move || {
                    let result =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.execute()))
                            .unwrap_or_else(|_| {
                                Err(JobError::Failed("calibration worker panicked".to_owned()))
                            });
                    worker.finish(match result {
                        Ok(cal) => CalibrationStatus::Ready(Arc::new(cal)),
                        Err(JobError::Cancelled) => {
                            CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
                        }
                        Err(JobError::Deferred(reason)) => CalibrationStatus::Deferred(reason),
                        Err(JobError::Failed(error)) => CalibrationStatus::Failed(error),
                    });
                });
            if let Err(error) = spawned {
                handle.finish(CalibrationStatus::Failed(error.to_string()));
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (schedule, generation, forced, recalibrate, threads);
            handle.finish(CalibrationStatus::Failed(
                "stepped calibration must be used on this platform".to_owned(),
            ));
        }
        handle
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Job {
    fn execute(self) -> Result<Calibration, JobError> {
        // Serialize against other background jobs and stepped measurements
        // (the shared lock also protects the global pass context).
        let _guard = MEASURE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if !self.schedule.is_allowed() || self.schedule.generation() != self.generation {
            return Err(JobError::Cancelled);
        }
        let key = CalibrationKey::current(self.benchmark.as_ref(), self.adapter, self.threads);
        let previous = fallback::read(&self.manager.inner.cache, &key);
        if !self.recalibrate
            && let Some(entry) = previous.as_ref()
            && entry.metadata.reusable()
        {
            return Ok(entry.clone());
        }
        let (load_before, load_source, threshold) = self.manager.sample_load();
        if !self.forced
            && let Some(busy) = load_before
            && busy > threshold
        {
            return Err(JobError::Deferred(DeferredReason::Load {
                busy_fraction: busy,
                threshold,
            }));
        }
        let recalibrations = if self.recalibrate {
            0
        } else {
            previous
                .as_ref()
                .map_or(0, |c| c.metadata.recalibrations.saturating_add(1))
        };
        let start = Instant::now();
        let mut classes = BTreeMap::new();
        let schedule = self.schedule.clone();
        let generation = self.generation;
        let benchmark = self.benchmark.as_ref();
        let manager = self.manager.clone();
        let forced = self.forced;
        let load_spike = Mutex::new(None);
        let result = with_pass_context(schedule, generation, || {
            let mut measure = || {
                // Measure the same size of different classes one after another,
                // allowing a subsystem to reuse resources of that size.
                for &size in benchmark.sizes() {
                    for &class in benchmark.classes() {
                        if checkpoint().is_err() {
                            return Err(CANCELLED.to_owned());
                        }
                        let mut kernel = benchmark.prepare(class, size)?;
                        let sample = measure_kernel(kernel.as_mut(), size)
                            .map_err(measure::MeasureError::into_message)?;
                        classes
                            .entry(class.to_owned())
                            .or_insert_with(Vec::new)
                            .push(sample);
                    }
                    // Check between classes so a busy machine does not leave
                    // a distorted result marked as stable.
                    if !forced {
                        let (sample, _, threshold) = manager.sample_load();
                        if let Some(busy) = sample
                            && busy > threshold
                        {
                            *load_spike.lock().unwrap_or_else(|e| e.into_inner()) = Some(busy);
                            return Err(CANCELLED.to_owned());
                        }
                    }
                }
                benchmark.finish();
                Ok(())
            };
            benchmark.run_with_threads(self.threads, &mut measure)
        });
        if let Some(busy) = *load_spike.lock().unwrap_or_else(|e| e.into_inner()) {
            return Err(JobError::Deferred(DeferredReason::LoadDuringMeasurement {
                busy_fraction: busy,
                threshold,
            }));
        }
        if let Err(error) = result {
            if error == CANCELLED || !self.schedule.is_allowed() {
                return Err(JobError::Cancelled);
            }
            return Err(JobError::Failed(error));
        }
        if checkpoint().is_err() {
            return Err(JobError::Cancelled);
        }
        let (load_after, _, _) = self.manager.sample_load();
        if !self.forced
            && let Some(busy) = load_after
            && busy > threshold
        {
            return Err(JobError::Deferred(DeferredReason::LoadDuringMeasurement {
                busy_fraction: busy,
                threshold,
            }));
        }
        let duration_ns = start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
        let classes: BTreeMap<String, ClassCalibration> = classes
            .into_iter()
            .map(|(name, samples)| (name, ClassCalibration::from_samples(samples)))
            .collect();
        let needs_recalibration = classes
            .values()
            .flat_map(|c| &c.samples)
            .any(CalibrationSample::needs_recalibration);
        // The counter caps consecutive *uncertain* measurements. A stable
        // result ends the episode and resets it, so later drift signals get a
        // fresh budget instead of sharing the uncertainty retries.
        let recalibrations = if needs_recalibration {
            recalibrations
        } else {
            0
        };
        let metadata = CalibrationMetadata {
            duration_ns,
            needs_recalibration,
            online_corrections: 0,
            recalibrations,
            load_before,
            load_after,
            load_threshold: threshold,
            load_source,
            forced: self.forced,
        };
        metadata.report(&key.subsystem);
        let calibration = Calibration {
            key,
            classes,
            metadata,
        };
        // A read-only user directory must not disable an otherwise valid
        // in-memory calibration.
        fallback::store(&self.manager.inner.cache, &calibration);
        Ok(calibration)
    }
}

pub(crate) const CANCELLED: &str = "calibration cancelled: calibration window closed";

fn report_cache(result: Result<(), String>) {
    if let Err(error) = result {
        eprintln!("ornis: calibration cache: {error}");
    }
}

#[path = "calibration_measure.rs"]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
mod measure;
#[path = "calibration_stepped.rs"]
mod stepped;
#[cfg(not(target_arch = "wasm32"))]
use measure::measure_kernel;
pub use stepped::CalibrationStep;
#[cfg(target_arch = "wasm32")]
pub use stepped::drive_stepped_calibration;

#[path = "calibration_fallback.rs"]
mod fallback;
#[path = "calibration_runtime_correct.rs"]
mod online_correct;

#[cfg(test)]
pub(super) use measure::measure_kernel as test_measure;
