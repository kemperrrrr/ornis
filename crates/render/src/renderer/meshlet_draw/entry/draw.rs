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
    /// (never recorded here) draws nothing. The caller decides whether
    /// the frame draws the meshlets at all: with them switched off (a
    /// frame A/B arm) it records the culling here and draws the entry
    /// whole instead.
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
        // The readback below takes the state lock per entry, so it is
        // compiled in with `test-util` only: an ordinary build never pays
        // it (the frame A/B, which builds with `test-util` and reads the
        // counter, does).
        #[cfg(feature = "test-util")]
        let drawn = draws.drawn();
        draws.draw(rpass);
        #[cfg(feature = "test-util")]
        {
            let mut state = self.meshlet_state();
            let issued = state.entry.issued;
            state.entry.issued = issued.saturating_add(drawn);
        }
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

    /// Entry meshlet draws the last g-buffer pass issued, over all entries:
    /// the per-meshlet draws actually recorded into the pass, so an arm that
    /// lists the meshlets and draws the entries whole reports `0` whatever
    /// it listed (test readback; the frame A/B's proof that its `cull` arm
    /// really skipped the draws).
    // qual:api — the frame A/B (a separate crate root) reads it; hidden test-util surface like `entry_meshlet_draws_recorded`.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn entry_meshlets_drawn(&self) -> u32 {
        self.meshlet_state().entry.issued
    }

    /// Entry meshlets the last g-buffer record listed, over all entries:
    /// the per-meshlet draws the frame's `meshlet` arm issues, and the
    /// number a `cull` arm (which lists the same meshlets and draws none
    /// of them) still reports (`0` while the culling is off). The
    /// denominator of the frame A/B's per-draw cost.
    // qual:api — the frame A/B (a separate crate root) reads it; hidden test-util surface like `entry_meshlet_draws_recorded`.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn entry_meshlets_listed(&self) -> u32 {
        self.meshlet_state().entry.listed
    }

    /// Switches the g-buffer pass between the entries' recorded meshlets
    /// and each entry drawn whole. Passing [`false`] still stages and
    /// records the culling (its compute passes, the per-object copies, the
    /// list groups) and draws each entry **whole** instead of through its
    /// meshlets, so a frame's cost splits into "the culling" and "the
    /// per-meshlet draws": the frame A/B's arm for the draw-side overhead
    /// on a backend where one indirect draw per meshlet may be the whole
    /// bill. Default on; a measurement aid, never a shipping mode.
    // qual:api — test-util bench seam; the frame A/B (a separate crate root) switches it.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn set_entry_meshlet_draws(&self, enabled: bool) {
        self.meshlet_state().entry.draws_off = !enabled;
    }

    /// Whether the g-buffer pass draws the entries' recorded meshlets, i.e.
    /// `Renderer3D::set_entry_meshlet_draws` read back for the pass of the
    /// same frame (not linked: the setter is a `test-util` surface, and the
    /// pass asks this in every build): the g-buffer asks it before taking
    /// the meshlet path, and a frame with the draws off draws each entry
    /// whole instead (#385).
    pub(crate) fn entry_meshlet_draws_on(&self) -> bool {
        !self.meshlet_state().entry.draws_off
    }
}
