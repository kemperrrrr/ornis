//! The drawing of the recorded entry meshlets: the skinned indirect
//! pipelines over the entry's draws, its palette slot bound and
//! `per_objects` the one-record copy the record made.

use crate::meshlet_cull::MeshletDraws;
use crate::renderer::{CustomGbufferDraw, Renderer3D, read_lock};
use crate::shaders;
use crate::skinning::{GBUFFER_SKINNED_RESOURCES, PALETTE_BYTE_SIZE, PaletteHandle};

impl Renderer3D {
    /// Draws one entry's kept meshlets in the g-buffer pass: the
    /// skinned indirect pipeline with its palette slot bound and
    /// `per_objects` the entry's one-record copy (the template's
    /// `instance_index` 0 reads it), the meshlet draws indexing
    /// into the entry's list slice. A draws value without the copy
    /// (never recorded here) draws nothing.
    pub(crate) fn draw_entry_meshlets(
        &self,
        device: &wgpu::Device,
        rpass: &mut wgpu::RenderPass<'_>,
        custom: &CustomGbufferDraw<'_>,
        handle: PaletteHandle,
        draws: &MeshletDraws,
        motion: bool,
    ) {
        let palette = read_lock(&self.palette_buffer);
        let previous_palette = read_lock(&self.previous_palette_buffer);
        let material = read_lock(&self.material_buffer);
        let Some(per_object) = draws.per_object() else {
            return;
        };
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skinned entry meshlet bind group"),
            layout: &self.skinned_bind_group_layout,
            entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| match r.name {
                "camera" => Some(self.camera_buffer.as_entire_binding()),
                "per_objects" => Some(per_object.as_entire_binding()),
                "materials" => Some(material.as_entire_binding()),
                "palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                "previous_palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &previous_palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                _ => None,
            })
            .unwrap_or_default(),
        });
        rpass.set_pipeline(if motion {
            &self.skinned_indirect_motion_pipeline
        } else {
            &self.skinned_indirect_pipeline
        });
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.set_vertex_buffer(0, custom.mesh.vertex_buffer.slice(..));
        draws.draw(rpass);
    }

    /// Entry meshlet draws the last g-buffer record recorded: the
    /// test gates' positive proof an entry took the meshlet path
    /// (its pixels alone cannot show it — kept meshlets cover the
    /// whole draw's).
    // qual:api — the animated DAG gate (in-crate tests) reads it; hidden test-util surface like `read_meshlet_snapshot`.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn entry_meshlet_draws_recorded(&self) -> u32 {
        self.meshlet_state().entry.recorded
    }

    /// Posed meshlet uploads so far (test readback: a static pose
    /// refits nothing, whatever other meshes refreshed).
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn posed_meshlet_uploads(&self) -> u32 {
        self.meshlet_state().entry.posed_uploads
    }
}
