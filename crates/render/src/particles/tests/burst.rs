//! Repeating-burst schedule, sanitize and serialization tests of the particle
//! module.

use glam::Vec3;

use crate::particles::EmitterRuntime;
use crate::particles::ParticleEffect;
use crate::particles::ParticleEffectEmitter;
use crate::particles::ParticleEmitter;
use crate::particles::ParticleSettings;
use crate::particles::SpawnBatch;
use crate::particles::reference;

#[test]
fn repeating_burst_fires_on_the_interval() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 3,
        burst_interval: 0.5,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let mut births = 0;
    let mut first = 0;
    let mut counts = Vec::new();
    for _ in 0..8 {
        let batch = runtime.advance(&emitter, 0.25);
        if births == 0 && batch.count > 0 {
            first = batch.first_birth;
        }
        births += batch.count;
        counts.push(batch.count);
    }
    assert_eq!(births, 15, "five bursts of three over two seconds");
    assert_eq!(
        counts,
        [3, 3, 0, 3, 0, 3, 0, 3],
        "bursts are spaced by the interval, not all emitted at once"
    );
    assert_eq!(first, 0, "the first repeating burst starts the birth ids");
    let stopped = runtime.advance(&emitter, 0.0);
    assert_eq!(stopped.count, 0, "the same instant does not fire again");
    assert_eq!(stopped.first_birth, 15);
}

#[test]
fn repeating_burst_catches_up_multiple_bursts_in_one_large_step() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 2,
        burst_interval: 0.5,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(runtime.advance(&emitter, 0.25).count, 2);
    let batch = runtime.advance(&emitter, 1.0);
    assert_eq!(
        batch,
        SpawnBatch {
            first_birth: 2,
            count: 4,
        },
        "a large step reserves every burst crossed since the last frame"
    );
    assert_eq!(runtime.advance(&emitter, 0.1).count, 0);
}

#[test]
fn tiny_repeating_interval_fires_only_the_due_burst_at_zero_dt() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 1,
        burst_interval: 1.0e-7,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let first = runtime.advance(&emitter, 0.0);
    assert_eq!(
        first.count, 1,
        "the tolerance is relative to the interval, not an absolute time"
    );
    assert_eq!(first.first_birth, 0);
    let second = runtime.advance(&emitter, 0.0);
    assert_eq!(second.count, 0, "the same instant does not fire again");
    assert_eq!(second.first_birth, 1);
}

#[test]
fn repeating_burst_does_not_fire_before_its_delay_on_zero_dt() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 3,
        burst_interval: 0.5,
        burst_delay: 0.5,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let batch = runtime.advance(&emitter, 0.0);
    assert_eq!(batch.count, 0);
    assert_eq!(batch.first_birth, 0);
}

#[test]
fn repeating_burst_honours_delay_and_repeat_count() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 4,
        burst_interval: 0.5,
        burst_delay: 0.5,
        burst_repeats: 2,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let mut births = 0;
    for step in 0..12 {
        let batch = runtime.advance(&emitter, 0.25);
        if step == 0 {
            assert_eq!(batch.count, 0, "the start delay holds the first burst");
        }
        births += batch.count;
    }
    assert_eq!(births, 8, "two bursts of four, then the schedule stops");
}

#[test]
fn repeating_burst_restarts_when_its_schedule_changes() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 2,
        burst_interval: 1.0,
        max_particles: 64,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(runtime.advance(&emitter, 0.5).count, 2);
    assert_eq!(runtime.advance(&emitter, 0.25).count, 0);
    let faster = ParticleEmitter {
        burst_interval: 0.5,
        ..emitter
    };
    assert_eq!(
        runtime.advance(&faster, 0.25).count,
        2,
        "the first step of the new schedule fires at once"
    );
    assert_eq!(runtime.advance(&faster, 0.25).count, 2);
}

#[test]
fn burst_interval_and_delay_sanitize_to_zero() {
    let emitter = ParticleEmitter {
        burst_interval: f32::NAN,
        burst_delay: -1.0,
        ..Default::default()
    }
    .sanitized();
    assert_eq!(emitter.burst_interval, 0.0);
    assert_eq!(emitter.burst_delay, 0.0);
    assert_eq!(emitter.burst_repeats, 0);

    let emitter = ParticleEmitter {
        burst_interval: f32::INFINITY,
        burst_delay: f32::INFINITY,
        burst_repeats: 4,
        ..Default::default()
    }
    .sanitized();
    assert_eq!(emitter.burst_interval, 0.0);
    assert_eq!(emitter.burst_delay, 0.0);
    assert_eq!(emitter.burst_repeats, 4);

    let emitter = ParticleEmitter {
        burst_interval: -0.5,
        burst_delay: f32::NAN,
        ..Default::default()
    }
    .sanitized();
    assert_eq!(emitter.burst_interval, 0.0);
    assert_eq!(emitter.burst_delay, 0.0);

    let emitter = ParticleEmitter {
        burst_interval: 0.75,
        burst_delay: 0.25,
        burst_repeats: 3,
        ..Default::default()
    };
    assert_eq!(emitter.sanitized(), emitter);
    assert_eq!(emitter.sanitized().sanitized(), emitter.sanitized());
}

#[test]
fn simulate_spawns_a_repeating_burst_on_the_interval() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 2,
        burst_interval: 0.5,
        lifetime: [10.0, 10.0],
        max_particles: 16,
        ..Default::default()
    };
    let list = reference::simulate(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        ParticleSettings {
            dt: 0.25,
            ..Default::default()
        },
        Vec3::ZERO,
        Vec3::NEG_Z,
        16,
        5,
    );
    assert_eq!(list.len(), 6, "three bursts of two over 1.25 seconds");
}

#[test]
fn particle_effect_without_repeat_burst_fields_uses_the_defaults() {
    let effect = ParticleEffect {
        emitters: vec![ParticleEffectEmitter {
            emitter: ParticleEmitter {
                burst: 2,
                ..Default::default()
            },
            offset: Vec3::ZERO,
        }],
        ..Default::default()
    };
    let text = effect.to_ron().expect("serializes");
    assert!(text.contains("burst_interval"));
    let old = text
        .lines()
        .filter(|line| {
            let field = line.trim_start();
            !field.starts_with("burst_interval:")
                && !field.starts_with("burst_delay:")
                && !field.starts_with("burst_repeats:")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let back = ParticleEffect::from_ron(&old).expect("old assets still parse");
    assert_eq!(back.emitters[0].emitter.burst, 2);
    assert_eq!(back.emitters[0].emitter.burst_interval, 0.0);
    assert_eq!(back.emitters[0].emitter.burst_delay, 0.0);
    assert_eq!(back.emitters[0].emitter.burst_repeats, 0);
}

#[test]
fn old_particle_emitter_json_without_repeat_burst_fields_uses_the_defaults() {
    let emitter = ParticleEmitter {
        burst: 2,
        ..Default::default()
    };
    let mut value = serde_json::to_value(&emitter).expect("serializes");
    let object = value.as_object_mut().expect("component is an object");
    for field in ["burst_interval", "burst_delay", "burst_repeats"] {
        assert!(object.remove(field).is_some(), "{field} is serialized");
    }
    let back: ParticleEmitter =
        serde_json::from_value(value).expect("old component payloads still parse");
    assert_eq!(back, emitter.sanitized());
    assert_eq!(back.burst, 2);
    assert_eq!(back.burst_interval, 0.0);
    assert_eq!(back.burst_delay, 0.0);
    assert_eq!(back.burst_repeats, 0);
}
