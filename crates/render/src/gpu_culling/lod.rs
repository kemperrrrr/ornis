//! Mesh LOD of the GPU culling pass (#126): the kernel sorts every kept
//! instance into one of up to [`MAX_LOD_LEVELS`] levels — the selection of
//! [`LodView::level`], with each instance's previous level kept on the GPU
//! for the hysteresis — and appends it to that level's region of the dense
//! output through that level's indirect-args record.
//!
//! Layout of a culler with `regions` levels: level `L`'s args record starts
//! at byte `L · LEVEL_ARGS_BYTES` of the args buffer, and its region at
//! slot `L · region` of [`Culler::visible_indices`](super::Culler), with
//! `region` rounded up to whole [`LEVEL_ARGS_BYTES`] blocks. Each level's
//! record and region can therefore be bound on their own — the g-buffer
//! and forward draws bind one region per level, and the occlusion test
//! (whose kernel reads one candidate list and its count) runs once per
//! level over them. A culler with one region keeps the layout without LOD:
//! one record at offset `0` over a `capacity`-slot output.

use glam::Mat4;

use super::{CullParams, DrawIndexedIndirectArgs, INDIRECT_ARGS_WORD_BYTES};
use crate::lod::{LodSelection, LodView, MAX_LOD_LEVELS};
use crate::mesh::{LodLevel, Mesh};

/// Bytes between the indirect-args records of consecutive levels, and the
/// block the regions of the dense output round up to: 256, the largest
/// `min_storage_buffer_offset_alignment` WebGPU allows, so every adapter
/// binds a level's record or region at its offset. The kernel's
/// `LEVEL_ARGS_WORDS` (`crates/gpu-shaders`) is the same stride in words.
pub const LEVEL_ARGS_BYTES: u64 = 256;

/// `u32` slots of the dense output per [`LEVEL_ARGS_BYTES`] block.
const REGION_BLOCK_SLOTS: u32 = (LEVEL_ARGS_BYTES / INDIRECT_ARGS_WORD_BYTES) as u32;

/// Bytes of one `draw_indexed_indirect` record.
const ARGS_RECORD_BYTES: u64 = std::mem::size_of::<DrawIndexedIndirectArgs>() as u64;

/// The index ranges the levels of a culled batch draw (#126): level `L`
/// draws `ranges[L]` of the mesh's index buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelRanges {
    /// The levels, finest first; only the first [`Self::levels`] are set.
    levels: [LodLevel; MAX_LOD_LEVELS],
    /// Levels set.
    count: usize,
}

impl LevelRanges {
    /// One level over the first `index_count` indices: the batch without
    /// LOD.
    #[must_use]
    pub const fn single(index_count: u32) -> Self {
        let full = LodLevel {
            first_index: 0,
            index_count,
            base_vertex: 0,
        };
        Self {
            levels: [full; MAX_LOD_LEVELS],
            count: 1,
        }
    }

    /// The levels of `mesh` ([`Mesh::lods`]), or its full index range
    /// alone when it has none.
    #[must_use]
    pub fn of(mesh: &Mesh) -> Self {
        Self::from_levels(&mesh.lods).unwrap_or(Self::single(mesh.num_indices))
    }

    /// The first [`MAX_LOD_LEVELS`] of `levels`, finest first; `None` for
    /// no level.
    #[must_use]
    pub fn from_levels(levels: &[LodLevel]) -> Option<Self> {
        let first = *levels.first()?;
        let count = levels.len().min(MAX_LOD_LEVELS);
        let mut ranges = Self {
            levels: [first; MAX_LOD_LEVELS],
            count,
        };
        ranges.levels[..count].copy_from_slice(&levels[..count]);
        Some(ranges)
    }

    /// Levels set (at least one).
    #[must_use]
    pub const fn levels(&self) -> usize {
        self.count
    }

    /// Level `level`, the coarsest set level past the end.
    #[must_use]
    pub fn level(&self, level: usize) -> LodLevel {
        self.levels[level.min(self.count - 1)]
    }
}

impl From<u32> for LevelRanges {
    /// [`LevelRanges::single`].
    fn from(index_count: u32) -> Self {
        Self::single(index_count)
    }
}

/// Dense output slots of one level's region for `capacity` instances: the
/// capacity itself for a single region (the layout without LOD), else the
/// capacity rounded up to whole [`LEVEL_ARGS_BYTES`] blocks.
#[must_use]
pub(crate) const fn region_slots(capacity: u32, regions: u32) -> u32 {
    match regions > 1 {
        true => capacity.div_ceil(REGION_BLOCK_SLOTS) * REGION_BLOCK_SLOTS,
        false => capacity,
    }
}

/// Byte offset of level `level`'s args record (and of its region's first
/// slot in blocks of [`LEVEL_ARGS_BYTES`]).
#[must_use]
pub const fn level_args_offset(level: u32) -> u64 {
    level as u64 * LEVEL_ARGS_BYTES
}

/// Bytes of the args buffer of `regions` levels: every record but the last
/// padded to [`LEVEL_ARGS_BYTES`].
#[must_use]
pub(crate) const fn level_args_bytes(regions: u32) -> u64 {
    level_args_offset(regions.saturating_sub(1)) + ARGS_RECORD_BYTES
}

/// Level `level`'s `bytes`-long record of a per-level args `buffer`
/// (records [`LEVEL_ARGS_BYTES`] apart), as a storage binding.
#[must_use]
pub(crate) fn level_record(
    buffer: &wgpu::Buffer,
    level: u32,
    bytes: u64,
) -> wgpu::BufferBinding<'_> {
    wgpu::BufferBinding {
        buffer,
        offset: level_args_offset(level),
        size: std::num::NonZeroU64::new(bytes),
    }
}

/// `params` with the LOD selection `selection` in `view_proj` over at most
/// `levels` levels (the culler's regions and the batch's ranges): the level
/// count is the smallest of `levels` and the view's levels, the eye and the
/// limits come from [`LodView::of`]. With fewer than two levels, no usable
/// boundary, or an orthographic `view_proj`, `params` stays as it is — one
/// level, the layout without LOD.
#[must_use]
pub fn with_lod(
    mut params: CullParams,
    view_proj: &Mat4,
    selection: LodSelection,
    levels: usize,
) -> CullParams {
    let Some(view) = (levels > 1)
        .then(|| LodView::of(selection, view_proj))
        .flatten()
    else {
        return params;
    };
    let (near, far) = view.limits();
    params.lod_levels = levels.min(view.levels()) as u32;
    params.eye = view.eye().extend(0.0).to_array();
    params.lod_near = near;
    params.lod_far = far;
    params
}

/// The args words of the first `levels` levels of `ranges`, each record
/// [`LEVEL_ARGS_BYTES`] after the one before it with a zero instance count
/// (the padding between records zero too): what a culler pre-writes before
/// every dispatch.
#[must_use]
pub(crate) fn level_args(ranges: &LevelRanges, levels: u32) -> Vec<u8> {
    let mut bytes = vec![0; level_args_bytes(levels.max(1)) as usize];
    for level in 0..levels.max(1) {
        let range = ranges.level(level as usize);
        let args = DrawIndexedIndirectArgs {
            first_index: range.first_index,
            base_vertex: range.base_vertex,
            ..DrawIndexedIndirectArgs::compacted(range.index_count, 0)
        };
        let at = level_args_offset(level) as usize;
        bytes[at..at + ARGS_RECORD_BYTES as usize].copy_from_slice(bytemuck::bytes_of(&args));
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_round_up_to_whole_blocks_only_with_lod() {
        assert_eq!(region_slots(100, 1), 100);
        assert_eq!(region_slots(100, 4), 128);
        assert_eq!(region_slots(64, 2), 64);
        assert_eq!(level_args_bytes(1), 20);
        assert_eq!(level_args_bytes(4), 788);
        assert_eq!(level_args_offset(3), 768);
    }

    #[test]
    fn level_args_space_the_ranges_by_the_stride() {
        let mesh_levels = [
            LodLevel {
                first_index: 0,
                index_count: 36,
                base_vertex: 0,
            },
            LodLevel {
                first_index: 36,
                index_count: 12,
                base_vertex: 8,
            },
        ];
        let ranges = LevelRanges::from_levels(&mesh_levels).expect("two levels");
        assert_eq!(ranges.levels(), 2);
        assert_eq!(LevelRanges::from_levels(&[]), None);
        let bytes = level_args(&ranges, 2);
        let words: Vec<u32> = bytemuck::pod_collect_to_vec(&bytes);
        assert_eq!(&words[..5], &[36, 0, 0, 0, 0]);
        assert!(words[5..64].iter().all(|word| *word == 0));
        assert_eq!(&words[64..], &[12, 0, 36, 8, 0]);
        assert_eq!(
            ranges.level(3),
            mesh_levels[1],
            "past the end: the coarsest"
        );
        let single = level_args(&LevelRanges::from(42), 1);
        let args = DrawIndexedIndirectArgs::compacted(42, 0);
        assert_eq!(single, bytemuck::bytes_of(&args), "the layout without LOD");
    }
}
