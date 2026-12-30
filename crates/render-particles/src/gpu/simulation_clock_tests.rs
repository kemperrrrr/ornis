//! The simulation clock over runs long enough to exhaust `f32` precision.

use super::ParticleState;
use crate::ParticleField;
use ornis_gpu_abi::particles as abi;

/// Start of the measured steps: `2^17` seconds, where an `f32` clock
/// distinguishes only `0.015625` s.
const START: f64 = 131_072.0;

fn pack(state: &ParticleState) -> f64 {
    let camera = super::ParticleCamera::from_matrices(
        glam::Mat4::IDENTITY.to_cols_array_2d(),
        glam::Mat4::IDENTITY.to_cols_array_2d(),
        [0.0; 4],
    );
    let params = super::frame_params(state, 1, 0.0, 0, 0.0, &camera, state.tile_table());
    assert_eq!(params.lane(abi::COL_FIELD_PARAMS, abi::LANE_W), 0.0);
    let fraction = params.lane(abi::COL_ANGULAR, abi::LANE_EVOLUTION_FRACTION);
    let cell = params
        .lane(abi::COL_ANGULAR, abi::LANE_EVOLUTION_CELL)
        .to_bits();
    f64::from(cell) + f64::from(fraction)
}

fn advance(state: &mut ParticleState, dt: f32) {
    state.generation += 1;
    state.simulation_dt = dt;
    super::advance_simulation_clock(state);
}

#[test]
fn long_run_keeps_adjacent_simulation_steps_distinct() {
    let mut state = ParticleState::default();
    state.settings.field = ParticleField::Turbulence {
        center: glam::Vec3::ZERO,
        strength: 2.0,
        frequency: 1.2,
        octaves: 3,
        evolution: 0.75,
    };
    // Maximum frame delta reaches the long-run point first; the initial
    // recording starts the clock at zero, so one extra call is needed.
    for _ in 0..=524_288 {
        advance(&mut state, 0.25);
    }
    assert_eq!(state.simulation_time, START);

    let dt = 1.0_f32 / 60.0;
    let mut old_clock = START as f32;
    let mut previous = pack(&state);
    let mut previous_time = state.simulation_time;
    let mut max_error = 0.0_f64;
    // The first step below records a new generation, which adds the
    // previous generation's delta (0.25 s); give that previous generation
    // the small delta the test measures.
    state.timed_dt = dt;
    for _ in 0..120 {
        advance(&mut state, dt);
        let current = pack(&state);
        let clock_step = state.simulation_time - previous_time;
        let field_step = current - previous;
        assert!(
            (clock_step - f64::from(dt)).abs() < 1.0e-9,
            "clock step {clock_step} differs from dt {dt}"
        );
        let error = (field_step - 0.75 * f64::from(dt)).abs();
        max_error = max_error.max(error);
        assert!(
            field_step > 0.0 && error < 2.0e-7,
            "packed GPU step {field_step} differs from dt-driven shift"
        );
        old_clock += dt;
        previous = current;
        previous_time = state.simulation_time;
    }
    let old_error = (f64::from(old_clock) - state.simulation_time).abs();
    std::println!(
        "long-run clock: time {}, max packed step error {max_error:e}, old f32 clock error after 120 steps {old_error:e} s",
        state.simulation_time
    );
    assert!(
        old_error > f64::from(dt),
        "an f32 clock would drift by more than a frame: {old_error}"
    );
}
