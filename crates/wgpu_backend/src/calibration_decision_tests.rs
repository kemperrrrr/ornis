use super::*;

const GPU_TIME: f64 = 10_000_000.0;

fn noisy(ratio: f64, noise: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let mut cpu = Vec::new();
    let mut gpu = Vec::new();
    for (i, n) in noise.iter().enumerate() {
        // Common drift of both paths cancels in paired ratios.
        let drift = 1.0 + (i % 4) as f64 * 0.03;
        gpu.push(GPU_TIME * drift);
        cpu.push(GPU_TIME * drift * ratio * (1.0 + n));
    }
    (cpu, gpu)
}

fn sample_of(workload: u64, cpu: &[f64], gpu: &[f64]) -> CalibrationSample {
    CalibrationSample {
        size: workload as usize,
        workload,
        items: workload,
        cpu_ns: stats::median(cpu),
        gpu_ns: stats::median(gpu),
        spread: Some(CalibrationSpread::from_timings(cpu, gpu)),
    }
}

fn selected(s: CalibrationSample) -> bool {
    let mut cal = calibration();
    let gpu_faster = s.decision() == CalibrationWinner::Gpu;
    let ratio = if gpu_faster { 0.90 } else { 1.10 };
    let samples = [1_000u64, 8_000, 48_523, 100_000, 200_000]
        .into_iter()
        .map(|workload| {
            let cpu = 10_000.0 + workload as f64;
            CalibrationSample {
                size: workload as usize,
                workload,
                items: workload,
                cpu_ns: cpu,
                gpu_ns: cpu * ratio,
                spread: None,
            }
        })
        .collect();
    cal.classes
        .insert("work".into(), ClassCalibration::from_samples(samples));
    select(&mut CalibratedSelector::default(), Some(&cal), 48_523, 1).is_gpu()
}

#[test]
fn noisy_fifteen_percent_gain_selects_gpu() {
    // GPU is 15% faster than CPU: GPU time = 0.85 * CPU time.
    let noise = [0.04, -0.035, 0.02, -0.02, 0.03, -0.045, 0.01, -0.01, 0.0];
    for shift in 0..noise.len() {
        let mut rotated = noise.to_vec();
        rotated.rotate_left(shift);
        let (cpu, gpu) = noisy(1.0 / 0.85, &rotated);
        for n in [5, 9] {
            let s = sample_of(48_523, &cpu[..n], &gpu[..n]);
            assert_eq!(s.winner(), CalibrationWinner::Gpu, "{s:?}");
            assert!(!s.is_unstable());
            assert!(selected(s));
        }
    }
}

#[test]
fn equivalent_measurements_within_two_percent_are_a_tie() {
    let noise = [0.01, -0.01, 0.02, -0.02, 0.0, 0.015, -0.015, 0.005, -0.005];
    for center in [0.98, 1.0, 1.02] {
        let (cpu, gpu): (Vec<f64>, Vec<f64>) = noise
            .iter()
            .map(|n| (GPU_TIME * (center + n * 0.1), GPU_TIME))
            .unzip();
        let s = sample_of(48_523, &cpu, &gpu);
        assert_eq!(s.winner(), CalibrationWinner::Tie, "{s:?}");
        assert!(!s.is_unstable());
        assert!(!selected(s));
    }
    let (cpu, gpu): (Vec<f64>, Vec<f64>) = noise
        .iter()
        .map(|n| (GPU_TIME * (1.0 + n), GPU_TIME))
        .unzip();
    let s = sample_of(48_523, &cpu, &gpu);
    assert_eq!(s.winner(), CalibrationWinner::Tie, "{s:?}");
}

#[test]
fn uncertain_interval_is_resolved_by_median_paired_ratio() {
    for (ratios, expected) in [
        ([0.70, 1.06, 1.08, 1.10, 1.50], CalibrationWinner::Gpu),
        ([0.50, 0.90, 0.92, 0.94, 1.40], CalibrationWinner::Cpu),
    ] {
        let cpu: Vec<f64> = ratios.iter().map(|r| GPU_TIME * r).collect();
        let gpu = [GPU_TIME; 5];
        let s = sample_of(48_523, &cpu, &gpu);
        assert_eq!(s.winner(), CalibrationWinner::Uncertain, "{s:?}");
        assert!(s.is_unstable());
        assert_eq!(s.decision(), expected, "{s:?}");
        assert_eq!(selected(s), expected == CalibrationWinner::Gpu);
    }
}

#[test]
fn bootstrap_interval_is_deterministic() {
    let (cpu, gpu) = noisy(1.1, &[0.03, -0.02, 0.01, -0.04, 0.02]);
    let a = CalibrationSpread::from_timings(&cpu, &gpu);
    let b = CalibrationSpread::from_timings(&cpu, &gpu);
    assert_eq!(a, b);
    assert!(a.ratio_low <= a.median_ratio && a.median_ratio <= a.ratio_high);
}

#[test]
fn online_correction_persistently_shifts_and_saves_threshold() {
    let temp = TempCache::new();
    let cache = temp.cache();
    let mut cal = calibration();
    let cpu_time = |n: u64| 20.0e6 + 300.0 * n as f64;
    let gpu_time = |n: u64| 30.0e6 + 200.0 * n as f64;
    let original = ClassCalibration::from_samples(
        [4_176u64, 18_148, 48_523]
            .into_iter()
            .map(|n| CalibrationSample {
                size: n as usize,
                workload: n,
                items: n,
                cpu_ns: cpu_time(n),
                gpu_ns: gpu_time(n),
                spread: None,
            })
            .collect(),
    );
    cal.classes.insert("work".into(), original);
    let other = cal.classes.get("work").cloned().unwrap();
    cal.classes.insert("other".into(), other.clone());
    cache.store(&cal).unwrap();

    let mut monitor = CalibrationMonitor::default();
    let mut selector = CalibratedSelector::default();
    let workload = 48_523;
    let mut corrections = 0;
    for i in 0..5_000 {
        // Natural path switches: the scene alternates paths and both passes
        // are observed at the same workload. No probe is forced.
        let executed = i % 2 == 1;
        let pass = MonitorPass {
            workload,
            class: "work",
            on_gpu: executed,
            ns: if executed { 28.0e6 } else { 34.0e6 },
        };
        if let Some(MonitorEvent::Correction {
            on_gpu,
            cpu_ns,
            gpu_ns,
            evidence,
        }) = monitor.record(pass, Some(&cal))
        {
            let correction = OnlineCorrection {
                class: "work".into(),
                workload,
                on_gpu,
                cpu_ns,
                gpu_ns,
                evidence,
            };
            assert!(correction.apply(&mut cal));
            corrections += 1;
            selector.reset();
        }
        if corrections > 0 {
            assert!(select(&mut selector.clone(), Some(&cal), workload, 1).is_gpu());
        }
    }
    assert_eq!(corrections, 1);
    assert_eq!(cal.metadata.online_corrections, 1);
    assert_eq!(cal.classes["other"], other);
    let band = cal.classes["work"].band.unwrap();
    assert!(band.to_cpu < band.to_gpu);
    assert!(band.to_gpu <= workload);
    let (cpu, gpu) = cal.classes["work"]
        .linear_models()
        .expect("online correction refits models");
    assert!(cpu.a_ns > 0.0 && gpu.a_ns > 0.0);

    let to_cpu = OnlineCorrection {
        class: "work".into(),
        workload: 18_148,
        on_gpu: false,
        cpu_ns: 9.0e6,
        gpu_ns: 12.0e6,
        evidence: Vec::new(),
    };
    assert!(to_cpu.apply(&mut cal));
    assert!(!select(&mut CalibratedSelector::default(), Some(&cal), 18_148, 1).is_gpu());
    assert!(select(&mut CalibratedSelector::default(), Some(&cal), workload, 1).is_gpu());

    let first = OnlineCorrection {
        class: "work".into(),
        workload,
        on_gpu: true,
        cpu_ns: 34.0e6,
        gpu_ns: 28.0e6,
        evidence: Vec::new(),
    };
    cache.correct(&cal, &first).unwrap();
    let loaded = cache.load(&cal.key).unwrap();
    assert_eq!(loaded.metadata.online_corrections, 1);
    assert!(
        select(
            &mut CalibratedSelector::default(),
            Some(&loaded),
            workload,
            1
        )
        .is_gpu()
    );

    while cal.metadata.online_corrections < MAX_ONLINE_CORRECTIONS {
        assert!(first.apply(&mut cal));
    }
    let before = cal.clone();
    assert!(!to_cpu.apply(&mut cal));
    assert_eq!(cal, before);
}

#[test]
fn single_correction_does_not_clear_recalibration_flag() {
    let cpu = [7.0, 10.6, 10.8, 11.0, 15.0].map(|v| v * 1.0e6);
    let gpu = [10.0e6; 5];
    let mut cal = calibration();
    cal.classes.insert(
        "work".into(),
        ClassCalibration::from_samples(vec![sample_of(48_523, &cpu, &gpu)]),
    );
    cal.metadata.needs_recalibration = true;
    let mut correction = OnlineCorrection {
        class: "work".into(),
        workload: 48_523,
        on_gpu: false,
        cpu_ns: 8.0e6,
        gpu_ns: 10.0e6,
        evidence: Vec::new(),
    };
    assert!(correction.apply(&mut cal));
    assert!(cal.metadata.needs_recalibration);
    correction.evidence = vec![(8.0e6, 10.0e6)];
    assert!(correction.apply(&mut cal));
    assert!(cal.metadata.needs_recalibration);

    let temp = TempCache::new();
    temp.cache().store(&cal).unwrap();
    temp.cache().correct(&cal, &correction).unwrap();
    assert!(temp.cache().load(&cal.key).is_none());

    correction.evidence = vec![(8.0e6, 10.0e6), (8.1e6, 10.0e6), (7.9e6, 10.0e6)];
    let mut other = cal.clone();
    other.classes.insert(
        "other".into(),
        ClassCalibration::from_samples(vec![sample_of(48_523, &cpu, &gpu)]),
    );
    assert!(correction.apply(&mut other));
    assert!(other.metadata.needs_recalibration);

    assert!(correction.apply(&mut cal));
    assert!(!cal.metadata.needs_recalibration);
}
