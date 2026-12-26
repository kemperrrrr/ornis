//! New-style Radiance RLE scanline decode.
//!
//! Each scanline stores four independent channel runs. This module expands
//! those runs into the interleaved RGBE raster the linear converter reads.

use super::hdr::{HdrDecodeError, rgb_index};

/// RGBE stores four bytes per texel.
pub(super) const RGBE_BYTES: usize = 4;
/// New-style RLE scanline marker.
pub(super) const RLE_FLAG: u8 = 2;
/// RLE run marker: counts above this are repeats.
const RLE_RUN: u8 = 128;
/// Narrowest scanline that may use new-style RLE.
pub(super) const MIN_RLE_WIDTH: u32 = 8;
/// Widest scanline that may use new-style RLE.
pub(super) const MAX_RLE_WIDTH: u32 = 0x7fff;
/// High byte of a 16-bit scanline width.
const WIDTH_BYTE_SHIFT: u32 = 8;
/// Low byte mask of a 16-bit scanline width.
const WIDTH_BYTE_MASK: u32 = 0xff;
/// Linear RGB channel count.
const RGB_CHANNELS: usize = 3;

pub(super) fn is_new_rle(payload: &[u8], width: u32) -> bool {
    payload.len() >= RGBE_BYTES
        && payload[0] == RLE_FLAG
        && payload[1] == RLE_FLAG
        && payload[2] == (width >> WIDTH_BYTE_SHIFT) as u8
        && payload[3] == (width & WIDTH_BYTE_MASK) as u8
        && (MIN_RLE_WIDTH..=MAX_RLE_WIDTH).contains(&width)
}

pub(super) fn decode_new_rle(
    payload: &[u8],
    width: u32,
    height: u32,
    to_linear: fn(&[u8]) -> [f32; 3],
) -> Result<Vec<f32>, HdrDecodeError> {
    let mut cursor = 0usize;
    let mut rgb = vec![0.0; (width as usize) * (height as usize) * RGB_CHANNELS];
    for y in 0..height {
        cursor = decode_rle_scanline(
            payload,
            cursor,
            Scanline {
                width,
                y,
                rgb: &mut rgb,
                to_linear,
            },
        )?;
    }
    Ok(rgb)
}

struct Scanline<'a> {
    width: u32,
    y: u32,
    rgb: &'a mut [f32],
    to_linear: fn(&[u8]) -> [f32; 3],
}

fn decode_rle_scanline(
    payload: &[u8],
    mut cursor: usize,
    scan: Scanline<'_>,
) -> Result<usize, HdrDecodeError> {
    let header = payload
        .get(cursor..cursor + RGBE_BYTES)
        .ok_or(HdrDecodeError::InvalidRadiance("truncated RLE header"))?;
    if !is_new_rle(header, scan.width) {
        return Err(HdrDecodeError::InvalidRadiance("RLE scanline header"));
    }
    cursor += RGBE_BYTES;
    let mut channels = vec![0u8; scan.width as usize * RGBE_BYTES];
    for channel in 0..RGBE_BYTES {
        cursor = decode_rle_channel(payload, cursor, scan.width, channel, &mut channels)?;
    }
    write_scanline_rgb(scan.rgb, scan.width, scan.y, &channels, scan.to_linear);
    Ok(cursor)
}

fn decode_rle_channel(
    payload: &[u8],
    mut cursor: usize,
    width: u32,
    channel: usize,
    channels: &mut [u8],
) -> Result<usize, HdrDecodeError> {
    let mut x = 0u32;
    while x < width {
        let code = *payload
            .get(cursor)
            .ok_or(HdrDecodeError::InvalidRadiance("truncated RLE"))?;
        cursor += 1;
        let mut run = RleWrite {
            width,
            channel,
            x,
            count: 0,
            value: 0,
        };
        if code > RLE_RUN {
            run.count = (code - RLE_RUN) as u32;
            run.value = *payload
                .get(cursor)
                .ok_or(HdrDecodeError::InvalidRadiance("truncated RLE run"))?;
            cursor += 1;
            x = write_run(channels, run)?;
        } else {
            run.count = code as u32;
            x = write_literal(payload, &mut cursor, channels, run)?;
        }
    }
    Ok(cursor)
}

struct RleWrite {
    width: u32,
    channel: usize,
    x: u32,
    count: u32,
    value: u8,
}

fn write_run(channels: &mut [u8], mut run: RleWrite) -> Result<u32, HdrDecodeError> {
    if run.count == 0 || run.x + run.count > run.width {
        return Err(HdrDecodeError::InvalidRadiance("RLE run length"));
    }
    for _ in 0..run.count {
        channels[rgbe_index(run.x, run.channel)] = run.value;
        run.x += 1;
    }
    Ok(run.x)
}

fn write_literal(
    payload: &[u8],
    cursor: &mut usize,
    channels: &mut [u8],
    mut run: RleWrite,
) -> Result<u32, HdrDecodeError> {
    if run.count == 0 || run.x + run.count > run.width {
        return Err(HdrDecodeError::InvalidRadiance("RLE literal length"));
    }
    for _ in 0..run.count {
        let value = *payload
            .get(*cursor)
            .ok_or(HdrDecodeError::InvalidRadiance("truncated RLE literal"))?;
        *cursor += 1;
        channels[rgbe_index(run.x, run.channel)] = value;
        run.x += 1;
    }
    Ok(run.x)
}

fn rgbe_index(x: u32, channel: usize) -> usize {
    x as usize * RGBE_BYTES + channel
}

fn write_scanline_rgb(
    rgb: &mut [f32],
    width: u32,
    y: u32,
    channels: &[u8],
    to_linear: fn(&[u8]) -> [f32; 3],
) {
    for x in 0..width {
        let src = x as usize * RGBE_BYTES;
        let dst = rgb_index(width, x, y);
        let linear = to_linear(&channels[src..src + RGBE_BYTES]);
        rgb[dst] = linear[0];
        rgb[dst + 1] = linear[1];
        rgb[dst + 2] = linear[2];
    }
}
