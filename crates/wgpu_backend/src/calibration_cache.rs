//! Persistent calibration entries in the user's profiler configuration.
//!
//! Additional entries live under the `calibrations` field of
//! profiler_config.json. Legacy top-level fields and unknown fields are preserved.

use super::{Calibration, CalibrationKey};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

const FIELD: &str = "calibrations";
static FILE_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn lock() -> MutexGuard<'static, ()> {
    FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn read_object(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| match v {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

pub(crate) fn write_object(path: &Path, object: &Map<String, Value>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_vec_pretty(object).map_err(|e| e.to_string())?;
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

fn entries(object: &Map<String, Value>) -> Vec<Calibration> {
    object
        .get(FIELD)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| serde_json::from_value(item.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Calibration cache backed by one JSON configuration file.
#[derive(Clone, Debug)]
pub struct CalibrationCache {
    path: PathBuf,
}

impl CalibrationCache {
    /// Use a specific file, for example an isolated test configuration.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Use the same user configuration file as [crate::AutoProfiler].
    pub fn user() -> Self {
        Self::new(crate::AutoProfiler::user_config_path())
    }

    /// Path of this cache.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Load only an exact key match. Missing or corrupt data is a cache miss.
    pub fn load(&self, key: &CalibrationKey) -> Option<Calibration> {
        let _guard = lock();
        entries(&read_object(&self.path))
            .into_iter()
            .find(|entry| &entry.key == key)
    }

    /// Store a calibration, replacing the entry with the same key and
    /// removing entries of older versions of the same subsystem.
    pub fn store(&self, calibration: &Calibration) -> Result<(), String> {
        let _guard = lock();
        let mut object = read_object(&self.path);
        let mut all = entries(&object);
        all.retain(|entry| {
            entry.key != calibration.key
                && (entry.key.subsystem != calibration.key.subsystem
                    || entry.key.version == calibration.key.version)
        });
        all.push(calibration.clone());
        let value = serde_json::to_value(all).map_err(|e| e.to_string())?;
        object.insert(FIELD.to_owned(), value);
        write_object(&self.path, &object)
    }

    /// Remove the entry for an exact key.
    pub fn invalidate(&self, key: &CalibrationKey) -> Result<(), String> {
        let _guard = lock();
        let mut object = read_object(&self.path);
        let mut all = entries(&object);
        all.retain(|entry| &entry.key != key);
        let value = serde_json::to_value(all).map_err(|e| e.to_string())?;
        object.insert(FIELD.to_owned(), value);
        write_object(&self.path, &object)
    }
}
