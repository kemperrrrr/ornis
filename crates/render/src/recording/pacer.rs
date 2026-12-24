//! Constant-rate pacing: which rendered frames to capture, and how many
//! output frames each captured frame occupies.

use std::time::{Duration, Instant};

use super::FrameRate;
use super::frame::RgbaFrame;

/// Nanoseconds in one second, the tick arithmetic's base.
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Output tick of `elapsed` at `fps`: elapsed time times the rate, rounded
/// down.
pub(crate) fn tick_of(elapsed: Duration, fps: FrameRate) -> u64 {
    let nanos = elapsed.as_nanos();
    u64::try_from(nanos * u128::from(fps.get()) / NANOS_PER_SECOND).unwrap_or(u64::MAX)
}

/// Capture throttle on the render thread: admits at most one frame per
/// output tick, so a 120 fps render loop still copies only 30 frames a
/// second into the recording at 30 fps.
#[derive(Debug)]
pub struct CaptureGate {
    fps: FrameRate,
    start: Instant,
    last_tick: Option<u64>,
}

impl CaptureGate {
    /// A gate whose tick zero is `start`.
    pub fn new(fps: FrameRate, start: Instant) -> Self {
        Self {
            fps,
            start,
            last_tick: None,
        }
    }

    /// The output tick `now` falls into.
    pub fn tick(&self, now: Instant) -> u64 {
        tick_of(now.saturating_duration_since(self.start), self.fps)
    }

    /// The tick to stamp this frame with, or `None` when it falls into the
    /// same tick as the previous captured frame (the recording drops it).
    pub fn next_tick(&mut self, now: Instant) -> Option<u64> {
        let tick = self.tick(now);
        if self.last_tick == Some(tick) {
            return None;
        }
        self.last_tick = Some(tick);
        Some(tick)
    }
}

/// Upper bound on duplicate frames emitted for a single wall-clock gap
/// (e.g. if the host sleeps mid-recording), so the encoder cannot stall
/// writing millions of identical frames.
pub(crate) const MAX_REPEATS_PER_GAP: u32 = 3600;

/// Constant-rate filler on the encoder thread: holds each captured frame
/// until the next tick shows how long it stayed on screen.
#[derive(Debug, Default)]
pub struct FramePacer {
    last_tick: Option<u64>,
    held: Option<RgbaFrame>,
}

impl FramePacer {
    /// A pacer with nothing held yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Accepts the frame captured at `tick`; returns the previously held
    /// frame with the number of output frames it occupies (always at
    /// least one when returned, capped at `MAX_REPEATS_PER_GAP`).
    ///
    /// Two frames in one tick keep the newer one: the older never reaches
    /// the output. Out-of-order frames with `tick < last_tick` are ignored
    /// without rolling the clock back.
    pub fn push(&mut self, tick: u64, frame: RgbaFrame) -> Option<(RgbaFrame, u32)> {
        if let Some(previous_tick) = self.last_tick
            && tick < previous_tick
        {
            return None;
        }
        let emitted = match (self.held.take(), self.last_tick) {
            (Some(previous), Some(previous_tick)) if tick > previous_tick => {
                let repeats = u32::try_from(tick - previous_tick)
                    .unwrap_or(MAX_REPEATS_PER_GAP)
                    .min(MAX_REPEATS_PER_GAP);
                Some((previous, repeats))
            }
            _ => None,
        };
        self.held = Some(frame);
        self.last_tick = Some(tick);
        emitted
    }

    /// The last held frame, written once when the recording stops.
    pub fn finish(&mut self) -> Option<RgbaFrame> {
        self.held.take()
    }
}
