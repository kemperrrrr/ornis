//! Tests of the system load gate: deferral, metadata and cache compatibility.

use super::*;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct TempCache(PathBuf);

impl TempCache {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "ornis-calibration-load-test-{}-{}.json",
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

/// Deterministic load probe: returns scripted samples first, then a default.
struct ScriptedLoad {
    samples: std::sync::Mutex<VecDeque<Option<f64>>>,
    default: std::sync::Mutex<Option<f64>>,
    calls: AtomicUsize,
}

impl ScriptedLoad {
    fn new(default: Option<f64>) -> Arc<Self> {
        Arc::new(Self {
            samples: std::sync::Mutex::new(VecDeque::new()),
            default: std::sync::Mutex::new(default),
            calls: AtomicUsize::new(0),
        })
    }

    fn script(&self, samples: impl IntoIterator<Item = Option<f64>>) {
        let mut queue = self.samples.lock().unwrap();
        queue.clear();
        queue.extend(samples);
    }

    fn set_default(&self, value: Option<f64>) {
        *self.default.lock().unwrap() = value;
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl SystemLoadSource for ScriptedLoad {
    fn sample(&self) -> Option<f64> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(value) = self.samples.lock().unwrap().pop_front() {
            return value;
        }
        *self.default.lock().unwrap()
    }

    fn source(&self) -> &'static str {
        "scripted"
    }
}

struct CountingKernel {
    size: usize,
    runs: Arc<AtomicUsize>,
}

impl CalibrationKernel for CountingKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        self.runs.fetch_add(1, Ordering::SeqCst);
        Ok(CalibrationWork {
            units: self.size as u64,
            items: self.size as u64,
        })
    }
    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        self.run_cpu()
    }
    fn synthetic_ns(&self) -> Option<f64> {
        Some(1_000_000.0)
    }
}

struct CountingBenchmark {
    runs: Arc<AtomicUsize>,
}

impl CalibrationBenchmark for CountingBenchmark {
    fn subsystem(&self) -> &'static str {
        "counting-load"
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

fn deferred(handle: &CalibrationHandle) -> DeferredReason {
    match handle.wait(Duration::from_secs(10)) {
        CalibrationStatus::Deferred(reason) => reason,
        other => panic!("calibration was not deferred: {other:?}"),
    }
}

fn fixture(
    load: Option<f64>,
) -> (
    TempCache,
    Arc<ScriptedLoad>,
    CalibrationManager,
    CalibratedSubsystem,
    Arc<AtomicUsize>,
) {
    let temp = TempCache::new();
    let source = ScriptedLoad::new(load);
    let manager = CalibrationManager::new(temp.cache());
    manager.set_load_source(source.clone());
    let runs = Arc::new(AtomicUsize::new(0));
    let sub = manager.register(
        Arc::new(CountingBenchmark { runs: runs.clone() }),
        CalibrationAdapter::default(),
    );
    (temp, source, manager, sub, runs)
}

#[test]
fn low_load_calibration_runs_and_records_load_before_and_after() {
    let (temp, source, manager, sub, runs) = fixture(Some(0.10));
    assert_eq!(manager.load_threshold(), DEFAULT_LOAD_THRESHOLD);
    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    let calibration = ready(&handle);
    assert!(runs.load(Ordering::SeqCst) > 0);
    let metadata = &calibration.metadata;
    assert_eq!(metadata.load_before, Some(0.10));
    assert_eq!(metadata.load_after, Some(0.10));
    assert_eq!(metadata.load_threshold, DEFAULT_LOAD_THRESHOLD);
    assert_eq!(metadata.load_source, "scripted");
    assert!(!metadata.forced);
    assert!(source.calls() >= 2, "load is sampled before and after");
    manager.disallow_calibration();

    let stored = temp.cache().load(&calibration.key).expect("saved");
    assert_eq!(stored.metadata, calibration.metadata);
    let json = std::fs::read_to_string(&temp.0).unwrap();
    assert!(json.contains("\"load_before\": 0.1"));
    assert!(json.contains("\"load_source\": \"scripted\""));
}

#[test]
fn high_load_defers_without_measuring_and_keeps_previous_cache() {
    let (temp, source, manager, sub, runs) = fixture(Some(0.10));
    manager.allow_calibration();
    let first = ready(&sub.request(1).unwrap());
    let cached = temp.cache().load(&first.key).unwrap();
    let before_file = std::fs::read(&temp.0).unwrap();
    let before_runs = runs.load(Ordering::SeqCst);

    source.set_default(Some(0.80));
    let other = sub.request(2).unwrap();
    match deferred(&other) {
        DeferredReason::Load {
            busy_fraction,
            threshold,
        } => {
            assert!((busy_fraction - 0.80).abs() < 1e-9);
            assert!((threshold - DEFAULT_LOAD_THRESHOLD).abs() < 1e-9);
        }
        other => panic!("unexpected reason: {other:?}"),
    }
    assert_eq!(runs.load(Ordering::SeqCst), before_runs, "no passes");
    assert_eq!(std::fs::read(&temp.0).unwrap(), before_file);

    // The previous result for the same thread count is still used instead of
    // measuring again.
    let same = sub.request(1).unwrap();
    match same.status() {
        CalibrationStatus::Ready(cal) => assert_eq!(cal, first),
        other => panic!("previous result must stay active: {other:?}"),
    }
    assert_eq!(runs.load(Ordering::SeqCst), before_runs);
    assert_eq!(temp.cache().load(&first.key).unwrap(), cached);

    // No load probes while the game runs with the window closed.
    manager.disallow_calibration();
    let calls = source.calls();
    for step in 0..3_000 {
        let threads = if step % 2 == 0 { 2 } else { 3 };
        let handle = sub.request(threads).unwrap();
        assert!(handle.status().is_deferred(), "step {step}");
    }
    assert!(matches!(
        sub.request(1).unwrap().status(),
        CalibrationStatus::Ready(_)
    ));
    assert_eq!(source.calls(), calls, "no probes during game frames");
}

#[test]
fn closed_window_never_probes_load() {
    let (temp, source, _manager, sub, runs) = fixture(Some(0.0));
    for step in 0..1_000 {
        let handle = sub.request(1 + step % 2).unwrap();
        assert_eq!(
            handle.status(),
            CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
        );
    }
    assert_eq!(source.calls(), 0);
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert!(!temp.0.exists());
}

#[test]
fn high_load_with_empty_cache_defers_with_zero_passes() {
    let (temp, source, manager, sub, runs) = fixture(Some(0.80));
    manager.allow_calibration();
    let handle = sub.request(1).unwrap();
    assert!(matches!(deferred(&handle), DeferredReason::Load { .. }));
    assert_eq!(runs.load(Ordering::SeqCst), 0);
    assert_eq!(source.calls(), 1, "only the pre-calibration probe");
    assert!(
        !temp.0.exists(),
        "deferred calibration must not write cache"
    );
    // Repeating inside the same window does not probe again.
    for _ in 0..100 {
        assert!(matches!(
            sub.request(1).unwrap().status(),
            CalibrationStatus::Deferred(DeferredReason::Load { .. })
        ));
    }
    assert_eq!(source.calls(), 1);
}

#[test]
fn load_rise_during_calibration_discards_result_and_keeps_old_cache() {
    for script in [
        vec![Some(0.10), Some(0.80)],
        vec![Some(0.10), Some(0.10), Some(0.80)],
    ] {
        let (temp, source, manager, sub, runs) = fixture(Some(0.10));
        manager.allow_calibration();
        let first = ready(&sub.request(1).unwrap());
        let before_file = std::fs::read(&temp.0).unwrap();
        let before_runs = runs.load(Ordering::SeqCst);

        source.script(script.clone());
        let handle = sub.recalibrate(1);
        match deferred(&handle) {
            DeferredReason::LoadDuringMeasurement {
                busy_fraction,
                threshold,
            } => {
                assert!((busy_fraction - 0.80).abs() < 1e-9);
                assert!((threshold - DEFAULT_LOAD_THRESHOLD).abs() < 1e-9);
            }
            other => panic!("unexpected reason for {script:?}: {other:?}"),
        }
        assert!(runs.load(Ordering::SeqCst) > before_runs, "passes ran");
        assert_eq!(
            std::fs::read(&temp.0).unwrap(),
            before_file,
            "distorted result must not replace the cache"
        );
        let stored = temp.cache().read(&first.key).unwrap();
        assert_eq!(stored, *first);
        assert_eq!(stored.metadata.load_before, Some(0.10));
    }
}

#[test]
fn repeated_load_refusals_do_not_consume_recalibration_limit() {
    let temp = TempCache::new();
    let source = ScriptedLoad::new(Some(0.80));
    let manager = CalibrationManager::new(temp.cache());
    manager.set_load_source(source.clone());
    let runs = Arc::new(AtomicUsize::new(0));
    let benchmark = CountingBenchmark { runs: runs.clone() };
    let adapter = CalibrationAdapter::default();
    let key = CalibrationKey::current(&benchmark, adapter.clone(), 1);
    let sub = manager.register(Arc::new(benchmark), adapter);
    let previous = Calibration {
        key: key.clone(),
        classes: std::collections::BTreeMap::new(),
        metadata: CalibrationMetadata {
            needs_recalibration: true,
            recalibrations: 1,
            ..Default::default()
        },
    };
    temp.cache().store(&previous).unwrap();
    let before_file = std::fs::read(&temp.0).unwrap();

    for attempt in 0..5 {
        manager.allow_calibration();
        let handle = sub.request(1).unwrap();
        assert!(
            matches!(deferred(&handle), DeferredReason::Load { .. }),
            "attempt {attempt}"
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0, "attempt {attempt}");
        assert_eq!(std::fs::read(&temp.0).unwrap(), before_file);
        let stored = temp.cache().read(&key).unwrap();
        assert_eq!(stored.metadata.recalibrations, 1);
        assert!(stored.metadata.needs_recalibration);
        manager.disallow_calibration();
    }

    // The next allowed window with an idle machine retries the recalibration.
    source.set_default(Some(0.10));
    manager.allow_calibration();
    let calibration = ready(&sub.request(1).unwrap());
    assert!(runs.load(Ordering::SeqCst) > 0);
    // The retry produced a stable result, so the uncertainty counter resets:
    // a later drift episode gets its own full budget instead of inheriting the
    // one consumed by the earlier unstable measurement.
    assert!(!calibration.metadata.needs_recalibration);
    assert_eq!(calibration.metadata.recalibrations, 0);
    assert_eq!(calibration.metadata.load_before, Some(0.10));
    let stored = temp.cache().load(&key).unwrap();
    assert_eq!(stored.metadata.recalibrations, 0);
    assert_eq!(stored.metadata.load_before, Some(0.10));
}

#[test]
fn old_cache_without_load_metadata_reads_and_unknown_load_roundtrips() {
    let temp = TempCache::new();
    let cache = temp.cache();
    let key = CalibrationKey {
        subsystem: "legacy-load".to_owned(),
        version: 1,
        adapter: CalibrationAdapter::default(),
        cpu: "cpu".to_owned(),
        logical_cpus: 8,
        rayon_threads: 1,
        debug_build: false,
        build_profile: String::new(),
    };
    let legacy = Calibration {
        key: key.clone(),
        classes: std::collections::BTreeMap::new(),
        metadata: CalibrationMetadata::default(),
    };
    let mut value = serde_json::to_value(&legacy).unwrap();
    let metadata = value["metadata"].as_object_mut().unwrap();
    for field in [
        "load_before",
        "load_after",
        "load_threshold",
        "load_source",
        "forced",
    ] {
        assert!(metadata.remove(field).is_some(), "field {field} present");
    }
    std::fs::write(
        &temp.0,
        serde_json::to_vec(&serde_json::json!({
            "gpu_threshold": 321,
            "calibrations": [value],
        }))
        .unwrap(),
    )
    .unwrap();
    let decoded = cache.load(&key).expect("legacy entry stays readable");
    assert_eq!(decoded.metadata.load_before, None);
    assert_eq!(decoded.metadata.load_after, None);
    assert_eq!(decoded.metadata.load_threshold, 0.0);
    assert_eq!(decoded.metadata.load_source, "");
    assert!(!decoded.metadata.forced);

    // Unknown load: calibration runs, metadata records "unknown" and roundtrips.
    let temp2 = TempCache::new();
    let manager = test_manager(temp2.cache());
    assert_eq!(manager.load_threshold(), DEFAULT_LOAD_THRESHOLD);
    let runs = Arc::new(AtomicUsize::new(0));
    let sub = manager.register(
        Arc::new(CountingBenchmark { runs: runs.clone() }),
        CalibrationAdapter::default(),
    );
    manager.allow_calibration();
    let calibration = ready(&sub.request(1).unwrap());
    assert!(runs.load(Ordering::SeqCst) > 0);
    assert_eq!(calibration.metadata.load_before, None);
    assert_eq!(calibration.metadata.load_after, None);
    assert_eq!(calibration.metadata.load_source, "unknown");
    assert_eq!(calibration.metadata.load_threshold, DEFAULT_LOAD_THRESHOLD);
    assert!(!calibration.metadata.forced);
    let stored = cache::CalibrationCache::new(&temp2.0)
        .read(&calibration.key)
        .expect("unknown load entry saved");
    assert_eq!(stored.metadata, calibration.metadata);
    let json = std::fs::read_to_string(&temp2.0).unwrap();
    assert!(json.contains("\"load_source\": \"unknown\""));
    assert!(json.contains("\"load_before\": null"));
}

#[test]
fn forced_run_bypasses_load_gate_and_is_marked() {
    let (temp, source, manager, sub, runs) = fixture(Some(0.80));
    manager.allow_calibration();
    let calibration = ready(&sub.recalibrate_forced(1));
    assert!(runs.load(Ordering::SeqCst) > 0);
    assert!(calibration.metadata.forced);
    assert_eq!(calibration.metadata.load_before, Some(0.80));
    assert_eq!(calibration.metadata.load_after, Some(0.80));
    assert_eq!(calibration.metadata.load_threshold, DEFAULT_LOAD_THRESHOLD);
    assert!(source.calls() >= 2);
    manager.disallow_calibration();
    let stored = temp.cache().load(&calibration.key).unwrap();
    assert!(stored.metadata.forced);
}

#[test]
fn threshold_is_configurable_and_clamped() {
    let (temp, _source, manager, sub, runs) = fixture(Some(0.80));
    manager.set_load_threshold(0.90);
    assert_eq!(manager.load_threshold(), 0.90);
    manager.allow_calibration();
    let calibration = ready(&sub.request(1).unwrap());
    assert!(runs.load(Ordering::SeqCst) > 0);
    assert_eq!(calibration.metadata.load_threshold, 0.90);
    assert_eq!(calibration.metadata.load_before, Some(0.80));
    assert_eq!(
        temp.cache().read(&calibration.key).unwrap().metadata,
        calibration.metadata
    );

    manager.set_load_threshold(2.0);
    assert_eq!(manager.load_threshold(), 1.0);
    manager.set_load_threshold(-1.0);
    assert_eq!(manager.load_threshold(), 0.0);
    manager.set_load_threshold(f64::NAN);
    assert_eq!(manager.load_threshold(), DEFAULT_LOAD_THRESHOLD);
}

#[test]
fn filetime_ticks_convert_at_100_nanoseconds_per_tick() {
    use super::load::filetime_ticks_to_duration;
    // One FILETIME tick is 100 ns; the old `from_nanos(ticks)` under-reported
    // process CPU time by a factor of 100.
    assert_eq!(filetime_ticks_to_duration(1), Duration::from_nanos(100));
    assert_eq!(
        filetime_ticks_to_duration(10_000_000),
        Duration::from_secs(1)
    );
    // Maximal counters saturate instead of overflowing.
    assert_eq!(
        filetime_ticks_to_duration(u64::MAX),
        Duration::from_nanos(u64::MAX)
    );
}

#[test]
fn averaged_window_keeps_a_real_interval_across_an_anchor_rollover() {
    use super::load::averaged_window_seconds;
    // Fresh anchor: its own age is the window.
    assert!((averaged_window_seconds(1.0, None) - 1.0).abs() < 1e-9);
    // Too-short windows are ignored (timer noise).
    assert_eq!(averaged_window_seconds(0.01, None), 0.0);
    // The regression: the anchor aged past the load-average window while a
    // calibration is running. The previous sample is recent, so the window
    // rolls to that inter-sample interval instead of collapsing to zero.
    let rolled = averaged_window_seconds(61.0, Some(2.0));
    assert!((rolled - 2.0).abs() < 1e-9, "got {rolled}");
    // A stale anchor with no recent checkpoint contributes no subtraction
    // for this sample (the next in-measurement sample has a fresh interval).
    assert_eq!(averaged_window_seconds(120.0, None), 0.0);
    assert_eq!(averaged_window_seconds(120.0, Some(90.0)), 0.0);
}

#[test]
fn own_cpu_fraction_divides_by_window_and_cpus_and_clamps() {
    use super::load::own_cpu_fraction;
    // One fully busy thread for one second on 8 logical CPUs = 1/8.
    assert!((own_cpu_fraction(1.0, 1.0, 8.0) - 0.125).abs() < 1e-9);
    // A zero-length window never produces a fraction.
    assert_eq!(own_cpu_fraction(1.0, 0.0, 8.0), 0.0);
    // A window longer than the load-average horizon is rejected.
    assert_eq!(own_cpu_fraction(60.0, 120.0, 8.0), 0.0);
    // Saturating CPU counters cannot push the fraction above 1.
    assert_eq!(own_cpu_fraction(10_000.0, 1.0, 1.0), 1.0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn platform_load_probe_is_fast_and_within_unit_range() {
    let probe = PlatformLoad::new();
    let mut best = Duration::from_secs(60);
    for _ in 0..3 {
        let start = Instant::now();
        let sample = probe.sample();
        best = best.min(start.elapsed());
        let sample = sample.expect("platform load probe available");
        assert!((0.0..=1.0).contains(&sample), "fraction {sample}");
    }
    assert!(
        best <= Duration::from_millis(200),
        "load probe took {best:?}"
    );
    assert!(!probe.source().is_empty());
}
