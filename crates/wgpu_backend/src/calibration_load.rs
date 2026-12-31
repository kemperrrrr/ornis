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
/// Tick window of one instantaneous system-busy sample.
#[cfg(any(target_os = "linux", windows))]
const SAMPLE_WINDOW: Duration = Duration::from_millis(50);
/// CPU counter fields read from `/proc/stat` (`user` through `steal`).
#[cfg(target_os = "linux")]
const PROC_STAT_FIELDS: usize = 8;
/// Bit position of the high word of a Windows `FILETIME`.
#[cfg(windows)]
const FILETIME_HIGH_SHIFT: u32 = 32;

/// Source of system load measurements.
pub trait SystemLoadSource: Send + Sync {
    /// Fraction of logical CPUs busy by other work in `0.0..=1.0`, or `None`
    /// when the platform cannot report load.
    fn sample(&self) -> Option<f64>;

    /// Short identifier stored in calibration metadata.
    fn source(&self) -> &'static str;
}

#[derive(Debug)]
struct Baseline {
    at: Stamp,
    own: Duration,
}

/// Default platform probe with own-process CPU subtraction.
///
/// Platforms that report an instantaneous busy fraction (`/proc/stat`,
/// `GetSystemTimes`) subtract the process CPU time spent during the sample
/// window. Platforms that report a load average subtract the process CPU
/// fraction averaged over the load-average window, because a single spinning
/// calibration thread is visible there as one runnable task.
#[derive(Debug)]
pub struct PlatformLoad {
    baseline: Mutex<Baseline>,
    cpus: f64,
}

impl PlatformLoad {
    /// Capture the process CPU baseline for later own-work subtraction.
    pub fn new() -> Self {
        Self {
            baseline: Mutex::new(Baseline {
                at: Stamp::now(),
                own: own_cpu_time(),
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

impl SystemLoadSource for PlatformLoad {
    fn sample(&self) -> Option<f64> {
        let mut baseline = self.baseline.lock().unwrap_or_else(|e| e.into_inner());
        let now = Stamp::now();
        if now.since_ns(baseline.at) > platform::WINDOW.as_secs_f64() * NANOS_PER_SECOND {
            *baseline = Baseline {
                at: now,
                own: own_cpu_time(),
            };
        }
        let before = own_cpu_time();
        let started = Stamp::now();
        let system = platform::system_busy_fraction()?;
        let after = own_cpu_time();
        let elapsed = (started.elapsed_ns() / NANOS_PER_SECOND).max(f64::MIN_POSITIVE);
        let (own, window) = if platform::AVERAGED {
            (
                after.saturating_sub(baseline.own).as_secs_f64(),
                (now.since_ns(baseline.at) / NANOS_PER_SECOND).max(f64::MIN_POSITIVE),
            )
        } else {
            (after.saturating_sub(before).as_secs_f64(), elapsed)
        };
        let own_fraction = if window > MIN_OWN_WINDOW_SECONDS {
            own / window / self.cpus
        } else {
            0.0
        };
        Some((system - own_fraction).clamp(0.0, 1.0))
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
    use super::Duration;
    use super::PROC_STAT_FIELDS;

    pub(super) const NAME: &str = "linux-procstat";
    pub(super) const WINDOW: Duration = Duration::from_millis(200);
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
    use super::Duration;

    pub(super) const NAME: &str = "macos-loadavg";
    pub(super) const WINDOW: Duration = Duration::from_secs(60);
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
    use super::Duration;

    pub(super) const NAME: &str = "unix-getloadavg";
    pub(super) const WINDOW: Duration = Duration::from_secs(60);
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
    pub(super) const WINDOW: Duration = Duration::from_millis(200);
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
        (ok != 0).then(|| Duration::from_nanos(kernel.ticks().saturating_add(user.ticks())))
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::Duration;

    pub(super) const NAME: &str = "unknown";
    pub(super) const WINDOW: Duration = Duration::from_secs(60);
    pub(super) const AVERAGED: bool = false;

    pub(super) fn system_busy_fraction() -> Option<f64> {
        None
    }
}

/// Shared probe wrapper for manager configuration.
pub(crate) type SharedLoadSource = Arc<dyn SystemLoadSource>;
