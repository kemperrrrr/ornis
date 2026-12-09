//! `test-util` profiling hooks of the [`Culler`]: the per-frame
//! pre-write and the dirty fill, reached on their own by the culling
//! bench (a separate crate root) so it times the production code.

use glam::Mat4;

use super::Culler;
use crate::gpu_culling::DirtyRange;
use crate::renderer::PerObjectGpu;

impl Culler {
    // qual:allow(test_quality, untested) reason: "test-util profiling hook reached only by the criterion culling bench (a separate crate), never under libtest"
    /// Test-only profiling hook: the per-frame uniform and indirect-args
    /// pre-write of [`Culler::prewrite_frame`], timed on its own by the
    /// culling bench (the production entry points still call the private
    /// method inline).
    #[doc(hidden)]
    pub fn profile_prewrite(
        &self,
        queue: &wgpu::Queue,
        view_proj: &Mat4,
        index_count: u32,
        count: u32,
    ) {
        self.prewrite_frame(queue, view_proj, index_count, count);
    }

    // qual:allow(test_quality, untested) reason: "test-util profiling hook reached only by the criterion culling bench (a separate crate), never under libtest"
    /// Test-only profiling hook: the dirty-fill writes of one frame over
    /// bench-owned records and `(start, count)` runs — the same
    /// [`Culler::write_dirty`] the staging entry points use, so the
    /// bench times production write code against its own diff history.
    #[doc(hidden)]
    pub fn profile_write_dirty(
        &self,
        queue: &wgpu::Queue,
        records: &[PerObjectGpu],
        ranges: &[(u32, u32)],
    ) {
        let runs: Vec<DirtyRange> = ranges
            .iter()
            .map(|&(start, count)| DirtyRange { start, count })
            .collect();
        self.write_dirty(queue, records, &runs);
    }
}
