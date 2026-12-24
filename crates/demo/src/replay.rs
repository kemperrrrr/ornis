//! Replaying a demo without a network, optionally verifying every tick.
//!
//! Replay is the headless half of `docs/networking-design.md` §4.3: it
//! applies each recorded [`InputBundle`](crate::InputBundle) to the world's
//! [`InputState`] and advances exactly one fixed step per frame through
//! [`Engine::run_fixed_step`](ornis_core::Engine::run_fixed_step). With
//! [`ReplayOptions::verify`] the recomputed per-tick digest must equal the
//! recorded checksum, and the footer must agree with what actually ran.

use ornis_core::{ComponentRegistry, Engine, InputState};

use crate::{Demo, DemoError, digest_tick, digest_world};

/// Replay switches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplayOptions {
    /// Compare the start digest, every per-tick digest and the footer.
    pub verify: bool,
}

/// What a replay actually produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayReport {
    /// Number of ticks executed.
    pub ticks: u64,
    /// Digest of the world after the last tick (the world's digest before
    /// the first tick when the demo is empty).
    pub final_digest: u64,
}

/// Replays `demo` on `engine`.
///
/// The caller reconstructs the starting state first (for example by loading
/// the scene the header references and configuring `engine`'s
/// [`FixedTime`](ornis_core::FixedTime) step to match
/// `demo.header.tick_rate`; `tick_rate` is informational here because
/// `DemoHeader::default` leaves it at `0` and `Engine` steps whatever fixed
/// delta was configured). With verification on, a mismatch of the starting
/// state against the recorded start digest is an error before any tick runs.
///
/// # Errors
/// [`DemoError::UnknownVersion`] for an in-memory document of another
/// version, [`DemoError::MissingStore`] without an ECS store,
/// [`DemoError::MissingInput`] without an input resource,
/// [`DemoError::StartStateMismatch`] when the world is not the recorded
/// start state, [`DemoError::TickMismatch`] when a step runs on another tick
/// than the frame says, [`DemoError::DigestMismatch`] on a state divergence
/// and [`DemoError::FooterMismatch`] when the footer disagrees with the run.
pub fn replay(
    demo: &Demo,
    engine: &mut Engine,
    registry: &ComponentRegistry,
    options: ReplayOptions,
) -> Result<ReplayReport, DemoError> {
    demo.validate_version()?;
    let store = engine.world().store().ok_or(DemoError::MissingStore)?;
    let mut final_digest = if options.verify || demo.frames.is_empty() {
        digest_world(store, registry)
    } else {
        0
    };
    if options.verify && final_digest != demo.header.start_digest {
        return Err(DemoError::StartStateMismatch {
            expected: demo.header.start_digest,
            actual: final_digest,
        });
    }
    let last_index = demo.frames.len().saturating_sub(1);
    for (index, frame) in demo.frames.iter().enumerate() {
        let input = engine
            .world_mut()
            .resources_mut()
            .get_mut::<InputState>()
            .ok_or(DemoError::MissingInput)?;
        frame.input.apply(input);
        let tick = engine.run_fixed_step();
        if tick != frame.tick {
            return Err(DemoError::TickMismatch {
                frame: index,
                expected: frame.tick.get(),
                actual: tick.get(),
            });
        }
        if options.verify || index == last_index {
            let store = engine.world().store().ok_or(DemoError::MissingStore)?;
            let digest = digest_tick(store, registry, tick.get(), &frame.input);
            if options.verify && digest != frame.digest {
                return Err(DemoError::DigestMismatch {
                    tick: tick.get(),
                    expected: frame.digest,
                    actual: digest,
                });
            }
            final_digest = digest;
        }
    }
    if options.verify {
        verify_footer(demo, final_digest)?;
    }
    Ok(ReplayReport {
        ticks: demo.frames.len() as u64,
        final_digest,
    })
}

/// Checks the footer against the replayed journal.
fn verify_footer(demo: &Demo, final_digest: u64) -> Result<(), DemoError> {
    let checks = [
        (
            "tick_count",
            demo.footer.tick_count,
            demo.frames.len() as u64,
        ),
        ("final_digest", demo.footer.final_digest, final_digest),
    ];
    for (field, expected, actual) in checks {
        if expected != actual {
            return Err(DemoError::FooterMismatch {
                field,
                expected,
                actual,
            });
        }
    }
    Ok(())
}
