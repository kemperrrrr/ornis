//! The culler's LOD regions (#126): how many levels its dense output and
//! args buffer hold room for, the per-instance level array the kernel keeps
//! the hysteresis in, and the selection the staged frames apply (see the
//! layout in [`crate::gpu_culling::lod`]).

use std::num::NonZeroU64;
use std::sync::Mutex;
use std::sync::PoisonError;

use glam::Mat4;

use super::Culler;
use super::CullerError;
use super::cull_storage_buffer;
use super::own_src_buffer;
use crate::gpu_culling::CullParams;
use crate::gpu_culling::lod::{
    LevelRanges, level_args_bytes, level_args_offset, region_slots, with_lod,
};
use crate::lod::{LodSelection, MAX_LOD_LEVELS};

/// Bytes of one `u32` slot.
const SLOT_BYTES: u64 = std::mem::size_of::<u32>() as u64;

/// Bytes of one `draw_indexed_indirect` record.
const RECORD_BYTES: u64 = std::mem::size_of::<crate::gpu_culling::DrawIndexedIndirectArgs>() as u64;

/// LOD state of one [`Culler`]: the region layout fixed at construction,
/// the per-instance levels, and the selection of the staged frames.
pub(super) struct CullerLod {
    /// Levels the dense output and the args buffer hold room for (`1`:
    /// the layout without LOD).
    regions: u32,
    /// Dense output slots per region.
    region: u32,
    /// The level each instance drew with in the latest frame that kept it
    /// (the kernel's binding 4, zeroed at creation); one word for a
    /// single region, whose kernel never reads it.
    pub(super) levels: wgpu::Buffer,
    /// The selection and the level ranges the next staged frames apply.
    settings: Mutex<(LodSelection, LevelRanges)>,
    /// Levels and ranges of the latest staged frame.
    staged: Mutex<(u32, LevelRanges)>,
}

impl CullerLod {
    /// The regions of a culler of `capacity` instances with room for
    /// `regions` levels (clamped to `1..=MAX_LOD_LEVELS`).
    pub(super) fn new(device: &wgpu::Device, capacity: u32, regions: u32) -> Self {
        let regions = regions.clamp(1, MAX_LOD_LEVELS as u32);
        let words = match regions > 1 {
            true => u64::from(capacity),
            false => 1,
        };
        let levels = cull_storage_buffer(
            device,
            "culler levels",
            words * SLOT_BYTES,
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        Self {
            regions,
            region: region_slots(capacity, regions),
            levels,
            settings: Mutex::new((LodSelection::OFF, LevelRanges::single(0))),
            staged: Mutex::new((1, LevelRanges::single(0))),
        }
    }

    /// Bytes of the dense output: every region.
    pub(super) fn dst_bytes(&self) -> u64 {
        u64::from(self.region) * u64::from(self.regions) * SLOT_BYTES
    }

    /// Bytes of the args buffer: one record per region.
    pub(super) fn args_bytes(&self) -> u64 {
        level_args_bytes(self.regions)
    }

    /// One staged frame's uniform and level ranges: `params` with the
    /// region size and the selection of [`Culler::set_lod`] over the
    /// levels the regions and the ranges allow, and the ranges its args
    /// draw — the set ones with more than one level, the first
    /// `index_count` indices otherwise.
    pub(super) fn frame(
        &self,
        params: CullParams,
        view_proj: &Mat4,
        index_count: u32,
    ) -> (CullParams, LevelRanges) {
        let (selection, ranges) = *self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let levels = (self.regions as usize).min(ranges.levels());
        let mut params = with_lod(params, view_proj, selection, levels);
        params.region = self.region;
        let ranges = match params.lod_levels > 1 {
            true => ranges,
            false => LevelRanges::single(index_count),
        };
        *self.staged.lock().unwrap_or_else(PoisonError::into_inner) =
            (params.lod_levels.max(1), ranges);
        (params, ranges)
    }
}

impl Culler {
    /// [`Culler::try_new`] with room for `regions` LOD levels (#126,
    /// clamped to `1..=MAX_LOD_LEVELS`): one dense-output region and one
    /// args record per level, so [`Culler::set_lod`] can sort the kept
    /// instances into up to `regions` levels.
    ///
    /// # Errors
    ///
    /// Returns [`CullerError::EmptyCapacity`] when `capacity` is zero.
    // qual:api — public entry for hosts with their own LOD batch; the renderer builds its resident culler through `try_new_over`, the LOD parity gate covers it.
    pub fn try_new_lod(
        device: &wgpu::Device,
        capacity: u32,
        regions: u32,
    ) -> Result<Self, CullerError> {
        (capacity > 0)
            .then(|| {
                Self::over(
                    device,
                    (capacity, regions),
                    own_src_buffer(device, capacity),
                )
            })
            .ok_or(CullerError::EmptyCapacity)
    }

    /// Sets the LOD selection (#126) the next staged frames apply to the
    /// kept instances over the index `ranges` of the batch's levels: each
    /// kept instance draws the level [`LodView::level`](crate::LodView::level)
    /// picks for its sphere (clamped to the coarsest of the regions and
    /// the ranges), with its previous level kept on the GPU for the
    /// hysteresis. [`LodSelection::OFF`], a single range or a single region
    /// draw every instance with the staged `index_count`, as without LOD.
    pub fn set_lod(&self, selection: LodSelection, ranges: LevelRanges) {
        *self
            .lod
            .settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = (selection, ranges);
    }

    /// LOD levels the culler holds room for (see [`Culler::try_new_lod`]).
    pub fn regions(&self) -> u32 {
        self.lod.regions
    }

    /// Dense output slots of one level's region.
    pub fn region(&self) -> u32 {
        self.lod.region
    }

    /// Levels the latest staged frame sorts into (at least one): the draws
    /// issue one `draw_indexed_indirect` per level, level `L` over
    /// [`Culler::level_indices`] with the record at
    /// [`level_args_offset`](crate::gpu_culling::lod::level_args_offset).
    pub fn drawn_levels(&self) -> u32 {
        self.lod
            .staged
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .0
    }

    /// Levels and index ranges of the latest staged frame (the occlusion
    /// args repeat them).
    pub(crate) fn staged_levels(&self) -> (u32, LevelRanges) {
        *self
            .lod
            .staged
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Level `level`'s region of [`Culler::visible_indices`]: the whole
    /// buffer for a single region.
    pub fn level_indices(&self, level: u32) -> wgpu::BufferBinding<'_> {
        region_binding(
            &self.visible_indices,
            (self.lod.regions, self.lod.region),
            level,
        )
    }

    /// Level `level`'s args record of [`Culler::args_buffer`], as a storage
    /// binding (the occlusion test reads its instance count).
    pub(crate) fn level_args(&self, level: u32) -> wgpu::BufferBinding<'_> {
        wgpu::BufferBinding {
            buffer: &self.args_buffer,
            offset: level_args_offset(level),
            size: NonZeroU64::new(RECORD_BYTES),
        }
    }
}

/// Region `level` of a dense list `buffer` laid out in `regions` regions
/// of `region` slots: the whole buffer for a single region.
pub(crate) fn region_binding(
    buffer: &wgpu::Buffer,
    (regions, region): (u32, u32),
    level: u32,
) -> wgpu::BufferBinding<'_> {
    let bytes = u64::from(region) * SLOT_BYTES;
    match regions > 1 {
        true => wgpu::BufferBinding {
            buffer,
            offset: u64::from(level) * bytes,
            size: NonZeroU64::new(bytes),
        },
        false => wgpu::BufferBinding {
            buffer,
            offset: 0,
            size: None,
        },
    }
}
