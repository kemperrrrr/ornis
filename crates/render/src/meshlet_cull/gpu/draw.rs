//! The draw of the meshlet culling's output (#235, stage 2b, #385): the
//! g-buffer indirect vertex entry's group 1 over the instance lists, and
//! per drawn meshlet an indexed indirect draw over its triangles with the
//! instance count the kernel counted.
//!
//! On a device with [`MESHLET_DRAW_FEATURES`] the group binds every list
//! and one `multi_draw_indexed_indirect` draws all the meshlets, each
//! record's first instance (set by the args kernel) at its list. Without
//! it, each meshlet binds its own list and draws from instance `0` — one
//! group and one draw per meshlet.
//!
//! Every meshlet is drawn, kept pairs or not: the instance count lives on
//! the GPU, and `multi_draw_indexed_indirect_count` (which would skip the
//! empty ones) is not part of WebGPU.
//!
//! [`MESHLET_DRAW_FEATURES`]: crate::meshlet_cull::MESHLET_DRAW_FEATURES
//!
//! The draw records' static words come from the geometry's template,
//! copied in only when the geometry or the draw buffer changes; the args
//! dispatches reset the counts every frame.

use std::num::NonZeroU64;
use std::sync::Arc;

use super::lists::ListLimits;
use super::{ListGroupKey, MeshletCull, WORD_BYTES};
use crate::meshlet_cull::{MESHLET_DRAW_WORDS, MeshletGeometry};

/// What one frame draws its kept meshlets with, self-contained so the
/// draw does not depend on the culling's or the geometry's later state.
// qual:allow(srp, god_struct) reason: "the entry per-object copy rides with the draws it binds in group 0; its accessor pair beside the draw is the whole second cluster"
pub(crate) struct MeshletDraws {
    /// The list groups (see [`MeshletCull::draws`]): one over every list
    /// for [`Self::at_once`], else one per meshlet the lists have room for,
    /// of which the frame draws the first `drawn`.
    groups: Arc<[wgpu::BindGroup]>,
    /// Meshlets of the frame's culled levels.
    drawn: u32,
    /// Whether one multi-draw draws every meshlet over the first group.
    at_once: bool,
    /// The geometry's meshlet-ordered indices.
    indices: wgpu::Buffer,
    /// The draw records the frame's culling counted into.
    records: wgpu::Buffer,
    /// The entry per-object copy the skinned indirect draws bind
    /// (custom entries only; `None` on the shared paths).
    per_object: Option<wgpu::Buffer>,
}

impl MeshletCull {
    /// The draws of the last [`record`](Self::record) of `geometry`: its
    /// lists' groups (`layout`, group 1 of the indirect g-buffer pipelines:
    /// the visible list at binding 0) — one over every list for a
    /// multi-draw, else one per meshlet the lists have room for — cached
    /// until the lists move (a grown output, another region, stride or
    /// room); a frame culling fewer levels draws a prefix.
    pub(crate) fn draws(
        &mut self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        geometry: &MeshletGeometry,
    ) -> MeshletDraws {
        let key: ListGroupKey = (
            self.output.clone(),
            self.lists.region,
            self.lists.stride,
            self.lists.room,
        );
        let cached = self
            .list_groups
            .as_ref()
            .filter(|(cached, _)| *cached == key);
        let groups = match cached {
            Some((_, groups)) => Arc::clone(groups),
            None => {
                let groups = self.list_groups(device, layout, self.lists.room);
                self.list_groups = Some((key, Arc::clone(&groups)));
                groups
            }
        };
        MeshletDraws {
            drawn: self.lists.drawn,
            at_once: self.list_limits.at_once(),
            groups,
            indices: geometry.indices.clone(),
            records: self.draw.clone(),
            per_object: None,
        }
    }

    /// Forces per-meshlet draws ([`MeshletDraws::draw`] per meshlet
    /// over its own list, `instance_index` from `0`): the list limits
    /// as of a device without the multi-draw features (their real
    /// alignment, no packed stride), so a vertex stage indexing
    /// per-object records by `instance_index` reads the template's
    /// instance (the entry draws of `meshlet_draw::entry`). The
    /// cached list groups are dropped; call before the first stage.
    pub(crate) fn force_each_draws(&mut self, device: &wgpu::Device) {
        self.list_limits = ListLimits::of(&device.limits(), wgpu::Features::empty());
        self.list_groups = None;
    }

    /// Forgets the template last copied into the draw buffer, so the
    /// next [`record`](super::MeshletCull::record) recopies it: a host
    /// load has patched the template's words since (the paged pool's
    /// `first_index`), which only the copy carries into the draw
    /// buffer the culling dispatches through.
    pub fn invalidate_template(&mut self) {
        self.templated = None;
    }

    /// Copies `template` (a geometry's draw template) over the draw records
    /// unless the draw buffer already holds it.
    pub(super) fn copy_template(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        template: &wgpu::Buffer,
    ) {
        let key = (template.clone(), self.draw.clone());
        if self.templated.as_ref() != Some(&key) {
            encoder.copy_buffer_to_buffer(template, 0, &self.draw, 0, template.size());
            self.templated = Some(key);
        }
    }

    /// The list groups of `meshlets` meshlets: one over every list for a
    /// multi-draw, else one per meshlet over its list.
    fn list_groups(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        meshlets: u32,
    ) -> Arc<[wgpu::BindGroup]> {
        let stride = u64::from(self.lists.stride) * WORD_BYTES;
        let (count, size): (u32, Option<NonZeroU64>) =
            self.list_limits.groups(meshlets, self.lists.region);
        (0..u64::from(count))
            .map(|meshlet| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("meshlet list group"),
                    layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &self.output,
                            offset: meshlet * stride,
                            size,
                        }),
                    }],
                })
            })
            .collect()
    }
}

impl MeshletDraws {
    /// Sets the entry per-object copy the skinned indirect draws bind
    /// at group 0 (the custom-entry record's one-record buffer).
    pub(crate) fn with_per_object(mut self, per_object: wgpu::Buffer) -> Self {
        self.per_object = Some(per_object);
        self
    }

    /// The entry per-object copy, when the draws carry one.
    pub(crate) fn per_object(&self) -> Option<&wgpu::Buffer> {
        self.per_object.as_ref()
    }

    /// The meshlets the frame draws: the culled levels' count, the prefix
    /// of the list groups a draw walks.
    pub(crate) fn drawn(&self) -> u32 {
        self.drawn
    }

    /// Draws the kept meshlets: the meshlet-ordered indices as the index
    /// buffer, then one multi-draw over every list, or per drawn meshlet
    /// its list group and its `draw_indexed_indirect`. The indirect
    /// pipeline, its group 0 and the mesh's vertex buffer must be bound.
    pub(crate) fn draw(&self, rpass: &mut wgpu::RenderPass<'_>) {
        rpass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        match self.at_once {
            true => self.draw_at_once(rpass),
            false => self.draw_each(rpass),
        }
    }

    /// The group over every list, then one `multi_draw_indexed_indirect`
    /// over the drawn meshlets' records (nothing without a drawn meshlet).
    fn draw_at_once(&self, rpass: &mut wgpu::RenderPass<'_>) {
        let drawn = self.drawn;
        if let Some(group) = self.groups.first().filter(|_| drawn > 0) {
            rpass.set_bind_group(1, group, &[]);
            rpass.multi_draw_indexed_indirect(&self.records, 0, drawn);
        }
    }

    /// Per drawn meshlet (at most one per group), its list group and its
    /// `draw_indexed_indirect`.
    fn draw_each(&self, rpass: &mut wgpu::RenderPass<'_>) {
        let record = MESHLET_DRAW_WORDS as u64 * WORD_BYTES;
        for (meshlet, group) in (0..u64::from(self.drawn)).zip(self.groups.iter()) {
            rpass.set_bind_group(1, group, &[]);
            rpass.draw_indexed_indirect(&self.records, meshlet * record);
        }
    }
}
