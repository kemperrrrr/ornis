//! Host-side calibration window for loading screens.
//!
//! Calibration measurements run only while the application shows a loading
//! screen (or another explicitly allowed idle state). When gameplay starts
//! the window closes and the cached result is used; online corrections made
//! during gameplay are written to disk at the next loading screen or at
//! shutdown.

#![cfg(all(feature = "gpu", not(target_arch = "wasm32")))]

pub use ornis_wgpu_backend::calibration::{
    CalibrationHandle, CalibrationStatus, DeferredReason, global_calibration_manager,
};

/// Opens the calibration window while a loading screen is shown and flushes
/// corrections queued during the previous gameplay session.
pub fn begin_loading() {
    global_calibration_manager().allow_calibration();
}

/// Closes the calibration window when gameplay starts. No calibration pass
/// runs during game frames.
pub fn end_loading() {
    global_calibration_manager().disallow_calibration();
}

/// Flushes queued calibration corrections at shutdown.
pub fn shutdown() {
    global_calibration_manager().flush_pending();
}
