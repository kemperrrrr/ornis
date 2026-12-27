//! Query-set ring for [`super::PassProfiler`].
//!
//! A slot moves `Free → Mapping → Free`. The map is registered with
//! `map_buffer_on_submit` while recording and starts only when that
//! encoder is submitted. `poll` reads the callback flag; it never maps
//! and never calls `device.poll`.
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::{
    FrameGpuTimes, MAP_ABANDONED, MAP_ERR, MAP_OK, MAP_PENDING, MAX_PROFILED_PASSES,
    QUERIES_PER_FRAME, RING_FRAMES, StampView, TIMESTAMP_WORD_BYTES, frame_gpu_times,
    resolve_buffer_size, resolved_bytes,
};

#[derive(Debug)]
enum SlotState {
    Free,
    /// Callback is armed. `MAP_OK` / `MAP_ERR` after a real submit,
    /// `MAP_ABANDONED` if that encoder was dropped first.
    Mapping(Arc<AtomicU8>),
}

#[derive(Debug)]
struct Slot {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    readback: wgpu::Buffer,
    names: Vec<String>,
    passes: u32,
    /// Monotonic id assigned in [`PassProfiler::begin`].
    frame: u64,
    state: SlotState,
}

/// Stack guard for the gap between reserving a slot and arming its map.
///
/// Dropped on unwind before [`RecordingArm::commit`], it marks the flag
/// abandoned so the next reap frees the slot. [`MapTicket`] takes over
/// once the callback is registered.
pub struct RecordingArm {
    flag: Option<Arc<AtomicU8>>,
}

impl RecordingArm {
    /// Creates a pending recording arm backed by `flag`.
    pub fn pending(flag: Arc<AtomicU8>) -> Self {
        Self { flag: Some(flag) }
    }

    /// Hands the flag to the submit callback. Drop after this is a no-op.
    pub fn take_flag(mut self) -> Option<Arc<AtomicU8>> {
        self.flag.take()
    }

    /// Arms the readback map callback on `encoder` for `buffer`.
    pub fn commit(self, encoder: &mut wgpu::CommandEncoder, buffer: &wgpu::Buffer, bytes: u64) {
        if let Some(flag) = self.take_flag() {
            schedule_readback(encoder, buffer, bytes, &flag);
        }
    }
}

impl Drop for RecordingArm {
    fn drop(&mut self) {
        if let Some(flag) = self.flag.take() {
            let _ = flag.compare_exchange(
                super::MAP_PENDING,
                super::MAP_ABANDONED,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
        }
    }
}

/// A reserved ring slot plus the guard that abandons it if recording panics.
pub struct ArmedProfile {
    /// Ring slot index reserved for this frame.
    pub index: usize,
    /// Armed readback handle to commit before submission.
    pub arm: RecordingArm,
}

/// Owns the flag until the submit callback runs or the encoder drops it.
struct MapTicket {
    flag: Arc<AtomicU8>,
}

impl Drop for MapTicket {
    fn drop(&mut self) {
        // A callback that already stored a terminal status loses the race.
        // A drop before the callback runs means the encoder never submitted,
        // so the buffer was never mapped.
        let _ = self.flag.compare_exchange(
            MAP_PENDING,
            MAP_ABANDONED,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    }
}

/// Ring of timestamp queries for one device.
///
/// Constructed by [`PassProfiler::new`]. Unsupported devices keep an empty
/// ring: [`PassProfiler::begin`] returns `None` and no queries are created.
#[derive(Debug)]
pub struct PassProfiler {
    supported: bool,
    period_ns: f32,
    slots: Vec<Slot>,
    cursor: usize,
    next_frame: u64,
    latest_frame: u64,
    latest: Option<FrameGpuTimes>,
    /// Frames with profiling on that got no slot: over the node cap, or
    /// every ring slot still in flight.
    skipped: u64,
}

impl PassProfiler {
    /// Allocates the ring when `device` can timestamp outside passes.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let supported = device.features().contains(timestamp_features());
        let slots = if supported {
            (0..RING_FRAMES).map(|_| make_slot(device)).collect()
        } else {
            Vec::new()
        };
        let period_ns = if supported {
            queue.get_timestamp_period()
        } else {
            0.0
        };
        Self {
            supported,
            period_ns,
            slots,
            cursor: 0,
            next_frame: 0,
            latest_frame: 0,
            latest: None,
            skipped: 0,
        }
    }

    /// How many enabled frames were not timed.
    pub fn skipped_frames(&self) -> u64 {
        self.skipped
    }

    /// Returns true when the device supports encoder timestamp queries.
    pub fn is_supported(&self) -> bool {
        self.supported
    }

    /// Most recent frame whose readback has landed, if any.
    pub fn latest(&self) -> Option<&FrameGpuTimes> {
        self.latest.as_ref()
    }

    /// Query set for a slot [`Self::begin`] just reserved.
    pub fn view(&self, index: usize) -> StampView<'_> {
        let slot = &self.slots[index];
        if !matches!(slot.state, SlotState::Mapping(_)) {
            unreachable!("profiled slot is reserved before it is viewed");
        }
        StampView {
            queries: &slot.queries,
            resolve: &slot.resolve,
            readback: &slot.readback,
            passes: slot.passes,
        }
    }

    /// Reserves a free ring slot for `names` (recorded order). `None` when
    /// timestamps are unavailable, `names` is empty or longer than the
    /// pass cap, or every slot is still in flight. The returned guard
    /// abandons the slot if recording unwinds before the map is armed.
    pub fn begin(&mut self, names: Vec<String>) -> Option<ArmedProfile> {
        if !self.supported || names.is_empty() {
            return None;
        }
        if names.len() > MAX_PROFILED_PASSES {
            self.skipped += 1;
            return None;
        }
        let Some(index) = self.free_slot() else {
            self.skipped += 1;
            return None;
        };
        self.next_frame += 1;
        let flag = Arc::new(AtomicU8::new(MAP_PENDING));
        let slot = &mut self.slots[index];
        slot.names = names;
        slot.passes = slot.names.len() as u32;
        slot.frame = self.next_frame;
        slot.state = SlotState::Mapping(Arc::clone(&flag));
        Some(ArmedProfile {
            index,
            arm: RecordingArm::pending(flag),
        })
    }

    /// Reads callbacks that have already run. Does not map and does not poll.
    pub fn poll(&mut self) {
        if !self.supported {
            return;
        }
        for index in 0..self.slots.len() {
            self.reap(index);
        }
    }

    fn free_slot(&mut self) -> Option<usize> {
        let start = self.cursor;
        for step in 0..RING_FRAMES {
            let index = (start + step) % RING_FRAMES;
            if matches!(self.slots[index].state, SlotState::Free) {
                self.cursor = (index + 1) % RING_FRAMES;
                return Some(index);
            }
        }
        None
    }

    fn reap(&mut self, index: usize) {
        let status = match &self.slots[index].state {
            SlotState::Free => return,
            SlotState::Mapping(flag) => flag.load(Ordering::Acquire),
        };
        if status == MAP_PENDING {
            return;
        }
        if status == MAP_OK {
            self.store_mapped(index);
        }
        self.release(index);
    }

    fn store_mapped(&mut self, index: usize) {
        let frame = self.slots[index].frame;
        let names = self.slots[index].names.clone();
        let bytes = resolved_bytes(self.slots[index].passes);
        let period_ns = self.period_ns;
        let stamps = read_mapped(&self.slots[index].readback, bytes);
        self.slots[index].readback.unmap();
        if !super::keeps_sample(frame, self.latest_frame) {
            return;
        }
        self.latest_frame = frame;
        let Some(stamps) = stamps else {
            return;
        };
        if let Some(times) = frame_gpu_times(&names, &stamps, period_ns) {
            self.latest = Some(times);
        }
    }

    fn release(&mut self, index: usize) {
        self.slots[index].state = SlotState::Free;
        self.slots[index].names.clear();
        self.slots[index].passes = 0;
    }
}

impl Drop for PassProfiler {
    fn drop(&mut self) {
        for slot in &self.slots {
            if let SlotState::Mapping(flag) = &slot.state
                && flag.load(Ordering::Acquire) == MAP_OK
            {
                slot.readback.unmap();
            }
        }
    }
}

/// Arms a read of `buffer` for the moment `encoder` is submitted.
pub(super) fn schedule_readback(
    encoder: &mut wgpu::CommandEncoder,
    buffer: &wgpu::Buffer,
    bytes: u64,
    flag: &Arc<AtomicU8>,
) {
    let ticket = MapTicket {
        flag: Arc::clone(flag),
    };
    encoder.map_buffer_on_submit(buffer, wgpu::MapMode::Read, 0..bytes, move |result| {
        let status = if result.is_ok() { MAP_OK } else { MAP_ERR };
        ticket.flag.store(status, Ordering::Release);
    });
}

fn timestamp_features() -> wgpu::Features {
    wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS
}

fn make_slot(device: &wgpu::Device) -> Slot {
    Slot {
        queries: device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("pass profiler timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: QUERIES_PER_FRAME,
        }),
        resolve: query_buffer(
            device,
            "pass profiler resolve",
            wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        ),
        readback: query_buffer(
            device,
            "pass profiler readback",
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        ),
        names: Vec::new(),
        passes: 0,
        frame: 0,
        state: SlotState::Free,
    }
}

fn query_buffer(
    device: &wgpu::Device,
    label: &'static str,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: resolve_buffer_size(),
        usage,
        mapped_at_creation: false,
    })
}

fn read_mapped(buffer: &wgpu::Buffer, bytes: u64) -> Option<Vec<u64>> {
    let view = buffer.slice(0..bytes).get_mapped_range().ok()?;
    Some(timestamps_from(&view))
}

fn timestamps_from(bytes: &[u8]) -> Vec<u64> {
    bytes
        .chunks_exact(TIMESTAMP_WORD_BYTES)
        .map(|word| {
            let mut buf = [0u8; TIMESTAMP_WORD_BYTES];
            buf.copy_from_slice(word);
            u64::from_le_bytes(buf)
        })
        .collect()
}
