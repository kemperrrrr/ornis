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

pub use ornis_render_core::gpu_test::{adapter, device};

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
