//! One crowd upload for every IK root staged in the frame.
//!
//! The mesh staging loop calls these two locks. The shared buffers, the
//! single bind group and the locals copy live in `ornis_render_animation`.

use super::Renderer3D;

impl Renderer3D {
    /// Starts the crowd frame: later IK stages keep CPU words for one upload.
    pub(super) fn begin_ik_crowd(&self) {
        self.ik_buffer_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .begin_frame();
    }

    /// Uploads every root staged since [`Self::begin_ik_crowd`].
    pub(super) fn finish_ik_crowd(&self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.ik_buffer_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .upload_crowd(device, queue);
    }
}
