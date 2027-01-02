//! Separate clean measurement of pair discovery on a fresh device.
//!
//! The desktop main path measures before the game starts: `ornis calibrate`
//! or the first-launch check creates a headless device, registers the
//! pair-discovery benchmark, opens the calibration window only for this
//! measurement and stores the result in the shared calibration cache. Game
//! frames never run this code; they read the cached result.

use std::sync::Arc;
use std::time::Duration;

use glam::Vec3;
use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_wgpu_backend::calibration::{CalibrationAdapter, CalibrationKey, CalibrationStatus};

use super::calibration::{PAIR_DISCOVERY_CALIBRATION_VERSION, PAIR_DISCOVERY_SUBSYSTEM};
use crate::AvbdEngine;

/// Smallest solver capacity; the benchmark creates its own solver per
/// workload size from the same device and queue.
const BASE_CAPACITY: usize = 1;

/// Calibration key of pair discovery for `adapter` and `threads`, for hosts
/// that check the cache before creating a device or the benchmark.
pub fn pair_discovery_calibration_key(
    adapter: CalibrationAdapter,
    threads: usize,
) -> CalibrationKey {
    CalibrationKey::for_subsystem(
        PAIR_DISCOVERY_SUBSYSTEM,
        PAIR_DISCOVERY_CALIBRATION_VERSION,
        adapter,
        threads,
    )
}

/// Measures pair discovery on `device`/`queue` for `threads` outside any
/// game frame, stores a reusable result in the calibration cache and returns
/// the final status.
///
/// With `force` the measurement runs again even when a reusable result is
/// cached and ignores the foreign CPU load threshold. Without it a reusable
/// cached result is returned without a single calibration pass, and a busy
/// machine defers the measurement with [`CalibrationStatus::Deferred`].
pub fn measure_pair_discovery(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    threads: usize,
    force: bool,
    timeout: Duration,
) -> CalibrationStatus {
    let threads = threads.max(1);
    let solver = match GpuPairDiscovery::new(
        Arc::new(device.clone()),
        Arc::new(queue.clone()),
        BASE_CAPACITY,
        BASE_CAPACITY,
    ) {
        Ok(solver) => Arc::new(solver),
        Err(error) => return CalibrationStatus::Failed(error.to_string()),
    };
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    engine.set_adaptive_gpu_pair_discovery(solver);
    let Some(subsystem) = engine.gpu_pair_state.adaptive.calibration.as_ref() else {
        return CalibrationStatus::Failed(
            "pair discovery calibration was not registered".to_owned(),
        );
    };
    let manager = super::calibration_manager();
    manager.allow_calibration();
    let handle = if force {
        Some(subsystem.recalibrate_forced(threads))
    } else {
        subsystem.request(threads)
    };
    let Some(handle) = handle else {
        manager.disallow_calibration();
        return CalibrationStatus::Failed("calibration registry is busy".to_owned());
    };
    let status = handle.wait(timeout);
    manager.disallow_calibration();
    manager.flush_pending();
    status
}
