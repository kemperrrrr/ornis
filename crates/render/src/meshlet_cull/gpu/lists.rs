//! Layout and room of the meshlet culling's instance lists (#235): one list
//! per meshlet, each with a whole culler region's room, so no kept pair is
//! ever dropped — at the price of `meshlets × region` slots.
//!
//! The lists live in one storage buffer the kernel binds whole, so they
//! must fit one storage binding (`max_storage_buffer_binding_size`, at
//! least 128 MiB): about 32 meshlets at a million-instance region. A
//! culler too large for that keeps the instance draw, which
//! [`MeshletDrawStatus::ListsTooLarge`](crate::MeshletDrawStatus::ListsTooLarge)
//! reports. The buffer only grows while the culling lives; turning it off
//! ([`set_meshlet_culling`](crate::Renderer3D::set_meshlet_culling)) frees it.

use super::WORD_BYTES;

/// How one frame lays out the instance lists.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct ListLayout {
    /// Slots of one culler region: the longest a list gets.
    pub(super) region: u32,
    /// Words between two lists.
    pub(super) stride: u32,
    /// Levels culled: the first ones the culler draws, up to the level
    /// limit.
    pub(super) levels: u32,
    /// Meshlets of the culled levels (the first ones): the draws issued.
    pub(super) drawn: u32,
    /// Meshlets the lists have room for: those of the levels up to the
    /// level limit.
    pub(super) room: u32,
}

/// What the lists may take of the device, read once from its limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ListLimits {
    /// Words every list's offset is a multiple of (each list binds at its
    /// own offset): the storage offset alignment, at least one.
    align: u32,
    /// Most bytes of all the lists: one storage binding, one buffer.
    max_bytes: u64,
}

impl ListLimits {
    /// The list limits of a device of `limits`.
    pub(super) fn of(limits: &wgpu::Limits) -> Self {
        let align = limits.min_storage_buffer_offset_alignment / WORD_BYTES as u32;
        Self {
            align: align.max(1),
            max_bytes: limits
                .max_storage_buffer_binding_size
                .min(limits.max_buffer_size),
        }
    }

    /// Words between two lists of a culler with `region` slots per region:
    /// the region rounded up to the alignment, at least one slot.
    pub(super) fn stride(self, region: u32) -> u32 {
        region.max(1).next_multiple_of(self.align)
    }

    /// Bytes of the lists of `meshlets` meshlets `stride` words apart, when
    /// they fit; [`None`] when they pass one storage binding.
    pub(super) fn output_bytes(self, meshlets: u32, stride: u32) -> Option<u64> {
        let words = u64::from(meshlets) * u64::from(stride);
        words
            .checked_mul(WORD_BYTES)
            .filter(|&bytes| bytes <= self.max_bytes)
    }
}

/// The meshlets of the first `drawn` of `levels` (finest first, back to
/// back from meshlet `0`): one past the last one's.
pub(super) fn drawn_meshlets(levels: &[std::ops::Range<u32>], drawn: u32) -> u32 {
    levels
        .iter()
        .take(drawn as usize)
        .map(|meshlets| meshlets.end)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{ListLimits, drawn_meshlets};

    /// Limits of a 256-byte storage alignment and a 1 KiB binding.
    fn small() -> ListLimits {
        ListLimits::of(&wgpu::Limits {
            min_storage_buffer_offset_alignment: 256,
            max_storage_buffer_binding_size: 1024,
            ..wgpu::Limits::default()
        })
    }

    #[test]
    fn a_list_stride_rounds_the_region_up_to_the_offset_alignment() {
        assert_eq!(small().stride(0), 64);
        assert_eq!(small().stride(64), 64);
        assert_eq!(small().stride(65), 128);
    }

    #[test]
    fn the_lists_fit_one_storage_binding_or_none() {
        assert_eq!(small().output_bytes(4, 64), Some(1024));
        assert_eq!(small().output_bytes(5, 64), None);
        assert_eq!(small().output_bytes(u32::MAX, u32::MAX), None);
    }

    #[test]
    fn the_drawn_meshlets_end_at_the_last_drawn_level() {
        assert_eq!(drawn_meshlets(&[0..5, 5..7, 7..9], 2), 7);
        assert_eq!(drawn_meshlets(&[0..5, 5..7], 0), 0);
        assert_eq!(drawn_meshlets(std::slice::from_ref(&(0..5)), 4), 5);
    }
}
