// qual:allow(srp, file_length=2050) reason: "one test module: the unit tests of every particle helper plus the device parity suite"
//! Unit + GPU tests of the particle module.
//!
//! The pure tests run everywhere; the device tests skip (loudly, through
//! [`crate::try_headless_device`]) on hosts without an adapter and panic when
//! `ORNIS_REQUIRE_GPU` demands one.

use super::*;

#[path = "tests/gpu.rs"]
mod gpu;

#[path = "tests/burst.rs"]
mod burst;

#[path = "tests/curl.rs"]
mod curl;

#[test]
fn params_are_one_vec4_per_abi_column() {
    let columns = ornis_gpu_abi::particles::PARAM_COLUMNS;
    assert_eq!(
        columns,
        ornis_gpu_abi::particles::COL_TILE_TABLE + ornis_gpu_abi::particles::MAX_SPRITE_TILES
    );
    assert_eq!(std::mem::size_of::<ParticleParams>(), columns * 16);
    assert_eq!(ParticleParams::BYTE_SIZE, columns * 16);
    let params = ParticleParams::new();
    for column in 0..columns {
        assert_eq!(params.column(column), [0.0; 4]);
    }
}

#[test]
// qual:allow(test_quality, no_sut) reason: "a layout pin: the subject is the shared ABI constants, not a function"
fn record_layout_is_one_power_of_two_record() {
    use ornis_gpu_abi::particles::{
        AGE, ANGLE, BIRTH, BLEND, COLOR_END, COLOR_START, KEY, LIFETIME, OWNER, POSITION,
        RECORD_WORDS, SIZE_END, SIZE_START, STYLE, VELOCITY,
    };
    assert_eq!(OWNER, 31);
    assert_eq!(RECORD_WORDS, 92);
    assert_eq!(POSITION, 0);
    assert_eq!(VELOCITY, 3);
    assert_eq!(AGE, 6);
    assert_eq!(LIFETIME, 7);
    assert_eq!(SIZE_START, 8);
    assert_eq!(SIZE_END, 9);
    assert_eq!(COLOR_START, 10);
    assert_eq!(COLOR_END, COLOR_START + 4);
    assert_eq!(BIRTH, 18);
    assert_eq!(KEY, 19);
    assert_eq!(BLEND, 20);
    assert_eq!(STYLE, 21);
    assert_eq!(ANGLE, STYLE + 1);
}

#[test]
// qual:allow(test_quality, no_sut) reason: "a layout pin: the subject is the shared ABI constants, not a function"
fn rotation_flipbook_and_trail_words_close_the_record() {
    use ornis_gpu_abi::particles::{
        ANGLE, ANGULAR_SPEED, ATLAS_COLUMNS, ATLAS_ROWS, CURVE_COUNT, CURVE_KEY_WORDS, CURVE_KEYS,
        FLIPBOOK_COUNT, FLIPBOOK_FRAME, FLIPBOOK_MODE, FLIPBOOK_RATE, MAX_CURVE_KEYS,
        MAX_TRAIL_POINTS, OWNER, RECORD_WORDS, TILE_SLOT, TRAIL_BASE, TRAIL_COUNT, TRAIL_HEAD,
        TRAIL_LENGTH, TRAIL_WORDS, TRAIL_WORDS_PER_POINT,
    };
    assert_eq!(ANGLE, 22);
    assert_eq!(ANGULAR_SPEED, ANGLE + 1);
    assert_eq!(FLIPBOOK_FRAME, ANGULAR_SPEED + 1);
    assert_eq!(FLIPBOOK_RATE, FLIPBOOK_FRAME + 1);
    assert_eq!(FLIPBOOK_COUNT, FLIPBOOK_RATE + 1);
    assert_eq!(FLIPBOOK_MODE, FLIPBOOK_COUNT + 1);
    assert_eq!(ATLAS_COLUMNS, FLIPBOOK_MODE + 1);
    assert_eq!(ATLAS_ROWS, ATLAS_COLUMNS + 1);
    assert_eq!(TILE_SLOT, ATLAS_ROWS + 1);
    assert_eq!(OWNER, TILE_SLOT + 1);
    assert_eq!(CURVE_COUNT, OWNER + 1);
    assert_eq!(CURVE_KEYS, CURVE_COUNT + 1);
    assert_eq!(TRAIL_LENGTH, CURVE_KEYS + MAX_CURVE_KEYS * CURVE_KEY_WORDS);
    assert_eq!(TRAIL_COUNT, TRAIL_LENGTH + 1);
    assert_eq!(TRAIL_HEAD, TRAIL_COUNT + 1);
    assert_eq!(TRAIL_BASE, TRAIL_HEAD + 1);
    assert_eq!(TRAIL_WORDS, MAX_TRAIL_POINTS * TRAIL_WORDS_PER_POINT);
    assert_eq!(TRAIL_BASE + TRAIL_WORDS, RECORD_WORDS);
}

#[test]
fn sanitize_orders_ranges_and_replaces_non_finite() {
    let broken = ParticleEmitter {
        spawn_rate: f32::NAN,
        lifetime: [2.0, 0.5],
        speed: [f32::INFINITY, -1.0],
        size: [1.0, f32::NAN],
        spread_degrees: f32::NAN,
        max_particles: 0,
        shape_extent: Vec3::new(f32::NAN, -2.0, 3.0),
        ..Default::default()
    }
    .sanitized();
    assert_eq!(broken.spawn_rate, 0.0);
    assert_eq!(broken.lifetime, [0.5, 2.0]);
    assert_eq!(broken.speed[0], broken.speed[1]);
    assert!(broken.size[0].is_finite() && broken.size[1].is_finite());
    assert_eq!(broken.spread_degrees, 20.0);
    assert_eq!(broken.max_particles, DEFAULT_MAX_PARTICLES);
    assert_eq!(broken.shape_extent, Vec3::new(1.0, 0.0, 3.0));
}

#[test]
fn angular_speed_sanitizes_to_an_ordered_non_negative_range() {
    let broken = ParticleEmitter {
        angular_speed: [f32::NAN, -2.0],
        ..Default::default()
    }
    .sanitized();
    assert_eq!(broken.angular_speed, [0.0, 0.0]);
    let ordered = ParticleEmitter {
        angular_speed: [3.0, 1.0],
        ..Default::default()
    }
    .sanitized();
    assert_eq!(ordered.angular_speed, [1.0, 3.0], "the range is ordered");
}

#[test]
fn flipbook_sanitizes_to_the_grid() {
    let broken = ParticleFlipbook {
        columns: 0,
        rows: 2,
        frame_count: 99,
        mode: FlipbookMode::Once,
        frames_per_second: f32::NAN,
    }
    .sanitized();
    assert_eq!(broken.columns, 1, "a grid has at least one column");
    assert_eq!(broken.rows, 2);
    assert_eq!(broken.frame_count, 2, "the count stays inside the grid");
    assert_eq!(broken.mode, FlipbookMode::Once);
    assert_eq!(broken.frames_per_second, DEFAULT_FRAMES_PER_SECOND);
    let plain = ParticleFlipbook::default();
    assert_eq!((plain.columns, plain.rows, plain.frame_count), (1, 1, 1));
    assert_eq!(
        plain.lanes(),
        (DEFAULT_FRAMES_PER_SECOND, 1.0, 1.0, 1.0),
        "the default plays one frame of a 1x1 atlas"
    );
    let negative = ParticleFlipbook {
        frames_per_second: -5.0,
        ..ParticleFlipbook::default()
    }
    .sanitized();
    assert_eq!(negative.frames_per_second, 0.0, "the rate never goes back");
}

#[test]
fn flipbook_frame_wraps_or_clamps_by_mode() {
    use ornis_gpu_abi::particles::{FLIPBOOK_LOOP, FLIPBOOK_ONCE};
    // Four frames at 10 fps.
    assert_eq!(
        reference::flipbook_frame(0.0, 10.0, 4.0, FLIPBOOK_LOOP, 0.0),
        0.0
    );
    assert_eq!(
        reference::flipbook_frame(0.15, 10.0, 4.0, FLIPBOOK_LOOP, 0.0),
        1.0
    );
    assert_eq!(
        reference::flipbook_frame(0.45, 10.0, 4.0, FLIPBOOK_LOOP, 0.0),
        0.0,
        "the loop wraps past the last frame"
    );
    assert_eq!(
        reference::flipbook_frame(1.0, 10.0, 4.0, FLIPBOOK_ONCE, 0.0),
        3.0,
        "once clamps on the last frame"
    );
    // The phase offsets the boundaries but starts inside frame 0.
    assert_eq!(
        reference::flipbook_frame(0.0, 10.0, 4.0, FLIPBOOK_LOOP, 0.5),
        0.0
    );
    assert_eq!(
        reference::flipbook_frame(0.11, 10.0, 4.0, FLIPBOOK_LOOP, 0.5),
        1.0
    );
    // One frame never moves.
    assert_eq!(
        reference::flipbook_frame(123.0, 10.0, 1.0, FLIPBOOK_LOOP, 0.9),
        0.0
    );
}

#[test]
fn integration_advances_the_flipbook_frame() {
    let settings = ParticleSettings {
        gravity: Vec3::ZERO,
        dt: 0.1,
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = reference::SimParticle::sentinel();
    particle.lifetime = 10.0;
    particle.flipbook = reference::Flipbook {
        rate: 10.0,
        count: 4.0,
        columns: 2.0,
        rows: 2.0,
        ..reference::Flipbook::NONE
    };
    for _ in 0..2 {
        reference::integrate(&mut particle, &env);
    }
    let expected = reference::flipbook_frame(
        0.2,
        10.0,
        4.0,
        0.0,
        reference::flipbook_phase(particle.birth),
    );
    assert_eq!(particle.flipbook.frame, expected);
    assert!(
        particle.flipbook.frame >= 2.0,
        "0.2 s at 10 fps is frame 2 plus the phase: {}",
        particle.flipbook.frame
    );
}

#[test]
fn runtime_carries_the_fractional_spawn() {
    let emitter = ParticleEmitter {
        spawn_rate: 10.0,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(runtime.advance(&emitter, 0.05).count, 0);
    let second = runtime.advance(&emitter, 0.05);
    assert_eq!(second.count, 1);
    assert_eq!(second.first_birth, 0);
    assert_eq!(runtime.advance(&emitter, 0.05).first_birth, 1);
}

#[test]
fn runtime_advances_birth_ids_past_the_cap() {
    let emitter = ParticleEmitter {
        spawn_rate: 100.0,
        max_particles: 2,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let batch = runtime.advance(&emitter, 0.1);
    assert_eq!(batch.count, 2);
    let next = runtime.advance(&emitter, 0.1);
    assert_eq!(next.first_birth, 10);
    assert_eq!(next.count, 2);
}

#[test]
fn runtime_ignores_a_non_finite_rate() {
    let emitter = ParticleEmitter {
        spawn_rate: f32::NAN,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(runtime.advance(&emitter, 1.0).count, 0);
}

#[test]
fn burst_fires_once_and_rearms_on_a_change() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 5,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(
        runtime.advance(&emitter, 0.1),
        SpawnBatch {
            first_birth: 0,
            count: 5,
        },
        "the first use reserves the authored burst"
    );
    assert_eq!(
        runtime.advance(&emitter, 0.1),
        SpawnBatch {
            first_birth: 5,
            count: 0,
        },
        "an unchanged burst does not repeat"
    );
    let rearmed = ParticleEmitter {
        burst: 8,
        ..emitter
    };
    assert_eq!(
        runtime.advance(&rearmed, 0.1),
        SpawnBatch {
            first_birth: 5,
            count: 3,
        },
        "a change reserves only the increase"
    );
    assert_eq!(runtime.advance(&rearmed, 0.1).count, 0);
}

#[test]
fn burst_adds_to_the_rate_spawns() {
    let emitter = ParticleEmitter {
        spawn_rate: 10.0,
        burst: 2,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    let batch = runtime.advance(&emitter, 0.1);
    assert_eq!(batch.count, 3, "one rate spawn plus the burst");
    assert_eq!(batch.first_birth, 0);
}

#[test]
fn burst_is_capped_by_max_particles() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 10,
        max_particles: 3,
        ..Default::default()
    };
    let mut runtime = EmitterRuntime::default();
    assert_eq!(
        runtime.advance(&emitter, 0.1).count,
        3,
        "the batch is capped"
    );
    assert_eq!(
        runtime.advance(&emitter, 0.1).first_birth,
        10,
        "birth ids advance by the whole reservation"
    );
}

#[test]
fn spawn_is_a_function_of_seed_and_birth() {
    let emitter = ParticleEmitter {
        speed: [1.0, 1.0],
        ..Default::default()
    };
    let input = reference::SpawnInput::new(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::NEG_Z,
    );
    let first = reference::spawn(&input, 7);
    assert_eq!(first, reference::spawn(&input, 7));
    assert_ne!(first, reference::spawn(&input, 8));
    assert!((first.velocity.length() - 1.0).abs() < 1.0e-4);
    assert_eq!(first.birth, 7);
}

#[test]
fn spawn_hashes_the_angle_and_the_angular_speed() {
    let emitter = ParticleEmitter {
        angular_speed: [2.0, 2.0],
        ..Default::default()
    };
    let input = reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::Y, Vec3::ZERO, Vec3::NEG_Z);
    let first = reference::spawn(&input, 0);
    assert_eq!(first.angular_speed, 2.0, "a constant range is exact");
    assert!(
        (0.0..ornis_gpu_abi::particles::TAU).contains(&first.angle),
        "the angle is uniform over one turn: {}",
        first.angle
    );
    let mut distinct = false;
    for birth in 1..8 {
        let angle = reference::spawn(&input, birth).angle;
        if (angle - first.angle).abs() > 0.0 {
            distinct = true;
        }
    }
    assert!(distinct, "the initial angle varies with the birth id");
    let still = ParticleEmitter {
        angular_speed: [0.0, 0.0],
        ..Default::default()
    };
    let still_input =
        reference::SpawnInput::new(&still, Vec3::ZERO, Vec3::Y, Vec3::ZERO, Vec3::NEG_Z);
    assert_eq!(
        reference::spawn(&still_input, 0).angle,
        0.0,
        "a zero angular-speed range keeps the unrotated frame"
    );
}

#[test]
fn integration_advances_and_wraps_the_angle() {
    let settings = ParticleSettings {
        gravity: Vec3::ZERO,
        dt: 0.5,
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = reference::SimParticle::sentinel();
    particle.lifetime = 10.0;
    particle.angle = 1.0;
    particle.angular_speed = 2.0;
    reference::integrate(&mut particle, &env);
    assert!(
        (particle.angle - 2.0).abs() < 1.0e-6,
        "the angle advances by speed · dt: {}",
        particle.angle
    );
    particle.angle = ornis_gpu_abi::particles::TAU - 0.5;
    reference::integrate(&mut particle, &env);
    assert!(
        (particle.angle - 0.5).abs() < 1.0e-4,
        "the angle wraps into one turn: {}",
        particle.angle
    );
}

#[test]
fn trail_length_sanitizes_to_the_maximum() {
    let clamped = ParticleEmitter {
        trail_length: u32::MAX,
        ..Default::default()
    }
    .sanitized();
    assert_eq!(clamped.trail_length, MAX_TRAIL_POINTS);
    let inside = ParticleEmitter {
        trail_length: 3,
        ..Default::default()
    }
    .sanitized();
    assert_eq!(inside.trail_length, 3);
    assert_eq!(
        ParticleEmitter::default().trail_length,
        0,
        "trails are off by default"
    );
}

#[test]
fn spawn_starts_the_history_with_one_entry() {
    let emitter = ParticleEmitter {
        trail_length: 4,
        ..Default::default()
    };
    let input = reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::Y, Vec3::ZERO, Vec3::NEG_Z);
    let particle = reference::spawn(&input, 0);
    assert_eq!(particle.trail_length, 4);
    assert_eq!(particle.trail_count, 1);
    assert_eq!(particle.trail_head, 0);
    assert_eq!(particle.trail[0], particle.position.x);
    assert_eq!(particle.trail[1], particle.position.y);
    assert_eq!(particle.trail[2], particle.position.z);
    assert_eq!(particle.trail[3], 0.0, "the spawn entry is at age 0");
}

#[test]
fn trail_ring_wraps_and_keeps_the_newest_entries() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        speed: [1.0, 1.0],
        direction: Vec3::X,
        spread_degrees: 0.0,
        trail_length: 4,
        ..Default::default()
    };
    let input = reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::X, Vec3::ZERO, Vec3::NEG_Z);
    let env = reference::StepEnv::new(
        ParticleSettings {
            gravity: Vec3::ZERO,
            dt: 1.0,
            ..Default::default()
        },
        Vec3::ZERO,
        Vec3::NEG_Z,
    );
    let mut particle = reference::spawn(&input, 0);
    let mut positions = vec![particle.position];
    // Six steps with a trail length of 4: the count saturates and the oldest
    // two entries of the 8-entry ring are overwritten.
    for _ in 0..6 {
        reference::integrate(&mut particle, &env);
        reference::push_trail(&mut particle);
        positions.push(particle.position);
    }
    assert_eq!(particle.trail_count, 4, "the count saturates at the length");
    let point = ornis_gpu_abi::particles::TRAIL_WORDS_PER_POINT as usize;
    let mut previous_age = f32::INFINITY;
    for index in 0..4u32 {
        let slot =
            ((particle.trail_head + MAX_TRAIL_POINTS - index) % MAX_TRAIL_POINTS) as usize * point;
        let stored = Vec3::new(
            particle.trail[slot],
            particle.trail[slot + 1],
            particle.trail[slot + 2],
        );
        let expected = positions[positions.len() - 1 - index as usize];
        assert!(
            (stored - expected).length() < 1.0e-5,
            "entry {index}: {stored:?} vs {expected:?}"
        );
        let age = particle.trail[slot + 3];
        assert!(age < previous_age, "entries run newest to oldest");
        previous_age = age;
    }
}

#[test]
fn trail_ring_wraps_the_head_from_the_last_slot_to_zero() {
    // A full-length trail fills the whole ring: eight pushes put the head on
    // the last slot and the ninth wraps it to 0, overwriting the oldest point.
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        speed: [1.0, 1.0],
        direction: Vec3::X,
        spread_degrees: 0.0,
        trail_length: MAX_TRAIL_POINTS,
        ..Default::default()
    };
    let input = reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::X, Vec3::ZERO, Vec3::NEG_Z);
    let env = reference::StepEnv::new(
        ParticleSettings {
            gravity: Vec3::ZERO,
            dt: 1.0,
            ..Default::default()
        },
        Vec3::ZERO,
        Vec3::NEG_Z,
    );
    let mut particle = reference::spawn(&input, 0);
    let mut positions = vec![particle.position];
    // Seven pushes put the head on the last slot of the ring.
    for _ in 0..(MAX_TRAIL_POINTS - 1) {
        reference::integrate(&mut particle, &env);
        reference::push_trail(&mut particle);
        positions.push(particle.position);
    }
    assert_eq!(particle.trail_head, MAX_TRAIL_POINTS - 1);
    // The eighth push wraps the head to 0, the ninth overwrites its
    // neighbour: the oldest point is gone, the newest is entry 0.
    for _ in 0..2 {
        reference::integrate(&mut particle, &env);
        reference::push_trail(&mut particle);
        positions.push(particle.position);
    }
    assert_eq!(
        particle.trail_head, 1,
        "the head wrapped past the last slot"
    );
    assert_eq!(particle.trail_count, MAX_TRAIL_POINTS);
    let point = ornis_gpu_abi::particles::TRAIL_WORDS_PER_POINT as usize;
    for index in 0..MAX_TRAIL_POINTS {
        let slot =
            ((particle.trail_head + MAX_TRAIL_POINTS - index) % MAX_TRAIL_POINTS) as usize * point;
        let stored = Vec3::new(
            particle.trail[slot],
            particle.trail[slot + 1],
            particle.trail[slot + 2],
        );
        let expected = positions[positions.len() - 1 - index as usize];
        assert!(
            (stored - expected).length() < 1.0e-5,
            "wrapped entry {index}: {stored:?} vs {expected:?}"
        );
    }
}

#[test]
fn zero_trail_length_keeps_the_history_empty() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        speed: [1.0, 1.0],
        ..Default::default()
    };
    let input = reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::Y, Vec3::ZERO, Vec3::NEG_Z);
    let env = reference::StepEnv::new(ParticleSettings::default(), Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = reference::spawn(&input, 0);
    for _ in 0..3 {
        reference::integrate(&mut particle, &env);
        reference::push_trail(&mut particle);
    }
    assert_eq!(particle.trail_length, 0);
    assert_eq!(particle.trail_count, 0);
    assert_eq!(
        particle.trail,
        [0.0; ornis_gpu_abi::particles::TRAIL_WORDS as usize]
    );
}

#[test]
fn simulate_spawns_a_burst_once() {
    let emitter = ParticleEmitter {
        spawn_rate: 0.0,
        burst: 4,
        lifetime: [10.0, 10.0],
        max_particles: 16,
        ..Default::default()
    };
    let list = reference::simulate(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        ParticleSettings::default(),
        Vec3::ZERO,
        Vec3::NEG_Z,
        16,
        3,
    );
    assert_eq!(list.len(), 4, "the burst fires on the first frame only");
}

#[test]
fn integration_matches_one_explicit_step() {
    let settings = ParticleSettings {
        gravity: Vec3::new(0.0, -10.0, 0.0),
        wind: Vec3::ZERO,
        drag: 0.0,
        dt: 0.5,
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = reference::SimParticle {
        position: Vec3::ZERO,
        velocity: Vec3::new(1.0, 0.0, 0.0),
        age: 0.0,
        lifetime: 10.0,
        size_start: 1.0,
        size_end: 1.0,
        color_start: Vec4::ONE,
        color_end: Vec4::ONE,
        birth: 0,
        key: 0.0,
        blend: 0.0,
        style: 0.0,
        angle: 0.0,
        angular_speed: 0.0,
        flipbook: reference::Flipbook::NONE,
        curve: LookCurve::NONE,
        trail_length: 0,
        trail_count: 0,
        trail_head: 0,
        trail: [0.0; ornis_gpu_abi::particles::TRAIL_WORDS as usize],
        forward: Vec3::NEG_Z,
    };
    reference::integrate(&mut particle, &env);
    assert_eq!(particle.velocity, Vec3::new(1.0, -5.0, 0.0));
    assert_eq!(particle.position, Vec3::new(0.5, -2.5, 0.0));
    assert_eq!(particle.age, 0.5);
}

#[test]
fn drag_decays_the_velocity() {
    let emitter = ParticleEmitter::default();
    let settings = ParticleSettings {
        gravity: Vec3::ZERO,
        drag: 2.0,
        dt: 1.0 / 60.0,
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = reference::SimParticle {
        velocity: Vec3::splat(10.0),
        lifetime: 100.0,
        ..reference::spawn(
            &reference::SpawnInput::new(&emitter, Vec3::ZERO, Vec3::Y, Vec3::ZERO, Vec3::NEG_Z),
            0,
        )
    };
    let before = particle.velocity.length();
    for _ in 0..10 {
        reference::integrate(&mut particle, &env);
    }
    assert!(particle.velocity.length() < before);
}

#[test]
fn simulate_respects_lifetime_and_capacity() {
    let emitter = ParticleEmitter {
        spawn_rate: 1000.0,
        lifetime: [0.05, 0.05],
        max_particles: 16,
        ..Default::default()
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        ..Default::default()
    };
    let list = reference::simulate(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        settings,
        Vec3::ZERO,
        Vec3::NEG_Z,
        16,
        30,
    );
    assert!(list.len() <= 16, "capacity is respected");
    for particle in &list {
        assert!(particle.age < particle.lifetime);
    }
    assert!(!list.is_empty(), "new spawns are alive");
}

#[test]
fn simulate_saturates_to_the_deterministic_prefix() {
    let emitter = ParticleEmitter {
        spawn_rate: 1000.0,
        lifetime: [10.0, 10.0],
        max_particles: 8,
        ..Default::default()
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let capacity = 4;
    let list = reference::simulate(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        settings,
        Vec3::ZERO,
        Vec3::NEG_Z,
        capacity,
        3,
    );
    assert_eq!(list.len(), capacity as usize, "the list saturates");
    let mut births: Vec<u32> = list.iter().map(|particle| particle.birth).collect();
    births.sort_unstable();
    assert_eq!(
        births,
        vec![0, 1, 2, 3],
        "saturation keeps the first slots, not the newest spawns"
    );
}

#[test]
fn bitonic_reference_sorts_and_preserves_the_multiset() {
    let mut list: Vec<reference::SimParticle> = (0..37u32)
        .map(|index| {
            let mut particle = reference::SimParticle::sentinel();
            particle.birth = index;
            particle.key = ((index.wrapping_mul(2654435761)) % 1000) as f32 * 0.001 - 0.5;
            particle
        })
        .collect();
    let mut births: Vec<u32> = list.iter().map(|particle| particle.birth).collect();
    reference::sort_far_to_near(&mut list);
    births.sort_unstable();
    let mut sorted_births: Vec<u32> = list.iter().map(|particle| particle.birth).collect();
    sorted_births.sort_unstable();
    assert_eq!(births, sorted_births, "the sort only permutes");
    for pair in list.windows(2) {
        assert!(pair[0].key <= pair[1].key, "ascending key");
    }
}

#[test]
fn soft_fade_ramps_and_clamps() {
    assert_eq!(reference::soft_fade(1.0, 1.0, 0.5), 0.0);
    assert_eq!(reference::soft_fade(1.0, 2.0, 0.5), 1.0);
    assert!((reference::soft_fade(1.0, 1.25, 0.5) - 0.5).abs() < 1.0e-6);
    assert_eq!(reference::soft_fade(1.0, 0.5, 0.0), 0.0);
    assert_eq!(reference::soft_fade(1.0, 1.5, 0.0), 1.0);
}

/// A particle at view depth `depth` of a camera at the origin looking down
/// `-Z`, with the given world velocity.
fn view_particle(depth: f32, velocity: Vec3) -> reference::SimParticle {
    let mut particle = reference::SimParticle::sentinel();
    particle.position = Vec3::new(0.0, 0.0, -depth);
    particle.velocity = velocity;
    particle.age = 1.0;
    particle.lifetime = 10.0;
    particle.key = -depth;
    particle.forward = Vec3::NEG_Z;
    particle
}

#[test]
fn collide_ignores_a_particle_in_front_or_with_no_mode() {
    let mut front = view_particle(1.0, Vec3::new(0.0, 0.0, -1.0));
    let before = front;
    reference::collide(&mut front, 2.0, Vec3::Z, ParticleCollision::Kill);
    assert_eq!(
        front, before,
        "a particle in front of the surface is untouched"
    );
    let mut behind = view_particle(3.0, Vec3::ZERO);
    reference::collide(&mut behind, 2.0, Vec3::Z, ParticleCollision::None);
    assert_eq!(
        behind,
        view_particle(3.0, Vec3::ZERO),
        "mode none is a no-op"
    );
}

#[test]
fn collide_kills_a_particle_behind_the_surface() {
    let mut particle = view_particle(3.0, Vec3::ZERO);
    reference::collide(&mut particle, 2.0, Vec3::Z, ParticleCollision::Kill);
    assert!(
        particle.age >= particle.lifetime,
        "the survivor check drops it"
    );
}

#[test]
fn collide_bounces_with_restitution() {
    // Moving into the surface: the normal velocity points along -Z while the
    // surface normal faces the camera (+Z).
    let mut stuck = view_particle(3.0, Vec3::new(1.0, 0.0, -2.0));
    reference::collide(
        &mut stuck,
        2.0,
        Vec3::Z,
        ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 0.0,
        },
    );
    assert_eq!(
        stuck.velocity,
        Vec3::new(1.0, 0.0, 0.0),
        "restitution 0 removes the normal speed, friction 0 keeps the tangent"
    );
    assert_eq!(-stuck.key, 2.0, "the clamp lands exactly on the surface");
    let mut elastic = view_particle(3.0, Vec3::new(1.0, 0.0, -2.0));
    reference::collide(
        &mut elastic,
        2.0,
        Vec3::Z,
        ParticleCollision::Bounce {
            restitution: 1.0,
            friction: 0.0,
        },
    );
    assert_eq!(
        elastic.velocity,
        Vec3::new(1.0, 0.0, 2.0),
        "restitution 1 reflects the normal speed"
    );
}

#[test]
fn collide_friction_damps_the_tangent() {
    let mut particle = view_particle(3.0, Vec3::new(1.0, 0.0, -2.0));
    reference::collide(
        &mut particle,
        2.0,
        Vec3::Z,
        ParticleCollision::Bounce {
            restitution: 1.0,
            friction: 1.0,
        },
    );
    assert_eq!(
        particle.velocity,
        Vec3::new(0.0, 0.0, 2.0),
        "friction 1 removes the tangential speed"
    );
}

#[test]
fn collide_caps_the_correction_of_a_deep_particle() {
    let max = ornis_gpu_abi::particles::MAX_BOUNCE_CORRECTION;
    let mut particle = view_particle(10.0, Vec3::ZERO);
    reference::collide(
        &mut particle,
        1.0,
        Vec3::Z,
        ParticleCollision::Bounce {
            restitution: 0.5,
            friction: 0.5,
        },
    );
    assert_eq!(-particle.key, 10.0 - max, "the correction is capped");
    assert!(-particle.key > 1.0, "the particle stays behind the surface");
}

#[test]
fn collide_bounces_off_an_oblique_normal() {
    // Outward normal tilted 45° between +Y and +Z; the particle flies straight
    // into the surface (-Z) at depth 3 over a surface at depth 2.
    let normal = Vec3::new(0.0, 1.0, 1.0).normalize();
    let mut particle = view_particle(3.0, Vec3::new(0.0, 0.0, -2.0));
    reference::collide(
        &mut particle,
        2.0,
        normal,
        ParticleCollision::Bounce {
            restitution: 1.0,
            friction: 0.0,
        },
    );
    // Elastic reflection about the plane: v - 2 (v·n) n.
    let along = Vec3::new(0.0, 0.0, -2.0).dot(normal);
    let expected = Vec3::new(0.0, 0.0, -2.0) - 2.0 * along * normal;
    assert!(
        (particle.velocity - expected).length() < 1.0e-5,
        "oblique reflection: {} vs {expected}",
        particle.velocity
    );
    // The push is the penetration projected on the normal, not the full
    // view-depth excess.
    let penetration = -normal.dot(Vec3::NEG_Z);
    let expected_position = Vec3::new(0.0, 0.0, -3.0) + normal * penetration;
    assert!(
        (particle.position - expected_position).length() < 1.0e-5,
        "the push follows the normal by the projected penetration"
    );
    assert!(particle.position.z > -3.0, "the particle moved out");
    assert!(
        -particle.key > 2.0,
        "an oblique push leaves part of the depth excess"
    );
}

#[test]
fn collide_reports_the_hit_that_the_event_records() {
    let mut killed = view_particle(3.0, Vec3::ZERO);
    assert!(
        reference::collide(&mut killed, 2.0, Vec3::Z, ParticleCollision::Kill),
        "a kill behind the surface is a collision"
    );
    let mut front = view_particle(1.0, Vec3::ZERO);
    assert!(
        !reference::collide(&mut front, 2.0, Vec3::Z, ParticleCollision::Kill),
        "a particle in front of the surface does not hit"
    );
    let mut bounced = view_particle(3.0, Vec3::new(0.0, 0.0, -1.0));
    assert!(
        reference::collide(
            &mut bounced,
            2.0,
            Vec3::Z,
            ParticleCollision::Bounce {
                restitution: 0.5,
                friction: 0.0,
            },
        ),
        "a bounce is a collision too"
    );
}

#[test]
fn reference_events_record_every_death_with_no_drops() {
    let emitter = ParticleEmitter {
        spawn_rate: 120.0,
        lifetime: [0.02, 0.02],
        max_particles: 32,
        ..Default::default()
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let (list, ring) = reference::simulate_events(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        settings,
        Vec3::ZERO,
        Vec3::NEG_Z,
        64,
        10,
        1024,
    );
    assert!(!list.is_empty(), "the emitter spawned");
    assert!(ring.head > 0, "particles died");
    assert_eq!(ring.dropped, 0, "a ring this large drops nothing");
    assert_eq!(ring.events.len(), ring.head as usize);
    let mut births: Vec<u32> = ring.events.iter().map(|event| event.birth).collect();
    births.sort_unstable();
    births.dedup();
    assert_eq!(
        births.len(),
        ring.events.len(),
        "a particle dies exactly once"
    );
    for event in &ring.events {
        assert_eq!(
            event.kind,
            reference::EventKind::Death,
            "the depth-free reference dies by age"
        );
        assert_eq!(event.owner, 0, "one emitter, owner 0");
        assert!(event.position.is_finite());
    }
}

#[test]
fn reference_event_ring_drops_past_capacity_and_counts_them() {
    let emitter = ParticleEmitter {
        spawn_rate: 240.0,
        lifetime: [0.01, 0.01],
        max_particles: 64,
        ..Default::default()
    };
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        ..Default::default()
    };
    let (_, ring) = reference::simulate_events(
        &emitter,
        Vec3::ZERO,
        Vec3::Y,
        settings,
        Vec3::ZERO,
        Vec3::NEG_Z,
        64,
        12,
        2,
    );
    assert!(ring.head > 2, "more deaths than the ring holds");
    assert_eq!(ring.events.len(), 2, "the ring keeps its first entries");
    assert_eq!(
        ring.dropped,
        ring.head - 2,
        "every event past the capacity is counted, none is silently lost"
    );
}

#[test]
fn sub_emitter_is_off_by_default_and_sanitized() {
    assert!(
        ParticleEmitter::default().sub_emitter.is_none(),
        "an emitter spawns no children by default"
    );
    let sub = SubEmitter {
        on: SubEmitterEvent::Collision,
        count: 999,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: f32::NAN,
            ..Default::default()
        }),
    };
    let clean = sub.sanitized();
    assert_eq!(clean.children(), MAX_SUB_EMITTER_CHILDREN);
    assert_eq!(clean.emitter.spawn_rate, 0.0, "the child is sanitized too");
    // The mask bit is the event kind id the shader stores.
    assert_eq!(
        SubEmitterEvent::Death.mask(),
        1 << ornis_gpu_abi::particles::EVENT_DEATH
    );
    assert_eq!(
        SubEmitterEvent::Collision.mask(),
        1 << ornis_gpu_abi::particles::EVENT_COLLISION
    );
}

#[test]
fn sub_emitter_event_tag_separates_repeats_and_mixes_the_seed() {
    use ornis_gpu_abi::particles::{EVENT_COLLISION, EVENT_DEATH};
    let bounce = reference::sub_emitter_event_tag(7, 1, EVENT_COLLISION, 0.5);
    let later = reference::sub_emitter_event_tag(7, 1, EVENT_COLLISION, 0.6);
    assert_ne!(
        bounce, later,
        "a later event of the same particle gets another tag"
    );
    assert_ne!(
        bounce,
        reference::sub_emitter_event_tag(7, 1, EVENT_DEATH, 0.5),
        "the event kind separates"
    );
    assert_ne!(
        bounce,
        reference::sub_emitter_event_tag(8, 1, EVENT_COLLISION, 0.5),
        "the parent birth separates"
    );
    assert_ne!(
        bounce,
        reference::sub_emitter_event_tag(7, 2, EVENT_COLLISION, 0.5),
        "the child owner separates"
    );
    assert_ne!(
        reference::sub_emitter_birth(7, 1, EVENT_COLLISION, 0.5, 0),
        reference::sub_emitter_birth(7, 1, EVENT_COLLISION, 0.6, 0),
        "the child birth follows the tag"
    );
    assert_ne!(
        reference::sub_emitter_seed(9, 7, 1, EVENT_COLLISION, 0.5),
        reference::sub_emitter_seed(9, 7, 1, EVENT_COLLISION, 0.6),
        "the child seed follows the tag"
    );
    assert_ne!(
        reference::sub_emitter_seed(9, 7, 1, EVENT_COLLISION, 0.5),
        9,
        "the seed is mixed, not the emitter seed itself"
    );
    let first = reference::sub_emitter_birth(7, 1, EVENT_COLLISION, 0.5, 0);
    let second = reference::sub_emitter_birth(7, 1, EVENT_COLLISION, 0.5, 1);
    assert_eq!(
        second,
        first.wrapping_add(1),
        "one event's children are consecutive"
    );
}

#[test]
fn event_ring_of_capacity_zero_records_nothing() {
    let death = reference::SimEvent {
        kind: reference::EventKind::Death,
        birth: 3,
        owner: 0,
        position: Vec3::ZERO,
    };
    let mut ring = reference::EventRing::new(0);
    ring.push(death);
    assert_eq!(ring.head, 0, "a disabled ring does not advance the cursor");
    assert_eq!(ring.dropped, 0, "and counts no drop");
    assert!(ring.events.is_empty());
    // A non-zero ring keeps its accounting: one kept, the rest dropped.
    let mut ring = reference::EventRing::new(1);
    for birth in 0..2 {
        ring.push(reference::SimEvent { birth, ..death });
    }
    assert_eq!(ring.head, 2);
    assert_eq!(ring.events.len(), 1);
    assert_eq!(ring.dropped, 1);
}

#[test]
fn emitter_owner_ids_are_stable_and_retired() {
    let mut runtimes = EmitterRuntimes::default();
    let first = Entity::new(1);
    let second = Entity::new(2);
    assert_eq!(runtimes.entry(first, 0).owner, 0);
    assert_eq!(runtimes.entry(second, 0).owner, 1);
    assert_eq!(runtimes.entry(second, 0).owner, 1, "re-asking keeps it");
    assert_eq!(runtimes.entry(first, 0).owner, 0, "order does not matter");
    assert_eq!(runtimes.entry(first, 1).owner, 2, "slots are distinct");
    runtimes.retain_present(&[(second, 0)]);
    assert_eq!(
        runtimes.entry(first, 0).owner,
        3,
        "a removed emitter's id is retired, never reissued"
    );
    assert!(
        runtimes.entry(second, 0).owner < SUB_EMITTER_OWNER_BASE,
        "parent ids stay below the child range"
    );
}

#[test]
fn sub_emitter_children_reach_the_draw_gates() {
    let parent = ParticleEmitter {
        sub_emitter: Some(SubEmitter {
            on: SubEmitterEvent::Death,
            count: 1,
            emitter: Box::new(ParticleEmitter {
                style: ParticleStyle::Mesh,
                blend: ParticleBlend::Alpha,
                ..Default::default()
            }),
        }),
        ..Default::default()
    };
    let placed = EmitterInstance::placed(Entity::new(1), parent, Vec3::ZERO, Quat::IDENTITY);
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&placed), ParticleSettings::default());
    assert!(state.draws_mesh(), "a mesh child needs the mesh pipeline");
    assert!(state.blends_alpha(), "an alpha child needs the sort");
    let plain = EmitterInstance::placed(
        Entity::new(2),
        ParticleEmitter::default(),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut state = ParticleState::default();
    state.update(std::slice::from_ref(&plain), ParticleSettings::default());
    assert!(!state.draws_mesh());
    assert!(!state.blends_alpha());
}

#[test]
fn collide_falls_back_to_the_view_axis_on_a_degenerate_normal() {
    // A zero normal has no plane: the response uses the backward view axis
    // (+Z for a camera looking down -Z), so an incoming -Z velocity mirrors.
    let mut particle = view_particle(3.0, Vec3::new(1.0, 0.0, -2.0));
    reference::collide(
        &mut particle,
        2.0,
        Vec3::ZERO,
        ParticleCollision::Bounce {
            restitution: 1.0,
            friction: 0.0,
        },
    );
    assert_eq!(particle.velocity, Vec3::new(1.0, 0.0, 2.0));
    assert_eq!(-particle.key, 2.0);
}

/// A free particle for the collider tests: no sentinel lifetime, a small
/// sphere, the view axis of [`view_particle`].
fn free_particle(position: Vec3, velocity: Vec3) -> reference::SimParticle {
    let mut particle = reference::SimParticle::sentinel();
    particle.position = position;
    particle.velocity = velocity;
    particle.age = 0.0;
    particle.lifetime = 10.0;
    particle.size_start = 0.2;
    particle.size_end = 0.2;
    particle.key = -position.dot(Vec3::NEG_Z);
    particle.forward = Vec3::NEG_Z;
    particle
}

/// The bounce factors: elastic normal, sliding tangent.
fn elastic() -> ParticleCollision {
    ParticleCollision::Bounce {
        restitution: 1.0,
        friction: 0.0,
    }
}

#[test]
fn colliders_cap_at_the_budget_and_count_drops() {
    let mut colliders = ParticleColliders::new();
    let capacity = ParticleColliders::capacity();
    for index in 0..capacity + 5 {
        let pushed = colliders.push(ParticleCollider::sphere(
            Vec3::new(index as f32, 0.0, 0.0),
            0.5,
        ));
        assert_eq!(pushed, index < capacity);
    }
    assert_eq!(colliders.len(), capacity);
    assert_eq!(colliders.stats(0).dropped, 5);
    assert_eq!(
        colliders.upload_bytes(),
        capacity as u64 * u64::from(ornis_gpu_abi::particles::COLLIDER_WORDS) * 4,
        "the upload is the whole budget at most"
    );
    let stats = colliders.stats(1024);
    assert_eq!(stats.colliders, capacity as u32);
    assert_eq!(stats.dropped, 5);
    assert_eq!(stats.query_budget, capacity as u64 * 1024);
}

#[test]
fn collider_words_pack_each_shape() {
    use ornis_gpu_abi::particles::{
        COLLIDER_BOX, COLLIDER_CENTER, COLLIDER_EXTENT, COLLIDER_PLANE, COLLIDER_ROTATION,
        COLLIDER_SPHERE, COLLIDER_WORDS,
    };
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::sphere(Vec3::new(1.0, 2.0, 3.0), 0.5));
    colliders.push(ParticleCollider::boxed(
        Vec3::new(4.0, 5.0, 6.0),
        Vec3::new(1.0, 2.0, 3.0),
        glam::Quat::from_rotation_y(0.5),
    ));
    colliders.push(ParticleCollider::plane(Vec3::ZERO, Vec3::Y));
    let words = colliders.words();
    assert_eq!(words.len(), 3 * COLLIDER_WORDS as usize);
    let sphere = &words[..COLLIDER_WORDS as usize];
    assert_eq!(sphere[COLLIDER_CENTER as usize], 1.0);
    assert_eq!(sphere[COLLIDER_CENTER as usize + 3], 0.5);
    assert_eq!(sphere[COLLIDER_EXTENT as usize + 3], COLLIDER_SPHERE as f32);
    let boxed = &words[COLLIDER_WORDS as usize..2 * COLLIDER_WORDS as usize];
    assert_eq!(boxed[COLLIDER_EXTENT as usize], 1.0);
    assert_eq!(boxed[COLLIDER_EXTENT as usize + 3], COLLIDER_BOX as f32);
    assert!(boxed[COLLIDER_ROTATION as usize + 3].abs() > 0.0);
    let plane = &words[2 * COLLIDER_WORDS as usize..];
    assert_eq!(plane[COLLIDER_EXTENT as usize + 1], 1.0);
    assert_eq!(plane[COLLIDER_EXTENT as usize + 3], COLLIDER_PLANE as f32);
}

#[test]
fn particle_bounces_off_a_floor_collider() {
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(Vec3::ZERO, Vec3::Y));
    let settings = ParticleSettings {
        gravity: Vec3::new(0.0, -10.0, 0.0),
        dt: 1.0 / 60.0,
        collision: ParticleCollision::Bounce {
            restitution: 0.5,
            friction: 0.1,
        },
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut particle = free_particle(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -2.0, 0.0));
    // qual:allow(dry, fragment) reason: "the three collider bounce tests walk the same loop with a different shape; the shape is the variable"
    let mut bounced = false;
    for _ in 0..120 {
        reference::integrate(&mut particle, &env);
        reference::collide_bodies(&mut particle, &colliders, settings.collision);
        if particle.velocity.y > 0.0 {
            bounced = true;
        }
        assert!(
            particle.position.y >= -0.3,
            "the floor never lets it through: {}",
            particle.position.y
        );
    }
    assert!(bounced, "the particle bounced off the floor");
}

#[test]
fn particle_bounces_off_a_sphere_collider() {
    // qual:allow(dry, fragment) reason: "the sphere and box cases are one bounce walk with a different collider; the pair is the point of the test"
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::sphere(Vec3::ZERO, 1.0));
    let mut particle = free_particle(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -6.0));
    let mut bounced = false;
    for _ in 0..60 {
        // No gravity: the sphere alone turns the particle around.
        reference::collide_bodies(&mut particle, &colliders, elastic());
        if particle.velocity.z > 0.0 {
            bounced = true;
            break;
        }
        particle.position += particle.velocity * (1.0 / 60.0);
    }
    assert!(bounced, "the sphere reflected the incoming particle");
    let out = particle.position;
    assert!(
        out.length() >= 1.0,
        "the particle is pushed out of the sphere: {out:?}"
    );
}

#[test]
fn particle_bounces_off_a_box_collider() {
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::boxed(
        Vec3::ZERO,
        Vec3::splat(1.0),
        glam::Quat::IDENTITY,
    ));
    let mut particle = free_particle(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -8.0));
    let mut bounced = false;
    for _ in 0..60 {
        reference::collide_bodies(&mut particle, &colliders, elastic());
        if particle.velocity.z > 0.0 {
            bounced = true;
            break;
        }
        particle.position += particle.velocity * (1.0 / 60.0);
    }
    assert!(bounced, "the box face reflected the incoming particle");
    assert!(
        particle.position.z >= 1.0,
        "the particle is pushed out of the box: {:?}",
        particle.position
    );
}

#[test]
fn box_inside_contact_exits_through_the_nearest_face() {
    let collider = ParticleCollider::boxed(Vec3::ZERO, Vec3::ONE, glam::Quat::IDENTITY);
    // Closest face is +Z (gap 0.7 against 0.8 and 0.9).
    let contact = reference::collider_contact(&collider, Vec3::new(0.2, 0.1, 0.3), 0.05);
    assert!(contact.hit);
    assert_eq!(contact.normal, Vec3::Z);
    assert!(
        (contact.penetration - 0.75).abs() < 1.0e-6,
        "the exit depth plus the radius: {}",
        contact.penetration
    );
    // A rotated box turns the face normal with it.
    let turned = ParticleCollider::boxed(
        Vec3::ZERO,
        Vec3::ONE,
        glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
    );
    let contact = reference::collider_contact(&turned, Vec3::new(0.3, 0.0, 0.2), 0.0);
    assert!(contact.hit);
    assert!(
        (contact.normal - Vec3::X).length() < 1.0e-5,
        "the local +Z face now faces world +X: {:?}",
        contact.normal
    );
}

#[test]
fn colliders_apply_behind_the_camera_and_count_queries() {
    // A wall behind the camera (camera at the origin looking down -Z): the
    // depth path could never see it, the world-space collider does.
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::NEG_Z,
    ));
    colliders.push(ParticleCollider::sphere(Vec3::new(0.0, 5.0, 0.0), 0.5));
    let mut particle = free_particle(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, 4.0));
    let tests = reference::collide_bodies(&mut particle, &colliders, elastic());
    assert_eq!(tests, 2, "one test per collider");
    assert!(
        particle.velocity.z < 0.0,
        "the off-screen wall reflected it: {:?}",
        particle.velocity
    );
    assert_eq!(colliders.query_budget(1000), 2000);
}

#[test]
fn a_body_visible_in_the_depth_buffer_does_not_cancel_the_depth_bounce() {
    // The same floor is a depth surface at view depth 2 and an analytic
    // plane. The depth path reflects the incoming -Z velocity to +Z; the
    // analytic pass then finds the particle on the contact and must keep the
    // outward speed instead of zeroing it and damping the tangent.
    let bounce = ParticleCollision::Bounce {
        restitution: 1.0,
        friction: 0.5,
    };
    let mut particle = view_particle(3.0, Vec3::new(0.0, 0.0, -2.0));
    particle.size_start = 0.2;
    particle.size_end = 0.2;
    reference::collide(&mut particle, 2.0, Vec3::Z, bounce);
    let after_depth = particle.velocity;
    assert!(
        after_depth.z > 0.0,
        "the depth path reflected it: {after_depth:?}"
    );
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(Vec3::new(0.0, 0.0, -2.0), Vec3::Z));
    reference::collide_bodies(&mut particle, &colliders, bounce);
    assert_eq!(
        particle.velocity, after_depth,
        "the analytic pass keeps an outward normal velocity"
    );
}

#[test]
fn collider_narrowphase_guards_extreme_inputs() {
    // A NaN local coordinate: both sides walk the faces in the same order, so
    // the host picks the kernel's first axis and carries the NaN through.
    let boxed = ParticleCollider::boxed(Vec3::ZERO, Vec3::ONE, glam::Quat::IDENTITY);
    let contact = reference::collider_contact(&boxed, Vec3::new(f32::NAN, 0.0, 0.0), 0.1);
    assert!(contact.hit, "the kernel forms a contact for a NaN point");
    assert_eq!(contact.normal, Vec3::X, "the first axis survives NaN gaps");
    assert!(contact.penetration.is_nan());
    // A half-space normal is coerced to a unit vector when the set packs it.
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::plane(
        Vec3::ZERO,
        Vec3::new(0.0, 2.0, 0.0),
    ));
    let words = colliders.words();
    let normal_y = words[ornis_gpu_abi::particles::COLLIDER_EXTENT as usize + 1];
    assert!(
        (normal_y - 1.0).abs() < 1.0e-6,
        "the packed half-space normal is unit: {normal_y}"
    );
    // The contact coerces a directly built non-unit normal too, like the
    // kernel's defensive renormalization of the stored extent.
    let tilted = ParticleCollider::plane(Vec3::ZERO, Vec3::new(0.0, 3.0, 0.0));
    let contact = reference::collider_contact(&tilted, Vec3::new(0.0, -1.0, 0.0), 0.1);
    assert!(contact.hit);
    assert!((contact.normal - Vec3::Y).length() < 1.0e-6);
    // An overflowed normal normalizes to zero and falls back to +Y.
    let huge = ParticleCollider::plane(Vec3::ZERO, Vec3::new(3.0e38, 0.0, 0.0));
    let contact = reference::collider_contact(&huge, Vec3::new(0.0, -1.0, 0.0), 0.1);
    assert!(contact.hit);
    assert_eq!(contact.normal, Vec3::Y);
    // A sphere offset below MIN_JITTER_LEN2 falls back to +Y like the kernel.
    let sphere = ParticleCollider::sphere(Vec3::ZERO, 1.0);
    let contact = reference::collider_contact(&sphere, Vec3::new(1.0e-8, 0.0, 0.0), 0.1);
    assert!(contact.hit);
    assert_eq!(contact.normal, Vec3::Y);
}

#[test]
fn collider_kill_ends_the_lifetime() {
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider::sphere(Vec3::ZERO, 1.0));
    let mut particle = free_particle(Vec3::ZERO, Vec3::ZERO);
    particle.age = 0.5;
    reference::collide_bodies(&mut particle, &colliders, ParticleCollision::Kill);
    assert_eq!(
        particle.lifetime, particle.age,
        "the survivor check drops it"
    );
}

#[test]
fn collider_sanitizes_broken_values() {
    let mut colliders = ParticleColliders::new();
    colliders.push(ParticleCollider {
        shape: ParticleColliderShape::Sphere { radius: f32::NAN },
        position: Vec3::new(f32::NAN, 1.0, 0.0),
        rotation: glam::Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
    });
    colliders.push(ParticleCollider::plane(
        Vec3::ZERO,
        Vec3::new(f32::NAN, 0.0, 0.0),
    ));
    let words = colliders.words();
    assert_eq!(words[0], 0.0, "a non-finite position degrades to zero");
    assert_eq!(words[3], 0.0, "a non-finite radius degrades to zero");
    assert_eq!(
        &words[8..12],
        [0.0, 0.0, 0.0, 1.0].as_slice(),
        "a degenerate rotation is the identity"
    );
    assert_eq!(words[16], 0.0);
    assert_eq!(words[17], 1.0, "a degenerate plane normal falls back to +Y");
}

#[test]
fn mesh_index_count_travels_as_a_bitcast_u32() {
    use ornis_gpu_abi::particles::COL_VIEW;
    // Counts past 2^24 are not representable as consecutive f32 integers; the
    // bitcast keeps every u32 exact through the vec4<f32> uniform.
    let count = (1 << 24) + 3;
    let mut params = ParticleParams::new();
    params.set_lane(COL_VIEW, 1, f32::from_bits(count));
    assert_eq!(params.lane(COL_VIEW, 1).to_bits(), count);
}

#[test]
fn collision_sanitizes_and_names_its_mode() {
    let bounce = ParticleCollision::Bounce {
        restitution: f32::NAN,
        friction: 2.0,
    }
    .sanitized();
    assert_eq!(
        bounce,
        ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 1.0,
        }
    );
    assert_eq!(ParticleCollision::None.kernel_id(), 0);
    assert_eq!(ParticleCollision::Kill.kernel_id(), 1);
    assert_eq!(
        ParticleCollision::Bounce {
            restitution: 0.0,
            friction: 0.0
        }
        .kernel_id(),
        2
    );
    assert_eq!(bounce.lanes(), (2.0, 0.0, 1.0));
}

#[test]
fn attractor_pulls_toward_its_centre() {
    let field = ParticleField::Attractor {
        center: Vec3::ZERO,
        strength: 4.0,
        radius: 1.0,
    };
    let far = reference::field_acceleration(Vec3::new(2.0, 0.0, 0.0), field);
    assert!(far.x < 0.0, "the pull points at the centre: {far}");
    assert_eq!(far.y, 0.0);
    assert_eq!(far.z, 0.0);
    let near = reference::field_acceleration(Vec3::new(0.5, 0.0, 0.0), field);
    assert!(
        near.length() > far.length(),
        "the pull grows toward the centre: {} vs {}",
        near.length(),
        far.length()
    );
    assert_eq!(
        reference::field_acceleration(Vec3::ZERO, field),
        Vec3::ZERO,
        "the direction is undefined at the centre"
    );
}

/// Turbulence with every authored value set, so a test varies one value per
/// case without repeating the literal.
fn turbulence_at(
    center: Vec3,
    strength: f32,
    frequency: f32,
    octaves: u32,
    evolution: f32,
) -> ParticleField {
    ParticleField::Turbulence {
        center,
        strength,
        frequency,
        octaves,
        evolution,
    }
}

#[test]
fn turbulence_is_bounded_by_strength_and_local() {
    let strength = 2.0;
    let field = turbulence_at(Vec3::ZERO, strength, 1.5, 3, 0.3);
    for point in [
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(1.0, -2.0, 3.0),
        Vec3::new(-4.0, 1.0, 0.5),
    ] {
        let accel = reference::field_acceleration(point, field);
        assert!(accel.x.abs() <= strength, "x lane {accel}");
        assert!(accel.y.abs() <= strength, "y lane {accel}");
        assert!(accel.z.abs() <= strength, "z lane {accel}");
    }
    let near = reference::field_acceleration(Vec3::new(0.5, 0.0, 0.0), field);
    let far = reference::field_acceleration(Vec3::new(50.0, 0.0, 0.0), field);
    assert!(
        far.length() < near.length(),
        "the field is local: {} vs {}",
        far.length(),
        near.length()
    );
}

#[test]
fn none_field_adds_no_acceleration() {
    assert_eq!(
        reference::field_acceleration(Vec3::ONE, ParticleField::None),
        Vec3::ZERO
    );
    let settings = ParticleSettings::default();
    assert_eq!(settings.field, ParticleField::None);
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    assert_eq!(env.field, ParticleField::None);
}

#[test]
fn field_sanitize_clamps_radius_and_frequency() {
    let attractor = ParticleField::Attractor {
        center: Vec3::new(f32::NAN, 0.0, f32::INFINITY),
        strength: f32::NAN,
        radius: -2.0,
    }
    .sanitized();
    let ParticleField::Attractor {
        center,
        strength,
        radius,
    } = attractor
    else {
        panic!("the kind is kept");
    };
    assert_eq!(center, Vec3::ZERO);
    assert_eq!(strength, 0.0);
    assert_eq!(radius, ornis_gpu_abi::particles::MIN_FIELD_RADIUS);

    let base = turbulence_at(Vec3::ZERO, f32::INFINITY, f32::NAN, 99, f32::NAN);
    let turbulence = base.sanitized();
    let ParticleField::Turbulence {
        strength,
        frequency,
        octaves,
        evolution,
        ..
    } = turbulence
    else {
        panic!("the kind is kept");
    };
    assert_eq!(strength, 0.0);
    assert_eq!(frequency, ornis_gpu_abi::particles::MIN_FIELD_FREQUENCY);
    assert_eq!(octaves, ornis_gpu_abi::particles::MAX_TURBULENCE_OCTAVES);
    assert_eq!(evolution, 0.0);

    let huge = turbulence_at(Vec3::ZERO, 1.0, f32::MAX, 0, 1.0e9).sanitized();
    let ParticleField::Turbulence {
        frequency,
        octaves,
        evolution,
        ..
    } = huge
    else {
        panic!("the kind is kept");
    };
    assert_eq!(frequency, ornis_gpu_abi::particles::MAX_FIELD_FREQUENCY);
    assert_eq!(octaves, ornis_gpu_abi::particles::MIN_TURBULENCE_OCTAVES);
    assert_eq!(evolution, ornis_gpu_abi::particles::MAX_FIELD_EVOLUTION);
}

#[test]
fn field_kind_and_lanes_round_trip() {
    let attractor = ParticleField::Attractor {
        center: Vec3::new(1.0, 2.0, 3.0),
        strength: 4.0,
        radius: 5.0,
    };
    let (kind, center) = attractor.kind_and_center();
    assert_eq!(kind, ornis_gpu_abi::particles::FIELD_ATTRACTOR);
    assert_eq!(center, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(attractor.params(), (4.0, 5.0, 0.0));

    let turbulence = ParticleField::Turbulence {
        center: Vec3::new(-1.0, 0.0, 2.0),
        strength: 6.0,
        frequency: 7.0,
        octaves: 3,
        evolution: 8.0,
    };
    let (kind, center) = turbulence.kind_and_center();
    assert_eq!(kind, ornis_gpu_abi::particles::FIELD_TURBULENCE);
    assert_eq!(center, Vec3::new(-1.0, 0.0, 2.0));
    assert_eq!(turbulence.params(), (6.0, 3.0, 7.0));

    assert_eq!(
        ParticleField::None.kind_and_center(),
        (ornis_gpu_abi::particles::FIELD_NONE, Vec3::ZERO)
    );
    assert_eq!(ParticleField::None.params(), (0.0, 0.0, 0.0));
}

#[test]
fn physics_gravity_fills_the_particle_default() {
    let mapped = ParticleForces::from_physics_gravity(Vec3::new(0.0, -3.5, 1.0));
    assert_eq!(mapped.gravity, Vec3::new(0.0, -3.5, 1.0));
    assert_eq!(mapped.field, ParticleField::None);
    assert_eq!(mapped.wind, ParticleForces::default().wind);

    let explicit = ParticleForces {
        gravity: Vec3::new(1.0, 2.0, 3.0),
        ..Default::default()
    };
    assert_eq!(
        ParticleForces::resolved(Some(explicit), Some(Vec3::NEG_Y)),
        explicit,
        "an explicit resource wins over the physics gravity"
    );
    assert_eq!(
        ParticleForces::resolved(None, Some(Vec3::NEG_Y)).gravity,
        Vec3::NEG_Y
    );
    assert_eq!(
        ParticleForces::resolved(None, None),
        ParticleForces::default()
    );
}

#[test]
fn hash_unit_stays_in_the_unit_interval() {
    for seed in [0u32, 1, 42, u32::MAX] {
        for stream in 0..64u32 {
            let value = reference::hash_unit(seed, stream);
            assert!((0.0..1.0).contains(&value), "{value}");
        }
    }
}

#[test]
fn emitter_placed_rotates_the_direction() {
    let instance = EmitterInstance::placed(
        Entity::new(1),
        ParticleEmitter {
            direction: Vec3::Y,
            ..Default::default()
        },
        Vec3::new(1.0, 2.0, 3.0),
        glam::Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    );
    assert_eq!(instance.origin, Vec3::new(1.0, 2.0, 3.0));
    assert!((instance.direction - Vec3::Z).length() < 1.0e-6);
}

#[test]
fn runtimes_keep_state_only_for_present_entities() {
    let mut runtimes = EmitterRuntimes::default();
    let kept = Entity::new(1);
    let gone = Entity::new(2);
    runtimes
        .entry(kept, 0)
        .advance(&ParticleEmitter::default(), 1.0);
    runtimes
        .entry(gone, 0)
        .advance(&ParticleEmitter::default(), 1.0);
    runtimes.retain_present(&[(kept, 0)]);
    assert!(runtimes.get(kept, 0).is_some());
    assert!(runtimes.get(gone, 0).is_none());
    assert_eq!(runtimes.len(), 1);
}

#[test]
fn runtimes_of_two_slots_on_one_entity_are_independent() {
    // An effect entity carries several emitters: their spawn accounting must
    // not collide on the shared entity.
    let mut runtimes = EmitterRuntimes::default();
    let entity = Entity::new(1);
    let emitter = ParticleEmitter {
        spawn_rate: 10.0,
        ..Default::default()
    };
    runtimes.entry(entity, 0).advance(&emitter, 1.0);
    runtimes.entry(entity, 1).advance(&emitter, 0.5);
    assert_eq!(runtimes.len(), 2);
    runtimes.retain_present(&[(entity, 1)]);
    assert!(runtimes.get(entity, 0).is_none(), "slot 0 left the frame");
    assert!(runtimes.get(entity, 1).is_some());
}

#[test]
fn particle_effect_round_trips_through_ron() {
    // The asset file form: every emitter field, the shared forces and the
    // force field survive a write/read cycle.
    assert_eq!(default_turbulence_octaves(), 3);
    let effect = ParticleEffect {
        emitters: vec![
            ParticleEffectEmitter {
                emitter: ParticleEmitter {
                    spawn_rate: 120.0,
                    lifetime: [0.4, 1.2],
                    burst: 5,
                    burst_interval: 0.75,
                    burst_delay: 0.25,
                    burst_repeats: 3,
                    curve: vec![ParticleCurveKey {
                        time: 0.5,
                        size: 0.1,
                        color: Vec4::new(1.0, 0.5, 0.0, 1.0),
                    }],
                    texture: Some(ornis_render_core::MaterialIdx::from_raw(3)),
                    seed: 7,
                    sub_emitter: Some(SubEmitter {
                        on: SubEmitterEvent::Death,
                        count: 2,
                        emitter: Box::new(ParticleEmitter {
                            spawn_rate: 30.0,
                            seed: 3,
                            ..Default::default()
                        }),
                    }),
                    ..Default::default()
                },
                offset: Vec3::new(0.0, 0.5, 0.0),
            },
            ParticleEffectEmitter {
                emitter: ParticleEmitter {
                    shape: EmitterShape::Sphere,
                    blend: ParticleBlend::Alpha,
                    ..Default::default()
                },
                offset: Vec3::ZERO,
            },
        ],
        forces: ParticleForces {
            gravity: Vec3::new(0.0, -3.0, 0.0),
            wind: Vec3::new(1.0, 0.0, 0.0),
            drag: 0.2,
            soft_distance: 0.3,
            collision: ParticleCollision::Bounce {
                restitution: 0.5,
                friction: 0.25,
            },
            field: ParticleField::Turbulence {
                center: Vec3::new(1.0, 2.0, 3.0),
                strength: 4.0,
                frequency: 2.0,
                octaves: 3,
                evolution: 0.5,
            },
        },
    };
    let text = effect.to_ron().expect("serializes");
    let back = ParticleEffect::from_ron(&text).expect("parses");
    assert_eq!(back, effect.sanitized());
    assert_eq!(
        back.emitters[0].emitter.texture,
        Some(ornis_render_core::MaterialIdx::from_raw(3))
    );
}

#[test]
fn emitter_texture_defaults_to_none_when_missing_from_ron() {
    // Strip the new field from a serialized emitter/effect: old scene and
    // effect assets must still parse with `texture: None`.
    let strip = |text: String| -> String {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("texture:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let emitter_text = strip(
        ron::ser::to_string_pretty(
            &ParticleEmitter::default(),
            ron::ser::PrettyConfig::default(),
        )
        .expect("serializes"),
    );
    let emitter: ParticleEmitter = ron::from_str(&emitter_text).expect("parses legacy RON");
    assert_eq!(emitter.texture, None);
    let effect = ParticleEffect {
        emitters: vec![ParticleEffectEmitter::default()],
        ..Default::default()
    };
    let effect_text = strip(effect.to_ron().expect("serializes"));
    let effect: ParticleEffect = ron::from_str(&effect_text).expect("parses legacy RON");
    assert_eq!(effect.emitters[0].emitter.texture, None);
}

#[test]
fn sprite_tile_maps_a_source_into_its_atlas_cell() {
    let grid = SPRITE_ATLAS_GRID as f32;
    // Atlas side is `tile_size · grid`; the window is inset to texel centres.
    assert_eq!(
        sprite_tile(0, 0, 2, 2, 2),
        [
            0.5 / (2.0 * grid),
            0.5 / (2.0 * grid),
            1.0 / (2.0 * grid),
            1.0 / (2.0 * grid)
        ]
    );
    assert_eq!(
        sprite_tile(1, 0, 2, 1, 4),
        [
            4.5 / (4.0 * grid),
            0.5 / (4.0 * grid),
            1.0 / (4.0 * grid),
            0.0
        ]
    );
    assert_eq!(
        sprite_tile(2, 3, 8, 4, 4),
        [
            8.5 / (4.0 * grid),
            12.5 / (4.0 * grid),
            3.0 / (4.0 * grid),
            3.0 / (4.0 * grid)
        ]
    );
}

#[test]
fn particle_effect_sanitizes_its_emitters_and_forces() {
    let effect = ParticleEffect {
        emitters: vec![ParticleEffectEmitter {
            emitter: ParticleEmitter {
                spawn_rate: f32::NAN,
                lifetime: [2.0, 0.5],
                ..Default::default()
            },
            offset: Vec3::new(f32::INFINITY, 1.0, 0.0),
        }],
        forces: ParticleForces {
            drag: -1.0,
            field: ParticleField::Attractor {
                center: Vec3::new(f32::NAN, 0.0, 0.0),
                strength: f32::NAN,
                radius: -3.0,
            },
            ..Default::default()
        },
    };
    let clean = effect.sanitized();
    assert_eq!(clean.emitters[0].emitter.spawn_rate, 0.0);
    assert_eq!(clean.emitters[0].emitter.lifetime, [0.5, 2.0]);
    assert_eq!(clean.emitters[0].offset, Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(clean.forces.drag, 0.0);
    let ParticleField::Attractor {
        center,
        strength,
        radius,
    } = clean.forces.field
    else {
        panic!("the field kind is kept");
    };
    assert_eq!(center, Vec3::ZERO);
    assert_eq!(strength, 0.0);
    assert!(radius > 0.0, "the radius stays in its positive range");
}

#[test]
fn an_effect_places_its_emitters_under_slots_after_the_component() {
    let entity = Entity::new(3);
    let effect = ParticleEffect {
        emitters: vec![
            ParticleEffectEmitter::default(),
            ParticleEffectEmitter {
                offset: Vec3::new(0.0, 2.0, 0.0),
                ..Default::default()
            },
        ],
        forces: ParticleForces {
            wind: Vec3::X,
            ..Default::default()
        },
    };
    let mut out = vec![EmitterInstance::placed(
        entity,
        ParticleEmitter::default(),
        Vec3::ZERO,
        Quat::IDENTITY,
    )];
    effect.extend_instances(entity, Vec3::new(1.0, 0.0, 0.0), Quat::IDENTITY, &mut out);
    assert_eq!(out.len(), 3);
    assert_eq!(
        out[0].forces, None,
        "the component emitter keeps frame forces"
    );
    assert_eq!(out[1].slot, 1);
    assert_eq!(out[2].slot, 2);
    assert_eq!(out[2].origin, Vec3::new(1.0, 2.0, 0.0));
    assert_eq!(out[1].forces, Some(effect.forces));
    assert_eq!(out[2].forces, Some(effect.forces));
}

/// Distinct effective forces get distinct simulation states, while emitters
/// sharing one force set share a state; an empty frame clears the pass.
#[test]
fn particle_states_group_emitters_by_forces() {
    use crate::gpu::ParticleStates;

    let emitter = |slot: u32| {
        EmitterInstance::placed(
            Entity::new(slot),
            ParticleEmitter::default(),
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .with_forces(ParticleForces {
            gravity: Vec3::new(0.0, -1.0 - slot as f32, 0.0),
            ..Default::default()
        })
    };
    let fire = ParticleForces {
        gravity: Vec3::Y,
        ..Default::default()
    };
    let rain = ParticleForces {
        gravity: Vec3::NEG_Y * 9.81,
        ..Default::default()
    };
    let mut states = ParticleStates::default();
    assert!(states.is_empty());

    states.update(
        &[
            (vec![emitter(0), emitter(1)], fire),
            (vec![emitter(2)], rain),
        ],
        1.0 / 60.0,
    );
    assert_eq!(
        states.groups_for_test(),
        vec![(fire, 2), (rain, 1)],
        "same forces share one list, different forces separate"
    );
    // Reordering the groups keeps each state's emitter count (continuity).
    states.update(
        &[(vec![emitter(2)], rain), (vec![emitter(0)], fire)],
        1.0 / 60.0,
    );
    assert_eq!(states.groups_for_test(), vec![(rain, 1), (fire, 1)]);
    states.update(&[], 1.0 / 60.0);
    assert!(states.is_empty());
    assert!(states.groups_for_test().is_empty());
}

/// A reference particle with a non-trivial look and `age`/`lifetime`.
fn curve_particle(age: f32, lifetime: f32) -> reference::SimParticle {
    reference::SimParticle {
        age,
        lifetime,
        size_start: 1.0,
        size_end: 3.0,
        color_start: Vec4::new(1.0, 0.0, 0.0, 1.0),
        color_end: Vec4::new(0.0, 0.0, 1.0, 0.0),
        ..reference::SimParticle::sentinel()
    }
}

#[test]
fn two_key_default_is_the_linear_endpoint_pair() {
    // Acceptance pin: no interior keys keeps the old endpoint mix, bit for
    // bit, on every route (size and each colour lane).
    let base = curve_particle(0.0, 4.0);
    for step in 0..=20 {
        let mut probe = base;
        probe.age = step as f32 * 0.2;
        let fraction = probe.age_fraction();
        let old_size = probe.size_start + (probe.size_end - probe.size_start) * fraction;
        assert_eq!(
            probe.size().to_bits(),
            old_size.to_bits(),
            "size at {fraction}"
        );
        let old_color = Vec4::new(
            probe.color_start.x + (probe.color_end.x - probe.color_start.x) * fraction,
            probe.color_start.y + (probe.color_end.y - probe.color_start.y) * fraction,
            probe.color_start.z + (probe.color_end.z - probe.color_start.z) * fraction,
            probe.color_start.w + (probe.color_end.w - probe.color_start.w) * fraction,
        );
        assert_eq!(
            probe.color().to_array().map(f32::to_bits),
            old_color.to_array().map(f32::to_bits),
            "colour at {fraction}"
        );
    }
}

#[test]
fn multi_key_curve_bends_the_profile_between_its_keys() {
    let mut particle = curve_particle(0.0, 1.0);
    particle.curve = LookCurve::from_keys(&[ParticleCurveKey {
        time: 0.5,
        size: 0.0,
        color: Vec4::new(0.0, 1.0, 0.0, 1.0),
    }]);
    // At the interior key the profile is exactly the key.
    particle.age = 0.5;
    assert_eq!(particle.size(), 0.0);
    assert_eq!(particle.color(), Vec4::new(0.0, 1.0, 0.0, 1.0));
    // Halfway from the start endpoint to the key: not the linear endpoint
    // value (which would be 2.0 at t = 0.25).
    particle.age = 0.25;
    assert_eq!(particle.size(), 0.5);
    assert_eq!(particle.color(), Vec4::new(0.5, 0.5, 0.0, 1.0));
    assert_ne!(
        particle.size(),
        particle.size_start + (particle.size_end - particle.size_start) * 0.25
    );
    // Past the key the profile heads to the end endpoint.
    particle.age = 0.75;
    assert_eq!(particle.size(), 1.5);
}

#[test]
fn curve_sanitizes_orders_clamps_and_caps() {
    let emitter = ParticleEmitter {
        curve: vec![
            ParticleCurveKey {
                time: 0.9,
                size: -1.0,
                color: Vec4::new(-1.0, f32::NAN, 2.0, 1.0),
            },
            ParticleCurveKey {
                time: f32::NAN,
                size: 1.0,
                color: Vec4::ONE,
            },
            ParticleCurveKey {
                time: 0.2,
                size: 2.0,
                color: Vec4::ONE,
            },
            ParticleCurveKey {
                time: 0.2,
                size: 3.0,
                color: Vec4::ONE,
            },
            ParticleCurveKey {
                time: 1.5,
                size: 4.0,
                color: Vec4::ONE,
            },
            ParticleCurveKey {
                time: 0.5,
                size: 5.0,
                color: Vec4::ONE,
            },
        ],
        ..Default::default()
    }
    .sanitized();
    let times: Vec<f32> = emitter.curve.iter().map(|key| key.time).collect();
    assert_eq!(
        times,
        vec![0.2, 0.5, 0.9],
        "the non-finite time (0) and the clamped endpoint (1) are dropped, the list is ordered, deduplicated and capped"
    );
    assert_eq!(emitter.curve[0].size, 2.0, "the first key at a time wins");
    assert_eq!(emitter.curve[2].size, 0.0, "a negative size clamps");
    assert_eq!(
        emitter.curve[2].color,
        Vec4::new(0.0, 0.0, 2.0, 1.0),
        "negative lanes clamp, HDR is kept, NaN degrades"
    );
    assert_eq!(LookCurve::from_keys(&emitter.curve).count, 3);
}

#[test]
fn curve_caps_at_the_record_capacity() {
    use ornis_gpu_abi::particles::MAX_CURVE_KEYS;
    let keys: Vec<ParticleCurveKey> = (1..=6)
        .map(|index| ParticleCurveKey {
            time: index as f32 * 0.1,
            size: index as f32,
            color: Vec4::ONE,
        })
        .collect();
    let curve = LookCurve::from_keys(&keys);
    assert_eq!(curve.count, MAX_CURVE_KEYS, "the record has a fixed region");
    let times: Vec<f32> = curve.keys().iter().map(|key| key.time).collect();
    assert_eq!(
        times,
        vec![0.1, 0.2, 0.3, 0.4],
        "the earliest keys by time survive the cap"
    );
}
