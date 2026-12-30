//! CPU timings for the pair discovery A/B benchmark.
//! The total and the phases come from the same iterations.

use crate::AvbdEngine;

pub(super) struct CpuSamples {
    samples: Vec<(f64, [f64; 5])>,
}

impl CpuSamples {
    pub(super) fn measure(cpu: &mut AvbdEngine, iterations: usize) -> Self {
        let samples = (0..iterations)
            .map(|_| cpu.generate_pairs_profiled())
            .collect();
        Self { samples }
    }

    pub(super) fn median_sample(&self) -> (f64, [f64; 5]) {
        let mut sorted = self.samples.clone();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        sorted[sorted.len() / 2]
    }

    pub(super) fn totals(&self) -> Vec<f64> {
        let mut totals: Vec<f64> = self.samples.iter().map(|s| s.0).collect();
        totals.sort_by(f64::total_cmp);
        totals
    }

    pub(super) fn report(&self, cpu: &AvbdEngine, scene: (usize, &str)) {
        let (n, label) = scene;
        let (total, phases) = self.median_sample();
        let sum: f64 = phases.iter().sum();
        // Each phase lies inside the outer timer; phase and total values are
        // taken from the same median iteration.
        assert!(
            sum <= total,
            "A/B {n} {label}: CPU phases {sum:.3} ms exceed total {total:.3} ms"
        );
        eprintln!(
            "A/B-cpu {n} bodies {label}: total {:.3} ms, index+sweep {:.3} ms, \
             discover {:.3} ms, sort {:.3} ms, merge {:.3} ms, cleanup {:.3} ms, \
             CPU sweep candidates {}, rayon threads {}",
            total,
            phases[0],
            phases[1],
            phases[2],
            phases[3],
            phases[4],
            cpu.cpu_sweep_candidates(),
            rayon::current_num_threads()
        );
    }
}
