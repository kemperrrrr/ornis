//! Shared GPU-test context for the render gates: re-exported from
//! `ornis_wgpu_backend::test_gpu`, which owns the process-wide cached
//! `wgpu::Instance`/`wgpu::Adapter`, the serialized device cache and the
//! `WGPU_BACKEND` selection (one helper for the whole workspace, see issue
//! #154).
//!
//! `WGPU_BACKEND` is honoured through [`wgpu::Backends::from_env`] (falling
//! back to all backends when it is unset, empty or names none), so a Vulkan
//! request actually reaches lavapipe / MoltenVK instead of being masked by a
//! hard-coded all-backends instance.

use wgpu::Features;

pub use ornis_wgpu_backend::test_gpu::adapter;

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

/// Records a one-workgroup timestamp bracket around a GPU measurement.
/// The end of the leading bracket and start of the trailing bracket delimit
/// the work, without requiring `TIMESTAMP_QUERY_INSIDE_ENCODERS`.
// qual:api — consumed by the separate frame-cull integration-test crate.
pub fn timestamp_bracket(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    queries: &wgpu::QuerySet,
    first: u32,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("GPU timestamp bracket"),
        timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
            query_set: queries,
            beginning_of_pass_write_index: Some(first),
            end_of_pass_write_index: Some(first + 1),
        }),
    });
    pass.set_pipeline(pipeline);
    pass.dispatch_workgroups(1, 1, 1);
}
