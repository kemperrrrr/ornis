//! Explicitly stepped calibration for hosts without background threads.
//!
//! Each call to [`SteppedJob::step`] performs one bounded unit of work: read
//! the cache, prepare one kernel, execute one kernel pass or finalize the
//! result. The host drives a pending calibration from an explicit call
//! (for example during a loading screen) and yields to its event loop between
//! steps. On WebAssembly this replaces the background thread.

use super::fallback;
use super::measure::{
    BLOCK_PASSES, BLOCK_WARMUP, CONFIRMATION_ITERATIONS, ITERATION_STEP, MAX_TIMED_ITERATIONS,
    TIMED_ITERATIONS,
};
use super::{
    Arc, BTreeMap, CalibrationAdapter, CalibrationKey, CalibrationManager, CalibrationMetadata,
    CalibrationSample, ClassCalibration, Schedule, with_pass_context,
};
use crate::calibration::clock::Stamp;
use crate::calibration::stats;
use crate::calibration::{
    Calibration, CalibrationBenchmark, CalibrationHandle, CalibrationKernel, CalibrationSpread,
    CalibrationStatus, CalibrationWork, DeferredReason,
};
use std::cell::RefCell;

/// Shortest timed pass used before repeating a series to beat timer
/// resolution (0.1 ms).
const MIN_TIMER_SAMPLE_NS: f64 = 100_000.0;
/// Largest series repetition used when the timer resolution is coarse.
const MAX_REPEAT: usize = 64;
/// Series total above which the repetition factor is halved again.
const REPEAT_OVERSHOOT: f64 = 8.0;

/// Outcome of one explicit calibration step.
#[derive(Clone, Debug, PartialEq)]
pub enum CalibrationStep {
    /// No stepped calibration is waiting.
    Idle,
    /// One short unit of work finished; the job is still running.
    Pending,
    /// The job finished; the status is already published to its handle.
    Finished(CalibrationStatus),
}

/// Outcome of stepping one job.
pub(crate) enum StepResult {
    Pending,
    Finished(CalibrationStatus),
}

enum Phase {
    Start,
    NextSample,
    Measuring,
    AfterMeasure,
    Done,
}

struct ActiveBlock {
    gpu: bool,
    warmup_left: u8,
    timed_left: u8,
    timed_index: usize,
    times: [f64; BLOCK_PASSES],
    work: CalibrationWork,
}

enum MeasureStep {
    Pending,
    Sample(CalibrationSample),
    Cancelled,
    Failed(String),
}

/// One kernel measured block by block, one pass per step.
struct SteppedMeasure {
    kernel: Box<dyn CalibrationKernel>,
    size: usize,
    cpu: Vec<f64>,
    gpu: Vec<f64>,
    work: CalibrationWork,
    last_gpu: Option<bool>,
    scheduled_pairs: usize,
    blocks: std::collections::VecDeque<bool>,
    active: Option<ActiveBlock>,
    repeat: [usize; 2],
}

impl SteppedMeasure {
    fn new(kernel: Box<dyn CalibrationKernel>, size: usize) -> Self {
        let mut measure = Self {
            kernel,
            size,
            cpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
            gpu: Vec::with_capacity(MAX_TIMED_ITERATIONS),
            work: CalibrationWork::default(),
            last_gpu: None,
            scheduled_pairs: 0,
            blocks: std::collections::VecDeque::new(),
            active: None,
            repeat: [1, 1],
        };
        measure.enqueue(TIMED_ITERATIONS);
        measure
    }

    fn enqueue(&mut self, target: usize) {
        while self.scheduled_pairs < target {
            if self.scheduled_pairs.is_multiple_of(2) {
                self.blocks.push_back(false);
                self.blocks.push_back(true);
            } else {
                self.blocks.push_back(true);
                self.blocks.push_back(false);
            }
            self.scheduled_pairs += 1;
        }
    }

    fn summarize(&self) -> CalibrationSample {
        CalibrationSample {
            size: self.size,
            workload: self.work.units,
            items: self.work.items,
            cpu_ns: stats::median(&self.cpu),
            gpu_ns: stats::median(&self.gpu),
            spread: Some(CalibrationSpread::from_timings(&self.cpu, &self.gpu)),
        }
    }

    fn step(&mut self) -> MeasureStep {
        if self.active.is_none() {
            let Some(gpu) = self.blocks.pop_front() else {
                let sample = self.summarize();
                if sample.winner() == crate::calibration::CalibrationWinner::Uncertain
                    && self.cpu.len() < MAX_TIMED_ITERATIONS
                {
                    let step = if self.cpu.len() < CONFIRMATION_ITERATIONS {
                        CONFIRMATION_ITERATIONS - self.cpu.len()
                    } else {
                        ITERATION_STEP
                    };
                    let target = (self.cpu.len() + step).min(MAX_TIMED_ITERATIONS);
                    self.enqueue(target);
                    return MeasureStep::Pending;
                }
                return MeasureStep::Sample(sample);
            };
            let warmup = if self.last_gpu != Some(gpu) {
                BLOCK_WARMUP as u8
            } else {
                0
            };
            self.last_gpu = Some(gpu);
            self.active = Some(ActiveBlock {
                gpu,
                warmup_left: warmup,
                timed_left: BLOCK_PASSES as u8,
                timed_index: 0,
                times: [0.0; BLOCK_PASSES],
                work: CalibrationWork::default(),
            });
        }
        let Some(mut block) = self.active.take() else {
            return MeasureStep::Failed("stepped calibration lost its active block".to_owned());
        };
        let warmup = block.warmup_left > 0;
        let path = usize::from(block.gpu);
        let repeats = if warmup { 1 } else { self.repeat[path] };
        crate::calibration::foreground::wait_until_idle();
        let guard = match super::begin_pass() {
            Ok(guard) => guard,
            Err(()) => {
                self.active = Some(block);
                return MeasureStep::Cancelled;
            }
        };
        let start = Stamp::now();
        let mut work = CalibrationWork::default();
        let mut failure = None;
        for _ in 0..repeats {
            let result = if block.gpu {
                self.kernel.run_gpu()
            } else {
                self.kernel.run_cpu()
            };
            match result {
                Ok(next) => work = next,
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            }
        }
        drop(guard);
        if let Some(error) = failure {
            self.active = Some(block);
            return MeasureStep::Failed(error);
        }
        let total = start.elapsed_ns();
        let elapsed = total / repeats as f64;
        #[cfg(test)]
        let (elapsed, total, allow_repeat) = match self.kernel.synthetic_ns() {
            Some(ns) => (ns, ns * repeats as f64, false),
            None => (elapsed, total, true),
        };
        #[cfg(not(test))]
        let allow_repeat = true;
        if warmup {
            block.warmup_left -= 1;
            self.active = Some(block);
            return MeasureStep::Pending;
        }
        if allow_repeat && total < MIN_TIMER_SAMPLE_NS && self.repeat[path] < MAX_REPEAT {
            // Timer resolution is too coarse for one pass: repeat the pass as
            // a timed series and divide the total by the number of repeats.
            // The decision uses the series total, so a long pass is never
            // multiplied into an overlong synchronous chunk.
            self.repeat[path] = (self.repeat[path] * 2).min(MAX_REPEAT);
            self.active = Some(block);
            return MeasureStep::Pending;
        }
        if allow_repeat && elapsed > MIN_TIMER_SAMPLE_NS * REPEAT_OVERSHOOT && self.repeat[path] > 1
        {
            self.repeat[path] /= 2;
        }
        block.times[block.timed_index] = elapsed;
        block.timed_index += 1;
        block.timed_left -= 1;
        block.work = work;
        if block.timed_left == 0 {
            let median = stats::median(&block.times[..BLOCK_PASSES]);
            if block.gpu {
                self.gpu.push(median);
            } else {
                self.cpu.push(median);
            }
            self.work = block.work;
        } else {
            self.active = Some(block);
        }
        MeasureStep::Pending
    }
}

/// One calibration job advanced only by explicit steps.
pub(crate) struct SteppedJob {
    manager: CalibrationManager,
    benchmark: Arc<dyn CalibrationBenchmark>,
    key: CalibrationKey,
    threads: usize,
    recalibrate: bool,
    forced: bool,
    schedule: Arc<Schedule>,
    generation: u64,
    handle: CalibrationHandle,
    phase: Phase,
    sizes: Vec<usize>,
    classes: Vec<String>,
    size_index: usize,
    class_index: usize,
    measure: Option<SteppedMeasure>,
    samples: BTreeMap<String, Vec<CalibrationSample>>,
    load_before: Option<f64>,
    load_threshold: f64,
    load_source: String,
    recalibrations: u32,
    duration_start: Option<Stamp>,
}

impl std::fmt::Debug for SteppedJob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SteppedJob")
            .field("key", &self.key)
            .field("threads", &self.threads)
            .field("recalibrate", &self.recalibrate)
            .field("forced", &self.forced)
            .finish_non_exhaustive()
    }
}

impl SteppedJob {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        manager: CalibrationManager,
        benchmark: Arc<dyn CalibrationBenchmark>,
        adapter: CalibrationAdapter,
        threads: usize,
        recalibrate: bool,
        forced: bool,
        schedule: Arc<Schedule>,
        generation: u64,
        handle: CalibrationHandle,
    ) -> Self {
        let key = CalibrationKey::current(benchmark.as_ref(), adapter, threads);
        Self {
            manager,
            benchmark,
            key,
            threads,
            recalibrate,
            forced,
            schedule,
            generation,
            handle,
            phase: Phase::Start,
            sizes: Vec::new(),
            classes: Vec::new(),
            size_index: 0,
            class_index: 0,
            measure: None,
            samples: BTreeMap::new(),
            load_before: None,
            load_threshold: 0.0,
            load_source: String::new(),
            recalibrations: 0,
            duration_start: None,
        }
    }

    fn finish(&mut self, status: CalibrationStatus) -> StepResult {
        self.phase = Phase::Done;
        self.handle.finish(status.clone());
        StepResult::Finished(status)
    }

    fn window_open(&self) -> bool {
        self.schedule.is_allowed() && self.schedule.generation() == self.generation
    }

    pub(crate) fn step(&mut self) -> StepResult {
        // One shared lock with background jobs and other managers: a stepped
        // pass must never share the process-global pass context with a
        // concurrent measurement. The guard lives only for this synchronous
        // step, so the host can still yield to its event loop between steps.
        let _measure_guard = super::MEASURE_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match self.phase {
            Phase::Start => self.start(),
            Phase::NextSample => self.next_sample(),
            Phase::Measuring => self.measure_step(),
            Phase::AfterMeasure => self.after_measure(),
            Phase::Done => StepResult::Pending,
        }
    }

    fn start(&mut self) -> StepResult {
        if !self.window_open() {
            return self.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
        }
        let previous = fallback::read(&self.manager.inner.cache, &self.key);
        if !self.recalibrate
            && let Some(entry) = previous.as_ref()
            && entry.metadata.reusable()
        {
            return self.finish(CalibrationStatus::Ready(Arc::new(entry.clone())));
        }
        let (load_before, load_source, threshold) = self.manager.sample_load();
        if !self.forced
            && let Some(busy) = load_before
            && busy > threshold
        {
            return self.finish(CalibrationStatus::Deferred(DeferredReason::Load {
                busy_fraction: busy,
                threshold,
            }));
        }
        self.recalibrations = if self.recalibrate {
            0
        } else {
            previous
                .as_ref()
                .map_or(0, |c| c.metadata.recalibrations.saturating_add(1))
        };
        self.load_before = load_before;
        self.load_threshold = threshold;
        self.load_source = load_source;
        self.duration_start = Some(Stamp::now());
        self.sizes = self.benchmark.sizes().to_vec();
        self.classes = self
            .benchmark
            .classes()
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        self.size_index = 0;
        self.class_index = 0;
        self.phase = Phase::NextSample;
        StepResult::Pending
    }

    fn next_sample(&mut self) -> StepResult {
        if !self.window_open() {
            return self.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
        }
        if self.size_index >= self.sizes.len() {
            self.phase = Phase::AfterMeasure;
            return StepResult::Pending;
        }
        if self.class_index >= self.classes.len() {
            if !self.forced {
                let (busy, _, threshold) = self.manager.sample_load();
                if let Some(busy) = busy
                    && busy > threshold
                {
                    return self.finish(CalibrationStatus::Deferred(
                        DeferredReason::LoadDuringMeasurement {
                            busy_fraction: busy,
                            threshold,
                        },
                    ));
                }
            }
            self.size_index += 1;
            self.class_index = 0;
            return StepResult::Pending;
        }
        let class = self.classes[self.class_index].clone();
        let size = self.sizes[self.size_index];
        match self.benchmark.prepare(&class, size) {
            Ok(kernel) => {
                self.measure = Some(SteppedMeasure::new(kernel, size));
                self.phase = Phase::Measuring;
                StepResult::Pending
            }
            Err(error) => self.finish(CalibrationStatus::Failed(error)),
        }
    }

    fn measure_step(&mut self) -> StepResult {
        if !self.window_open() {
            return self.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
        }
        let schedule = self.schedule.clone();
        let generation = self.generation;
        let Some(measure) = self.measure.as_mut() else {
            self.phase = Phase::NextSample;
            return StepResult::Pending;
        };
        let outcome = with_pass_context(schedule, generation, || measure.step());
        match outcome {
            MeasureStep::Pending => StepResult::Pending,
            MeasureStep::Cancelled => {
                self.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow))
            }
            MeasureStep::Failed(error) => self.finish(CalibrationStatus::Failed(error)),
            MeasureStep::Sample(sample) => {
                let class = self.classes[self.class_index].clone();
                self.samples.entry(class).or_default().push(sample);
                self.measure = None;
                self.class_index += 1;
                self.phase = Phase::NextSample;
                StepResult::Pending
            }
        }
    }

    fn after_measure(&mut self) -> StepResult {
        if !self.window_open() {
            return self.finish(CalibrationStatus::Deferred(DeferredReason::OutsideWindow));
        }
        let (load_after, _, threshold) = self.manager.sample_load();
        if !self.forced
            && let Some(busy) = load_after
            && busy > threshold
        {
            return self.finish(CalibrationStatus::Deferred(
                DeferredReason::LoadDuringMeasurement {
                    busy_fraction: busy,
                    threshold,
                },
            ));
        }
        self.benchmark.finish();
        let classes: BTreeMap<String, ClassCalibration> = std::mem::take(&mut self.samples)
            .into_iter()
            .map(|(name, samples)| (name, ClassCalibration::from_samples(samples)))
            .collect();
        let duration_ns = self
            .duration_start
            .map_or(0, |start| start.elapsed_ns().min(u64::MAX as f64) as u64);
        let needs_recalibration = classes
            .values()
            .flat_map(|c| &c.samples)
            .any(CalibrationSample::needs_recalibration);
        // Reset the uncertainty-retry counter once the result is stable so a
        // later drift episode starts with its own full budget (native parity).
        let recalibrations = if needs_recalibration {
            self.recalibrations
        } else {
            0
        };
        let metadata = CalibrationMetadata {
            duration_ns,
            needs_recalibration,
            online_corrections: 0,
            recalibrations,
            load_before: self.load_before,
            load_after,
            load_threshold: threshold,
            load_source: self.load_source.clone(),
            forced: self.forced,
        };
        metadata.report(&self.key.subsystem);
        let calibration = Calibration {
            key: self.key.clone(),
            classes,
            metadata,
        };
        fallback::store(&self.manager.inner.cache, &calibration);
        self.finish(CalibrationStatus::Ready(Arc::new(calibration)))
    }
}

/// Drive pending stepped calibrations in short slices, yielding to the
/// browser event loop between steps. Returns the last finished status, or
/// `None` if no stepped calibration was pending.
///
/// Only available on WebAssembly: native builds use the background worker
/// started by [`CalibratedSubsystem::request`].
#[cfg(target_arch = "wasm32")]
pub async fn drive_stepped_calibration(manager: &CalibrationManager) -> Option<CalibrationStatus> {
    use wasm_bindgen_futures::JsFuture;
    let mut last = None;
    loop {
        match manager.step_calibration() {
            CalibrationStep::Idle => return last,
            CalibrationStep::Pending => {
                let promise =
                    js_sys::Promise::new(&mut |resolve, _reject| match web_sys::window() {
                        Some(window) => {
                            let _ = window
                                .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 0);
                        }
                        None => {
                            let _ = resolve.call0(&wasm_bindgen::JsValue::UNDEFINED);
                        }
                    });
                let _ = JsFuture::from(promise).await;
            }
            CalibrationStep::Finished(status) => {
                let terminal = matches!(
                    status,
                    CalibrationStatus::Ready(_) | CalibrationStatus::Failed(_)
                );
                last = Some(status);
                if terminal {
                    return last;
                }
            }
        }
    }
}

thread_local! {
    /// Stepped jobs live on the host thread: they may own `!Send` kernels
    /// (WebGPU handles are not `Send` on wasm) and are driven only from the
    /// explicit host call on the same thread.
    static QUEUE: RefCell<Vec<SteppedJob>> = const { RefCell::new(Vec::new()) };
}

/// Queue a stepped job on the current thread.
pub(crate) fn enqueue(job: SteppedJob) {
    QUEUE.with(|queue| queue.borrow_mut().push(job));
}

/// Number of stepped jobs of `manager` queued on the current thread.
pub(crate) fn pending(manager: &CalibrationManager) -> usize {
    QUEUE.with(|queue| {
        queue
            .borrow()
            .iter()
            .filter(|job| Arc::ptr_eq(&job.manager.inner, &manager.inner))
            .count()
    })
}

/// Advance the oldest stepped job of `manager` on the current thread.
pub(crate) fn step(manager: &CalibrationManager) -> CalibrationStep {
    let index = QUEUE.with(|queue| {
        queue
            .borrow()
            .iter()
            .position(|job| Arc::ptr_eq(&job.manager.inner, &manager.inner))
    });
    let Some(index) = index else {
        return CalibrationStep::Idle;
    };
    let mut job = QUEUE.with(|queue| queue.borrow_mut().remove(index));
    let outcome = job.step();
    match outcome {
        StepResult::Pending => {
            QUEUE.with(|queue| queue.borrow_mut().insert(index, job));
            CalibrationStep::Pending
        }
        StepResult::Finished(status) => CalibrationStep::Finished(status),
    }
}
