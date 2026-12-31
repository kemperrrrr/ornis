//! Browser loading-screen calibration host.
//!
//! The browser has no background thread, so the shared calibration scheduler
//! advances only when the host steps it. [`calibrate_loading`] is called by
//! the page's boot path (the loading screen) before the renderer starts: it
//! reads saved results from `localStorage` first, registers the browser probe
//! subsystem, and only when no reusable result fits opens the calibration
//! window, drives the stepped job with `drive_stepped_calibration` (yielding
//! to the event loop between steps) and closes the window again. After a
//! reload the saved result is reused with zero calibration passes.
//!
//! WebGPU readback is asynchronous while the shared kernel contract
//! (`CalibrationKernel::run_cpu` / `run_gpu`) is synchronous, and the browser
//! editor has no GPU-accelerated subsystem yet. The probe therefore measures
//! two CPU kernels of different cost: it exercises the stepped scheduler,
//! timer-series repetition, cache key and `localStorage` persistence without
//! claiming a GPU decision. A future browser subsystem with a real GPU path
//! registers its own benchmark through the same manager.

use std::sync::Arc;

use ornis_wgpu_backend::calibration::{
    CalibratedSubsystem, CalibrationAdapter, CalibrationBenchmark, CalibrationKernel,
    CalibrationManager, CalibrationStatus, CalibrationWork, global_calibration_manager,
};
use wasm_bindgen::prelude::*;
use web_sys::console;

/// Subsystem identifier of the browser loading-screen probe.
pub const SUBSYSTEM: &str = "wasm.loading_probe";
/// Calibration version of the probe; bump when its kernels change.
pub const VERSION: u32 = 1;
/// Workload sizes measured by the probe (increasing).
const SIZES: &[usize] = &[500, 2_000, 8_000];
/// Hash rounds per item on the CPU path.
const CPU_ROUNDS: u32 = 512;
/// Hash rounds per item on the cheaper (GPU-stand-in) path.
const FAST_ROUNDS: u32 = 32;
/// Thread count the browser probe is stored for: the browser main thread.
pub const THREADS: usize = 1;

/// Initial state and per-item seed multiplier of the probe hash.
const HASH_SEED: u32 = 0x9e37_79b9;
/// LCG multiplier of the probe hash.
const HASH_MULTIPLIER: u32 = 1_664_525;
/// LCG increment of the probe hash.
const HASH_INCREMENT: u32 = 1_013_904_223;

/// LCG hash rounds over `items` starting values.
fn hash_rounds(items: usize, rounds: u32) -> u64 {
    let mut state = HASH_SEED;
    for item in 0..items as u32 {
        let mut value = item.wrapping_mul(HASH_SEED).wrapping_add(1);
        for _ in 0..rounds {
            value = value
                .wrapping_mul(HASH_MULTIPLIER)
                .wrapping_add(HASH_INCREMENT);
        }
        state ^= value;
    }
    std::hint::black_box(u64::from(state))
}

/// One prepared probe workload: the CPU path runs [`CPU_ROUNDS`] hash rounds
/// per item, the cheaper path runs [`FAST_ROUNDS`].
struct ProbeKernel {
    items: usize,
}

impl ProbeKernel {
    fn run(&self, rounds: u32) -> CalibrationWork {
        let _ = hash_rounds(self.items, rounds);
        CalibrationWork {
            units: self.items as u64,
            items: self.items as u64,
        }
    }
}

impl CalibrationKernel for ProbeKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(CPU_ROUNDS))
    }

    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        Ok(self.run(FAST_ROUNDS))
    }
}

/// Probe benchmark registered by the browser loading screen.
pub struct BrowserProbeBenchmark;

impl CalibrationBenchmark for BrowserProbeBenchmark {
    fn subsystem(&self) -> &'static str {
        SUBSYSTEM
    }

    fn version(&self) -> u32 {
        VERSION
    }

    fn classes(&self) -> &'static [&'static str] {
        &["hash"]
    }

    fn sizes(&self) -> &'static [usize] {
        SIZES
    }

    fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        if size == 0 {
            return Err("browser probe size must be positive".to_owned());
        }
        Ok(Box::new(ProbeKernel { items: size }))
    }
}

/// One-line human-readable calibration status for the browser console.
pub fn status_text(status: &CalibrationStatus) -> String {
    match status {
        CalibrationStatus::Pending => "still running".to_owned(),
        CalibrationStatus::Ready(calibration) => format!(
            "ready ({}, version {})",
            calibration.key.subsystem, calibration.key.version
        ),
        CalibrationStatus::Deferred(reason) => format!("deferred ({reason:?})"),
        CalibrationStatus::Failed(error) => format!("failed: {error}"),
    }
}

/// Outcome of [`begin_loading_calibration`].
enum LoadingStart {
    /// A reusable saved result fits; the window was never opened and no pass
    /// ran.
    Cached(CalibrationStatus),
    /// The window is open and the stepped job is queued; the host drives it.
    Pending(CalibratedSubsystem),
}

/// Reads the cache first, registers the probe and starts the loading-screen
/// window only when no reusable saved result fits.
fn begin_loading_calibration(
    manager: &CalibrationManager,
    adapter: CalibrationAdapter,
) -> LoadingStart {
    manager.preload_cache(THREADS);
    let subsystem = manager.register(Arc::new(BrowserProbeBenchmark), adapter);
    if let Some(handle) = subsystem.request(THREADS)
        && let CalibrationStatus::Ready(calibration) = handle.status()
    {
        return LoadingStart::Cached(CalibrationStatus::Ready(calibration));
    }
    manager.allow_calibration();
    let _ = subsystem.request_stepped(THREADS);
    LoadingStart::Pending(subsystem)
}

/// Closes the window, flushes queued writes and reports the final status.
fn finish_loading_calibration(
    manager: &CalibrationManager,
    subsystem: &CalibratedSubsystem,
    driven: Option<CalibrationStatus>,
) -> CalibrationStatus {
    manager.disallow_calibration();
    manager.flush_pending();
    driven.unwrap_or_else(|| {
        subsystem.request(THREADS).map_or_else(
            || CalibrationStatus::Failed("calibration registry is busy".to_owned()),
            |handle| handle.status(),
        )
    })
}

/// Steps the queued job on native builds synchronously (host tests).
#[cfg(not(target_arch = "wasm32"))]
fn drive_steps(manager: &CalibrationManager) -> Option<CalibrationStatus> {
    use ornis_wgpu_backend::calibration::CalibrationStep;

    let mut last = None;
    loop {
        match manager.step_calibration() {
            CalibrationStep::Idle => return last,
            CalibrationStep::Pending => {}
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

/// Drives the queued stepped job, yielding to the event loop between steps.
#[cfg(target_arch = "wasm32")]
async fn drive(manager: &CalibrationManager) -> Option<CalibrationStatus> {
    ornis_wgpu_backend::calibration::drive_stepped_calibration(manager).await
}

/// Native builds run the same steps without an event loop (host tests).
#[cfg(not(target_arch = "wasm32"))]
async fn drive(manager: &CalibrationManager) -> Option<CalibrationStatus> {
    drive_steps(manager)
}

/// Runs the browser loading-screen calibration against `manager` and returns
/// the final status. Reads the cache first; a reusable saved result returns
/// `Ready` without opening the window or running a pass.
pub async fn run_loading_calibration(
    manager: &CalibrationManager,
    adapter: CalibrationAdapter,
) -> CalibrationStatus {
    match begin_loading_calibration(manager, adapter) {
        LoadingStart::Cached(status) => status,
        LoadingStart::Pending(subsystem) => {
            let driven = drive(manager).await;
            finish_loading_calibration(manager, &subsystem, driven)
        }
    }
}

/// Runs the browser loading-screen calibration and returns a one-line status.
///
/// Called by `editor-v2/viewport.js` from `boot()` before the renderer starts,
/// while the page still shows its loading state. A missing WebGPU adapter is
/// reported as skipped: the page keeps its CPU fallback and nothing is saved.
// qual:api — wasm-bindgen export; called from the browser page, invisible to the Rust call graph.
#[wasm_bindgen]
pub async fn calibrate_loading() -> Result<String, JsValue> {
    let manager = global_calibration_manager();
    let adapter = match ornis_wgpu_backend::WgpuContext::adapter_identity().await {
        Ok(adapter) => adapter,
        Err(error) => {
            let text = format!("skipped: no WebGPU adapter ({error})");
            console::warn_1(&format!("[ornis-wasm] calibration {text}").into());
            return Ok(text);
        }
    };
    let status = run_loading_calibration(&manager, adapter).await;
    let text = status_text(&status);
    console::log_1(&format!("[ornis-wasm] calibration: {text}").into());
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_wgpu_backend::calibration::cache::CalibrationCache;
    use ornis_wgpu_backend::calibration::{CalibrationKey, UnknownLoad};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempCache(PathBuf);

    impl TempCache {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            Self(std::env::temp_dir().join(format!(
                "ornis-wasm-calibration-test-{}-{}.json",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )))
        }

        fn cache(&self) -> CalibrationCache {
            CalibrationCache::new(&self.0)
        }
    }

    impl Drop for TempCache {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
            for suffix in ["lock", "tmp"] {
                let mut name = self.0.as_os_str().to_owned();
                name.push(format!(".{suffix}"));
                let _ = std::fs::remove_file(PathBuf::from(name));
            }
        }
    }

    fn test_manager(cache: CalibrationCache) -> CalibrationManager {
        let manager = CalibrationManager::new(cache);
        manager.set_load_source(Arc::new(UnknownLoad));
        manager
    }

    fn run_sync(manager: &CalibrationManager, adapter: CalibrationAdapter) -> CalibrationStatus {
        match begin_loading_calibration(manager, adapter) {
            LoadingStart::Cached(status) => status,
            LoadingStart::Pending(subsystem) => {
                let driven = drive_steps(manager);
                finish_loading_calibration(manager, &subsystem, driven)
            }
        }
    }

    #[test]
    fn loading_screen_calibrates_once_and_reuses_the_saved_result_after_reload() {
        let temp = TempCache::new();
        let adapter = CalibrationAdapter::default();

        // First load: no saved result, the loading-screen window measures and
        // saves it, then closes before the first game frame.
        let first = test_manager(temp.cache());
        let status = run_sync(&first, adapter.clone());
        assert!(
            matches!(status, CalibrationStatus::Ready(_)),
            "first calibration did not finish: {status:?}"
        );
        assert!(!first.calibration_allowed(), "window closes after loading");
        let key = CalibrationKey::current(&BrowserProbeBenchmark, adapter.clone(), THREADS);
        assert!(
            temp.cache().load(&key).is_some(),
            "the measured result is saved for the next load"
        );

        // Reload: a fresh manager reads the saved result from the same store
        // and returns it without opening the window or running a pass.
        let second = test_manager(temp.cache());
        match begin_loading_calibration(&second, adapter.clone()) {
            LoadingStart::Cached(CalibrationStatus::Ready(calibration)) => {
                assert_eq!(calibration.key, key);
            }
            other => panic!(
                "reload must reuse the saved result, got {}",
                match other {
                    LoadingStart::Cached(status) => status_text(&status),
                    LoadingStart::Pending(_) => "pending measurement".to_owned(),
                }
            ),
        }
        assert!(
            !second.calibration_allowed(),
            "cache hit never opens the window"
        );
    }

    #[test]
    fn async_entry_calibrates_on_the_loading_screen_and_closes_the_window() {
        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let status = pollster::block_on(run_loading_calibration(
            &manager,
            CalibrationAdapter::default(),
        ));
        assert!(
            matches!(status, CalibrationStatus::Ready(_)),
            "loading calibration did not finish: {status:?}"
        );
        assert!(
            !manager.calibration_allowed(),
            "window closes after loading"
        );
    }

    #[test]
    fn probe_reports_positive_sizes_only() {
        let benchmark = BrowserProbeBenchmark;
        assert!(benchmark.prepare("hash", 0).is_err());
        assert!(benchmark.prepare("hash", 500).is_ok());
    }

    #[test]
    fn status_text_names_the_probe_and_failures() {
        assert!(status_text(&CalibrationStatus::Pending).contains("running"));
        assert!(status_text(&CalibrationStatus::Failed("boom".into())).contains("boom"));
        assert!(
            status_text(&CalibrationStatus::Deferred(
                ornis_wgpu_backend::calibration::DeferredReason::OutsideWindow
            ))
            .contains("deferred")
        );
    }
}
