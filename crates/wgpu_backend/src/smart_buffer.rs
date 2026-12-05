//! Dual-resident CPU/GPU buffer with dirty-flag synchronization.
//!
//! [`SmartBuffer`] keeps a CPU `Vec` and a GPU buffer of the same data;
//! mutations on either side set the opposite [`ResidencyFlags`] bit, and
//! the sync methods transfer bytes only when a side is stale. Experimental:
//! residency decisions are manual — the caller picks the authoritative side
//! and when to sync.

use bitflags::bitflags;
use wgpu::util::DeviceExt;

bitflags! {
    /// Tracks which side of a [`SmartBuffer`] holds the newer copy of the
    /// data, so sync operations transfer bytes only when needed.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ResidencyFlags: u8 {
        /// The CPU copy was mutated; the GPU buffer is stale.
        const DIRTY_CPU = 0b01;
        /// The GPU copy was mutated by a dispatch; the CPU slice is stale.
        const DIRTY_GPU = 0b10;
    }
}

/// Why a [`SmartBuffer::sync_to_cpu_blocking`] download failed.
///
/// `Ok(())` means the CPU copy is current (either no download was needed
/// or the bytes were copied); `Err` preserves `DIRTY_GPU` so the caller
/// can retry instead of observing stale data as if it were current.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CpuSyncError {
    /// The GPU buffer was dropped and not yet recreated via
    /// [`SmartBuffer::ensure_gpu_buffer`].
    #[error("no GPU buffer to download from")]
    NoGpuBuffer,
    /// The async map failed or its result channel was lost.
    #[error("GPU staging-buffer map failed")]
    MapFailed,
    /// The mapped range could not be read back.
    #[error("GPU staging-buffer readback failed")]
    ReadbackFailed,
    /// The GPU returned a different element count than the CPU copy.
    #[error("GPU download length differs from CPU copy")]
    LengthMismatch,
}

/// A buffer resident on both CPU and GPU with dirty-flag synchronization.
///
/// Mutating through [`cpu_data_mut`](Self::cpu_data_mut) or a GPU dispatch
/// (flagged via [`mark_gpu_dirty`](Self::mark_gpu_dirty)) marks the opposite
/// side stale; [`sync_to_gpu`](Self::sync_to_gpu) and
/// [`sync_to_cpu_blocking`](Self::sync_to_cpu_blocking) then move the bytes
/// on demand instead of eagerly.
///
/// **Experimental — not production-ready.** Residency *decisions* on this
/// type are manual: the caller picks the authoritative side and when to
/// sync. The automatic "copy only when needed" layer lives one level up in
/// [`AutoLane`](crate::auto_lane::AutoLane), which resolves the platform
/// from the element count and drives the sync methods itself.
pub struct SmartBuffer<T: bytemuck::Pod> {
    cpu_data: Vec<T>,
    gpu_buffer: Option<wgpu::Buffer>,
    flags: ResidencyFlags,
    _size: usize,
    label: String,
    device: std::sync::Arc<wgpu::Device>,
    usage: wgpu::BufferUsages,
    staging: Option<wgpu::Buffer>,
    staging_size: usize,
    /// Last CPU contents known uploaded to `gpu_buffer` (for incremental sync).
    gpu_synced: Vec<T>,
}

impl<T: bytemuck::Pod> SmartBuffer<T> {
    /// Creates a buffer with `cpu_data` as the initial contents, uploaded to
    /// a fresh GPU buffer with the given usage flags. Both sides start clean.
    pub fn new(
        cpu_data: Vec<T>,
        device: &wgpu::Device,
        usage: wgpu::BufferUsages,
        label: &str,
    ) -> Self {
        let size = cpu_data.len() * std::mem::size_of::<T>();
        let raw: &[u8] = bytemuck::cast_slice(&cpu_data);
        let gpu_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: raw,
            usage,
        });
        let gpu_synced = cpu_data.clone();

        Self {
            cpu_data,
            gpu_buffer: Some(gpu_buffer),
            flags: ResidencyFlags::empty(),
            _size: size,
            label: label.to_string(),
            device: std::sync::Arc::new(device.clone()),
            usage,
            staging: None,
            staging_size: 0,
            gpu_synced,
        }
    }

    /// The GPU-side buffer, or `None` if it was dropped and not yet
    /// recreated via [`ensure_gpu_buffer`](Self::ensure_gpu_buffer).
    pub fn gpu_buffer(&self) -> Option<&wgpu::Buffer> {
        self.gpu_buffer.as_ref()
    }

    /// Read-only view of the CPU copy. Does not raise any dirty flag.
    pub fn cpu_data(&self) -> &[T] {
        &self.cpu_data
    }

    /// Mutable view of the CPU copy; marks the GPU side stale
    /// ([`ResidencyFlags::DIRTY_CPU`]).
    pub fn cpu_data_mut(&mut self) -> &mut [T] {
        self.flags.insert(ResidencyFlags::DIRTY_CPU);
        &mut self.cpu_data
    }

    /// Record that the CPU copy was mutated; `sync_to_gpu` will upload it.
    pub fn mark_cpu_dirty(&mut self) {
        self.flags.insert(ResidencyFlags::DIRTY_CPU);
    }

    /// `Arc<Device>` this buffer was created on.
    pub fn device(&self) -> std::sync::Arc<wgpu::Device> {
        self.device.clone()
    }

    /// Grow/shrink to `new_len` elements; recreates the GPU buffer,
    /// resizes CPU `cpu_data` with `T::zeroed()`, sets `DIRTY_CPU`.
    /// No-op on equal length.
    pub fn resize(&mut self, new_len: usize)
    where
        T: bytemuck::Zeroable,
    {
        if new_len == self.cpu_data.len() {
            return;
        }
        self.cpu_data.resize(new_len, T::zeroed());
        self._size = new_len * std::mem::size_of::<T>();
        self.recreate_gpu();
        self.flags.insert(ResidencyFlags::DIRTY_CPU);
    }

    /// Recreate the GPU buffer to current `_size`, upload current CPU data.
    fn recreate_gpu(&mut self) {
        let raw: &[u8] = bytemuck::cast_slice(&self.cpu_data);
        self.gpu_buffer = Some(
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&self.label),
                    contents: raw,
                    usage: self.usage,
                }),
        );
        self.gpu_synced = self.cpu_data.clone();
    }

    /// Reused readback staging buffer (grows; persistent across syncs).
    fn staging_buf(&mut self, need: usize) -> &wgpu::Buffer {
        if self.staging.is_none() || self.staging_size < need {
            let size = (need * 2).max(need + 4);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("smart_buffer staging resident"),
                size: size as u64,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.staging = Some(buf);
            self.staging_size = size;
        }
        self.staging.as_ref().unwrap()
    }

    /// Enqueue copy of this GPU buffer into `dst` staging within caller's
    /// `encoder`; NO `queue.submit`. `dst` sized `_size`.
    pub fn enqueue_readback_into(&self, encoder: &mut wgpu::CommandEncoder, dst: &wgpu::Buffer) {
        if let Some(src) = self.gpu_buffer.as_ref() {
            encoder.copy_buffer_to_buffer(src, 0, dst, 0, self._size as u64);
        }
    }

    /// Enqueue readback into resident staging; NO submit. `map_staging_async`
    /// after `queue.submit`. Returns `&Buffer` staging (alive in `self`).
    pub fn enqueue_readback(&mut self, encoder: &mut wgpu::CommandEncoder) -> &wgpu::Buffer {
        let size = self._size;
        let src = self.gpu_buffer.clone();
        self.staging_buf(size);
        if let Some(src) = src.as_ref() {
            encoder.copy_buffer_to_buffer(src, 0, self.staging.as_ref().unwrap(), 0, size as u64);
        }
        self.staging.as_ref().unwrap()
    }

    /// After `queue.submit`, `map_async` resident staging, `await`, copy into
    /// CPU, clear `DIRTY_GPU`. Use with [`enqueue_readback`](Self::enqueue_readback).
    ///
    /// # Errors
    /// [`CpuSyncError`] on map/range/length.
    pub async fn map_staging_async(&mut self, device: &wgpu::Device) -> Result<(), CpuSyncError> {
        let Some(staging) = self.staging.clone() else {
            return Err(CpuSyncError::NoGpuBuffer);
        };
        let size = self._size;
        let slice = staging.slice(0..size as u64);
        if await_map_async(device, &slice).await.is_err() {
            staging.unmap();
            return Err(CpuSyncError::MapFailed);
        }
        let Ok(view) = slice.get_mapped_range() else {
            staging.unmap();
            return Err(CpuSyncError::ReadbackFailed);
        };
        let downloaded: &[T] = bytemuck::cast_slice(&view);
        if downloaded.len() != self.cpu_data.len() {
            drop(view);
            staging.unmap();
            return Err(CpuSyncError::LengthMismatch);
        }
        self.cpu_data.copy_from_slice(downloaded);
        drop(view);
        staging.unmap();
        self.flags.remove(ResidencyFlags::DIRTY_GPU);
        Ok(())
    }

    /// Records that a GPU dispatch mutated the buffer, marking the CPU side
    /// stale ([`ResidencyFlags::DIRTY_GPU`]).
    pub fn mark_gpu_dirty(&mut self) {
        self.flags.insert(ResidencyFlags::DIRTY_GPU);
    }

    /// Current dirty flags for both residency sides.
    pub fn flags(&self) -> ResidencyFlags {
        self.flags
    }

    /// Upload CPU data to GPU if DIRTY_CPU is set.
    pub fn sync_to_gpu(&mut self, queue: &wgpu::Queue) {
        if !self.flags.contains(ResidencyFlags::DIRTY_CPU) {
            return;
        }

        if let Some(ref buffer) = self.gpu_buffer {
            let raw: &[u8] = bytemuck::cast_slice(&self.cpu_data);
            queue.write_buffer(buffer, 0, raw);
        }

        self.flags.remove(ResidencyFlags::DIRTY_CPU);
        self.gpu_synced = self.cpu_data.clone();
    }

    /// Clear residency flags (no transfer).
    pub fn mark_clean(&mut self) {
        self.flags = ResidencyFlags::empty();
    }

    /// Incremental upload: `queue.write_buffer` only contiguous changed
    /// element runs vs last synced GPU contents, instead of full buffer;
    /// clears `DIRTY_CPU`. No-op when not `DIRTY_CPU`.
    pub fn sync_to_gpu_incremental(&mut self, queue: &wgpu::Queue) {
        if !self.flags.contains(ResidencyFlags::DIRTY_CPU) {
            return;
        }
        let Some(buffer) = self.gpu_buffer.clone() else {
            self.flags.remove(ResidencyFlags::DIRTY_CPU);
            return;
        };
        write_changed_runs::<T>(queue, &buffer, &self.gpu_synced, &self.cpu_data);
        self.flags.remove(ResidencyFlags::DIRTY_CPU);
        self.gpu_synced = self.cpu_data.clone();
    }

    /// Download GPU data to CPU if DIRTY_GPU is set (blocking).
    /// Requires COPY_SRC usage on the buffer; the read goes through a
    /// MAP_READ staging buffer (a storage buffer cannot be mapped).
    ///
    /// Returns `Ok(())` when the CPU copy is current (or no download was
    /// needed). On mapping or buffer errors it returns `Err` and preserves
    /// `DIRTY_GPU`, allowing the caller to retry instead of observing stale
    /// data as if it were current.
    ///
    /// # Errors
    /// [`CpuSyncError::NoGpuBuffer`] when the GPU buffer is missing,
    /// [`CpuSyncError::MapFailed`] on mapping failure,
    /// [`CpuSyncError::ReadbackFailed`] when the mapped range is
    /// unreadable, [`CpuSyncError::LengthMismatch`] on element-count
    /// drift between the sides.
    pub fn sync_to_cpu_blocking(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<(), CpuSyncError> {
        if !self.flags.contains(ResidencyFlags::DIRTY_GPU) {
            return Ok(());
        }

        let Some(buffer) = self.gpu_buffer.as_ref() else {
            return Err(CpuSyncError::NoGpuBuffer);
        };

        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("smart_buffer staging"),
            size: self._size as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("smart_buffer sync_to_cpu"),
        });
        encoder.copy_buffer_to_buffer(buffer, 0, &staging, 0, self._size as u64);
        queue.submit([encoder.finish()]);

        let buffer_slice = staging.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        let Ok(Ok(())) = receiver.recv() else {
            return Err(CpuSyncError::MapFailed);
        };
        let Ok(view) = buffer_slice.get_mapped_range() else {
            return Err(CpuSyncError::ReadbackFailed);
        };
        let downloaded: &[T] = bytemuck::cast_slice(&view);
        if downloaded.len() != self.cpu_data.len() {
            drop(view);
            staging.unmap();
            return Err(CpuSyncError::LengthMismatch);
        }
        self.cpu_data.copy_from_slice(downloaded);
        drop(view);
        staging.unmap();

        self.flags.remove(ResidencyFlags::DIRTY_GPU);
        Ok(())
    }

    /// Async download GPU data to CPU if `DIRTY_GPU` is set. Mirrors
    /// [`sync_to_cpu_blocking`](Self::sync_to_cpu_blocking) but uses
    /// [`await_map_async`] (`PollType::Poll` + `poll_fn`, no blocking `recv`,
    /// no `PollType::Wait`). Requires `COPY_SRC`; staging `MAP_READ` buffer.
    /// On error returns `Err` and preserves `DIRTY_GPU`.
    ///
    /// # Errors
    /// See [`CpuSyncError`]. End-to-end non-blocking still requires an async
    /// caller; this method is `async`, not a sync `step`.
    pub async fn sync_to_cpu_async(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<(), CpuSyncError> {
        if !self.flags.contains(ResidencyFlags::DIRTY_GPU) {
            return Ok(());
        }
        let Some(buffer) = self.gpu_buffer.as_ref() else {
            return Err(CpuSyncError::NoGpuBuffer);
        };
        let size = self._size;
        let buffer = buffer.clone();
        let staging = self.staging_buf(size).clone();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("smart_buffer sync_to_cpu_async"),
        });
        encoder.copy_buffer_to_buffer(&buffer, 0, &staging, 0, size as u64);
        queue.submit([encoder.finish()]);
        // Map exactly `size`, not the staging buffer's padded capacity: the
        // resident staging grows geometrically, and a whole-buffer slice would
        // read past `_size` and fail the length check below.
        let buffer_slice = staging.slice(0..size as u64);
        if await_map_async(device, &buffer_slice).await.is_err() {
            staging.unmap();
            return Err(CpuSyncError::MapFailed);
        }
        let Ok(view) = buffer_slice.get_mapped_range() else {
            staging.unmap();
            return Err(CpuSyncError::ReadbackFailed);
        };
        let downloaded: &[T] = bytemuck::cast_slice(&view);
        if downloaded.len() != self.cpu_data.len() {
            drop(view);
            staging.unmap();
            return Err(CpuSyncError::LengthMismatch);
        }
        self.cpu_data.copy_from_slice(downloaded);
        drop(view);
        staging.unmap();
        self.flags.remove(ResidencyFlags::DIRTY_GPU);
        Ok(())
    }

    /// Ensure GPU buffer exists (recreate if dropped).
    pub fn ensure_gpu_buffer(&mut self, device: &wgpu::Device, usage: wgpu::BufferUsages) {
        if self.gpu_buffer.is_none() {
            let raw: &[u8] = bytemuck::cast_slice(&self.cpu_data);
            self.gpu_buffer = Some(
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&self.label),
                    contents: raw,
                    usage,
                }),
            );
        }
    }
}

/// `queue.write_buffer` only contiguous changed element runs `next` vs `prev`;
/// element `size_of::<T>`, `wgpu::COPY_BUFFER_ALIGNMENT`.
fn write_changed_runs<T: bytemuck::Pod>(
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    prev: &[T],
    next: &[T],
) {
    let elem = std::mem::size_of::<T>();
    let len = next.len();
    if prev.len() != len || elem < wgpu::COPY_BUFFER_ALIGNMENT as usize {
        queue.write_buffer(buffer, 0, bytemuck::cast_slice(next));
        return;
    }
    let mut i = 0;
    while i < len {
        if bytemuck::bytes_of(&prev[i]) == bytemuck::bytes_of(&next[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < len && bytemuck::bytes_of(&prev[i]) != bytemuck::bytes_of(&next[i]) {
            i += 1;
        }
        let byte = (start * elem) as u64;
        queue.write_buffer(buffer, byte, bytemuck::cast_slice(&next[start..i]));
    }
}

/// Async `map_async` readback (shared GPU-resident `pt1`, `IDEAS.md §4`):
/// callback -> `futures::channel::oneshot`, **`device.poll(PollType::Poll)`
/// inside `poll_fn`, `waker().wake_by_ref()`, NEVER `PollType::Wait`, no
/// blocking `recv`.** Caller is `async`. Returns `wgpu::BufferAsyncError`.
pub async fn await_map_async(
    device: &wgpu::Device,
    slice: &wgpu::BufferSlice<'_>,
) -> Result<(), wgpu::BufferAsyncError> {
    let (tx, mut rx) = futures::channel::oneshot::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    futures::future::poll_fn(move |cx| {
        device.poll(wgpu::PollType::Poll).ok();
        match std::pin::Pin::new(&mut rx).poll(cx) {
            std::task::Poll::Ready(Ok(res)) => std::task::Poll::Ready(res),
            std::task::Poll::Ready(Err(_)) => std::task::Poll::Ready(Err(wgpu::BufferAsyncError)),
            std::task::Poll::Pending => {
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::WgpuContext;

    #[test]
    fn smart_buffer_tracks_dirty() {
        let ctx = WgpuContext::new_blocking();

        let data = vec![1.0f32, 2.0, 3.0];
        let mut buf = SmartBuffer::new(
            data,
            &ctx.device,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            "test",
        );

        assert_eq!(buf.flags(), ResidencyFlags::empty());

        buf.cpu_data_mut()[0] = 42.0;
        assert!(buf.flags().contains(ResidencyFlags::DIRTY_CPU));

        buf.sync_to_gpu(&ctx.queue);
        assert!(!buf.flags().contains(ResidencyFlags::DIRTY_CPU));
    }

    fn test_buffer<T: bytemuck::Pod>(data: Vec<T>) -> (WgpuContext, SmartBuffer<T>) {
        let ctx = WgpuContext::new_blocking();
        let buf = SmartBuffer::new(
            data,
            &ctx.device,
            wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            "test",
        );
        (ctx, buf)
    }

    #[test]
    fn sync_to_gpu_is_noop_when_clean() {
        let (ctx, mut buf) = test_buffer(vec![1.0f32, 2.0]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
        buf.sync_to_gpu(&ctx.queue);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
        assert_eq!(buf.cpu_data(), &[1.0, 2.0]);
    }

    #[test]
    fn sync_to_gpu_clears_only_cpu_flag() {
        let (ctx, mut buf) = test_buffer(vec![1.0f32]);
        buf.cpu_data_mut()[0] = 5.0;
        buf.mark_gpu_dirty();
        assert_eq!(buf.flags(), ResidencyFlags::all());

        buf.sync_to_gpu(&ctx.queue);
        assert_eq!(buf.flags(), ResidencyFlags::DIRTY_GPU);
    }

    #[test]
    fn sync_to_cpu_is_noop_when_clean() {
        let (ctx, mut buf) = test_buffer(vec![1.0f32, 2.0, 3.0]);
        assert!(buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue).is_ok());
        assert_eq!(buf.flags(), ResidencyFlags::empty());
        assert_eq!(buf.cpu_data(), &[1.0, 2.0, 3.0]);
    }

    #[test]
    fn gpu_to_cpu_roundtrip_downloads_uploaded_data() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4]);

        // Upload new data, then read it back through the GPU side.
        buf.cpu_data_mut().copy_from_slice(&[10, 20, 30, 40]);
        buf.sync_to_gpu(&ctx.queue);
        buf.mark_gpu_dirty();
        buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue)
            .expect("roundtrip download succeeds");

        assert_eq!(buf.cpu_data(), &[10, 20, 30, 40]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn gpu_to_cpu_roundtrip_preserves_initial_data() {
        let (ctx, mut buf) = test_buffer(vec![7.5f32, -1.25, 0.0]);
        // The initial contents were uploaded at construction; downloading
        // them must reproduce the same bytes.
        buf.mark_gpu_dirty();
        assert!(buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue).is_ok());
        assert_eq!(buf.cpu_data(), &[7.5, -1.25, 0.0]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn ensure_gpu_buffer_keeps_existing_buffer() {
        let (ctx, mut buf) = test_buffer(vec![1.0f32, 2.0]);
        assert!(buf.gpu_buffer().is_some());
        let before = buf.gpu_buffer().unwrap() as *const _;
        buf.ensure_gpu_buffer(&ctx.device, wgpu::BufferUsages::STORAGE);
        // Not recreated: same allocation, data untouched, no flags raised.
        let after = buf.gpu_buffer().unwrap() as *const _;
        assert_eq!(before, after);
        assert_eq!(buf.cpu_data(), &[1.0, 2.0]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn single_element_buffer_syncs() {
        let (ctx, mut buf) = test_buffer(vec![42u64]);
        buf.cpu_data_mut()[0] = 43;
        buf.sync_to_gpu(&ctx.queue);
        buf.mark_gpu_dirty();
        assert!(buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue).is_ok());
        assert_eq!(buf.cpu_data(), &[43]);
    }

    #[test]
    fn mark_cpu_dirty_and_mark_clean() {
        let (_ctx, mut buf) = test_buffer(vec![1u32]);
        buf.mark_cpu_dirty();
        assert!(buf.flags().contains(ResidencyFlags::DIRTY_CPU));
        buf.mark_gpu_dirty();
        assert_eq!(buf.flags(), ResidencyFlags::all());
        buf.mark_clean();
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn device_returns_arc_of_creation_device() {
        let (_ctx, buf) = test_buffer(vec![1u32]);
        let device = buf.device();
        // The returned Arc is the live device; it can create GPU resources.
        let _ = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 4,
            usage: wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
    }

    #[test]
    fn resize_grows_with_zeroes_and_roundtrips() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2]);
        buf.resize(4);
        assert_eq!(buf.cpu_data(), &[1, 2, 0, 0]);
        assert!(buf.flags().contains(ResidencyFlags::DIRTY_CPU));
        buf.sync_to_gpu(&ctx.queue);
        buf.mark_gpu_dirty();
        assert!(buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue).is_ok());
        assert_eq!(buf.cpu_data(), &[1, 2, 0, 0]);
    }

    #[test]
    fn resize_shrinks_and_is_noop_on_equal_length() {
        let (_ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4]);
        buf.resize(2);
        assert_eq!(buf.cpu_data(), &[1, 2]);
        buf.mark_clean();
        buf.resize(2);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn sync_to_gpu_incremental_uploads_changed_runs() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4, 5, 6, 7, 8]);
        buf.cpu_data_mut()[2] = 30;
        buf.cpu_data_mut()[6] = 60;
        buf.sync_to_gpu_incremental(&ctx.queue);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
        buf.mark_gpu_dirty();
        assert!(buf.sync_to_cpu_blocking(&ctx.device, &ctx.queue).is_ok());
        assert_eq!(buf.cpu_data(), &[1, 2, 30, 4, 5, 6, 60, 8]);
    }

    #[test]
    fn sync_to_cpu_async_roundtrip() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4]);
        buf.cpu_data_mut().copy_from_slice(&[10, 20, 30, 40]);
        buf.sync_to_gpu(&ctx.queue);
        buf.mark_gpu_dirty();
        pollster::block_on(buf.sync_to_cpu_async(&ctx.device, &ctx.queue))
            .expect("async download succeeds");
        assert_eq!(buf.cpu_data(), &[10, 20, 30, 40]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn enqueue_readback_and_map_staging_async_roundtrip() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4]);
        buf.cpu_data_mut().copy_from_slice(&[5, 6, 7, 8]);
        buf.sync_to_gpu(&ctx.queue);
        buf.mark_gpu_dirty();
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("test async readback"),
            });
        buf.enqueue_readback(&mut encoder);
        ctx.queue.submit([encoder.finish()]);
        pollster::block_on(buf.map_staging_async(&ctx.device)).expect("async staging map succeeds");
        assert_eq!(buf.cpu_data(), &[5, 6, 7, 8]);
        assert_eq!(buf.flags(), ResidencyFlags::empty());
    }

    #[test]
    fn enqueue_readback_into_external_staging() {
        let (ctx, mut buf) = test_buffer(vec![1u32, 2, 3, 4]);
        buf.cpu_data_mut().copy_from_slice(&[9, 8, 7, 6]);
        buf.sync_to_gpu(&ctx.queue);
        let staging = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test external staging"),
            size: 16,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("test external readback"),
            });
        buf.enqueue_readback_into(&mut encoder, &staging);
        ctx.queue.submit([encoder.finish()]);
        let slice = staging.slice(..);
        assert!(pollster::block_on(await_map_async(&ctx.device, &slice)).is_ok());
        let view = slice.get_mapped_range().expect("mapped range");
        assert_eq!(&view[..], bytemuck::cast_slice::<u32, u8>(&[9u32, 8, 7, 6]));
        drop(view);
        staging.unmap();
    }
}
