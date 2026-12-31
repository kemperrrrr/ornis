//! Process-local fallback for calibration results that could not be written.

use super::{Calibration, CalibrationCache, CalibrationKey};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

type FallbackMap = HashMap<(PathBuf, CalibrationKey), Calibration>;
static FALLBACK: Mutex<Option<FallbackMap>> = Mutex::new(None);

fn map() -> MutexGuard<'static, Option<FallbackMap>> {
    FALLBACK.lock().unwrap_or_else(|e| e.into_inner())
}

fn id(cache: &CalibrationCache, key: &CalibrationKey) -> (PathBuf, CalibrationKey) {
    (cache.path().to_path_buf(), key.clone())
}

pub(super) fn read(cache: &CalibrationCache, key: &CalibrationKey) -> Option<Calibration> {
    peek(cache, key).or_else(|| cache.read(key))
}

/// Process-local fallback entry for `key`, without touching the cache file.
pub(super) fn peek(cache: &CalibrationCache, key: &CalibrationKey) -> Option<Calibration> {
    map().as_ref().and_then(|m| m.get(&id(cache, key)).cloned())
}

pub(super) fn store(cache: &CalibrationCache, calibration: &Calibration) {
    let result = cache.store(calibration);
    let key = id(cache, &calibration.key);
    {
        let mut guard = map();
        let entries = guard.get_or_insert_with(HashMap::new);
        if result.is_err() {
            entries.insert(key, calibration.clone());
        } else {
            entries.remove(&key);
        }
    }
    super::report_cache(result);
}

pub(super) fn correct(
    cache: &CalibrationCache,
    base: &Calibration,
    correction: &crate::calibration::OnlineCorrection,
) -> Result<(), String> {
    let key = id(cache, &base.key);
    let mut guard = map();
    if let Some(entry) = guard.as_mut().and_then(|m| m.get_mut(&key)) {
        correction.apply(entry);
        return Ok(());
    }
    let result = cache.correct(base, correction);
    if result.is_err() {
        let mut entry = base.clone();
        correction.apply(&mut entry);
        guard.get_or_insert_with(HashMap::new).insert(key, entry);
    }
    result
}
