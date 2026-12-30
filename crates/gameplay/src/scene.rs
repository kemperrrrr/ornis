//! Game screen transitions: fade timing and loading phases.
//!
//! Provides the backend-neutral building blocks for switching between game
//! screens (main menu, active level, loading screen, game over) with smooth
//! fullscreen fades and typed state that survives level transitions.
//!
//! [`TransitionMachine`] is a pure, deterministic state machine driven by
//! frame deltas ([`Seconds`]): when idle its fade opacity is strictly zero
//! ([`Clamped01::ZERO`]) so the composite pass skips the fade branch and
//! leaves the frame bit-identical. Cross-level state is kept outside the
//! screen lifecycle (world resources in `ornis-app`), while screen-local
//! entities and resources are freed on exit.

use ornis_core::{Clamped01, Seconds};

/// Linear RGB color used by a fullscreen [`Transition::Fade`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeColor([f32; 3]);

impl FadeColor {
    /// Solid black (`[0.0, 0.0, 0.0]`), the default transition color.
    pub const BLACK: Self = Self([0.0, 0.0, 0.0]);
    /// Solid white (`[1.0, 1.0, 1.0]`).
    pub const WHITE: Self = Self([1.0, 1.0, 1.0]);

    /// Builds a fade color from linear RGB channels, clamping to `[0.0, 1.0]`.
    /// Non-finite channels are replaced with `0.0`.
    #[must_use]
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        let sanitize = |c: f32| {
            if c.is_finite() {
                c.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        Self([sanitize(r), sanitize(g), sanitize(b)])
    }

    /// Raw linear RGB array `[r, g, b]` in `[0.0, 1.0]`.
    #[must_use]
    pub const fn to_array(self) -> [f32; 3] {
        self.0
    }
}

impl Default for FadeColor {
    fn default() -> Self {
        Self::BLACK
    }
}

/// How one game screen transitions into another.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Transition {
    /// Immediate swap with no fullscreen fade.
    #[default]
    Instant,
    /// Smooth fullscreen fade-out, screen swap, optional hold, and fade-in.
    Fade {
        /// Fade-out duration before exiting the current screen.
        out_duration: Seconds,
        /// Optional pause at full fade opacity after swapping.
        hold_duration: Seconds,
        /// Fade-in duration after entering the next screen.
        in_duration: Seconds,
        /// Target fade color in linear RGB.
        color: FadeColor,
    },
}

impl Transition {
    /// Immediate transition with no fade.
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub const fn instant() -> Self {
        Self::Instant
    }

    /// Symmetric fade to black: `half_duration` out and `half_duration` in.
    #[must_use]
    pub const fn fade(half_duration: Seconds) -> Self {
        Self::Fade {
            out_duration: half_duration,
            hold_duration: Seconds::ZERO,
            in_duration: half_duration,
            color: FadeColor::BLACK,
        }
    }

    /// Fade to black with separate fade-out and fade-in durations.
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub const fn fade_black(out_duration: Seconds, in_duration: Seconds) -> Self {
        Self::Fade {
            out_duration,
            hold_duration: Seconds::ZERO,
            in_duration,
            color: FadeColor::BLACK,
        }
    }

    /// Fade toward `color` with separate fade-out and fade-in durations.
    #[must_use]
    pub const fn fade_color(color: FadeColor, out_duration: Seconds, in_duration: Seconds) -> Self {
        Self::Fade {
            out_duration,
            hold_duration: Seconds::ZERO,
            in_duration,
            color,
        }
    }

    /// Sets the hold duration at full fade opacity for a [`Transition::Fade`].
    /// Leaves [`Transition::Instant`] unchanged.
    #[must_use]
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub const fn with_hold(self, hold: Seconds) -> Self {
        match self {
            Self::Instant => Self::Instant,
            Self::Fade {
                out_duration,
                in_duration,
                color,
                ..
            } => Self::Fade {
                out_duration,
                hold_duration: hold,
                in_duration,
                color,
            },
        }
    }

    /// Fade color (black for [`Transition::Instant`]).
    #[must_use]
    pub const fn color(self) -> FadeColor {
        match self {
            Self::Instant => FadeColor::BLACK,
            Self::Fade { color, .. } => color,
        }
    }
}

/// Current stage of a [`TransitionMachine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionPhase {
    /// No transition in progress; fade is disabled (`0.0`).
    Idle,
    /// Fading out the outgoing screen before releasing its resources.
    FadingOut,
    /// Waiting for the next screen to finish loading while the loading screen
    /// is active.
    Loading,
    /// Holding at peak fade opacity before fading in the incoming screen.
    Holding,
    /// Fading in the incoming screen.
    FadingIn,
}

/// Lifecycle action requested by [`TransitionMachine::advance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionStep {
    /// No swap this frame; keep updating the current screen.
    None,
    /// Exit the outgoing screen, free its entities/resources, and enter the
    /// loading screen.
    SwapToLoading,
    /// Poll the active loader; call [`TransitionMachine::finish_loading`] once
    /// the next screen is ready.
    PollLoader,
    /// Exit the outgoing (or loading) screen, free its entities/resources,
    /// and enter the next screen.
    SwapToNext,
    /// Transition finished; phase returned to [`TransitionPhase::Idle`].
    Completed,
}

/// Smoothstep curve `3t^2 - 2t^3` on `[0, 1]` with exact `0.0` and `1.0`
/// endpoints.
fn smoothstep01(t: f32) -> Clamped01 {
    let x = t.clamp(0.0, 1.0);
    Clamped01::new(x * x * (SMOOTHSTEP_QUADRATIC - SMOOTHSTEP_CUBIC * x))
}

/// Coefficient of the quadratic term of the smoothstep polynomial.
const SMOOTHSTEP_QUADRATIC: f32 = 3.0;
/// Coefficient of the cubic term of the smoothstep polynomial.
const SMOOTHSTEP_CUBIC: f32 = 2.0;

/// Deterministic state machine driving screen-switch fades and loading phases.
#[derive(Debug, Clone)]
pub struct TransitionMachine {
    phase: TransitionPhase,
    transition: Transition,
    elapsed: f32,
    has_loading: bool,
    fade_alpha: Clamped01,
}

impl TransitionMachine {
    /// Creates an idle transition machine with fade disabled (`0.0`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            phase: TransitionPhase::Idle,
            transition: Transition::Instant,
            elapsed: 0.0,
            has_loading: false,
            fade_alpha: Clamped01::ZERO,
        }
    }

    /// Current phase.
    #[must_use]
    pub const fn phase(&self) -> TransitionPhase {
        self.phase
    }

    /// Whether a transition is currently running.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self.phase, TransitionPhase::Idle)
    }

    /// Current fullscreen fade opacity (`0.0` when [`TransitionPhase::Idle`]).
    #[must_use]
    pub const fn fade_alpha(&self) -> Clamped01 {
        self.fade_alpha
    }

    /// Current fade color.
    #[must_use]
    pub const fn fade_color(&self) -> FadeColor {
        self.transition.color()
    }

    /// Starts a new transition.
    pub fn begin(&mut self, transition: Transition, has_loading: bool) {
        self.transition = transition;
        self.has_loading = has_loading;
        self.elapsed = 0.0;
        match transition {
            Transition::Instant => {
                self.phase = TransitionPhase::FadingOut;
                self.fade_alpha = Clamped01::ZERO;
            }
            Transition::Fade { out_duration, .. } => {
                self.phase = TransitionPhase::FadingOut;
                self.fade_alpha = if out_duration.get() <= 0.0 {
                    Clamped01::ONE
                } else {
                    Clamped01::ZERO
                };
            }
        }
    }

    /// Advances the transition by `dt` and returns the lifecycle step the
    /// host should execute on this frame.
    pub fn advance(&mut self, dt: Seconds) -> TransitionStep {
        let dt = dt.get().max(0.0);
        match self.phase {
            TransitionPhase::Idle => TransitionStep::None,
            TransitionPhase::FadingOut => self.advance_fade_out(dt),
            TransitionPhase::Loading => TransitionStep::PollLoader,
            TransitionPhase::Holding => self.advance_hold(dt),
            TransitionPhase::FadingIn => self.advance_fade_in(dt),
        }
    }

    /// Called by the host once the loader has produced the next screen during
    /// [`TransitionPhase::Loading`].
    ///
    /// Moves the machine into the post-swap phase (`Holding` / `FadingIn` /
    /// `Idle`) so the caller can immediately enter the loaded screen.
    pub fn finish_loading(&mut self) {
        if self.phase != TransitionPhase::Loading {
            return;
        }
        self.has_loading = false;
        self.enter_post_swap();
    }

    /// Aborts a stalled [`TransitionPhase::Loading`] (for example when a
    /// background loader panicked or disconnected), returning to
    /// [`TransitionPhase::Idle`] with fade alpha cleared to zero.
    pub fn abort_loading(&mut self) {
        if self.phase != TransitionPhase::Loading {
            return;
        }
        self.has_loading = false;
        self.elapsed = 0.0;
        self.fade_alpha = Clamped01::ZERO;
        self.phase = TransitionPhase::Idle;
    }

    fn advance_fade_out(&mut self, dt: f32) -> TransitionStep {
        match self.transition {
            Transition::Instant => {
                self.fade_alpha = Clamped01::ZERO;
                if self.has_loading {
                    self.phase = TransitionPhase::Loading;
                    TransitionStep::SwapToLoading
                } else {
                    self.phase = TransitionPhase::Idle;
                    TransitionStep::SwapToNext
                }
            }
            Transition::Fade { out_duration, .. } => {
                let dur = out_duration.get();
                self.elapsed += dt;
                if dur <= 0.0 || self.elapsed >= dur {
                    self.elapsed = 0.0;
                    if self.has_loading {
                        // Reveal the loading screen without keeping it blacked out.
                        self.fade_alpha = Clamped01::ZERO;
                        self.phase = TransitionPhase::Loading;
                        TransitionStep::SwapToLoading
                    } else {
                        self.fade_alpha = Clamped01::ONE;
                        self.enter_post_swap();
                        TransitionStep::SwapToNext
                    }
                } else {
                    self.fade_alpha = smoothstep01(self.elapsed / dur);
                    TransitionStep::None
                }
            }
        }
    }

    fn enter_post_swap(&mut self) {
        self.elapsed = 0.0;
        match self.transition {
            Transition::Instant => {
                self.fade_alpha = Clamped01::ZERO;
                self.phase = TransitionPhase::Idle;
            }
            Transition::Fade {
                hold_duration,
                in_duration,
                ..
            } => {
                if hold_duration.get() > 0.0 {
                    self.fade_alpha = Clamped01::ONE;
                    self.phase = TransitionPhase::Holding;
                } else if in_duration.get() > 0.0 {
                    self.fade_alpha = Clamped01::ONE;
                    self.phase = TransitionPhase::FadingIn;
                } else {
                    self.fade_alpha = Clamped01::ZERO;
                    self.phase = TransitionPhase::Idle;
                }
            }
        }
    }

    fn advance_hold(&mut self, dt: f32) -> TransitionStep {
        let (hold_dur, in_dur) = match self.transition {
            Transition::Instant => (0.0, 0.0),
            Transition::Fade {
                hold_duration,
                in_duration,
                ..
            } => (hold_duration.get(), in_duration.get()),
        };
        self.elapsed += dt;
        if self.elapsed >= hold_dur {
            self.elapsed = 0.0;
            if in_dur > 0.0 {
                self.phase = TransitionPhase::FadingIn;
                TransitionStep::None
            } else {
                self.fade_alpha = Clamped01::ZERO;
                self.phase = TransitionPhase::Idle;
                TransitionStep::Completed
            }
        } else {
            self.fade_alpha = Clamped01::ONE;
            TransitionStep::None
        }
    }

    fn advance_fade_in(&mut self, dt: f32) -> TransitionStep {
        let in_dur = match self.transition {
            Transition::Instant => 0.0,
            Transition::Fade { in_duration, .. } => in_duration.get(),
        };
        self.elapsed += dt;
        if in_dur <= 0.0 || self.elapsed >= in_dur {
            self.elapsed = 0.0;
            self.fade_alpha = Clamped01::ZERO;
            self.phase = TransitionPhase::Idle;
            TransitionStep::Completed
        } else {
            self.fade_alpha = smoothstep01(1.0 - self.elapsed / in_dur);
            TransitionStep::None
        }
    }
}

impl Default for TransitionMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_machine_keeps_fade_strictly_zero() {
        let mut m = TransitionMachine::new();
        assert_eq!(m.phase(), TransitionPhase::Idle);
        assert!(!m.is_active());
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
        assert_eq!(m.advance(Seconds::new(0.016)), TransitionStep::None);
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
    }

    #[test]
    fn instant_transition_swaps_immediately_without_fade() {
        let mut m = TransitionMachine::new();
        m.begin(Transition::instant(), false);
        assert_eq!(m.advance(Seconds::new(0.016)), TransitionStep::SwapToNext);
        assert_eq!(m.phase(), TransitionPhase::Idle);
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
    }

    #[test]
    fn fade_transition_ramps_out_swaps_and_ramps_in() {
        let mut m = TransitionMachine::new();
        m.begin(Transition::fade(Seconds::new(0.4)), false);
        assert_eq!(m.phase(), TransitionPhase::FadingOut);

        assert_eq!(m.advance(Seconds::new(0.2)), TransitionStep::None);
        assert!((m.fade_alpha().get() - 0.5).abs() < 1e-5);

        assert_eq!(m.advance(Seconds::new(0.2)), TransitionStep::SwapToNext);
        assert_eq!(m.phase(), TransitionPhase::FadingIn);
        assert_eq!(m.fade_alpha(), Clamped01::ONE);

        assert_eq!(m.advance(Seconds::new(0.2)), TransitionStep::None);
        assert!((m.fade_alpha().get() - 0.5).abs() < 1e-5);

        assert_eq!(m.advance(Seconds::new(0.2)), TransitionStep::Completed);
        assert_eq!(m.phase(), TransitionPhase::Idle);
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
    }

    #[test]
    fn loading_transition_enters_loading_polls_and_fades_in() {
        let mut m = TransitionMachine::new();
        m.begin(Transition::fade(Seconds::new(0.2)), true);

        assert_eq!(m.advance(Seconds::new(0.25)), TransitionStep::SwapToLoading);
        assert_eq!(m.phase(), TransitionPhase::Loading);
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
        assert_eq!(m.advance(Seconds::new(0.016)), TransitionStep::PollLoader);

        m.finish_loading();
        assert_eq!(m.phase(), TransitionPhase::FadingIn);
        assert_eq!(m.fade_alpha(), Clamped01::ONE);

        assert_eq!(m.advance(Seconds::new(0.25)), TransitionStep::Completed);
        assert_eq!(m.phase(), TransitionPhase::Idle);
        assert_eq!(m.fade_alpha(), Clamped01::ZERO);
    }
}
