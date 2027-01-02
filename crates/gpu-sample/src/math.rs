//! Scalar quaternion math for the sample kernel, mirroring glam.

use ornis_gpu_shader::abs;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

/// `1 - ε`: above it slerp falls back to a normalized lerp.
const ONE_MINUS_EPS: f32 = 1.0 - f32::EPSILON;
/// Squared-length floor below which a Hermite quaternion falls back to slerp.
const LENGTH_EPS: f32 = 1e-12;
/// Hermite basis coefficient `3`.
const HERMITE_3: f32 = 3.0;
/// Hermite basis coefficient `-2`.
const HERMITE_NEG_2: f32 = -2.0;

/// Three `f32` lanes.
#[derive(Clone, Copy)]
pub struct V3 {
    /// X lane.
    pub x: f32,
    /// Y lane.
    pub y: f32,
    /// Z lane.
    pub z: f32,
}

impl V3 {
    /// Builds a vector from its lanes.
    #[inline(always)]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Linear blend.
    #[inline(always)]
    // qual:allow(dry, duplicate) reason: "shader mirror of the CPU glam lerp; llvm2gpu translates this crate alone"
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
            self.z + (other.z - self.z) * t,
        )
    }
}

/// Quaternion `xyzw`.
#[derive(Clone, Copy)]
pub struct Quat {
    /// X lane.
    pub x: f32,
    /// Y lane.
    pub y: f32,
    /// Z lane.
    pub z: f32,
    /// W lane.
    pub w: f32,
}

#[allow(clippy::should_implement_trait)]
impl Quat {
    /// Identity rotation.
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Builds a quaternion from its lanes.
    #[inline(always)]
    pub const fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Dot product.
    #[inline(always)]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// Quaternion product (glam's `mul_quat`).
    #[inline(always)]
    // qual:allow(dry, duplicate) reason: "shader mirror of glam mul_quat; llvm2gpu translates this crate alone"
    // qual:allow(dry, fragment) reason: "shader mirror of the CPU quaternion product; the parity gate compares the two"
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn mul(self, other: Self) -> Self {
        let (x0, y0, z0, w0) = (self.x, self.y, self.z, self.w);
        let (x1, y1, z1, w1) = (other.x, other.y, other.z, other.w);
        Self::from_xyzw(
            w0 * x1 + x0 * w1 + y0 * z1 - z0 * y1,
            w0 * y1 - x0 * z1 + y0 * w1 + z0 * x1,
            w0 * z1 + x0 * y1 - y0 * x1 + z0 * w1,
            w0 * w1 - x0 * x1 - y0 * y1 - z0 * z1,
        )
    }

    /// glam's `inverse`.
    #[inline(always)]
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn quat_inverse(self) -> Self {
        let squared = self.dot(self);
        Self::from_xyzw(
            -self.x / squared,
            -self.y / squared,
            -self.z / squared,
            self.w / squared,
        )
    }

    /// Spherical interpolation (glam's `slerp`).
    #[inline(always)]
    // qual:allow(dry, duplicate) reason: "shader mirror of glam slerp, same branches as the CPU reference"
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn quat_slerp(self, end: Self, s: f32) -> Self {
        let mut dot = self.dot(end);
        // qual:allow(dry, fragment) reason: "shader mirror of glam slerp, same branches as the CPU reference"
        let mut ex = end.x;
        let mut ey = end.y;
        let mut ez = end.z;
        let mut ew = end.w;
        if dot < 0.0 {
            ex = -ex;
            ey = -ey;
            ez = -ez;
            ew = -ew;
            dot = -dot;
        }
        let (x, y, z, w);
        if dot > ONE_MINUS_EPS {
            let lx = self.x * (1.0 - s) + ex * s;
            let ly = self.y * (1.0 - s) + ey * s;
            let lz = self.z * (1.0 - s) + ez * s;
            let lw = self.w * (1.0 - s) + ew * s;
            let reciprocal = 1.0 / sqrt(lx * lx + ly * ly + lz * lz + lw * lw);
            x = lx * reciprocal;
            y = ly * reciprocal;
            z = lz * reciprocal;
            w = lw * reciprocal;
        } else {
            let theta = sample_acos_approx(dot);
            let scale1 = sin(theta * (1.0 - s));
            let scale2 = sin(theta * s);
            let reciprocal = 1.0 / sin(theta);
            x = (self.x * scale1 + ex * scale2) * reciprocal;
            y = (self.y * scale1 + ey * scale2) * reciprocal;
            z = (self.z * scale1 + ez * scale2) * reciprocal;
            w = (self.w * scale1 + ew * scale2) * reciprocal;
        }
        Self::from_xyzw(x, y, z, w)
    }

    /// Component-wise Hermite blend, then renormalize.
    #[inline(always)]
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn quat_hermite(self, m0: Self, end: Self, m1: Self, dt: f32, s: f32) -> Self {
        let blended = Self::from_xyzw(
            sample_hermite_scalar(self.x, m0.x, end.x, m1.x, dt, s),
            sample_hermite_scalar(self.y, m0.y, end.y, m1.y, dt, s),
            sample_hermite_scalar(self.z, m0.z, end.z, m1.z, dt, s),
            sample_hermite_scalar(self.w, m0.w, end.w, m1.w, dt, s),
        );
        let length_squared = blended.dot(blended);
        if length_squared.is_finite() && length_squared > LENGTH_EPS {
            let reciprocal = 1.0 / sqrt(length_squared);
            Self::from_xyzw(
                blended.x * reciprocal,
                blended.y * reciprocal,
                blended.z * reciprocal,
                blended.w * reciprocal,
            )
        } else {
            self.quat_slerp(end, s)
        }
    }
}

/// Cubic Hermite basis over one scalar segment.
#[inline(always)]
// qual:allow(dry, duplicate) reason: "shader mirror of the CPU Hermite basis; the parity gate compares the two"
pub fn sample_hermite_scalar(p0: f32, m0: f32, p1: f32, m1: f32, dt: f32, s: f32) -> f32 {
    let s2 = s * s;
    let s3 = s2 * s;
    (2.0 * s3 - HERMITE_3 * s2 + 1.0) * p0
        + (s3 - 2.0 * s2 + s) * m0 * dt
        + (HERMITE_NEG_2 * s3 + HERMITE_3 * s2) * p1
        + (s3 - s2) * m1 * dt
}

/// glam's `acos_approx` (the DirectXMath minimax polynomial): the angle the
/// CPU reference's slerp uses, so both sides start from the same theta.
#[inline(always)]
pub fn sample_acos_approx(v: f32) -> f32 {
    let nonnegative = v >= 0.0;
    let x = abs(v);
    let mut omx = 1.0 - x;
    if omx < 0.0 {
        omx = 0.0;
    }
    let root = sqrt(omx);
    let mut result = ACOS_C7 * x + ACOS_C6;
    result = result * x + ACOS_C5;
    result = result * x + ACOS_C4;
    result = result * x + ACOS_C3;
    result = result * x + ACOS_C2;
    result = result * x + ACOS_C1;
    result = result * x + ACOS_C0;
    result *= root;
    if nonnegative {
        result
    } else {
        core::f32::consts::PI - result
    }
}

/// Minimax coefficient of the `acos` polynomial, `x⁷`.
const ACOS_C7: f32 = -0.001_262_491_1;
/// Minimax coefficient, `x⁶`.
const ACOS_C6: f32 = 0.006_670_09;
/// Minimax coefficient, `x⁵`.
const ACOS_C5: f32 = -0.017_088_126;
/// Minimax coefficient, `x⁴`.
const ACOS_C4: f32 = 0.030_891_88;
/// Minimax coefficient, `x³`.
const ACOS_C3: f32 = -0.050_174_303;
/// Minimax coefficient, `x²`.
const ACOS_C2: f32 = 0.088_978_99;
/// Minimax coefficient, `x`.
const ACOS_C1: f32 = -0.214_598_8;
/// Minimax coefficient, the constant term.
#[allow(clippy::approx_constant)]
const ACOS_C0: f32 = 1.570_796_3;

/// One joint pose.
#[derive(Clone, Copy)]
pub struct Trs {
    /// Translation.
    pub t: V3,
    /// Rotation.
    pub r: Quat,
    /// Scale.
    pub s: V3,
}

impl Trs {
    /// Channel-wise blend.
    #[inline(always)]
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            t: self.t.lerp(other.t, t),
            r: self.r.quat_slerp(other.r, t),
            s: self.s.lerp(other.s, t),
        }
    }
}
