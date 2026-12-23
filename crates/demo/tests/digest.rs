//! Digest stream properties: FNV-1a vectors, world sensitivity, tick/input
//! binding.

mod common;

use ornis_demo::{Fnv1a64, InputBundle, digest_tick, digest_world};

use common::{Counter, world};

#[test]
fn fnv1a_64_matches_the_specification_vectors() {
    let digest = |bytes: &[u8]| {
        let mut hasher = Fnv1a64::new();
        hasher.write(bytes);
        hasher.finish()
    };
    assert_eq!(digest(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(digest(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(digest(b"foobar"), 0x8594_4171_f739_67e8);
    // Byte-at-a-time writes hash exactly like one bulk write.
    let mut split = Fnv1a64::new();
    split.write_u8(b'f');
    split.write(b"oob");
    split.write_u8(b'a');
    split.write(b"r");
    assert_eq!(split.finish(), digest(b"foobar"));
}

#[test]
fn equal_worlds_hash_equal_and_state_changes_hash_differently() {
    let (engine_a, registry, _) = world();
    let (engine_b, _, _) = world();
    let store_a = engine_a.world().store().expect("store");
    let store_b = engine_b.world().store().expect("store");
    let before = digest_world(store_a, &registry);
    assert_eq!(before, digest_world(store_b, &registry));

    let (mut engine_c, _, entity) = world();
    engine_c
        .world_mut()
        .store_mut()
        .expect("store")
        .insert(entity, Counter { value: 1 });
    let store_c = engine_c.world().store().expect("store");
    assert_ne!(before, digest_world(store_c, &registry));
}

#[test]
fn tick_digest_binds_tick_and_input() {
    let (engine, registry, _) = world();
    let store = engine.world().store().expect("store");
    let input = InputBundle {
        keys: vec![3],
        ..InputBundle::default()
    };
    let base = digest_tick(store, &registry, 1, &input);
    assert_ne!(base, digest_tick(store, &registry, 2, &input));
    assert_ne!(
        base,
        digest_tick(store, &registry, 1, &InputBundle::default())
    );
    // Canonical input order and duplicates apply identically.
    let reordered = InputBundle {
        keys: vec![3, 3],
        ..InputBundle::default()
    };
    assert_eq!(base, digest_tick(store, &registry, 1, &reordered));
    // NaN wheel deltas are sanitized like `InputState::apply_snapshot`.
    let nan = InputBundle {
        keys: vec![3],
        wheel_delta: f32::NAN,
        ..InputBundle::default()
    };
    assert_eq!(base, digest_tick(store, &registry, 1, &nan));
}

#[test]
fn negative_zero_and_positive_zero_hash_equal() {
    let mut positive = Fnv1a64::new();
    positive.write_f32(0.0);
    let mut negative = Fnv1a64::new();
    negative.write_f32(-0.0);
    assert_eq!(positive.finish(), negative.finish());
}
