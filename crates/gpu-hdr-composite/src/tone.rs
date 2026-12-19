//! Tone curves of the HDR composite (#164): ACES, AgX, Khronos PBR Neutral
//! and the id dispatch the grade uniform selects.
//!
//! Kept beside the composite kernel rather than inside it so the entry file
//! stays under the module budget; the translator links both files of the crate
//! into one wasm module, so a helper here is an ordinary `naga::Function`.

use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::log2;
use ornis_gpu_shader::mix;
use ornis_gpu_shader::pow;

use crate::aces_lane;
use crate::maxf;
use crate::minf;

/// AgX lowest log2 exposure.
const AGX_MIN_EV: f32 = -12.473_93;
/// AgX highest log2 exposure.
const AGX_MAX_EV: f32 = 4.026_069;

// The reference implementation (three.js) lists both AgX matrices in GLSL
// `mat3(...)` order, which is column-major. The constants below are the
// transpose of that literal list, i.e. the mathematical matrix in row-major
// order: every row sums to one so white stays white, and a neutral grey maps
// to a neutral grey.

/// AgX inset matrix row 0, column 0 (linear sRGB → AgX working space).
const AGX_INSET_00: f32 = 0.856_627_15;
/// AgX inset matrix row 0, column 1.
const AGX_INSET_01: f32 = 0.095_121_24;
/// AgX inset matrix row 0, column 2.
const AGX_INSET_02: f32 = 0.048_251_61;
/// AgX inset matrix row 1, column 0.
const AGX_INSET_10: f32 = 0.137_318_97;
/// AgX inset matrix row 1, column 1.
const AGX_INSET_11: f32 = 0.761_242;
/// AgX inset matrix row 1, column 2.
const AGX_INSET_12: f32 = 0.101_439_04;
/// AgX inset matrix row 2, column 0.
const AGX_INSET_20: f32 = 0.111_898_21;
/// AgX inset matrix row 2, column 1.
const AGX_INSET_21: f32 = 0.076_799_42;
/// AgX inset matrix row 2, column 2.
const AGX_INSET_22: f32 = 0.811_302_37;
/// AgX outset matrix row 0, column 0 (AgX working space → linear sRGB).
const AGX_OUTSET_00: f32 = 1.127_100_6;
/// AgX outset matrix row 0, column 1.
const AGX_OUTSET_01: f32 = -0.110_606_64;
/// AgX outset matrix row 0, column 2.
const AGX_OUTSET_02: f32 = -0.016_493_94;
/// AgX outset matrix row 1, column 0.
const AGX_OUTSET_10: f32 = -0.141_329_76;
/// AgX outset matrix row 1, column 1.
const AGX_OUTSET_11: f32 = 1.157_823_7;
/// AgX outset matrix row 1, column 2.
const AGX_OUTSET_12: f32 = -0.016_493_94;
/// AgX outset matrix row 2, column 0.
const AGX_OUTSET_20: f32 = -0.141_329_76;
/// AgX outset matrix row 2, column 1.
const AGX_OUTSET_21: f32 = -0.110_606_64;
/// AgX outset matrix row 2, column 2.
const AGX_OUTSET_22: f32 = 1.251_936_4;
/// AgX: floor before `log2` (black stays finite).
const AGX_LOG_FLOOR: f32 = 1e-10;
/// AgX contrast polynomial scale of the sixth-degree term.
const AGX_CONTRAST_6: f32 = 15.5;
/// AgX contrast polynomial scale of the fifth-degree term.
const AGX_CONTRAST_5: f32 = -40.14;
/// AgX contrast polynomial scale of the fourth-degree term.
const AGX_CONTRAST_4: f32 = 31.96;
/// AgX contrast polynomial scale of the third-degree term.
const AGX_CONTRAST_3: f32 = -6.868;
/// AgX contrast polynomial scale of the quadratic term.
const AGX_CONTRAST_2: f32 = 0.4298;
/// AgX contrast polynomial scale of the linear term.
const AGX_CONTRAST_1: f32 = 0.1191;
/// AgX contrast polynomial constant term.
const AGX_CONTRAST_0: f32 = -0.00232;
/// Exponent of the AgX display transform's final power.
const AGX_POWER: f32 = 2.2;

/// Khronos PBR Neutral peak below which the curve is the identity.
const KHRONOS_START_COMPRESSION: f32 = 0.8 - 0.04;
/// Khronos PBR Neutral desaturation of the compressed peak.
const KHRONOS_DESATURATION: f32 = 0.15;
/// Khronos PBR Neutral: darkest channel below which the toe is quadratic.
const KHRONOS_TOE_THRESHOLD: f32 = 0.08;
/// Khronos PBR Neutral: quadratic toe coefficient.
const KHRONOS_TOE_SCALE: f32 = 6.25;
/// Khronos PBR Neutral: constant toe offset above the threshold.
const KHRONOS_TOE_OFFSET: f32 = 0.04;

/// Tonemapper id of ACES (`0`), packed in an `f32` grade lane.
const TONEMAPPER_ACES: f32 = 0.0;
/// Tonemapper id of AgX (`1`).
const TONEMAPPER_AGX: f32 = 1.0;
/// Tonemapper id of Khronos PBR Neutral (`2`).
const TONEMAPPER_KHRONOS: f32 = 2.0;

/// AgX inset matrix (linear sRGB → AgX working space) applied to `color`.
// qual:allow(dry, duplicate) reason: "the inset and outset are structurally the same 3x3 dot product; their coefficients are the whole difference"
#[inline(always)]
fn agx_inset(color: Vec3) -> Vec3 {
    Vec3::new(
        AGX_INSET_00 * color.x + AGX_INSET_01 * color.y + AGX_INSET_02 * color.z,
        AGX_INSET_10 * color.x + AGX_INSET_11 * color.y + AGX_INSET_12 * color.z,
        AGX_INSET_20 * color.x + AGX_INSET_21 * color.y + AGX_INSET_22 * color.z,
    )
}

/// AgX outset matrix (AgX working space → linear sRGB) applied to `color`.
// qual:allow(dry, duplicate) reason: "the inset and outset are structurally the same 3x3 dot product; their coefficients are the whole difference"
#[inline(always)]
fn agx_outset(color: Vec3) -> Vec3 {
    Vec3::new(
        AGX_OUTSET_00 * color.x + AGX_OUTSET_01 * color.y + AGX_OUTSET_02 * color.z,
        AGX_OUTSET_10 * color.x + AGX_OUTSET_11 * color.y + AGX_OUTSET_12 * color.z,
        AGX_OUTSET_20 * color.x + AGX_OUTSET_21 * color.y + AGX_OUTSET_22 * color.z,
    )
}

/// One lane of the AgX contrast polynomial, clamped to the display range.
#[inline(always)]
fn agx_contrast(x: f32) -> f32 {
    let x2 = x * x;
    let x4 = x2 * x2;
    clamp(
        AGX_CONTRAST_6 * x4 * x2
            + AGX_CONTRAST_5 * x4 * x
            + AGX_CONTRAST_4 * x4
            + AGX_CONTRAST_3 * x2 * x
            + AGX_CONTRAST_2 * x2
            + AGX_CONTRAST_1 * x
            + AGX_CONTRAST_0,
        0.0,
        1.0,
    )
}

/// AgX-style filmic curve: log2 encode, inset matrix, sigmoid, outset.
#[inline(always)]
pub(crate) fn agx_color(color: Vec3) -> Vec3 {
    let inset = agx_inset(color);
    let x = (log2(maxf(inset.x, AGX_LOG_FLOOR)) - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV);
    let y = (log2(maxf(inset.y, AGX_LOG_FLOOR)) - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV);
    let z = (log2(maxf(inset.z, AGX_LOG_FLOOR)) - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV);
    let contrasted = Vec3::new(
        agx_contrast(clamp(x, 0.0, 1.0)),
        agx_contrast(clamp(y, 0.0, 1.0)),
        agx_contrast(clamp(z, 0.0, 1.0)),
    );
    let powered = Vec3::new(
        pow(contrasted.x, AGX_POWER),
        pow(contrasted.y, AGX_POWER),
        pow(contrasted.z, AGX_POWER),
    );
    let outset = agx_outset(powered);
    Vec3::new(
        maxf(outset.x, 0.0),
        maxf(outset.y, 0.0),
        maxf(outset.z, 0.0),
    )
}

/// Khronos PBR Neutral tone curve.
#[inline(always)]
pub(crate) fn khronos_neutral(color: Vec3) -> Vec3 {
    let darkest = minf(color.x, minf(color.y, color.z));
    let offset = if darkest < KHRONOS_TOE_THRESHOLD {
        darkest - KHRONOS_TOE_SCALE * darkest * darkest
    } else {
        KHRONOS_TOE_OFFSET
    };
    let shifted = Vec3::new(color.x - offset, color.y - offset, color.z - offset);
    let peak = maxf(shifted.x, maxf(shifted.y, shifted.z));
    if peak < KHRONOS_START_COMPRESSION {
        return shifted;
    }
    let distance = 1.0 - KHRONOS_START_COMPRESSION;
    let new_peak = 1.0 - distance * distance / (peak + distance - KHRONOS_START_COMPRESSION);
    let scale = new_peak / peak;
    let compressed = Vec3::new(shifted.x * scale, shifted.y * scale, shifted.z * scale);
    let blend = 1.0 - 1.0 / (KHRONOS_DESATURATION * (peak - new_peak) + 1.0);
    Vec3::new(
        mix(compressed.x, new_peak, blend),
        mix(compressed.y, new_peak, blend),
        mix(compressed.z, new_peak, blend),
    )
}

/// Tone curve selected by the shader id (0 ACES, 1 AgX, 2 Khronos, 3 none).
///
/// The id arrives in an `f32` lane of the grade uniform, so it is compared
/// for equality: the host packs the exact small integers `0..=3`, every one
/// exactly representable. A `u32` lane would need a mixed-type uniform slot
/// the `vec4<f32>` grade block does not have.
#[inline(always)]
pub(crate) fn tonemap_color(id: f32, color: Vec3) -> Vec3 {
    if id == TONEMAPPER_ACES {
        Vec3::new(aces_lane(color.x), aces_lane(color.y), aces_lane(color.z))
    } else if id == TONEMAPPER_AGX {
        agx_color(color)
    } else if id == TONEMAPPER_KHRONOS {
        khronos_neutral(color)
    } else {
        Vec3::new(
            clamp(color.x, 0.0, 1.0),
            clamp(color.y, 0.0, 1.0),
            clamp(color.z, 0.0, 1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{agx_color, khronos_neutral, tonemap_color};
    use ornis_gpu_shader::Vec3;

    /// Ids select the curves: 0 is ACES on every lane, 3 clamps.
    #[test]
    fn tonemapper_ids_select_the_curve() {
        let color = Vec3::new(0.2, 0.4, 0.6);
        let aces = tonemap_color(0.0, color);
        assert_eq!(aces.x, crate::aces_lane(color.x));
        assert_eq!(aces.y, crate::aces_lane(color.y));
        assert_eq!(aces.z, crate::aces_lane(color.z));
        let none = tonemap_color(3.0, Vec3::new(-1.0, 0.5, 2.0));
        assert_eq!((none.x, none.y, none.z), (0.0, 0.5, 1.0));
    }

    /// Every curve keeps a neutral grey neutral: the three output channels of
    /// `[g; 3]` stay within 1e-3 of each other over the HDR ramp. This is the
    /// check a transposed AgX matrix fails (grey picks up a blue tint).
    #[test]
    fn every_curve_preserves_neutral_grey() {
        for id in [0.0_f32, 1.0, 2.0, 3.0] {
            for step in 1..=1600 {
                let value = step as f32 * 0.01;
                let mapped = tonemap_color(id, Vec3::new(value, value, value));
                assert!(
                    (mapped.x - mapped.y).abs() < 1e-3 && (mapped.y - mapped.z).abs() < 1e-3,
                    "id {id} tints neutral {value}: {mapped:?}"
                );
            }
        }
    }

    /// Every curve is monotone on a grey ramp and never returns NaN.
    #[test]
    fn every_curve_is_monotone_on_grey() {
        for id in [0.0_f32, 1.0, 2.0] {
            let mut previous = -1.0;
            for step in 0..=32 {
                let value = step as f32 / 16.0;
                let mapped = tonemap_color(id, Vec3::new(value, value, value)).y;
                assert!(mapped.is_finite(), "id {id} at {value} is not finite");
                assert!(
                    mapped >= previous - 1e-4,
                    "id {id} must be monotone at {value}"
                );
                previous = mapped;
            }
        }
    }

    /// AgX and Khronos compress the bright end instead of clipping.
    #[test]
    fn curves_compress_bright_values() {
        for color in [
            agx_color(Vec3::new(16.0, 16.0, 16.0)),
            khronos_neutral(Vec3::new(16.0, 16.0, 16.0)),
        ] {
            assert!(color.y <= 1.1, "must compress, got {color:?}");
            assert!(color.y > 0.5, "must not crush, got {color:?}");
        }
    }
}
