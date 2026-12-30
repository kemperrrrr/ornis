//! Warmup and interleaved measurement of one calibration kernel.

use super::super::{
    CalibrationKernel, CalibrationSample, CalibrationSpread, CalibrationWinner, CalibrationWork,
};
use crate::calibration::stats;
use std::time::Instant;

const WARMUP_ITERATIONS: usize = 3;
const TIMED_ITERATIONS: usize = 5;
const MAX_TIMED_ITERATIONS: usize = 17;
const ITERATION_STEP: usize = 4;
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

#[derive(Default)]
struct Timings {
    cpu: Vec<f64>,
    gpu: Vec<f64>,
    work: CalibrationWork,
}

pub(super) fn measure_kernel(
    kernel: &mut dyn CalibrationKernel,
    size: usize,
) -> Result<CalibrationSample, String> {
    for _ in 0..WARMUP_ITERATIONS {
        kernel.run_cpu()?;
        kernel.run_gpu()?;
    }
    let mut t = Timings {
        cpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
        gpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
        work: CalibrationWork::default(),
    };
    collect(kernel, &mut t, TIMED_ITERATIONS)?;
    let mut sample = summarize(&t, size);
    while needs_more(&sample) && t.cpu.len() < MAX_TIMED_ITERATIONS {
        let target = (t.cpu.len() + ITERATION_STEP).min(MAX_TIMED_ITERATIONS);
        collect(kernel, &mut t, target)?;
        sample = summarize(&t, size);
    }
    Ok(sample)
}

fn needs_more(sample: &CalibrationSample) -> bool {
    sample.winner() == CalibrationWinner::Uncertain
}

fn collect(
    kernel: &mut dyn CalibrationKernel,
    t: &mut Timings,
    target: usize,
) -> Result<(), String> {
    while t.cpu.len() < target {
        if t.cpu.len().is_multiple_of(2) {
            t.work = timed(&mut t.cpu, || kernel.run_cpu())?;
            timed(&mut t.gpu, || kernel.run_gpu())?;
        } else {
            timed(&mut t.gpu, || kernel.run_gpu())?;
            t.work = timed(&mut t.cpu, || kernel.run_cpu())?;
        }
    }
    Ok(())
}

fn summarize(t: &Timings, size: usize) -> CalibrationSample {
    CalibrationSample {
        size,
        workload: t.work.units,
        items: t.work.items,
        cpu_ns: stats::median(&t.cpu),
        gpu_ns: stats::median(&t.gpu),
        spread: Some(CalibrationSpread::from_timings(&t.cpu, &t.gpu)),
    }
}

fn timed(
    times: &mut Vec<f64>,
    run: impl FnOnce() -> Result<CalibrationWork, String>,
) -> Result<CalibrationWork, String> {
    let start = Instant::now();
    let work = run()?;
    times.push(start.elapsed().as_secs_f64() * NANOS_PER_SECOND);
    Ok(work)
}
