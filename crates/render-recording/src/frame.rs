//! Tightly packed RGBA8 frames: the CPU currency of the recording path.

use super::FrameSize;
use super::RecordingError;

#[cfg(any(test, not(target_family = "wasm")))]
/// Channel order of a captured texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TexelOrder {
    /// Red, green, blue, alpha.
    Rgba,
    /// Blue, green, red, alpha (the usual macOS surface format).
    Bgra,
}

#[cfg(any(test, not(target_family = "wasm")))]
impl TexelOrder {
    /// The order of `format`, or `None` when it is not an 8-bit
    /// RGBA/BGRA unorm view.
    pub(crate) fn of(format: wgpu::TextureFormat) -> Option<Self> {
        use wgpu::TextureFormat;
        match format {
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => Some(Self::Rgba),
            TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => Some(Self::Bgra),
            _ => None,
        }
    }
}

/// Bytes per RGBA8 pixel.
pub(crate) const BYTES_PER_PIXEL: u32 = 4;

/// Color channels of one RGBA texel.
const RGBA_CHANNELS: usize = BYTES_PER_PIXEL as usize;

/// One frame as tightly packed 8-bit RGBA rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaFrame {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaFrame {
    /// Wraps `pixels`, which must be exactly `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, RecordingError> {
        let expected = u64::from(width) * u64::from(height) * u64::from(BYTES_PER_PIXEL);
        if width == 0 || height == 0 || pixels.len() as u64 != expected {
            return Err(RecordingError::InvalidSize {
                width,
                height,
                reason: "pixel buffer must be width * height * 4 bytes",
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    #[cfg(any(test, not(target_family = "wasm")))]
    /// Copies `rows` (one frame of `width` × `height`, each row
    /// `bytes_per_row` long) into a tightly packed frame, swapping red and
    /// blue when the source is BGRA.
    pub(crate) fn from_padded_rows(
        rows: &[u8],
        width: u32,
        height: u32,
        bytes_per_row: u32,
        order: TexelOrder,
    ) -> Result<Self, RecordingError> {
        let pixels = unpack_rows(rows, width, height, bytes_per_row, order)?;
        Self::new(width, height, pixels)
    }

    /// Width in pixels.
    // qual:allow(dry, boilerplate) reason: "a getter keeps the pixel-buffer length invariant private to the constructors"
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    // qual:allow(dry, boilerplate) reason: "a getter keeps the pixel-buffer length invariant private to the constructors"
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Tightly packed RGBA8 rows.
    // qual:allow(dry, boilerplate) reason: "a getter keeps the pixel-buffer length invariant private to the constructors"
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The RGBA texel at `x`, `y` (panics outside the frame).
    pub fn pixel(&self, x: u32, y: u32) -> [u8; RGBA_CHANNELS] {
        assert!(x < self.width && y < self.height, "pixel outside frame");
        let offset = ((y * self.width + x) * BYTES_PER_PIXEL) as usize;
        let mut texel = [0; RGBA_CHANNELS];
        texel.copy_from_slice(&self.pixels[offset..offset + BYTES_PER_PIXEL as usize]);
        texel
    }

    /// Box-filter rescale to `size` (an unchanged size clones).
    ///
    /// Downscaling averages every covered source texel; upscaling repeats
    /// the nearest source texel. Alpha is averaged like the color channels.
    pub fn resized(&self, size: FrameSize) -> Self {
        if self.width == size.width() && self.height == size.height() {
            return self.clone();
        }
        // Half-open source texel range covered by destination index.
        let range = |index: u32, dest: u32, source: u32| -> (u32, u32) {
            let start = u64::from(index) * u64::from(source) / u64::from(dest);
            let end = (u64::from(index + 1) * u64::from(source)).div_ceil(u64::from(dest));
            let start = start as u32;
            (start, (end as u32).max(start + 1).min(source))
        };
        // Mean RGBA of the source texels inside the two ranges.
        let average = |xs: (u32, u32), ys: (u32, u32)| -> [u8; RGBA_CHANNELS] {
            let mut sum = [0u64; RGBA_CHANNELS];
            let mut count = 0u64;
            for y in ys.0..ys.1 {
                for x in xs.0..xs.1 {
                    let offset = ((y * self.width + x) * BYTES_PER_PIXEL) as usize;
                    let texel = &self.pixels[offset..offset + RGBA_CHANNELS];
                    for (accumulated, value) in sum.iter_mut().zip(texel) {
                        *accumulated += u64::from(*value);
                    }
                    count += 1;
                }
            }
            sum.map(|channel| (channel / count) as u8)
        };
        let mut pixels = Vec::with_capacity(size.area() as usize * RGBA_CHANNELS);
        for y in 0..size.height() {
            let ys = range(y, size.height(), self.height);
            for x in 0..size.width() {
                let xs = range(x, size.width(), self.width);
                pixels.extend_from_slice(&average(xs, ys));
            }
        }
        Self {
            width: size.width(),
            height: size.height(),
            pixels,
        }
    }
}

#[cfg(any(test, not(target_family = "wasm")))]
/// Tightly packed RGBA rows of `rows` (each `bytes_per_row` long), with BGRA
/// sources reordered to RGBA.
fn unpack_rows(
    rows: &[u8],
    width: u32,
    height: u32,
    bytes_per_row: u32,
    order: TexelOrder,
) -> Result<Vec<u8>, RecordingError> {
    let row_bytes = (width * BYTES_PER_PIXEL) as usize;
    let stride = bytes_per_row as usize;
    if stride < row_bytes || rows.len() < stride * height as usize {
        return Err(RecordingError::InvalidSize {
            width,
            height,
            reason: "mapped rows are shorter than the frame",
        });
    }
    let mut pixels = Vec::with_capacity(row_bytes * height as usize);
    for row in rows.chunks_exact(stride).take(height as usize) {
        pixels.extend_from_slice(&row[..row_bytes]);
    }
    if order == TexelOrder::Bgra {
        for texel in pixels.chunks_exact_mut(RGBA_CHANNELS) {
            texel.swap(0, 2);
        }
    }
    Ok(pixels)
}
