use super::BTreeMap;
use super::cache::CalibrationCache;
use super::{
    Calibration, CalibrationAdapter, CalibrationBenchmark, CalibrationKey, CalibrationMetadata,
    CalibrationSample, ClassCalibration, MAX_RECALIBRATIONS,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Why automatic calibration was postponed instead of measuring now.
#[derive(Clone, Debug, PartialEq)]
pub enum DeferredReason {
    /// The host has not opened a calibration window.
    OutsideWindow,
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
/// Calibration jobs are serialized, so one global slot is enough and it is
/// visible to the rayon workers that run the measured closure.
static PASS_CONTEXT: Mutex<Option<PassContext>> = Mutex::new(None);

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

#[derive(Debug)]
struct ManagerInner {
    cache: CalibrationCache,
    jobs: Mutex<std::collections::HashMap<Request, CalibrationHandle>>,
    schedule: Arc<Schedule>,
    pending: Mutex<Vec<PendingWrite>>,
}

/// Process-wide or isolated registry of background calibrations.
#[derive(Clone, Debug)]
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
            }),
        }
    }

    /// Register a subsystem benchmark. No measurement starts until the
    /// subsystem requests a calibration in an allowed window.
    pub fn register(
        &self,
        benchmark: Arc<dyn CalibrationBenchmark>,
        adapter: CalibrationAdapter,
    ) -> CalibratedSubsystem {
        CalibratedSubsystem {
            manager: self.clone(),
            benchmark,
            adapter,
            local: Arc::new(Mutex::new(BTreeMap::new())),
            generation: Arc::new(std::sync::atomic::AtomicU32::new(0)),
        }
    }

    /// Cache used by this manager.
    pub fn cache(&self) -> &CalibrationCache {
        &self.inner.cache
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
    pub fn calibration_allowed(&self) -> bool {
        self.inner.schedule.is_allowed()
    }

    /// Current calibration window number. It changes whenever the host
    /// opens a window, so a deferred calibration is retried once per window.
    pub fn calibration_window(&self) -> u64 {
        self.inner.schedule.window()
    }

    /// Write queued online corrections and recalibration marks to disk.
    /// Called when a calibration window opens, at shutdown, and by tools.
    pub fn flush_pending(&self) {
        let ops = {
            let mut pending = self.inner.pending.lock().unwrap_or_else(|e| e.into_inner());
            std::mem::take(&mut *pending)
        };
        for op in ops {
            match op {
                PendingWrite::Correction { base, correction } => {
                    report_cache(fallback::correct(&self.inner.cache, &base, &correction));
                }
                PendingWrite::MarkRecalibration { key } => {
                    report_cache(self.inner.cache.mark_for_recalibration(&key));
                }
            }
        }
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

struct Job {
    manager: CalibrationManager,
    benchmark: Arc<dyn CalibrationBenchmark>,
    adapter: CalibrationAdapter,
    threads: usize,
    recalibrate: bool,
    schedule: Arc<Schedule>,
    generation: u64,
}

enum JobError {
    Cancelled,
    Failed(String),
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
    /// Outside a calibration window this never reads the cache or starts a
    /// measurement: it returns a handle deferred until the next allowed
    /// window, so automatic mode stays on CPU (or keeps a previous result).
    /// Returns None only if another thread currently holds the registry lock;
    /// the caller should use CPU and try again on the next pass.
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
            handle.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
            local.insert(threads, handle.clone());
            return Some(handle);
        }
        let handle = self.start(threads, false);
        local.insert(threads, handle.clone());
        Some(handle)
    }

    /// Discard the in-memory result for this thread count and measure again
    /// in the background when a calibration window is open. Outside a window
    /// the request is deferred and the previous result stays active.
    pub fn recalibrate(&self, threads: usize) -> CalibrationHandle {
        let threads = threads.max(1);
        let handle = if self.manager.inner.schedule.is_allowed() {
            let handle = self.start(threads, true);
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

    /// Changes whenever this subsystem starts a recalibration.
    pub fn generation(&self) -> u32 {
        self.generation.load(Ordering::Acquire)
    }

    /// Whether the manager currently allows calibration measurements.
    pub fn calibration_allowed(&self) -> bool {
        self.manager.inner.schedule.is_allowed()
    }

    /// Current calibration window number of the manager.
    pub fn calibration_window(&self) -> u64 {
        self.manager.inner.schedule.window()
    }

    fn start(&self, threads: usize, recalibrate: bool) -> CalibrationHandle {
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
        let job = Job {
            manager: self.manager.clone(),
            benchmark: self.benchmark.clone(),
            adapter: self.adapter.clone(),
            threads,
            recalibrate,
            schedule,
            generation,
        };
        let worker = handle.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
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
                        Err(JobError::Failed(error)) => CalibrationStatus::Failed(error),
                    });
                });
            if let Err(error) = spawned {
                handle.finish(CalibrationStatus::Failed(error.to_string()));
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = job;
            worker.finish(CalibrationStatus::Failed(
                "background calibration is unavailable on this platform".to_owned(),
            ));
        }
        handle
    }
}

impl Job {
    fn execute(self) -> Result<Calibration, JobError> {
        // Serialize measurements so concurrent calibrations do not distort
        // each other's timings.
        static BENCH_LOCK: Mutex<()> = Mutex::new(());
        let _guard = BENCH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
        let recalibrations = if self.recalibrate {
            fallback::clear(&self.manager.inner.cache, &key);
            report_cache(self.manager.inner.cache.mark_for_recalibration(&key));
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
                }
                benchmark.finish();
                Ok(())
            };
            benchmark.run_with_threads(self.threads, &mut measure)
        });
        if let Err(error) = result {
            if error == CANCELLED || !self.schedule.is_allowed() {
                return Err(JobError::Cancelled);
            }
            return Err(JobError::Failed(error));
        }
        if checkpoint().is_err() {
            return Err(JobError::Cancelled);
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
        let metadata = CalibrationMetadata {
            duration_ns,
            needs_recalibration,
            online_corrections: 0,
            recalibrations,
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
mod measure;
use measure::measure_kernel;

#[path = "calibration_fallback.rs"]
mod fallback;
#[path = "calibration_runtime_correct.rs"]
mod online_correct;

#[cfg(test)]
pub(super) use measure::measure_kernel as test_measure;
