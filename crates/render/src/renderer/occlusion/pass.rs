//! One frame's two-phase occlusion recording (#233): the test and pyramid
//! dispatches over the bind groups `OcclusionGpu::pass`
//! built, and the two lists the g-buffer passes draw.

use super::gpu::OcclusionList;
use super::layout::PyramidLevel;

/// Invocations per workgroup axis of the pyramid kernel.
const PYRAMID_WORKGROUP: u32 = 8;

/// Everything one frame's two-phase recording needs, cloned out of the
/// renderer's lock.
pub(crate) struct OcclusionPass {
    pub(super) test: wgpu::ComputePipeline,
    pub(super) reduce: wgpu::ComputePipeline,
    pub(super) first: wgpu::BindGroup,
    pub(super) second: wgpu::BindGroup,
    pub(super) levels: Vec<(wgpu::BindGroup, PyramidLevel)>,
    pub(super) workgroups: u32,
    /// The list the first g-buffer pass draws.
    pub(crate) early: OcclusionList,
    /// The list the second g-buffer pass draws.
    pub(crate) late: OcclusionList,
}

impl OcclusionPass {
    /// Records one test phase: the first against the previous frame's
    /// pyramid, the second against this frame's.
    pub(crate) fn record_test(&self, encoder: &mut wgpu::CommandEncoder, second: bool) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion test"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.test);
        pass.set_bind_group(0, if second { &self.second } else { &self.first }, &[]);
        pass.dispatch_workgroups(self.workgroups, 1, 1);
    }

    /// Records the pyramid reduction over the depth the first g-buffer pass
    /// wrote, one dispatch per level.
    pub(crate) fn record_pyramid(&self, encoder: &mut wgpu::CommandEncoder) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion pyramid"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.reduce);
        for (group, level) in &self.levels {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(
                level.width.div_ceil(PYRAMID_WORKGROUP),
                level.height.div_ceil(PYRAMID_WORKGROUP),
                1,
            );
        }
    }
}
