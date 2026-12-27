//! The recorder: capture ring on the render thread, encoder worker thread,
//! and the start/stop lifecycle.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::frame::RgbaFrame;
use super::pacer::{CaptureGate, FramePacer, tick_of};
use super::readback::ReadbackRing;
use super::{RecordingError, RecordingSettings, RecordingSummary, VideoSink};

/// Frames the encoder may lag behind before capture drops new ones.
const ENCODER_QUEUE: usize = 8;
/// Readbacks in flight at once; each holds one mapped buffer.
const READBACKS_IN_FLIGHT: usize = 4;

/// Message to the encoder thread.
pub(crate) enum WorkerMsg {
    /// A captured frame stamped with its output tick.
    Frame { tick: u64, frame: RgbaFrame },
    /// No more frames: flush the encoder and finalize the container.
    Finish,
}

/// The recorder as a world resource, read by the present system.
///
/// `None` (or no slot resource at all) is the off state: the present path
/// then pays one resource lookup and nothing else.
pub struct VideoRecorderSlot(pub Mutex<Option<VideoRecorder>>);

/// Records the presented frame into a video file.
///
/// Created by the host; frames arrive through
/// [`record_frame`](Self::record_frame) from the present system, and
/// [`stop`](Self::stop) waits for the last readback, flushes the encoder and
/// finalizes the file. The worker thread encodes, scales and paces, so the
/// render thread only records a GPU copy and maps buffers asynchronously.
pub struct VideoRecorder {
    settings: RecordingSettings,
    gate: CaptureGate,
    ring: ReadbackRing,
    worker_tx: Option<SyncSender<WorkerMsg>>,
    worker: Option<JoinHandle<Result<RecordingSummary, RecordingError>>>,
    summary: Option<RecordingSummary>,
    fatal_error: Option<RecordingError>,
}

impl VideoRecorder {
    /// Starts an H.264/MP4 recording of `settings.size` at `settings.fps`.
    ///
    /// # Errors
    ///
    /// When the file cannot be created or the encoder rejects the settings
    /// (odd dimensions, unsupported profile).
    #[cfg(not(target_family = "wasm"))]
    pub fn start(settings: RecordingSettings) -> Result<Self, RecordingError> {
        let sink = super::h264::H264Mp4Sink::create(&settings)?;
        Self::start_with_sink(settings, Box::new(sink))
    }

    /// Starts a recording into a host-supplied sink on a dedicated encoder
    /// thread (native hosts only; wasm hosts drive `CaptureGate`,
    /// `FramePacer`, `RgbaFrame` and `VideoSink` directly).
    ///
    /// # Errors
    ///
    /// When the worker thread cannot be spawned.
    pub fn start_with_sink(
        settings: RecordingSettings,
        sink: Box<dyn VideoSink>,
    ) -> Result<Self, RecordingError> {
        let (worker_tx, worker_rx) = sync_channel(ENCODER_QUEUE);
        let ring = ReadbackRing::new(READBACKS_IN_FLIGHT, worker_tx.clone());
        let worker_settings = settings.clone();
        let worker = std::thread::Builder::new()
            .name("ornis-video-encoder".to_owned())
            .spawn(move || run_worker(worker_rx, sink, worker_settings))?;
        Ok(Self {
            gate: CaptureGate::new(settings.fps, Instant::now()),
            settings,
            ring,
            worker_tx: Some(worker_tx),
            worker: Some(worker),
            summary: None,
            fatal_error: None,
        })
    }

    /// The recording's output settings.
    pub fn settings(&self) -> &RecordingSettings {
        &self.settings
    }

    /// Whether the recording is still capturing (not stopped or failed).
    pub fn is_active(&self) -> bool {
        self.worker.is_some() && self.fatal_error.is_none()
    }

    /// The error that stopped capture early, if any.
    pub fn fatal_error(&self) -> Option<&RecordingError> {
        self.fatal_error.as_ref()
    }

    /// Frames dropped because the encoder lagged behind.
    pub fn dropped_frames(&self) -> u64 {
        self.ring.dropped()
    }

    /// Captured frames whose readback failed.
    pub fn failed_frames(&self) -> u64 {
        self.ring.failed()
    }

    /// Records the current final texture into the pending frame submit.
    ///
    /// Called by the present system after the frame is recorded and before
    /// it is submitted. Off, throttled (more frames than output ticks) or
    /// backpressured (encoder behind) frames are no-ops.
    ///
    /// Native only: the present path and its command-buffer handover live in
    /// [`ornis_render_core::frame_buffers`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn record_frame(
        &mut self,
        device: &wgpu::Device,
        buffers: &ornis_render_core::FrameCommandBuffers,
        texture: &wgpu::Texture,
    ) {
        if !self.is_active() || !self.ring.has_capacity() {
            return;
        }
        let Some(tick) = self.gate.next_tick(Instant::now()) else {
            return;
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("video frame capture"),
        });
        match self.ring.record(device, &mut encoder, texture, tick) {
            Ok(true) => buffers
                .0
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(encoder.finish()),
            Ok(false) => {}
            Err(error) => {
                eprintln!("[recording] capture stopped: {error}");
                self.fatal_error = Some(error);
            }
        }
    }

    /// Drives the asynchronous readbacks; called every frame after the
    /// submit so map callbacks fire on the render thread.
    pub fn poll(&mut self) {
        self.ring.poll();
    }

    /// Queues one already-captured CPU frame at `elapsed` since the
    /// recording started, bypassing the GPU readback.
    ///
    /// This is the entry point for native frame sources that own their pixels
    /// instead of presenting a surface: a demo playback that renders into an
    /// offscreen texture (see #492) or the editor viewport. The frame is paced
    /// exactly like a read-back one.
    // qual:api reason: the host-side frame sources (demo replay, browser glue) live outside this crate and do not exist in the workspace yet
    pub fn push_cpu_frame(&mut self, elapsed: Duration, frame: RgbaFrame) {
        if !self.is_active() {
            return;
        }
        let tick = tick_of(elapsed, self.settings.fps);
        self.ring.push_frame(tick, frame);
    }

    /// Stops the recording: waits for the copies in flight, flushes the
    /// encoder and finalizes the file. A second call returns the same
    /// summary.
    ///
    /// # Errors
    ///
    /// When the encoder worker failed or panicked (a partially written file
    /// remains), or when the recorder was already stopped without a
    /// summary.
    pub fn stop(&mut self) -> Result<RecordingSummary, RecordingError> {
        if let Some(summary) = &self.summary {
            return Ok(summary.clone());
        }
        self.ring.finish();
        if let Some(tx) = self.worker_tx.take() {
            let _ = tx.send(WorkerMsg::Finish);
        }
        let Some(worker) = self.worker.take() else {
            return Err(self.fatal_error.take().unwrap_or(RecordingError::Stopped));
        };
        let summary = worker
            .join()
            .map_err(|_| RecordingError::WorkerPanicked)??;
        if let Some(error) = self.fatal_error.take() {
            return Err(error);
        }
        self.summary = Some(summary.clone());
        Ok(summary)
    }

    #[cfg(test)]
    pub(super) fn inject_fatal_error(&mut self, error: RecordingError) {
        self.fatal_error = Some(error);
    }
}

impl Drop for VideoRecorder {
    fn drop(&mut self) {
        // A recorder dropped without `stop` still finalizes the file: the
        // worker writes what it has and the container trailer. Pending GPU
        // readbacks are dropped with their buffers (wgpu completes the
        // pending map callbacks with an error when they are freed).
        if let Some(tx) = self.worker_tx.take() {
            let _ = tx.send(WorkerMsg::Finish);
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Encoder thread body: rescale to the output size, pace to the constant
/// rate, then encode every output frame.
pub(super) fn run_worker(
    rx: Receiver<WorkerMsg>,
    mut sink: Box<dyn VideoSink>,
    settings: RecordingSettings,
) -> Result<RecordingSummary, RecordingError> {
    let mut pacer = FramePacer::new();
    let mut frames = 0u64;
    while let Ok(message) = rx.recv() {
        match message {
            WorkerMsg::Frame { tick, frame } => {
                let frame = if (frame.width(), frame.height())
                    == (settings.size.width(), settings.size.height())
                {
                    frame
                } else {
                    frame.resized(settings.size)
                };
                if let Some((held, repeats)) = pacer.push(tick, frame) {
                    for _ in 0..repeats {
                        sink.write_frame(&held)?;
                        frames += 1;
                    }
                }
            }
            WorkerMsg::Finish => break,
        }
    }
    if let Some(last) = pacer.finish() {
        sink.write_frame(&last)?;
        frames += 1;
    }
    sink.finish()?;
    Ok(RecordingSummary {
        path: settings.path,
        size: settings.size,
        fps: settings.fps,
        frames,
    })
}
