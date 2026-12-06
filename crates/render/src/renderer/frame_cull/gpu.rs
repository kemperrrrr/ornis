//! GPU side of the frame culler: per-view slot lists packed into one
//! storage buffer, each bound at its own aligned offset as the group-1
//! `visible_indices` of the g-buffer's indirect vertex entry, which reads
//! `visible_indices[instance_index]`. Draws then cover `0..count` with no
//! first-instance offset and no shader or matrix change.

use std::num::NonZeroU64;
use std::sync::{MutexGuard, PoisonError};

use glam::Mat4;
use wgpu::util::DeviceExt;

use super::{FrameCull, FrameCullStats, FrameCulling, ordered_vps};
use crate::mesh::Mesh;
use crate::renderer::{CustomGbufferDraw, PerObjectGpu, Renderer3D, read_lock};

/// Largest object-space radius of a shared-batch mesh the unit instance
/// spheres bound; a tessellated unit sphere rounds a hair above `1`.
const UNIT_MESH_RADIUS: f32 = 1.000_1;

/// Bytes per packed slot index.
const INDEX_BYTES: usize = std::mem::size_of::<u32>();

/// Depth-only shadow pipelines on the indirect vertex entry: plain winding
/// for 2D layers and atlas tiles, mirrored winding for cube faces.
#[derive(Debug, Clone)]
pub(crate) struct ListedShadowPipelines {
    /// `front_face: Ccw` variant.
    plain: wgpu::RenderPipeline,
    /// `front_face: Cw` variant (cube faces mirror NDC y).
    mirrored: wgpu::RenderPipeline,
}

/// One view's slot list, bound for the indirect vertex entry.
#[derive(Debug)]
pub(crate) struct ListedBatch {
    /// Group-1 binding of the list; `None` when the list is empty.
    pub(crate) indices: Option<wgpu::BindGroup>,
    /// Listed slots: the draw covers instances `0..count`.
    pub(crate) count: u32,
}

/// Shadow views the depth pre-pass records this frame.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ShadowViewSet {
    /// 2D layers (`0` while the atlas is on).
    pub(crate) layers: usize,
    /// CSM cascades.
    pub(crate) cascades: usize,
    /// Point cube faces (`0` while the atlas is on).
    pub(crate) cube_faces: usize,
    /// Whether the atlas tiles draw.
    pub(crate) atlas: bool,
}

impl ShadowViewSet {
    /// Whether the pre-pass records no view at all.
    pub(crate) const fn is_empty(&self) -> bool {
        self.layers == 0 && self.cascades == 0 && self.cube_faces == 0 && !self.atlas
    }
}

/// Caster lists of one depth pre-pass, per view kind and index, plus the
/// listed pipelines that draw them.
#[derive(Debug)]
pub(crate) struct ShadowCasterLists {
    /// One list per 2D layer.
    layers: Vec<ListedBatch>,
    /// One list per cascade.
    cascades: Vec<ListedBatch>,
    /// One list per cube face, slot-major.
    cube_faces: Vec<ListedBatch>,
    /// One list per atlas draw.
    atlas: Vec<ListedBatch>,
    /// Pipelines for the listed draws.
    pipelines: ListedShadowPipelines,
}

/// One view of the depth pre-pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShadowView {
    /// 2D shadow layer.
    Layer(usize),
    /// CSM cascade.
    Cascade(usize),
    /// Point cube face, slot-major.
    CubeFace(usize),
    /// Atlas draw, with its winding (`true`: a mirrored cube face).
    Atlas(usize, bool),
}

impl ShadowView {
    /// Whether the view mirrors NDC y (cube faces flip the winding).
    pub(crate) const fn mirrored(self) -> bool {
        matches!(self, Self::CubeFace(_) | Self::Atlas(_, true))
    }
}

impl ShadowCasterLists {
    /// The list of `view`, when it was built.
    fn list(&self, view: ShadowView) -> Option<&ListedBatch> {
        match view {
            ShadowView::Layer(index) => self.layers.get(index),
            ShadowView::Cascade(index) => self.cascades.get(index),
            ShadowView::CubeFace(index) => self.cube_faces.get(index),
            ShadowView::Atlas(index, _) => self.atlas.get(index),
        }
    }

    /// Listed pipeline for the winding of a view.
    const fn pipeline(&self, mirrored: bool) -> &wgpu::RenderPipeline {
        match mirrored {
            true => &self.pipelines.mirrored,
            false => &self.pipelines.plain,
        }
    }
}

/// The shared batch of one depth pre-pass and its optional caster lists.
#[derive(Clone, Copy)]
pub(crate) struct ShadowDraw<'a> {
    /// Shared mesh of the batch.
    pub(crate) mesh: &'a Mesh,
    /// Custom entries, always drawn.
    pub(crate) customs: &'a [CustomGbufferDraw<'a>],
    /// Caster lists; `None` draws every slot into every view.
    pub(crate) lists: Option<&'a ShadowCasterLists>,
    /// Staged shared-batch slots.
    pub(crate) instance_count: u32,
}

impl<'a> ShadowDraw<'a> {
    /// The shared-batch draw of `view`.
    pub(crate) fn batch(&self, view: ShadowView) -> ShadowBatch<'a> {
        let listed = self.lists.and_then(|lists| {
            let list = lists.list(view)?;
            Some((list, lists.pipeline(view.mirrored())))
        });
        match listed {
            Some((list, pipeline)) => ShadowBatch::Listed { list, pipeline },
            None => ShadowBatch::All(self.instance_count),
        }
    }
}

/// The shared-batch draw of one view: every staged slot through the
/// classic pipeline, or a caster list through the listed one.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ShadowBatch<'a> {
    /// Slots `0..count`.
    All(u32),
    /// The listed slots.
    Listed {
        /// The view's caster list.
        list: &'a ListedBatch,
        /// Listed pipeline of the view's winding.
        pipeline: &'a wgpu::RenderPipeline,
    },
}

impl ShadowBatch<'_> {
    /// Records the draw into `pass` with group 0 `group` (nothing for an
    /// empty batch).
    pub(crate) fn record(
        self,
        pass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        classic: &wgpu::RenderPipeline,
        group: &wgpu::BindGroup,
    ) {
        let (pipeline, indices, count) = match self {
            Self::All(count) => (classic, None, count),
            Self::Listed { list, pipeline } => (pipeline, list.indices.as_ref(), list.count),
        };
        if count == 0 {
            return;
        }
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        if let Some(indices) = indices {
            pass.set_bind_group(1, indices, &[]);
        }
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.num_indices, 0, 0..count);
    }
}

/// Binds `count` slots at word `offset` of `buffer` as a group-1 list.
fn bind_list(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    span: (usize, usize),
) -> wgpu::BindGroup {
    let (offset, count) = span;
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("frame cull list bind group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: (offset * INDEX_BYTES) as u64,
                size: NonZeroU64::new((count * INDEX_BYTES) as u64),
            }),
        }],
    })
}

/// Lists every view of `vps` (slots below `limit`; a `None` view is
/// skipped this frame and gets an empty list), packs the lists into one
/// storage buffer at storage-offset-aligned words, and binds each.
fn pack_lists(
    cull: &mut FrameCull,
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    vps: &[Option<Mat4>],
    limit: u32,
) -> Vec<ListedBatch> {
    let align = device.limits().min_storage_buffer_offset_alignment as usize / INDEX_BYTES;
    let (mut packed, mut spans) = (Vec::new(), Vec::with_capacity(vps.len()));
    let mut list = Vec::new();
    for view_proj in vps {
        list.clear();
        if let Some(view_proj) = view_proj {
            cull.list_view(view_proj, limit, &mut list);
        }
        let offset = packed.len().next_multiple_of(align.max(1));
        packed.resize(offset, 0_u32);
        packed.extend_from_slice(&list);
        spans.push((offset, list.len()));
    }
    let buffer = (!packed.is_empty()).then(|| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame cull lists"),
            contents: bytemuck::cast_slice(&packed),
            usage: wgpu::BufferUsages::STORAGE,
        })
    });
    spans
        .into_iter()
        .map(|span| ListedBatch {
            indices: buffer
                .as_ref()
                .filter(|_| span.1 > 0)
                .map(|buffer| bind_list(device, layout, buffer, span)),
            count: span.1 as u32,
        })
        .collect()
}

impl Renderer3D {
    /// Selects the CPU culling mode of the shared instance batch (#337).
    ///
    /// [`FrameCulling::Off`] (the default) keeps the historical frame. Any
    /// other mode lists, per view, the shared-batch slots whose bounding
    /// sphere touches that view: the g-buffer draws the camera list and the
    /// depth pre-pass one caster list per shadow layer, cascade, cube face,
    /// or atlas tile, all bit-identical to the unculled frame. Culling only
    /// engages for unit-bounded shared meshes (the procedural meshes the
    /// extraction emits) and for the direct submission; the GPU indirect
    /// path keeps its own camera culling.
    // qual:api — public renderer toggle for applications (#337); the engine default is Off.
    pub fn set_frame_culling(&self, mode: FrameCulling) {
        self.frame_cull_state().set_mode(mode);
    }

    /// Selected CPU culling mode (see [`Self::set_frame_culling`]).
    // qual:api — public renderer state query for applications.
    pub fn frame_culling(&self) -> FrameCulling {
        self.frame_cull_state().mode()
    }

    /// Report of the current frame's CPU culling: slots, moved records,
    /// BVH use and sync, views, listed and dropped slots.
    // qual:api — public renderer report for applications and profilers.
    pub fn frame_cull_stats(&self) -> FrameCullStats {
        self.frame_cull_state().stats()
    }

    /// The frame culler, recovering from a poisoned lock.
    pub(crate) fn frame_cull_state(&self) -> MutexGuard<'_, FrameCull> {
        let lock = self.frame_cull.lock();
        lock.unwrap_or_else(PoisonError::into_inner)
    }

    /// Mirrors the records of an instance upload (see
    /// [`FrameCull::sync_records`]).
    pub(crate) fn sync_frame_cull(&self, records: &[PerObjectGpu], dirty: Option<&[u32]>) {
        self.frame_cull_state().sync_records(records, dirty);
    }

    /// Records the published 2D-layer and cube-face view-projections.
    pub(crate) fn publish_cull_layer_vps(&self, layers: &[[[f32; 4]; 4]], faces: &[[[f32; 4]; 4]]) {
        let mut cull = self.frame_cull_state();
        cull.shadow.publish_layer_vps(layers, faces);
    }

    /// Records the published CSM cascade view-projections.
    pub(crate) fn publish_cull_cascade_vps(&self, cascades: &[[[f32; 4]; 4]]) {
        self.frame_cull_state().shadow.publish_cascade_vps(cascades);
    }

    /// Whether culling may list `instance_count` slots drawn with `mesh`.
    fn cull_engages(cull: &FrameCull, mesh: &Mesh, instance_count: u32) -> bool {
        cull.covers(instance_count) && mesh.bounding_radius <= UNIT_MESH_RADIUS
    }

    /// The camera list of the g-buffer's shared batch, culled against the
    /// uploaded camera matrix (TAA jitter included); `None` draws all.
    pub(crate) fn camera_list(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        instance_count: u32,
    ) -> Option<ListedBatch> {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let layout = &self.gbuffer_indices_bind_group_layout;
        let views = [Some(view_proj)];
        let mut cull = self.frame_cull_state();
        Self::cull_engages(&cull, mesh, instance_count)
            .then(|| pack_lists(&mut cull, device, layout, &views, instance_count))
            .and_then(|mut lists| lists.pop())
    }

    /// Caster lists for one depth pre-pass over `views`; `None` draws
    /// every caster into every view.
    pub(crate) fn shadow_caster_lists(
        &self,
        device: &wgpu::Device,
        mesh: &Mesh,
        instance_count: u32,
        views: ShadowViewSet,
    ) -> Option<ShadowCasterLists> {
        let atlas = self.atlas_cull_vps(views.atlas);
        let mut cull = self.frame_cull_state();
        Self::cull_engages(&cull, mesh, instance_count)
            .then(|| self.build_caster_lists(&mut cull, device, views, &atlas, instance_count))
    }

    /// Atlas draw view-projections (none while the atlas is off); tiles
    /// whose stored depth stays valid this frame are `None`.
    fn atlas_cull_vps(&self, atlas: bool) -> Vec<Option<Mat4>> {
        let draws = read_lock(&self.atlas_draws);
        let count = usize::from(atlas) * draws.len().min(self.atlas_vp_buffers.len());
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        let first = !self.atlas_initialized.load(relaxed);
        draws[..count]
            .iter()
            .map(|draw| (first || draw.redraw).then(|| Mat4::from_cols_array_2d(&draw.vp)))
            .collect()
    }

    /// Lists and binds every view of `views`, split per view kind.
    fn build_caster_lists(
        &self,
        cull: &mut FrameCull,
        device: &wgpu::Device,
        views: ShadowViewSet,
        atlas: &[Option<Mat4>],
        limit: u32,
    ) -> ShadowCasterLists {
        let (vps, [layers_end, cascades_end, faces_end]) =
            ordered_vps(&cull.shadow.vps, views, atlas);
        let layout = &self.gbuffer_indices_bind_group_layout;
        let mut layers = pack_lists(cull, device, layout, &vps, limit);
        let pipelines = cull
            .shadow
            .pipelines
            .get_or_insert_with(|| self.listed_shadow_pipelines(device))
            .clone();
        let atlas = layers.split_off(faces_end);
        let cube_faces = layers.split_off(cascades_end);
        let cascades = layers.split_off(layers_end);
        ShadowCasterLists {
            layers,
            cascades,
            cube_faces,
            atlas,
            pipelines,
        }
    }

    /// Builds both listed shadow pipelines.
    fn listed_shadow_pipelines(&self, device: &wgpu::Device) -> ListedShadowPipelines {
        let gbuffer = &self.gbuffer_bind_group_layout;
        let indices = &self.gbuffer_indices_bind_group_layout;
        ListedShadowPipelines {
            plain: Self::create_listed_shadow_pipeline(device, gbuffer, indices, false),
            mirrored: Self::create_listed_shadow_pipeline(device, gbuffer, indices, true),
        }
    }
}
