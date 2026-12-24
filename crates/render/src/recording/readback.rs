//! GPU→CPU frame readback: a ring of `MAP_READ` buffers copied from the
//! final texture and mapped asynchronously.

use std::sync::mpsc::{Receiver, Sender, SyncSender};

use super::RecordingError;
use super::frame::{BYTES_PER_PIXEL, RgbaFrame, TexelOrder};
use super::recorder::WorkerMsg;

/// wgpu's required alignment of `copy_texture_to_buffer` rows.
pub(crate) const COPY_BYTES_PER_ROW_ALIGNMENT: u32 = 256;

/// One submitted copy waiting for its map callback.
struct Pending {
    id: u64,
    buffer: wgpu::Buffer,
    bytes_per_row: u32,
    width: u32,
    height: u32,
    order: TexelOrder,
    tick: u64,
    map_requested: bool,
}

/// Ring of readback buffers behind one recorder.
///
/// `record` only records the GPU copy into the caller's encoder, `poll`
/// drives the asynchronous maps, and `finish` waits for the last copies at
/// stop time. Nothing here blocks the render thread while recording.
pub(crate) struct ReadbackRing {
    free: Vec<wgpu::Buffer>,
    pending: Vec<Pending>,
    mapped_tx: Sender<(u64, Result<(), wgpu::BufferAsyncError>)>,
    mapped_rx: Receiver<(u64, Result<(), wgpu::BufferAsyncError>)>,
    frames_tx: SyncSender<WorkerMsg>,
    /// Device of the last recorded copy; `poll` and `finish` drive its maps.
    device: Option<wgpu::Device>,
    next_id: u64,
    max_in_flight: usize,
    dropped: u64,
    failed: u64,
}

impl ReadbackRing {
    /// A ring allowing `max_in_flight` copies before dropping frames, whose
    /// mapped frames go to `frames_tx`.
    pub(crate) fn new(max_in_flight: usize, frames_tx: SyncSender<WorkerMsg>) -> Self {
        let (mapped_tx, mapped_rx) = std::sync::mpsc::channel();
        Self {
            free: Vec::new(),
            pending: Vec::new(),
            mapped_tx,
            mapped_rx,
            frames_tx,
            device: None,
            next_id: 0,
            max_in_flight,
            dropped: 0,
            failed: 0,
        }
    }

    /// Whether `record` would accept another copy.
    pub(crate) fn has_capacity(&self) -> bool {
        self.pending.len() < self.max_in_flight
    }

    /// Records one `copy_texture_to_buffer` of `texture` into `encoder`.
    ///
    /// Returns `false` when the ring is full (the frame is dropped), and
    /// [`RecordingError::UnsupportedFormat`] when the texture is not an
    /// 8-bit RGBA/BGRA view.
    pub(crate) fn record(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        tick: u64,
    ) -> Result<bool, RecordingError> {
        if !self.has_capacity() {
            return Ok(false);
        }
        if !texture.usage().contains(wgpu::TextureUsages::COPY_SRC) {
            return Err(RecordingError::MissingCopySrc);
        }
        let order = TexelOrder::of(texture.format())
            .ok_or(RecordingError::UnsupportedFormat(texture.format()))?;
        self.device = Some(device.clone());
        let (width, height) = (texture.width(), texture.height());
        let bytes_per_row = (width * BYTES_PER_PIXEL).div_ceil(COPY_BYTES_PER_ROW_ALIGNMENT)
            * COPY_BYTES_PER_ROW_ALIGNMENT;
        let size = u64::from(bytes_per_row) * u64::from(height);
        let buffer = self.take_buffer(device, size);
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let id = self.next_id;
        self.next_id += 1;
        self.pending.push(Pending {
            id,
            buffer,
            bytes_per_row,
            width,
            height,
            order,
            tick,
            map_requested: false,
        });
        Ok(true)
    }

    /// A free buffer of at least `size` bytes, or a fresh one.
    ///
    /// Smaller buffers left over from a previous window size are dropped so
    /// growing the window does not accumulate unused allocations.
    fn take_buffer(&mut self, device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        self.free.retain(|buffer| buffer.size() >= size);
        if let Some(buffer) = self.free.pop() {
            return buffer;
        }
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("video frame readback"),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        })
    }

    /// Requests the maps of submitted copies and drains the completed ones.
    ///
    /// Non-blocking: a copy that is not done yet is picked up by a later
    /// poll (or by `finish`).
    pub(crate) fn poll(&mut self) {
        self.request_maps();
        self.poll_device();
        self.drain();
    }

    /// One non-blocking device poll, when a device is known.
    fn poll_device(&mut self) {
        let Some(device) = self.device.clone() else {
            return;
        };
        let _ = device.poll(wgpu::PollType::Poll);
    }

    /// Waits for every copy in flight, then drains its frame; used when the
    /// recording stops so no captured frame is lost.
    pub(crate) fn finish(&mut self) {
        self.request_maps();
        self.wait_for_pending();
        self.discard_unfinished();
    }

    fn wait_for_pending(&mut self) {
        while !self.pending.is_empty() {
            let Some(device) = self.device.clone() else {
                return;
            };
            let before = self.pending.len();
            let poll = device.poll(wgpu::PollType::wait_indefinitely());
            if poll.is_ok() {
                self.drain();
            }
            if should_stop_waiting(poll, before, self.pending.len()) {
                break;
            }
        }
    }

    /// Counts the copies a lost device never delivered and frees their slots.
    fn discard_unfinished(&mut self) {
        self.failed += self.pending.len() as u64;
        self.pending.clear();
    }

    /// Queues one already-captured frame for the encoder at `tick`.
    pub(crate) fn push_frame(&mut self, tick: u64, frame: RgbaFrame) {
        if self
            .frames_tx
            .try_send(WorkerMsg::Frame { tick, frame })
            .is_err()
        {
            self.dropped += 1;
        }
    }

    /// Frames dropped because the encoder queue was full.
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Captures that failed (map error, lost device).
    pub(crate) fn failed(&self) -> u64 {
        self.failed
    }

    fn request_maps(&mut self) {
        for pending in &mut self.pending {
            if pending.map_requested {
                continue;
            }
            pending.map_requested = true;
            let tx = self.mapped_tx.clone();
            let id = pending.id;
            pending
                .buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |result| {
                    let _ = tx.send((id, result));
                });
        }
    }

    fn drain(&mut self) {
        let received: Vec<_> = self.mapped_rx.try_iter().collect();
        for (id, result) in received {
            self.complete(id, result);
        }
    }

    /// Copies a mapped readback out and recycles its buffer.
    fn complete(&mut self, id: u64, result: Result<(), wgpu::BufferAsyncError>) {
        let Some(index) = self.pending.iter().position(|pending| pending.id == id) else {
            return;
        };
        let pending = self.pending.remove(index);
        let frame = match result {
            Ok(()) => {
                let copied = {
                    let slice = pending.buffer.slice(..);
                    slice.get_mapped_range().ok().map(|data| {
                        RgbaFrame::from_padded_rows(
                            &data,
                            pending.width,
                            pending.height,
                            pending.bytes_per_row,
                            pending.order,
                        )
                    })
                };
                pending.buffer.unmap();
                copied
            }
            Err(_) => {
                pending.buffer.unmap();
                None
            }
        };
        match frame {
            Some(Ok(frame)) => self.push_frame(pending.tick, frame),
            Some(Err(_)) | None => self.failed += 1,
        }
        self.free.push(pending.buffer);
    }
}

/// Whether `wait_for_pending` must stop polling because the device errored or
/// reported an empty queue without delivering any pending map callbacks.
pub(super) fn should_stop_waiting(
    poll: Result<wgpu::PollStatus, wgpu::PollError>,
    before: usize,
    after: usize,
) -> bool {
    match poll {
        Err(_) => true,
        Ok(wgpu::PollStatus::QueueEmpty) => after == before,
        Ok(_) => false,
    }
}
