//! Uncompressed Radiance RGBE encode for equirectangular HDR fixtures.
//!
//! Tests round-trip a linear RGB image through this encoder and the
//! decoder in [`super::hdr_radiance`]. The raster is `-Y height +X width`.

use super::hdr::EquirectHdr;

/// RGBE mantissa scale (`256`).
const RGBE_MANTISSA: f32 = 256.0;
/// Smallest peak that encodes as a non-zero RGBE texel.
const RGBE_MIN: f32 = 1.0e-32;
/// Exponent stored as `E + 128` in the RGBE byte.
const RGBE_EXP_BIAS: i32 = 128;
/// IEEE-754 binary32 exponent shift.
const F32_EXP_SHIFT: u32 = 23;
/// IEEE-754 binary32 exponent mask.
const F32_EXP_MASK: u32 = 0xff;
/// IEEE-754 binary32 exponent bias.
const F32_EXP_BIAS: i32 = 127;
/// IEEE-754 binary32 mantissa mask.
const F32_MANT_MASK: u32 = 0x007f_ffff;
/// Hidden bit placed so the extracted mantissa sits in `[0.5, 1)`.
const F32_IMPLICIT_HALF: u32 = 0x3f00_0000;

pub(super) fn encode_radiance(image: &EquirectHdr) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n");
    let header = format!("-Y {} +X {}\n", image.height, image.width);
    out.extend_from_slice(header.as_bytes());
    for y in 0..image.height {
        for x in 0..image.width {
            let rgb = image.texel(x, y).unwrap_or([0.0, 0.0, 0.0]);
            out.extend_from_slice(&linear_to_rgbe(rgb));
        }
    }
    out
}

fn linear_to_rgbe(rgb: [f32; 3]) -> [u8; 4] {
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    if peak < RGBE_MIN {
        return [0, 0, 0, 0];
    }
    let (mantissa, exponent) = frexp_peak(peak);
    let scale = mantissa * RGBE_MANTISSA / peak;
    [
        (rgb[0] * scale) as u8,
        (rgb[1] * scale) as u8,
        (rgb[2] * scale) as u8,
        (exponent + RGBE_EXP_BIAS) as u8,
    ]
}

fn frexp_peak(peak: f32) -> (f32, i32) {
    let bits = peak.to_bits();
    let exp = ((bits >> F32_EXP_SHIFT) & F32_EXP_MASK) as i32 - F32_EXP_BIAS;
    let mantissa_bits = (bits & F32_MANT_MASK) | F32_IMPLICIT_HALF;
    let mantissa = f32::from_bits(mantissa_bits);
    (mantissa, exp + 1)
}
