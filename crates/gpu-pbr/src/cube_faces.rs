//! Cube-face selection for a point light packed into the shadow atlas.
//!
//! The six faces sit in one row, in the hardware cube-map order. This
//! module names that order so the shadow lookup stays a scalar helper
//! the translator can inline, instead of another cluster in the cascade
//! file.

use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::abs;

use crate::layout::NDC_TO_UV_HALF;

/// Atlas face index of the −X cube face. +X is the zero the selector starts from.
const FACE_NEG_X: f32 = 1.0;
/// Atlas face index of the +Y cube face.
const FACE_POS_Y: f32 = 2.0;
/// Atlas face index of the −Y cube face.
const FACE_NEG_Y: f32 = 3.0;
/// Atlas face index of the +Z cube face.
const FACE_POS_Z: f32 = 4.0;
/// Atlas face index of the −Z cube face.
const FACE_NEG_Z: f32 = 5.0;

/// Face index and cube-map `(s, t)` for a direction, Vulkan/OpenGL order.
///
/// Faces run +X, −X, +Y, −Y, +Z, −Z. `t = 0` is the top of the face, which
/// is where the mirrored cube render stores the hardware sampler's v=0.
#[inline(always)]
pub(crate) fn face_st(dir: Vec3) -> (f32, f32, f32) {
    let ax = abs(dir.x);
    let ay = abs(dir.y);
    let az = abs(dir.z);
    let major = if az > ay { az } else { ay };
    let major = if major > ax { major } else { ax };
    let mut face = 0.0;
    let mut sc = -dir.z;
    let mut tc = -dir.y;
    if ax >= ay && ax >= az {
        if dir.x < 0.0 {
            face = FACE_NEG_X;
            sc = dir.z;
        }
    } else if ay >= az {
        face = FACE_POS_Y;
        sc = dir.x;
        tc = dir.z;
        if dir.y < 0.0 {
            face = FACE_NEG_Y;
            tc = -dir.z;
        }
    } else {
        face = FACE_POS_Z;
        sc = dir.x;
        if dir.z < 0.0 {
            face = FACE_NEG_Z;
            sc = -dir.x;
        }
    }
    let u = (sc / major) * NDC_TO_UV_HALF + NDC_TO_UV_HALF;
    let v = (tc / major) * NDC_TO_UV_HALF + NDC_TO_UV_HALF;
    (face, u, v)
}

#[cfg(test)]
mod tests {
    use ornis_gpu_shader::Vec3;

    use super::FACE_NEG_X;
    use super::FACE_NEG_Y;
    use super::FACE_NEG_Z;
    use super::FACE_POS_Y;
    use super::FACE_POS_Z;
    use super::face_st;
    use crate::layout::NDC_TO_UV_HALF;

    /// How far a face index or a UV may sit from the exact centre.
    const FACE_UV_EPS: f32 = 0.0001;

    /// Each major axis lands on its face, at the centre of that face.
    #[test]
    fn face_st_centers_each_major_axis() {
        let cases = [
            (Vec3::new(1.0, 0.0, 0.0), 0.0),
            (Vec3::new(-1.0, 0.0, 0.0), FACE_NEG_X),
            (Vec3::new(0.0, 1.0, 0.0), FACE_POS_Y),
            (Vec3::new(0.0, -1.0, 0.0), FACE_NEG_Y),
            (Vec3::new(0.0, 0.0, 1.0), FACE_POS_Z),
            (Vec3::new(0.0, 0.0, -1.0), FACE_NEG_Z),
        ];
        for (dir, face) in cases {
            let (got, u, v) = face_st(dir);
            assert!((got - face).abs() < FACE_UV_EPS, "{got} vs {face}");
            assert!((u - NDC_TO_UV_HALF).abs() < FACE_UV_EPS, "u {u}");
            assert!((v - NDC_TO_UV_HALF).abs() < FACE_UV_EPS, "v {v}");
        }
    }

    /// +X face: −Z increases s, −Y increases t. Those are the hardware
    /// cube-map axes, so an atlas tile rendered with the mirrored VP
    /// is sampled at the same texel the cube sampler would read.
    #[test]
    fn face_st_plus_x_follows_the_hardware_axes() {
        let (face, u, v) = face_st(Vec3::new(2.0, -1.0, -1.0));
        assert!((face - 0.0).abs() < FACE_UV_EPS, "{face}");
        assert!(u > NDC_TO_UV_HALF, "{u}");
        assert!(v > NDC_TO_UV_HALF, "{v}");
    }
}
