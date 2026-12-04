//! Query-set ring for [`super::PassProfiler`].
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use super::{
    FrameGpuTimes, MAP_ERR, MAP_OK, MAP_PENDING, MAX_PROFILED_PASSES, QUERIES_PER_FRAME,
    RING_FRAMES, StampView, TIMESTAMP_WORD_BYTES, frame_gpu_times, resolve_buffer_size,
    resolved_bytes,
};

#[derive(Debug)]
enum SlotState {
    Free,
    /// Resolve copy is in some encoder. Mapped on a later [`PassProfiler::poll`],
    /// after the caller has submitted that encoder.
    PendingCopy,
    Mapping(Arc<AtomicU8>),
}

#[derive(Debug)]
struct Slot {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    readback: wgpu::Buffer,
    names: Vec<String>,
    passes: u32,
    state: SlotState,
}

enum Phase {
    Free,
    Pending,
    Mapping(u8),
}

/// Ring of timestamp queries for one device.
///
/// Constructed by [`PassProfiler::new`]. Unsupported devices keep an empty
/// ring: [`PassProfiler::begin`] returns `None` and no queries are created.
#[derive(Debug)]
pub(crate) struct PassProfiler {
    supported: bool,
    period_ns: f32,
    slots: Vec<Slot>,
    cursor: usize,
    latest: Option<FrameGpuTimes>,
}

impl PassProfiler {
    /// Allocates the ring when `device` can timestamp outside passes.
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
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
            latest: None,
        }
    }

    pub(crate) fn is_supported(&self) -> bool {
        self.supported
    }

    /// Most recent frame whose readback has landed, if any.
    pub(crate) fn latest(&self) -> Option<&FrameGpuTimes> {
        self.latest.as_ref()
    }

    /// Query set for a slot [`Self::begin`] just reserved.
    pub(crate) fn view(&self, index: usize) -> StampView<'_> {
        let slot = &self.slots[index];
        StampView {
            queries: &slot.queries,
            resolve: &slot.resolve,
            readback: &slot.readback,
            passes: slot.passes,
        }
    }

    /// Reserves a free ring slot for `names` (recorded order). `None` when
    /// timestamps are unavailable, `names` is empty or longer than
    /// the pass cap, or every slot is still in flight.
    pub(crate) fn begin(&mut self, names: &[String]) -> Option<usize> {
        if !self.supported || names.is_empty() || names.len() > MAX_PROFILED_PASSES {
            return None;
        }
        let index = self.free_slot()?;
        let slot = &mut self.slots[index];
        slot.names = names.to_vec();
        slot.passes = names.len() as u32;
        slot.state = SlotState::PendingCopy;
        Some(index)
    }

    /// Maps finished copies and stores one sample. Never calls a waiting poll.
    pub(crate) fn poll(&mut self, device: &wgpu::Device) {
        if !self.supported {
            return;
        }
        for index in 0..self.slots.len() {
            self.reap(device, index);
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

    fn reap(&mut self, device: &wgpu::Device, index: usize) {
        match phase(&self.slots[index]) {
            Phase::Free => {}
            Phase::Pending => self.start_map(device, index),
            Phase::Mapping(status) if status == MAP_PENDING => {}
            Phase::Mapping(status) => self.finish_map(index, status),
        }
    }

    fn start_map(&mut self, device: &wgpu::Device, index: usize) {
        let flag = Arc::new(AtomicU8::new(MAP_PENDING));
        let notify = Arc::clone(&flag);
        let bytes = resolved_bytes(self.slots[index].passes);
        self.slots[index]
            .readback
            .slice(0..bytes)
            .map_async(wgpu::MapMode::Read, move |result| {
                let status = if result.is_ok() { MAP_OK } else { MAP_ERR };
                notify.store(status, Ordering::Release);
            });
        self.slots[index].state = SlotState::Mapping(flag);
        let _ = device.poll(wgpu::PollType::Poll);
        if let Phase::Mapping(status) = phase(&self.slots[index])
            && status != MAP_PENDING
        {
            self.finish_map(index, status);
        }
    }

    fn finish_map(&mut self, index: usize, status: u8) {
        if status == MAP_OK {
            self.store_mapped(index);
        }
        self.slots[index].state = SlotState::Free;
        self.slots[index].names.clear();
        self.slots[index].passes = 0;
    }

    fn store_mapped(&mut self, index: usize) {
        let names = self.slots[index].names.clone();
        let bytes = resolved_bytes(self.slots[index].passes);
        let period_ns = self.period_ns;
        let stamps = read_mapped(&self.slots[index].readback, bytes);
        self.slots[index].readback.unmap();
        let Some(stamps) = stamps else {
            return;
        };
        if let Some(times) = frame_gpu_times(&names, &stamps, period_ns) {
            self.latest = Some(times);
        }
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

fn phase(slot: &Slot) -> Phase {
    match &slot.state {
        SlotState::Free => Phase::Free,
        SlotState::PendingCopy => Phase::Pending,
        SlotState::Mapping(flag) => Phase::Mapping(flag.load(Ordering::Acquire)),
    }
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
