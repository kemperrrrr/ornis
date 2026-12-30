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
    let h = 1.0e-3;
    let mut overall = 0.0_f32;
    for octaves in 1..=4 {
        for (evolution, time) in [(0.0, 0.0), (0.9, 0.8), (0.9, 3.7)] {
            let field = turbulence_at(Vec3::new(0.25, -0.5, 0.75), 3.0, 1.3, octaves, evolution);
            let mut max_divergence = 0.0_f32;
            let mut max_magnitude = 0.0_f32;
            for point in sample_points() {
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
            std::println!(
                "divergence octaves {octaves} evolution {evolution} time {time}: max|div| {max_divergence}, max|F| {max_magnitude}"
            );
            assert!(
                max_magnitude > 0.05,
                "the field is non-zero: {max_magnitude}"
            );
            assert!(
                max_divergence < MAX_DIVERGENCE,
                "curl noise has no divergence at octaves {octaves}, evolution {evolution}, time {time}: {max_divergence}"
            );
            overall = overall.max(max_divergence);
        }
    }
    std::println!("divergence overall max|div| {overall}");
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
fn turbulence_evolution_uses_the_simulation_time() {
    let field = turbulence_at(Vec3::ZERO, 2.0, 1.2, 2, 0.9);
    let settings = ParticleSettings {
        dt: 1.0 / 60.0,
        gravity: Vec3::ZERO,
        field,
        ..Default::default()
    };
    let mut env = reference::StepEnv::new(settings, Vec3::ZERO, Vec3::NEG_Z);
    let young = super::free_particle(Vec3::new(0.4, -0.2, 0.7), Vec3::ZERO);
    let mut old = young;
    old.age = 3.0;
    let mut young_now = young;
    let mut old_now = old;
    reference::integrate(&mut young_now, &env);
    reference::integrate(&mut old_now, &env);
    assert_eq!(
        young_now.velocity, old_now.velocity,
        "particles of different ages see one field at one simulation time"
    );
    env.time = 3.0;
    let mut young_later = young;
    reference::integrate(&mut young_later, &env);
    assert!(
        (young_later.velocity - young_now.velocity).length() > 1.0e-4,
        "the simulation time changes the field: {} vs {}",
        young_later.velocity,
        young_now.velocity
    );
}

/// Points of the divergence sample, away from the field centre.
fn sample_points() -> [Vec3; 8] {
    [
        Vec3::new(-0.7, 0.3, 0.4),
        Vec3::new(0.2, -0.8, 1.1),
        Vec3::new(1.4, 0.6, -0.9),
        Vec3::new(-1.2, -1.5, 2.1),
        Vec3::new(0.9, 1.3, 0.2),
        Vec3::new(-0.3, -0.4, -1.6),
        Vec3::new(2.0, -0.1, 0.8),
        Vec3::new(0.5, 2.2, -0.5),
    ]
}

/// Largest numerical divergence accepted from the central differences.
const MAX_DIVERGENCE: f32 = 2.0e-3;

/// Counts of the twelve gradient directions of the CPU reference over the
/// lattice sample, as shares. The reference keeps its own copy of the
/// kernel's gradient choice, so the test checks that copy too.
#[test]
fn reference_gradient_directions_are_evenly_distributed() {
    let (shares, worst) = gradient_direction_shares();
    std::println!("reference gradient shares: {shares:?}, worst deviation {worst}");
    assert!(
        worst < 0.05,
        "reference gradient directions are skewed: {shares:?}"
    );
}

/// Lattice points per axis of the distribution sample.
const SHARE_SIDE: i32 = 58;
/// Potential channels of the curl noise.
const SHARE_CHANNELS: u32 = 3;
/// Gradient directions: three zero lanes times four sign pairs.
const DIRECTIONS: usize = 12;

/// Index `0..12` of a gradient: the zero lane times four plus the two sign
/// bits of the other lanes.
fn direction_index(g: Vec3) -> usize {
    let zero = if g.x == 0.0 {
        0
    } else if g.y == 0.0 {
        1
    } else {
        2
    };
    let lanes = [g.x, g.y, g.z];
    let signs: Vec<bool> = lanes
        .iter()
        .enumerate()
        .filter(|(lane, _)| *lane != zero)
        .map(|(_, value)| *value == crate::reference_curl::DIAGONAL)
        .collect();
    let bits = signs
        .iter()
        .enumerate()
        .fold(0usize, |bits, (bit, set)| bits | (usize::from(*set) << bit));
    zero * 4 + bits
}

/// Shares of the twelve gradient directions over a lattice sample of
/// `58^3` points in each of the three potential channels, and the largest
/// relative deviation of one share from `1/12`.
pub(crate) fn gradient_direction_shares() -> ([f64; 12], f64) {
    let mut counts = [0u64; DIRECTIONS];
    let mut total = 0u64;
    let points = (0..SHARE_CHANNELS).flat_map(|channel| {
        (0..SHARE_SIDE).flat_map(move |z| {
            (0..SHARE_SIDE).flat_map(move |y| (0..SHARE_SIDE).map(move |x| (x, y, z, channel)))
        })
    });
    for (x, y, z, channel) in points {
        counts[direction_index(crate::reference_curl::gradient(
            crate::reference_curl::lattice_hash(x, y, z, channel),
        ))] += 1;
        total += 1;
    }
    let expected = total as f64 / DIRECTIONS as f64;
    let mut shares = [0.0f64; DIRECTIONS];
    let mut worst = 0.0f64;
    for (share, count) in shares.iter_mut().zip(counts.iter()) {
        *share = *count as f64 / total as f64;
        worst = worst.max((*count as f64 / expected - 1.0).abs());
    }
    (shares, worst)
}

#[test]
fn evolution_shift_crosses_lattice_cells_continuously() {
    let point = Vec3::new(0.6, -0.4, 1.1);
    let evaluate = |time: f64, evolution: f32| {
        let shift = crate::params::EvolutionShift::new(evolution, time);
        crate::reference_curl::turbulence(point, 2.0, 1.2, 3, shift.fraction, shift.cell)
    };
    for evolution in [1.0_f32, -1.0, 0.75] {
        for cell in [1.0_f64, 7.0, 131_072.0] {
            let boundary = cell / f64::from(evolution).abs();
            let before = evaluate(boundary - 1.0e-5, evolution);
            let after = evaluate(boundary + 1.0e-5, evolution);
            assert!(
                (before - after).length() < 1.0e-3,
                "field jumped across a cell boundary at evolution {evolution}: {before} vs {after}"
            );
        }
    }

    // The whole cells wrap from `u32::MAX` to 0, as the 32-bit lattice hash does.
    let wrap = 4_294_967_296.0_f64;
    let before_shift = crate::params::EvolutionShift::new(1.0, wrap - 1.0e-5);
    let after_shift = crate::params::EvolutionShift::new(1.0, wrap + 1.0e-5);
    assert_eq!(before_shift.cell, u32::MAX);
    assert_eq!(after_shift.cell, 0);
    // On the z = 0 plane the sampled lattice index wraps at the same instant.
    let aligned = Vec3::new(point.x, point.y, 0.0);
    for sample in [point, aligned] {
        let at = |shift: crate::params::EvolutionShift| {
            crate::reference_curl::turbulence(sample, 2.0, 1.2, 3, shift.fraction, shift.cell)
        };
        let before = at(before_shift);
        let after = at(after_shift);
        let difference = (before - after).length();
        std::println!(
            "u32 wrap at {sample}: cell {} -> {}, before {before}, after {after}, difference {difference:e}",
            before_shift.cell,
            after_shift.cell
        );
        assert!(
            difference < 1.0e-3,
            "field jumped across the u32 wrap: {before} vs {after}"
        );
    }
}
