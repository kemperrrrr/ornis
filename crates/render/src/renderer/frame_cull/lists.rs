//! Persistent GPU slot lists of the frame culler (#337): per-view lists
//! packed back to back into one storage buffer per consumer (the
//! g-buffer's camera list, the depth pre-pass's caster lists), refilled
//! through the queue and bound once as the group-1 `visible_indices` of the
//! g-buffer's indirect vertex entry, which reads
//! `visible_indices[instance_index]`. Each view draws the instance range
//! `first..first + count` of its list: direct draws carry
//! `first_instance` into `instance_index` on every backend, so neither the
//! shader nor the matrices change.

use std::ops::Range;

use glam::Mat4;

use super::FrameCull;
use crate::lod::MAX_LOD_LEVELS;
use crate::mesh::Mesh;

/// Bytes per packed slot index.
const INDEX_BYTES: usize = std::mem::size_of::<u32>();

/// One view's slot list, bound for the indirect vertex entry.
#[derive(Debug, Clone)]
pub(crate) struct ListedBatch {
    /// Group-1 binding of the consumer's list buffer; `None` when the list
    /// is empty.
    pub(crate) indices: Option<wgpu::BindGroup>,
    /// Word of the list buffer the list starts at.
    pub(crate) first: u32,
    /// Listed slots.
    pub(crate) count: u32,
    /// Slots per mesh level when the list is ordered by level (the camera
    /// list #126, a caster list #373): the first `levels[0]` slots draw
    /// level 0, the next `levels[1]` level 1, and so on. `None` draws the
    /// full mesh.
    pub(crate) levels: Option<[u32; MAX_LOD_LEVELS]>,
}

impl ListedBatch {
    /// Instance range of the listed draw: `instance_index` walks the list's
    /// words of the bound buffer.
    pub(crate) const fn instances(&self) -> Range<u32> {
        self.first..self.first + self.count
    }

    /// Records the listed draw of `mesh` with its pipeline and bindings in
    /// place: one draw of the full mesh over the list, or one draw per
    /// non-empty level over that level's index range and run of the list
    /// (#126).
    pub(crate) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>, mesh: &Mesh) {
        let Some(levels) = self.levels.filter(|_| !mesh.lods.is_empty()) else {
            rpass.draw_indexed(0..mesh.num_indices, 0, self.instances());
            return;
        };
        let mut first = self.first;
        for (level, count) in levels.into_iter().enumerate() {
            if count > 0 {
                let lod = mesh.lod(level);
                rpass.draw_indexed(lod.indices(), lod.base_vertex, first..first + count);
            }
            first += count;
        }
    }
}

/// The grow-only storage buffer of packed slot lists and its group-1
/// binding.
#[derive(Debug)]
struct ListBuffer {
    /// `STORAGE | COPY_DST` words, filled through the queue.
    buffer: wgpu::Buffer,
    /// Group-1 binding of the whole buffer.
    bind_group: wgpu::BindGroup,
    /// Capacity in slot indices.
    words: usize,
}

impl ListBuffer {
    /// A buffer for at least `words` indices (the next power of two, capped
    /// by the device's storage binding limit), bound against `layout`.
    fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, words: usize) -> Self {
        let max_words = device.limits().max_storage_buffer_binding_size as usize / INDEX_BYTES;
        let words = words.next_power_of_two().min(max_words).max(words);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame cull lists"),
            size: (words * INDEX_BYTES) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame cull list bind group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self {
            buffer,
            bind_group,
            words,
        }
    }
}

/// Persistent list buffer of the frame culler (#337, review R5).
///
/// Every draw that lists appends its packed lists at a cursor through
/// `queue.write_buffer`; each instance upload and each camera upload
/// rewinds the cursor. The lists of every recording between two rewinds
/// therefore occupy disjoint words: the writes land at the next submit,
/// like the camera uniform and the per-object records they pair with. A
/// recording that does not fit moves to a new buffer sized for everything
/// listed since the rewind (earlier recordings keep the old buffer alive
/// through their bind group), so after the first frame the capacity
/// settles and a steady frame creates no GPU resource.
#[derive(Debug, Default)]
pub(crate) struct ListBuffers {
    /// Queue of the latest instance upload (lists only exist after one).
    pub(super) queue: Option<wgpu::Queue>,
    /// The current buffer.
    buffer: Option<ListBuffer>,
    /// First free word of [`Self::buffer`] since the latest upload.
    cursor: usize,
    /// Packing scratch reused by every draw.
    pub(super) packed: Vec<u32>,
    /// The camera list listed since the rewind, with the camera matrix and
    /// the instance count it was listed for: the forward pass draws the
    /// g-buffer's list again (#233).
    camera: Option<(Mat4, u32, ListedBatch)>,
}

impl ListBuffers {
    /// Remembers the queue of an instance upload and rewinds the cursor.
    pub(crate) fn adopt_queue(&mut self, queue: &wgpu::Queue) {
        self.queue = Some(queue.clone());
        self.rewind();
    }

    /// Rewinds the cursor (a new frame's camera was uploaded); the kept
    /// camera list goes with the words it points at.
    pub(crate) fn rewind(&mut self) {
        self.cursor = 0;
        self.camera = None;
    }

    /// Drops the buffer (its binding targets a replaced layout).
    pub(crate) fn forget(&mut self) {
        self.buffer = None;
        self.rewind();
    }

    /// Keeps `listed` as the camera list of `view_proj` over
    /// `instance_count` slots until the next rewind.
    pub(super) fn keep_camera(
        &mut self,
        view_proj: Mat4,
        instance_count: u32,
        listed: &ListedBatch,
    ) {
        self.camera = Some((view_proj, instance_count, listed.clone()));
    }

    /// Forgets the kept camera list (the thresholds or the mode changed).
    pub(super) fn forget_camera(&mut self) {
        self.camera = None;
    }

    /// The kept camera list of `view_proj` over `instance_count` slots.
    pub(super) fn camera(&self, view_proj: &Mat4, instance_count: u32) -> Option<ListedBatch> {
        self.camera
            .as_ref()
            .filter(|(listed_vp, count, _)| listed_vp == view_proj && *count == instance_count)
            .map(|(_, _, listed)| listed.clone())
    }

    /// Appends `packed` (moving to a new buffer when it does not fit) and
    /// returns the binding and the word it starts at; `None` without a
    /// queue or for no words.
    fn append(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        packed: &[u32],
    ) -> Option<(wgpu::BindGroup, u32)> {
        let queue = self.queue.as_ref().filter(|_| !packed.is_empty())?;
        let end = self.cursor + packed.len();
        if self.buffer.as_ref().is_none_or(|list| list.words < end) {
            self.buffer = Some(ListBuffer::new(device, layout, end));
            self.cursor = 0;
        }
        let list = self.buffer.as_ref()?;
        let first = self.cursor;
        let offset = (first * INDEX_BYTES) as u64;
        queue.write_buffer(&list.buffer, offset, bytemuck::cast_slice(packed));
        self.cursor = first + packed.len();
        Some((list.bind_group.clone(), first as u32))
    }
}

/// The views one [`pack_lists`] call lists: their view-projections (a
/// `None` view is skipped this frame and gets an empty list), the slot
/// limit, and whether they are the camera view, which alone gets the
/// distance and screen-size test (#233).
pub(super) type PackedViews<'a> = (&'a [Option<Mat4>], u32, bool);

/// One view's span of the packed lists: its first word, its slot count,
/// and its per-level split ([`ListedBatch::levels`]).
type ViewSpan = (u32, u32, Option<[u32; MAX_LOD_LEVELS]>);

/// Lists every view of `views` back to back into `packed`, returning each
/// view's [`ViewSpan`] within it.
fn pack_views(
    cull: &mut FrameCull,
    packed: &mut Vec<u32>,
    (vps, limit, camera): PackedViews<'_>,
) -> Vec<ViewSpan> {
    packed.clear();
    let mut list = Vec::new();
    vps.iter()
        .map(|view_proj| {
            list.clear();
            cull.lod.counts = None;
            if let Some(view_proj) = view_proj {
                cull.list_view((view_proj, camera), limit, &mut list);
            }
            let span = (packed.len() as u32, list.len() as u32, cull.lod.counts);
            packed.extend_from_slice(&list);
            span
        })
        .collect()
}

/// Lists every view of `views` (see [`PackedViews`]), appends the lists
/// to the list buffer, and binds them; `None` (draw all) without a queue.
pub(super) fn pack_lists(
    cull: &mut FrameCull,
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    views: PackedViews<'_>,
) -> Option<Vec<ListedBatch>> {
    cull.lists.queue.as_ref()?;
    let mut packed = std::mem::take(&mut cull.lists.packed);
    let spans = pack_views(cull, &mut packed, views);
    let bound = cull.lists.append(device, layout, &packed);
    cull.lists.packed = packed;
    let base = bound.as_ref().map_or(0, |&(_, first)| first);
    let lists = spans
        .into_iter()
        .map(|(start, count, levels)| ListedBatch {
            indices: bound
                .as_ref()
                .filter(|_| count > 0)
                .map(|(group, _)| group.clone()),
            first: base + start,
            count,
            levels,
        })
        .collect();
    Some(lists)
}
