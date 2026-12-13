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
//! Each test phase first sizes its per-level dispatches on the GPU from
//! the levels' candidate counts, so it covers the listed candidates, not
//! every slot of the culler's regions (one per instance of the culler).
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
//!
//! With the meshlet culling on (#235, see the `meshlet_draw` module) the
//! meshlets of the culled levels run the same two phases per meshlet on
//! the same pyramid instead of drawing the lists; the coarser levels and
//! the forward pass still draw the lists.

mod bind;
mod gpu;
mod layout;
mod lists;
mod pass;
#[cfg(feature = "test-util")]
mod readback;
#[cfg(any(test, feature = "test-util"))]
mod reference;
#[cfg(test)]
mod reference_tests;
#[cfg(test)]
mod tests;

use glam::Mat4;

use lists::OcclusionList;
pub(crate) use pass::OcclusionPass;
#[cfg(feature = "test-util")]
pub use readback::{OcclusionCounts, OcclusionSnapshot};
#[cfg(feature = "test-util")]
pub use reference::{hiz_reference_occluded, hiz_reference_pyramid, hiz_reference_sphere_occluded};

use super::Mesh;
use super::Renderer3D;
use super::read_lock;
use super::write_lock;
use crate::gpu_culling::Culler;
use crate::meshlet_cull::MeshletOcclusionView;

/// TEMPORARY (#235 frame A/B): invocations per workgroup of the test.
#[cfg(feature = "test-util")]
const REGION_TEST_WORKGROUP: u32 = 64;

/// Extra usage of a depth target the Hi-Z pass may reduce: the test-util
/// snapshot copies it out; production builds add nothing.
#[cfg(feature = "test-util")]
pub(crate) const DEPTH_READBACK: wgpu::TextureUsages = wgpu::TextureUsages::COPY_SRC;
/// Extra usage of a depth target the Hi-Z pass may reduce: none outside
/// test-util.
#[cfg(not(feature = "test-util"))]
pub(crate) const DEPTH_READBACK: wgpu::TextureUsages = wgpu::TextureUsages::empty();

/// The renderer's occlusion state: the switch, the GPU side (built on first
/// use), and this frame's progress.
#[derive(Default)]
pub(crate) struct Occlusion {
    enabled: bool,
    gpu: Option<gpu::OcclusionGpu>,
    /// The frame's args and uniforms are written ([`Renderer3D::prepare_occlusion`]).
    armed: bool,
    /// The g-buffer recorded both phases; the forward pass draws their
    /// lists (the early ones, then the late ones, one per LOD level).
    drawn: Option<Vec<OcclusionList>>,
    /// The depth the last pyramid was built from (for the test snapshot).
    #[cfg(feature = "test-util")]
    depth: Option<wgpu::Texture>,
    /// TEMPORARY (#235 frame A/B): the tests dispatch over whole regions.
    #[cfg(feature = "test-util")]
    region_dispatch: bool,
    /// TEMPORARY (#235 frame A/B): the late pass skips the meshlet redraw
    /// (set only under test-util).
    skip_late_meshlets: bool,
}

impl Renderer3D {
    /// Opt-in Hi-Z occlusion culling of the indirect shared batch (see the
    /// module docs); default off. Engages only while
    /// [`set_indirect_draw`](Self::set_indirect_draw) is on.
    pub fn set_occlusion_culling(&self, enabled: bool) {
        self.occlusion_state().enabled = enabled;
    }

    /// TEMPORARY (#235 frame A/B): dispatches every level's Hi-Z test over
    /// its whole region, as before the sizing entry — the in-run reference.
    #[cfg(feature = "test-util")]
    // qual:api — temporary measurement switch of the frame A/B (separate crate root).
    pub fn profile_occlusion_region_dispatch(&self, region: bool) {
        self.occlusion_state().region_dispatch = region;
    }

    /// TEMPORARY (#235 frame A/B): the late Hi-Z pass skips the meshlets'
    /// redraw (a wrong image: the redraw's cost, measured).
    #[cfg(feature = "test-util")]
    // qual:api — temporary measurement switch of the frame A/B (separate crate root).
    pub fn profile_skip_late_meshlets(&self, skip: bool) {
        self.occlusion_state().skip_late_meshlets = skip;
    }

    /// Whether the late pass redraws the meshlets (always outside the
    /// TEMPORARY test-util switch).
    pub(super) fn late_meshlets_drawn(&self) -> bool {
        !self.occlusion_state().skip_late_meshlets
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
    /// just staged under `view_proj`, with the culler's region layout and
    /// the levels and index ranges it staged (#126); a no-op while switched
    /// off or without a culler.
    pub(crate) fn prepare_occlusion(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        view_proj: &Mat4,
    ) {
        let staged = read_lock(&self.culler)
            .as_ref()
            .map(|culler| (lists::region_layout(culler), culler.staged_levels()));
        let mut state = self.occlusion_state();
        let Some((layout, levels)) = staged.filter(|_| state.enabled) else {
            return;
        };
        let indices = &self.gbuffer_indices_bind_group_layout;
        state
            .gpu
            .get_or_insert_with(|| gpu::OcclusionGpu::new(device))
            .write_frame(
                (device, queue),
                (layout, indices),
                (view_proj, levels),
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
        let mut state = self.occlusion_state();
        if !state.armed || !self.occlusion_fits(depth) {
            return None;
        }
        #[cfg_attr(not(feature = "test-util"), allow(unused_mut))]
        let mut pass = state.gpu.as_mut()?.pass(device, depth, culler)?;
        #[cfg(feature = "test-util")]
        if state.region_dispatch {
            pass.region_groups = Some(culler.region().div_ceil(REGION_TEST_WORKGROUP));
        }
        state.armed = false;
        state.drawn = Some([pass.early.as_slice(), pass.late.as_slice()].concat());
        #[cfg(feature = "test-util")]
        {
            state.depth = Some(depth.texture().clone());
        }
        Some(pass)
    }

    /// Whether the two phases may run over `depth`: single-sample, of the
    /// renderer's size.
    fn occlusion_fits(&self, depth: &wgpu::TextureView) -> bool {
        let texture = depth.texture();
        texture.sample_count() == 1
            && (texture.width(), texture.height()) == (self.width, self.height)
    }

    /// The pyramid the meshlet culling's two phases (#235) test this
    /// frame's batch against under `view_proj`: the previous frame's levels
    /// when it was built at the renderer's size (else none: every meshlet
    /// early), then this frame's; [`None`] when the frame is not armed.
    pub(crate) fn meshlet_occlusion_view(&self, view_proj: Mat4) -> Option<MeshletOcclusionView> {
        let state = self.occlusion_state();
        let gpu = state.gpu.as_ref().filter(|_| state.armed)?;
        let size = (self.width, self.height);
        Some(MeshletOcclusionView {
            view_proj,
            size,
            early_levels: gpu.previous_levels(size),
            late_levels: gpu::current_levels(size),
        })
    }

    /// The early and the late lists the g-buffer drew this frame, for the
    /// forward pass; `None` when occlusion culling did not run.
    pub(crate) fn occlusion_draws(&self) -> Option<Vec<OcclusionList>> {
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

    /// Draws the occlusion lists of one phase of the shared `mesh` batch
    /// (one per LOD level) through the indirect g-buffer pipeline over the
    /// culler's records (`source`).
    pub(crate) fn draw_occlusion_lists(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        (mesh, source): (&Mesh, &wgpu::BindGroup),
        lists: &[OcclusionList],
        motion: bool,
    ) {
        rpass.set_pipeline(match motion {
            true => &self.gbuffer_motion_indirect_pipeline,
            false => &self.gbuffer_indirect_pipeline,
        });
        rpass.set_bind_group(0, source, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for list in lists {
            rpass.set_bind_group(1, &list.indices, &[]);
            rpass.draw_indexed_indirect(&list.args, list.offset);
        }
    }
}
