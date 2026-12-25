//! Video recording of the final presented image (#493).
//!
//! On native hosts, `VideoRecorder` hangs off the present path: the `RenderFlush` system
//! copies the acquired surface texture into a small ring of `MAP_READ`
//! buffers (a `copy_texture_to_buffer` recorded into the frame's own
//! submit), maps them asynchronously and hands the pixels to an encoder
//! thread. The render thread never waits for a map or an encode; when
//! recording is off, `RenderFlush` pays one resource lookup only.
//!
//! Frames are paced to a constant output rate: [`CaptureGate`] lets at
//! most one frame per output tick through, and [`FramePacer`] repeats the
//! last frame when the render loop runs slower than the target, so the
//! file's duration matches the recording's wall-clock duration instead of
//! its frame count.
//!
//! # Codec and container
//!
//! The native sink encodes H.264/AVC (Cisco OpenH264, BSD-2-Clause) into
//! an MP4 file (ISO BMFF). H.264 in MP4 is what macOS plays natively
//! (QuickTime Player, Finder preview) and what browsers play through a
//! `<video>` element, so one file works on both hosts. MP4 is also the
//! container that can carry an AAC audio track later without remuxing:
//! the [`VideoSink`] boundary already separates "frames in" from
//! "encoding + muxing out", and the muxer is a general MP4 writer, not a
//! video-only one.
//!
//! In the browser (wasm32) there are no OS threads or OpenH264 build:
//! `VideoRecorder` and the GPU readback ring are native-only, while the
//! capture core ([`RgbaFrame`], [`CaptureGate`], [`FramePacer`],
//! [`VideoSink`]) compiles unchanged so the wasm host can drive them
//! directly on top of WebCodecs (`VideoEncoder`, H.264 or VP9) plus a
//! matching muxer. Nothing here pulls a C codec into the wasm build.

use std::num::NonZeroU32;
use std::path::PathBuf;

use thiserror::Error;

mod frame;
mod pacer;

#[cfg(not(target_family = "wasm"))]
mod h264;
#[cfg(not(target_family = "wasm"))]
mod readback;
#[cfg(not(target_family = "wasm"))]
mod recorder;

#[cfg(test)]
mod tests;

pub use frame::RgbaFrame;
pub use pacer::{CaptureGate, FramePacer};
#[cfg(not(target_family = "wasm"))]
pub use recorder::{VideoRecorder, VideoRecorderSlot};

/// Frames per second of a recording, always positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameRate(NonZeroU32);

/// Default rate of the native hosts.
const DEFAULT_FPS: u32 = 30;

impl FrameRate {
    /// The native hosts' default: 30 fps.
    pub fn default_rate() -> Self {
        // `Option::expect` is not const-stable; 30 is non-zero, the fallback
        // only keeps the expression total.
        Self(NonZeroU32::new(DEFAULT_FPS).unwrap_or(NonZeroU32::MIN))
    }

    /// The rate for `fps`, or `None` for zero.
    pub fn new(fps: u32) -> Option<Self> {
        NonZeroU32::new(fps).map(Self)
    }

    /// The raw frames per second.
    pub fn get(self) -> u32 {
        self.0.get()
    }
}

impl Default for FrameRate {
    fn default() -> Self {
        Self::default_rate()
    }
}

impl std::fmt::Display for FrameRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} fps", self.0)
    }
}

/// Pixel size of a video frame; both dimensions are non-zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FrameSize {
    width: u32,
    height: u32,
}

impl FrameSize {
    /// The size `width` × `height`, or [`RecordingError::InvalidSize`] for
    /// a zero dimension.
    pub fn new(width: u32, height: u32) -> Result<Self, RecordingError> {
        if width == 0 || height == 0 {
            return Err(RecordingError::InvalidSize {
                width,
                height,
                reason: "both dimensions must be non-zero",
            });
        }
        Ok(Self { width, height })
    }

    /// The even-sized frame fitting `width` × `height`: both dimensions
    /// rounded down, at least 2 (the H.264 4:2:0 constraint), for recording
    /// a window of arbitrary size.
    pub fn even(width: u32, height: u32) -> Self {
        Self {
            width: (width & !1).max(2),
            height: (height & !1).max(2),
        }
    }

    /// Width in pixels.
    pub fn width(self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(self) -> u32 {
        self.height
    }

    /// Pixel count.
    pub fn area(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

impl std::fmt::Display for FrameSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

/// What to record and where: output file, output resolution and rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingSettings {
    /// File the recording is written to (created or truncated at start).
    pub path: PathBuf,
    /// Output resolution; captured frames are rescaled to it.
    pub size: FrameSize,
    /// Output frame rate; slower render loops are padded with duplicates.
    pub fps: FrameRate,
    /// Target bitrate in bits per second; `None` uses the sink's default
    /// (pixels and frame rate based).
    pub bitrate: Option<u32>,
}

impl RecordingSettings {
    /// Settings writing `size` × `fps` into `path` with the default bitrate.
    pub fn new(path: impl Into<PathBuf>, size: FrameSize, fps: FrameRate) -> Self {
        Self {
            path: path.into(),
            size,
            fps,
            bitrate: None,
        }
    }
}

/// One frame destination: turns captured RGBA frames into encoded output.
///
/// The native implementation is the H.264/MP4 sink; browser hosts implement
/// it over WebCodecs. `write_frame` is called on the encoder thread only,
/// so implementations may block (that is the point of the thread).
pub trait VideoSink: Send {
    /// Encodes and muxes one frame; frames arrive in display order at the
    /// recording's constant rate.
    fn write_frame(&mut self, frame: &RgbaFrame) -> Result<(), RecordingError>;

    /// Flushes the encoder and finalizes the container.
    fn finish(&mut self) -> Result<(), RecordingError>;
}

/// Result of a finished recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingSummary {
    /// File written.
    pub path: PathBuf,
    /// Output resolution.
    pub size: FrameSize,
    /// Output frame rate.
    pub fps: FrameRate,
    /// Encoded frame count (constant-rate, so duration is `frames / fps`).
    pub frames: u64,
}

impl RecordingSummary {
    /// Duration in seconds.
    pub fn duration_secs(&self) -> f64 {
        self.frames as f64 / f64::from(self.fps.get())
    }
}

/// Everything that can go wrong setting up, capturing or encoding.
#[derive(Debug, Error)]
pub enum RecordingError {
    /// A frame size with a zero dimension, or an odd size for 4:2:0.
    #[error("invalid recording size {width}x{height}: {reason}")]
    InvalidSize {
        /// Requested width.
        width: u32,
        /// Requested height.
        height: u32,
        /// Why it was rejected.
        reason: &'static str,
    },
    /// The capture texture's format has no 8-bit RGBA/BGRA readback.
    #[error("unsupported capture texture format {0:?}")]
    UnsupportedFormat(wgpu::TextureFormat),
    /// The capture texture was created without `COPY_SRC` usage.
    #[error("capture texture lacks COPY_SRC usage")]
    MissingCopySrc,
    /// File creation or a muxer write failed.
    #[error("recording io: {0}")]
    Io(#[from] std::io::Error),
    /// The H.264 encoder failed.
    #[cfg(not(target_family = "wasm"))]
    #[error("h264 encoder: {0}")]
    Encoder(#[from] openh264::Error),
    /// The MP4 muxer failed.
    #[cfg(not(target_family = "wasm"))]
    #[error("mp4 muxer: {0}")]
    Muxer(#[from] mp4::Error),
    /// The encoder thread panicked.
    #[error("the video encoder thread panicked")]
    WorkerPanicked,
    /// The recorder was already stopped.
    #[error("the video recorder is already stopped")]
    Stopped,
    /// The sink was used after it was finalized.
    #[error("the video sink is already finished")]
    Finished,
}

impl RecordingError {
    /// The odd-dimension rejection of the H.264 4:2:0 sink.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn odd_size(size: FrameSize) -> Self {
        Self::InvalidSize {
            width: size.width(),
            height: size.height(),
            reason: "H.264 4:2:0 needs even width and height",
        }
    }
}
