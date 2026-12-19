//! The bound passes of one frame's walk and their recording.

use super::super::args::DISPATCH_BYTES;
use super::super::records::record_offset;

/// The bound passes of one frame's walk (see [`WalkPasses::record`]).
pub(in super::super) struct WalkPasses {
    /// The args entry's pipeline and group.
    pub(super) args: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The walk entry's.
    pub(super) walk: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The pair entry's.
    pub(super) pairs: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The passes' dispatch args.
    pub(super) dispatch: wgpu::Buffer,
    /// The hierarchy's depths: the index of the pair pass.
    pub(super) passes: u32,
    /// Bytes between two pass records.
    pub(super) stride: u64,
}

impl WalkPasses {
    /// Records every pass into `pass` (after the args dispatches resetting
    /// the instance counts): per depth, then for the pairs, the args entry
    /// and the pass's entry dispatched from it. The level records bind at
    /// record `0`, the first level's first.
    pub(in super::super) fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
        for depth in 0..=self.passes {
            let offsets = [0, record_offset(depth as usize, self.stride)];
            pass.set_pipeline(&self.args.0);
            pass.set_bind_group(0, &self.args.1, &offsets);
            pass.dispatch_workgroups(1, 1, 1);
            let (pipeline, group) = match depth < self.passes {
                true => &self.walk,
                false => &self.pairs,
            };
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &offsets);
            pass.dispatch_workgroups_indirect(&self.dispatch, u64::from(depth) * DISPATCH_BYTES);
        }
    }
}
