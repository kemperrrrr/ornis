//! Radiance RGBE decode and encode for equirectangular HDR maps.
//!
//! New-style RLE and uncompressed scanlines both expand to linear RGB.
//! The encoder writes an uncompressed `-Y height +X width` raster.

use super::hdr::{EquirectHdr, HdrDecodeError};
use super::hdr_rle::{RGBE_BYTES, decode_new_rle, is_new_rle};

/// Linear RGB channel count.
const RGB_CHANNELS: usize = 3;
/// OpenEXR magic (`0x01312f76` little-endian).
const EXR_MAGIC: [u8; 4] = [0x76, 0x2f, 0x31, 0x01];

/// Decodes Radiance `.hdr` or OpenEXR bytes into linear RGB.
///
/// # Errors
///
/// [`HdrDecodeError`] when the magic is unknown or the payload is truncated.
pub fn decode_environment(bytes: &[u8]) -> Result<EquirectHdr, HdrDecodeError> {
    if is_radiance(bytes) {
        decode_radiance(bytes)
    } else if bytes.starts_with(&EXR_MAGIC) {
        decode_exr(bytes)
    } else {
        Err(HdrDecodeError::UnknownFormat)
    }
}

fn decode_exr(bytes: &[u8]) -> Result<EquirectHdr, HdrDecodeError> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::OpenExr)
        .map_err(|_| HdrDecodeError::InvalidExr("decode"))?;
    let rgb32 = image.to_rgb32f();
    EquirectHdr::from_rgb(rgb32.width(), rgb32.height(), rgb32.into_raw())
}

pub(super) fn is_radiance(bytes: &[u8]) -> bool {
    bytes.starts_with(b"#?RADIANCE") || bytes.starts_with(b"#?RGBE")
}

pub(super) fn decode_radiance(bytes: &[u8]) -> Result<EquirectHdr, HdrDecodeError> {
    let (width, height, payload) = radiance_raster(bytes)?;
    let rgb = decode_rgbe_payload(payload, width, height)?;
    EquirectHdr::from_rgb(width, height, rgb)
}

fn radiance_raster(bytes: &[u8]) -> Result<(u32, u32, &[u8]), HdrDecodeError> {
    let split = header_end(bytes)?;
    let rest = &bytes[split..];
    let line_end = rest
        .iter()
        .position(|b| *b == b'\n')
        .ok_or(HdrDecodeError::InvalidRadiance("missing resolution"))?;
    let line = std::str::from_utf8(&rest[..line_end])
        .map_err(|_| HdrDecodeError::InvalidRadiance("resolution utf8"))?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != RESOLUTION_TOKENS {
        return Err(HdrDecodeError::InvalidRadiance("resolution line"));
    }
    let height = parse_axis(parts[1])?;
    let width = parse_axis(parts[3])?;
    if parts[0] != "-Y" || parts[2] != "+X" {
        return Err(HdrDecodeError::InvalidRadiance("unsupported orientation"));
    }
    Ok((width, height, &rest[line_end + 1..]))
}

fn header_end(bytes: &[u8]) -> Result<usize, HdrDecodeError> {
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        while i < bytes.len() && bytes[i] != b'\n' {
            i += 1;
        }
        if i >= bytes.len() {
            return Err(HdrDecodeError::InvalidRadiance("truncated header"));
        }
        let line = &bytes[start..i];
        i += 1;
        if line.is_empty() {
            return Ok(i);
        }
    }
    Err(HdrDecodeError::InvalidRadiance("truncated header"))
}

fn parse_axis(token: &str) -> Result<u32, HdrDecodeError> {
    token
        .parse::<u32>()
        .ok()
        .filter(|v| *v > 0)
        .ok_or(HdrDecodeError::InvalidRadiance("resolution value"))
}

fn decode_rgbe_payload(
    payload: &[u8],
    width: u32,
    height: u32,
) -> Result<Vec<f32>, HdrDecodeError> {
    if is_new_rle(payload, width) {
        decode_new_rle(payload, width, height, rgbe_to_linear)
    } else {
        decode_uncompressed(payload, width, height)
    }
}

fn decode_uncompressed(
    payload: &[u8],
    width: u32,
    height: u32,
) -> Result<Vec<f32>, HdrDecodeError> {
    let texels = (width as usize)
        .checked_mul(height as usize)
        .ok_or(HdrDecodeError::BadDimensions)?;
    let need = texels
        .checked_mul(RGBE_BYTES)
        .ok_or(HdrDecodeError::BadDimensions)?;
    if payload.len() < need {
        return Err(HdrDecodeError::InvalidRadiance("truncated pixels"));
    }
    let mut rgb = Vec::with_capacity(texels * RGB_CHANNELS);
    for chunk in payload[..need].chunks_exact(RGBE_BYTES) {
        rgb.extend_from_slice(&rgbe_to_linear(chunk));
    }
    Ok(rgb)
}

fn rgbe_to_linear(rgbe: &[u8]) -> [f32; 3] {
    let exponent = rgbe[3];
    if exponent == 0 {
        return [0.0, 0.0, 0.0];
    }
    let scale = (2.0f32).powi(i32::from(exponent) - RGBE_BIAS);
    [
        f32::from(rgbe[0]) * scale,
        f32::from(rgbe[1]) * scale,
        f32::from(rgbe[2]) * scale,
    ]
}

/// Resolution line token count (`-Y h +X w`).
const RESOLUTION_TOKENS: usize = 4;
/// RGBE exponent bias (`ldexp` offset used by Radiance).
const RGBE_BIAS: i32 = 136;
