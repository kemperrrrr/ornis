//! Two-phase Hi-Z occlusion culling of the GPU-compacted shared batch
//! (#233), on the `ornis-gpu-hiz` kernels.
//!
//! Opt-in through [`Renderer3D::set_occlusion_culling`], on top of the
//! indirect submission ([`Renderer3D::set_indirect_draw`]): the frustum and
//! detail compaction of the culler yields the candidates, then
//!
//! 1. the test kernel splits them against the *previous* frame's depth
//!    pyramid into an early list (kept) and a deferred list (occluded);
//! 2. the first g-buffer pass draws the early list (and the custom draws);
//! 3. the pyramid kernel rebuilds the pyramid from that depth;
//! 4. the test kernel splits the deferred list against the *new* pyramid
//!    into a late list (kept) and the culled rest;
//! 5. a second g-buffer pass, loading every target, draws the late list.
//!
//! The forward pass draws the early and the late list. Step 4 is exact —
//! its pyramid holds only geometry drawn this frame, at this frame's
//! camera — so an instance is dropped only when what the frame already
//! drew hides it, and the image matches the unculled frame. Step 1 is only
//! a guess (the pyramid is a frame old, possibly of another camera): a
//! wrong "occluded" costs a late draw, a wrong "kept" an early one. The
//! first frame after enabling, a resize, or a culler growth has no
//! previous pyramid and keeps every candidate early.
//!
//! The pass engages only for a single-sample depth of the renderer's size;
//! otherwise the frame draws the culler's list in one pass, as without
//! occlusion culling. Shadows never take it.

mod bind;
mod gpu;
mod layout;
mod pass;
#[cfg(test)]
mod tests;

use glam::Mat4;

use gpu::OcclusionList;
pub(crate) use pass::OcclusionPass;

use super::Mesh;
use super::Renderer3D;
use super::read_lock;
use super::write_lock;
use crate::gpu_culling::Culler;

/// The renderer's occlusion state: the switch, the GPU side (built on first
/// use), and this frame's progress.
#[derive(Default)]
pub(crate) struct Occlusion {
    enabled: bool,
    gpu: Option<gpu::OcclusionGpu>,
    /// The frame's args and uniforms are written ([`Renderer3D::prepare_occlusion`]).
    armed: bool,
    /// The g-buffer recorded both phases; the forward pass draws their lists.
    drawn: Option<[OcclusionList; 2]>,
}

impl Renderer3D {
    /// Opt-in Hi-Z occlusion culling of the indirect shared batch (see the
    /// module docs); default off. Engages only while
    /// [`set_indirect_draw`](Self::set_indirect_draw) is on.
    pub fn set_occlusion_culling(&self, enabled: bool) {
        self.occlusion_state().enabled = enabled;
    }

    /// Whether [`set_occlusion_culling`](Self::set_occlusion_culling) is on.
    pub fn occlusion_culling(&self) -> bool {
        self.occlusion_state().enabled
    }

    /// The occlusion state, recovered from a poisoned lock.
    fn occlusion_state(&self) -> std::sync::MutexGuard<'_, Occlusion> {
        self.occlusion
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Forgets the previous frame's progress; every frame's indirect
    /// preparation starts here.
    pub(crate) fn disarm_occlusion(&self) {
        let mut state = self.occlusion_state();
        state.armed = false;
        state.drawn = None;
    }

    /// Writes this frame's occlusion args and uniforms for the compaction
    /// just staged under `view_proj` with `index_count` indices; a no-op
    /// while switched off or without a culler.
    pub(crate) fn prepare_occlusion(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: &Mat4,
        index_count: u32,
    ) {
        let capacity = read_lock(&self.culler)
            .as_ref()
            .map(|culler| culler.capacity);
        let mut state = self.occlusion_state();
        let Some(capacity) = capacity.filter(|_| state.enabled) else {
            return;
        };
        let indices = &self.gbuffer_indices_bind_group_layout;
        state
            .gpu
            .get_or_insert_with(|| gpu::OcclusionGpu::new(device))
            .write_frame(
                (device, queue),
                (capacity, indices),
                (view_proj, index_count),
                (self.width, self.height),
            );
        state.armed = true;
    }

    /// The two-phase recording of this frame over `depth` and `culler`'s
    /// compaction, or `None` when the frame draws the culler's list in one
    /// pass (not armed, a multisampled depth, a depth of another size).
    /// Taken once per armed frame: another g-buffer pass of the same frame
    /// draws the culler's list.
    pub(crate) fn occlusion_pass(
        &self,
        device: &wgpu::Device,
        depth: &wgpu::TextureView,
        culler: &Culler,
    ) -> Option<OcclusionPass> {
        let texture = depth.texture();
        let fits = texture.sample_count() == 1
            && (texture.width(), texture.height()) == (self.width, self.height);
        let mut state = self.occlusion_state();
        if !state.armed || !fits {
            return None;
        }
        let pass = state.gpu.as_mut()?.pass(device, depth, culler)?;
        state.armed = false;
        state.drawn = Some([pass.early.clone(), pass.late.clone()]);
        Some(pass)
    }

    /// The early and the late list the g-buffer drew this frame, for the
    /// forward pass; `None` when occlusion culling did not run.
    pub(crate) fn occlusion_draws(&self) -> Option<[OcclusionList; 2]> {
        self.occlusion_state().drawn.clone()
    }

    /// This frame's Hi-Z culled list and its args with the byte offset of
    /// the culled count, for the debug overlay; `None` when occlusion
    /// culling did not run.
    pub(crate) fn occlusion_hidden(&self) -> Option<(wgpu::Buffer, (wgpu::Buffer, u64))> {
        let state = self.occlusion_state();
        state.drawn.as_ref()?;
        state.gpu.as_ref()?.hidden()
    }

    /// The g-buffer's indirect source group (camera, the culler's records,
    /// materials), cached like the single-pass indirect draw caches it.
    pub(crate) fn indirect_source_group(
        &self,
        device: &wgpu::Device,
        culler: &Culler,
    ) -> wgpu::BindGroup {
        if let Some(group) = read_lock(&self.indirect_bind_group).as_ref() {
            return group.clone();
        }
        let group = self.gbuffer_bind_group_with(device, &self.camera_buffer, &culler.src_buffer);
        *write_lock(&self.indirect_bind_group) = Some(group.clone());
        group
    }

    /// Draws one occlusion list of the shared `mesh` batch through the
    /// indirect g-buffer pipeline over the culler's records (`source`).
    pub(crate) fn draw_occlusion_list(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        (mesh, source): (&Mesh, &wgpu::BindGroup),
        list: &OcclusionList,
        motion: bool,
    ) {
        rpass.set_pipeline(match motion {
            true => &self.gbuffer_motion_indirect_pipeline,
            false => &self.gbuffer_indirect_pipeline,
        });
        rpass.set_bind_group(0, source, &[]);
        rpass.set_bind_group(1, &list.indices, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        rpass.draw_indexed_indirect(&list.args, 0);
    }

    /// Test-only readback of the last frame's occlusion counts: the early,
    /// deferred, late, and culled list lengths; `None` when the last frame
    /// did not run the two phases (switched off, not armed) or when the
    /// readback fails, so a frame without the test never reports the
    /// counts an earlier one left in the args buffers.
    // qual:api — external consumer is the occlusion parity test (separate crate root), invisible to the in-crate call graph.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn read_occlusion_counts(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<OcclusionCounts> {
        const WORD: usize = std::mem::size_of::<u32>();
        let state = self.occlusion_state();
        state.drawn.as_ref()?;
        let (first, second) = state.gpu.as_ref()?.args()?;
        let read = |buffer| {
            let bytes = crate::read_bytes_back(device, queue, buffer, layout::PHASE_ARGS_BYTES)?;
            let word = |index: u32| {
                let start = index as usize * WORD;
                let raw: [u8; WORD] = bytes.get(start..start + WORD)?.try_into().ok()?;
                Some(u32::from_ne_bytes(raw))
            };
            Some((
                word(layout::KEPT_COUNT_WORD)?,
                word(layout::HIDDEN_COUNT_WORD)?,
            ))
        };
        let (early, deferred) = read(first)?;
        let (late, culled) = read(second)?;
        Some(OcclusionCounts {
            early,
            deferred,
            late,
            culled,
        })
    }
}

/// One frame's occlusion list lengths, read back from the GPU.
#[cfg(feature = "test-util")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OcclusionCounts {
    /// Candidates the first phase kept (drawn by the first g-buffer pass).
    pub early: u32,
    /// Candidates the first phase deferred to the second.
    pub deferred: u32,
    /// Deferred candidates the second phase kept (drawn by the second pass).
    pub late: u32,
    /// Deferred candidates the second phase culled: hidden by this frame's
    /// early geometry.
    pub culled: u32,
}
