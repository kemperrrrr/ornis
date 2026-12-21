//! The bound passes of one frame's walk and their recording.

use super::super::args::DISPATCH_BYTES;
use super::super::records::record_offset;

/// The bound passes of one frame's walk (see [`WalkPasses::record`]).
pub(in super::super) struct WalkPasses {
    /// The args entry's pipeline and group (the first pass's count and
    /// dispatch).
    pub(super) args: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The walk entry's, for the even passes and the odd ones.
    pub(super) walk: [(wgpu::ComputePipeline, wgpu::BindGroup); 2],
    /// The pair entry's.
    pub(super) pairs: (wgpu::ComputePipeline, wgpu::BindGroup),
    /// The passes' dispatch args: the even passes', the odd passes'.
    pub(super) dispatch: [wgpu::Buffer; 2],
    /// The walk's counts, with the pair pass's dispatch args at record
    /// [`Self::passes`].
    pub(super) counts: wgpu::Buffer,
    /// The walk's depths: the index of the pair pass.
    pub(super) passes: u32,
    /// Bytes between two pass records.
    pub(super) stride: u64,
}

impl WalkPasses {
    /// Records every pass into `pass` (after the args dispatches resetting
    /// the instance counts): the args entry sizing the first, then per
    /// depth, then for the pairs, the pass's entry dispatched from the
    /// record the pass before grew. The level records bind at record `0`,
    /// the first level's first.
    pub(in super::super) fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
        let offsets = |depth: u32| [0, record_offset(depth as usize, self.stride)];
        pass.set_pipeline(&self.args.0);
        pass.set_bind_group(0, &self.args.1, &offsets(0));
        pass.dispatch_workgroups(1, 1, 1);
        for depth in 0..=self.passes {
            let parity = (depth % 2) as usize;
            let ((pipeline, group), dispatch) = match depth < self.passes {
                true => (&self.walk[parity], &self.dispatch[parity]),
                false => (&self.pairs, &self.counts),
            };
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &offsets(depth));
            let offset = u64::from(depth) * DISPATCH_BYTES;
            pass.dispatch_workgroups_indirect(dispatch, offset);
        }
    }
}
