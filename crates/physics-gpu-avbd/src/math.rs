//! Pure 6-DOF linear algebra and quaternion helpers shared between CPU AVBD
//! and the GPU AVBD host dispatcher.

use glam::{Mat3, Quat, Vec3};

/// Angular lane offset inside a 6-DOF spatial vector `[linear; 3, angular; 3]`.
pub const ANGULAR_OFFSET: usize = 3;

/// Number of spatial degrees of freedom for a 3D rigid body.
pub const SPATIAL_DOF: usize = 6;

const DEGENERATE_LEN2: f32 = ornis_gpu_abi::thresholds::DEGENERATE;
const NEAR_ZERO: f32 = 1e-9;

/// Hamilton product of two `[x, y, z, w]` quaternions.
pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// Shortest rotation vector taking `b` to `a` (world-space angle-axis).
///
/// Exact angle-axis recovery `2*asin(|xyz|)`, not the chord `2*xyz`.
/// Short-path convention via `w < 0` negation.
pub fn quat_diff_vec(a: Quat, b: Quat) -> Vec3 {
    let qa = a.to_array();
    let qb = b.to_array();
    let r = quat_mul(qa, [-qb[0], -qb[1], -qb[2], qb[3]]);
    let mut xyz = Vec3::new(r[0], r[1], r[2]);
    if r[3] < 0.0 {
        xyz = -xyz;
    }
    let s = xyz.length().min(1.0);
    if s < NEAR_ZERO {
        return Vec3::ZERO;
    }
    xyz * (2.0 * s.asin() / s)
}

/// World-space inertia tensor from a body-frame diagonal and orientation.
pub fn world_inertia(inertia: Vec3, rot: Quat) -> [[f32; 3]; 3] {
    let r = Mat3::from_quat(rot);
    let cols = [r.x_axis, r.y_axis, r.z_axis];
    let mut m = [[0.0f32; ANGULAR_OFFSET]; ANGULAR_OFFSET];
    for a in 0..ANGULAR_OFFSET {
        for b in 0..ANGULAR_OFFSET {
            let ca = [cols[0][a], cols[1][a], cols[2][a]];
            let cb = [cols[0][b], cols[1][b], cols[2][b]];
            m[a][b] =
                ca[0] * inertia.x * cb[0] + ca[1] * inertia.y * cb[1] + ca[2] * inertia.z * cb[2];
        }
    }
    m
}

/// LDLᵀ solver for a symmetric positive-definite 6×6 system `lhs * x = rhs`.
///
/// Returns `None` when any pivot falls at or below `DEGENERATE_LEN2`.
pub fn solve_6x6(
    lhs: [[f32; SPATIAL_DOF]; SPATIAL_DOF],
    rhs: [f32; SPATIAL_DOF],
) -> Option<[f32; SPATIAL_DOF]> {
    let mut l = [[0.0f32; SPATIAL_DOF]; SPATIAL_DOF];
    let mut d = [0.0f32; SPATIAL_DOF];
    for i in 0..SPATIAL_DOF {
        for j in 0..=i {
            let mut s = lhs[i][j];
            for k in 0..j {
                s -= l[i][k] * d[k] * l[j][k];
            }
            if i == j {
                if s <= DEGENERATE_LEN2 {
                    return None;
                }
                d[i] = s;
                l[i][i] = 1.0;
            } else {
                l[i][j] = s / d[j];
            }
        }
    }
    let mut y = [0.0f32; SPATIAL_DOF];
    for i in 0..SPATIAL_DOF {
        let mut s = rhs[i];
        for k in 0..i {
            s -= l[i][k] * y[k];
        }
        y[i] = s;
    }
    let mut z = [0.0f32; SPATIAL_DOF];
    for i in 0..SPATIAL_DOF {
        z[i] = y[i] / d[i];
    }
    let mut x = [0.0f32; SPATIAL_DOF];
    for i in (0..SPATIAL_DOF).rev() {
        let mut s = z[i];
        for k in (i + 1)..SPATIAL_DOF {
            s -= l[k][i] * x[k];
        }
        x[i] = s;
    }
    Some(x)
}
