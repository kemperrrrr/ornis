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
//! outside the frustum, back-facing, or (single-sample only) covering no
//! pixel centre — by a degenerate one. The g-buffer and forward passes then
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

mod gpu;
#[cfg(any(test, feature = "test-util"))]
mod reference;
#[cfg(feature = "test-util")]
mod snapshot;
#[cfg(test)]
mod tests;

use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use glam::Mat4;

#[cfg(feature = "test-util")]
pub use reference::triangle_cull_reference;
#[cfg(feature = "test-util")]
pub use snapshot::TriangleCullSnapshot;

use super::{CustomGbufferDraw, Renderer3D, SkinnedDraw, read_lock};
use crate::mesh::LodLevel;
use crate::morph::VERTEX_WORDS;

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
const PAD_WORDS: usize = 3;
/// Bytes of one index.
const INDEX_BYTES: u64 = std::mem::size_of::<u32>() as u64;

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
    /// Pads the record to 48 bytes.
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
    drawn: AtomicU32,
}

/// The renderer's triangle-culling state: the switch, the queue of the
/// latest instance upload, the GPU side (built on first use), and the
/// current frame's copies.
#[derive(Default)]
pub(crate) struct TriangleCull {
    /// The switch.
    mode: TriangleCulling,
    /// The queue of the latest instance upload (writes the dispatch
    /// records).
    queue: Option<wgpu::Queue>,
    /// Pipeline, buffers and bind groups, built on first use.
    gpu: Option<gpu::TriangleCullGpu>,
    /// The current frame's copies.
    frame: Option<Arc<CulledFrame>>,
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
}

impl TriangleCull {
    /// Plans `customs` and records their dispatches into `encoder`;
    /// `None` while switched off, before the first instance upload, or
    /// with no eligible draw.
    fn cull(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        frame_buffers: (&wgpu::Buffer, &wgpu::Buffer),
        customs: &[CustomGbufferDraw<'_>],
        inputs: FrameInputs,
    ) -> Option<Arc<CulledFrame>> {
        let mode = self.mode;
        let queue = self.queue.clone().filter(|_| mode == TriangleCulling::On)?;
        let (jobs, draws, words) = plan_frame(customs, inputs.target, inputs.max_bytes);
        let jobs = Some(jobs).filter(|jobs| !jobs.is_empty())?;
        let gpu = self
            .gpu
            .get_or_insert_with(|| gpu::TriangleCullGpu::new(device));
        let buffer = gpu.record((device, &queue, encoder), frame_buffers, &jobs, words);
        Some(Arc::new(CulledFrame {
            buffer,
            view_proj: inputs.view_proj,
            target: inputs.target,
            draws,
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
        pad: [0; PAD_WORDS],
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
) -> (Vec<CullJob<'a>>, Vec<Option<CulledDraw>>, u32) {
    let mut jobs = Vec::new();
    let mut output = 0;
    let draws = customs
        .iter()
        .map(|custom| {
            let level = custom.color_level();
            let job = plan_draw((custom, level), target, output, max_bytes)?;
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
            frame.drawn.fetch_add(1, Ordering::Relaxed);
            (&frame.buffer, draw.first..draw.first + indices.len() as u32)
        })
    });
    let (buffer, range) = culled.unwrap_or((&custom.mesh.index_buffer, indices));
    rpass.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
    range
}

impl Renderer3D {
    /// Opt-in triangle culling of custom meshes in the camera passes (see
    /// the module docs); default [`TriangleCulling::Off`]. Switching drops
    /// the current frame's copies.
    // qual:api — host-facing triangle-cull switch (#235); in-tree callers are
    // the parity gate and the frame A/B.
    pub fn set_triangle_culling(&self, mode: TriangleCulling) {
        let mut state = self.triangle_cull_state();
        state.mode = mode;
        state.frame = None;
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

    /// Keeps the queue of an instance upload (the dispatch records go
    /// through it) and drops the copies culled from the previous records.
    pub(crate) fn adopt_triangle_cull_queue(&self, queue: &wgpu::Queue) {
        let mut state = self.triangle_cull_state();
        state.queue = Some(queue.clone());
        state.frame = None;
    }

    /// Drops the copies culled under the previous camera.
    pub(crate) fn rewind_triangle_cull(&self) {
        self.triangle_cull_state().frame = None;
    }

    /// Records the per-frame compute pre-passes of the custom draws: the
    /// morph pass ([`render_morph_prepass`](Self::render_morph_prepass)),
    /// then the triangle culling of #235 when it is on.
    ///
    /// Call **once per frame, after the camera and instance uploads and
    /// before any pass that draws custom geometry**, with the custom draws
    /// the passes will draw, in the same order.
    pub fn render_custom_prepasses(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        self.render_morph_prepass(device, encoder, customs);
        self.record_triangle_cull(device, encoder, customs);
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
        };
        let mut state = self.triangle_cull_state();
        state.frame = None;
        state.frame = state.cull(
            (device, encoder),
            (&self.camera_buffer, &objects),
            customs,
            frame,
        );
    }

    /// This frame's culled copies, when they were culled under the current
    /// camera for a target of `texture`'s size and sample count.
    pub(crate) fn culled_frame(&self, texture: &wgpu::Texture) -> Option<Arc<CulledFrame>> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let target = CullTarget::of(texture);
        self.triangle_cull_state()
            .frame
            .clone()
            .filter(|frame| frame.view_proj == view_proj && frame.target == target)
    }
}
