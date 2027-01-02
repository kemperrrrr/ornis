//! Tests of the linear time model T(N) = a + bN and model-based selection.

use super::test_rng::Rng;
use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

fn sample(workload: u64, cpu_ns: f64, gpu_ns: f64) -> CalibrationSample {
    CalibrationSample {
        size: workload as usize,
        workload,
        items: workload,
        cpu_ns,
        gpu_ns,
        spread: None,
    }
}

fn linear_class(
    sizes: &[u64],
    cpu: impl Fn(u64) -> f64,
    gpu: impl Fn(u64) -> f64,
) -> ClassCalibration {
    ClassCalibration::from_samples(sizes.iter().map(|&n| sample(n, cpu(n), gpu(n))).collect())
}

fn calibration_with(class: ClassCalibration) -> Calibration {
    Calibration {
        key: CalibrationKey {
            subsystem: "model-test".to_owned(),
            version: 1,
            adapter: CalibrationAdapter::default(),
            cpu: "cpu".to_owned(),
            logical_cpus: 8,
            rayon_threads: 1,
            debug_build: false,
            build_profile: String::new(),
        },
        classes: [("work".to_owned(), class)].into_iter().collect(),
        metadata: Default::default(),
    }
}

fn select(selector: &mut CalibratedSelector, cal: &Calibration, workload: u64) -> CalibratedChoice {
    selector.choose(
        Selection {
            mode: AdaptiveExecution::Auto,
            calibration: Some(cal),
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
        1,
    )
}

#[test]
fn synthetic_linear_data_with_five_percent_noise_is_recovered() {
    let sizes = [256u64, 512, 1_000, 2_048, 4_096, 8_000, 10_648];
    let cpu = |n: u64| 50_000.0 + 20.0 * n as f64;
    let gpu = |n: u64| 200_000.0 + 0.6 * n as f64;
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let samples: Vec<CalibrationSample> = sizes
        .iter()
        .map(|&n| {
            let cpu_noise = rng.noise(0.05);
            let gpu_noise = rng.noise(0.05);
            sample(n, cpu(n) * cpu_noise, gpu(n) * gpu_noise)
        })
        .collect();
    let class = ClassCalibration::from_samples(samples);
    let (cpu_model, gpu_model) = class.linear_models().expect("linear models");
    assert!(cpu_model.fit_error < 0.05, "{cpu_model:?}");
    assert!(gpu_model.fit_error < 0.05, "{gpu_model:?}");
    assert_eq!(cpu_model.min_workload, 256);
    assert_eq!(cpu_model.max_workload, 10_648);
    assert_eq!(gpu_model.min_workload, 256);
    assert_eq!(gpu_model.max_workload, 10_648);
    assert!(cpu_model.a_ns >= 0.0 && cpu_model.b_ns_per_unit >= 0.0);
    assert!(gpu_model.a_ns >= 0.0 && gpu_model.b_ns_per_unit >= 0.0);
    assert_eq!(cpu_model.points, sizes.len() as u32);
    assert_eq!(gpu_model.points, sizes.len() as u32);

    // Predicted time stays within 5% of the true model in the measured range,
    // including intermediate sizes that were never calibrated.
    for n in [
        256u64, 512, 1_000, 1_500, 2_048, 3_000, 4_096, 7_000, 8_000, 10_648,
    ] {
        let predicted_cpu = cpu_model.predict(n).unwrap();
        let predicted_gpu = gpu_model.predict(n).unwrap();
        let cpu_error = (predicted_cpu - cpu(n)).abs() / cpu(n);
        let gpu_error = (predicted_gpu - gpu(n)).abs() / gpu(n);
        assert!(cpu_error <= 0.05, "CPU at {n}: {cpu_error}");
        assert!(gpu_error <= 0.05, "GPU at {n}: {gpu_error}");
    }
    // GPU wins only near the top of the measured range.
    let cal = calibration_with(class);
    let band = cal.classes["work"]
        .band
        .expect("GPU wins at the largest size");
    assert!(band.to_gpu > 4_096 && band.to_gpu <= 10_648, "{band:?}");
    let mut selector = CalibratedSelector::default();
    assert!(!select(&mut selector, &cal, 2_000).is_gpu());
    assert_eq!(select(&mut selector, &cal, 10_648), CalibratedChoice::Gpu);
}

#[test]
fn no_crossover_keeps_cpu() {
    let sizes = [256u64, 512, 1_000, 2_048, 4_096];
    let class = linear_class(&sizes, |n| 1_000.0 + n as f64, |n| 5_000.0 + 5.0 * n as f64);
    assert_eq!(class.band, None);
    assert!(class.linear_models().is_some());
    let cal = calibration_with(class);
    let mut selector = CalibratedSelector::default();
    for n in [256, 1_000, 4_096, 1_000_000] {
        assert_eq!(
            select(&mut selector, &cal, n),
            CalibratedChoice::CpuOnly,
            "{n}"
        );
    }
}

/// Fit a linear class and return it with its crossover band.
fn class_with_band(
    sizes: &[u64],
    cpu: impl Fn(u64) -> f64,
    gpu: impl Fn(u64) -> f64,
) -> (ClassCalibration, CalibrationBand) {
    let class = linear_class(sizes, cpu, gpu);
    let band = class.band.expect("band");
    (class, band)
}

/// Select at `workload` and require the expected choice.
fn expect(
    selector: &mut CalibratedSelector,
    cal: &Calibration,
    workload: u64,
    choice: CalibratedChoice,
) {
    assert_eq!(
        select(selector, cal, workload),
        choice,
        "workload {workload}"
    );
}

/// Oscillate 1000 steps inside the band and count path switches.
fn oscillate(
    selector: &mut CalibratedSelector,
    cal: &Calibration,
    inside: &[u64],
    expected: CalibratedChoice,
) -> usize {
    let mut switches = 0;
    let mut previous = selector.on_gpu();
    for step in 0..1_000 {
        let workload = inside[step % inside.len()];
        let choice = select(selector, cal, workload);
        assert_eq!(choice, expected, "step {step}");
        if selector.on_gpu() != previous {
            switches += 1;
        }
        previous = selector.on_gpu();
    }
    switches
}

#[test]
fn crossover_boundary_and_five_percent_tie() {
    // CPU(N) = 1000 + N, GPU(N) = 1500 + 0.5N.
    // GPU is faster by more than 5% from 1223, CPU by more than 5% below 819.
    let sizes = [256u64, 512, 1_000, 2_048, 4_096];
    let (class, band) =
        class_with_band(&sizes, |n| 1_000.0 + n as f64, |n| 1_500.0 + 0.5 * n as f64);
    assert_eq!(
        band,
        CalibrationBand {
            to_cpu: 819,
            to_gpu: 1_223
        }
    );
    let cal = calibration_with(class);
    let mut selector = CalibratedSelector::default();
    expect(&mut selector, &cal, 818, CalibratedChoice::SmallCpu);
    expect(&mut selector, &cal, 819, CalibratedChoice::HysteresisCpu);
    // At 1222 GPU is faster by exactly 5% within noise: CPU is kept.
    expect(&mut selector, &cal, 1_222, CalibratedChoice::HysteresisCpu);
    expect(&mut selector, &cal, 1_223, CalibratedChoice::Gpu);
    // Once on GPU, the lower threshold keeps it inside the hysteresis band.
    expect(&mut selector, &cal, 1_222, CalibratedChoice::HysteresisGpu);
    expect(&mut selector, &cal, 819, CalibratedChoice::HysteresisGpu);
    expect(&mut selector, &cal, 818, CalibratedChoice::SmallCpu);

    // GPU already faster at the smallest measured workload: band starts at min.
    let fast = linear_class(&sizes, |n| 1_000.0 + n as f64, |n| 100.0 + 0.5 * n as f64);
    let band = fast.band.expect("GPU wins at minimum");
    assert_eq!(band.to_cpu, 256);
    assert_eq!(band.to_gpu, 256);
    let cal = calibration_with(fast);
    let mut selector = CalibratedSelector::default();
    // Below the measured range the model is not extrapolated: CPU is kept.
    assert_eq!(select(&mut selector, &cal, 200), CalibratedChoice::SmallCpu);
    assert_eq!(select(&mut selector, &cal, 256), CalibratedChoice::Gpu);
}

#[test]
fn zero_workload_and_out_of_range_workloads() {
    let sizes = [256u64, 512, 1_000, 2_048, 4_096];
    let gpu_class = linear_class(
        &sizes,
        |n| 1_000.0 + n as f64,
        |n| 2_000.0 + 0.25 * n as f64,
    );
    let model = gpu_class.model(false).unwrap();
    assert_eq!(model.predict(0), Some(model.a_ns));
    let cal = calibration_with(gpu_class);
    let mut selector = CalibratedSelector::default();
    assert_eq!(select(&mut selector, &cal, 0), CalibratedChoice::EmptyCpu);
    // Below the measured range CPU is kept even if the model extrapolates
    // GPU as faster.
    assert_eq!(select(&mut selector, &cal, 1), CalibratedChoice::SmallCpu);
    assert_eq!(select(&mut selector, &cal, 255), CalibratedChoice::SmallCpu);
    // Above the range the decision at the largest measured workload is kept:
    // GPU won there, so large workloads stay on GPU.
    assert_eq!(select(&mut selector, &cal, 4_096), CalibratedChoice::Gpu);
    assert_eq!(
        select(&mut selector, &cal, 4_096_000),
        CalibratedChoice::Gpu
    );

    let cpu_class = linear_class(&sizes, |n| 1_000.0 + n as f64, |n| 5_000.0 + 5.0 * n as f64);
    let cal = calibration_with(cpu_class);
    let mut selector = CalibratedSelector::default();
    assert_eq!(
        select(&mut selector, &cal, 4_096_000),
        CalibratedChoice::CpuOnly
    );
}

#[test]
fn degenerate_and_invalid_data_keeps_cpu() {
    let sizes = [256u64, 512, 1_000, 2_048, 4_096];
    let cpu = |n: u64| 1_000.0 + n as f64;
    let gpu = |n: u64| 2_000.0 + 0.25 * n as f64;

    // Empty, too few points and a single workload cannot build a model.
    let empty = ClassCalibration::from_samples(Vec::new());
    assert!(empty.band.is_none() && empty.linear_models().is_none());
    let two = ClassCalibration::from_samples(vec![sample(256, 1.0, 1.0), sample(512, 1.0, 1.0)]);
    assert!(two.band.is_none() && two.linear_models().is_none());
    let same = ClassCalibration::from_samples(vec![
        sample(256, cpu(256), gpu(256)),
        sample(256, cpu(256), gpu(256)),
        sample(256, cpu(256), gpu(256)),
    ]);
    assert!(same.band.is_none() && same.linear_models().is_none());

    // NaN and negative times invalidate the class.
    for bad in [
        sample(512, f64::NAN, gpu(512)),
        sample(1_000, cpu(1_000), f64::INFINITY),
        sample(2_048, -1.0, gpu(2_048)),
        sample(4_096, cpu(4_096), -1.0),
    ] {
        let samples = sizes
            .iter()
            .map(|&n| {
                if n == bad.workload {
                    bad
                } else {
                    sample(n, cpu(n), gpu(n))
                }
            })
            .collect();
        let class = ClassCalibration::from_samples(samples);
        assert!(class.band.is_none(), "{bad:?}");
        assert!(class.linear_models().is_none(), "{bad:?}");
        let cal = calibration_with(class);
        assert_eq!(
            select(&mut CalibratedSelector::default(), &cal, 1_000),
            CalibratedChoice::CpuOnly
        );
    }

    // Decreasing times produce non-negative coefficients only.
    let decreasing = ClassCalibration::from_samples(vec![
        sample(1_000, 100.0, 200.0),
        sample(2_000, 90.0, 190.0),
        sample(4_000, 80.0, 180.0),
        sample(8_000, 70.0, 170.0),
    ]);
    for model in [decreasing.model(false), decreasing.model(true)]
        .into_iter()
        .flatten()
    {
        assert!(model.a_ns >= 0.0 && model.b_ns_per_unit >= 0.0);
        assert!(model.predict(1_000).unwrap().is_finite());
    }
}

#[test]
fn thousand_hysteresis_oscillations_do_not_switch() {
    let sizes = [1_000u64, 2_000, 4_000, 8_000, 16_000];
    let (class, band) = class_with_band(
        &sizes,
        |n| 1_000.0 + n as f64,
        |n| 2_000.0 + 0.25 * n as f64,
    );
    let cal = calibration_with(class);
    let inside = [
        band.to_cpu,
        (band.to_cpu + band.to_gpu) / 2,
        band.to_gpu - 1,
    ];

    // Starting on CPU: 1000 oscillations inside the band never switch to GPU.
    let mut selector = CalibratedSelector::default();
    let switches = oscillate(
        &mut selector,
        &cal,
        &inside,
        CalibratedChoice::HysteresisCpu,
    );
    assert_eq!(switches, 0);
    assert!(!selector.on_gpu());

    // Starting on GPU: switching to GPU at the upper threshold, then 1000
    // oscillations inside the band keep GPU.
    let mut selector = CalibratedSelector::default();
    expect(&mut selector, &cal, band.to_gpu, CalibratedChoice::Gpu);
    let switches = oscillate(
        &mut selector,
        &cal,
        &inside,
        CalibratedChoice::HysteresisGpu,
    );
    assert_eq!(switches, 0);
    assert!(selector.on_gpu());
}

#[test]
fn poor_linear_fit_falls_back_to_piecewise_band() {
    let sizes = [1_000u64, 2_000, 4_000, 8_000, 16_000];
    // CPU grows linearly; GPU saturates and has a strongly non-linear shape.
    let class = linear_class(
        &sizes,
        |n| n as f64,
        |n| match n {
            1_000 => 5_000.0,
            2_000 => 4_000.0,
            4_000 => 3_000.0,
            8_000 => 1_000.0,
            _ => 900.0,
        },
    );
    assert!(
        class.linear_models().is_none(),
        "poor fit must not be used for selection"
    );
    let model = class.model(true).expect("diagnostic model is stored");
    assert!(model.fit_error > 0.15, "{model:?}");
    // Last CPU winner is 2000, next GPU winner is 4000: piecewise band.
    assert_eq!(class.band, Some(logarithmic_band(2_000, 4_000)));
    // Prediction falls back to interpolation between measured samples.
    assert_eq!(class.expected_ns(4_000, true), Some(3_000.0));
    assert_eq!(class.expected_ns(8_000, true), Some(1_000.0));
}

#[test]
fn old_cache_without_models_still_selects_by_band() {
    let temp_dir = std::env::temp_dir();
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path: PathBuf = temp_dir.join(format!(
        "ornis-calibration-model-test-{}-{}.json",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let key = CalibrationKey {
        subsystem: "legacy-model".to_owned(),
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
        classes: [(
            "work".to_owned(),
            ClassCalibration {
                samples: Vec::new(),
                band: Some(CalibrationBand {
                    to_cpu: 2_000,
                    to_gpu: 4_000,
                }),
                cpu_model: None,
                gpu_model: None,
            },
        )]
        .into_iter()
        .collect::<BTreeMap<_, _>>(),
        metadata: Default::default(),
    };
    let mut value = serde_json::to_value(&legacy).unwrap();
    for class in value["classes"].as_object_mut().unwrap().values_mut() {
        let class = class.as_object_mut().unwrap();
        assert!(class.remove("cpu_model").is_some());
        assert!(class.remove("gpu_model").is_some());
    }
    std::fs::write(
        &path,
        serde_json::to_vec(&serde_json::json!({
            "gpu_threshold": 321,
            "calibrations": [value],
        }))
        .unwrap(),
    )
    .unwrap();
    let loaded = cache::CalibrationCache::new(&path)
        .read(&key)
        .expect("legacy entry readable");
    assert!(loaded.classes["work"].cpu_model.is_none());
    assert!(loaded.classes["work"].gpu_model.is_none());
    let mut selector = CalibratedSelector::default();
    assert_eq!(
        select(&mut selector, &loaded, 3_999),
        CalibratedChoice::HysteresisCpu
    );
    assert_eq!(select(&mut selector, &loaded, 4_000), CalibratedChoice::Gpu);
    let _ = std::fs::remove_file(&path);

    // New entries serialize coefficients, measured range and fit error.
    let class = linear_class(
        &[256u64, 512, 1_000, 2_048, 4_096],
        |n| 1_000.0 + n as f64,
        |n| 2_000.0 + 0.25 * n as f64,
    );
    let json = serde_json::to_value(&class).unwrap();
    for field in ["cpu_model", "gpu_model"] {
        let model = json[field].as_object().expect(field);
        for key in [
            "a_ns",
            "b_ns_per_unit",
            "min_workload",
            "max_workload",
            "fit_error",
        ] {
            assert!(model.contains_key(key), "{field}.{key}");
        }
    }
}
