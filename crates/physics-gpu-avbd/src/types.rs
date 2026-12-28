//! Shared joint-axis / motor-model enums and body-adapter traits.

use glam::{Quat, Vec3};

/// Read-only view of a rigid body required by the GPU AVBD host dispatcher.
pub trait AvbdBodyRef {
    /// True when the body is dynamic (non-static, non-kinematic).
    fn is_dynamic(&self) -> bool;
    /// Body-frame principal inertia diagonal.
    fn inertia_diag(&self) -> Vec3;
    /// Inverse mass (`0.0` for statics/kinematics).
    fn inv_mass(&self) -> f32;
    /// Linear velocity in world space.
    fn linear_velocity(&self) -> Vec3;
    /// Angular velocity in world space.
    fn angular_velocity(&self) -> Vec3;
}

/// Mutable view of a rigid body required to adopt GPU AVBD poses/velocities.
pub trait AvbdBodyMut: AvbdBodyRef {
    /// Update world-space position.
    fn set_position(&mut self, position: Vec3);
    /// Update world-space orientation.
    fn set_orientation(&mut self, orientation: Quat);
    /// Update linear velocity in world space.
    fn set_linear_velocity(&mut self, velocity: Vec3);
    /// Update angular velocity in world space.
    fn set_angular_velocity(&mut self, angular_velocity: Vec3);
}

/// Per-axis configuration of a SixDof joint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AxisConfig {
    /// Axis moves freely (no constraint).
    Free,
    /// Axis is locked (equality constraint).
    Locked,
    /// Axis travels inside `[min, max]` measured from the assembly pose
    /// (linear: meters along the axis; angular: radians of twist about the
    /// axis). Requires `min <= max`; degenerate (`min == max`) locks.
    Limited {
        /// Lower bound (m or rad, relative to the assembly pose).
        min: f32,
        /// Upper bound (m or rad, relative to the assembly pose).
        max: f32,
    },
}

/// How a spring or motor interprets its stiffness and damping constants
/// (Rapier `MotorModel` parity).
///
/// - [`MotorModel::AccelerationBased`]: constants act on accelerations
///   (mass-independent tuning — the Rapier `MotorModel::default()`): heavy and
///   light assemblies respond alike —
///   `acceleration = stiffness * error + damping * velocity_error`.
/// - [`MotorModel::ForceBased`]: constants produce absolute forces —
///   `force = stiffness * error + damping * velocity_error` — so the same
///   values behave differently across masses (more physical, retune on
///   mass changes, Rapier `SpringJoint` default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotorModel {
    /// Spring constants auto-scale with mass (easier to tune, recommended).
    #[default]
    AccelerationBased,
    /// Spring constants produce absolute forces (mass-dependent response).
    ForceBased,
}

fn safe_inv(x: f32) -> f32 {
    if x == 0.0 || !x.is_finite() {
        0.0
    } else {
        1.0 / x
    }
}

fn acceleration_coefficients(dt: f32, stiffness: f32, damping: f32) -> (f32, f32, f32) {
    let erp_inv_dt = stiffness * safe_inv(dt * stiffness + damping);
    let cfm_coeff = safe_inv(dt * dt * stiffness + dt * damping);
    (erp_inv_dt, cfm_coeff, 0.0)
}

fn force_coefficients(dt: f32, stiffness: f32, damping: f32) -> (f32, f32, f32) {
    let erp_inv_dt = stiffness * safe_inv(dt * stiffness + damping);
    let cfm_gain = safe_inv(dt * dt * stiffness + dt * damping);
    (erp_inv_dt, 0.0, cfm_gain)
}

impl MotorModel {
    /// Combines the stiffness/damping coefficients for a step of size `dt`
    /// (Rapier `combine_coefficients` parity): returns
    /// `(erp_inv_dt, cfm_coeff, cfm_gain)`. Acceleration-based legs put the
    /// compliance on the mass-scaled term, force-based legs on the gain.
    /// A zero denominator yields zero (no division by dust), never NaN.
    pub fn combine_coefficients(self, dt: f32, stiffness: f32, damping: f32) -> (f32, f32, f32) {
        match self {
            MotorModel::AccelerationBased => acceleration_coefficients(dt, stiffness, damping),
            MotorModel::ForceBased => force_coefficients(dt, stiffness, damping),
        }
    }
}
