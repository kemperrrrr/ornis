//! Shared test world: one counter component driven by `InputState`.
//!
//! Every integration test binary includes this module and uses a subset, so
//! unused helpers are expected per binary.
#![allow(dead_code)]

use ornis_core::{
    ComponentRegistry, Engine, Entity, InputState, Resources, SmartStore, System, SystemAccess,
};
use serde::{Deserialize, Serialize};

use ornis_demo::{Demo, DemoHeader, DemoRecorder};

/// Component mutated by the fixed test system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Counter {
    /// Accumulated value; part of the demo digest through its JSON form.
    pub value: u32,
}

/// Fixed system: bumps every counter by one plus the held-key count plus the
/// pointer x offset, so input changes are observable in the state digest.
pub struct InputDriven;

impl System for InputDriven {
    fn name(&self) -> &'static str {
        "input_driven"
    }

    fn access(&self) -> SystemAccess {
        SystemAccess::new()
            .reads::<InputState>()
            .reads::<SmartStore>()
            .writes_lane::<Counter>()
    }

    fn run(&self, resources: &Resources) {
        let Some(input) = resources.get::<InputState>() else {
            return;
        };
        let bump = 1 + input.pressed_keys().len() as u32 + input.pointer_position()[0] as u32;
        let Some(store) = resources.get::<SmartStore>() else {
            return;
        };
        let Some(mut lane) = store.write_lane::<Counter>() else {
            return;
        };
        let entities: Vec<Entity> = lane.iter_entities().collect();
        for entity in entities {
            if let Some(counter) = lane.get_mut(entity) {
                counter.value = counter.value.wrapping_add(bump);
            }
        }
    }
}

/// Builds a fresh deterministic world: one entity with a zero counter, the
/// fixed system installed and the registry that describes the component.
pub fn world() -> (Engine, ComponentRegistry, Entity) {
    let mut engine = Engine::new();
    let mut registry = ComponentRegistry::new();
    registry.register::<Counter>("Counter");
    let entity = engine
        .world()
        .store()
        .expect("running world has a store")
        .create_entity();
    engine
        .world_mut()
        .store_mut()
        .expect("running world has a store")
        .insert(entity, Counter { value: 0 });
    engine.add_fixed_system(InputDriven);
    (engine, registry, entity)
}

/// Replaces the world's input snapshot for the next tick.
pub fn set_input(engine: &mut Engine, keys: &[u32], pointer_x: f32) {
    let input = engine
        .world_mut()
        .resources_mut()
        .get_mut::<InputState>()
        .expect("engine publishes InputState");
    input.apply_snapshot(keys, &[], [pointer_x, 0.0], [0.0, 0.0], 0.0);
}

/// Records `ticks` fixed steps with alternating input, starting at tick 0.
pub fn record_ticks(ticks: usize) -> Demo {
    let (mut engine, registry, _) = world();
    let header = DemoHeader {
        engine_version: "test".to_string(),
        scene: Some("assets/test.ron".to_string()),
        seed: 7,
        tick_rate: 60,
        input_delay: 0,
        peers: Vec::new(),
        start_digest: 0,
    };
    let store = engine.world().store().expect("store");
    let mut recorder = DemoRecorder::start(header, store, &registry);
    for index in 0..ticks {
        let keys: &[u32] = if index % 2 == 0 { &[1, 2] } else { &[] };
        set_input(&mut engine, keys, index as f32);
        recorder
            .record_step(&mut engine, &registry)
            .expect("record");
    }
    recorder.finish()
}
