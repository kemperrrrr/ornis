//! Monotonic clock for calibration.
//!
//! Native builds use [`std::time::Instant`]. On `wasm32-unknown-unknown`
//! `Instant::now` is not implemented in `std` and traps, so the browser reads
//! `performance.now()` (milliseconds since the time origin) and converts it
//! to nanoseconds. Calibration only needs differences, so the arbitrary
//! origin is fine; the reduced resolution of the browser timer is handled by
//! repeating short timed passes.

/// Nanoseconds in one second.
#[cfg(not(target_arch = "wasm32"))]
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
/// Nanoseconds in one millisecond, for the browser clock.
#[cfg(target_arch = "wasm32")]
const NANOS_PER_MILLI: f64 = 1_000_000.0;

/// Monotonic timestamp.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stamp {
    #[cfg(not(target_arch = "wasm32"))]
    instant: std::time::Instant,
    #[cfg(target_arch = "wasm32")]
    ns: f64,
}

impl Stamp {
    /// Current monotonic time.
    pub(crate) fn now() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self {
                instant: std::time::Instant::now(),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self { ns: wasm_now_ns() }
        }
    }

    /// Nanoseconds elapsed since this stamp.
    pub(crate) fn elapsed_ns(self) -> f64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.instant.elapsed().as_secs_f64() * NANOS_PER_SECOND
        }
        #[cfg(target_arch = "wasm32")]
        {
            (wasm_now_ns() - self.ns).max(0.0)
        }
    }

    /// Nanoseconds elapsed between `earlier` and `self`, never negative.
    pub(crate) fn since_ns(self, earlier: Stamp) -> f64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.instant
                .saturating_duration_since(earlier.instant)
                .as_secs_f64()
                * NANOS_PER_SECOND
        }
        #[cfg(target_arch = "wasm32")]
        {
            (self.ns - earlier.ns).max(0.0)
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn wasm_now_ns() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or_else(
            || js_sys::Date::now() * NANOS_PER_MILLI,
            |performance| performance.now() * NANOS_PER_MILLI,
        )
}
