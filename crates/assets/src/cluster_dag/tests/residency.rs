//! Residency streaming: payload accounting, widened demand, and the
//! budget tracker (#385).

use std::collections::BTreeSet;

use super::*;

/// Pixels of error a cut may show in these tests.
const THRESHOLD: f32 = 1.0;

/// The sphere DAG of the residency tests.
fn sphere_dag() -> ClusterDag {
    let (positions, indices) = cube_faces(16, &FACES);
    ClusterDag::build(&positions, &indices)
}

/// The view from `distance` along [`DIRECTION`] at the tests' scale.
fn view_at(distance: f32) -> DagView {
    DagView {
        eye: DIRECTION.map(|lane| lane * distance),
        pixels_per_unit: PIXELS,
        threshold: THRESHOLD,
    }
}

/// Payload bytes of `clusters` under `dag`.
fn bytes_of(dag: &ClusterDag, clusters: &[u32]) -> u64 {
    clusters
        .iter()
        .map(|&cluster| payload_bytes(dag, cluster))
        .sum()
}

#[test]
fn payload_bytes_sum_to_the_total() {
    let dag = sphere_dag();
    assert!(!dag.clusters().meshlets.is_empty(), "the DAG has clusters");
    let total = total_payload_bytes(&dag);
    assert!(total > 0, "the payload is not empty");
    let summed = bytes_of(
        &dag,
        &(0..dag.clusters().meshlets.len() as u32).collect::<Vec<_>>(),
    );
    assert_eq!(summed, total, "per-cluster payloads sum to the total");
    for (cluster, meshlet) in dag.clusters().meshlets.iter().enumerate() {
        let cluster = cluster as u32;
        assert_eq!(
            payload_bytes(&dag, cluster),
            u64::from(meshlet.triangle_count) * 12,
            "cluster {cluster}: three u32 indices per triangle"
        );
    }
    assert_eq!(
        payload_bytes(&dag, u32::MAX),
        0,
        "outside the DAG: no payload"
    );
}

#[test]
fn demand_covers_every_view_cut() {
    let dag = sphere_dag();
    for &distance in &DISTANCES {
        let view = view_at(distance);
        let cut: BTreeSet<u32> = dag.select(&view).into_iter().collect();
        let demanded: Vec<u32> = demand(&dag, &[view]);
        assert!(
            !demanded.is_empty(),
            "distance {distance}: demand is not empty"
        );
        let unique: BTreeSet<u32> = demanded.iter().copied().collect();
        assert_eq!(
            unique.len(),
            demanded.len(),
            "distance {distance}: deduplicated"
        );
        assert!(
            cut.is_subset(&unique),
            "distance {distance}: the cut's {} clusters are all demanded",
            cut.len()
        );
    }
    assert!(demand(&dag, &[]).is_empty(), "no views, no demand");
}

#[test]
fn tracker_loads_demand_and_stays_put() {
    let dag = sphere_dag();
    let demanded = demand(&dag, &[view_at(DISTANCES[2])]);
    let mut tracker = ResidencyTracker::new(total_payload_bytes(&dag));
    let plan = tracker.update(&dag, &demanded);
    assert_eq!(plan.load, demanded, "everything demanded loads");
    assert!(
        plan.evict.is_empty() && plan.unmet.is_empty(),
        "nothing evicted or unmet"
    );
    assert_eq!(tracker.resident_bytes(), bytes_of(&dag, &demanded));
    assert!(
        demanded.iter().all(|&c| tracker.is_resident(c)),
        "demanded are resident"
    );
    let again = tracker.update(&dag, &demanded);
    assert_eq!(
        again,
        ResidencyPlan::default(),
        "the same demand again changes nothing"
    );
}

#[test]
fn tracker_evicts_the_least_recently_demanded() {
    let dag = sphere_dag();
    let (a, b) = (0, 1);
    let c = (0..dag.clusters().meshlets.len() as u32)
        .find(|&cluster| {
            cluster != a && cluster != b && payload_bytes(&dag, cluster) <= payload_bytes(&dag, b)
        })
        .expect("a third cluster no larger than b");
    let budget = payload_bytes(&dag, a) + payload_bytes(&dag, b);
    let mut tracker = ResidencyTracker::new(budget);
    let plan = tracker.update(&dag, &[a, b]);
    assert_eq!(plan.load, vec![a, b], "both load under the budget");
    let touch = tracker.update(&dag, &[a]);
    assert_eq!(
        touch,
        ResidencyPlan::default(),
        "touching a alone changes nothing"
    );
    let plan = tracker.update(&dag, &[c]);
    assert_eq!(plan.evict, vec![b], "b was demanded least recently");
    assert_eq!(plan.load, vec![c], "c takes b's place");
    assert!(plan.unmet.is_empty(), "c fits");
    assert!(
        tracker.is_resident(a) && tracker.is_resident(c),
        "a and c stay resident"
    );
    assert!(!tracker.is_resident(b), "b is gone");
    assert!(tracker.resident_bytes() <= budget, "within budget");
}

#[test]
fn tracker_reports_unmet_over_budget() {
    let dag = sphere_dag();
    let biggest = (0..dag.clusters().meshlets.len() as u32)
        .max_by_key(|&cluster| payload_bytes(&dag, cluster))
        .expect("the DAG has clusters");
    let mut tracker = ResidencyTracker::new(payload_bytes(&dag, biggest) - 1);
    let plan = tracker.update(&dag, &[biggest]);
    assert_eq!(
        plan.unmet,
        vec![biggest],
        "the largest cluster alone busts the budget"
    );
    assert!(
        plan.load.is_empty() && plan.evict.is_empty(),
        "nothing loaded or evicted"
    );
    assert_eq!(tracker.resident_bytes(), 0, "nothing resident");

    let demanded = demand(&dag, &[view_at(DISTANCES[1])]);
    let mut starved = ResidencyTracker::new(0);
    let plan = starved.update(&dag, &demanded);
    let unmet: BTreeSet<u32> = plan.unmet.iter().copied().collect();
    let wanted: BTreeSet<u32> = demanded.iter().copied().collect();
    assert_eq!(unmet, wanted, "a zero budget meets none of the demand");
    assert!(plan.load.is_empty(), "and loads nothing");
}

#[test]
fn tracker_follows_a_shifting_demand() {
    let dag = sphere_dag();
    let near = demand(&dag, &[view_at(DISTANCES[1])]);
    let far = demand(&dag, &[view_at(DISTANCES[6])]);
    let budget = bytes_of(&dag, &near).max(bytes_of(&dag, &far));
    let mut tracker = ResidencyTracker::new(budget);
    let first = tracker.update(&dag, &near);
    assert!(
        first.unmet.is_empty(),
        "the near demand fits: {:?}",
        first.unmet
    );
    let second = tracker.update(&dag, &far);
    assert!(
        second.unmet.is_empty(),
        "the far demand fits after evictions: {:?}",
        second.unmet
    );
    assert!(
        far.iter().all(|&c| tracker.is_resident(c)),
        "the far demand is resident"
    );
    assert!(
        tracker.resident_bytes() <= budget,
        "within budget throughout"
    );
}

#[test]
fn memory_source_serves_word_ranges() {
    let source = PayloadSource::memory(vec![10, 11, 12, 13]);
    assert_eq!(source.word_count(), 4);
    assert_eq!(source.words(1, 2).as_deref(), Some(&[11, 12][..]));
    assert_eq!(source.words(4, 0), Some(Vec::new()));
    assert_eq!(source.words(3, 2), None, "past the end");
    assert_eq!(source.words(usize::MAX, 1), None, "the range overflows");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn file_source_round_trips_word_ranges() {
    let words: Vec<u32> = (0..100).map(|i| i * 7 + 1).collect();
    let file_name = format!("ornis-payload-{}-roundtrip.bin", std::process::id());
    let path = std::env::temp_dir().join(file_name);
    let _ = std::fs::remove_file(&path);
    PayloadSource::write_file(&path, &words).expect("the stream file writes");
    let source = PayloadSource::open_file(&path).expect("the stream file opens");
    assert_eq!(source.word_count(), words.len());
    assert_eq!(source.words(10, 5).as_deref(), Some(&words[10..15]));
    assert_eq!(source.words(99, 1).as_deref(), Some(&words[99..100]));
    assert_eq!(source.words(100, 1), None, "past the end");
    assert_eq!(source.words(0, 101), None, "past the end");
    let _ = std::fs::remove_file(&path);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn file_source_rejects_a_foreign_file() {
    let path = std::env::temp_dir().join(format!(
        "ornis-payload-{}-foreign.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let foreign = [1u8, 2, 3, 4, 5, 6];
    std::fs::write(&path, foreign).expect("the foreign file writes");
    let rejected = PayloadSource::open_file(&path);
    assert_eq!(
        rejected.unwrap_err().kind(),
        std::io::ErrorKind::InvalidData,
        "no header of ours: foreign"
    );
    assert_eq!(
        std::fs::read(&path).expect("the foreign file reads"),
        foreign,
        "and is left untouched"
    );
    let _ = std::fs::remove_file(&path);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn file_source_rejects_a_corrupt_payload() {
    let words: Vec<u32> = (0..8).collect();
    let path = std::env::temp_dir().join(format!(
        "ornis-payload-{}-corrupt.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    PayloadSource::write_file(&path, &words).expect("the stream file writes");
    let mut bytes = std::fs::read(&path).expect("the stream file reads");
    let last = bytes.len() - 1;
    bytes[last] = bytes[last].wrapping_add(1);
    std::fs::write(&path, &bytes).expect("the corruption writes");
    let rejected = PayloadSource::open_file(&path);
    assert_eq!(
        rejected.unwrap_err().kind(),
        std::io::ErrorKind::Unsupported,
        "our header, wrong checksum: rewrite it"
    );
    let _ = std::fs::remove_file(&path);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn file_source_rejects_a_resized_stream() {
    use std::io::Write;
    let words = vec![1, 2, 3];
    let path = std::env::temp_dir().join(format!(
        "ornis-payload-{}-resized.bin",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    PayloadSource::write_file(&path, &words).expect("the stream file writes");
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .expect("the stream file reopens");
    file.write_all(&[0]).expect("the extra byte writes");
    drop(file);
    let rejected = PayloadSource::open_file(&path);
    assert_eq!(
        rejected.unwrap_err().kind(),
        std::io::ErrorKind::Unsupported,
        "the header counts a size the file no longer has"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn tracker_ignores_demand_outside_the_dag() {
    let dag = sphere_dag();
    let mut tracker = ResidencyTracker::new(total_payload_bytes(&dag));
    let plan = tracker.update(&dag, &[u32::MAX, 0, 0]);
    assert_eq!(plan.load, vec![0], "only the valid cluster loads, once");
    assert!(plan.unmet.is_empty(), "nothing unmet");
}
