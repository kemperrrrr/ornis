//! Scalable local parity metric for two solver trajectories.
//!
//! The long-horizon trajectory drift was the only correctness gate for the
//! device AVBD solver. On a chaotic box stack that number is dominated by the
//! exponential amplification of round-off differences, not by the per-step
//! solver disagreement: a 1k-body scene measured 0.206 m of 180-step drift
//! while a single step differed by 2.4e-4 m (issue #524). This module is the
//! scale-free companion:
//!
//! - [`ParityError`] aggregates one compared step into per-channel
//!   root-mean-square norms over the whole body roster plus the worst single
//!   body. The RMS is the gated value: for a uniform error distribution it is
//!   independent of body count, while the maximum is an extreme-value
//!   statistic that grows with the scene even when the solver does not change.
//! - [`ParityLimits`] carries the hard limits for the gated channels and
//!   reports which channel was breached.
//!
//! Everything is accumulated in `f64` in handle order from the states the
//! host already has, so the metric is deterministic for the same inputs and
//! adds no device work.

use glam::{Quat, Vec3};

use ornis_physics_core::body::RigidBody;

use super::AvbdEngine;

/// Channels accumulated per body: position, rotation, linear and angular
/// velocity. Fixed order shared by the sums and the maxima.
const CHANNELS: usize = 4;

/// Per-channel local error of one compared solver step.
///
/// Each channel carries the root-mean-square difference over all bodies and
/// the worst single body. Static and sleeping bodies stay in the roster: they
/// contribute zero when the solvers agree, so the norm describes the whole
/// scene instead of whichever subset happened to be awake.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParityError {
    /// RMS position difference over bodies (m).
    pub position_rms: f32,
    /// Worst single-body position difference (m).
    pub position_max: f32,
    /// RMS rotation-angle difference over bodies (rad).
    pub rotation_rms: f32,
    /// Worst single-body rotation-angle difference (rad).
    pub rotation_max: f32,
    /// RMS linear-velocity difference over bodies (m/s).
    pub linear_velocity_rms: f32,
    /// Worst single-body linear-velocity difference (m/s).
    pub linear_velocity_max: f32,
    /// RMS angular-velocity difference over bodies (rad/s).
    pub angular_velocity_rms: f32,
    /// Worst single-body angular-velocity difference (rad/s).
    pub angular_velocity_max: f32,
}

impl ParityError {
    /// Compare two body rosters in handle order.
    ///
    /// # Panics
    /// Panics when the rosters differ in length: comparing different scenes
    /// would silently pair unrelated bodies.
    #[must_use]
    pub fn between_bodies(reference: &[RigidBody], other: &[RigidBody]) -> Self {
        assert_eq!(
            reference.len(),
            other.len(),
            "parity compares the same body roster"
        );
        let n = reference.len();
        if n == 0 {
            return Self::default();
        }
        // Fixed channel order: position, rotation, linear, angular.
        let mut sums = [0.0f64; CHANNELS];
        let mut maxes = [0.0f32; CHANNELS];
        for (a, b) in reference.iter().zip(other) {
            let channels = [
                a.position.distance(b.position),
                rotation_angle(a.orientation, b.orientation),
                a.velocity.distance(b.velocity),
                a.angular_velocity.distance(b.angular_velocity),
            ];
            for ((sum, max), value) in sums.iter_mut().zip(&mut maxes).zip(channels) {
                *sum += f64::from(value) * f64::from(value);
                *max = max.max(value);
            }
        }
        let rms = |sum: f64| (sum / n as f64).sqrt() as f32;
        Self {
            position_rms: rms(sums[0]),
            position_max: maxes[0],
            rotation_rms: rms(sums[1]),
            rotation_max: maxes[1],
            linear_velocity_rms: rms(sums[2]),
            linear_velocity_max: maxes[2],
            angular_velocity_rms: rms(sums[3]),
            angular_velocity_max: maxes[3],
        }
    }

    /// Compare the body rosters of two engines in handle order.
    #[must_use]
    pub fn between_engines(reference: &AvbdEngine, other: &AvbdEngine) -> Self {
        Self::between_bodies(&reference.bodies, &other.bodies)
    }

    /// Element-wise worst of two measurements, for aggregating a horizon.
    ///
    /// A `NaN` in either operand stays `NaN` in that field, so a non-finite
    /// step cannot be hidden by a later finite one when the horizon is gated.
    #[must_use]
    pub fn worst(self, other: Self) -> Self {
        Self {
            position_rms: worst_finite_or_nan(self.position_rms, other.position_rms),
            position_max: worst_finite_or_nan(self.position_max, other.position_max),
            rotation_rms: worst_finite_or_nan(self.rotation_rms, other.rotation_rms),
            rotation_max: worst_finite_or_nan(self.rotation_max, other.rotation_max),
            linear_velocity_rms: worst_finite_or_nan(
                self.linear_velocity_rms,
                other.linear_velocity_rms,
            ),
            linear_velocity_max: worst_finite_or_nan(
                self.linear_velocity_max,
                other.linear_velocity_max,
            ),
            angular_velocity_rms: worst_finite_or_nan(
                self.angular_velocity_rms,
                other.angular_velocity_rms,
            ),
            angular_velocity_max: worst_finite_or_nan(
                self.angular_velocity_max,
                other.angular_velocity_max,
            ),
        }
    }
}

/// Larger of two values, or `NaN` when either is `NaN`.
///
/// `f32::max` drops `NaN` (`0.0f32.max(NaN) == 0.0`), which would let a
/// non-finite step disappear from an aggregated horizon.
fn worst_finite_or_nan(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        f32::NAN
    } else {
        a.max(b)
    }
}

/// Rotation angle between two orientations in radians, sign-agnostic.
///
/// `q` and `-q` encode the same rotation, so the scalar part enters with
/// `abs`. `2*atan2(|v|, |w|)` stays accurate for tiny angles where
/// `2*acos(w)` would collapse to zero.
fn rotation_angle(a: Quat, b: Quat) -> f32 {
    let delta = a.conjugate() * b;
    let vector = Vec3::new(delta.x, delta.y, delta.z).length();
    2.0 * vector.atan2(delta.w.abs())
}

/// Gated channel of the local parity norm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityChannel {
    /// Body position (m).
    Position,
    /// Body orientation angle (rad).
    Rotation,
    /// Linear velocity (m/s).
    LinearVelocity,
    /// Angular velocity (rad/s).
    AngularVelocity,
}

impl ParityChannel {
    /// Stable human-readable name for reports.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Position => "position",
            Self::Rotation => "rotation",
            Self::LinearVelocity => "linear velocity",
            Self::AngularVelocity => "angular velocity",
        }
    }
}

/// A gated channel that exceeded its hard limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParityViolation {
    /// The breached channel.
    pub channel: ParityChannel,
    /// Measured RMS value.
    pub observed: f32,
    /// Hard limit for that channel.
    pub limit: f32,
}

impl std::fmt::Display for ParityViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "local parity {} {:.6} exceeds limit {:.6}",
            self.channel.name(),
            self.observed,
            self.limit
        )
    }
}

impl std::error::Error for ParityViolation {}

/// Hard limits for the gated RMS channels of [`ParityError`].
///
/// These bound the *local* one-step disagreement. The long-horizon drift keeps
/// its own, unchanged limits wherever it is still a meaningful signal; on a
/// large chaotic scene it is only reported (see the AVBD trajectory bench).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParityLimits {
    /// Hard limit for [`ParityError::position_rms`] (m).
    pub position_rms: f32,
    /// Hard limit for [`ParityError::rotation_rms`] (rad).
    pub rotation_rms: f32,
    /// Hard limit for [`ParityError::linear_velocity_rms`] (m/s).
    pub linear_velocity_rms: f32,
    /// Hard limit for [`ParityError::angular_velocity_rms`] (rad/s).
    pub angular_velocity_rms: f32,
}

impl ParityLimits {
    /// Limits for one step of the settled AVBD box stack.
    ///
    /// A local step is the solver applied to the *same* state on both paths,
    /// so these values are solver disagreement, not chaos. The pose limits are
    /// tight (at least 5x over the worst one-step RMS measured on M1 at 1k
    /// bodies); the velocity limits are deliberately an order of magnitude
    /// looser because contact impulse order differs between the CPU's
    /// sequential sweep and the device's colour-ordered one, and that is the
    /// channel that varies most between states. A solver that really diverges
    /// misses all four by orders of magnitude. Tuning provenance is #524.
    ///
    /// The gate checks the RMS channels only. The `*_max` fields are reported
    /// as diagnostics and are not gated: a single-body outlier shows up in the
    /// RMS diluted by about `1 / sqrt(N)`, so one badly wrong body in a large
    /// scene can pass the RMS gate.
    pub const LOCAL_STEP: Self = Self {
        position_rms: 1.0e-3,
        rotation_rms: 1.0e-3,
        linear_velocity_rms: 1.0e-1,
        angular_velocity_rms: 1.0e-1,
    };

    /// Gate every RMS channel, in the fixed [`ParityChannel`] order.
    ///
    /// A `NaN` observation fails the gate: it is not a small error.
    ///
    /// # Errors
    /// Returns the first breached channel with its observed value.
    pub fn check(self, error: ParityError) -> Result<(), ParityViolation> {
        let channels = [
            (
                ParityChannel::Position,
                error.position_rms,
                self.position_rms,
            ),
            (
                ParityChannel::Rotation,
                error.rotation_rms,
                self.rotation_rms,
            ),
            (
                ParityChannel::LinearVelocity,
                error.linear_velocity_rms,
                self.linear_velocity_rms,
            ),
            (
                ParityChannel::AngularVelocity,
                error.angular_velocity_rms,
                self.angular_velocity_rms,
            ),
        ];
        for (channel, observed, limit) in channels {
            // A NaN observation fails: `!(observed <= limit)` semantics
            // without the non-idiomatic float negation.
            if observed.is_nan() || observed > limit {
                return Err(ParityViolation {
                    channel,
                    observed,
                    limit,
                });
            }
        }
        Ok(())
    }

    /// Largest observed/limit ratio over the gated channels.
    ///
    /// `1.0` is exactly at the limit, above `1.0` fails [`Self::check`]. This
    /// is the single scalar a report can show for the whole norm. A `NaN`
    /// observation keeps the summary `NaN` (it is not a small error), matching
    /// [`Self::check`].
    #[must_use]
    pub fn worst_ratio(self, error: ParityError) -> f32 {
        let ratios = [
            error.position_rms / self.position_rms,
            error.rotation_rms / self.rotation_rms,
            error.linear_velocity_rms / self.linear_velocity_rms,
            error.angular_velocity_rms / self.angular_velocity_rms,
        ];
        let mut worst = 0.0f32;
        let mut any_nan = false;
        for ratio in ratios {
            any_nan |= ratio.is_nan();
            worst = worst.max(ratio);
        }
        if any_nan { f32::NAN } else { worst }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(position: Vec3, orientation: Quat, velocity: Vec3, angular: Vec3) -> RigidBody {
        let mut body = RigidBody::new_box(position, Vec3::splat(0.4), 1.0);
        body.orientation = orientation;
        body.velocity = velocity;
        body.angular_velocity = angular;
        body
    }

    fn plain(position: Vec3) -> RigidBody {
        body(position, Quat::IDENTITY, Vec3::ZERO, Vec3::ZERO)
    }

    #[test]
    fn identical_rosters_have_zero_error() {
        let roster: Vec<_> = (0..8)
            .map(|i| plain(Vec3::new(i as f32, 0.5, 0.0)))
            .collect();
        assert_eq!(
            ParityError::between_bodies(&roster, &roster),
            ParityError::default()
        );
        assert_eq!(
            ParityError::between_bodies(&[], &[]),
            ParityError::default(),
            "an empty roster is a zero error, not a division by zero"
        );
    }

    #[test]
    fn rms_is_per_body_and_does_not_grow_with_scene_size() {
        // Every body off by the same distance: the RMS is that distance for
        // every N. That is what makes the gate scalable; a sum would grow.
        for n in [1usize, 4, 64, 1000] {
            let reference: Vec<_> = (0..n).map(|_| plain(Vec3::ZERO)).collect();
            let other: Vec<_> = (0..n).map(|_| plain(Vec3::new(0.25, 0.0, 0.0))).collect();
            let error = ParityError::between_bodies(&reference, &other);
            assert!((error.position_rms - 0.25).abs() < 1e-6, "n={n}");
            assert!((error.position_max - 0.25).abs() < 1e-6, "n={n}");
        }
    }

    #[test]
    fn one_outlier_moves_the_max_but_only_one_over_sqrt_n_the_rms() {
        let n = 100usize;
        let reference: Vec<_> = (0..n).map(|_| plain(Vec3::ZERO)).collect();
        let mut other = reference.clone();
        other[n / 2].position = Vec3::new(1.0, 0.0, 0.0);
        let error = ParityError::between_bodies(&reference, &other);
        assert!((error.position_max - 1.0).abs() < 1e-6);
        assert!(
            (error.position_rms - 0.1).abs() < 1e-6,
            "one outlier of 1.0 in 100 bodies is an RMS of 0.1, got {}",
            error.position_rms
        );
    }

    #[test]
    fn quaternion_sign_is_not_an_error() {
        let q = Quat::from_rotation_y(0.3);
        let reference = vec![body(Vec3::ZERO, q, Vec3::ZERO, Vec3::ZERO)];
        let flipped = vec![body(Vec3::ZERO, -q, Vec3::ZERO, Vec3::ZERO)];
        let error = ParityError::between_bodies(&reference, &flipped);
        assert!(error.rotation_rms < 1e-6, "{error:?}");
        assert!(error.rotation_max < 1e-6, "{error:?}");
    }

    #[test]
    fn known_rotation_is_measured_as_an_angle() {
        let reference = vec![body(Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO, Vec3::ZERO)];
        let turned = vec![body(
            Vec3::ZERO,
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            Vec3::ZERO,
            Vec3::ZERO,
        )];
        let error = ParityError::between_bodies(&reference, &turned);
        assert!(
            (error.rotation_rms - std::f32::consts::FRAC_PI_2).abs() < 1e-5,
            "a quarter turn is pi/2 radians, got {}",
            error.rotation_rms
        );
    }

    #[test]
    fn velocity_channels_are_independent() {
        let reference = vec![body(Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO, Vec3::ZERO)];
        let moving = vec![body(
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, 3.0),
        )];
        let error = ParityError::between_bodies(&reference, &moving);
        assert_eq!(error.position_rms, 0.0);
        assert_eq!(error.rotation_rms, 0.0);
        assert!((error.linear_velocity_rms - 2.0).abs() < 1e-6);
        assert!((error.angular_velocity_rms - 3.0).abs() < 1e-6);
    }

    #[test]
    fn max_is_element_wise() {
        let a = ParityError {
            position_rms: 0.5,
            position_max: 1.0,
            rotation_rms: 0.1,
            ..ParityError::default()
        };
        let b = ParityError {
            position_rms: 0.25,
            position_max: 2.0,
            rotation_rms: 0.3,
            ..ParityError::default()
        };
        let worst = a.worst(b);
        assert_eq!(worst.position_rms, 0.5);
        assert_eq!(worst.position_max, 2.0);
        assert_eq!(worst.rotation_rms, 0.3);
    }

    #[test]
    fn worst_keeps_nan_from_either_operand() {
        let fields: [fn(&mut ParityError) -> &mut f32; 8] = [
            |e| &mut e.position_rms,
            |e| &mut e.position_max,
            |e| &mut e.rotation_rms,
            |e| &mut e.rotation_max,
            |e| &mut e.linear_velocity_rms,
            |e| &mut e.linear_velocity_max,
            |e| &mut e.angular_velocity_rms,
            |e| &mut e.angular_velocity_max,
        ];
        let small = ParityError {
            position_rms: 1e-6,
            position_max: 1e-6,
            rotation_rms: 1e-6,
            rotation_max: 1e-6,
            linear_velocity_rms: 1e-6,
            linear_velocity_max: 1e-6,
            angular_velocity_rms: 1e-6,
            angular_velocity_max: 1e-6,
        };
        for field in fields {
            let mut with_nan = ParityError::default();
            *field(&mut with_nan) = f32::NAN;
            assert!(
                field(&mut ParityError::default().worst(with_nan)).is_nan(),
                "NaN on the right operand must survive"
            );
            assert!(
                field(&mut with_nan.worst(small)).is_nan(),
                "NaN on the left operand must survive"
            );
        }
        // An aggregated horizon with a NaN RMS step still fails the gate.
        let nan_step = ParityError {
            rotation_rms: f32::NAN,
            ..ParityError::default()
        };
        let horizon = ParityError::default().worst(nan_step).worst(small);
        assert!(ParityLimits::LOCAL_STEP.check(horizon).is_err());
    }

    #[test]
    #[should_panic(expected = "same body roster")]
    fn mismatched_rosters_panic() {
        let _ = ParityError::between_bodies(&[plain(Vec3::ZERO)], &[]);
    }

    #[test]
    fn limits_gate_every_rms_channel() {
        let limits = ParityLimits::LOCAL_STEP;
        assert_eq!(limits.check(ParityError::default()), Ok(()));
        let breaches = [
            ParityError {
                position_rms: limits.position_rms * 2.0,
                ..ParityError::default()
            },
            ParityError {
                rotation_rms: limits.rotation_rms * 2.0,
                ..ParityError::default()
            },
            ParityError {
                linear_velocity_rms: limits.linear_velocity_rms * 2.0,
                ..ParityError::default()
            },
            ParityError {
                angular_velocity_rms: limits.angular_velocity_rms * 2.0,
                ..ParityError::default()
            },
        ];
        for breach in breaches {
            let violation = limits.check(breach).expect_err("must breach");
            assert_eq!(violation.observed, breach_value(breach, violation.channel));
            assert!(
                violation.to_string().contains(violation.channel.name()),
                "the report names the channel: {violation}"
            );
        }
        // A NaN is not a small error.
        let nan = ParityError {
            position_rms: f32::NAN,
            ..ParityError::default()
        };
        assert_eq!(
            limits.check(nan).unwrap_err().channel,
            ParityChannel::Position
        );
        // Exactly at the limit passes; worst_ratio reports the margin.
        let at = ParityError {
            position_rms: limits.position_rms,
            ..ParityError::default()
        };
        assert_eq!(limits.check(at), Ok(()));
        assert_eq!(limits.worst_ratio(at), 1.0);
    }

    fn breach_value(error: ParityError, channel: ParityChannel) -> f32 {
        match channel {
            ParityChannel::Position => error.position_rms,
            ParityChannel::Rotation => error.rotation_rms,
            ParityChannel::LinearVelocity => error.linear_velocity_rms,
            ParityChannel::AngularVelocity => error.angular_velocity_rms,
        }
    }
}
