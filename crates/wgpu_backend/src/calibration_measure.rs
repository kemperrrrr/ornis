//! Warmup and repeated block measurement of one calibration kernel.

use super::super::{
    CalibrationKernel, CalibrationSample, CalibrationSpread, CalibrationWinner, CalibrationWork,
};
use crate::calibration::stats;
use std::time::Instant;

/// Timed consecutive passes of one path in a block.
pub(crate) const BLOCK_PASSES: usize = 3;
/// Discarded passes before each block. The first pass after switching paths
/// is discarded, and the path is warmed up before timing.
pub(crate) const BLOCK_WARMUP: usize = 1;
pub(crate) const TIMED_ITERATIONS: usize = 3;
pub(crate) const CONFIRMATION_ITERATIONS: usize = 5;
pub(crate) const MAX_TIMED_ITERATIONS: usize = 17;
pub(crate) const ITERATION_STEP: usize = 4;
pub(crate) const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

/// Failure of one measurement.
#[derive(Debug)]
pub(crate) enum MeasureError {
    /// The calibration window closed; the partial result must be discarded.
    Cancelled,
    /// The benchmark or the kernel returned an error.
    Failed(String),
}

impl MeasureError {
    /// Flatten the error for the string-based benchmark closure.
    pub(crate) fn into_message(self) -> String {
        match self {
            Self::Cancelled => super::CANCELLED.to_owned(),
            Self::Failed(message) => message,
        }
    }
}

#[derive(Default)]
struct Timings {
    /// Median time of each CPU block.
    cpu: Vec<f64>,
    /// Median time of each GPU block.
    gpu: Vec<f64>,
    work: CalibrationWork,
    last_gpu: Option<bool>,
}

pub(crate) fn measure_kernel(
    kernel: &mut dyn CalibrationKernel,
    size: usize,
) -> Result<CalibrationSample, MeasureError> {
    let mut t = Timings {
        cpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
        gpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
        ..Default::default()
    };
    collect(kernel, &mut t, TIMED_ITERATIONS)?;
    let mut sample = summarize(&t, size);
    while needs_more(&sample) && t.cpu.len() < MAX_TIMED_ITERATIONS {
        // Confirm an early uncertain result with five block pairs before
        // adding larger batches.
        let step = if t.cpu.len() < CONFIRMATION_ITERATIONS {
            CONFIRMATION_ITERATIONS - t.cpu.len()
        } else {
            ITERATION_STEP
        };
        let target = (t.cpu.len() + step).min(MAX_TIMED_ITERATIONS);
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
) -> Result<(), MeasureError> {
    while t.cpu.len() < target {
        if t.cpu.len().is_multiple_of(2) {
            let (cpu, work) = block(kernel, &mut t.last_gpu, false)?;
            let (gpu, _) = block(kernel, &mut t.last_gpu, true)?;
            t.cpu.push(cpu);
            t.gpu.push(gpu);
            t.work = work;
        } else {
            let (gpu, _) = block(kernel, &mut t.last_gpu, true)?;
            let (cpu, work) = block(kernel, &mut t.last_gpu, false)?;
            t.cpu.push(cpu);
            t.gpu.push(gpu);
            t.work = work;
        }
    }
    Ok(())
}

fn execute(kernel: &mut dyn CalibrationKernel, gpu: bool) -> Result<CalibrationWork, MeasureError> {
    yield_to_foreground(kernel);
    let _pass = super::begin_pass().map_err(|()| MeasureError::Cancelled)?;
    run_recorded(kernel, gpu).map_err(MeasureError::Failed)
}

fn run_recorded(kernel: &mut dyn CalibrationKernel, gpu: bool) -> Result<CalibrationWork, String> {
    let start = Instant::now();
    let result = if gpu {
        kernel.run_gpu()
    } else {
        kernel.run_cpu()
    };
    crate::calibration::foreground::record_pass(start.elapsed());
    result
}

fn yield_to_foreground(_kernel: &dyn CalibrationKernel) {
    #[cfg(test)]
    if _kernel.synthetic_ns().is_some() {
        return;
    }
    crate::calibration::foreground::wait_until_idle();
}

fn block(
    kernel: &mut dyn CalibrationKernel,
    last_gpu: &mut Option<bool>,
    gpu: bool,
) -> Result<(f64, CalibrationWork), MeasureError> {
    // A block that continues the same path is already warm; any switch
    // requires discarding the transition and warming up.
    if *last_gpu != Some(gpu) {
        for _ in 0..BLOCK_WARMUP {
            execute(kernel, gpu)?;
        }
    }
    *last_gpu = Some(gpu);
    let mut times = [0.0; BLOCK_PASSES];
    let mut work = CalibrationWork::default();
    for time in &mut times {
        // Waiting for a foreground frame is not part of the measured pass.
        yield_to_foreground(kernel);
        let _pass = super::begin_pass().map_err(|()| MeasureError::Cancelled)?;
        let start = Instant::now();
        work = run_recorded(kernel, gpu).map_err(MeasureError::Failed)?;
        *time = start.elapsed().as_secs_f64() * NANOS_PER_SECOND;
        #[cfg(test)]
        if let Some(ns) = kernel.synthetic_ns() {
            *time = ns;
        }
    }
    Ok((stats::median(&times), work))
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
