//! Shared application and persistence of online corrections.

use super::{
    Arc, CalibratedSubsystem, Calibration, CalibrationCache, CalibrationHandle, report_cache,
};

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

    fn correct(
        &self,
        base: &Calibration,
        correction: crate::calibration::OnlineCorrection,
        cache: CalibrationCache,
    ) -> Option<Arc<Calibration>> {
        let (previous, updated) = {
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
            (previous, updated)
        };
        // Corrections are rare and limited. Save before returning so that a
        // later correction or process exit cannot lose or reorder this write.
        report_cache(cache.correct(&previous, &correction));
        Some(updated)
    }
}

impl CalibratedSubsystem {
    /// Persist a correction for the handle of a completed calibration.
    pub fn correct(
        &self,
        handle: &CalibrationHandle,
        base: &Calibration,
        correction: crate::calibration::OnlineCorrection,
    ) -> Option<Arc<Calibration>> {
        handle.correct(base, correction, self.manager.inner.cache.clone())
    }
}
