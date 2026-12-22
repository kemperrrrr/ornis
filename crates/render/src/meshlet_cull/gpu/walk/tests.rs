use std::mem::{offset_of, size_of};

use ornis_gpu_meshlet_cull::walk as kernel;

use super::super::{WORD_BYTES, WORKGROUP};
use super::PairSink;
use super::plan::{ENTRY_WORDS, WalkParams, walk_plan, walk_records};

/// A region of the gate's size.
const REGION: u32 = 100;
/// The widest depth of a small hierarchy.
const WIDEST: u32 = 20;
/// Nodes per depth of that hierarchy: one root, then wider.
const WIDTHS: [u32; 3] = [1, 8, WIDEST];
/// Its clusters.
const CLUSTERS: u32 = 141;
/// The word of its seed count in the tree.
const SEEDS_AT: u32 = 77;
/// That word and the hierarchy's words: the tree, the seeds, the nodes.
const HIERARCHY: (u32, u32) = (SEEDS_AT, 400);
/// A device's workgroup limit per dimension.
const LIMIT: u32 = 65_535;
/// A device's storage binding limit (128 MiB).
const MAX_BYTES: u64 = 128 << 20;

/// Byte offset of `u32` field `index`.
const fn field(index: usize) -> usize {
    index * size_of::<u32>()
}

#[test]
fn the_record_matches_the_kernel_layout() {
    assert_eq!(size_of::<WalkParams>(), field(kernel::CAP_FIELD + 1));
    assert_eq!(offset_of!(WalkParams, row), field(kernel::ROW_FIELD));
    assert_eq!(offset_of!(WalkParams, room), field(kernel::ROOM_FIELD));
    assert_eq!(offset_of!(WalkParams, depth), field(kernel::DEPTH_FIELD));
    assert_eq!(offset_of!(WalkParams, passes), field(kernel::PASSES_FIELD));
    assert_eq!(
        offset_of!(WalkParams, pairs_at),
        field(kernel::PAIRS_AT_FIELD)
    );
    assert_eq!(
        offset_of!(WalkParams, seeds_at),
        field(kernel::SEEDS_AT_FIELD)
    );
    assert_eq!(
        offset_of!(WalkParams, pair_room),
        field(kernel::PAIR_ROOM_FIELD)
    );
    assert_eq!(offset_of!(WalkParams, cap), field(kernel::CAP_FIELD));
    assert_eq!(ENTRY_WORDS, kernel::ENTRY_WORDS);
}

#[test]
fn the_walk_buffer_holds_the_hierarchy_the_pairs_and_two_regions() {
    let plan = walk_plan(
        REGION,
        (&WIDTHS, CLUSTERS, HIERARCHY),
        (LIMIT, LIMIT),
        MAX_BYTES,
    )
    .expect("the walk fits");
    let record = plan.record;
    assert_eq!(record.room, REGION * WIDEST, "a region per widest depth");
    assert_eq!(record.pair_room, REGION * CLUSTERS, "a pair per cluster");
    assert_eq!(record.pairs_at, HIERARCHY.1, "the pairs past the hierarchy");
    let regions_at = record.pairs_at + record.pair_room * ENTRY_WORDS;
    assert_eq!(plan.words, regions_at + 2 * record.room * ENTRY_WORDS);
    assert_eq!(record.passes as usize, WIDTHS.len());
    assert_eq!(
        record.seeds_at, SEEDS_AT,
        "the seeds where the tree holds them"
    );
    // The pairs are the most entries: their groups fit one row.
    assert_eq!(record.row, (REGION * CLUSTERS).div_ceil(WORKGROUP));
}

#[test]
fn each_pass_record_caps_its_entries() {
    let plan = walk_plan(
        REGION,
        (&WIDTHS, CLUSTERS, HIERARCHY),
        (LIMIT, LIMIT),
        MAX_BYTES,
    )
    .expect("the walk fits");
    let records = walk_records(&plan);
    assert_eq!(
        records.len(),
        WIDTHS.len() + 1,
        "a pass per depth, then the pairs"
    );
    for (depth, record) in records.iter().enumerate() {
        assert_eq!(record.depth, depth as u32);
        let cap = match depth < WIDTHS.len() {
            true => plan.record.room,
            false => plan.record.pair_room,
        };
        assert_eq!(record.cap, cap, "pass {depth}");
        let mut rest = *record;
        (rest.depth, rest.cap) = (0, plan.record.room);
        assert_eq!(
            rest, plan.record,
            "pass {depth} differs in its depth and cap only"
        );
    }
}

#[test]
fn a_walk_past_the_device_falls_back_to_the_pair_test() {
    let fits = |region, rows, max_bytes| {
        walk_plan(
            region,
            (&WIDTHS, CLUSTERS, HIERARCHY),
            (rows, LIMIT),
            max_bytes,
        )
        .is_some()
    };
    let plan = walk_plan(
        REGION,
        (&WIDTHS, CLUSTERS, HIERARCHY),
        (LIMIT, LIMIT),
        MAX_BYTES,
    )
    .expect("the walk fits");
    let bytes = u64::from(plan.words) * WORD_BYTES;
    assert!(fits(REGION, LIMIT, bytes), "exactly one binding");
    assert!(!fits(REGION, LIMIT, bytes - 1), "past one binding");
    assert!(!fits(u32::MAX / 2, LIMIT, u64::MAX), "past u32 words");
    // One workgroup per row: the pairs' groups pass the rows.
    let groups = (REGION * CLUSTERS).div_ceil(WORKGROUP);
    assert!(
        walk_plan(
            REGION,
            (&WIDTHS, CLUSTERS, HIERARCHY),
            (1, groups),
            MAX_BYTES
        )
        .is_some()
    );
    assert!(
        walk_plan(
            REGION,
            (&WIDTHS, CLUSTERS, HIERARCHY),
            (1, groups - 1),
            MAX_BYTES
        )
        .is_none()
    );
    assert!(
        walk_plan(
            REGION,
            (&[], CLUSTERS, HIERARCHY),
            (LIMIT, LIMIT),
            MAX_BYTES
        )
        .is_none(),
        "no hierarchy"
    );
}

#[test]
fn an_empty_region_still_dispatches_one_workgroup_per_row() {
    let plan = walk_plan(0, (&WIDTHS, CLUSTERS, HIERARCHY), (LIMIT, LIMIT), MAX_BYTES)
        .expect("the walk fits");
    assert_eq!(plan.record.row, 1);
    assert_eq!(plan.record.room, 0);
}

#[test]
fn the_pair_pass_follows_the_phase_before_the_stream() {
    assert_eq!(PairSink::of(false, false), PairSink::Lists);
    assert!(
        !PairSink::Lists.pair_pass(),
        "the drawing walk appends itself"
    );
    assert!(PairSink::Early.pair_pass());
    assert!(PairSink::Stream.pair_pass());
    assert_eq!(PairSink::of(true, false), PairSink::Early);
    assert_eq!(PairSink::of(false, true), PairSink::Stream);
    assert_eq!(PairSink::of(true, true), PairSink::Early);
}
