use super::*;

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

struct Synthetic {
    cpu: f64,
    gpu: f64,
    noise: f64,
    penalty: f64,
    rng: Rng,
    last: Option<bool>,
    elapsed: f64,
    calls: Vec<bool>,
}

impl Synthetic {
    fn new(ratio: f64, noise: f64, penalty: f64) -> Self {
        Self {
            cpu: 1_000_000.0 * ratio,
            gpu: 1_000_000.0,
            noise,
            penalty,
            rng: Rng(0x1234_5678_9abc_def1),
            last: None,
            elapsed: 0.0,
            calls: Vec::new(),
        }
    }

    fn run(&mut self, gpu: bool) -> CalibrationWork {
        let switched = self.last.is_some_and(|last| last != gpu);
        self.last = Some(gpu);
        self.calls.push(gpu);
        let base = if gpu { self.gpu } else { self.cpu };
        let penalty = if switched && gpu { self.penalty } else { 1.0 };
        self.elapsed = base * penalty * (self.noise * self.rng.normal()).exp();
        CalibrationWork {
            units: 8_000,
            items: 8_000,
        }
    }
}

impl CalibrationKernel for Synthetic {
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

fn measure(k: &mut Synthetic) -> CalibrationSample {
    crate::calibration::test_measure(k, 8_000).unwrap()
}

#[test]
fn adaptive_sampling_stops_at_seventeen_blocks() {
    let mut noisy = Synthetic::new(1.0, 0.35, 1.0);
    let s = measure(&mut noisy);
    assert_eq!(s.winner(), CalibrationWinner::Uncertain, "{s:?}");
    assert_eq!(s.spread.unwrap().iterations, 17);
    // ABBA order: three initial block pairs, then up to seventeen.
    assert!(noisy.calls.len() <= 17 * 2 * 4);
    assert!(noisy.calls.len() >= 17 * 2 * 3);

    let mut clear = Synthetic::new(2.0, 0.005, 1.0);
    let s = measure(&mut clear);
    assert_eq!(s.winner(), CalibrationWinner::Gpu, "{s:?}");
    assert_eq!(s.spread.unwrap().iterations, 3);
}

#[test]
fn median_close_to_one_is_a_tie_or_follows_the_median() {
    for ratio in [0.995, 1.0, 1.005] {
        let mut quiet = Synthetic::new(ratio, 0.002, 1.0);
        let s = measure(&mut quiet);
        assert_eq!(s.winner(), CalibrationWinner::Tie, "{s:?}");
        assert_eq!(s.decision(), CalibrationWinner::Tie);

        let mut noisy = Synthetic::new(ratio, 0.15, 1.0);
        let s = measure(&mut noisy);
        let spread = s.spread.unwrap();
        assert_eq!(s.winner(), CalibrationWinner::Uncertain, "{s:?}");
        assert!(s.is_unstable());
        assert!((spread.median_ratio - 1.0).abs() < 0.15);
        let expected = if spread.median_ratio > 1.0 {
            CalibrationWinner::Gpu
        } else {
            CalibrationWinner::Cpu
        };
        assert_eq!(s.decision(), expected, "{s:?}");
    }
}

#[test]
fn bootstrap_interval_covers_true_ratio_in_about_95_percent() {
    let mut rng = Rng(0x0dd_ba11_cafe_9876);
    let truth: f64 = 1.18;
    let trials = 200;
    let mut covered = 0;
    for _ in 0..trials {
        let mut cpu = Vec::new();
        let mut gpu = Vec::new();
        for _ in 0..41 {
            let drift = (0.05 * rng.normal()).exp();
            let g = 1_000_000.0 * drift;
            gpu.push(g);
            cpu.push(g * truth * (0.08 * rng.normal()).exp());
        }
        let s = CalibrationSpread::from_timings(&cpu, &gpu);
        if s.ratio_low <= truth && truth <= s.ratio_high {
            covered += 1;
        }
    }
    let coverage = covered as f64 / trials as f64;
    eprintln!("bootstrap coverage: {covered}/{trials} = {coverage:.3}");
    assert!((0.90..=0.99).contains(&coverage), "coverage {coverage}");
}

#[test]
fn block_measurement_recovers_ratio_despite_switching_penalty() {
    let truth = 1.20;
    let mut k = Synthetic::new(truth, 0.004, 1.40);
    let s = measure(&mut k);
    let spread = s.spread.unwrap();
    assert!(
        (spread.median_ratio / truth - 1.0).abs() < 0.03,
        "{s:?}, truth {truth}"
    );
    assert_eq!(s.winner(), CalibrationWinner::Gpu, "{s:?}");

    // Alternating every pass would make every GPU pass transition into a
    // penalized one and favor CPU.
    let mut alternating = Synthetic::new(truth, 0.004, 1.40);
    let mut cpu = Vec::new();
    let mut gpu = Vec::new();
    for _ in 0..9 {
        alternating.run(false);
        cpu.push(alternating.elapsed);
        alternating.run(true);
        gpu.push(alternating.elapsed);
    }
    let old = CalibrationSpread::from_timings(&cpu, &gpu);
    assert!(old.median_ratio < 0.95, "{old:?}");
}

struct UncertainBenchmark {
    calibrations: Arc<AtomicUsize>,
}

impl CalibrationBenchmark for UncertainBenchmark {
    fn subsystem(&self) -> &'static str {
        "uncertain"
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
        Ok(Box::new(Synthetic::new(1.01, 0.25, 1.0)))
    }
}

#[test]
fn repeated_uncertain_calibration_stops_after_retry_limit() {
    let temp = TempCache::new();
    let count = Arc::new(AtomicUsize::new(0));
    let load = || {
        let manager = CalibrationManager::new(temp.cache());
        let sub = manager.register(
            Arc::new(UncertainBenchmark {
                calibrations: count.clone(),
            }),
            CalibrationAdapter::default(),
        );
        ready(&sub.request(1).unwrap())
    };

    let initial = load();
    assert!(initial.metadata.needs_recalibration);
    assert_eq!(initial.metadata.recalibrations, 0);
    assert_eq!(count.load(Ordering::Relaxed), 1);

    for attempt in 1..=MAX_RECALIBRATIONS {
        let next = load();
        assert_eq!(next.metadata.recalibrations, attempt);
        assert_eq!(count.load(Ordering::Relaxed), 1 + attempt as usize);
    }

    let saved = temp.cache().load(&initial.key).unwrap();
    assert_eq!(saved.metadata.recalibrations, MAX_RECALIBRATIONS);
    for _ in 0..3 {
        assert_eq!(load().as_ref(), &saved);
    }
    assert_eq!(
        count.load(Ordering::Relaxed),
        1 + MAX_RECALIBRATIONS as usize
    );

    let mut changed = initial.key.clone();
    changed.rayon_threads += 1;
    assert!(temp.cache().load(&changed).is_none());
}
