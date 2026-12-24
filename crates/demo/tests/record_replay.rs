//! Recording a fixed-step session and replaying it with digest verification.

mod common;

use ornis_core::{FixedTime, InputState, SmartStore};
use ornis_demo::{Demo, DemoError, DemoHeader, DemoRecorder, ReplayOptions, replay};

use common::{Counter, record_ticks, set_input, world};

/// Replays `demo` on a fresh world.
fn replay_fresh(demo: &Demo, verify: bool) -> Result<ornis_demo::ReplayReport, DemoError> {
    let (mut engine, registry, _) = world();
    let options = ReplayOptions { verify };
    replay(demo, &mut engine, &registry, options)
}

#[test]
fn recorded_session_replays_with_matching_state() {
    let demo = record_ticks(10);
    let report = replay_fresh(&demo, true).expect("verified replay");
    assert_eq!(report.ticks, 10);
    assert_eq!(report.final_digest, demo.footer.final_digest);
}

#[test]
fn replay_without_verify_runs_the_same_ticks() {
    let demo = record_ticks(8);
    let verified = replay_fresh(&demo, true).expect("verified");
    let unchecked = replay_fresh(&demo, false).expect("unchecked");
    assert_eq!(verified, unchecked);
}

#[test]
fn binary_and_text_copies_replay_to_the_same_state() {
    let demo = record_ticks(7);
    let text_copy = Demo::from_text(&demo.to_text().expect("text")).expect("text copy");
    let binary_copy = Demo::from_binary(&demo.to_binary().expect("binary")).expect("binary copy");
    assert_eq!(text_copy, binary_copy);
    let from_text = replay_fresh(&text_copy, true).expect("text replay");
    let from_binary = replay_fresh(&binary_copy, true).expect("binary replay");
    assert_eq!(from_text, from_binary);
}

#[test]
fn desync_is_reported_at_the_corrupted_tick() {
    let mut demo = record_ticks(6);
    demo.frames[3].digest ^= 1;
    let error = replay_fresh(&demo, true).expect_err("corrupted digest must fail");
    assert!(matches!(error, DemoError::DigestMismatch { tick: 4, .. }));
}

#[test]
fn start_state_mismatch_is_refused_before_any_tick() {
    let demo = record_ticks(3);
    let (mut engine, registry, entity) = world();
    engine
        .world_mut()
        .store_mut()
        .expect("store")
        .insert(entity, Counter { value: 99 });
    let error = replay(
        &demo,
        &mut engine,
        &registry,
        ReplayOptions { verify: true },
    )
    .expect_err("wrong start state must fail");
    assert!(matches!(error, DemoError::StartStateMismatch { .. }));
}

#[test]
fn tick_mismatch_is_reported_for_a_journal_that_starts_late() {
    let mut demo = record_ticks(4);
    demo.frames.remove(0);
    let error = replay_fresh(&demo, false).expect_err("late journal must fail");
    assert!(matches!(
        error,
        DemoError::TickMismatch {
            frame: 0,
            expected: 2,
            actual: 1
        }
    ));
}

#[test]
fn footer_mismatch_is_reported_for_tick_count_and_final_digest() {
    let mut bad_count = record_ticks(3);
    bad_count.footer.tick_count = 99;
    let error = replay_fresh(&bad_count, true).expect_err("bad tick_count must fail");
    assert!(matches!(
        error,
        DemoError::FooterMismatch {
            field: "tick_count",
            expected: 99,
            actual: 3
        }
    ));

    let mut bad_digest = record_ticks(3);
    let actual_digest = bad_digest.footer.final_digest;
    bad_digest.footer.final_digest ^= 1;
    let error = replay_fresh(&bad_digest, true).expect_err("bad final_digest must fail");
    assert!(matches!(
        error,
        DemoError::FooterMismatch {
            field: "final_digest",
            expected,
            actual
        } if expected == (actual_digest ^ 1) && actual == actual_digest
    ));
}

#[test]
fn missing_store_and_missing_input_are_reported_without_stepping() {
    let demo = record_ticks(2);

    // record_step with MissingStore does not advance FixedTime.
    let (mut engine, registry, _) = world();
    let store = engine.world().store().expect("store");
    let mut recorder = DemoRecorder::start(DemoHeader::default(), store, &registry);
    let _ = engine.world_mut().remove::<SmartStore>();
    assert!(matches!(
        recorder.record_step(&mut engine, &registry),
        Err(DemoError::MissingStore)
    ));
    let tick_after = engine
        .world()
        .resources()
        .get::<FixedTime>()
        .expect("fixed time")
        .tick();
    assert_eq!(
        tick_after, 0,
        "record_step must not step when store is missing"
    );

    // replay with MissingStore.
    assert!(matches!(
        replay(
            &demo,
            &mut engine,
            &registry,
            ReplayOptions { verify: true }
        ),
        Err(DemoError::MissingStore)
    ));

    // record_step and replay with MissingInput.
    let (mut engine_no_input, registry, _) = world();
    let store = engine_no_input.world().store().expect("store");
    let mut recorder = DemoRecorder::start(DemoHeader::default(), store, &registry);
    let _ = engine_no_input.world_mut().remove::<InputState>();
    assert!(matches!(
        recorder.record_step(&mut engine_no_input, &registry),
        Err(DemoError::MissingInput)
    ));
    assert!(matches!(
        replay(
            &demo,
            &mut engine_no_input,
            &registry,
            ReplayOptions { verify: true }
        ),
        Err(DemoError::MissingInput)
    ));
}

#[test]
fn hand_edited_input_changes_the_replayed_state() {
    let mut demo = record_ticks(3);
    demo.frames[0].input.keys = Vec::new();
    let error = replay_fresh(&demo, true).expect_err("edited input must fail");
    assert!(matches!(error, DemoError::DigestMismatch { tick: 1, .. }));
}

#[test]
fn empty_demo_replays_zero_ticks() {
    let demo = record_ticks(0);
    let report = replay_fresh(&demo, true).expect("empty replay");
    assert_eq!(report.ticks, 0);
    assert_eq!(report.final_digest, demo.header.start_digest);
}

#[test]
fn recording_captures_the_input_the_fixed_plan_saw() {
    let (mut engine, registry, _) = world();
    let store = engine.world().store().expect("store");
    let mut recorder = DemoRecorder::start(DemoHeader::default(), store, &registry);
    set_input(&mut engine, &[7], 0.0);
    recorder
        .record_step(&mut engine, &registry)
        .expect("record");
    let demo = recorder.finish();
    assert_eq!(demo.frames.len(), 1);
    assert_eq!(demo.frames[0].tick.get(), 1);
    assert_eq!(demo.frames[0].input.keys, vec![7]);
    assert_eq!(demo.footer.tick_count, 1);
    assert_eq!(demo.footer.final_digest, demo.frames[0].digest);
}

#[test]
fn input_bundle_round_trips_through_input_state() {
    let (mut engine, _, _) = world();
    let input = engine
        .world_mut()
        .resources_mut()
        .get_mut::<InputState>()
        .expect("input");
    input.apply_snapshot(&[5, 9], &[2], [1.5, -2.0], [0.25, 0.5], 3.5);
    let bundle = ornis_demo::InputBundle::capture(input);
    let mut restored = InputState::new();
    bundle.apply(&mut restored);
    assert_eq!(restored.pressed_keys(), vec![5, 9]);
    assert_eq!(restored.pressed_mouse_buttons(), vec![2]);
    assert_eq!(restored.pointer_position(), [1.5, -2.0]);
    assert_eq!(restored.pointer_delta(), [0.25, 0.5]);
    assert_eq!(restored.wheel_delta(), 3.5);
    assert_eq!(ornis_demo::InputBundle::capture(&restored), bundle);
}
