// qual:allow(srp, file_length=384) reason: "one profiler_config cache: atomic JSON read-modify-write, locking, legacy AutoProfiler interop and typed entries share one file format"
//! Persistent calibration entries in the user's profiler configuration.
//!
//! Additional entries live under the calibrations field of
//! profiler_config.json. Legacy top-level fields and unknown fields are preserved.
//! Writes are serialized across processes by a lock file and committed by an
//! atomic rename. Corrupt files are backed up before they are replaced.
//! On WebAssembly the same JSON object is stored in `localStorage` under
//! `ornis.profiler_config:<path>`; one `setItem` replaces it atomically,
//! corrupt content is copied to `<key>.corrupt`, and storage failures leave
//! the result in process memory.

use super::{Calibration, CalibrationKey};
use serde_json::{Map, Value};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

const FIELD: &str = "calibrations";
static FILE_LOCK: Mutex<()> = Mutex::new(());
#[cfg(not(target_arch = "wasm32"))]
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) struct CacheGuard {
    #[cfg(not(target_arch = "wasm32"))]
    file: Option<std::fs::File>,
    _local: MutexGuard<'static, ()>,
}

#[cfg(not(target_arch = "wasm32"))]
fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(not(target_arch = "wasm32"))]
fn unique(path: &Path, kind: &str) -> PathBuf {
    let seq = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let pid = std::process::id();
    suffixed(path, &format!(".{pid}.{stamp}.{seq}.{kind}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn process_lock(path: &Path) -> Result<std::fs::File, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(suffixed(path, ".lock"))
        .map_err(|e| e.to_string())?;
    file.lock().map_err(|e| e.to_string())?;
    Ok(file)
}

pub(crate) fn lock(path: &Path) -> Result<CacheGuard, String> {
    let local = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let file = process_lock(path)?;
        Ok(CacheGuard {
            file: Some(file),
            _local: local,
        })
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        Ok(CacheGuard { _local: local })
    }
}

impl Drop for CacheGuard {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(file) = self.file.take() {
            let _ = file.unlock();
        }
    }
}

enum ReadState {
    Object(Map<String, Value>),
    Corrupt(String),
}

fn parse(path: &Path) -> Result<ReadState, String> {
    let bytes = match read_raw(path)? {
        Some(bytes) => bytes,
        None => return Ok(ReadState::Object(Map::new())),
    };
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(Value::Object(map)) => Ok(ReadState::Object(map)),
        Ok(_) => Ok(ReadState::Corrupt("root is not a JSON object".to_owned())),
        Err(e) => Ok(ReadState::Corrupt(e.to_string())),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_raw(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {}: {e}", path.display())),
    }
}

#[cfg(target_arch = "wasm32")]
fn read_raw(path: &Path) -> Result<Option<Vec<u8>>, String> {
    web::read(path)
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::Path;

    fn storage() -> Result<web_sys::Storage, String> {
        web_sys::window()
            .ok_or_else(|| "browser window is unavailable".to_owned())?
            .local_storage()
            .map_err(|e| format!("local storage is unavailable: {e:?}"))?
            .ok_or_else(|| "local storage is unavailable".to_owned())
    }

    fn key(path: &Path) -> String {
        format!("ornis.profiler_config:{}", path.to_string_lossy())
    }

    pub(super) fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
        let storage = storage()?;
        let value = storage
            .get_item(&key(path))
            .map_err(|e| format!("cannot read local storage: {e:?}"))?;
        Ok(value.map(String::into_bytes))
    }

    pub(super) fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        storage()?
            .set_item(&key(path), text)
            .map_err(|e| format!("cannot write local storage: {e:?}"))
    }

    pub(super) fn backup(path: &Path, bytes: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        storage()?
            .set_item(&format!("{}.corrupt", key(path)), text)
            .map_err(|e| format!("local storage backup failed: {e:?}"))
    }
}

fn warn(message: std::fmt::Arguments<'_>) {
    eprintln!("ornis: {message}");
}

fn backup(path: &Path, reason: &str) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let target = unique(path, "corrupt");
        match std::fs::copy(path, &target) {
            Ok(_) => {
                warn(format_args!(
                    "invalid profiler configuration {} ({reason}); backed up to {}",
                    path.display(),
                    target.display()
                ));
                Ok(())
            }
            Err(e) => {
                let message = format!(
                    "invalid profiler configuration {} ({reason}); backup failed, refusing to write: {e}",
                    path.display()
                );
                warn(format_args!("{message}"));
                Err(message)
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let message = format!(
            "invalid profiler configuration {} ({reason}); backup failed, refusing to write",
            path.display()
        );
        let bytes = match read_raw(path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => return Ok(()),
            Err(e) => {
                warn(format_args!("{message}: {e}"));
                return Err(message);
            }
        };
        match web::backup(path, &bytes) {
            Ok(()) => {
                warn(format_args!(
                    "invalid profiler configuration {} ({reason}); backed up in local storage",
                    path.display()
                ));
                Ok(())
            }
            Err(e) => {
                warn(format_args!("{message}: {e}"));
                Err(message)
            }
        }
    }
}

/// Read for a write transaction. Corrupt content is preserved in a backup.
pub(crate) fn read_for_write(path: &Path) -> Result<Map<String, Value>, String> {
    match parse(path)? {
        ReadState::Object(map) => Ok(map),
        ReadState::Corrupt(reason) => {
            backup(path, &reason)?;
            Ok(Map::new())
        }
    }
}

pub(crate) fn write_object(path: &Path, object: &Map<String, Value>) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(object).map_err(|e| e.to_string())?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp = unique(path, "tmp");
        let result = (|| {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)
                .map_err(|e| e.to_string())?;
            file.write_all(&json).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, path).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }
    #[cfg(target_arch = "wasm32")]
    {
        // A single localStorage setItem replaces the value atomically.
        web::write(path, &json)
    }
}

fn raw_entries(object: &Map<String, Value>) -> Result<Vec<Value>, String> {
    match object.get(FIELD) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => Ok(items.clone()),
        Some(_) => Err("calibrations field is not an array".to_owned()),
    }
}

fn decode(item: &Value, index: usize) -> Option<Calibration> {
    match serde_json::from_value::<Calibration>(item.clone()) {
        Ok(entry) => Some(entry),
        Err(e) => {
            warn(format_args!(
                "unreadable calibration entry {index}; preserving it: {e}"
            ));
            None
        }
    }
}

fn entries(object: &Map<String, Value>) -> Vec<Calibration> {
    match raw_entries(object) {
        Ok(items) => items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| decode(item, i))
            .collect(),
        Err(e) => {
            warn(format_args!("{e}"));
            Vec::new()
        }
    }
}

fn remove_matching(items: &mut Vec<Value>, remove: impl Fn(&Calibration) -> bool) {
    let mut index = 0;
    items.retain(|item| {
        let keep = decode(item, index).is_none_or(|entry| !remove(&entry));
        index += 1;
        keep
    });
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
    /// On WebAssembly the path is only a stable `localStorage` key.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn user() -> Self {
        Self::new(crate::AutoProfiler::user_config_path())
    }

    /// Browser storage entry used for the user calibration cache.
    #[cfg(target_arch = "wasm32")]
    pub fn user() -> Self {
        Self::new("profiler_config.json")
    }

    /// Path of this cache.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Load only an exact key match. Missing or corrupt data are cache misses.
    /// Results marked for recalibration are misses until the retry limit is
    /// reached; after that their median-based decision is reused.
    pub fn load(&self, key: &CalibrationKey) -> Option<Calibration> {
        self.read(key).filter(|entry| entry.metadata.reusable())
    }

    /// Read an exact key match, including results awaiting recalibration.
    pub(super) fn read(&self, key: &CalibrationKey) -> Option<Calibration> {
        let object = self.read_object()?;
        entries(&object).into_iter().find(|entry| &entry.key == key)
    }

    /// All reusable entries stored in the cache, read in one transaction.
    /// Entries awaiting recalibration are skipped; missing, unreadable or
    /// corrupt data yield an empty list.
    pub fn load_reusable(&self) -> Vec<Calibration> {
        let Some(object) = self.read_object() else {
            return Vec::new();
        };
        entries(&object)
            .into_iter()
            .filter(|entry| entry.metadata.reusable())
            .collect()
    }

    fn read_object(&self) -> Option<Map<String, Value>> {
        let _guard = FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        match parse(&self.path) {
            Ok(ReadState::Object(map)) => Some(map),
            Ok(ReadState::Corrupt(reason)) => {
                warn(format_args!(
                    "invalid profiler configuration {}: {reason}",
                    self.path.display()
                ));
                None
            }
            Err(e) => {
                warn(format_args!("{e}"));
                None
            }
        }
    }

    fn update(
        &self,
        change: impl FnOnce(&mut Vec<Value>) -> Result<(), String>,
    ) -> Result<(), String> {
        let _guard = lock(&self.path)?;
        let mut object = read_for_write(&self.path)?;
        let mut all = match raw_entries(&object) {
            Ok(all) => all,
            Err(e) => {
                backup(&self.path, &e)?;
                Vec::new()
            }
        };
        change(&mut all)?;
        object.insert(FIELD.to_owned(), Value::Array(all));
        write_object(&self.path, &object)
    }

    /// Store a calibration, replacing the entry with the same key and
    /// removing entries of older versions of the same subsystem.
    /// An unstable result is stored with a recalibration mark and is reused
    /// by the next load only after the retry limit is reached.
    pub fn store(&self, calibration: &Calibration) -> Result<(), String> {
        let value = serde_json::to_value(calibration).map_err(|e| e.to_string())?;
        self.update(|all| {
            remove_matching(all, |entry| {
                entry.key == calibration.key
                    || (entry.key.subsystem == calibration.key.subsystem
                        && entry.key.version != calibration.key.version)
            });
            all.push(value);
            Ok(())
        })
    }

    /// Apply an online correction to the exact cached entry in one
    /// interprocess transaction. If the entry is missing, store the corrected
    /// in-memory calibration.
    pub fn correct(
        &self,
        base: &Calibration,
        correction: &super::OnlineCorrection,
    ) -> Result<(), String> {
        self.update(|all| {
            for item in all.iter_mut() {
                if let Some(mut entry) = serde_json::from_value::<Calibration>(item.clone()).ok()
                    && entry.key == base.key
                {
                    correction.apply(&mut entry);
                    *item = serde_json::to_value(entry).map_err(|e| e.to_string())?;
                    return Ok(());
                }
            }
            let mut entry = base.clone();
            correction.apply(&mut entry);
            all.push(serde_json::to_value(entry).map_err(|e| e.to_string())?);
            Ok(())
        })
    }

    /// Mark an exact cached result for recalibration without deleting it.
    pub fn mark_for_recalibration(&self, key: &CalibrationKey) -> Result<(), String> {
        self.update(|all| {
            for item in all.iter_mut() {
                if let Some(mut entry) = serde_json::from_value::<Calibration>(item.clone()).ok()
                    && &entry.key == key
                {
                    entry.metadata.needs_recalibration = true;
                    *item = serde_json::to_value(entry).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        })
    }

    /// Remove the entry for an exact key.
    // qual:api - public calibration API: hosts drive the window, load gate and stepped jobs
    pub fn invalidate(&self, key: &CalibrationKey) -> Result<(), String> {
        self.update(|all| {
            remove_matching(all, |entry| &entry.key == key);
            Ok(())
        })
    }
}
