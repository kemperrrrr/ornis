//! Shared headless GPU-test bootstrap for the render subcrates.
//!
//! Wraps `ornis_wgpu_backend::test_gpu` so every render crate shares one
//! process-wide `wgpu::Instance`/`wgpu::Adapter`, one serialized device cache,
//! one `ORNIS_REQUIRE_GPU` check, and one buffer readback helper.

use wgpu::Features;

pub use ornis_wgpu_backend::test_gpu::adapter;

/// Whether the host requires a GPU adapter (`ORNIS_REQUIRE_GPU` non-empty and
/// not `"0"`).
#[doc(hidden)]
pub fn gpu_required() -> bool {
    ornis_gpu_abi::gpu_required_from(std::env::var("ORNIS_REQUIRE_GPU").ok().as_deref())
}

/// A cached device for `wanted` features (intersected with the adapter's)
/// and the requested limits, or the request error.
///
/// `raise_storage_limit` widens `max_storage_buffer_binding_size` to the
/// adapter's own maximum for kernels binding more than
/// `Limits::default()` allows; the shared cache keys the full limit set.
pub fn device(
    wanted: Features,
    raise_storage_limit: bool,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    let limits = if raise_storage_limit {
        wgpu::Limits {
            max_storage_buffer_binding_size: adapter()?.limits().max_storage_buffer_binding_size,
            ..wgpu::Limits::default()
        }
    } else {
        wgpu::Limits::default()
    };
    ornis_wgpu_backend::test_gpu::device(wanted, limits)
}

/// Headless adapter/device pair, or `None` on a host with no wgpu adapter
/// (unless `ORNIS_REQUIRE_GPU` is set, in which case this panics).
#[doc(hidden)]
pub fn headless_device(
    label: &str,
    wanted: Features,
    raise_storage_limit: bool,
) -> Option<(wgpu::Device, wgpu::Queue)> {
    if let Err(error) = adapter() {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter: {error}"
        );
        eprintln!("SKIPPED ({label}): no wgpu adapter ({error}) — GPU gate skipped");
        return None;
    }
    match device(wanted, raise_storage_limit) {
        Ok(pair) => Some(pair),
        Err(error) => {
            assert!(
                !gpu_required(),
                "ORNIS_REQUIRE_GPU is set but no wgpu device: {error}"
            );
            eprintln!("SKIPPED ({label}): no wgpu device ({error}) — GPU gate skipped");
            None
        }
    }
}

/// Copies `bytes` from `src` into a mapping buffer and reads them back
/// (`None` when the headless readback fails — the caller skips instead of
/// failing).
#[doc(hidden)]
pub fn read_bytes_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    src: &wgpu::Buffer,
    bytes: u64,
) -> Option<Vec<u8>> {
    let floor = std::mem::size_of::<u32>() as u64;
    let span = bytes.max(floor);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gpu test readback"),
        size: span,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gpu test readback encoder"),
    });
    encoder.copy_buffer_to_buffer(src, 0, &readback, 0, bytes);
    queue.submit(std::iter::once(encoder.finish()));
    let slice = readback.slice(0..span);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        return None;
    }
    let Ok(Ok(())) = rx.recv() else {
        return None;
    };
    let Ok(view) = slice.get_mapped_range() else {
        return None;
    };
    let out = view[..bytes as usize].to_vec();
    drop(view);
    readback.unmap();
    Some(out)
}

/// Default headless device/queue pair with no extra features or widened limits.
#[doc(hidden)]
pub fn try_headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    headless_device("try_headless_device", Features::empty(), false)
}
