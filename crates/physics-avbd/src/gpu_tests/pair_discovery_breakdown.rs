//! Separate CPU phase timings for the pair discovery A/B benchmark.
//! Runs after the main measurements, so it does not change their order.

use crate::AvbdEngine;

pub(super) fn measure_cpu_breakdown(cpu: &mut AvbdEngine, scene: (usize, &str), iterations: usize) {
    let (n, label) = scene;
    let mut phases: [Vec<f64>; 4] = Default::default();
    let mut candidates = 0;
    for _ in 0..iterations {
        let (times, count) = cpu.generate_pairs_profiled();
        candidates = count;
        for (values, time) in phases.iter_mut().zip(times) {
            values.push(time);
        }
    }
    let median = phases.map(|mut values| {
        values.sort_by(f64::total_cmp);
        values[values.len() / 2]
    });
    eprintln!(
        "A/B-cpu {n} bodies {label}: index+sweep median {:.3} ms, discover median {:.3} ms, \
         sort median {:.3} ms, merge median {:.3} ms, CPU sweep candidates {candidates}, \
         rayon threads {}",
        median[0],
        median[1],
        median[2],
        median[3],
        rayon::current_num_threads()
    );
}
