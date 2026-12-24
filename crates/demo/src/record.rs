//! Recording a running fixed-step session into a demo journal.
//!
//! The recorder is the host-side half of `docs/networking-design.md`
//! §4.3: a host that steps its simulation through
//! [`Engine::run_fixed_step`](ornis_core::Engine::run_fixed_step) calls
//! [`DemoRecorder::record_step`] once per tick, and stops with
//! [`DemoRecorder::finish`]. Live frame loops that slice ticks through
//! `run_frame` are not recorded here: the journal is one input bundle per
//! tick, with no frame boundaries (design §4.4 п.5).

use ornis_core::{ComponentRegistry, Engine, InputState, SmartStore, Tick};

use crate::{Demo, DemoError, DemoFrame, DemoHeader, InputBundle, digest_tick, digest_world};

/// Builds a [`Demo`] from a session running one fixed step at a time.
///
/// Recording starts from a world state: the digest of that state is pinned
/// in the header, and replay refuses to run when its reconstructed world
/// does not match. Recording must start at the beginning of a session
/// (tick 0); replay reports a tick mismatch for journals recorded later.
#[derive(Debug, Clone)]
pub struct DemoRecorder {
    header: DemoHeader,
    frames: Vec<DemoFrame>,
}

impl DemoRecorder {
    /// Starts recording; `header.start_digest` is replaced by the digest of
    /// `store`'s current state.
    // qual:api — host entry point; in-tree callers are the integration tests.
    pub fn start(mut header: DemoHeader, store: &SmartStore, registry: &ComponentRegistry) -> Self {
        header.start_digest = digest_world(store, registry);
        Self {
            header,
            frames: Vec::new(),
        }
    }

    /// Runs one fixed tick and records the input it saw plus the resulting
    /// state digest.
    ///
    /// The caller sets [`InputState`] before the call, exactly like the live
    /// host does between frames. Returns the tick the engine ran.
    ///
    /// # Errors
    /// [`DemoError::MissingStore`] when the engine's world has no component
    /// store and [`DemoError::MissingInput`] when it has no input resource.
    /// Both preconditions are checked before stepping the engine.
    // qual:api — host entry point; in-tree callers are the integration tests.
    pub fn record_step(
        &mut self,
        engine: &mut Engine,
        registry: &ComponentRegistry,
    ) -> Result<Tick, DemoError> {
        if engine.world().store().is_none() {
            return Err(DemoError::MissingStore);
        }
        let input = engine
            .world()
            .resources()
            .get::<InputState>()
            .map(InputBundle::capture)
            .ok_or(DemoError::MissingInput)?;
        let tick = engine.run_fixed_step();
        let store = engine.world().store().ok_or(DemoError::MissingStore)?;
        let digest = digest_tick(store, registry, tick.get(), &input);
        self.frames.push(DemoFrame {
            tick,
            input,
            digest,
        });
        Ok(tick)
    }

    /// Stops recording and returns the journal; the footer repeats the last
    /// frame's digest and the tick count.
    ///
    /// While the session runs the journal is buffered in memory; the host
    /// writes it with [`Demo::save`] after stopping.
    pub fn finish(self) -> Demo {
        let mut demo = Demo::new(self.header);
        for frame in self.frames {
            demo.push_frame(frame);
        }
        demo
    }
}
