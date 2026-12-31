//! Shared application and deferred persistence of online corrections.

use super::{Arc, CalibratedSubsystem, Calibration, CalibrationHandle};

impl CalibrationHandle {
    /// Revision of shared online corrections.
    pub fn revision(&self) -> u32 {
        self.shared
            .revision
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// Latest shared correction without waiting. Returns None if unchanged
    /// or if another thread is updating it.
    pub fn updated(&self) -> Option<(u32, Option<Arc<Calibration>>)> {
        let latest = self.shared.latest.try_lock().ok()?;
        Some((self.revision(), latest.clone()))
    }

    /// Apply a correction to the shared in-memory calibration. Disk
    /// persistence is deferred to the next allowed window or shutdown.
    fn apply_correction(
        &self,
        base: &Calibration,
        correction: crate::calibration::OnlineCorrection,
    ) -> Option<Arc<Calibration>> {
        let mut latest = self.shared.latest.lock().unwrap_or_else(|e| e.into_inner());
        let previous = latest
            .clone()
            .or_else(|| self.completed().cloned())
            .unwrap_or_else(|| Arc::new(base.clone()));
        let mut updated = (*previous).clone();
        if !correction.apply(&mut updated) {
            return None;
        }
        let updated = Arc::new(updated);
        *latest = Some(updated.clone());
        self.shared
            .revision
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        Some(updated)
    }

    /// Mark the shared in-memory calibration for recalibration without
    /// writing the cache file.
    fn mark_needs_recalibration(&self, base: &Calibration) -> Option<Arc<Calibration>> {
        let mut latest = self.shared.latest.lock().unwrap_or_else(|e| e.into_inner());
        let previous = latest
            .clone()
            .or_else(|| self.completed().cloned())
            .unwrap_or_else(|| Arc::new(base.clone()));
        if previous.metadata.needs_recalibration {
            return None;
        }
        let mut updated = (*previous).clone();
        updated.metadata.needs_recalibration = true;
        let updated = Arc::new(updated);
        *latest = Some(updated.clone());
        self.shared
            .revision
            .fetch_add(1, std::sync::atomic::Ordering::Release);
        Some(updated)
    }
}

impl CalibratedSubsystem {
    /// Apply a correction for the handle of a completed calibration and
    /// queue its cache write for the next allowed window or shutdown.
    pub fn correct(
        &self,
        handle: &CalibrationHandle,
        base: &Calibration,
        correction: crate::calibration::OnlineCorrection,
    ) -> Option<Arc<Calibration>> {
        let updated = handle.apply_correction(base, correction.clone())?;
        self.manager.queue_correction(base.clone(), correction);
        Some(updated)
    }

    /// Mark a calibration for recalibration and queue the cache update for
    /// the next allowed window or shutdown.
    pub fn mark_needs_recalibration(
        &self,
        handle: &CalibrationHandle,
        base: &Calibration,
    ) -> Option<Arc<Calibration>> {
        let updated = handle.mark_needs_recalibration(base)?;
        self.manager.queue_mark_recalibration(base.key.clone());
        Some(updated)
    }
}
