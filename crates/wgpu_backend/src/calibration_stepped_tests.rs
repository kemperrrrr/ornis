//! Tests of the explicitly stepped calibration used by hosts without
//! background threads (WebAssembly and loading-screen drivers).

use super::*;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempCache(PathBuf);

impl TempCache {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "ornis-calibration-stepped-test-{}-{}.json",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
    }
    fn cache(&self) -> cache::CalibrationCache {
        cache::CalibrationCache::new(&self.0)
    }
}

impl Drop for TempCache {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        for suffix in ["lock", "tmp"] {
            let mut name = self.0.as_os_str().to_owned();
            name.push(format!(".{suffix}"));
            let _ = std::fs::remove_file(PathBuf::from(name));
        }
    }
}

/// Deterministic load probe: scripted samples first, then a default.
struct ScriptedLoad {
    samples: std::sync::Mutex<VecDeque<Option<f64>>>,
    default: Option<f64>,
}

impl ScriptedLoad {
    fn new(default: Option<f64>) -> Arc<Self> {
        Arc::new(Self {
            samples: std::sync::Mutex::new(VecDeque::new()),
            default,
        })
    }

    fn scripted(samples: impl IntoIterator<Item = Option<f64>>) -> Arc<Self> {
        Arc::new(Self {
            samples: std::sync::Mutex::new(samples.into_iter().collect()),
            default: None,
        })
    }
}

impl SystemLoadSource for ScriptedLoad {
    fn sample(&self) -> Option<f64> {
        self.samples
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(self.default)
    }

    fn source(&self) -> &'static str {
        "scripted"
    }
}

/// Kernel with deterministic CPU/GPU timings; `synthetic` is `None` for a
/// real-time pass used to exercise the timer-resolution repetition.
struct SyntheticKernel {
    size: usize,
    runs: Arc<AtomicUsize>,
    cpu_ns: f64,
    gpu_ns: f64,
    last_gpu: bool,
    synthetic: bool,
}

impl SyntheticKernel {
    fn run(&mut self, gpu: bool) -> CalibrationWork {
        self.runs.fetch_add(1, Ordering::SeqCst);
        self.last_gpu = gpu;
        CalibrationWork {
            units: self.size as u64,
            items: self.size as u64,
        }
    }
}

impl CalibrationKernel for SyntheticKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(false))
    }
    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(true))
    }
    fn synthetic_ns(&self) -> Option<f64> {
        self.synthetic.then_some(if self.last_gpu {
            self.gpu_ns
        } else {
            self.cpu_ns
        })
    }
}

struct CountingBenchmark {
    runs: Arc<AtomicUsize>,
    sizes: &'static [usize],
    classes: &'static [&'static str],
    cpu_ns: f64,
    gpu_ns: f64,
    synthetic: bool,
    fail_prepare: bool,
}

impl CountingBenchmark {
    fn new(runs: Arc<AtomicUsize>) -> Self {
        Self {
            runs,
            sizes: &[100, 200, 400],
            classes: &["work"],
            cpu_ns: 1_000_000.0,
            gpu_ns: 2_000_000.0,
            synthetic: true,
            fail_prepare: false,
        }
    }
}

impl CalibrationBenchmark for CountingBenchmark {
    fn subsystem(&self) -> &'static str {
        "stepped-counting"
    }
    fn version(&self) -> u32 {
        1
    }
    fn classes(&self) -> &'static [&'static str] {
        self.classes
    }
    fn sizes(&self) -> &'static [usize] {
        self.sizes
    }
    fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        if self.fail_prepare {
            return Err("prepare failed".to_owned());
        }
        Ok(Box::new(SyntheticKernel {
            size,
            runs: self.runs.clone(),
            cpu_ns: self.cpu_ns,
            gpu_ns: self.gpu_ns,
            last_gpu: false,
            synthetic: self.synthetic,
        }))
    }
}

/// Drive the manager until a terminal step or a safety limit.
fn drive(manager: &CalibrationManager, limit: usize) -> (CalibrationStep, usize) {
    for step in 1..=limit {
        match manager.step_calibration() {
            CalibrationStep::Pending => {}
            CalibrationStep::Finished(status) => return (CalibrationStep::Finished(status), step),
            CalibrationStep::Idle => return (CalibrationStep::Idle, step),
        }
    }
    panic!("stepped calibration did not finish in {limit} steps");
}

fn finished(manager: &CalibrationManager, limit: usize) -> CalibrationStatus {
    match drive(manager, limit).0 {
        CalibrationStep::Finished(status) => status,
        other => panic!("expected finished calibration, got {other:?}"),
    }
}

#[test]
fn stepped_request_completes_in_short_steps_and_stores_cache() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark::new(runs.clone())),
        CalibrationAdapter::default(),
    );
    assert_eq!(manager.step_calibration(), CalibrationStep::Idle);
    assert_eq!(manager.pending_steps(), 0);

    manager.allow_calibration();
    let handle = sub.request_stepped(1);
    assert_eq!(handle.status(), CalibrationStatus::Pending);
    assert_eq!(manager.pending_steps(), 1);

    let (outcome, steps) = drive(&manager, 10_000);
    let CalibrationStep::Finished(CalibrationStatus::Ready(calibration)) = outcome else {
        panic!("stepped calibration did not finish ready: {outcome:?}");
    };
    assert!(steps > 10, "calibration must be split into short steps");
    assert_eq!(manager.pending_steps(), 0);
    assert_eq!(manager.step_calibration(), CalibrationStep::Idle);
    assert_eq!(
        handle.status(),
        CalibrationStatus::Ready(calibration.clone())
    );
    assert!(Arc::ptr_eq(
        handle.completed().expect("completed calibration"),
        &calibration
    ));
    assert!(runs.load(Ordering::SeqCst) > 0);

    let key = CalibrationKey::current(
        &CountingBenchmark::new(Arc::new(AtomicUsize::new(0))),
        CalibrationAdapter::default(),
        1,
    );
    assert_eq!(temp.cache().load(&key), Some(calibration.as_ref().clone()));
    let metadata = &calibration.metadata;
    assert_eq!(metadata.load_source, "unknown");
    assert_eq!(metadata.load_before, None);
    assert_eq!(metadata.load_after, None);
    assert!(!metadata.forced);
    assert_eq!(metadata.recalibrations, 0);
    assert!(calibration.classes["work"].linear_models().is_some());
}

#[test]
fn stepped_request_reuses_pending_job_and_cached_result() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark::new(runs.clone())),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let first = sub.request_stepped(1);
    let second = sub.request_stepped(1);
    assert_eq!(manager.pending_steps(), 1);
    let status = finished(&manager, 10_000);
    let CalibrationStatus::Ready(calibration) = status else {
        panic!("expected ready calibration, got {status:?}");
    };
    let a = first.completed().expect("first handle completed");
    let b = second.completed().expect("second handle completed");
    assert!(Arc::ptr_eq(a, b));
    assert_eq!(
        first.status(),
        CalibrationStatus::Ready(calibration.clone())
    );
    assert!(runs.load(Ordering::SeqCst) > 0);

    // A fresh manager with the same cache reuses the stored result without
    // running a single calibration pass.
    let fresh_runs = Arc::new(AtomicUsize::new(0));
    let fresh = test_manager(temp.cache());
    let fresh_sub = fresh.register(
        Arc::new(CountingBenchmark::new(fresh_runs.clone())),
        CalibrationAdapter::default(),
    );
    fresh.allow_calibration();
    let handle = fresh_sub.request_stepped(1);
    let CalibrationStep::Finished(CalibrationStatus::Ready(cached)) = fresh.step_calibration()
    else {
        panic!("cached calibration must finish on the first step");
    };
    assert_eq!(fresh_runs.load(Ordering::SeqCst), 0);
    assert_eq!(cached.key, calibration.key);
    assert_eq!(handle.status(), CalibrationStatus::Ready(cached));
    assert_eq!(fresh.pending_steps(), 0);
}

#[test]
fn stepped_calibration_outside_window_is_deferred_without_measuring() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark::new(runs.clone())),
        CalibrationAdapter::default(),
    );
    let handle = sub.request_stepped(1);
    assert_eq!(
        handle.status(),
        CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
    );
    assert_eq!(manager.pending_steps(), 0);
    assert_eq!(manager.step_calibration(), CalibrationStep::Idle);
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(!temp.0.exists());

    // A job queued while the window is open is dropped when the host closes
    // the window before the next step.
    manager.allow_calibration();
    let handle = sub.request_stepped(2);
    assert_eq!(manager.pending_steps(), 1);
    assert!(matches!(
        manager.step_calibration(),
        CalibrationStep::Pending
    ));
    let runs_before_close = runs.load(Ordering::SeqCst);
    manager.disallow_calibration();
    let outcome = finished(&manager, 1_000);
    assert_eq!(
        outcome,
        CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
    );
    assert_eq!(runs.load(Ordering::SeqCst), runs_before_close);
    assert_eq!(
        handle.status(),
        CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
    );
    assert_eq!(manager.pending_steps(), 0);
    assert!(!temp.0.exists());
}

#[test]
fn stepped_calibration_defers_under_load_and_records_low_load() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    manager.set_load_source(ScriptedLoad::new(Some(0.8)));
    let sub = manager.register(
        Arc::new(CountingBenchmark::new(runs.clone())),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let handle = sub.request_stepped(1);
    assert_eq!(
        finished(&manager, 100),
        CalibrationStatus::Deferred(DeferredReason::Load {
            busy_fraction: 0.8,
            threshold: DEFAULT_LOAD_THRESHOLD,
        })
    );
    assert_eq!(
        handle.status(),
        CalibrationStatus::Deferred(DeferredReason::Load {
            busy_fraction: 0.8,
            threshold: DEFAULT_LOAD_THRESHOLD,
        })
    );
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(!temp.0.exists());

    let low_runs = Arc::new(AtomicUsize::new(0));
    let low = test_manager(TempCache::new().cache());
    low.set_load_source(ScriptedLoad::new(Some(0.1)));
    let low_sub = low.register(
        Arc::new(CountingBenchmark::new(low_runs.clone())),
        CalibrationAdapter::default(),
    );
    low.allow_calibration();
    let _handle = low_sub.request_stepped(1);
    let CalibrationStatus::Ready(calibration) = finished(&low, 10_000) else {
        panic!("low load must allow calibration");
    };
    assert!(low_runs.load(Ordering::SeqCst) > 0);
    assert_eq!(calibration.metadata.load_before, Some(0.1));
    assert_eq!(calibration.metadata.load_after, Some(0.1));
    assert_eq!(calibration.metadata.load_source, "scripted");
    assert_eq!(calibration.metadata.load_threshold, DEFAULT_LOAD_THRESHOLD);
}

#[test]
fn stepped_calibration_discards_result_when_load_rises_between_sizes() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    manager.set_load_source(ScriptedLoad::scripted([Some(0.1), Some(0.8)]));
    let mut benchmark = CountingBenchmark::new(runs.clone());
    benchmark.sizes = &[100, 200];
    let sub = manager.register(Arc::new(benchmark), CalibrationAdapter::default());
    manager.allow_calibration();
    let _handle = sub.request_stepped(1);
    assert_eq!(
        finished(&manager, 10_000),
        CalibrationStatus::Deferred(DeferredReason::LoadDuringMeasurement {
            busy_fraction: 0.8,
            threshold: DEFAULT_LOAD_THRESHOLD,
        })
    );
    assert!(runs.load(Ordering::SeqCst) > 0);
    assert!(!temp.0.exists());
}

#[test]
fn stepped_calibration_discards_result_when_load_rises_after_measuring() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    manager.set_load_source(ScriptedLoad::scripted([Some(0.1), Some(0.1), Some(0.8)]));
    let mut benchmark = CountingBenchmark::new(runs.clone());
    benchmark.sizes = &[100];
    let sub = manager.register(Arc::new(benchmark), CalibrationAdapter::default());
    manager.allow_calibration();
    let _handle = sub.request_stepped(1);
    assert_eq!(
        finished(&manager, 10_000),
        CalibrationStatus::Deferred(DeferredReason::LoadDuringMeasurement {
            busy_fraction: 0.8,
            threshold: DEFAULT_LOAD_THRESHOLD,
        })
    );
    assert!(runs.load(Ordering::SeqCst) > 0);
    assert!(!temp.0.exists());
}

#[test]
fn stepped_timer_resolution_uses_repeated_series() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = test_manager(temp.cache());
    let mut benchmark = CountingBenchmark::new(runs.clone());
    benchmark.sizes = &[100];
    benchmark.synthetic = false;
    let sub = manager.register(Arc::new(benchmark), CalibrationAdapter::default());
    manager.allow_calibration();
    let _handle = sub.request_stepped(1);
    let CalibrationStatus::Ready(calibration) = finished(&manager, 10_000) else {
        panic!("real-time stepped calibration must finish ready");
    };
    let sample = &calibration.classes["work"].samples[0];
    assert!(sample.cpu_ns > 0.0 && sample.gpu_ns > 0.0);
    // Without repetition one block runs 1 warmup + 3 timed passes; six blocks
    // run 24 passes. Coarse timer resolution repeats each timed pass.
    assert!(
        runs.load(Ordering::SeqCst) > 100,
        "expected repeated timed series, got {} runs",
        runs.load(Ordering::SeqCst)
    );
}

#[test]
fn stepped_calibration_reports_prepare_and_kernel_failures() {
    let temp = TempCache::new();
    let manager = test_manager(temp.cache());
    let mut benchmark = CountingBenchmark::new(Arc::new(AtomicUsize::new(0)));
    benchmark.fail_prepare = true;
    let sub = manager.register(Arc::new(benchmark), CalibrationAdapter::default());
    manager.allow_calibration();
    let _handle = sub.request_stepped(1);
    assert_eq!(
        finished(&manager, 100),
        CalibrationStatus::Failed("prepare failed".to_owned())
    );
    assert!(!temp.0.exists());

    struct FailingKernel;
    impl CalibrationKernel for FailingKernel {
        fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
            Ok(CalibrationWork {
                units: 100,
                items: 100,
            })
        }
        fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
            Err("gpu pass failed".to_owned())
        }
    }
    struct FailingBenchmark;
    impl CalibrationBenchmark for FailingBenchmark {
        fn subsystem(&self) -> &'static str {
            "stepped-failing"
        }
        fn version(&self) -> u32 {
            1
        }
        fn classes(&self) -> &'static [&'static str] {
            &["work"]
        }
        fn sizes(&self) -> &'static [usize] {
            &[100]
        }
        fn prepare(
            &self,
            _class: &str,
            _size: usize,
        ) -> Result<Box<dyn CalibrationKernel>, String> {
            Ok(Box::new(FailingKernel))
        }
    }
    let failing = test_manager(TempCache::new().cache());
    let failing_sub = failing.register(Arc::new(FailingBenchmark), CalibrationAdapter::default());
    failing.allow_calibration();
    let _handle = failing_sub.request_stepped(1);
    assert_eq!(
        finished(&failing, 100),
        CalibrationStatus::Failed("gpu pass failed".to_owned())
    );
}

#[test]
fn stepped_queues_are_isolated_per_manager() {
    let first = test_manager(TempCache::new().cache());
    let second = test_manager(TempCache::new().cache());
    let runs = Arc::new(AtomicUsize::new(0));
    first.allow_calibration();
    second.allow_calibration();
    let sub = first.register(
        Arc::new(CountingBenchmark::new(runs.clone())),
        CalibrationAdapter::default(),
    );
    let _handle = sub.request_stepped(1);
    assert_eq!(first.pending_steps(), 1);
    assert_eq!(second.pending_steps(), 0);
    assert_eq!(second.step_calibration(), CalibrationStep::Idle);
    assert_eq!(first.pending_steps(), 1);
    assert!(matches!(
        finished(&first, 10_000),
        CalibrationStatus::Ready(_)
    ));
    assert_eq!(first.pending_steps(), 0);
}
