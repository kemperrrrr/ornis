//! Priority of foreground simulation frames over background calibration.

use std::cell::Cell;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static WAITING: AtomicUsize = AtomicUsize::new(0);
static LOCK: Mutex<()> = Mutex::new(());
static CHANGED: Condvar = Condvar::new();

/// Longest time calibration waits for a foreground frame before running a
/// short chunk of work. Prevents starvation when frames run continuously.
#[cfg(not(target_arch = "wasm32"))]
const MAX_WAIT: Duration = Duration::from_millis(20);
/// Work allowed after a timeout before calibration yields again.
#[cfg(not(target_arch = "wasm32"))]
const TIMEOUT_ALLOWANCE: Duration = Duration::from_millis(5);

thread_local! {
    static ALLOWANCE: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// Marks a foreground frame. Background calibration does not start a new
/// measurement pass while the guard is alive, subject to a starvation limit.
#[derive(Debug)]
pub struct CalibrationForegroundGuard {
    _private: (),
}

/// Give the current foreground frame priority over background calibration.
pub fn calibration_foreground() -> CalibrationForegroundGuard {
    ACTIVE.fetch_add(1, Ordering::SeqCst);
    CalibrationForegroundGuard { _private: () }
}

impl Drop for CalibrationForegroundGuard {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
        if WAITING.load(Ordering::SeqCst) > 0 {
            let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            CHANGED.notify_all();
        }
    }
}

/// Record the duration of a background calibration pass.
pub(super) fn record_pass(duration: Duration) {
    ALLOWANCE.with(|a| a.set(a.get().saturating_sub(duration)));
}

/// Wait before a background measurement until foreground frames are idle.
pub(super) fn wait_until_idle() {
    // On WebAssembly the browser is single-threaded: a foreground guard
    // cannot be released while a stepped pass runs, and blocking the event
    // loop is not allowed, so the short step runs immediately.
    #[cfg(not(target_arch = "wasm32"))]
    {
        if ACTIVE.load(Ordering::SeqCst) == 0 {
            ALLOWANCE.with(|a| a.set(Duration::ZERO));
            return;
        }
        if ALLOWANCE.with(Cell::get) > Duration::ZERO {
            return;
        }
        let deadline = Instant::now() + MAX_WAIT;
        WAITING.fetch_add(1, Ordering::SeqCst);
        let mut guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let now = Instant::now();
            if ACTIVE.load(Ordering::SeqCst) == 0 {
                break;
            }
            if now >= deadline {
                ALLOWANCE.with(|a| a.set(TIMEOUT_ALLOWANCE));
                break;
            }
            guard = CHANGED
                .wait_timeout(guard, deadline - now)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        WAITING.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_waits_until_foreground_frame_finishes() {
        let guard = calibration_foreground();
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            wait_until_idle();
            tx.send(()).unwrap();
        });
        started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(rx.recv_timeout(Duration::from_millis(5)).is_err());
        drop(guard);
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.join().unwrap();
    }
}
