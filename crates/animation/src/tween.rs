//! Smooth property changes for 2D sprites: interpolate a value over a
//! duration with an easing curve and a completion signal.
//!
//! A [`Tween`] stores start/end/duration and derives the value from the
//! elapsed time, so the result depends only on the accumulated time, not on
//! how many update steps produced it. [`Lerp`] is implemented for the scalar
//! and vector channels a sprite owns, and for the whole [`SpriteTransform`]
//! (position, scale, rotation, opacity).

/// Half of a span, for the symmetric easing curves.
const HALF: f32 = 0.5;
/// Scale of the first half of the cubic in-out curve.
const CUBIC_IN_OUT_SCALE: f32 = 4.0;

/// Easing curve applied to normalized progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Easing {
    /// Constant speed.
    #[default]
    Linear,
    /// Starts slow, quadratic.
    EaseInQuad,
    /// Ends slow, quadratic.
    EaseOutQuad,
    /// Slow at both ends, quadratic.
    EaseInOutQuad,
    /// Starts slow, cubic.
    EaseInCubic,
    /// Ends slow, cubic.
    EaseOutCubic,
    /// Slow at both ends, cubic.
    EaseInOutCubic,
}

impl Easing {
    /// Curve value at `time`; the input clamps to `0..=1` and the output is
    /// `0` at the start and `1` at the end.
    pub fn apply(self, time: f32) -> f32 {
        let t = time.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseInQuad => t * t,
            Self::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOutQuad => {
                if t < HALF {
                    t * t * 2.0
                } else {
                    let u = 2.0 * (1.0 - t);
                    1.0 - u * u * HALF
                }
            }
            Self::EaseInCubic => t * t * t,
            Self::EaseOutCubic => {
                let u = 1.0 - t;
                1.0 - u * u * u
            }
            Self::EaseInOutCubic => {
                if t < HALF {
                    t * t * t * CUBIC_IN_OUT_SCALE
                } else {
                    let u = 2.0 * (1.0 - t);
                    1.0 - u * u * u * HALF
                }
            }
        }
    }
}

/// A value a tween can interpolate.
pub trait Lerp: Copy {
    /// Interpolates from `self` (`t = 0`) to `other` (`t = 1`).
    fn lerp(self, other: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

impl Lerp for [f32; 2] {
    fn lerp(self, other: Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i].lerp(other[i], t))
    }
}

impl Lerp for [f32; 4] {
    fn lerp(self, other: Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i].lerp(other[i], t))
    }
}

/// Animated properties of one 2D sprite.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteTransform {
    /// World position in the 2D plane.
    pub position: [f32; 2],
    /// Per-axis scale.
    pub scale: [f32; 2],
    /// Rotation in radians.
    pub rotation: f32,
    /// Alpha in `0..=1` (callers clamp at the sprite).
    pub opacity: f32,
}

impl SpriteTransform {
    /// Unscaled, unrotated, opaque transform at the origin.
    pub const IDENTITY: Self = Self {
        position: [0.0, 0.0],
        scale: [1.0, 1.0],
        rotation: 0.0,
        opacity: 1.0,
    };
}

impl Default for SpriteTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Lerp for SpriteTransform {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            position: self.position.lerp(other.position, t),
            scale: self.scale.lerp(other.scale, t),
            // Linear in radians as stored; not the shortest arc.
            rotation: self.rotation.lerp(other.rotation, t),
            opacity: self.opacity.lerp(other.opacity, t),
        }
    }
}

/// Rejected tween data.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum TweenError {
    /// The duration must be positive and finite.
    #[error("tween duration {0} must be positive and finite")]
    InvalidDuration(f32),
}

/// One sampled step of a tween.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TweenStep<T> {
    /// Interpolated value at the sampled time.
    pub value: T,
    /// True once the tween reached its end (stays true afterwards).
    pub finished: bool,
}

/// A value moving from `start` to `end` over `duration` with `easing`.
///
/// [`advance`](Self::advance) accumulates time; [`value_at`](Self::value_at)
/// samples any time directly, which is what makes the result independent of
/// the step size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween<T: Lerp> {
    start: T,
    end: T,
    duration: f32,
    elapsed: f32,
    easing: Easing,
}

impl<T: Lerp> Tween<T> {
    /// Tween from `start` to `end` over `duration` seconds.
    ///
    /// # Errors
    ///
    /// [`TweenError::InvalidDuration`] for a non-positive or non-finite
    /// duration.
    pub fn new(start: T, end: T, duration: f32, easing: Easing) -> Result<Self, TweenError> {
        if !duration.is_finite() || duration <= 0.0 {
            return Err(TweenError::InvalidDuration(duration));
        }
        Ok(Self {
            start,
            end,
            duration,
            elapsed: 0.0,
            easing,
        })
    }

    /// Advances by `dt` seconds and returns the sampled value.
    ///
    /// Negative or non-finite deltas are ignored; time clamps to the duration.
    /// Once the end is reached, every later call keeps returning
    /// `finished == true` (a state, not a one-shot notification) until
    /// [`restart`](Self::restart).
    pub fn advance(&mut self, dt: f32) -> TweenStep<T> {
        if dt.is_finite() && dt > 0.0 {
            self.elapsed = (self.elapsed + dt).min(self.duration);
        }
        TweenStep {
            value: self.value(),
            finished: self.is_finished(),
        }
    }

    /// Current value.
    pub fn value(&self) -> T {
        self.value_at(self.elapsed)
    }

    /// Value at `time` seconds into the tween (clamped to the ends).
    /// A `NaN` time samples the start value.
    pub fn value_at(&self, time: f32) -> T {
        let progress = if time.is_nan() {
            0.0
        } else {
            (time / self.duration).clamp(0.0, 1.0)
        };
        self.start.lerp(self.end, self.easing.apply(progress))
    }

    /// Normalized progress in `0..=1`.
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }

    /// True once the duration elapsed; stays true on every later query until
    /// [`restart`](Self::restart).
    pub fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    /// Restarts from the beginning.
    // qual:api — host-side control, not called inside this crate.
    pub fn restart(&mut self) {
        self.elapsed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_hits_the_endpoints_and_is_monotonic() {
        for easing in [
            Easing::Linear,
            Easing::EaseInQuad,
            Easing::EaseOutQuad,
            Easing::EaseInOutQuad,
            Easing::EaseInCubic,
            Easing::EaseOutCubic,
            Easing::EaseInOutCubic,
        ] {
            assert_eq!(easing.apply(0.0), 0.0, "{easing:?}");
            assert_eq!(easing.apply(1.0), 1.0, "{easing:?}");
            // Clamps outside the unit interval.
            assert_eq!(easing.apply(-1.0), 0.0, "{easing:?}");
            assert_eq!(easing.apply(2.0), 1.0, "{easing:?}");
            let mut previous = 0.0;
            for step in 0..=100 {
                let value = easing.apply(step as f32 / 100.0);
                assert!(value >= previous - 1.0e-6, "{easing:?} is monotonic");
                previous = value;
            }
        }
        // The slow-start curves lag linear in the middle, the slow-end ones lead.
        assert!(Easing::EaseInQuad.apply(0.5) < 0.5);
        assert!(Easing::EaseOutQuad.apply(0.5) > 0.5);
        assert_eq!(Easing::EaseInOutQuad.apply(0.5), 0.5);
    }

    #[test]
    fn lerp_endpoints_and_midpoint() {
        assert_eq!(1.0.lerp(3.0, 0.0), 1.0);
        assert_eq!(1.0.lerp(3.0, 1.0), 3.0);
        assert_eq!(1.0.lerp(3.0, 0.5), 2.0);
        assert_eq!([0.0, 10.0].lerp([10.0, 0.0], 0.5), [5.0, 5.0]);
        let transform = SpriteTransform::IDENTITY.lerp(
            SpriteTransform {
                position: [10.0, 20.0],
                scale: [3.0, 3.0],
                rotation: 2.0,
                opacity: 0.0,
            },
            0.5,
        );
        assert_eq!(transform.position, [5.0, 10.0]);
        assert_eq!(transform.scale, [2.0, 2.0]);
        assert_eq!(transform.rotation, 1.0);
        assert_eq!(transform.opacity, 0.5);
    }

    #[test]
    fn rejects_bad_durations() {
        assert_eq!(
            Tween::new(0.0, 1.0, 0.0, Easing::Linear).expect_err("zero"),
            TweenError::InvalidDuration(0.0)
        );
        assert!(matches!(
            Tween::new(0.0, 1.0, f32::NAN, Easing::Linear),
            Err(TweenError::InvalidDuration(_))
        ));
    }

    #[test]
    fn advance_clamps_and_reports_completion() {
        let mut tween = Tween::new(0.0, 10.0, 1.0, Easing::Linear).expect("tween");
        let first = tween.advance(0.25);
        assert_eq!(first.value, 2.5);
        assert!(!first.finished);
        assert_eq!(tween.progress(), 0.25);
        let last = tween.advance(2.0);
        assert_eq!(last.value, 10.0);
        assert!(last.finished);
        assert_eq!(tween.advance(0.5), last, "finished stays finished");
        tween.restart();
        assert!(!tween.is_finished());
        assert_eq!(tween.value(), 0.0);
    }

    #[test]
    fn value_is_independent_of_the_step_size() {
        let mut fast = Tween::new(0.0, 1.0, 1.0, Easing::EaseOutCubic).expect("tween");
        let mut slow = Tween::new(0.0, 1.0, 1.0, Easing::EaseOutCubic).expect("tween");
        for _ in 0..60 {
            fast.advance(1.0 / 60.0);
        }
        for _ in 0..10 {
            slow.advance(0.1);
        }
        assert!((fast.value() - slow.value()).abs() < 1.0e-5);
        assert!((fast.value() - fast.value_at(1.0)).abs() < 1.0e-5);
    }

    #[test]
    fn non_finite_and_negative_steps_are_ignored() {
        let mut tween = Tween::new(0.0, 1.0, 1.0, Easing::Linear).expect("tween");
        assert_eq!(tween.advance(-0.5).value, 0.0);
        assert_eq!(tween.advance(f32::NAN).value, 0.0);
        assert_eq!(tween.advance(0.5).value, 0.5);
    }

    #[test]
    fn rejects_negative_and_infinite_durations() {
        for bad in [-1.0, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                matches!(
                    Tween::new(0.0, 1.0, bad, Easing::Linear),
                    Err(TweenError::InvalidDuration(_))
                ),
                "duration {bad}"
            );
        }
    }

    #[test]
    fn zero_and_infinite_steps() {
        let mut tween = Tween::new(0.0, 1.0, 1.0, Easing::Linear).expect("tween");
        assert_eq!(tween.advance(0.0).value, 0.0);
        assert_eq!(tween.advance(-0.0).value, 0.0);
        assert_eq!(tween.advance(f32::INFINITY).value, 0.0);
        let done = tween.advance(f32::MAX);
        assert_eq!(done.value, 1.0);
        assert!(done.finished);
    }

    #[test]
    fn finished_stays_true_until_restart() {
        let mut tween = Tween::new(0.0, 1.0, 1.0, Easing::Linear).expect("tween");
        assert!(tween.advance(1.0).finished);
        assert!(tween.advance(0.0).finished);
        assert!(tween.advance(0.5).finished);
        assert!(tween.is_finished());
        tween.restart();
        assert!(!tween.advance(0.0).finished);
    }

    #[test]
    fn value_at_clamps_outside_the_range_and_maps_nan_to_the_start() {
        let tween = Tween::new(2.0, 6.0, 2.0, Easing::Linear).expect("tween");
        assert_eq!(tween.value_at(-1.0), 2.0);
        assert_eq!(tween.value_at(f32::NEG_INFINITY), 2.0);
        assert_eq!(tween.value_at(3.0), 6.0);
        assert_eq!(tween.value_at(f32::INFINITY), 6.0);
        assert_eq!(tween.value_at(1.0), 4.0);
        assert_eq!(tween.value_at(f32::NAN), 2.0);
    }
}
