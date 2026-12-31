// qual:allow(srp, file_length=514) reason: "calibration selection regression suite with shared synthetic fixtures; splitting it would duplicate the fixtures and helpers"
use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn sample(workload: u64, gpu_faster: bool) -> CalibrationSample {
    CalibrationSample {
        size: workload as usize,
        workload,
        items: workload,
        cpu_ns: if gpu_faster { 20.0 } else { 10.0 },
        gpu_ns: if gpu_faster { 10.0 } else { 20.0 },
        ..Default::default()
    }
}

fn linear_sample(workload: u64, cpu_ns: f64, gpu_ns: f64) -> CalibrationSample {
    CalibrationSample {
        size: workload as usize,
        workload,
        items: workload,
        cpu_ns,
        gpu_ns,
        ..Default::default()
    }
}

fn key() -> CalibrationKey {
    CalibrationKey {
        subsystem: "test".to_owned(),
        version: 1,
        adapter: CalibrationAdapter::default(),
        cpu: "cpu".to_owned(),
        logical_cpus: 8,
        rayon_threads: 1,
        debug_build: false,
        build_profile: String::new(),
    }
}

/// Linear models CPU(N) = 1000 + N and GPU(N) = 2000 + 0.25N.
/// GPU wins below 0.95*CPU from N = 1501 and CPU wins above 1.05*CPU
/// below N = 1188, so the hysteresis band is [1188, 1501].
fn calibration() -> Calibration {
    let samples = [1_000u64, 2_000, 4_000, 8_000, 16_000]
        .into_iter()
        .map(|n| {
            let cpu = 1_000.0 + n as f64;
            let gpu = 2_000.0 + 0.25 * n as f64;
            linear_sample(n, cpu, gpu)
        })
        .collect();
    Calibration {
        key: key(),
        classes: [("work".to_owned(), ClassCalibration::from_samples(samples))]
            .into_iter()
            .collect(),
        metadata: Default::default(),
    }
}

fn select(
    selector: &mut CalibratedSelector,
    cal: Option<&Calibration>,
    workload: u64,
    threads: usize,
) -> CalibratedChoice {
    selector.choose(
        Selection {
            mode: AdaptiveExecution::Auto,
            calibration: cal,
            class: "work",
            workload,
            capabilities: Some(GpuCapabilities {
                storage_buffers: 8,
                max_buffer_bytes: 1_024,
            }),
            requirements: GpuRequirements {
                storage_buffers: 7,
                max_buffer_bytes: 512,
                scene_supported: true,
            },
        },
        threads,
    )
}

#[test]
fn crossover_and_hysteresis_are_derived_from_measurements() {
    use CalibratedChoice as C;
    let cal = calibration();
    let class = &cal.classes["work"];
    let band = class.band.unwrap();
    assert_eq!(
        band,
        CalibrationBand {
            to_cpu: 1_188,
            to_gpu: 1_501
        }
    );
    let (cpu, gpu) = class.linear_models().expect("linear models");
    assert!((cpu.a_ns - 1_000.0).abs() < 1e-6);
    assert!((cpu.b_ns_per_unit - 1.0).abs() < 1e-6);
    assert!((gpu.a_ns - 2_000.0).abs() < 1e-6);
    assert!((gpu.b_ns_per_unit - 0.25).abs() < 1e-6);
    assert!(cpu.fit_error < 1e-9 && gpu.fit_error < 1e-9);

    let mut s = CalibratedSelector::default();
    let sequence = [
        (0, C::EmptyCpu),
        (1, C::SmallCpu),
        (band.to_cpu - 1, C::SmallCpu),
        (band.to_cpu, C::HysteresisCpu),
        (band.to_gpu - 1, C::HysteresisCpu),
        (band.to_gpu, C::Gpu),
        (band.to_gpu + 1, C::Gpu),
        (band.to_gpu - 1, C::HysteresisGpu),
        (band.to_cpu, C::HysteresisGpu),
        (band.to_cpu - 1, C::SmallCpu),
        (band.to_cpu + 1, C::HysteresisCpu),
    ];
    for (workload, expected) in sequence {
        assert_eq!(
            select(&mut s, Some(&cal), workload, 1),
            expected,
            "{workload}"
        );
    }
    assert_eq!(ClassCalibration::from_samples(vec![]).band, None);
    assert_eq!(
        ClassCalibration::from_samples(vec![sample(10, true), sample(100, false)]).band,
        None
    );
    // Fewer than three points cannot build a reliable model: CPU is kept.
    assert_eq!(
        ClassCalibration::from_samples(vec![sample(1_000, true), sample(8_000, true)]).band,
        None
    );
}

#[test]
fn missing_calibration_fallback_and_thread_changes() {
    use CalibratedChoice as C;
    let cal = calibration();
    let band = cal.classes["work"].band.unwrap();
    let gpu_workload = band.to_gpu;
    let hyst_workload = band.to_gpu - 1;
    let mut s = CalibratedSelector::default();
    assert_eq!(select(&mut s, None, gpu_workload, 1), C::UncalibratedCpu);
    assert_eq!(select(&mut s, Some(&cal), gpu_workload, 1), C::Gpu);
    assert_eq!(
        select(&mut s, Some(&cal), hyst_workload, 1),
        C::HysteresisGpu
    );
    assert_eq!(select(&mut s, None, hyst_workload, 2), C::UncalibratedCpu);
    assert_eq!(
        select(&mut s, Some(&cal), hyst_workload, 1),
        C::HysteresisCpu
    );
    assert_eq!(select(&mut s, Some(&cal), gpu_workload, 5), C::Gpu);
    assert_eq!(
        select(&mut s, Some(&cal), hyst_workload, 6),
        C::HysteresisCpu
    );
    assert_eq!(select(&mut s, Some(&cal), gpu_workload, 5), C::Gpu);

    s.record_fallback();
    assert!(!s.on_gpu());
    assert_eq!(select(&mut s, Some(&cal), gpu_workload, 5), C::DeferredCpu);
    assert_eq!(
        select(&mut s, Some(&cal), hyst_workload, 5),
        C::HysteresisCpu
    );
    assert_eq!(select(&mut s, Some(&cal), gpu_workload, 5), C::Gpu);
}

#[test]
fn manual_modes_and_capabilities() {
    use CalibratedChoice as C;
    let cal = calibration();
    let caps = GpuCapabilities {
        storage_buffers: 8,
        max_buffer_bytes: 1_024,
    };
    let req = GpuRequirements {
        storage_buffers: 8,
        max_buffer_bytes: 1_024,
        scene_supported: true,
    };
    let mut base = Selection {
        mode: AdaptiveExecution::Cpu,
        calibration: Some(&cal),
        class: "work",
        workload: 8_000,
        capabilities: Some(caps),
        requirements: req,
    };
    let mut s = CalibratedSelector::default();
    assert_eq!(s.choose(base, 1), C::ManualCpu);
    base.mode = AdaptiveExecution::Gpu;
    base.calibration = None;
    assert_eq!(s.choose(base, 1), C::ManualGpu);
    base.capabilities = None;
    assert_eq!(s.choose(base, 1), C::Unavailable(GpuUnavailable::NoAdapter));

    base.mode = AdaptiveExecution::Auto;
    base.calibration = Some(&cal);
    base.capabilities = Some(GpuCapabilities {
        storage_buffers: 7,
        ..caps
    });
    assert_eq!(
        s.choose(base, 1),
        C::Unavailable(GpuUnavailable::StorageLimits)
    );
    base.capabilities = Some(GpuCapabilities {
        max_buffer_bytes: 1_023,
        ..caps
    });
    assert_eq!(
        s.choose(base, 1),
        C::Unavailable(GpuUnavailable::StorageLimits)
    );
    base.capabilities = Some(caps);
    base.requirements.scene_supported = false;
    assert_eq!(
        s.choose(base, 1),
        C::Unavailable(GpuUnavailable::UnsupportedScene)
    );
    assert!(!s.on_gpu());
    base.requirements.scene_supported = true;
    assert_eq!(s.choose(base, 1), C::DeferredCpu);
    assert_eq!(s.choose(base, 1), C::Gpu);
}

struct TempCache(std::path::PathBuf);

impl TempCache {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "ornis-calibration-test-{}-{}.json",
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
        for path in persistence::related(&self.0) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[path = "calibration_persistence_tests.rs"]
mod persistence;

#[test]
fn cache_requires_every_key_component_to_match() {
    let temp = TempCache::new();
    std::fs::write(
        &temp.0,
        r#"{"gpu_threshold":123,"gpu_dispatch_ns":1.0,"cpu_dispatch_ns":2.0,"calibrated_at":"legacy","unknown":true}"#,
    )
    .unwrap();
    let cache = temp.cache();
    let cal = calibration();
    cache.store(&cal).unwrap();
    assert_eq!(cache.load(&cal.key), Some(cal.clone()));

    let mut changed = Vec::new();
    let mut k = cal.key.clone();
    k.subsystem = "other".into();
    changed.push(k);
    let mut k = cal.key.clone();
    k.version += 1;
    changed.push(k);
    let mut k = cal.key.clone();
    k.adapter.vendor += 1;
    changed.push(k);
    let mut k = cal.key.clone();
    k.adapter.device += 1;
    changed.push(k);
    let mut k = cal.key.clone();
    k.adapter.driver = "new driver".into();
    changed.push(k);
    let mut k = cal.key.clone();
    k.adapter.driver_info = "new version".into();
    changed.push(k);
    let mut k = cal.key.clone();
    k.adapter.device_type = AdapterDeviceType::IntegratedGpu;
    changed.push(k);
    let mut k = cal.key.clone();
    k.cpu = "other cpu".into();
    changed.push(k);
    for threads in [2, 5, 6] {
        let mut k = cal.key.clone();
        k.rayon_threads = threads;
        changed.push(k);
    }
    for k in changed {
        assert_eq!(cache.load(&k), None, "{k:?}");
    }

    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&temp.0).unwrap()).unwrap();
    assert_eq!(json["gpu_threshold"], 123);
    assert_eq!(json["unknown"], true);
    let legacy: crate::ProfilerConfig = serde_json::from_value(json).unwrap();
    assert_eq!(legacy.gpu_threshold, 123);

    let mut newer = cal.clone();
    newer.key.version += 1;
    cache.store(&newer).unwrap();
    assert_eq!(cache.load(&cal.key), None);
    assert_eq!(cache.load(&newer.key), Some(newer.clone()));
    cache.invalidate(&newer.key).unwrap();
    assert_eq!(cache.load(&newer.key), None);

    std::fs::write(&temp.0, "corrupt").unwrap();
    assert_eq!(cache.load(&cal.key), None);
}

#[test]
fn adapter_device_type_is_in_key_and_old_entries_are_preserved() {
    let kinds = [
        (
            wgpu::DeviceType::DiscreteGpu,
            AdapterDeviceType::DiscreteGpu,
            "discrete_gpu",
            AdapterMemory::Dedicated,
        ),
        (
            wgpu::DeviceType::IntegratedGpu,
            AdapterDeviceType::IntegratedGpu,
            "integrated_gpu",
            AdapterMemory::Shared,
        ),
        (
            wgpu::DeviceType::VirtualGpu,
            AdapterDeviceType::VirtualGpu,
            "virtual_gpu",
            AdapterMemory::Unknown,
        ),
        (
            wgpu::DeviceType::Cpu,
            AdapterDeviceType::Cpu,
            "cpu",
            AdapterMemory::Shared,
        ),
        (
            wgpu::DeviceType::Other,
            AdapterDeviceType::Other,
            "other",
            AdapterMemory::Unknown,
        ),
    ];
    for (wgpu_kind, expected, name, memory) in kinds {
        let kind = AdapterDeviceType::from_wgpu(wgpu_kind);
        assert_eq!(kind, expected);
        assert_eq!(kind.as_str(), name);
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(json, format!("\"{name}\""));
        assert_eq!(
            serde_json::from_str::<AdapterDeviceType>(&json).unwrap(),
            kind
        );
        let adapter = CalibrationAdapter {
            device_type: kind,
            ..CalibrationAdapter::default()
        };
        assert_eq!(adapter.memory_kind(), memory);
    }
    assert_eq!(AdapterDeviceType::default(), AdapterDeviceType::Unknown);
    assert_eq!(
        CalibrationAdapter::default().memory_kind(),
        AdapterMemory::Unknown
    );

    let temp = TempCache::new();
    let cache = temp.cache();
    let mut legacy = calibration();
    legacy.key.adapter.device_type = AdapterDeviceType::Unknown;
    let mut value = serde_json::to_value(&legacy).unwrap();
    value["key"]["adapter"]
        .as_object_mut()
        .unwrap()
        .remove("device_type");
    std::fs::write(
        &temp.0,
        serde_json::to_vec(&serde_json::json!({
            "gpu_threshold": 321,
            "calibrations": [value],
        }))
        .unwrap(),
    )
    .unwrap();
    let decoded: Calibration = serde_json::from_value(value).unwrap();
    assert_eq!(decoded.key.adapter.device_type, AdapterDeviceType::Unknown);
    assert_eq!(
        cache.load(&legacy.key),
        Some(decoded),
        "legacy entry stays readable"
    );

    let mut integrated = calibration();
    integrated.key.adapter.device_type = AdapterDeviceType::IntegratedGpu;
    assert_eq!(cache.load(&integrated.key), None);
    cache.store(&integrated).unwrap();
    assert_eq!(cache.load(&integrated.key), Some(integrated.clone()));

    let mut discrete = integrated.clone();
    discrete.key.adapter.device_type = AdapterDeviceType::DiscreteGpu;
    assert_eq!(cache.load(&discrete.key), None);
    cache.store(&discrete).unwrap();
    assert_eq!(cache.load(&integrated.key), Some(integrated.clone()));
    assert_eq!(cache.load(&discrete.key), Some(discrete.clone()));

    // Storing the same key replaces its entry instead of adding another.
    cache.store(&integrated).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&temp.0).unwrap()).unwrap();
    assert_eq!(json["gpu_threshold"], 321);
    let entries = json["calibrations"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        3,
        "legacy, integrated and discrete entries stay"
    );
}

struct FakeBenchmark {
    version: u32,
    runs: Arc<AtomicUsize>,
    gate: Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
}

struct FakeKernel {
    size: usize,
}

impl CalibrationKernel for FakeKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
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

impl CalibrationBenchmark for FakeBenchmark {
    fn subsystem(&self) -> &'static str {
        "fake"
    }
    fn version(&self) -> u32 {
        self.version
    }
    fn classes(&self) -> &'static [&'static str] {
        &["work"]
    }
    fn sizes(&self) -> &'static [usize] {
        &[10, 100]
    }
    fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        let (lock, cv) = self.gate.as_ref();
        let open = lock.lock().unwrap();
        let _open = cv.wait_while(open, |open| !*open).unwrap();
        self.runs.fetch_add(1, Ordering::Relaxed);
        Ok(Box::new(FakeKernel { size }))
    }
}

fn ready(handle: &CalibrationHandle) -> Arc<Calibration> {
    match handle.wait(Duration::from_secs(10)) {
        CalibrationStatus::Ready(cal) => cal,
        other => panic!("calibration did not finish: {other:?}"),
    }
}

#[test]
fn background_calibration_reuses_cache_and_recalculates_changed_keys() {
    let temp = TempCache::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let make = |version| -> Arc<dyn CalibrationBenchmark> {
        Arc::new(FakeBenchmark {
            version,
            runs: runs.clone(),
            gate: gate.clone(),
        })
    };
    let manager = test_manager(temp.cache());
    manager.allow_calibration();
    let sub = manager.register(make(1), CalibrationAdapter::default());
    let handle = sub.request(1).unwrap();
    // The worker cannot finish while the gate is closed; starting still returns.
    assert!(matches!(handle.status(), CalibrationStatus::Pending));
    *gate.0.lock().unwrap() = true;
    gate.1.notify_all();
    let first = ready(&handle);
    assert_eq!(runs.load(Ordering::Relaxed), 2);

    // A new process-like manager reads the persisted result.
    let manager = test_manager(temp.cache());
    manager.allow_calibration();
    let cached = ready(
        &manager
            .register(make(1), CalibrationAdapter::default())
            .request(1)
            .unwrap(),
    );
    assert_eq!(cached, first);
    assert_eq!(runs.load(Ordering::Relaxed), 2);

    for threads in [2, 5, 6] {
        let before = runs.load(Ordering::Relaxed);
        let cal = ready(
            &manager
                .register(make(1), CalibrationAdapter::default())
                .request(threads)
                .unwrap(),
        );
        assert_eq!(cal.key.rayon_threads, threads);
        assert_eq!(runs.load(Ordering::Relaxed), before + 2);
    }
    let newer = ready(
        &manager
            .register(make(2), CalibrationAdapter::default())
            .request(1)
            .unwrap(),
    );
    assert_eq!(newer.key.version, 2);
    assert_eq!(temp.cache().load(&first.key), None);

    let sub = manager.register(make(2), CalibrationAdapter::default());
    let before = runs.load(Ordering::Relaxed);
    manager.allow_calibration();
    ready(&sub.recalibrate(1));
    assert_eq!(runs.load(Ordering::Relaxed), before + 2);
}

#[path = "calibration_decision_tests.rs"]
mod decision_tests;

#[path = "calibration_block_tests.rs"]
mod block_tests;
