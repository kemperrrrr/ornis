use super::BTreeMap;
use super::cache::CalibrationCache;
use super::{
    Calibration, CalibrationAdapter, CalibrationBenchmark, CalibrationKernel, CalibrationKey,
    CalibrationSample, CalibrationWork, ClassCalibration,
};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const TIMED_ITERATIONS: usize = 3;
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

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
    changed: Condvar,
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
                changed: Condvar::new(),
            }),
        }
    }

    /// Return the current status without waiting for calibration.
    pub fn status(&self) -> CalibrationStatus {
        match self.shared.status.try_lock() {
            Ok(status) => status.clone(),
            Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner().clone(),
            Err(std::sync::TryLockError::WouldBlock) => CalibrationStatus::Pending,
        }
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
        *self.shared.status.lock().unwrap_or_else(|e| e.into_inner()) = status;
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
        handle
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
        let mut classes = BTreeMap::new();
        let benchmark = self.benchmark.as_ref();
        let mut measure = || {
            for &class in benchmark.classes() {
                let mut samples = Vec::new();
                for &size in benchmark.sizes() {
                    let mut kernel = benchmark.prepare(class, size)?;
                    samples.push(measure_kernel(kernel.as_mut(), size)?);
                }
                classes.insert(class.to_owned(), ClassCalibration::from_samples(samples));
            }
            Ok(())
        };
        benchmark.run_with_threads(self.threads, &mut measure)?;
        let calibration = Calibration { key, classes };
        // A read-only user directory must not disable an otherwise valid
        // in-memory calibration.
        let _ = self.cache.store(&calibration);
        Ok(calibration)
    }
}

fn measure_kernel(
    kernel: &mut dyn CalibrationKernel,
    size: usize,
) -> Result<CalibrationSample, String> {
    kernel.run_cpu()?;
    kernel.run_gpu()?;
    let mut cpu = Vec::with_capacity(TIMED_ITERATIONS);
    let mut gpu = Vec::with_capacity(TIMED_ITERATIONS);
    let mut work = CalibrationWork::default();
    for iteration in 0..TIMED_ITERATIONS {
        if iteration % 2 == 0 {
            work = timed(&mut cpu, || kernel.run_cpu())?;
            timed(&mut gpu, || kernel.run_gpu())?;
        } else {
            timed(&mut gpu, || kernel.run_gpu())?;
            work = timed(&mut cpu, || kernel.run_cpu())?;
        }
    }
    cpu.sort_by(f64::total_cmp);
    gpu.sort_by(f64::total_cmp);
    Ok(CalibrationSample {
        size,
        workload: work.units,
        items: work.items,
        cpu_ns: cpu[TIMED_ITERATIONS / 2],
        gpu_ns: gpu[TIMED_ITERATIONS / 2],
    })
}

fn timed(
    times: &mut Vec<f64>,
    run: impl FnOnce() -> Result<CalibrationWork, String>,
) -> Result<CalibrationWork, String> {
    let start = Instant::now();
    let work = run()?;
    times.push(start.elapsed().as_secs_f64() * NANOS_PER_SECOND);
    Ok(work)
}
