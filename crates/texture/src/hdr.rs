//! Radiance RGBE (`.hdr`) and OpenEXR environment maps as linear float RGB.
//!
//! Equirectangular HDRIs store more than 8-bit colour: a sun disc is orders
//! of magnitude brighter than the sky. This module decodes those files into
//! [`EquirectHdr`], a dense linear-RGB image the renderer converts to a
//! cubemap. Decode is CPU-only and rejects truncated or non-HDR payloads.

/// Linear RGB equirectangular environment, row-major from the top row.
#[derive(Debug, Clone, PartialEq)]
pub struct EquirectHdr {
    /// Width in texels.
    pub width: u32,
    /// Height in texels.
    pub height: u32,
    /// Interleaved RGB, `width * height * 3` finite floats.
    pub rgb: Vec<f32>,
}

/// Why an environment file could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HdrDecodeError {
    /// The bytes are neither Radiance RGBE nor OpenEXR.
    #[error("environment file is not Radiance HDR or OpenEXR")]
    UnknownFormat,
    /// The Radiance header or pixel payload is truncated or malformed.
    #[error("invalid Radiance HDR: {0}")]
    InvalidRadiance(&'static str),
    /// OpenEXR decode failed.
    #[error("invalid OpenEXR environment: {0}")]
    InvalidExr(&'static str),
    /// Width or height is zero, or the RGB buffer length does not match.
    #[error("environment image has empty or mismatched dimensions")]
    BadDimensions,
}

impl EquirectHdr {
    /// Builds an image from interleaved linear RGB.
    ///
    /// # Errors
    ///
    /// [`HdrDecodeError::BadDimensions`] when either edge is zero or `rgb`
    /// is not exactly `width * height * 3` floats.
    pub fn from_rgb(width: u32, height: u32, rgb: Vec<f32>) -> Result<Self, HdrDecodeError> {
        if width == 0 || height == 0 {
            return Err(HdrDecodeError::BadDimensions);
        }
        let image = Self { width, height, rgb };
        image.validate_len()?;
        Ok(image)
    }

    fn validate_len(&self) -> Result<(), HdrDecodeError> {
        let expected = rgb_len(self.width, self.height)?;
        if self.rgb.len() != expected {
            return Err(HdrDecodeError::BadDimensions);
        }
        Ok(())
    }

    /// Linear RGB of the texel at `(x, y)`, or `None` when out of bounds.
    pub fn texel(&self, x: u32, y: u32) -> Option<[f32; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = rgb_index(self.width, x, y);
        Some([self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]])
    }

    /// Bilinear sample. `u` wraps in longitude; `v` clamps at the poles.
    pub fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        if self.rgb.is_empty() || self.width == 0 || self.height == 0 {
            return [0.0; RGB_CHANNELS];
        }
        sample_equirect(self, u, v)
    }
}

/// Encodes a linear RGB image as uncompressed Radiance RGBE.
///
/// Used by tests and by tools that need a round-trip fixture. The encoder
/// writes a `-Y height +X width` raster, top row first.
pub fn encode_radiance(image: &EquirectHdr) -> Vec<u8> {
    crate::hdr_encode::encode_radiance(image)
}

fn rgb_len(width: u32, height: u32) -> Result<usize, HdrDecodeError> {
    let texels = (width as usize)
        .checked_mul(height as usize)
        .ok_or(HdrDecodeError::BadDimensions)?;
    texels
        .checked_mul(RGB_CHANNELS)
        .ok_or(HdrDecodeError::BadDimensions)
}

pub(super) fn rgb_index(width: u32, x: u32, y: u32) -> usize {
    (y as usize * width as usize + x as usize) * RGB_CHANNELS
}

fn sample_equirect(image: &EquirectHdr, u: f32, v: f32) -> [f32; 3] {
    let uu = wrap01(u);
    let vv = v.clamp(0.0, 1.0);
    let x = uu * image.width as f32 - TEXEL_CENTER;
    let y = vv * image.height as f32 - TEXEL_CENTER;
    bilinear_rgb(image, x, y)
}

fn wrap01(u: f32) -> f32 {
    let wrapped = u - u.floor();
    if wrapped >= 1.0 { 0.0 } else { wrapped }
}

fn bilinear_rgb(image: &EquirectHdr, x: f32, y: f32) -> [f32; 3] {
    let x0 = x.floor();
    let y0 = y.floor();
    let tx = x - x0;
    let ty = y - y0;
    let x0i = wrap_index(x0 as i32, image.width);
    let x1i = wrap_index(x0 as i32 + 1, image.width);
    let y0i = clamp_index(y0 as i32, image.height);
    let y1i = clamp_index(y0 as i32 + 1, image.height);
    let c00 = image.texel(x0i, y0i).unwrap_or([0.0; RGB_CHANNELS]);
    let c10 = image.texel(x1i, y0i).unwrap_or([0.0; RGB_CHANNELS]);
    let c01 = image.texel(x0i, y1i).unwrap_or([0.0; RGB_CHANNELS]);
    let c11 = image.texel(x1i, y1i).unwrap_or([0.0; RGB_CHANNELS]);
    mix_rgb(mix_rgb(c00, c10, tx), mix_rgb(c01, c11, tx), ty)
}

fn wrap_index(i: i32, size: u32) -> u32 {
    let s = size as i32;
    let mut v = i % s;
    if v < 0 {
        v += s;
    }
    v as u32
}

fn clamp_index(i: i32, size: u32) -> u32 {
    i.clamp(0, size as i32 - 1) as u32
}

fn mix_rgb(a: [f32; RGB_CHANNELS], b: [f32; RGB_CHANNELS], t: f32) -> [f32; RGB_CHANNELS] {
    let mut out = [0.0; RGB_CHANNELS];
    for (slot, (left, right)) in out.iter_mut().zip(a.into_iter().zip(b)) {
        *slot = left + (right - left) * t;
    }
    out
}

/// Linear RGB channel count.
const RGB_CHANNELS: usize = 3;
/// Texel-center offset of a bilinear sample.
const TEXEL_CENTER: f32 = 0.5;

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, rgb: [f32; 3]) -> EquirectHdr {
        let mut data = Vec::new();
        for _ in 0..width * height {
            data.extend_from_slice(&rgb);
        }
        EquirectHdr::from_rgb(width, height, data).expect("solid")
    }

    #[test]
    fn radiance_round_trip_keeps_a_bright_texel() {
        let image = solid(8, 4, [4.0, 1.0, 0.25]);
        let bytes = encode_radiance(&image);
        let decoded = crate::decode_environment(&bytes).expect("decode");
        let texel = decoded.texel(3, 1).expect("texel");
        assert!((texel[0] - 4.0).abs() < 0.05, "{texel:?}");
        assert!((texel[1] - 1.0).abs() < 0.05, "{texel:?}");
    }

    #[test]
    fn unknown_magic_is_rejected() {
        assert_eq!(
            crate::decode_environment(b"not-an-hdri").unwrap_err(),
            HdrDecodeError::UnknownFormat
        );
    }

    #[test]
    fn bilinear_wraps_longitude() {
        let mut rgb = vec![0.0; 8 * 4 * 3];
        rgb[0] = 1.0;
        let image = EquirectHdr::from_rgb(8, 4, rgb).expect("image");
        let left = image.sample(0.0, 0.1);
        assert!(left[0] > 0.0, "{left:?}");
    }
}
