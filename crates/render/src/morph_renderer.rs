//! Renderer-level morph integration (issue #153): production classic +
//! skinned compute pipelines + a combined `morph` storage buffer. Records
//! the pre-pass before a render/shadow pass; output feeds shipped
//! `vs_main` / `vs_main_skinned` / shadow pipelines unchanged. See
//! [`crate::morph`]. No production vertex shader changes.

use crate::morph::MorphCompute;
use crate::morph_skinned::MorphComputeSkinned;

/// Owns production morph pipelines + combined `morph` storage.
pub struct MorphRenderer {
    classic: MorphCompute,
    skinned: MorphComputeSkinned,
    morph_storage: wgpu::Buffer,
}

impl MorphRenderer {
    /// Builds pipelines + an empty `morph` storage buffer.
    pub fn new(device: &wgpu::Device) -> Self {
        let morph_storage = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("morph storage"),
            size: 4,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            classic: MorphCompute::new(device),
            skinned: MorphComputeSkinned::new(device),
            morph_storage,
        }
    }

    /// (Re)allocates + uploads the combined `morph` storage buffer.
    pub fn upload_morph_storage(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
    ) {
        let size = bytes.len().max(4) as u64;
        self.morph_storage = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("morph storage"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&self.morph_storage, 0, bytes);
    }

    /// The combined `morph` storage buffer (read by the compute pre-pass).
    pub fn morph_storage(&self) -> &wgpu::Buffer {
        &self.morph_storage
    }

    /// Records a **classic** morph pre-pass into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_morph_prepass(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        base: &wgpu::Buffer,
        params: &wgpu::Buffer,
        out: &wgpu::Buffer,
        vertex_count: u32,
    ) {
        self.classic.record(
            device,
            encoder,
            base,
            &self.morph_storage,
            params,
            out,
            vertex_count,
        );
    }

    /// Records a **skinned** morph pre-pass into `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn render_morph_prepass_skinned(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        base: &wgpu::Buffer,
        params: &wgpu::Buffer,
        out: &wgpu::Buffer,
        vertex_count: u32,
    ) {
        self.skinned.record(
            device,
            encoder,
            base,
            &self.morph_storage,
            params,
            out,
            vertex_count,
        );
    }
}
