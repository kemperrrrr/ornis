//! Shared GPU-test helpers for the macros acceptance suites
//! (`kernel_compute`, `pack_gpu_lanes`): one copy each so the two
//! files cannot drift into duplicate fragments.

/// Test device, or `None` without an adapter (machines without GPU
/// drivers skip instead of failing) — unless `ORNIS_REQUIRE_GPU` requires
/// the GPU (CI `test` shard), where a missing adapter panics so
/// silently-skipped GPU coverage cannot pass unnoticed.
///
/// The device comes from the process-wide context of
/// `ornis_wgpu_backend::test_gpu`, the same helper the render and physics
/// gates use; the contract is `ornis_gpu_abi::gpu_env` (any non-empty value
/// except the explicit `0` requires the GPU).
pub(crate) fn create_test_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    ornis_wgpu_backend::test_gpu::for_tests_or_skip(
        wgpu::Features::empty(),
        wgpu::Limits::downlevel_defaults(),
    )
}

/// Map-read a staging buffer back to its f32 payload: install the
/// callback, poll until it fires, then decode the mapped range.
pub(crate) fn read_staging(device: &wgpu::Device, staging: &wgpu::Buffer) -> Vec<f32> {
    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .ok();
    rx.recv()
        .expect("map callback must fire")
        .expect("staging map must succeed");
    let got = {
        let view = slice
            .get_mapped_range()
            .expect("staging range must be available");
        read_f32_list(&view)
    };
    staging.unmap();
    got
}

fn read_f32_list(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_ne_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}
