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
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        field: ParticleField::Turbulence {
            center: Vec3::new(0.25, -0.5, 0.75),
            strength: 2.5,
            frequency: 1.2,
            octaves: 2,
            evolution: 0.75,
        },
        ..Default::default()
    };
    let camera = particle_camera(&camera_uniform());
    let (_target, target_view) = target_texture(&device);
    let (_depth, depth_view) = depth_texture(&device);
    let frames = 8;
    // qual:allow(dry, fragment) reason: "the parity test opens the device, runs the frame loop and decodes the readback in one linear GPU sequence"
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
    // qual:allow(dry, fragment) reason: "the parity test sorts records and runs the CPU reference in one linear readback sequence"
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
    for (record, particle) in records.iter().zip(expected.iter()) {
        assert_eq!(record.0, particle.birth, "same birth ids after sorting");
        let drift = (record.1 - particle.position).length();
        assert!(
            drift < 2.0e-3,
            "birth {} drifted by {drift}: {:?} vs {:?}",
            record.0,
            record.1,
            particle.position
        );
    }
}
