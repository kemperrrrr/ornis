//! Digest stream properties: FNV-1a vectors, world sensitivity, tick/input
//! binding, registration-order independence, and field-surface hashing.

mod common;

use ornis_core::{
    ComponentName, ComponentRegistry, Entity, FieldMeta, FieldPath, FieldSurface, RegistryError,
    SmartStore,
};
use ornis_demo::{Fnv1a64, InputBundle, digest_tick, digest_world};
use serde::{Deserialize, Serialize};

use common::{Counter, world};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Tag {
    label: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Unused {
    flag: bool,
}

/// Non-serde component exposed only through a hand-written `FieldSurface`.
#[derive(Clone, Debug)]
struct SolverScalar {
    energy: i32,
}

fn get_solver_scalar(
    store: &SmartStore,
    entity: Entity,
    _name: &ComponentName,
    path: &FieldPath,
) -> Result<Option<serde_json::Value>, RegistryError> {
    let Some(lane) = store.read_lane::<SolverScalar>() else {
        return Ok(None);
    };
    let Some(value) = lane.get(entity) else {
        return Ok(None);
    };
    if path.as_str() == "energy" {
        Ok(Some(serde_json::json!(value.energy)))
    } else {
        Ok(None)
    }
}

fn set_solver_scalar(
    _store: &SmartStore,
    _entity: Entity,
    _name: &ComponentName,
    _path: &FieldPath,
    _value: &serde_json::Value,
) -> Result<bool, RegistryError> {
    Ok(false)
}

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
fn digest_is_independent_of_registration_order_and_unused_components() {
    let mut store_a = SmartStore::new();
    let entity_a = store_a.create_entity();
    store_a.insert(entity_a, Counter { value: 42 });
    store_a.insert(
        entity_a,
        Tag {
            label: "alpha".to_string(),
        },
    );

    let mut store_b = SmartStore::new();
    let entity_b = store_b.create_entity();
    store_b.insert(entity_b, Counter { value: 42 });
    store_b.insert(
        entity_b,
        Tag {
            label: "alpha".to_string(),
        },
    );

    let mut registry_a = ComponentRegistry::new();
    registry_a.register::<Counter>("Counter");
    registry_a.register::<Tag>("Tag");

    let mut registry_b = ComponentRegistry::new();
    registry_b.register::<Unused>("Unused");
    registry_b.register::<Tag>("Tag");
    registry_b.register::<Counter>("Counter");

    assert_eq!(
        digest_world(&store_a, &registry_a),
        digest_world(&store_b, &registry_b)
    );
}

#[test]
fn field_surface_components_contribute_their_fields_to_the_digest() {
    static FIELDS: &[FieldMeta] = &[FieldMeta {
        name: "energy",
        path: "energy",
        type_name: "i32",
        writable: false,
    }];
    let surface = FieldSurface {
        fields: FIELDS,
        get_field: get_solver_scalar,
        set_field: set_solver_scalar,
    };
    let mut registry = ComponentRegistry::new();
    registry.register_field_surface::<SolverScalar>("SolverScalar", surface);

    let mut store = SmartStore::new();
    let entity = store.create_entity();
    store.insert(entity, SolverScalar { energy: 10 });
    let first = digest_world(&store, &registry);

    store.insert(entity, SolverScalar { energy: 11 });
    let second = digest_world(&store, &registry);
    assert_ne!(first, second);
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
