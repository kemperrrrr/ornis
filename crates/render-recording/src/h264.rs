//! H.264/MP4 sink: OpenH264 encodes, the `mp4` crate muxes.
//!
//! The encoder emits an Annex B byte stream; the muxer wants AVCC samples
//! (4-byte big-endian NAL lengths) plus the SPS/PPS in the `avcC` box. The
//! conversion here is only the packet framing, not codec logic: split on
//! start codes, strip them, prefix each unit with its length.
//!
//! # Audio later
//!
//! The MP4 writer is a general muxer (the `mp4` crate also carries AAC
//! tracks), so adding sound means writing a second track from the same
//! encoder thread and interleaving its samples by start time. Nothing in the
//! video sample bookkeeping here assumes a single track.

use std::fs::File;
use std::io::{BufWriter, Write};

use mp4::{AvcConfig, MediaConfig, Mp4Config, Mp4Sample, Mp4Writer, TrackConfig, TrackType};
use openh264::encoder::{
    BitRate, Encoder, EncoderConfig, FrameRate as Oh264FrameRate, IntraFramePeriod,
    RateControlMode, VuiConfig,
};
use openh264::formats::{RgbaSliceU8, YUVBuffer};
use openh264::{OpenH264API, nal_units};

use super::frame::RgbaFrame;
use super::{FrameRate, FrameSize, RecordingError, RecordingSettings, VideoSink};

/// H.264 NAL unit type of a sequence parameter set.
const NAL_SPS: u8 = 7;
/// H.264 NAL unit type of a picture parameter set.
const NAL_PPS: u8 = 8;
/// H.264 NAL unit type of a coded slice of an IDR picture.
const NAL_IDR: u8 = 5;
/// H.264 NAL type mask of the one-byte NAL header.
const NAL_TYPE_MASK: u8 = 0x1f;

/// Divisor of the default target bitrate: 1/10 bit per pixel per frame.
const DEFAULT_BITS_PER_PIXEL_DIVISOR: u64 = 10;
/// Floor of the default target bitrate, in bits per second.
const MIN_BITRATE: u64 = 500_000;
/// Ceiling of the default target bitrate, in bits per second.
const MAX_BITRATE: u64 = 40_000_000;

/// Minor version written into the `ftyp` box.
const MP4_MINOR_VERSION: u32 = 512;

/// Default target bitrate: 0.1 bit per pixel per frame, clamped to
/// [0.5, 40] Mbit/s — a demo-looking file at 720p30 lands near 2.8 Mbit/s.
fn default_bitrate(size: FrameSize, fps: FrameRate) -> u32 {
    let bits = size.area() * u64::from(fps.get()) / DEFAULT_BITS_PER_PIXEL_DIVISOR;
    u32::try_from(bits.clamp(MIN_BITRATE, MAX_BITRATE)).unwrap_or(MAX_BITRATE as u32)
}

/// MP4 track timescale equal to the frame rate: one sample is one frame.
fn movie_timescale(fps: FrameRate) -> u32 {
    fps.get()
}

/// The MP4 four-character code for a four-byte brand.
fn fourcc(brand: [u8; 4]) -> mp4::FourCC {
    mp4::FourCC { value: brand }
}

/// NAL payload without its Annex B start code (`nal_units` keeps it).
fn nal_payload(unit: &[u8]) -> &[u8] {
    let zeros = unit.iter().take_while(|byte| **byte == 0).count();
    match unit.get(zeros) {
        Some(1) => &unit[zeros + 1..],
        _ => unit,
    }
}

/// Stores `payload` in `slot` unless a parameter set is already there (the
/// first one is the one the track's `avcC` describes).
fn keep_first(slot: &mut Option<Vec<u8>>, payload: &[u8]) {
    if slot.is_none() {
        *slot = Some(payload.to_vec());
    }
}

/// H.264/MP4 sink writing a constant-rate video track.
pub(crate) struct H264Mp4Sink {
    encoder: Encoder,
    /// `None` after `finish`: the muxer is consumed to flush the file.
    writer: Option<Mp4Writer<BufWriter<File>>>,
    size: FrameSize,
    fps: FrameRate,
    track_id: u32,
    next_start: u64,
    sps: Option<Vec<u8>>,
    pps: Option<Vec<u8>>,
    /// Samples encoded before the first SPS/PPS let the track be added.
    queued: Vec<(Vec<u8>, bool)>,
    finished: bool,
}

impl H264Mp4Sink {
    /// Opens `settings.path` and builds the encoder and an empty MP4 movie.
    pub(crate) fn create(settings: &RecordingSettings) -> Result<Self, RecordingError> {
        let size = settings.size;
        if !size.width().is_multiple_of(2) || !size.height().is_multiple_of(2) {
            return Err(RecordingError::odd_size(size));
        }
        if size.width() > u32::from(u16::MAX) || size.height() > u32::from(u16::MAX) {
            return Err(RecordingError::InvalidSize {
                width: size.width(),
                height: size.height(),
                reason: "MP4 track dimensions must fit in u16",
            });
        }
        let fps = settings.fps;
        let config = EncoderConfig::new()
            .bitrate(BitRate::from_bps(
                settings
                    .bitrate
                    .unwrap_or_else(|| default_bitrate(size, fps)),
            ))
            .max_frame_rate(Oh264FrameRate::from_hz(fps.get() as f32))
            // Every output frame is written: the pacer already produced the
            // exact constant rate, a codec-side skip would break it.
            .skip_frames(false)
            .rate_control_mode(RateControlMode::Bitrate)
            // A keyframe every two seconds keeps seeking usable and bounds
            // the damage of a lost packet.
            .intra_frame_period(IntraFramePeriod::from_num_frames(
                fps.get().saturating_mul(2),
            ))
            // The RGB→YUV conversion of the encoder is BT.601 limited
            // range, so the stream says so: players would otherwise assume
            // BT.709 for HD and shift the colors.
            .vui(VuiConfig::bt601());
        let encoder = Encoder::with_api_config(OpenH264API::from_source(), config)?;
        let file = File::create(&settings.path)?;
        let writer = Mp4Writer::write_start(
            BufWriter::new(file),
            &Mp4Config {
                major_brand: fourcc(*b"isom"),
                minor_version: MP4_MINOR_VERSION,
                compatible_brands: [*b"isom", *b"iso2", *b"avc1", *b"mp41"]
                    .map(fourcc)
                    .to_vec(),
                timescale: movie_timescale(fps),
            },
        )?;
        Ok(Self {
            encoder,
            writer: Some(writer),
            size,
            fps,
            track_id: 0,
            next_start: 0,
            sps: None,
            pps: None,
            queued: Vec::new(),
            finished: false,
        })
    }

    /// Encodes one frame and muxes it as an AVCC sample.
    fn encode_and_mux(&mut self, frame: &RgbaFrame) -> Result<(), RecordingError> {
        if frame.width() != self.size.width() || frame.height() != self.size.height() {
            return Err(RecordingError::InvalidSize {
                width: frame.width(),
                height: frame.height(),
                reason: "frame size does not match recording size",
            });
        }
        let rgba = RgbaSliceU8::new(
            frame.pixels(),
            (frame.width() as usize, frame.height() as usize),
        );
        let yuv = YUVBuffer::from_rgba8_source(rgba);
        let annex_b = self.encoder.encode(&yuv)?.to_vec();
        let mut sample = Vec::new();
        let mut is_sync = false;
        for unit in nal_units(&annex_b) {
            let payload = nal_payload(unit);
            let Some(&header) = payload.first() else {
                continue;
            };
            match header & NAL_TYPE_MASK {
                NAL_SPS => {
                    keep_first(&mut self.sps, payload);
                    continue;
                }
                NAL_PPS => {
                    keep_first(&mut self.pps, payload);
                    continue;
                }
                NAL_IDR => is_sync = true,
                _ => {}
            }
            let length = u32::try_from(payload.len()).unwrap_or(u32::MAX);
            sample.extend_from_slice(&length.to_be_bytes());
            sample.extend_from_slice(payload);
        }
        self.ensure_track()?;
        if sample.is_empty() {
            return Ok(());
        }
        if self.track_id == 0 {
            self.queued.push((sample, is_sync));
        } else {
            self.write_sample(sample, is_sync)?;
        }
        Ok(())
    }

    /// Adds the video track once SPS and PPS are known (they arrive with
    /// the first IDR), then flushes samples encoded before that.
    fn ensure_track(&mut self) -> Result<(), RecordingError> {
        if self.track_id != 0 {
            return Ok(());
        }
        let Some((sps, pps)) = self.sps.clone().zip(self.pps.clone()) else {
            return Ok(());
        };
        let Some(writer) = self.writer.as_mut() else {
            return Err(RecordingError::Finished);
        };
        writer.add_track(&TrackConfig {
            track_type: TrackType::Video,
            timescale: movie_timescale(self.fps),
            language: "und".to_owned(),
            media_conf: MediaConfig::AvcConfig(AvcConfig {
                width: self.size.width() as u16,
                height: self.size.height() as u16,
                seq_param_set: sps,
                pic_param_set: pps,
            }),
        })?;
        // One track added, so the writer's id is 1.
        self.track_id = 1;
        for (sample, is_sync) in std::mem::take(&mut self.queued) {
            self.write_sample(sample, is_sync)?;
        }
        Ok(())
    }

    /// Appends one AVCC sample at the constant rate.
    fn write_sample(&mut self, sample: Vec<u8>, is_sync: bool) -> Result<(), RecordingError> {
        let Some(writer) = self.writer.as_mut() else {
            return Err(RecordingError::Finished);
        };
        writer.write_sample(
            self.track_id,
            &Mp4Sample {
                start_time: self.next_start,
                duration: 1,
                rendering_offset: 0,
                is_sync,
                bytes: sample.into(),
            },
        )?;
        self.next_start += 1;
        Ok(())
    }
}

impl VideoSink for H264Mp4Sink {
    fn write_frame(&mut self, frame: &RgbaFrame) -> Result<(), RecordingError> {
        self.encode_and_mux(frame)
    }

    fn finish(&mut self) -> Result<(), RecordingError> {
        if self.finished {
            return Ok(());
        }
        self.finished = true;
        let Some(mut writer) = self.writer.take() else {
            return Ok(());
        };
        writer.write_end()?;
        // The muxer writes through a `BufWriter`: flush the trailer to disk
        // before the file is handed to a player (or a test reader).
        writer.into_writer().flush()?;
        Ok(())
    }
}
