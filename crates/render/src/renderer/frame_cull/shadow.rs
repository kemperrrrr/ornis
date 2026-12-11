//! Shadow side of the frame culler: the published shadow view-projections
//! and the listed pipelines that draw their caster lists.

use glam::Mat4;

use super::lists::ListedBatch;
use crate::lod::ShadowLod;
use crate::mesh::Mesh;
use crate::renderer::CustomGbufferDraw;

/// Shadow side of the frame culler: the published view-projections and
/// the listed pipelines that draw their caster lists.
#[derive(Debug, Default)]
pub(crate) struct ShadowCull {
    /// Last published shadow view-projections.
    pub(super) vps: ShadowVps,
    /// Listed shadow pipelines, built on first use.
    pub(super) pipelines: Option<ListedShadowPipelines>,
}

/// CPU copy of the published shadow view-projections, in publish order.
#[derive(Debug, Clone, Default)]
pub(crate) struct ShadowVps {
    /// 2D layers (legacy, fitted, spot), layer `i` ↔ entry `i`.
    pub(crate) layers: Vec<Mat4>,
    /// CSM cascades.
    pub(crate) cascades: Vec<Mat4>,
    /// Point cube faces, slot-major.
    pub(crate) cube_faces: Vec<Mat4>,
}

/// Copies `vps` into `out`, reusing its allocation.
fn mirror_vps(out: &mut Vec<Mat4>, vps: &[[[f32; 4]; 4]]) {
    out.clear();
    out.extend(vps.iter().map(Mat4::from_cols_array_2d));
}

/// The first `count` view-projections of `vps`, each drawn.
fn leading(vps: &[Mat4], count: usize) -> Vec<Option<Mat4>> {
    vps.iter().take(count).copied().map(Some).collect()
}

/// View-projections of `views` in pre-pass order (layers, cascades, cube
/// faces, atlas draws) and the end of each of the first three runs.
pub(super) fn ordered_vps(
    vps: &ShadowVps,
    views: ShadowViewSet,
    atlas: &[Option<Mat4>],
) -> (Vec<Option<Mat4>>, [usize; 3]) {
    let layers = leading(&vps.layers, views.layers);
    let cascades = leading(&vps.cascades, views.cascades);
    let faces = leading(&vps.cube_faces, views.cube_faces);
    let ends = [
        layers.len(),
        layers.len() + cascades.len(),
        layers.len() + cascades.len() + faces.len(),
    ];
    let mut ordered = layers;
    ordered.extend(cascades.iter().chain(&faces).chain(atlas).copied());
    (ordered, ends)
}

impl ShadowCull {
    /// Records the published 2D-layer and cube-face view-projections.
    pub(crate) fn publish_layer_vps(&mut self, layers: &[[[f32; 4]; 4]], faces: &[[[f32; 4]; 4]]) {
        mirror_vps(&mut self.vps.layers, layers);
        mirror_vps(&mut self.vps.cube_faces, faces);
    }

    /// Records the published CSM cascade view-projections.
    pub(crate) fn publish_cascade_vps(&mut self, cascades: &[[[f32; 4]; 4]]) {
        mirror_vps(&mut self.vps.cascades, cascades);
    }

    /// Drops the listed pipelines (their layouts were replaced) and the
    /// published views: until the next publish every view draws all.
    pub(crate) fn forget(&mut self) {
        self.pipelines = None;
        self.vps = ShadowVps::default();
    }
}

/// Depth-only shadow pipelines on the indirect vertex entry: plain winding
/// for 2D layers and atlas tiles, mirrored winding for cube faces.
#[derive(Debug, Clone)]
pub(crate) struct ListedShadowPipelines {
    /// `front_face: Ccw` variant.
    pub(super) plain: wgpu::RenderPipeline,
    /// `front_face: Cw` variant (cube faces mirror NDC y).
    pub(super) mirrored: wgpu::RenderPipeline,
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
    pub(super) layers: Vec<ListedBatch>,
    /// One list per cascade.
    pub(super) cascades: Vec<ListedBatch>,
    /// One list per cube face, slot-major.
    pub(super) cube_faces: Vec<ListedBatch>,
    /// One list per atlas draw.
    pub(super) atlas: Vec<ListedBatch>,
    /// Pipelines for the listed draws.
    pub(super) pipelines: ListedShadowPipelines,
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
    /// Level of the custom entries per color level (#373).
    pub(crate) lod: ShadowLod,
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
    /// empty batch): a listed draw one index range per level of a list
    /// ordered by level (#373, [`ListedBatch::draw`]).
    pub(crate) fn record(
        self,
        pass: &mut wgpu::RenderPass<'_>,
        mesh: &Mesh,
        classic: &wgpu::RenderPipeline,
        group: &wgpu::BindGroup,
    ) {
        let (pipeline, listed, instances) = match self {
            Self::All(count) => (classic, None, 0..count),
            Self::Listed { list, pipeline } => (pipeline, Some(list), list.instances()),
        };
        if instances.is_empty() {
            return;
        }
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        if let Some(indices) = listed.and_then(|list| list.indices.as_ref()) {
            pass.set_bind_group(1, indices, &[]);
        }
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        listed.into_iter().for_each(|list| list.draw(pass, mesh));
        if listed.is_none() {
            pass.draw_indexed(0..mesh.num_indices, 0, instances);
        }
    }
}
