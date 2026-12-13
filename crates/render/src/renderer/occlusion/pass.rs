//! One frame's two-phase occlusion recording (#233): the test and pyramid
//! dispatches over the bind groups `OcclusionGpu::pass`
//! built, and the two lists the g-buffer passes draw — one group and one
//! list per LOD level (#126).

use super::layout::{DISPATCH_RECORD_BYTES, PyramidLevel};
use super::lists::OcclusionList;

/// Invocations per workgroup axis of the pyramid kernel.
const PYRAMID_WORKGROUP: u32 = 8;

/// Everything one frame's two-phase recording needs, cloned out of the
/// renderer's lock.
pub(crate) struct OcclusionPass {
    pub(super) test: wgpu::ComputePipeline,
    /// The first phase's test group of every drawn level.
    pub(super) first: Vec<wgpu::BindGroup>,
    /// The second phase's test group of every drawn level.
    pub(super) second: Vec<wgpu::BindGroup>,
    /// The reduction between the phases, over the depth the first
    /// g-buffer pass wrote.
    pub(crate) pyramid: PyramidPass,
    /// The pipeline sizing each level's test dispatch from its candidate
    /// count.
    pub(super) sizer: wgpu::ComputePipeline,
    /// Its group of each phase.
    pub(super) sizing: [wgpu::BindGroup; 2],
    /// Each phase's dispatch records, one per level.
    pub(super) dispatch: [wgpu::Buffer; 2],
    /// TEMPORARY (#235 frame A/B): workgroups over a whole region, which
    /// every level's test then dispatches instead of its sized record.
    #[cfg(feature = "test-util")]
    pub(crate) region_groups: Option<u32>,
    /// The lists the first g-buffer pass draws, one per level.
    pub(crate) early: Vec<OcclusionList>,
    /// The lists the second g-buffer pass draws, one per level.
    pub(crate) late: Vec<OcclusionList>,
}

impl OcclusionPass {
    /// Records one test phase: the sizing of every level's dispatch from
    /// its candidate count, then one indirect dispatch per level — the
    /// first phase against the previous frame's pyramid, the second
    /// against this frame's.
    pub(crate) fn record_test(&self, encoder: &mut wgpu::CommandEncoder, second: bool) {
        let phase = usize::from(second);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion test"),
            timestamp_writes: None,
        });
        #[cfg(feature = "test-util")]
        if let Some(workgroups) = self.region_groups {
            pass.set_pipeline(&self.test);
            for group in if second { &self.second } else { &self.first } {
                pass.set_bind_group(0, group, &[]);
                pass.dispatch_workgroups(workgroups, 1, 1);
            }
            return;
        }
        pass.set_pipeline(&self.sizer);
        pass.set_bind_group(0, &self.sizing[phase], &[]);
        pass.dispatch_workgroups(1, 1, 1);
        pass.set_pipeline(&self.test);
        let groups = if second { &self.second } else { &self.first };
        for (level, group) in (0..).zip(groups) {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups_indirect(&self.dispatch[phase], level * DISPATCH_RECORD_BYTES);
        }
    }
}

/// One frame's pyramid reduction over a depth: the reduction pipeline,
/// one group per level, and the pyramid buffer they write.
pub(crate) struct PyramidPass {
    pub(super) reduce: wgpu::ComputePipeline,
    pub(super) levels: Vec<(wgpu::BindGroup, PyramidLevel)>,
    /// The pyramid both phases test against: the previous frame's levels
    /// until [`Self::record`], this frame's after.
    pub(crate) buffer: wgpu::Buffer,
}

impl PyramidPass {
    /// Records the reduction of the depth into the pyramid, one dispatch
    /// per level.
    pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder) {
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
