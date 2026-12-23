//! The resident culler (#127): a [`Culler`] whose source records are the
//! renderer's per-object buffer, bound in place by the indirect draws. The
//! record build already writes every changed record into that buffer, so
//! the culler uploads no record of its own — no second copy of the records
//! on the GPU, and no frame writes a record twice. The compaction kernel
//! reads the records in place and derives each bounding sphere from them
//! on the device (#563), so there is nothing else to keep in step.

use glam::Mat4;

use super::Culler;
use super::CullerError;

impl Culler {
    /// Builds a culler with room for `capacity` instances per frame in
    /// `regions` LOD levels (see [`Culler::try_new_lod`]) whose
    /// source is `records`, the renderer's per-object buffer (shared, not
    /// copied: the culler keeps a handle to the same buffer). Stage its
    /// frames with [`Culler::compact_resident`] only — the upload entry
    /// points would write their records into `records`.
    ///
    /// The buffer must outlive the culler unchanged: a renderer that
    /// replaces it (capacity growth) drops the culler with it.
    ///
    /// # Errors
    ///
    /// Returns [`CullerError::EmptyCapacity`] when `capacity` is zero.
    pub(crate) fn try_new_over(
        device: &wgpu::Device,
        (capacity, regions): (u32, u32),
        records: &wgpu::Buffer,
    ) -> Result<Self, CullerError> {
        (capacity > 0)
            .then(|| Self::over(device, (capacity, regions), records.clone()))
            .ok_or(CullerError::EmptyCapacity)
    }

    /// Stages one culling frame over the first `count` records of the
    /// source buffer as they stand: the per-frame uniform of `view_proj`
    /// and the indirect args with `index_count` and a zero instance
    /// counter, nothing else. The records are the caller's — a resident
    /// culler's source already holds the frame's records once the record
    /// build has written its dirty runs, and the kernel derives the
    /// spheres from them on the device (#563).
    ///
    /// # Errors
    ///
    /// Returns [`CullerError::CapacityExceeded`] when `count` exceeds
    /// [`Self::capacity`].
    pub(crate) fn compact_resident(
        &self,
        queue: &wgpu::Queue,
        view_proj: &Mat4,
        index_count: u32,
        count: u32,
    ) -> Result<(), CullerError> {
        let capacity = self.capacity;
        (count <= capacity)
            .then(|| self.prewrite_frame(queue, view_proj, index_count, count))
            .ok_or(CullerError::CapacityExceeded { count, capacity })
    }
}
