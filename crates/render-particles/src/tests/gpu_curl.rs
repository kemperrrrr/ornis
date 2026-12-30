//! GPU parity of the curl-noise turbulence field.

use glam::Vec3;
use ornis_gpu_abi::particles as abi;

use super::ParticleEmitter;
use super::ParticleField;
use super::ParticleSettings;
use super::ParticleState;
use super::camera_uniform;
use super::depth_texture;
use super::instance;
use super::particle_camera;
use super::read_list;
use super::run_frames;
use super::target_texture;
use super::try_headless_device;
use crate::reference::simulate;

/// Largest GPU/CPU position drift accepted by the parity gate.
///
/// The measured drift on llvmpipe is below `1e-8` (about `7.5e-9`), so
/// `1e-5` leaves three orders of magnitude of headroom while still catching
/// a real divergence of the two implementations.
const MAX_PARITY_DRIFT: f32 = 1.0e-5;

#[test]
fn gpu_parity_particles_follow_curl_noise() {
    // qual:allow(dry, fragment) reason: "the parity test opens the device, runs the frame loop and decodes the readback in one linear GPU sequence"
    let Some((device, queue)) = try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        max_particles: 256,
        seed: 13,
        ..Default::default()
    };
    let placed = instance(emitter);
    let camera = particle_camera(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let frames = 8;
    for octaves in 1..=4 {
        let settings = ParticleSettings {
            dt: 1.0 / 60.0,
            gravity: Vec3::ZERO,
            field: ParticleField::Turbulence {
                center: Vec3::new(0.25, -0.5, 0.75),
                strength: 2.5,
                frequency: 1.2,
                octaves,
                evolution: 0.75,
            },
            ..Default::default()
        };
        let mut state = ParticleState::default();
        run_frames(
            &device,
            &queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
            &placed,
            settings,
            frames,
        );
        let capacity = state.gpu().expect("particle gpu resources").capacity();
        let (words, count) = read_list(&device, &queue, &state);
        let mut records: Vec<(u32, Vec3)> = (0..count as usize)
            .map(|index| {
                let base = index * abi::RECORD_WORDS as usize;
                (
                    words[base + abi::BIRTH as usize].to_bits(),
                    Vec3::new(words[base], words[base + 1], words[base + 2]),
                )
            })
            .collect();
        records.sort_by_key(|record| record.0);
        let mut expected = simulate(
            &placed.emitter,
            placed.origin,
            placed.direction,
            settings,
            camera.position,
            camera.forward,
            capacity,
            frames,
        );
        expected.sort_by_key(|particle| particle.birth);
        assert_eq!(records.len(), expected.len(), "live count matches");
        assert!(!expected.is_empty(), "the emitter spawned");
        let mut max_drift = 0.0_f32;
        for (record, particle) in records.iter().zip(expected.iter()) {
            assert_eq!(record.0, particle.birth, "same birth ids after sorting");
            let drift = (record.1 - particle.position).length();
            max_drift = max_drift.max(drift);
            assert!(
                drift < MAX_PARITY_DRIFT,
                "octaves {octaves}: birth {} drifted by {drift}: {:?} vs {:?}",
                record.0,
                record.1,
                particle.position
            );
        }
        std::println!("parity octaves {octaves}: max drift {max_drift:e}");
    }
}

/// Runs `frames` frames of the parity scene and returns the written list
/// words with the live count.
fn run_parity_scene(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frames: u32,
    evolution: f32,
    repeat_record: bool,
) -> (Vec<f32>, u32) {
    let emitter = ParticleEmitter {
        spawn_rate: 60.0,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        max_particles: 256,
        seed: 13,
        ..Default::default()
    };
    let placed = instance(emitter);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        field: ParticleField::Turbulence {
            center: Vec3::new(0.25, -0.5, 0.75),
            strength: 2.5,
            frequency: 1.2,
            octaves: 3,
            evolution,
        },
        ..Default::default()
    };
    let camera = particle_camera(&camera_uniform());
    let (_target, target_view) = target_texture(device);
    let (_depth, depth_view) = depth_texture(device);
    let mut state = ParticleState::default();
    for _ in 0..frames {
        state.update(std::slice::from_ref(&placed), settings);
        super::submit_frame(
            device,
            queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
        if repeat_record {
            super::submit_frame(
                device,
                queue,
                &mut state,
                &camera,
                &depth_view,
                &target_view,
            );
        }
    }
    read_list(device, queue, &state)
}

#[test]
fn gpu_curl_noise_is_deterministic_and_follows_the_simulation_clock() {
    let Some((device, queue)) = try_headless_device() else {
        return;
    };
    let frames = 12;
    let (first, count) = run_parity_scene(&device, &queue, frames, 0.75, false);
    let (second, second_count) = run_parity_scene(&device, &queue, frames, 0.75, false);
    assert_eq!(count, second_count, "same live count on a rerun");
    assert!(count > 0, "the emitter spawned");
    let bits = |words: &[f32]| {
        words
            .iter()
            .map(|word| word.to_bits())
            .collect::<Vec<u32>>()
    };
    assert_eq!(
        bits(&first),
        bits(&second),
        "two runs of the same evolving curl noise are bit-identical"
    );

    let (repeated, repeated_count) = run_parity_scene(&device, &queue, frames, 0.75, true);
    assert_eq!(count, repeated_count, "same live count when recorded twice");
    assert_eq!(
        bits(&first),
        bits(&repeated),
        "recording a generation twice neither advances the simulation clock nor the list"
    );

    let (still, _) = run_parity_scene(&device, &queue, frames, 0.0, false);
    let moved = first
        .iter()
        .zip(still.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f32, f32::max);
    assert!(
        moved > 1.0e-4,
        "evolution changes the trajectories against a static field: {moved}"
    );
}

/// Late simulation start, beyond `2^17` seconds.
const LATE_START: f64 = 131_072.375;
/// Number of frames simulated by the late parity test.
const LATE_FRAMES: u32 = 12;

/// Start, 1/16 s before the whole cells of an evolution rate of 1 wrap from
/// `u32::MAX` to 0. The simulated frames cross that boundary.
const WRAP_START: f64 = 4_294_967_296.0 - 0.0625;

/// Runs a burst of particles from a late simulation time `start` on the GPU
/// and returns their positions sorted by birth.
fn late_gpu_run(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    placed: &crate::EmitterInstance,
    settings: ParticleSettings,
    start: f64,
) -> Vec<Vec3> {
    let camera = particle_camera(&camera_uniform());
    let (_target, target_view) = target_texture(device);
    let (_depth, depth_view) = depth_texture(device);
    let mut state = ParticleState::default();
    crate::gpu::start_clock_at(&mut state, start);
    for _ in 0..LATE_FRAMES {
        state.update(std::slice::from_ref(placed), settings);
        super::submit_frame(
            device,
            queue,
            &mut state,
            &camera,
            &depth_view,
            &target_view,
        );
    }
    let (words, count) = read_list(device, queue, &state);
    let mut records: Vec<(u32, Vec3)> = (0..count as usize)
        .map(|index| {
            let base = index * abi::RECORD_WORDS as usize;
            (
                words[base + abi::BIRTH as usize].to_bits(),
                Vec3::new(words[base], words[base + 1], words[base + 2]),
            )
        })
        .collect();
    records.sort_by_key(|record| record.0);
    records.into_iter().map(|record| record.1).collect()
}

/// Compares the GPU with the reference for runs starting at `start`, once
/// per evolution rate.
fn assert_parity_from(start: f64, evolutions: [f32; 2]) {
    let Some((device, queue)) = try_headless_device() else {
        return;
    };
    let emitter = ParticleEmitter {
        spawn_rate: 120.0,
        burst: 4,
        lifetime: [5.0, 5.0],
        speed: [0.5, 0.5],
        size: [0.1, 0.1],
        max_particles: 256,
        seed: 13,
        ..Default::default()
    };
    let placed = instance(emitter);
    let camera = particle_camera(&camera_uniform());
    for evolution in evolutions {
        let settings = ParticleSettings {
            dt: 1.0 / 60.0,
            gravity: Vec3::ZERO,
            field: ParticleField::Turbulence {
                center: Vec3::new(0.25, -0.5, 0.75),
                strength: 2.5,
                frequency: 1.2,
                octaves: 3,
                evolution,
            },
            ..Default::default()
        };
        let actual = late_gpu_run((&device, &queue), &placed, settings, start);
        let again = late_gpu_run((&device, &queue), &placed, settings, start);
        assert_eq!(actual, again, "late run is deterministic");

        let clean = placed.emitter.sanitized();
        let clean_settings = settings.sanitized();
        let input = crate::reference::SpawnInput::new(
            &clean,
            placed.origin,
            placed.direction,
            camera.position,
            camera.forward,
        );
        let env = crate::reference::StepEnv::new(clean_settings, camera.position, camera.forward);
        let mut runtime = crate::EmitterRuntime::default();
        let mut expected: Vec<crate::reference::SimParticle> = Vec::new();
        let mut time = start;
        for _ in 0..LATE_FRAMES {
            for particle in &mut expected {
                crate::reference::integrate_at_time(particle, &env, time);
            }
            let batch = runtime.advance(&clean, clean_settings.dt);
            for index in 0..batch.count {
                expected.push(crate::reference::spawn(
                    &input,
                    batch.first_birth.wrapping_add(index),
                ));
            }
            time += f64::from(clean_settings.dt);
        }
        expected.sort_by_key(|particle| particle.birth);
        assert!(!expected.is_empty());
        assert_eq!(actual.len(), expected.len());
        let mut max_drift = 0.0_f32;
        for (gpu, cpu) in actual.iter().zip(expected.iter()) {
            max_drift = max_drift.max((*gpu - cpu.position).length());
        }
        std::println!("late parity at {start} s, evolution {evolution}: max drift {max_drift:e}");
        assert!(
            max_drift < MAX_PARITY_DRIFT,
            "late GPU run drifted by {max_drift} at evolution {evolution}"
        );
    }
}

#[test]
fn gpu_curl_noise_matches_the_reference_after_a_long_run() {
    assert_parity_from(LATE_START, [0.75, -0.9]);
}

#[test]
fn gpu_curl_noise_matches_the_reference_across_the_u32_cell_wrap() {
    use crate::params::EvolutionShift;
    for evolution in [1.0_f32, 4.0] {
        let first = EvolutionShift::new(evolution, WRAP_START);
        // With evolution 1 and 4 the shift starts just before 2^32 and 2^34
        // respectively.
        assert_eq!(
            first.cell,
            u32::MAX,
            "starts in the last cell at {evolution}"
        );
        let end = WRAP_START + f64::from(LATE_FRAMES) * f64::from(1.0_f32 / 60.0);
        let last = EvolutionShift::new(evolution, end);
        assert_eq!(last.cell, 0, "ends in cell 0 at {evolution}");
    }
    assert_parity_from(WRAP_START, [1.0, 4.0]);
}
