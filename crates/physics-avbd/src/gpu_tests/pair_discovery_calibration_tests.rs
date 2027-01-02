//! Integration and benchmark tests for device-specific pair calibration.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_wgpu_backend::calibration::{CalibrationStatus, cache::CalibrationCache};

use super::pair_discovery_tests::{build_dense_lattice, device};
use crate::{AvbdEngine, GpuPairDiscoveryMode, PairDiscoveryChoice};

const TIMEOUT: Duration = Duration::from_secs(600);

/// Serializes tests that share the global calibration window and prepare
/// counter, so parallel test threads cannot open or close each other's window.
static CALIBRATION_TESTS: Mutex<()> = Mutex::new(());

/// Locks the calibration test mutex and builds an adaptive CPU/GPU pair of
/// engines around a fresh solver. The returned guard must stay alive for the
/// whole test.
fn adaptive_scene(
    side: usize,
    solver_bodies: usize,
    solver_pairs: usize,
) -> Option<(
    MutexGuard<'static, ()>,
    AvbdEngine,
    AvbdEngine,
    Arc<GpuPairDiscovery>,
)> {
    let guard = CALIBRATION_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let (device, queue) = device()?;
    let solver = Arc::new(
        GpuPairDiscovery::new(device, queue, solver_bodies, solver_pairs).expect("solver"),
    );
    let mut cpu = build_dense_lattice(side, false);
    cpu.ensure_scratch();
    let auto = cpu.clone();
    Some((guard, cpu, auto, solver))
}

#[test]
fn adaptive_engine_calibrates_on_device_and_persists_result() {
    let Some((_guard, mut cpu, mut auto, solver)) = adaptive_scene(16, 4_097, 40_960) else {
        return;
    };
    crate::gpu_pairs::allow_test_calibration();
    auto.set_adaptive_gpu_pair_discovery(solver);

    cpu.generate_pairs();
    auto.generate_pairs_gpu_or_cpu();
    assert_eq!(
        auto.gpu_pair_stats().last_choice,
        PairDiscoveryChoice::InitialCpu
    );

    let handle = auto
        .gpu_pair_calibration_handle()
        .expect("adaptive calibration");
    let calibration = match handle.wait(TIMEOUT) {
        CalibrationStatus::Ready(cal) => cal,
        other => panic!("calibration failed: {other:?}"),
    };
    assert_eq!(calibration.key.subsystem, "physics.pair_discovery");
    assert_eq!(
        calibration.key.version,
        crate::PAIR_DISCOVERY_CALIBRATION_VERSION
    );
    assert_eq!(calibration.key.rayon_threads, rayon::current_num_threads());
    for class in ["spheres", "mixed", "sparse", "sparse_mixed"] {
        let samples = &calibration.classes[class].samples;
        assert!(samples.len() >= 5, "{class}: {} samples", samples.len());
        for old in [1_000usize, 4_096, 10_648] {
            assert!(
                samples.iter().any(|s| s.items as usize == old),
                "{class}: size {old} kept"
            );
        }
        assert!(
            samples
                .iter()
                .all(|s| s.workload > 0 && s.cpu_ns > 0.0 && s.gpu_ns > 0.0),
            "{class}: {samples:?}"
        );
        let class = &calibration.classes[class];
        if !calibration.metadata.needs_recalibration {
            assert!(
                class.cpu_model.is_some() && class.gpu_model.is_some(),
                "models stored for {class:?}"
            );
        }
    }

    let path = crate::gpu_pairs::calibration_cache_path();
    let cached = CalibrationCache::new(path).load(&calibration.key);
    if calibration.metadata.needs_recalibration {
        assert_eq!(cached, None, "unstable calibration must not be reused");
    } else {
        assert_eq!(
            &cached.expect("persisted calibration"),
            calibration.as_ref()
        );
    }

    cpu.generate_pairs();
    auto.generate_pairs_gpu_or_cpu();
    let pairs = auto.gpu_pair_stats().last_adaptive_pairs;
    let choice = auto.gpu_pair_stats().last_choice;
    let expected_gpu = calibration.classes["spheres"]
        .band
        .is_some_and(|band| pairs >= band.to_gpu);
    assert_eq!(
        choice.is_device(),
        expected_gpu,
        "{choice:?}, pairs {pairs}"
    );
    let contacts = |e: &crate::AvbdEngine| -> Vec<(usize, usize)> {
        e.pairs.iter().map(|p| (p.a, p.b)).collect()
    };
    assert_eq!(
        (contacts(&cpu), auto.gpu_pair_stats().fallback_steps),
        (contacts(&auto), 0)
    );

    // Once the window closes the cached result stays active and no new
    // calibration passes run during gameplay.
    crate::gpu_pairs::disallow_test_calibration();
    let prepared = crate::gpu_pairs::calibration_prepare_count();
    for _ in 0..50 {
        auto.generate_pairs_gpu_or_cpu();
    }
    assert_eq!(crate::gpu_pairs::calibration_prepare_count(), prepared);
    assert!(!matches!(
        auto.gpu_pair_stats().last_choice,
        PairDiscoveryChoice::UncalibratedCpu | PairDiscoveryChoice::DeferredCpu
    ));

    assert!(auto.set_gpu_pair_discovery_mode(GpuPairDiscoveryMode::Cpu));
    auto.generate_pairs_gpu_or_cpu();
    assert_eq!(
        auto.gpu_pair_stats().last_choice,
        PairDiscoveryChoice::ManualCpu
    );
    assert!(auto.set_gpu_pair_discovery_mode(GpuPairDiscoveryMode::Device));
    auto.generate_pairs_gpu_or_cpu();
    assert_eq!(
        auto.gpu_pair_stats().last_choice,
        PairDiscoveryChoice::Device
    );
}

/// 3000 adaptive game passes without a calibration window perform no
/// calibration passes at all and match the CPU reference.
#[test]
fn adaptive_game_steps_without_window_do_not_calibrate() {
    let Some((_guard, mut cpu, mut auto, solver)) = adaptive_scene(11, 2_049, 20_480) else {
        return;
    };
    crate::gpu_pairs::disallow_test_calibration();
    crate::gpu_pairs::reset_calibration_prepare_count();
    auto.set_adaptive_gpu_pair_discovery(solver);
    cpu.generate_pairs();
    for _ in 0..3_000 {
        auto.generate_pairs_gpu_or_cpu();
    }
    assert_eq!(crate::gpu_pairs::calibration_prepare_count(), 0);
    let stats = auto.gpu_pair_stats();
    assert_eq!(stats.device_steps, 0);
    assert_eq!(stats.fallback_steps, 0);
    assert_eq!(stats.adaptive_cpu_steps, 3_000);
    assert_eq!(
        auto.gpu_pair_calibration_handle().unwrap().status(),
        CalibrationStatus::Deferred(ornis_wgpu_backend::calibration::DeferredReason::OutsideWindow)
    );
    let contacts = |e: &crate::AvbdEngine| -> Vec<(usize, usize)> {
        e.pairs.iter().map(|p| (p.a, p.b)).collect()
    };
    assert_eq!(contacts(&cpu), contacts(&auto));
}

/// Separate clean measurement (`ornis calibrate` / first launch): measures
/// on a fresh device, stores the result for the pair-discovery key, and a
/// second non-forced call returns the cached result without rewriting the
/// cache file.
#[test]
fn separate_clean_measurement_uses_and_reuses_the_cached_result() {
    let _guard = CALIBRATION_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some((device, queue)) = device() else {
        return;
    };
    let threads = rayon::current_num_threads();
    let key = crate::pair_discovery_calibration_key(
        ornis_wgpu_backend::calibration::CalibrationAdapter::from_device(&device),
        threads,
    );
    let calibration = match crate::measure_pair_discovery(&device, &queue, threads, false, TIMEOUT)
    {
        CalibrationStatus::Ready(calibration) => calibration,
        other => panic!("separate measurement failed: {other:?}"),
    };
    assert_eq!(calibration.key, key);
    assert_eq!(calibration.key.subsystem, "physics.pair_discovery");
    let path = crate::gpu_pairs::calibration_cache_path();
    if calibration.metadata.reusable() {
        let before = std::fs::read(&path).expect("cache file");
        let again = crate::measure_pair_discovery(&device, &queue, threads, false, TIMEOUT);
        assert!(matches!(again, CalibrationStatus::Ready(_)));
        assert_eq!(
            std::fs::read(&path).expect("cache file"),
            before,
            "a cached run must not measure or rewrite the cache"
        );
    }
}

/// Enables adaptive calibration, prints the measured thresholds and then runs
/// the standard A/B benchmark with the resulting calibration.
#[test]
#[ignore = "benchmark"]
fn gpu_pair_discovery_calibrated_ab() {
    let _guard = CALIBRATION_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some((device, queue)) = device() else {
        panic!("calibrated benchmark requires a GPU adapter");
    };
    let solver = Arc::new(GpuPairDiscovery::new(device, queue, 64, 640).expect("solver"));
    let mut engine = build_dense_lattice(2, false);
    engine.ensure_scratch();
    crate::gpu_pairs::allow_test_calibration();
    engine.set_adaptive_gpu_pair_discovery(solver);
    if std::env::var_os("ORNIS_RECALIBRATE").is_some() {
        crate::gpu_pairs::recalibrate_for_benchmark(&engine);
    }
    let handle = engine
        .gpu_pair_calibration_handle()
        .expect("adaptive calibration");
    let calibration = match handle.wait(TIMEOUT) {
        CalibrationStatus::Ready(cal) => cal,
        other => panic!("calibration failed: {other:?}"),
    };
    eprintln!("calibration key: {:?}", calibration.key);
    eprintln!(
        "calibration cache: {}",
        crate::gpu_pairs::calibration_cache_path().display()
    );
    for (name, class) in &calibration.classes {
        for s in &class.samples {
            let spread = s.spread.unwrap_or_default();
            eprintln!(
                "calibration {name}: bodies {}, pairs {}, CPU {:.3} ms, GPU {:.3} ms, CPU IQR {:.3} ms, GPU IQR {:.3} ms, iterations {}, ratio CI [{:.3}, {:.3}], {:?}, decision {:?}",
                s.items,
                s.workload,
                s.cpu_ns / 1_000_000.0,
                s.gpu_ns / 1_000_000.0,
                spread.cpu_iqr_ns / 1_000_000.0,
                spread.gpu_iqr_ns / 1_000_000.0,
                spread.iterations,
                spread.ratio_low,
                spread.ratio_high,
                s.winner(),
                s.decision()
            );
        }
        match class.band {
            Some(band) => eprintln!(
                "threshold {name}: GPU at >= {} pairs, CPU at < {} pairs",
                band.to_gpu, band.to_cpu
            ),
            None => eprintln!("threshold {name}: CPU only"),
        }
    }
    eprintln!(
        "calibration time: {:.3} s, needs recalibration: {}",
        calibration.metadata.duration_ns as f64 / 1_000_000_000.0,
        calibration.metadata.needs_recalibration
    );
    drop(engine);
    super::pair_discovery_tests::gpu_pair_discovery_ab_1k_4k_10k();
}
