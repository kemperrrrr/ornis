//! One frame's two-phase occlusion recording (#233): the test and pyramid
//! dispatches over the bind groups `OcclusionGpu::pass`
//! built, and the two lists the g-buffer passes draw — one group and one
//! list per LOD level (#126).

use super::layout::PyramidLevel;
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
    /// The reduction between the phases.
    pub(super) pyramid: PyramidPass,
    pub(super) workgroups: u32,
    /// The lists the first g-buffer pass draws, one per level.
    pub(crate) early: Vec<OcclusionList>,
    /// The lists the second g-buffer pass draws, one per level.
    pub(crate) late: Vec<OcclusionList>,
}

impl OcclusionPass {
    /// Records one test phase, one dispatch per level: the first against
    /// the previous frame's pyramid, the second against this frame's.
    pub(crate) fn record_test(&self, encoder: &mut wgpu::CommandEncoder, second: bool) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("occlusion test"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.test);
        for group in if second { &self.second } else { &self.first } {
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(self.workgroups, 1, 1);
        }
    }

    /// Records the pyramid reduction over the depth the first g-buffer pass
    /// wrote, one dispatch per level.
    pub(crate) fn record_pyramid(&self, encoder: &mut wgpu::CommandEncoder) {
        self.pyramid.record(encoder);
    }

    /// The lists of the first phase (of the second when `late`) from level
    /// `first` on.
    pub(crate) fn lists_from(&self, late: bool, first: usize) -> &[OcclusionList] {
        let lists = if late { &self.late } else { &self.early };
        lists.get(first..).unwrap_or_default()
    }

    /// The pyramid both phases test against: the previous frame's until
    /// [`Self::record_pyramid`], this frame's after.
    pub(crate) fn pyramid_buffer(&self) -> &wgpu::Buffer {
        &self.pyramid.buffer
    }
}

/// One frame's pyramid reduction over a depth: the reduction pipeline,
/// one group per level, and the pyramid buffer they write.
pub(crate) struct PyramidPass {
    pub(super) reduce: wgpu::ComputePipeline,
    pub(super) levels: Vec<(wgpu::BindGroup, PyramidLevel)>,
    /// The pyramid: the previous frame's levels until [`Self::record`],
    /// this frame's after.
    pub(super) buffer: wgpu::Buffer,
}

impl PyramidPass {
    /// Records the reduction of the depth into the pyramid, one dispatch
    /// per level.
    pub(super) fn record(&self, encoder: &mut wgpu::CommandEncoder) {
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
