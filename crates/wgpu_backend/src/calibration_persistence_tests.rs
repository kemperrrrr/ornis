use super::*;
use std::path::{Path, PathBuf};

pub(super) fn related(path: &Path) -> Vec<PathBuf> {
    let prefix = format!("{}.", path.file_name().unwrap().to_string_lossy());
    let mut files: Vec<PathBuf> = std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&prefix)
        })
        .collect();
    files.sort();
    files
}

fn backups(path: &Path) -> Vec<PathBuf> {
    related(path)
        .into_iter()
        .filter(|p| p.to_string_lossy().ends_with(".corrupt"))
        .collect()
}

#[test]
fn corrupt_file_with_legacy_fields_is_backed_up() {
    let temp = TempCache::new();
    let broken = r#"{"gpu_threshold":123,"gpu_dispatch_ns":1.0,"cpu_dispatch_ns":2.0,"calibrated_at":"legacy","unknown":true"#;
    std::fs::write(&temp.0, broken).unwrap();
    let cache = temp.cache();
    let cal = calibration();
    assert_eq!(cache.load(&cal.key), None);
    assert_eq!(std::fs::read_to_string(&temp.0).unwrap(), broken);

    cache.store(&cal).unwrap();
    let saved = backups(&temp.0);
    assert_eq!(saved.len(), 1);
    assert_eq!(std::fs::read_to_string(&saved[0]).unwrap(), broken);
    assert_eq!(cache.load(&cal.key), Some(cal.clone()));

    // A valid object with legacy fields keeps those fields and any unreadable
    // calibration entries.
    let mut json: serde_json::Value = serde_json::from_str(&format!("{broken}}}")).unwrap();
    json["calibrations"] = serde_json::json!([{"future_format": 1}]);
    std::fs::write(&temp.0, serde_json::to_vec(&json).unwrap()).unwrap();
    cache.store(&cal).unwrap();
    let result: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&temp.0).unwrap()).unwrap();
    assert_eq!(result["gpu_threshold"], 123);
    assert_eq!(result["unknown"], true);
    assert_eq!(result["calibrations"][0]["future_format"], 1);
    assert_eq!(cache.load(&cal.key), Some(cal.clone()));

    // A malformed calibrations field is also backed up, while legacy fields
    // remain in the active file.
    json["calibrations"] = serde_json::json!("broken");
    let malformed = serde_json::to_vec(&json).unwrap();
    std::fs::write(&temp.0, &malformed).unwrap();
    cache.store(&cal).unwrap();
    assert_eq!(backups(&temp.0).len(), 2);
    assert!(
        backups(&temp.0)
            .iter()
            .any(|p| std::fs::read(p).unwrap() == malformed)
    );
    let result: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&temp.0).unwrap()).unwrap();
    assert_eq!(result["gpu_threshold"], 123);

    let mut other = cal.key.clone();
    other.build_profile = "debug;opt-level=0".into();
    assert_eq!(cache.load(&other), None);
}

const CHILD_PATH: &str = "ORNIS_TEST_CALIBRATION_CHILD_PATH";
const CHILD_ID: &str = "ORNIS_TEST_CALIBRATION_CHILD_ID";

fn write_distinct(path: &Path, writer: usize) {
    let cache = cache::CalibrationCache::new(path);
    for i in 0..4 {
        let mut cal = calibration();
        cal.key.subsystem = format!("writer-{writer}-{i}");
        cache.store(&cal).unwrap();
        let bytes = std::fs::read(path).unwrap();
        serde_json::from_slice::<serde_json::Value>(&bytes).unwrap();
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn concurrent_calibration_cache_child() {
    let Some(path) = std::env::var_os(CHILD_PATH) else {
        return;
    };
    let id: usize = std::env::var(CHILD_ID).unwrap().parse().unwrap();
    write_distinct(Path::new(&path), id);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn concurrent_threads_and_processes_preserve_all_cache_entries() {
    let temp = TempCache::new();
    std::fs::write(&temp.0, r#"{"gpu_threshold":321,"unknown":"legacy"}"#).unwrap();
    let mut children = Vec::new();
    for id in [10, 11] {
        children.push(
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["concurrent_calibration_cache_child", "--test-threads=1"])
                .env(CHILD_PATH, &temp.0)
                .env(CHILD_ID, id.to_string())
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap(),
        );
    }
    let threads: Vec<_> = [0, 1]
        .into_iter()
        .map(|id| {
            let path = temp.0.clone();
            std::thread::spawn(move || write_distinct(&path, id))
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let cache = temp.cache();
    for writer in [0, 1, 10, 11] {
        for i in 0..4 {
            let mut k = key();
            k.subsystem = format!("writer-{writer}-{i}");
            assert!(cache.load(&k).is_some(), "{}", k.subsystem);
        }
    }
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&temp.0).unwrap()).unwrap();
    assert_eq!(json["calibrations"].as_array().unwrap().len(), 16);
    assert_eq!(json["gpu_threshold"], 321);
    assert_eq!(json["unknown"], "legacy");
    assert!(
        related(&temp.0)
            .iter()
            .all(|p| !p.to_string_lossy().ends_with(".tmp"))
    );
}

fn measured(workload: u64, cpu: &[f64], gpu: &[f64]) -> CalibrationSample {
    CalibrationSample {
        size: workload as usize,
        workload,
        items: workload,
        cpu_ns: stats::median(cpu),
        gpu_ns: stats::median(gpu),
        spread: Some(CalibrationSpread::from_timings(cpu, gpu)),
    }
}

fn rotated<T: Copy>(values: &[T], shift: usize) -> Vec<T> {
    (0..values.len())
        .map(|i| values[(i + shift) % values.len()])
        .collect()
}

#[test]
fn noisy_ties_keep_the_same_conservative_path() {
    let cpu = [3.68, 3.31, 4.25, 3.90, 3.50];
    let ratios = [
        [0.98, 1.01, 1.02, 0.99, 1.00],
        [1.02, 0.98, 1.00, 1.01, 0.99],
        [0.99, 1.00, 1.02, 0.98, 1.01],
    ];
    for gpu in ratios {
        for shift in 0..cpu.len() {
            let c = rotated(&cpu, shift);
            let g: Vec<f64> = c.iter().zip(gpu).map(|(c, r)| c / r).collect();
            let tie = measured(8_000, &c, &g);
            assert_eq!(tie.winner(), CalibrationWinner::Tie, "{tie:?}");

            let mut cal = calibration();
            cal.classes.insert(
                "work".into(),
                ClassCalibration::from_samples(vec![measured(1_000, &c, &c), tie]),
            );
            let mut selector = CalibratedSelector::default();
            for workload in [1_000, 8_000, 64_000] {
                assert_eq!(
                    select(&mut selector, Some(&cal), workload, 1),
                    CalibratedChoice::CpuOnly
                );
            }
        }
    }
}

#[test]
fn significant_differences_survive_single_outliers() {
    for shift in 0..5 {
        let cpu = rotated(&[10.0, 10.2, 9.8, 30.0, 10.1], shift);
        let fast = rotated(&[4.0, 4.1, 3.9, 12.0, 4.2], shift);
        let s = measured(8_000, &cpu, &fast);
        assert_eq!(s.winner(), CalibrationWinner::Gpu, "{s:?}");
        let reverse = measured(8_000, &fast, &cpu);
        assert_eq!(reverse.winner(), CalibrationWinner::Cpu, "{reverse:?}");
    }
}

#[test]
fn unstable_calibration_is_not_reused_from_cache() {
    let temp = TempCache::new();
    let cache = temp.cache();
    let noisy = measured(
        8_000,
        &[1.0, 5.0, 10.0, 20.0, 30.0],
        &[2.0, 12.0, 3.0, 30.0, 8.0],
    );
    assert!(noisy.is_unstable(), "{noisy:?}");
    let mut cal = calibration();
    cal.classes
        .insert("work".into(), ClassCalibration::from_samples(vec![noisy]));
    cal.metadata.needs_recalibration = true;
    cache.store(&cal).unwrap();
    assert_eq!(cache.load(&cal.key), None);

    let stable = calibration();
    cache.store(&stable).unwrap();
    assert_eq!(cache.load(&stable.key), Some(stable.clone()));
    cache.mark_for_recalibration(&stable.key).unwrap();
    assert_eq!(cache.load(&stable.key), None);
}
