//! Host-side calibration lifecycle: cache-first startup, the separate clean
//! measurement, the loading-screen window and the shutdown flush.
//!
//! Startup ([`begin_session`]) reads reusable results from
//! `profiler_config.json` into memory once, before the first game frame. Game
//! steps then use a saved result without touching the disk or measuring. The
//! desktop main path (`clean_measurement`, `ornis calibrate`, or
//! `ensure_clean_measurement` on first launch) measures on a fresh headless
//! device before the game starts; the game only reads its result. If no saved
//! result exists and the separate measurement did not run, the loading screen
//! opens the calibration window ([`begin_loading`]): registered subsystems
//! request calibration and a missing result is measured there. Closing the
//! window ([`end_loading`]) waits for a running pass. Queued online
//! corrections are written at the next loading screen or at shutdown
//! ([`shutdown`], also called when the [`GameWorld`](crate::GameWorld) is
//! dropped).

use ornis_wgpu_backend::calibration::{CalibrationManager, global_calibration_manager};

pub use ornis_wgpu_backend::calibration::{CalibrationHandle, CalibrationStatus, DeferredReason};

/// Thread count calibration keys are stored for: the rayon pool that runs
/// the physics step.
pub fn calibration_threads() -> usize {
    rayon::current_num_threads().max(1)
}

/// Loads reusable calibration results from the cache into memory before the
/// first game frame. Never measures and never opens the calibration window.
/// Returns the number of reusable cache entries loaded.
pub fn begin_session() -> usize {
    begin_session_on(&global_calibration_manager(), calibration_threads())
}

/// Opens the calibration window while a loading screen is shown, flushes
/// corrections queued during the previous gameplay session and requests
/// calibration for every registered subsystem. A saved result is reused
/// without measuring; otherwise the measurement runs while the loading
/// screen is visible.
pub fn begin_loading() {
    begin_loading_on(&global_calibration_manager(), calibration_threads());
}

/// Keeps the calibration window productive while a loading screen is shown:
/// requests calibration for subsystems registered after the window opened
/// (for example by a scene loader). Already requested subsystems keep their
/// handle, so this is cheap to call on every loading frame.
pub fn poll_loading() {
    global_calibration_manager().request_registered(calibration_threads());
}

/// Closes the calibration window when gameplay starts. No calibration pass
/// runs during game frames.
pub fn end_loading() {
    end_loading_on(&global_calibration_manager());
}

/// Closes the calibration window and writes queued calibration corrections
/// at application exit.
pub fn shutdown() {
    shutdown_on(&global_calibration_manager());
}

/// Number of live [`GameWorld`](crate::GameWorld) values in this process.
///
/// The calibration manager and its window are process-global, while the app can
/// create temporary or secondary worlds (previews, editor sessions, replica
/// rebuilds). Shutting the global window down from every world's `Drop` would
/// cancel a loading-screen calibration owned by another, still-live world, so
/// only the last world performs the real shutdown.
#[cfg(not(target_arch = "wasm32"))]
static LIVE_WORLDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Records construction of one [`GameWorld`](crate::GameWorld). Pairs with
/// [`world_dropped`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn world_created() {
    LIVE_WORLDS.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
}

/// Records destruction of one [`GameWorld`](crate::GameWorld) and shuts the
/// global calibration down only when this was the last live world.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn world_dropped() {
    let previous = LIVE_WORLDS.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    if previous <= 1 {
        shutdown();
    }
}

/// One-line human-readable summary of a calibration status, for command-line
/// tools and logs.
pub fn describe_status(status: &CalibrationStatus) -> String {
    match status {
        CalibrationStatus::Pending => "still running".to_owned(),
        CalibrationStatus::Ready(calibration) => format!(
            "saved {} (version {}, {} classes, {} threads{})",
            calibration.key.subsystem,
            calibration.key.version,
            calibration.classes.len(),
            calibration.key.rayon_threads,
            if calibration.metadata.forced {
                ", forced"
            } else {
                ""
            },
        ),
        CalibrationStatus::Deferred(reason) => {
            format!("deferred ({reason:?}); run again on an idle machine")
        }
        CalibrationStatus::Failed(error) => format!("failed: {error}"),
    }
}

pub(crate) fn begin_session_on(manager: &CalibrationManager, threads: usize) -> usize {
    manager.preload_cache(threads)
}

pub(crate) fn begin_loading_on(manager: &CalibrationManager, threads: usize) {
    manager.allow_calibration();
    manager.request_registered(threads);
}

pub(crate) fn end_loading_on(manager: &CalibrationManager) {
    manager.disallow_calibration();
}

pub(crate) fn shutdown_on(manager: &CalibrationManager) {
    manager.disallow_calibration();
    manager.flush_pending();
}

/// Storage buffers per shader stage the AVBD pair-discovery benchmark needs
/// (the downlevel default is four).
#[cfg(feature = "gpu")]
const CLEAN_MEASUREMENT_STORAGE_BUFFERS: u32 = 8;
/// Upper bound for the separate clean measurement, including a slow software
/// adapter.
#[cfg(feature = "gpu")]
const CLEAN_MEASUREMENT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

/// Runs the separate clean measurement of the physics pair-discovery
/// calibration on a fresh headless device and stores the result in the
/// calibration cache.
///
/// This is the desktop main path (`ornis calibrate` and the first-launch
/// check): it runs before the game starts, outside any game frame. With
/// `force` the measurement runs again even when a reusable result is cached
/// and ignores the foreign CPU load threshold; without it a reusable cached
/// result is returned without a single pass and a busy machine defers the
/// measurement.
///
/// # Errors
///
/// Returns a description when no adapter or device is available.
#[cfg(feature = "gpu")]
pub fn clean_measurement(force: bool) -> Result<CalibrationStatus, String> {
    let context = headless_context()?;
    Ok(ornis_physics::avbd::measure_pair_discovery(
        &context.device,
        &context.queue,
        calibration_threads(),
        force,
        CLEAN_MEASUREMENT_TIMEOUT,
    ))
}

/// First-launch desktop path: before the game window opens, checks whether
/// the cache has a reusable result for the physics pair-discovery subsystem
/// on this adapter and thread count, and runs the separate clean measurement
/// when it does not.
///
/// Returns `None` when the saved result already fits (nothing is measured),
/// `Some(Ok(status))` when a measurement ran, and `Some(Err(error))` when no
/// adapter or device is available; the game still starts and the loading
/// screen remains the fallback.
#[cfg(feature = "gpu")]
pub fn ensure_clean_measurement() -> Option<Result<CalibrationStatus, String>> {
    let threads = calibration_threads();
    let manager = global_calibration_manager();
    // Always read the cache first: a reusable result for this adapter and
    // thread count means nothing is measured at all.
    manager.preload_cache(threads);
    let adapter = match pollster::block_on(ornis_wgpu_backend::WgpuContext::adapter_identity()) {
        Ok(adapter) => adapter,
        Err(error) => return Some(Err(format!("no calibration adapter: {error}"))),
    };
    let key = ornis_physics::avbd::pair_discovery_calibration_key(adapter, threads);
    if manager.cached(&key).is_some() {
        return None;
    }
    Some(clean_measurement(false))
}

#[cfg(feature = "gpu")]
fn headless_context() -> Result<ornis_wgpu_backend::WgpuContext, String> {
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits.max_storage_buffers_per_shader_stage = CLEAN_MEASUREMENT_STORAGE_BUFFERS;
    pollster::block_on(ornis_wgpu_backend::WgpuContext::try_new_with_limits(limits))
        .map_err(|error| format!("no calibration device: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_wgpu_backend::calibration::cache::CalibrationCache;
    use ornis_wgpu_backend::calibration::{
        Calibration, CalibrationAdapter, CalibrationBenchmark, CalibrationKernel, CalibrationKey,
        CalibrationMetadata, CalibrationWork, ClassCalibration, OnlineCorrection, UnknownLoad,
    };
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    struct TempCache(PathBuf);

    impl TempCache {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            Self(std::env::temp_dir().join(format!(
                "ornis-app-calibration-test-{}-{}.json",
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

    struct CountingKernel {
        size: usize,
        runs: Arc<AtomicUsize>,
    }

    impl CalibrationKernel for CountingKernel {
        fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
            self.runs.fetch_add(1, Ordering::SeqCst);
            Ok(CalibrationWork {
                units: self.size as u64,
                items: self.size as u64,
            })
        }
        fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
            self.run_cpu()
        }
    }

    struct CountingBenchmark {
        runs: Arc<AtomicUsize>,
    }

    impl CalibrationBenchmark for CountingBenchmark {
        fn subsystem(&self) -> &'static str {
            "app-counting"
        }
        fn version(&self) -> u32 {
            1
        }
        fn classes(&self) -> &'static [&'static str] {
            &["work"]
        }
        fn sizes(&self) -> &'static [usize] {
            &[100, 200]
        }
        fn prepare(&self, _class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
            Ok(Box::new(CountingKernel {
                size,
                runs: self.runs.clone(),
            }))
        }
    }

    fn test_manager(cache: CalibrationCache) -> CalibrationManager {
        let manager = CalibrationManager::new(cache);
        manager.set_load_source(Arc::new(UnknownLoad));
        manager
    }

    fn counting() -> (Arc<CountingBenchmark>, Arc<AtomicUsize>) {
        let runs = Arc::new(AtomicUsize::new(0));
        (Arc::new(CountingBenchmark { runs: runs.clone() }), runs)
    }

    fn ready(handle: &CalibrationHandle) -> Arc<Calibration> {
        match handle.wait(Duration::from_secs(30)) {
            CalibrationStatus::Ready(calibration) => calibration,
            other => panic!("calibration did not finish: {other:?}"),
        }
    }

    fn stored_calibration(key: CalibrationKey, needs_recalibration: bool) -> Calibration {
        let metadata = CalibrationMetadata {
            needs_recalibration,
            ..CalibrationMetadata::default()
        };
        Calibration {
            key,
            classes: BTreeMap::from([("work".to_owned(), ClassCalibration::default())]),
            metadata,
        }
    }

    /// Reads the persisted `online_corrections` counter for `key` straight
    /// from the cache file, including entries marked for recalibration (which
    /// `CalibrationCache::load` filters out).
    fn saved_online_corrections(path: &std::path::Path, key: &CalibrationKey) -> Option<u32> {
        let text = std::fs::read_to_string(path).ok()?;
        let value: serde_json::Value = serde_json::from_str(&text).ok()?;
        value
            .get("calibrations")?
            .as_array()?
            .iter()
            .find_map(|item| {
                let entry: Calibration = serde_json::from_value(item.clone()).ok()?;
                (entry.key == *key).then_some(entry.metadata.online_corrections)
            })
    }

    #[test]
    fn startup_preload_lets_game_steps_use_the_saved_result_without_disk_or_passes() {
        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let adapter = CalibrationAdapter::default();
        let (benchmark, runs) = counting();
        let key = CalibrationKey::current(benchmark.as_ref(), adapter.clone(), 1);
        let saved = stored_calibration(key.clone(), false);
        temp.cache().store(&saved).expect("saved calibration");

        // Startup preloads the saved result before the first frame.
        assert_eq!(begin_session_on(&manager, 1), 1);
        assert!(
            !manager.calibration_allowed(),
            "preload never opens the window"
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0);

        // The engine registers its subsystem later; the game step (closed
        // window) uses the saved result from memory.
        let sub = manager.register(benchmark.clone(), adapter.clone());
        let handle = sub.request(1).expect("request");
        assert_eq!(
            handle.status(),
            CalibrationStatus::Ready(Arc::new(saved.clone()))
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0);

        // The disk is not touched during game steps: with the cache file
        // removed a subsystem registered after the preload still gets the
        // in-memory snapshot.
        std::fs::remove_file(&temp.0).expect("remove cache file");
        let late = manager.register(benchmark, adapter);
        let handle = late.request(1).expect("request");
        assert!(
            matches!(handle.status(), CalibrationStatus::Ready(calibration) if calibration.key == key)
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn unstable_cache_entry_is_not_used_by_game_steps() {
        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let adapter = CalibrationAdapter::default();
        let (benchmark, runs) = counting();
        let key = CalibrationKey::current(benchmark.as_ref(), adapter.clone(), 1);
        temp.cache()
            .store(&stored_calibration(key, true))
            .expect("saved calibration");

        assert_eq!(begin_session_on(&manager, 1), 0);
        let sub = manager.register(benchmark, adapter);
        let handle = sub.request(1).expect("request");
        assert_eq!(
            handle.status(),
            CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn loading_screen_measures_missing_cache_and_game_step_uses_the_result() {
        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let adapter = CalibrationAdapter::default();
        let (benchmark, runs) = counting();
        let sub = manager.register(benchmark, adapter);

        assert_eq!(begin_session_on(&manager, 1), 0);
        // A game step before any calibration window stays on CPU.
        let before = sub.request(1).expect("request");
        assert_eq!(
            before.status(),
            CalibrationStatus::Deferred(DeferredReason::OutsideWindow)
        );
        assert_eq!(runs.load(Ordering::SeqCst), 0);

        // The loading screen opens the window and requests calibration for
        // the registered subsystem.
        begin_loading_on(&manager, 1);
        assert!(manager.calibration_allowed());
        let handle = sub.request(1).expect("request");
        let calibration = ready(&handle);
        assert!(runs.load(Ordering::SeqCst) > 0);
        end_loading_on(&manager);
        assert!(!manager.calibration_allowed());

        // Game steps now use the measured choice and never measure again.
        let measured = runs.load(Ordering::SeqCst);
        let game = sub.request(1).expect("request");
        assert_eq!(game.status(), CalibrationStatus::Ready(calibration.clone()));
        assert_eq!(runs.load(Ordering::SeqCst), measured);

        // A stable result is written to the cache for the next launch.
        let stored = temp.cache().load(&calibration.key);
        if calibration.metadata.reusable() {
            assert_eq!(stored, Some(calibration.as_ref().clone()));
        } else {
            assert_eq!(stored, None);
        }
    }

    #[test]
    fn shutdown_and_manager_drop_flush_pending_corrections() {
        let correction = OnlineCorrection {
            class: "work".into(),
            workload: 100,
            on_gpu: true,
            cpu_ns: 20.0,
            gpu_ns: 10.0,
            evidence: vec![(20.0, 10.0); 3],
        };

        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let adapter = CalibrationAdapter::default();
        let (benchmark, _runs) = counting();
        let sub = manager.register(benchmark, adapter);
        manager.allow_calibration();
        let handle = sub.request(1).expect("request");
        let calibration = ready(&handle);
        manager.disallow_calibration();
        let before = std::fs::read(&temp.0).expect("cache written");
        sub.correct(&handle, &calibration, correction.clone())
            .expect("correction applied");
        assert_eq!(
            std::fs::read(&temp.0).expect("cache readable"),
            before,
            "correction stays in memory during the game"
        );
        shutdown_on(&manager);
        assert_eq!(saved_online_corrections(&temp.0, &calibration.key), Some(1));

        // Dropping the last manager handle flushes pending writes as well.
        let temp = TempCache::new();
        let manager = test_manager(temp.cache());
        let adapter = CalibrationAdapter::default();
        let (benchmark, _runs) = counting();
        let sub = manager.register(benchmark, adapter);
        manager.allow_calibration();
        let handle = sub.request(1).expect("request");
        let calibration = ready(&handle);
        manager.disallow_calibration();
        let before = std::fs::read(&temp.0).expect("cache written");
        sub.correct(&handle, &calibration, correction)
            .expect("correction applied");
        assert_eq!(std::fs::read(&temp.0).expect("cache readable"), before);
        drop(sub);
        drop(manager);
        assert_eq!(saved_online_corrections(&temp.0, &calibration.key), Some(1));
    }
}
