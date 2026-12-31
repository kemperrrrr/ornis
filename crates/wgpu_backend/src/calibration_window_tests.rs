//! Tests of the explicit calibration window, cancellation and deferred writes.

use super::*;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

struct TempCache(PathBuf);

impl TempCache {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "ornis-calibration-window-test-{}-{}.json",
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

struct CountingKernel {
    size: usize,
    runs: Arc<AtomicUsize>,
}

impl CalibrationKernel for CountingKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_micros(20) {
            std::hint::spin_loop();
        }
        Ok(CalibrationWork {
            units: self.size as u64,
            items: self.size as u64,
        })
    }
    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        self.run_cpu()
    }
}

struct CountingBenchmark {
    runs: Arc<AtomicUsize>,
}

impl CalibrationBenchmark for CountingBenchmark {
    fn subsystem(&self) -> &'static str {
        "counting"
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
    fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        Ok(Box::new(CountingKernel {
            size,
            runs: self.runs.clone(),
        }))
    }
}

fn ready(handle: &CalibrationHandle) -> Arc<Calibration> {
    match handle.wait(Duration::from_secs(10)) {
        CalibrationStatus::Ready(cal) => cal,
        other => panic!("calibration did not finish: {other:?}"),
    }
}

#[test]
fn closed_window_defers_without_reading_or_measuring() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = CalibrationManager::new(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark { runs: runs.clone() }),
        CalibrationAdapter::default(),
    );
    for step in 0..3_000 {
        let threads = if step % 500 == 0 { 1 + step % 3 } else { 1 };
        let handle = sub.request(threads).unwrap();
        assert_eq!(
            handle.status(),
            CalibrationStatus::Deferred(DeferredReason::OutsideWindow),
            "step {step}"
        );
    }
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(!temp.0.exists(), "closed window must not touch the cache");

    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    let calibration = ready(&handle);
    assert!(runs.load(Ordering::SeqCst) > 0);
    manager.disallow_calibration();
    assert!(!manager.calibration_allowed());
    let after = runs.load(Ordering::SeqCst);
    // A ready result stays available during the game; another thread count
    // is deferred instead of measuring.
    assert_eq!(
        sub.request(1).unwrap().status(),
        CalibrationStatus::Ready(calibration)
    );
    let other = sub.request(2).unwrap();
    assert_eq!(
        other.status(),
        CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
    );
    assert_eq!(runs.load(Ordering::SeqCst), after);
}

struct BlockingKernel {
    runs: Arc<AtomicUsize>,
    started: Arc<std::sync::mpsc::Sender<()>>,
    release: Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
}

impl CalibrationKernel for BlockingKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        let _ = self.started.send(());
        let (lock, cv) = self.release.as_ref();
        let guard = lock.lock().unwrap();
        let _guard = cv.wait_while(guard, |release| !*release).unwrap();
        Ok(CalibrationWork {
            units: 100,
            items: 100,
        })
    }
    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        self.run_cpu()
    }
}

struct BlockingBenchmark {
    runs: Arc<AtomicUsize>,
    started: Arc<std::sync::mpsc::Sender<()>>,
    release: Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
}

impl CalibrationBenchmark for BlockingBenchmark {
    fn subsystem(&self) -> &'static str {
        "blocking"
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
    fn prepare(&self, _class: &str, _size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        Ok(Box::new(BlockingKernel {
            runs: self.runs.clone(),
            started: self.started.clone(),
            release: self.release.clone(),
        }))
    }
}

#[test]
fn closing_window_waits_for_running_pass_and_discards_partial_calibration() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let release = Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let manager = CalibrationManager::new(temp.cache());
    let sub = manager.register(
        Arc::new(BlockingBenchmark {
            runs: runs.clone(),
            started: Arc::new(started_tx),
            release: release.clone(),
        }),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    started_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("first pass started");
    let closer = {
        let manager = manager.clone();
        std::thread::spawn(move || manager.disallow_calibration())
    };
    std::thread::sleep(Duration::from_millis(50));
    assert!(
        !closer.is_finished(),
        "close must wait for the running pass"
    );
    {
        let (lock, cv) = release.as_ref();
        *lock.lock().unwrap() = true;
        cv.notify_all();
    }
    closer.join().unwrap();
    assert_eq!(
        handle.wait(Duration::from_secs(10)),
        CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
    );
    let after_close = runs.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(runs.load(Ordering::SeqCst), after_close);
    assert!(
        !temp.0.exists(),
        "partial calibration must not be stored in the cache"
    );
}

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    }
    fn normal(&mut self) -> f64 {
        let a = self.uniform();
        let b = self.uniform();
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

struct NoisyKernel {
    rng: Rng,
    last: Option<bool>,
    elapsed: f64,
}

impl CalibrationKernel for NoisyKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(false))
    }
    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(true))
    }
    fn synthetic_ns(&self) -> Option<f64> {
        Some(self.elapsed)
    }
}

impl NoisyKernel {
    fn run(&mut self, gpu: bool) -> CalibrationWork {
        self.last = Some(gpu);
        let base = if gpu { 1_000_000.0 } else { 1_010_000.0 };
        self.elapsed = base * (0.25 * self.rng.normal()).exp();
        CalibrationWork {
            units: 8_000,
            items: 8_000,
        }
    }
}

struct UncertainBenchmark {
    calibrations: Arc<AtomicUsize>,
}

impl CalibrationBenchmark for UncertainBenchmark {
    fn subsystem(&self) -> &'static str {
        "uncertain-window"
    }
    fn version(&self) -> u32 {
        1
    }
    fn classes(&self) -> &'static [&'static str] {
        &["work"]
    }
    fn sizes(&self) -> &'static [usize] {
        &[8_000]
    }
    fn prepare(&self, _class: &str, _size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        self.calibrations.fetch_add(1, Ordering::Relaxed);
        Ok(Box::new(NoisyKernel {
            rng: Rng(0x1234_5678_9abc_def1),
            last: None,
            elapsed: 0.0,
        }))
    }
}

#[test]
fn recalibration_runs_only_in_new_windows_and_respects_limit() {
    let temp = TempCache::new();
    let count = Arc::new(AtomicUsize::new(0));
    let manager = CalibrationManager::new(temp.cache());
    let sub = manager.register(
        Arc::new(UncertainBenchmark {
            calibrations: count.clone(),
        }),
        CalibrationAdapter::default(),
    );

    manager.allow_calibration();
    let first = ready(&sub.request(1).unwrap());
    assert!(first.metadata.needs_recalibration);
    assert_eq!(first.metadata.recalibrations, 0);
    assert_eq!(count.load(Ordering::Relaxed), 1);

    manager.disallow_calibration();
    for _ in 0..100 {
        let handle = sub.request(1).unwrap();
        assert!(matches!(handle.status(), CalibrationStatus::Ready(_)));
    }
    assert_eq!(count.load(Ordering::Relaxed), 1);

    for attempt in 1..=MAX_RECALIBRATIONS {
        manager.allow_calibration();
        let next = ready(&sub.request(1).unwrap());
        assert_eq!(next.metadata.recalibrations, attempt);
        assert_eq!(count.load(Ordering::Relaxed), 1 + attempt as usize);
        manager.disallow_calibration();
    }

    manager.allow_calibration();
    let exhausted = ready(&sub.request(1).unwrap());
    assert_eq!(exhausted.metadata.recalibrations, MAX_RECALIBRATIONS);
    assert_eq!(
        count.load(Ordering::Relaxed),
        1 + MAX_RECALIBRATIONS as usize
    );
}

#[test]
fn online_corrections_are_written_only_in_allowed_window() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = CalibrationManager::new(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark { runs: runs.clone() }),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    let calibration = ready(&handle);
    manager.disallow_calibration();
    let before = std::fs::read(&temp.0).unwrap();

    let correction = OnlineCorrection {
        class: "work".into(),
        workload: 100,
        on_gpu: true,
        cpu_ns: 20.0,
        gpu_ns: 10.0,
        evidence: vec![(20.0, 10.0); 3],
    };
    let updated = sub
        .correct(&handle, &calibration, correction)
        .expect("correction applied");
    assert_eq!(updated.metadata.online_corrections, 1);
    assert_eq!(std::fs::read(&temp.0).unwrap(), before);

    manager.allow_calibration();
    let after = temp.cache().load(&calibration.key).unwrap();
    assert_eq!(after.metadata.online_corrections, 1);
}

#[test]
fn recalibration_mark_is_written_only_in_allowed_window() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let manager = CalibrationManager::new(temp.cache());
    let sub = manager.register(
        Arc::new(CountingBenchmark { runs: runs.clone() }),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    let calibration = ready(&handle);
    manager.disallow_calibration();
    let before = std::fs::read(&temp.0).unwrap();
    let marked = sub
        .mark_needs_recalibration(&handle, &calibration)
        .expect("marked");
    assert!(marked.metadata.needs_recalibration);
    assert_eq!(std::fs::read(&temp.0).unwrap(), before);
    manager.allow_calibration();
    let after = temp.cache().read(&calibration.key).unwrap();
    assert!(after.metadata.needs_recalibration);
}
