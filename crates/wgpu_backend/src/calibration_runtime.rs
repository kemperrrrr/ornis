use super::BTreeMap;
use super::cache::CalibrationCache;
use super::{
    Calibration, CalibrationAdapter, CalibrationBenchmark, CalibrationKey, CalibrationMetadata,
    CalibrationSample, ClassCalibration,
};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// State of a background calibration.
#[derive(Clone, Debug)]
pub enum CalibrationStatus {
    /// Calibration has not finished; automatic execution uses CPU.
    Pending,
    /// Calibration is ready.
    Ready(Arc<Calibration>),
    /// Calibration failed; automatic execution remains on CPU.
    Failed(String),
}

#[derive(Debug)]
struct Shared {
    status: Mutex<CalibrationStatus>,
    completed: OnceLock<CalibrationStatus>,
    changed: Condvar,
    latest: Mutex<Option<Arc<Calibration>>>,
    revision: std::sync::atomic::AtomicU32,
}

/// Shared handle to one calibration, including cache loading.
#[derive(Clone, Debug)]
pub struct CalibrationHandle {
    shared: Arc<Shared>,
}

impl CalibrationHandle {
    fn new() -> Self {
        Self {
            shared: Arc::new(Shared {
                status: Mutex::new(CalibrationStatus::Pending),
                completed: OnceLock::new(),
                changed: Condvar::new(),
                latest: Mutex::new(None),
                revision: std::sync::atomic::AtomicU32::new(0),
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

#[derive(Debug)]
struct ManagerInner {
    cache: CalibrationCache,
    jobs: Mutex<std::collections::HashMap<Request, CalibrationHandle>>,
}

/// Process-wide or isolated registry of background calibrations.
#[derive(Clone, Debug)]
pub struct CalibrationManager {
    inner: Arc<ManagerInner>,
}

impl CalibrationManager {
    /// Create an isolated manager using the given cache.
    pub fn new(cache: CalibrationCache) -> Self {
        Self {
            inner: Arc::new(ManagerInner {
                cache,
                jobs: Mutex::new(std::collections::HashMap::new()),
            }),
        }
    }

    /// Register a subsystem benchmark. No measurement starts until the
    /// subsystem requests a calibration or executes an automatic pass.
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
    cache: CalibrationCache,
    benchmark: Arc<dyn CalibrationBenchmark>,
    adapter: CalibrationAdapter,
    threads: usize,
    recalibrate: bool,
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
    /// Returns None only if another thread currently holds the registry lock;
    /// the caller should use CPU and try again on the next pass.
    pub fn request(&self, threads: usize) -> Option<CalibrationHandle> {
        let threads = threads.max(1);
        let mut local = self.local.try_lock().ok()?;
        if let Some(handle) = local.get(&threads) {
            return Some(handle.clone());
        }
        let handle = self.start(threads, false);
        local.insert(threads, handle.clone());
        Some(handle)
    }

    /// Discard the in-memory result for this thread count and measure again
    /// in the background.
    pub fn recalibrate(&self, threads: usize) -> CalibrationHandle {
        let threads = threads.max(1);
        let handle = self.start(threads, true);
        self.local
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(threads, handle.clone());
        self.generation
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        handle
    }

    /// Changes whenever this subsystem starts a recalibration.
    pub fn generation(&self) -> u32 {
        self.generation.load(std::sync::atomic::Ordering::Acquire)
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
            return handle.clone();
        }
        let handle = CalibrationHandle::new();
        jobs.insert(request, handle.clone());
        let job = Job {
            cache: self.manager.inner.cache.clone(),
            benchmark: self.benchmark.clone(),
            adapter: self.adapter.clone(),
            threads,
            recalibrate,
        };
        let worker = handle.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let spawned = std::thread::Builder::new()
                .name("ornis-calibration".to_owned())
                .spawn(move || {
                    let result =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.execute()))
                            .unwrap_or_else(|_| Err("calibration worker panicked".to_owned()));
                    worker.finish(match result {
                        Ok(cal) => CalibrationStatus::Ready(Arc::new(cal)),
                        Err(error) => CalibrationStatus::Failed(error),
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
    fn execute(self) -> Result<Calibration, String> {
        // Serialize measurements so concurrent calibrations do not distort
        // each other's timings.
        static BENCH_LOCK: Mutex<()> = Mutex::new(());
        let _guard = BENCH_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let key = CalibrationKey::current(self.benchmark.as_ref(), self.adapter, self.threads);
        if !self.recalibrate
            && let Some(cached) = self.cache.load(&key)
        {
            return Ok(cached);
        }
        if self.recalibrate {
            report_cache(self.cache.mark_for_recalibration(&key));
        }
        let start = Instant::now();
        let mut classes = BTreeMap::new();
        let benchmark = self.benchmark.as_ref();
        let mut measure = || {
            // Measure the same size of different classes one after another,
            // allowing a subsystem to reuse resources of that size.
            for &size in benchmark.sizes() {
                for &class in benchmark.classes() {
                    let mut kernel = benchmark.prepare(class, size)?;
                    let sample = measure_kernel(kernel.as_mut(), size)?;
                    classes
                        .entry(class.to_owned())
                        .or_insert_with(Vec::new)
                        .push(sample);
                }
            }
            benchmark.finish();
            Ok(())
        };
        benchmark.run_with_threads(self.threads, &mut measure)?;
        let duration_ns = start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
        let classes: BTreeMap<String, ClassCalibration> = classes
            .into_iter()
            .map(|(name, samples)| (name, ClassCalibration::from_samples(samples)))
            .collect();
        let needs_recalibration = classes
            .values()
            .flat_map(|c| &c.samples)
            .any(CalibrationSample::is_unstable);
        if needs_recalibration {
            eprintln!(
                "ornis: unstable calibration for {}; result will be measured again on next load",
                key.subsystem
            );
        }
        let calibration = Calibration {
            key,
            classes,
            metadata: CalibrationMetadata {
                duration_ns,
                needs_recalibration,
                online_corrections: 0,
            },
        };
        // A read-only user directory must not disable an otherwise valid
        // in-memory calibration.
        report_cache(self.cache.store(&calibration));
        Ok(calibration)
    }
}

fn report_cache(result: Result<(), String>) {
    if let Err(error) = result {
        eprintln!("ornis: calibration cache: {error}");
    }
}

#[path = "calibration_measure.rs"]
mod measure;
use measure::measure_kernel;

#[path = "calibration_runtime_correct.rs"]
mod online_correct;
