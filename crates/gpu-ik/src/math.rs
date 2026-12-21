// qual:allow(srp, file_length=402) reason: "one cohesive module: the scalar quaternion and matrix mirror of glam, split only by type"
//! Scalar quaternion and matrix math for the IK kernel.
//!
//! Every routine mirrors the exact `glam` algorithm the CPU reference
//! (`ornis-animation`) runs, operation for operation: `llvm2gpu` lowers
//! these functions into the WGSL module, and the headless parity gate
//! compares the palette against the host solver. A different but
//! mathematically equal formulation would still drift past the tolerance
//! at branch points (`from_rotation_arc` singularities, slerp's threshold),
//! so the branches and constants are copied, not re-derived.
//!
//! On the host the same functions compile with `gpu-shader`'s real-valued
//! math arms, so the unit tests here compare them against `glam`
//! directly.

use ornis_gpu_shader::cos;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::sqrt;

/// `f32::EPSILON`, the tolerance glam's arc and slerp branches use.
const EPSILON: f32 = f32::EPSILON;
/// `1 - 2·ε`: above it two directions count as equal.
const ONE_MINUS_TWO_EPS: f32 = 1.0 - 2.0 * EPSILON;
/// `1 - ε`: above it slerp falls back to a normalized lerp.
const ONE_MINUS_EPS: f32 = 1.0 - EPSILON;
/// Half of a turn, the 180° arc singularity.
const PI: f32 = core::f32::consts::PI;
/// Half, the angle-to-quaternion factor.
const HALF: f32 = 0.5;

/// Three `f32` lanes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    /// X lane.
    pub x: f32,
    /// Y lane.
    pub y: f32,
    /// Z lane.
    pub z: f32,
}

#[allow(clippy::should_implement_trait)]
impl V3 {
    /// Zero vector.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Builds a vector from its lanes.
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Component-wise sum.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    /// Component-wise difference.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    /// Uniform scale.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn scale_v3(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    /// Component-wise division (the CPU's `/ scalar`, not `· (1/scalar)`
    /// — the rounding differs by an ulp and the parity gate would see it).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn div(self, divisor: f32) -> Self {
        Self::new(self.x / divisor, self.y / divisor, self.z / divisor)
    }

    /// Normalizes unless the vector is zero or non-finite (glam's
    /// `normalize_or_zero`).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn v3_normalize_or_zero(self) -> Self {
        let length = self.length();
        if length > 0.0 && finite(length) == 1 {
            self.scale_v3(1.0 / length)
        } else {
            Self::ZERO
        }
    }

    /// Dot product (the WGSL `dot`, fma-contracted like glam's SIMD arm).
    pub fn dot(self, other: Self) -> f32 {
        dot3(self.x, self.y, self.z, other.x, other.y, other.z)
    }

    /// Euclidean length.
    pub fn length(self) -> f32 {
        length3(self.x, self.y, self.z)
    }

    /// Normalizes by the reciprocal length, like glam's scalar arm.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn normalize(self) -> Self {
        let reciprocal = 1.0 / self.length();
        self.scale_v3(reciprocal)
    }

    /// Cross product.
    pub fn cross3(self, other: Self) -> Self {
        let (ax, ay, az) = (self.x, self.y, self.z);
        let (bx, by, bz) = (other.x, other.y, other.z);
        Self {
            x: cross_lane::<0>(ax, ay, az, bx, by, bz),
            y: cross_lane::<1>(ax, ay, az, bx, by, bz),
            z: cross_lane::<2>(ax, ay, az, bx, by, bz),
        }
    }

    /// Whether every lane is finite (`1`) or not (`0`).
    pub fn is_finite(self) -> u32 {
        if finite(self.x) * finite(self.y) * finite(self.z) == 1 {
            1
        } else {
            0
        }
    }
}

/// Whether `value` is a finite number (`1`) or not (`0`).
///
/// The bound is `1e30` rather than `f32::MAX`: the WGSL printer's form of
/// `f32::MAX` differs by one ulp between platforms (the checked-in artifact
/// gate caught it), and an IK pose lane beyond `1e30` is already garbage.
/// The CPU reference stays exact; the two only differ for absurd inputs.
pub fn finite(value: f32) -> u32 {
    if ornis_gpu_shader::abs(value) <= FINITE_BOUND {
        1
    } else {
        0
    }
}

/// Unit quaternion `xyzw`.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    pub const fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Dot product, in glam's left-to-right order.
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// Quaternion product (glam's `mul_quat`).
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

    /// glam's `inverse`: conjugate divided by the squared length.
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

    /// Normalizes by the reciprocal length (glam's `normalize`).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn normalize(self) -> Self {
        let reciprocal = 1.0 / sqrt(self.dot(self));
        Self::from_xyzw(
            self.x * reciprocal,
            self.y * reciprocal,
            self.z * reciprocal,
            self.w * reciprocal,
        )
    }

    /// Rotates `vector` (glam's `mul_vec3`).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn rotate(self, vector: V3) -> V3 {
        let w = self.w;
        let b = V3::new(self.x, self.y, self.z);
        let b2 = b.dot(b);
        vector
            .scale_v3(w * w - b2)
            .add(b.scale_v3(vector.dot(b) * 2.0))
            .add(b.cross3(vector).scale_v3(w * 2.0))
    }

    /// Rotation of `angle` radians about `axis` (must be unit).
    #[allow(dead_code)]
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn from_axis_angle(axis: V3, angle: f32) -> Self {
        let half = angle * HALF;
        let (s, c) = (sin(half), cos(half));
        Self::from_xyzw(axis.x * s, axis.y * s, axis.z * s, c)
    }

    /// Shortest rotation taking direction `from` onto `to` (glam's
    /// `from_rotation_arc`, singularities included).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn from_rotation_arc(from: V3, to: V3) -> Self {
        let dot = from.dot(to);
        let c = from.cross3(to);
        // Scalar locals with one final construction: returning a struct from
        // several branches lowers to a `memcpy` the translator rejects.
        let mut x = c.x;
        let mut y = c.y;
        let mut z = c.z;
        let mut w = 1.0 + dot;
        if dot > ONE_MINUS_TWO_EPS {
            x = 0.0;
            y = 0.0;
            z = 0.0;
            w = 1.0;
        } else if dot < -ONE_MINUS_TWO_EPS {
            let axis = from.v3_orthonormal();
            let half = PI * HALF;
            let s = sin(half);
            x = axis.x * s;
            y = axis.y * s;
            z = axis.z * s;
            w = cos(half);
        }
        Self::from_xyzw(x, y, z, w).normalize()
    }

    /// Spherical interpolation (glam's `slerp`: shortest path, normalized
    /// lerp above the dot threshold).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn quat_slerp(self, end: Self, s: f32) -> Self {
        let mut dot = self.dot(end);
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
            // glam's `lerp_impl`, normalization written out.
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
            let theta = acos_approx(dot);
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
}

#[allow(clippy::should_implement_trait)]
impl V3 {
    /// Any unit vector orthogonal to this one (glam's
    /// `any_orthonormal_vector`, the Pixar branchless basis).
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn v3_orthonormal(self) -> Self {
        // Rust `signum`: `-1` for a negative value, including `-0.0` (the
        // sign bit), `1` otherwise. WGSL `sign` would return `0` at zero
        // and flip the basis; the bit test keeps the host rule.
        let negative = (self.z.to_bits() & SIGN_BIT) != 0;
        let sign = if negative { -1.0 } else { 1.0 };
        let a = -1.0 / (sign + self.z);
        let b = self.x * self.y * a;
        Self::new(b, sign + self.y * self.y * a, -self.y)
    }
}

/// The `f32` sign bit, for the `signum(-0.0) == -1.0` rule.
const SIGN_BIT: u32 = 0x8000_0000;

/// Four `f32` lanes: one matrix column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V4 {
    /// X lane.
    pub x: f32,
    /// Y lane.
    pub y: f32,
    /// Z lane.
    pub z: f32,
    /// W lane.
    pub w: f32,
}

impl V4 {
    /// Builds a column from its lanes.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Column-major 4×4 matrix, the palette storage layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M4 {
    /// First column.
    pub x_axis: V4,
    /// Second column.
    pub y_axis: V4,
    /// Third column.
    pub z_axis: V4,
    /// Fourth column (translation for affine matrices).
    pub w_axis: V4,
}

#[allow(clippy::should_implement_trait)]
impl M4 {
    /// Identity matrix.
    pub const IDENTITY: Self = Self {
        x_axis: V4::new(1.0, 0.0, 0.0, 0.0),
        y_axis: V4::new(0.0, 1.0, 0.0, 0.0),
        z_axis: V4::new(0.0, 0.0, 1.0, 0.0),
        w_axis: V4::new(0.0, 0.0, 0.0, 1.0),
    };

    /// Builds a matrix from columns.
    pub const fn from_cols(x_axis: V4, y_axis: V4, z_axis: V4, w_axis: V4) -> Self {
        Self {
            x_axis,
            y_axis,
            z_axis,
            w_axis,
        }
    }

    /// glam's `from_scale_rotation_translation`.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn from_scale_rotation_translation(scale: V3, rotation: Quat, translation: V3) -> Self {
        let (x_axis, y_axis, z_axis) = quat_to_axes(rotation);
        Self::from_cols(
            V4::new(
                x_axis.x * scale.x,
                x_axis.y * scale.x,
                x_axis.z * scale.x,
                x_axis.w * scale.x,
            ),
            V4::new(
                y_axis.x * scale.y,
                y_axis.y * scale.y,
                y_axis.z * scale.y,
                y_axis.w * scale.y,
            ),
            V4::new(
                z_axis.x * scale.z,
                z_axis.y * scale.z,
                z_axis.z * scale.z,
                z_axis.w * scale.z,
            ),
            V4::new(translation.x, translation.y, translation.z, 1.0),
        )
    }

    /// `self · rhs`, columns transformed one by one (glam's order).
    pub fn mul(self, rhs: Self) -> Self {
        Self::from_cols(
            self.transform_v4(rhs.x_axis),
            self.transform_v4(rhs.y_axis),
            self.transform_v4(rhs.z_axis),
            self.transform_v4(rhs.w_axis),
        )
    }

    /// `self · vector` (glam's `transform_vect`).
    pub fn transform_v4(self, vector: V4) -> V4 {
        V4::new(
            self.x_axis.x * vector.x
                + self.y_axis.x * vector.y
                + self.z_axis.x * vector.z
                + self.w_axis.x * vector.w,
            self.x_axis.y * vector.x
                + self.y_axis.y * vector.y
                + self.z_axis.y * vector.z
                + self.w_axis.y * vector.w,
            self.x_axis.z * vector.x
                + self.y_axis.z * vector.y
                + self.z_axis.z * vector.z
                + self.w_axis.z * vector.w,
            self.x_axis.w * vector.x
                + self.y_axis.w * vector.y
                + self.z_axis.w * vector.z
                + self.w_axis.w * vector.w,
        )
    }

    /// The 3×3 linear part's columns as vectors.
    pub fn linear_columns(self) -> (V3, V3, V3) {
        (
            V3::new(self.x_axis.x, self.x_axis.y, self.x_axis.z),
            V3::new(self.y_axis.x, self.y_axis.y, self.y_axis.z),
            V3::new(self.z_axis.x, self.z_axis.y, self.z_axis.z),
        )
    }

    /// The inverse-transpose as the palette packs it for normals: the 3×3
    /// cofactor matrix over the determinant, embedded in a 4×4 with the
    /// identity's last column. Degenerate or non-finite determinants
    /// return identity, the CPU fallback.
    // qual:allow(iosp) reason: "a GPU kernel: every storage read and write is a call and the solver branches are logic; there is no allocatable host state to split out"
    pub fn normal_matrix(self) -> Self {
        let (a, b, c) = self.linear_columns();
        let ab = a.cross3(b);
        let determinant = ab.dot(c);
        let mut reciprocal = 0.0;
        if finite(determinant) == 1 && abs_f32(determinant) >= DEGENERATE_DETERMINANT {
            reciprocal = 1.0 / determinant;
        }
        let bc = b.cross3(c).scale_v3(reciprocal);
        let ca = c.cross3(a).scale_v3(reciprocal);
        let ab = ab.scale_v3(reciprocal);
        // Degenerate: the identity basis. Scalars, then one construction
        // point: a branch returning `Self::IDENTITY` lowers to a `memcpy`
        // from a constant that the translator rejects.
        let mut xx = bc.x;
        let mut xy = bc.y;
        let mut xz = bc.z;
        let mut yx = ca.x;
        let mut yy = ca.y;
        let mut yz = ca.z;
        let mut zx = ab.x;
        let mut zy = ab.y;
        let mut zz = ab.z;
        if reciprocal == 0.0 {
            xx = 1.0;
            xy = 0.0;
            xz = 0.0;
            yx = 0.0;
            yy = 1.0;
            yz = 0.0;
            zx = 0.0;
            zy = 0.0;
            zz = 1.0;
        }
        Self::from_cols(
            V4::new(xx, xy, xz, 0.0),
            V4::new(yx, yy, yz, 0.0),
            V4::new(zx, zy, zz, 0.0),
            V4::new(0.0, 0.0, 0.0, 1.0),
        )
    }
}

/// Determinant floor of [`M4::normal_matrix`] (the CPU `DEGENERATE_LEN2`).
const DEGENERATE_DETERMINANT: f32 = 1e-12;

/// Absolute value without the `gpu-shader` import (host and device agree here).
pub fn abs_f32(value: f32) -> f32 {
    if value < 0.0 { -value } else { value }
}

/// Rotation matrix columns of a quaternion (glam's `quat_to_axes`).
fn quat_to_axes(rotation: Quat) -> (V4, V4, V4) {
    let (x, y, z, w) = (rotation.x, rotation.y, rotation.z, rotation.w);
    let x2 = x + x;
    let y2 = y + y;
    let z2 = z + z;
    let xx = x * x2;
    let xy = x * y2;
    let xz = x * z2;
    let yy = y * y2;
    let yz = y * z2;
    let zz = z * z2;
    let wx = w * x2;
    let wy = w * y2;
    let wz = w * z2;
    (
        V4::new(1.0 - (yy + zz), xy + wz, xz - wy, 0.0),
        V4::new(xy - wz, 1.0 - (xx + zz), yz + wx, 0.0),
        V4::new(xz + wy, yz - wx, 1.0 - (xx + yy), 0.0),
    )
}

/// glam's `acos_approx` (the DirectXMath minimax polynomial): the angle the
/// CPU reference's slerp uses, so both sides start from the same theta.
pub fn acos_approx(v: f32) -> f32 {
    let nonnegative = v >= 0.0;
    let x = abs_f32(v);
    let mut omx = 1.0 - x;
    if omx < 0.0 {
        omx = 0.0;
    }
    let root = sqrt(omx);
    // 7-degree minimax approximation, coefficient order as glam writes it
    // (Horner, one statement per coefficient: the same arithmetic, written so
    // it can be read).
    let mut result = ACOS_C7 * x + ACOS_C6;
    result = result * x + ACOS_C5;
    result = result * x + ACOS_C4;
    result = result * x + ACOS_C3;
    result = result * x + ACOS_C2;
    result = result * x + ACOS_C1;
    result = result * x + ACOS_C0;
    result *= root;
    if nonnegative { result } else { PI - result }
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
/// Minimax coefficient, the constant term (`π/2`, one ulp below the f32
/// `FRAC_PI_2` constant: glam's literal is what the CPU rounds with).
#[allow(clippy::approx_constant)]
const ACOS_C0: f32 = 1.570_796_3;

/// Magnitude above which a pose lane is treated as non-finite on the GPU.
///
/// `f32::MAX` would be exact, but the WGSL printer's text form of it differs
/// by one ulp between platforms (the checked-in artifact gate caught it), and
/// an IK pose lane beyond `1e30` is already garbage. The CPU reference stays
/// exact; the two only differ for absurd inputs.
pub const FINITE_BOUND: f32 = 1.0e30;

#[cfg(test)]
mod tests {
    use glam::{Mat4, Quat as GQuat, Vec3 as GVec3};

    use super::*;

    fn v(g: GVec3) -> V3 {
        V3::new(g.x, g.y, g.z)
    }

    fn gq(q: Quat) -> GQuat {
        GQuat::from_xyzw(q.x, q.y, q.z, q.w)
    }

    fn q(g: GQuat) -> Quat {
        Quat::from_xyzw(g.x, g.y, g.z, g.w)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "expected {b}, got {a}");
    }

    #[test]
    fn vector_arithmetic_matches_glam() {
        let a = GVec3::new(1.0, -2.0, 0.5);
        let b = GVec3::new(-0.25, 4.0, 2.0);
        let sum = v(a).add(v(b));
        let expected = a + b;
        close(sum.x, expected.x);
        close(sum.y, expected.y);
        close(sum.z, expected.z);
        let difference = v(a).sub(v(b));
        let expected = a - b;
        close(difference.x, expected.x);
        close(difference.y, expected.y);
        close(difference.z, expected.z);
        let divided = v(a).div(2.5);
        let expected = a / 2.5;
        close(divided.x, expected.x);
        close(divided.y, expected.y);
        close(divided.z, expected.z);
        let normalized = v(a).v3_normalize_or_zero();
        let expected = a.normalize_or_zero();
        close(normalized.x, expected.x);
        close(normalized.y, expected.y);
        close(normalized.z, expected.z);
        assert_eq!(V3::ZERO.v3_normalize_or_zero(), V3::ZERO);
        assert_eq!(v(a).is_finite(), 1);
        assert_eq!(V3::new(f32::NAN, 0.0, 0.0).is_finite(), 0);
        assert_eq!(V3::new(f32::INFINITY, 0.0, 0.0).is_finite(), 0);
    }

    #[test]
    fn quat_products_match_glam() {
        let a = GQuat::from_rotation_z(0.3);
        let b = GQuat::from_rotation_x(-1.2);
        let got = q(a).mul(q(b));
        let expected = a * b;
        for (lane, want) in [
            (got.x, expected.x),
            (got.y, expected.y),
            (got.z, expected.z),
            (got.w, expected.w),
        ] {
            close(lane, want);
        }
        let inverse = q(a).quat_inverse();
        for (lane, want) in [
            (inverse.x, a.inverse().x),
            (inverse.y, a.inverse().y),
            (inverse.z, a.inverse().z),
            (inverse.w, a.inverse().w),
        ] {
            close(lane, want);
        }
    }

    #[test]
    fn rotate_matches_glam() {
        let rotation = GQuat::from_rotation_y(0.7);
        let vector = GVec3::new(0.3, -1.0, 2.0);
        let got = q(rotation).rotate(v(vector));
        let expected = rotation * vector;
        close(got.x, expected.x);
        close(got.y, expected.y);
        close(got.z, expected.z);
    }

    #[test]
    fn arc_matches_glam_at_every_branch() {
        let cases = [
            (GVec3::X, GVec3::X),
            (GVec3::X, -GVec3::X),
            (GVec3::X, GVec3::Y),
            (
                GVec3::new(0.3, -0.4, 0.5).normalize(),
                GVec3::new(-0.6, 0.2, 0.7).normalize(),
            ),
            (-GVec3::Z, GVec3::Y),
        ];
        for (from, to) in cases {
            let got = Quat::from_rotation_arc(v(from), v(to));
            let expected = GQuat::from_rotation_arc(from, to);
            // `q` and `-q` are the same rotation; compare the rotated vector.
            let probe = GVec3::new(1.0, 2.0, -0.5);
            let got_v = gq(got) * probe;
            let want_v = expected * probe;
            close(got_v.x, want_v.x);
            close(got_v.y, want_v.y);
            close(got_v.z, want_v.z);
        }
    }

    #[test]
    fn slerp_matches_glam_on_both_paths() {
        let a = GQuat::from_rotation_z(0.2);
        let b = GQuat::from_rotation_x(1.4);
        for t in [0.0, 0.25, 0.5, 0.9, 1.0] {
            let got = q(a).quat_slerp(q(b), t);
            let expected = a.slerp(b, t);
            close(got.x, expected.x);
            close(got.y, expected.y);
            close(got.z, expected.z);
            close(got.w, expected.w);
        }
        // Nearly parallel: the normalized-lerp branch.
        let near = GQuat::from_rotation_z(0.2 + 1e-7);
        let got = q(a).quat_slerp(q(near), 0.5);
        let expected = a.slerp(near, 0.5);
        close(got.x, expected.x);
        close(got.w, expected.w);
    }

    #[test]
    fn local_matrix_matches_glam() {
        let scale = GVec3::new(2.0, 0.5, 1.5);
        let rotation = GQuat::from_rotation_z(0.8);
        let translation = GVec3::new(1.0, -2.0, 3.0);
        let got = M4::from_scale_rotation_translation(v(scale), q(rotation), v(translation));
        let expected = Mat4::from_scale_rotation_translation(scale, rotation, translation);
        assert_eq!(got.x_axis.w, 0.0);
        let columns = [got.x_axis, got.y_axis, got.z_axis, got.w_axis];
        for (column, want) in columns.iter().zip(expected.to_cols_array_2d().iter()) {
            for (lane, expected_lane) in [column.x, column.y, column.z, column.w]
                .iter()
                .zip(want.iter())
            {
                close(*lane, *expected_lane);
            }
        }
    }

    #[test]
    fn matrix_product_and_normal_match_glam() {
        let a = Mat4::from_rotation_z(0.5) * Mat4::from_translation(GVec3::X);
        let b = Mat4::from_scale(GVec3::new(2.0, 1.0, 0.25));
        let to_m4 = |m: Mat4| {
            let c = m.to_cols_array_2d();
            M4::from_cols(
                V4::new(c[0][0], c[0][1], c[0][2], c[0][3]),
                V4::new(c[1][0], c[1][1], c[1][2], c[1][3]),
                V4::new(c[2][0], c[2][1], c[2][2], c[2][3]),
                V4::new(c[3][0], c[3][1], c[3][2], c[3][3]),
            )
        };
        let product = to_m4(a).mul(to_m4(b));
        let expected = a * b;
        let got = product;
        let columns = [got.x_axis, got.y_axis, got.z_axis, got.w_axis];
        for (column, want) in columns.iter().zip(expected.to_cols_array_2d().iter()) {
            for (lane, expected_lane) in [column.x, column.y, column.z, column.w]
                .iter()
                .zip(want.iter())
            {
                close(*lane, *expected_lane);
            }
        }
        // The normal matrix is glam's inverse-transpose of the 3×3.
        let normal = product.normal_matrix();
        let expected_normal =
            Mat4::from_mat3(glam::Mat3::from_mat4(expected.inverse().transpose()));
        let columns = [normal.x_axis, normal.y_axis, normal.z_axis, normal.w_axis];
        for (column, want) in columns
            .iter()
            .zip(expected_normal.to_cols_array_2d().iter())
        {
            for (lane, expected_lane) in [column.x, column.y, column.z, column.w]
                .iter()
                .zip(want.iter())
            {
                close(*lane, *expected_lane);
            }
        }
        // A degenerate matrix falls back to identity, like the CPU path.
        let zero = M4::from_scale_rotation_translation(V3::ZERO, Quat::IDENTITY, V3::ZERO);
        assert_eq!(zero.normal_matrix(), M4::IDENTITY);
    }
}
