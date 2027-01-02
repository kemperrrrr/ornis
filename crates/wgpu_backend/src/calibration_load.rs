// qual:allow(srp, file_length=315) reason: "one load-probe module by design: the platform backends, own-CPU subtraction and the sliding baseline history are all the same responsibility"
//! System load probes used to postpone calibration on a busy machine.
//!
//! The probe reports the fraction of logical CPUs busy with work other than
//! this process. Own CPU time is subtracted so that the calibration itself is
//! not mistaken for foreign load. Platforms without a probe (including WASM)
//! return `None`; calibration then runs unless a user-forced run is requested.

use super::clock::Stamp;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Nanoseconds in one second.
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
/// Shortest baseline window that yields a meaningful own-CPU fraction.
const MIN_OWN_WINDOW_SECONDS: f64 = 0.05;
/// Longest interval accepted for own-CPU subtraction on an averaged
/// (`loadavg`) probe. The system load average is a trailing ~one-minute mean;
/// an older checkpoint spans unrelated idle or gameplay time and is discarded
/// rather than averaged into the current decision.
const MAX_OWN_WINDOW_SECONDS: f64 = 60.0;
/// Tick window of one instantaneous system-busy sample.
#[cfg(any(target_os = "linux", windows))]
const SAMPLE_WINDOW: Duration = Duration::from_millis(50);
/// CPU counter fields read from `/proc/stat` (`user` through `steal`).
#[cfg(target_os = "linux")]
const PROC_STAT_FIELDS: usize = 8;
/// Bit position of the high word of a Windows `FILETIME`.
#[cfg(windows)]
const FILETIME_HIGH_SHIFT: u32 = 32;
/// One Windows `FILETIME` tick is 100 nanoseconds.
#[cfg(any(windows, test))]
const FILETIME_TICK_NANOS: u64 = 100;

/// Converts Windows `FILETIME` ticks (100 ns intervals) into a [`Duration`].
///
/// The conversion lives outside the `windows` platform module so the unit
/// translation is tested on every host; `saturating_mul` keeps a corrupt or
/// maximal counter from overflowing the nanosecond argument.
#[cfg(any(windows, test))]
pub(crate) fn filetime_ticks_to_duration(ticks: u64) -> Duration {
    Duration::from_nanos(ticks.saturating_mul(FILETIME_TICK_NANOS))
}

/// Source of system load measurements.
pub trait SystemLoadSource: Send + Sync {
    /// Fraction of logical CPUs busy by other work in `0.0..=1.0`, or `None`
    /// when the platform cannot report load.
    fn sample(&self) -> Option<f64>;

    /// Short identifier stored in calibration metadata.
    fn source(&self) -> &'static str;
}

#[derive(Debug, Clone, Copy)]
struct Baseline {
    at: Stamp,
    own: Duration,
}

/// Sliding own-process CPU history for averaged (`loadavg`) probes.
///
/// `anchor` starts the cumulative accounting window; `previous` is the
/// checkpoint of the prior sample. When the anchor ages past the load-average
/// window it rolls to `previous` instead of the current instant, so the
/// subtraction interval never collapses to zero at a rollover while a
/// calibration pass is already running.
#[derive(Debug)]
struct OwnLoadHistory {
    anchor: Baseline,
    previous: Option<Baseline>,
}

/// Chooses the wall-window length (seconds) over which this process's CPU
/// share is subtracted from an averaged load reading.
///
/// `anchor_age` is the age of the window-start checkpoint and
/// `previous_age` the age of the previous sample checkpoint. A fresh anchor
/// uses its own age; an aged anchor rolls to the previous sample; a missing or
/// too-short/too-long interval yields `0.0` (no subtraction for this sample).
pub(super) fn averaged_window_seconds(anchor_age: f64, previous_age: Option<f64>) -> f64 {
    if (MIN_OWN_WINDOW_SECONDS..=MAX_OWN_WINDOW_SECONDS).contains(&anchor_age) {
        return anchor_age;
    }
    if anchor_age > MAX_OWN_WINDOW_SECONDS
        && let Some(previous_age) = previous_age
        && (MIN_OWN_WINDOW_SECONDS..=MAX_OWN_WINDOW_SECONDS).contains(&previous_age)
    {
        return previous_age;
    }
    0.0
}

/// Own-process CPU fraction (`0.0..=1.0` of total machine capacity) consumed
/// over `window_seconds` across `cpus` logical processors.
pub(super) fn own_cpu_fraction(own_cpu_seconds: f64, window_seconds: f64, cpus: f64) -> f64 {
    if window_seconds > MIN_OWN_WINDOW_SECONDS && window_seconds <= MAX_OWN_WINDOW_SECONDS {
        (own_cpu_seconds / window_seconds / cpus).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Default platform probe with own-process CPU subtraction.
///
/// Platforms that report an instantaneous busy fraction (`/proc/stat`,
/// `GetSystemTimes`) subtract the process CPU time spent during the sample
/// window. Platforms that report a load average subtract the process CPU
/// fraction over a sliding recent window, because a single spinning
/// calibration thread is visible there as one runnable task.
#[derive(Debug)]
pub struct PlatformLoad {
    history: Mutex<OwnLoadHistory>,
    cpus: f64,
}

impl PlatformLoad {
    /// Capture the process CPU baseline for later own-work subtraction.
    pub fn new() -> Self {
        let now = Stamp::now();
        let own = own_cpu_time();
        Self {
            history: Mutex::new(OwnLoadHistory {
                anchor: Baseline { at: now, own },
                previous: None,
            }),
            cpus: f64::from(std::thread::available_parallelism().map_or(1, |n| n.get() as u32)),
        }
    }
}

impl Default for PlatformLoad {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformLoad {
    /// Load-average platforms (`vm.loadavg`, `getloadavg`): the system value
    /// is a trailing mean, so own CPU is subtracted over a sliding recent
    /// window kept in [`OwnLoadHistory`].
    fn sample_averaged(&self) -> Option<f64> {
        let system = platform::system_busy_fraction()?;
        let now = Stamp::now();
        let own_now = own_cpu_time();

        let mut history = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let anchor_age = now.since_ns(history.anchor.at) / NANOS_PER_SECOND;
        let previous_age = history
            .previous
            .map(|previous| now.since_ns(previous.at) / NANOS_PER_SECOND);
        let window = averaged_window_seconds(anchor_age, previous_age);
        let own_seconds = if window > 0.0 {
            // The window starts at the anchor while it is fresh, or at the
            // previous sample checkpoint after an anchor rollover.
            let start = if window == anchor_age {
                history.anchor
            } else {
                history.previous.unwrap_or(history.anchor)
            };
            own_now.saturating_sub(start.own).as_secs_f64()
        } else {
            0.0
        };
        // Roll the sliding history before releasing the lock: an aged anchor
        // moves to the previous sample, never to the current instant, so the
        // next subtraction still spans a real interval.
        if anchor_age > MAX_OWN_WINDOW_SECONDS {
            if let Some(previous) = history.previous {
                history.anchor = previous;
            } else {
                history.anchor = Baseline {
                    at: now,
                    own: own_now,
                };
            }
        }
        history.previous = Some(Baseline {
            at: now,
            own: own_now,
        });
        let own_fraction = own_cpu_fraction(own_seconds, window, self.cpus);
        Some((system - own_fraction).clamp(0.0, 1.0))
    }

    /// Instantaneous-counter platforms (`/proc/stat`, `GetSystemTimes`): the
    /// platform call itself blocks for a short sample window, so process CPU
    /// is measured around that same call.
    fn sample_instant(&self) -> Option<f64> {
        let before = own_cpu_time();
        let started = Stamp::now();
        let system = platform::system_busy_fraction()?;
        let after = own_cpu_time();
        let elapsed = (started.elapsed_ns() / NANOS_PER_SECOND).max(f64::MIN_POSITIVE);
        let own = after.saturating_sub(before).as_secs_f64();
        let own_fraction = own_cpu_fraction(own, elapsed, self.cpus);
        Some((system - own_fraction).clamp(0.0, 1.0))
    }
}

impl SystemLoadSource for PlatformLoad {
    fn sample(&self) -> Option<f64> {
        if platform::AVERAGED {
            self.sample_averaged()
        } else {
            self.sample_instant()
        }
    }

    fn source(&self) -> &'static str {
        platform::NAME
    }
}

/// Load probe that always reports unknown load.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnknownLoad;

impl SystemLoadSource for UnknownLoad {
    fn sample(&self) -> Option<f64> {
        None
    }

    fn source(&self) -> &'static str {
        "unknown"
    }
}

/// Busy fraction from two consecutive `(total, idle)` tick counters.
#[cfg(any(target_os = "linux", windows))]
fn busy_fraction(first: (u64, u64), second: (u64, u64)) -> Option<f64> {
    let total = second.0.checked_sub(first.0)?;
    let idle = second.1.checked_sub(first.1)?;
    if total == 0 {
        return Some(0.0);
    }
    let busy = total.saturating_sub(idle);
    Some((busy as f64 / total as f64).clamp(0.0, 1.0))
}

/// Take two counters [`SAMPLE_WINDOW`] apart and return their busy fraction.
#[cfg(any(target_os = "linux", windows))]
fn sampled_busy_fraction(sample: impl Fn() -> Option<(u64, u64)>) -> Option<f64> {
    let first = sample()?;
    std::thread::sleep(SAMPLE_WINDOW);
    let second = sample()?;
    busy_fraction(first, second)
}

fn own_cpu_time() -> Duration {
    platform_own_cpu_time().unwrap_or(Duration::ZERO)
}

#[cfg(unix)]
fn platform_own_cpu_time() -> Option<Duration> {
    unix_own_cpu_time()
}

#[cfg(windows)]
fn platform_own_cpu_time() -> Option<Duration> {
    platform::own_cpu_time()
}

#[cfg(not(any(unix, windows)))]
fn platform_own_cpu_time() -> Option<Duration> {
    None
}

/// Process CPU time from `getrusage(RUSAGE_SELF)`.
#[cfg(unix)]
// qual:allow(unsafe) - getrusage(RUSAGE_SELF) writes into the zeroed rusage struct
fn unix_own_cpu_time() -> Option<Duration> {
    // SAFETY: `getrusage` with RUSAGE_SELF writes into the zeroed struct.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF, &mut usage) != 0 {
            return None;
        }
        let user = Duration::from_secs(usage.ru_utime.tv_sec.max(0) as u64)
            + Duration::from_micros(usage.ru_utime.tv_usec.max(0) as u64);
        let system = Duration::from_secs(usage.ru_stime.tv_sec.max(0) as u64)
            + Duration::from_micros(usage.ru_stime.tv_usec.max(0) as u64);
        Some(user + system)
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::PROC_STAT_FIELDS;

    pub(super) const NAME: &str = "linux-procstat";
    pub(super) const AVERAGED: bool = false;

    /// System busy fraction over a short `/proc/stat` interval.
    pub(super) fn system_busy_fraction() -> Option<f64> {
        super::sampled_busy_fraction(read_cpu)
    }

    fn read_cpu() -> Option<(u64, u64)> {
        let text = std::fs::read_to_string("/proc/stat").ok()?;
        let line = text.lines().next()?;
        let mut fields = line.split_whitespace();
        if fields.next()? != "cpu" {
            return None;
        }
        let mut values = [0u64; PROC_STAT_FIELDS];
        for value in &mut values {
            *value = fields.next()?.parse().ok()?;
        }
        let idle = values[3].saturating_add(values[4]);
        let total: u64 = values.iter().sum();
        Some((total, idle))
    }
}

#[cfg(target_os = "macos")]
mod platform {
    pub(super) const NAME: &str = "macos-loadavg";
    pub(super) const AVERAGED: bool = true;

    /// One-minute load average divided by the number of logical CPUs.
    pub(super) fn system_busy_fraction() -> Option<f64> {
        let output = std::process::Command::new("sysctl")
            .args(["-n", "vm.loadavg"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let load: f64 = text
            .split_whitespace()
            .find_map(|token| token.trim_matches(|c| c == '{' || c == '}').parse().ok())?;
        let cpus = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        Some((load / cpus).clamp(0.0, 1.0))
    }
}

#[cfg(all(unix, not(target_os = "macos"), not(target_os = "linux")))]
mod platform {
    pub(super) const NAME: &str = "unix-getloadavg";
    pub(super) const AVERAGED: bool = true;

    /// One-minute load average divided by the number of logical CPUs.
    // qual:allow(unsafe) - getloadavg writes at most one value into the array
    pub(super) fn system_busy_fraction() -> Option<f64> {
        // SAFETY: `getloadavg` writes at most three values into the array.
        unsafe {
            let mut load = [0.0f64; 1];
            if libc::getloadavg(load.as_mut_ptr(), 1) != 1 {
                return None;
            }
            let cpus = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
            Some((load[0] / cpus).clamp(0.0, 1.0))
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::{Duration, FILETIME_HIGH_SHIFT};

    pub(super) const NAME: &str = "windows-system-times";
    pub(super) const AVERAGED: bool = false;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn ticks(self) -> u64 {
            (u64::from(self.high) << FILETIME_HIGH_SHIFT) | u64::from(self.low)
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemTimes(idle: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
        fn GetProcessTimes(
            process: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
    }

    /// Kernel plus user ticks and idle ticks since boot.
    // qual:allow(unsafe) - GetSystemTimes writes three FILETIME out-pointers
    fn system_times() -> Option<(u64, u64)> {
        let (mut idle, mut kernel, mut user) = (
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
        );
        // SAFETY: valid out-pointers for the duration of the call.
        let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
        (ok != 0).then(|| (kernel.ticks().saturating_add(user.ticks()), idle.ticks()))
    }

    pub(super) fn system_busy_fraction() -> Option<f64> {
        super::sampled_busy_fraction(system_times)
    }

    // qual:allow(unsafe) - GetProcessTimes fills four FILETIME out-pointers
    pub(super) fn own_cpu_time() -> Option<Duration> {
        let (mut creation, mut exit, mut kernel, mut user) = (
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
        );
        // SAFETY: valid out-pointers and a pseudo handle for the current process.
        let ok = unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &mut creation,
                &mut exit,
                &mut kernel,
                &mut user,
            )
        };
        // `FILETIME` counts 100 ns intervals; treating ticks as nanoseconds
        // would under-report this process's CPU time by a factor of 100.
        (ok != 0)
            .then(|| super::filetime_ticks_to_duration(kernel.ticks().saturating_add(user.ticks())))
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    pub(super) const NAME: &str = "unknown";
    pub(super) const AVERAGED: bool = false;

    pub(super) fn system_busy_fraction() -> Option<f64> {
        None
    }
}

/// Shared probe wrapper for manager configuration.
pub(crate) type SharedLoadSource = Arc<dyn SystemLoadSource>;
