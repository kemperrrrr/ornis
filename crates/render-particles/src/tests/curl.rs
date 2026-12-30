//! Curl-noise turbulence tests: divergence, non-periodicity, octaves and time.

use glam::Vec3;

use crate::ParticleField;
use crate::ParticleSettings;
use crate::reference;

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
fn curl_noise_is_divergence_free() {
    let field = turbulence_at(Vec3::new(0.25, -0.5, 0.75), 3.0, 1.3, 3, 0.7);
    let time = 0.8;
    let h = 1.0e-3;
    let mut max_divergence = 0.0_f32;
    let mut max_magnitude = 0.0_f32;
    for point in [
        Vec3::new(-0.7, 0.3, 0.4),
        Vec3::new(0.2, -0.8, 1.1),
        Vec3::new(1.4, 0.6, -0.9),
        Vec3::new(-1.2, -1.5, 2.1),
    ] {
        let center = reference::field_acceleration_at(point, field, time);
        max_magnitude = max_magnitude.max(center.length());
        let dx = (reference::field_acceleration_at(point + Vec3::X * h, field, time).x
            - reference::field_acceleration_at(point - Vec3::X * h, field, time).x)
            / (2.0 * h);
        let dy = (reference::field_acceleration_at(point + Vec3::Y * h, field, time).y
            - reference::field_acceleration_at(point - Vec3::Y * h, field, time).y)
            / (2.0 * h);
        let dz = (reference::field_acceleration_at(point + Vec3::Z * h, field, time).z
            - reference::field_acceleration_at(point - Vec3::Z * h, field, time).z)
            / (2.0 * h);
        max_divergence = max_divergence.max((dx + dy + dz).abs());
    }
    assert!(
        max_magnitude > 0.05,
        "the field is non-zero: {max_magnitude}"
    );
    assert!(
        max_divergence < 1.0e-2,
        "curl noise has no divergence: {max_divergence}"
    );
}

#[test]
fn curl_noise_is_not_periodic_along_any_axis() {
    let field = turbulence_at(Vec3::ZERO, 2.0, 1.0, 1, 0.0);
    let base = Vec3::new(0.37, -0.62, 0.81);
    let reference_value = reference::field_acceleration(base, field);
    let shifts = [1.0, 2.0, 3.0, std::f32::consts::TAU];
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for shift in shifts {
            let shifted = reference::field_acceleration(base + axis * shift, field);
            let difference = (shifted - reference_value).length();
            assert!(
                difference > 1.0e-3,
                "axis {axis} repeated at shift {shift}: difference {difference}"
            );
        }
    }
}

#[test]
fn curl_noise_exposes_octaves_and_time_evolution() {
    let point = Vec3::new(0.6, -0.4, 1.1);
    let one_octave = turbulence_at(Vec3::ZERO, 2.0, 1.2, 1, 0.0);
    let three_octaves = turbulence_at(Vec3::ZERO, 2.0, 1.2, 3, 0.0);
    let a = reference::field_acceleration(point, one_octave);
    let b = reference::field_acceleration(point, three_octaves);
    assert!(
        (a - b).length() > 1.0e-3,
        "additional octaves change the field: {a} vs {b}"
    );

    let static_field = turbulence_at(Vec3::ZERO, 2.0, 1.2, 2, 0.0);
    assert_eq!(
        reference::field_acceleration_at(point, static_field, 0.0),
        reference::field_acceleration_at(point, static_field, 5.0),
        "zero evolution keeps the field static"
    );
    let evolving = turbulence_at(Vec3::ZERO, 2.0, 1.2, 2, 0.9);
    let early = reference::field_acceleration_at(point, evolving, 0.0);
    let late = reference::field_acceleration_at(point, evolving, 5.0);
    assert!(
        (early - late).length() > 1.0e-3,
        "evolution changes the field with time: {early} vs {late}"
    );
    assert_eq!(
        reference::field_acceleration(point, evolving),
        early,
        "the static entry point evaluates time zero"
    );
}

#[test]
fn turbulence_evolution_uses_the_particle_age() {
    let field = turbulence_at(Vec3::ZERO, 2.0, 1.2, 2, 0.9);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        field,
        ..Default::default()
    };
    let env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let mut young = super::free_particle(Vec3::new(0.4, -0.2, 0.7), Vec3::ZERO);
    let mut old = young;
    old.age = 3.0;
    reference::integrate(&mut young, &env);
    reference::integrate(&mut old, &env);
    assert!(
        (young.velocity - old.velocity).length() > 1.0e-4,
        "different ages see different evolution: {} vs {}",
        young.velocity,
        old.velocity
    );
}
