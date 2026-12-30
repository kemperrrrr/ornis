//! Per-triangle culling of custom meshes in the camera passes (#235), on
//! the `ornis-gpu-triangle-cull` kernel.
//!
//! Custom meshes (glTF, sculpted, CPU-skinned) never go through the shared
//! batch's culling: each draws its whole level. Opt-in through
//! [`Renderer3D::set_triangle_culling`], the custom pre-pass
//! ([`Renderer3D::render_custom_prepasses`], right after the morph pass)
//! runs one compute dispatch per eligible custom draw. The kernel copies
//! the draw's index range into one per-frame buffer, triangle for triangle,
//! and replaces every triangle that cannot produce a fragment — degenerate,
//! outside the frustum, back-facing (only while [`CUSTOM_CULL_MODE`] culls
//! back faces), or (single-sample only) covering no pixel centre — by a
//! degenerate one. The g-buffer and forward passes then
//! draw that copy with the same index count, base vertex and instance, so
//! the order of the triangles, and with it the frame, is unchanged.
//!
//! A draw is culled when it draws classic rows ([`SkinnedDraw::Cpu`]; a
//! GPU-skinned mesh is only placed by its vertex stage), has at least
//! [`MIN_CULLED_TRIANGLES`] triangles, and its buffers can be bound as
//! storage. The copy is valid only for the frame it was made in: a camera
//! or instance upload drops it, and a pass draws it only when the frame's
//! camera and its target's size and sample count are the ones it was culled
//! for. Every other draw — shadow views included — reads its own index
//! buffer, as without triangle culling.
//!
//! The kernel tests the near plane in the scene camera's depth convention
//! (standard `z`, or reverse-Z `w − z`) and colour passes that cover the
//! whole target (no viewport or scissor on the camera passes).

mod gpu;
#[cfg(any(test, feature = "test-util"))]
mod reference;
#[cfg(feature = "test-util")]
mod snapshot;
#[cfg(test)]
mod tests;

use std::ops::Range;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc as SharedFrame;
// wasm runs the renderer on one thread; `Arc` there only trips
// `arc_with_non_send_sync` because wgpu handles are not `Send`/`Sync`.
#[cfg(target_arch = "wasm32")]
use std::rc::Rc as SharedFrame;
#[cfg(any(test, feature = "test-util"))]
use std::sync::atomic::{AtomicU32, Ordering};

use glam::Mat4;

#[cfg(feature = "test-util")]
pub use reference::triangle_cull_reference;
#[cfg(feature = "test-util")]
pub use snapshot::TriangleCullSnapshot;

use super::{CustomGbufferDraw, Renderer3D, SkinnedDraw, read_lock, write_lock};
use crate::mesh::LodLevel;
use crate::morph::VERTEX_WORDS;
use crate::skinning::PALETTE_BYTE_SIZE;

/// Bytes of one pre-IK local (`IkJointLocal`, 12 words).
const LOCAL_BYTES: u64 = ornis_animation::SAMPLE_JOINT_WORDS as u64 * WORD_BYTES;
/// Bytes per storage word.
const WORD_BYTES: u64 = 4;

/// Triangles below which a custom draw is not culled: a dispatch per tiny
/// mesh costs more than its triangles.
pub const MIN_CULLED_TRIANGLES: u32 = 256;

/// Invocations per workgroup of the kernel.
const WORKGROUP: u32 = 64;
/// Largest dispatch per axis (the WebGPU default limit), so the largest
/// culled draw has `WORKGROUP · MAX_GROUPS` triangles.
const MAX_GROUPS: u32 = 65_535;
/// Indices of one triangle.
const TRIANGLE_INDICES: u32 = 3;
/// Words padding [`CullParams`] to a 16-byte multiple.
const PAD_WORDS: usize = 2;
/// Bytes of one index.
const INDEX_BYTES: u64 = std::mem::size_of::<u32>() as u64;

/// Face culling of every colour pipeline that draws a custom mesh's culled
/// copy (the classic g-buffer pipelines and the forward pipeline). The
/// kernel drops back-facing triangles only while this is
/// `Some(Face::Back)`: a pipeline drawing both faces (double-sided or
/// transparent materials) must change it here, which switches the test
/// off for every copy.
pub(crate) const CUSTOM_CULL_MODE: Option<wgpu::Face> = Some(wgpu::Face::Back);
/// Winding of the front faces of those pipelines; the kernel's back-face
/// test assumes counter-clockwise.
pub(crate) const CUSTOM_FRONT_FACE: wgpu::FrontFace = wgpu::FrontFace::Ccw;
/// Whether the kernel tests back faces: `1` while the pipelines above cull
/// counter-clockwise back faces.
const BACKFACE: u32 = (matches!(CUSTOM_CULL_MODE, Some(wgpu::Face::Back))
    && matches!(CUSTOM_FRONT_FACE, wgpu::FrontFace::Ccw)) as u32;

/// Whether the camera passes cull the triangles of custom meshes (#235).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TriangleCulling {
    /// Every custom draw reads its own index buffer (the default).
    #[default]
    Off,
    /// Eligible custom draws read their culled copy (see the module docs).
    On,
}

/// Host mirror of the kernel's `CullParams` (one dispatch record).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct CullParams {
    /// First source index of the draw's level.
    pub(crate) first_index: u32,
    /// Triangles of the level.
    pub(crate) triangles: u32,
    /// First output index.
    pub(crate) output: u32,
    /// The draw's `PerObject` slot.
    pub(crate) slot: u32,
    /// Vertex row width in words.
    pub(crate) stride: u32,
    /// The level's base vertex (bit pattern of a non-negative `i32`).
    pub(crate) base_vertex: u32,
    /// Target width in pixels.
    pub(crate) width: u32,
    /// Target height in pixels.
    pub(crate) height: u32,
    /// `1` tests pixel centres (single-sample target), `0` skips the test.
    pub(crate) subpixel: u32,
    /// `1` drops back faces ([`CUSTOM_CULL_MODE`]), `0` keeps them.
    pub(crate) backface: u32,
    /// `[reverse_z, 0]`: `reverse_z` is `1` when the scene camera uses
    /// reverse-Z (near is `w − z`); the second word pads the record to
    /// 48 bytes.
    pub(crate) pad: [u32; PAD_WORDS],
}

/// The target a frame's triangles were culled for: its size and sample
/// count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CullTarget {
    /// Width and height in pixels.
    pub(crate) size: (u32, u32),
    /// Samples per pixel.
    pub(crate) samples: u32,
}

impl CullTarget {
    /// The size and sample count of `texture`.
    pub(crate) fn of(texture: &wgpu::Texture) -> Self {
        Self {
            size: (texture.width(), texture.height()),
            samples: texture.sample_count(),
        }
    }
}

/// One culled draw: the slot and index range it was culled for, and the
/// first index of its copy in the frame's buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CulledDraw {
    /// The draw's `PerObject` slot.
    pub(crate) slot: u32,
    /// The source index range (the draw's level).
    pub(crate) indices: Range<u32>,
    /// First index of the copy.
    pub(crate) first: u32,
}

/// One planned dispatch: its record and the draw's buffers.
pub(crate) struct CullJob<'a> {
    /// The dispatch record.
    pub(crate) params: CullParams,
    /// The draw's vertex rows.
    pub(crate) vertices: &'a wgpu::Buffer,
    /// The draw's source indices.
    pub(crate) indices: &'a wgpu::Buffer,
}

/// The culled copies of one frame.
#[derive(Debug)]
pub(crate) struct CulledFrame {
    /// Every copy, back to back (`STORAGE | INDEX`).
    buffer: wgpu::Buffer,
    /// The camera they were culled under.
    view_proj: Mat4,
    /// The target they were culled for.
    target: CullTarget,
    /// One entry per custom draw of the pre-pass, in order; `None` for a
    /// draw that was not culled.
    draws: Vec<Option<CulledDraw>>,
    /// Draws the passes recorded from the copies (the device gate checks
    /// that the copies are drawn, not only made).
    #[cfg(any(test, feature = "test-util"))]
    drawn: AtomicU32,
}

/// The renderer's triangle-culling state: the switch, the GPU side (built
/// on first use, dropped when switched off), and the current frame's
/// copies.
#[derive(Default)]
pub(crate) struct TriangleCull {
    /// The switch.
    mode: TriangleCulling,
    /// Pipeline, buffers and bind groups, built on first use.
    gpu: Option<gpu::TriangleCullGpu>,
    /// The current frame's copies.
    frame: Option<SharedFrame<CulledFrame>>,
}

/// What one frame's culling depends on besides the draws: the camera, the
/// target, and the storage binding limit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FrameInputs {
    /// The frame's (jittered) view-projection.
    pub(crate) view_proj: Mat4,
    /// The target the colour passes render into.
    pub(crate) target: CullTarget,
    /// `max_storage_buffer_binding_size` of the device.
    pub(crate) max_bytes: u64,
    /// Scene camera uses reverse-Z (`1` reverse, `0` standard).
    pub(crate) reverse_z: u32,
}

impl TriangleCull {
    /// A frame with nothing to cull: drops the cached mesh groups (their
    /// meshes are gone or no longer culled). Always `None`.
    fn idle<T>(&mut self) -> Option<T> {
        self.gpu.iter_mut().for_each(gpu::TriangleCullGpu::sweep);
        None
    }

    /// Plans `customs` and records their dispatches into `encoder`;
    /// `None` while switched off or with no eligible draw (which also
    /// drops the cached mesh groups).
    fn cull(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        frame_buffers: (&wgpu::Buffer, &wgpu::Buffer),
        customs: &[CustomGbufferDraw<'_>],
        inputs: FrameInputs,
    ) -> Option<SharedFrame<CulledFrame>> {
        Some(self.mode).filter(|mode| *mode == TriangleCulling::On)?;
        let (jobs, draws, words) =
            plan_frame(customs, inputs.target, inputs.max_bytes, inputs.reverse_z);
        let jobs = Some(jobs)
            .filter(|jobs| !jobs.is_empty())
            .or_else(|| self.idle())?;
        let gpu = self
            .gpu
            .get_or_insert_with(|| gpu::TriangleCullGpu::new(device));
        let buffer = gpu.record((device, encoder), frame_buffers, &jobs, words)?;
        Some(SharedFrame::new(CulledFrame {
            buffer,
            view_proj: inputs.view_proj,
            target: inputs.target,
            draws,
            #[cfg(any(test, feature = "test-util"))]
            drawn: AtomicU32::new(0),
        }))
    }
}

/// The dispatch record of `custom` drawing `level`, with its copy at output
/// index `output`, or `None` when the draw is not culled (see the module
/// docs); `max_bytes` is the storage binding limit.
pub(crate) fn plan_draw<'a>(
    (custom, level): (&CustomGbufferDraw<'a>, LodLevel),
    target: CullTarget,
    output: u32,
    max_bytes: u64,
    reverse_z: u32,
) -> Option<CullJob<'a>> {
    let triangles = level.index_count / TRIANGLE_INDICES;
    let storage = wgpu::BufferUsages::STORAGE;
    let mesh = custom.mesh;
    let end_bytes = (u64::from(output) + u64::from(level.index_count)) * INDEX_BYTES;
    let eligible = matches!(custom.draw, SkinnedDraw::Cpu)
        && (MIN_CULLED_TRIANGLES..=WORKGROUP * MAX_GROUPS).contains(&triangles)
        && level.base_vertex >= 0
        && mesh.vertex_buffer.usage().contains(storage)
        && mesh.index_buffer.usage().contains(storage)
        && mesh.vertex_buffer.size() <= max_bytes
        && mesh.index_buffer.size() <= max_bytes
        && end_bytes <= max_bytes;
    let params = CullParams {
        first_index: level.first_index,
        triangles,
        output,
        slot: custom.instance_slot,
        stride: VERTEX_WORDS,
        base_vertex: level.base_vertex.unsigned_abs(),
        width: target.size.0,
        height: target.size.1,
        subpixel: u32::from(target.samples == 1),
        backface: BACKFACE,
        pad: [reverse_z, 0],
    };
    eligible.then_some(CullJob {
        params,
        vertices: &mesh.vertex_buffer,
        indices: &mesh.index_buffer,
    })
}

/// Plans every custom draw of the pre-pass: the dispatches, one
/// [`CulledDraw`] entry per draw, and the indices of the copies.
pub(crate) fn plan_frame<'a>(
    customs: &[CustomGbufferDraw<'a>],
    target: CullTarget,
    max_bytes: u64,
    reverse_z: u32,
) -> (Vec<CullJob<'a>>, Vec<Option<CulledDraw>>, u32) {
    let mut jobs = Vec::new();
    let mut output = 0;
    let draws = customs
        .iter()
        .map(|custom| {
            let level = custom.color_level();
            let job = plan_draw((custom, level), target, output, max_bytes, reverse_z)?;
            let first = output;
            output += job.params.triangles * TRIANGLE_INDICES;
            jobs.push(job);
            Some(CulledDraw {
                slot: custom.instance_slot,
                indices: level.indices(),
                first,
            })
        })
        .collect();
    (jobs, draws, output)
}

/// Binds the index buffer custom draw `index` of the pass reads and returns
/// the index range to draw: its culled copy when `frame` holds one for
/// this draw's slot and level, its own buffer and level otherwise.
pub(crate) fn bind_custom_indices(
    frame: Option<&CulledFrame>,
    rpass: &mut wgpu::RenderPass<'_>,
    (index, custom): (usize, &CustomGbufferDraw<'_>),
) -> Range<u32> {
    let indices = custom.color_level().indices();
    let culled = frame.and_then(|frame| {
        let draw = frame.draws.get(index)?.as_ref()?;
        let matches = draw.slot == custom.instance_slot && draw.indices == indices;
        matches.then(|| {
            #[cfg(any(test, feature = "test-util"))]
            frame.drawn.fetch_add(1, Ordering::Relaxed);
            (&frame.buffer, draw.first..draw.first + indices.len() as u32)
        })
    });
    let (buffer, range) = culled.unwrap_or((&custom.mesh.index_buffer, indices));
    rpass.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
    range
}

/// Attach motion history of one frame: the `(previous, current)` model pairs
/// to rotate, the slots to publish, and the entity map the next frame
/// resolves against.
#[derive(Debug, Default)]
struct AttachHistory {
    /// Per attached object, its slot last frame and this frame.
    pairs: Vec<(u32, u32)>,
    /// Slots whose solved model becomes next frame's history.
    slots: Vec<u32>,
    /// Entity → slot of every attached object published this frame.
    published: std::collections::HashMap<ornis_core::Entity, u32>,
}

/// Collects the attach motion history of `draws` against the slots the frame
/// staged and the ones it published last frame.
///
/// A target that did not stage has no record this frame and stays out; a
/// first-seen one publishes without a pair (its motion is invalid, see
/// [`crate::ik::AttachStage`]).
fn collect_attach_history(
    draws: &[&crate::ik::IkDraw],
    staged: &std::collections::HashMap<ornis_core::Entity, u32>,
    previous: &std::collections::HashMap<ornis_core::Entity, u32>,
) -> AttachHistory {
    let mut history = AttachHistory::default();
    for ik in draws {
        for target in &ik.attach_targets {
            let Some(&to) = staged.get(target) else {
                continue;
            };
            history.slots.push(to);
            history.published.insert(*target, to);
            if let Some(&from) = previous.get(target) {
                history.pairs.push((from, to));
            }
        }
    }
    history
}

/// Copies every solved palette slot of `draws` into the palette history:
/// next frame's previous palette.
fn publish_palette_history(
    encoder: &mut wgpu::CommandEncoder,
    draws: &[&crate::ik::IkDraw],
    palette: &wgpu::Buffer,
    history: &wgpu::Buffer,
) {
    let slot_bytes = u64::from(PALETTE_BYTE_SIZE as u32);
    for ik in draws {
        for slot in &ik.palette_slots {
            encoder.copy_buffer_to_buffer(
                palette,
                u64::from(*slot) * slot_bytes,
                history,
                u64::from(*slot) * slot_bytes,
                slot_bytes,
            );
        }
    }
}

/// Which frame a custom pre-pass belongs to: the window frame owns the shared
/// motion history, texture-camera passes only read it.
///
/// Camera passes draw a filtered subset of the frame's draws in their own
/// dense order; publishing from them would replace the entity-keyed attach
/// maps with that subset and rotate the slot history to an order the window
/// frame never built. They therefore reproject from the window frame's
/// history and leave publication to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrepassRole {
    /// The window (main) frame: reads and publishes the motion history.
    Main,
    /// A texture-camera pass: reads the motion history, never publishes it.
    Camera,
}

impl Renderer3D {
    /// Opt-in triangle culling of custom meshes in the camera passes (see
    /// the module docs); default [`TriangleCulling::Off`]. Switching drops
    /// the current frame's copies; switching off also frees the kernel's
    /// pipeline, buffers and bind groups.
    // qual:api — host-facing triangle-cull switch (#235); in-tree callers are
    // the parity gate and the frame A/B.
    pub fn set_triangle_culling(&self, mode: TriangleCulling) {
        let mut state = self.triangle_cull_state();
        state.mode = mode;
        state.frame = None;
        if mode == TriangleCulling::Off {
            state.gpu = None;
        }
    }

    /// The mode set by [`set_triangle_culling`](Self::set_triangle_culling).
    // qual:api — host-facing getter of the switch above.
    pub fn triangle_culling(&self) -> TriangleCulling {
        self.triangle_cull_state().mode
    }

    /// The triangle-culling state, recovered from a poisoned lock.
    fn triangle_cull_state(&self) -> std::sync::MutexGuard<'_, TriangleCull> {
        self.triangle_cull
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Drops the copies culled under the previous camera or from the
    /// previous instance records.
    pub(crate) fn rewind_triangle_cull(&self) {
        self.triangle_cull_state().frame = None;
    }

    /// Records the per-frame compute pre-passes of the custom draws: the
    /// morph pass (`render_morph_prepass`), the IK pass
    /// (`render_ik_prepass`, issue #381), then the triangle culling of #235
    /// when it is on.
    ///
    /// Call **after the camera and instance uploads and before any pass
    /// that draws custom geometry**, with the custom draws the passes will
    /// draw, in the same order. Everything it writes is ordered in
    /// `encoder` (no queue writes), so a repeated call before the submit
    /// still records correct dispatches: each call replaces the copies the
    /// passes recorded after it draw.
    pub fn render_custom_prepasses(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        self.render_custom_prepasses_with(device, encoder, customs, PrepassRole::Main);
    }

    /// [`Self::render_custom_prepasses`] with the frame role: a camera pass
    /// records the same compute pre-passes but never publishes the shared
    /// motion history (see [`PrepassRole`]).
    pub(crate) fn render_custom_prepasses_with(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
        role: PrepassRole,
    ) {
        self.render_morph_prepass(device, encoder, customs);
        self.render_sample_prepass(device, encoder, customs);
        self.render_ik_prepass(device, encoder, customs, role);
        self.record_triangle_cull(device, encoder, customs);
    }

    /// The frame's unique IK draws: one per shared solve record. Every mesh
    /// of a root references the same draw, so the solve runs once. Sorted by
    /// pointer, deduped.
    fn ik_draws<'a>(customs: &[CustomGbufferDraw<'a>]) -> Vec<&'a crate::ik::IkDraw> {
        let mut draws: Vec<&crate::ik::IkDraw> = customs
            .iter()
            .filter(|custom| matches!(custom.draw, SkinnedDraw::Gpu(_)))
            .filter_map(|custom| custom.ik)
            .collect();
        draws.sort_unstable_by_key(|ik| *ik as *const crate::ik::IkDraw);
        draws.dedup_by_key(|ik| *ik as *const crate::ik::IkDraw);
        draws
    }

    /// Stages the packed sample scene for this frame.
    pub fn stage_sample_scene(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &ornis_animation::SampleScene,
    ) {
        let buffers = self.sample_compute.upload(device, queue, scene);
        *self
            .sample_buffers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = buffers;
    }

    /// Records the clip sample pass and copies its locals into each IK
    /// root that opted into GPU sample.
    fn render_sample_prepass(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let Some(buffers) = self.staged_sample_buffers() else {
            return;
        };
        self.sample_compute.record(device, encoder, &buffers);
        self.copy_sample_locals(encoder, customs, &buffers);
    }

    /// Staged sample buffers for this frame, if the pass admitted any root.
    fn staged_sample_buffers(&self) -> Option<crate::sample::SampleBuffers> {
        self.sample_buffers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Copies each admitted root's GPU locals into the matching IK draw.
    fn copy_sample_locals(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
        buffers: &crate::sample::SampleBuffers,
    ) {
        let draws = Self::ik_draws(customs);
        for slice in &buffers.slices {
            Self::copy_one_sample_slice(encoder, &draws, buffers, slice);
        }
    }

    /// Copies one root's locals when its IK draw reads the GPU sample.
    fn copy_one_sample_slice(
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&crate::ik::IkDraw],
        buffers: &crate::sample::SampleBuffers,
        slice: &ornis_animation::SampleRootSlice,
    ) {
        let Some(draw) = draws
            .iter()
            .find(|draw| draw.sample_from_gpu && draw.root == slice.root)
        else {
            return;
        };
        encoder.copy_buffer_to_buffer(
            &buffers.locals,
            u64::from(slice.joint_offset) * LOCAL_BYTES,
            draw.buffers.locals(),
            0,
            u64::from(slice.joints) * LOCAL_BYTES,
        );
    }

    /// Records every entry's IK compute pre-pass into `encoder` (issue
    /// #381): the pass writes each GPU-IK entry's palette slot and patches
    /// the attached objects' per-object records (or their target palettes),
    /// so it must be ordered before the shadow and g-buffer passes that bind
    /// them.
    ///
    /// An entry without an [`IkDraw`](crate::ik::IkDraw) records no solve and
    /// no attach dispatch, but the per-object history still rotates: the
    /// history pass covers every staged slot, not only the attached ones. The
    /// motion history is read here by every role (palette and attach previous
    /// models in); only the window frame publishes the solved models out
    /// ([`PrepassRole`]), so a camera pass never rotates the shared history
    /// early and the publish assumes the window frame's single call. The
    /// shipped schedule is one window `RenderFrame3D::render` per frame; a
    /// second main call in the same frame would rotate the history twice.
    fn render_ik_prepass(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
        role: PrepassRole,
    ) {
        // Host bookkeeping before any buffer lock: `publish_history_alignment`
        // takes the record cache, which an upload holds while it grows and
        // writes the history buffers; taking it after any of them would invert
        // that order. It needs only the slot count, and the next upload cannot
        // observe the snapshot before this frame's commands are submitted (the
        // frame state is serialized).
        match role {
            PrepassRole::Main => self.publish_history_alignment(
                self.history_slots
                    .load(std::sync::atomic::Ordering::Relaxed),
            ),
            // A camera pass never publishes: it only reads the shared history.
            PrepassRole::Camera => {}
        }
        let palette = read_lock(&self.palette_buffer);
        let per_object = read_lock(&self.per_object_buffer);
        let draws = Self::ik_draws(customs);
        self.record_previous_history(device, encoder, &draws, &per_object);
        // Solve every root: the pass also writes the node globals and the
        // attach records of objects attached to solved nodes. A root whose
        // ragdoll chain runs on the device first copies its pose GPU→GPU
        // into the side-data region, so the solve blends it without a CPU
        // round-trip.
        for ik in &draws {
            ik.record_ragdoll_source(encoder);
            self.ik_compute
                .record(device, encoder, ik, &palette, &per_object);
        }
        // Compose the skinned attached objects' node deltas into their
        // palettes, after every solve (the target palette's root may be any
        // record of the dispatch). The normal matrix follows the patched skin.
        for ik in &draws {
            self.ik_compute
                .record_attach(device, encoder, ik, &palette, &per_object);
        }
        self.record_solved_history(device, encoder, &draws, &palette, &per_object, role);
    }

    /// Pass 1: every history read, before any solve writes.
    ///
    /// Copies each IK draw's palette history, the attach model and palette
    /// history of the attached objects, and the per-object model history of
    /// every slot into the buffers the passes reproject from.
    fn record_previous_history(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&crate::ik::IkDraw],
        per_object: &wgpu::Buffer,
    ) {
        let previous = read_lock(&self.previous_palette_buffer);
        let history = read_lock(&self.palette_history);
        let attach_history = read_lock(&self.attach_model_history);
        let history_source = read_lock(&self.history_source);
        let history_slots = self
            .history_slots
            .load(std::sync::atomic::Ordering::Relaxed);
        let previous_attach = read_lock(&self.previous_attach_slots);
        let previous_attach_palette = read_lock(&self.previous_attach_palette_slots);
        let staged_attach = read_lock(&self.staged_attach_slots);
        let slot_bytes = u64::from(PALETTE_BYTE_SIZE as u32);
        // Attached objects of the frame: the slot pairs whose model history
        // rotates (previous, current) and the slots to publish. Slots are
        // unique per entity, so one pass each keeps the copies independent of
        // the draw order.
        let attach = collect_attach_history(draws, &staged_attach, &previous_attach);
        // Skinned attached objects draw through a palette the attach pass
        // patches after the solve: the CPU previous palette cannot know the
        // delta, so the GPU palette history supplies it, keyed by entity
        // because palette slots reorder between frames (#563).
        let attach_palette_pairs: Vec<(u32, u32)> = draws
            .iter()
            .flat_map(|ik| &ik.attach_palette_slots)
            .filter_map(|(entity, to)| previous_attach_palette.get(entity).map(|from| (*from, *to)))
            .collect();
        for ik in draws {
            for (from, to) in &ik.history {
                encoder.copy_buffer_to_buffer(
                    &history,
                    u64::from(*from) * slot_bytes,
                    &previous,
                    u64::from(*to) * slot_bytes,
                    slot_bytes,
                );
            }
        }
        // Per-object model history for every slot: the previous model comes
        // from the GPU copy, not the CPU reference. The source's order flag
        // skips the copy on a frame whose dense order changed (slot `i` may
        // hold another entity); the publish below re-aligns it. Runs before
        // the entity-keyed attach copies, which stay authoritative for their
        // slots.
        self.ik_compute.record_history_previous(
            device,
            encoder,
            &history_source,
            per_object,
            &attach_history,
            history_slots,
        );
        // Attached objects: their previous model comes from the GPU attach
        // history too (the per-object record is patched in place below, so
        // the host never holds the drawn matrix).
        crate::ik::copy_attach_previous_models(encoder, per_object, &attach_history, &attach.pairs);
        // Same for the palette of a skinned attached object: the attach pass
        // patches it below, so last frame's patched bytes are the only
        // correct reprojection source.
        crate::ik::copy_attach_previous_palettes(
            encoder,
            &history,
            &previous,
            &attach_palette_pairs,
        );
    }

    /// Pass 4: publishes this frame's final palettes and models (attachment
    /// deltas included) as next frame's history, and keeps only the slots
    /// this frame published for the next lookup.
    ///
    /// Only the window frame publishes ([`PrepassRole`]): a camera pass draws
    /// a filtered subset in its own dense order, so publishing there would
    /// drop the unseen entities' map entries and rotate the slot history away
    /// from the order the window frame maps against.
    // qual:allow(srp, max_parameters=6) reason: "the device, the encoder, the draws, the two bound buffers and the frame role: one publish's whole input"
    fn record_solved_history(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draws: &[&crate::ik::IkDraw],
        palette: &wgpu::Buffer,
        per_object: &wgpu::Buffer,
        role: PrepassRole,
    ) {
        if role != PrepassRole::Main {
            return;
        }
        let history_slots = self
            .history_slots
            .load(std::sync::atomic::Ordering::Relaxed);
        let history = read_lock(&self.palette_history);
        let attach_history = read_lock(&self.attach_model_history);
        let history_source = read_lock(&self.history_source);
        let previous_attach = read_lock(&self.previous_attach_slots);
        let staged_attach = read_lock(&self.staged_attach_slots);
        // The palettes the solve wrote (and the attach pass patched) become
        // next frame's previous palette.
        publish_palette_history(encoder, draws, palette, &history);
        let attach = collect_attach_history(draws, &staged_attach, &previous_attach);
        crate::ik::publish_attach_models(encoder, per_object, &attach_history, &attach.slots);
        let attach_palette_slots: Vec<u32> = draws
            .iter()
            .flat_map(|ik| &ik.attach_palette_slots)
            .map(|(_, slot)| *slot)
            .collect();
        let published_attach_palettes: std::collections::HashMap<ornis_core::Entity, u32> = draws
            .iter()
            .flat_map(|ik| &ik.attach_palette_slots)
            .copied()
            .collect();
        crate::ik::publish_attach_palettes(encoder, palette, &history, &attach_palette_slots);
        // The solved models (attach patch included) are next frame's history.
        self.ik_compute.record_history_publish(
            device,
            encoder,
            &history_source,
            per_object,
            &attach_history,
            history_slots,
        );
        // Only the slots this frame published are next frame's history: an
        // attached object that did not draw must not reproject from a matrix
        // that was never written.
        drop(previous_attach);
        drop(staged_attach);
        *write_lock(&self.previous_attach_slots) = attach.published;
        *write_lock(&self.previous_attach_palette_slots) = published_attach_palettes;
    }

    /// Records the just-published dense order as the mapping base of the next
    /// upload, pinned to a fresh publication generation: a growth (or a second
    /// upload before a render) bumps the generation without publishing and
    /// thereby invalidates the snapshot.
    ///
    /// A frame whose dense order equals the published one (the common case)
    /// keeps the snapshot: the entity list and its inverse lookup are not
    /// rebuilt, only the generation moves. A reorder rebuilds both from the
    /// record cache.
    ///
    /// Lock order: `record_cache` (read) before `published_history` (write),
    /// the same order every upload takes them (`record_cache` write, then the
    /// history source, then this snapshot). The window IK pre-pass calls it
    /// before it takes any buffer lock, so no path waits for the record cache
    /// while holding one.
    fn publish_history_alignment(&self, slots: u32) {
        let cache = read_lock(&self.record_cache);
        let entities = &cache.entities()[..(slots as usize).min(cache.entities().len())];
        let mut alignment = write_lock(&self.published_history);
        alignment.generation = self
            .history_generation
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            + 1;
        if alignment.entities.as_slice() == entities {
            return;
        }
        alignment.entities.clear();
        alignment.entities.extend_from_slice(entities);
        alignment.index.clear();
        alignment.index.extend(
            entities
                .iter()
                .enumerate()
                .map(|(index, entity)| (*entity, index as u32)),
        );
    }

    /// Test seam of the window frame's host bookkeeping: marks the current
    /// staged order as published, as [`Self::record_solved_history`] does for
    /// a window frame.
    #[cfg(test)]
    pub(crate) fn publish_history_for_test(&self) {
        self.publish_history_alignment(
            self.history_slots
                .load(std::sync::atomic::Ordering::Relaxed),
        );
    }

    /// Test seam: the published alignment's generation and entity list, plus
    /// the live generation counter, so a camera pass or a redundant
    /// publication can be checked against it.
    #[cfg(test)]
    pub(crate) fn published_history_for_test(&self) -> (u32, u32, Vec<ornis_core::Entity>) {
        let alignment = read_lock(&self.published_history);
        (
            alignment.generation,
            self.history_generation
                .load(std::sync::atomic::Ordering::Relaxed),
            alignment.entities.clone(),
        )
    }

    /// Test seam: the GPU palette history buffer, for a content check that a
    /// camera pass left it alone.
    #[cfg(test)]
    pub(crate) fn palette_history_for_test(&self) -> wgpu::Buffer {
        read_lock(&self.palette_history).clone()
    }

    /// Test seam: seeds the attach history maps a window frame would have
    /// published, so a camera pass can be checked for leaving them alone.
    #[cfg(test)]
    pub(crate) fn seed_attach_history_for_test(
        &self,
        entity: ornis_core::Entity,
        model_slot: u32,
        palette_slot: u32,
    ) {
        write_lock(&self.previous_attach_slots).insert(entity, model_slot);
        write_lock(&self.previous_attach_palette_slots).insert(entity, palette_slot);
    }

    /// Test seam: the attach history entries of `entity` (model slot,
    /// palette slot).
    #[cfg(test)]
    pub(crate) fn attach_history_for_test(
        &self,
        entity: ornis_core::Entity,
    ) -> (Option<u32>, Option<u32>) {
        (
            read_lock(&self.previous_attach_slots).get(&entity).copied(),
            read_lock(&self.previous_attach_palette_slots)
                .get(&entity)
                .copied(),
        )
    }

    /// Plans and records this frame's culling dispatches and keeps the
    /// copies for the camera passes (see the module docs); drops the
    /// previous copies either way.
    fn record_triangle_cull(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        let objects = read_lock(&self.per_object_buffer).clone();
        let frame = FrameInputs {
            view_proj: Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj),
            target: CullTarget {
                size: (self.width, self.height),
                samples: self.sample_count,
            },
            max_bytes: device.limits().max_storage_buffer_binding_size,
            reverse_z: u32::from(self.large_world.depth.is_reverse()),
        };
        let mut state = self.triangle_cull_state();
        state.frame = state.cull(
            (device, encoder),
            (&self.camera_buffer, &objects),
            customs,
            frame,
        );
    }

    /// This frame's culled copies, when they were culled under the current
    /// camera for a target of `texture`'s size and sample count.
    pub(crate) fn culled_frame(&self, texture: &wgpu::Texture) -> Option<SharedFrame<CulledFrame>> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let target = CullTarget::of(texture);
        self.triangle_cull_state()
            .frame
            .clone()
            .filter(|frame| frame.view_proj == view_proj && frame.target == target)
    }
}
