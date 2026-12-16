//! Layout and room of the meshlet culling's instance lists (#235): one list
//! per meshlet, each with a whole culler region's room, so no kept pair is
//! ever dropped — at the price of `meshlets × region` slots.
//!
//! The lists live in one storage buffer the kernel binds whole, so they
//! must fit one storage binding (`max_storage_buffer_binding_size`, at
//! least 128 MiB): about 32 meshlets at a million-instance region — and
//! `u32` words, as the kernel and the draws' first instances address
//! them. On a device with `INDIRECT_FIRST_INSTANCE` the draw binds them
//! whole too, a meshlet's first instance selecting its list; otherwise it
//! binds each list at its own (aligned) offset. A
//! culler too large for that keeps the instance draw, which
//! [`MeshletDrawStatus::ListsTooLarge`](crate::MeshletDrawStatus::ListsTooLarge)
//! reports. The buffer only grows while the culling lives; turning it off
//! ([`set_meshlet_culling`](crate::Renderer3D::set_meshlet_culling)) frees it.

use std::num::NonZeroU64;

use super::occlusion::PAIR_WORDS;
use super::wiring::grown;
use super::{DRAW_USAGE, MeshletCull, OUTPUT_USAGE, WORD_BYTES, WORKGROUP};
use crate::meshlet_cull::MESHLET_DRAW_FEATURES;
use crate::meshlet_cull::MeshletGeometry;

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
    /// Whether one multi-draw draws every meshlet: the device has
    /// [`MESHLET_DRAW_FEATURES`], so the lists bind at once (no offset to
    /// align) and each draw record's first instance selects its list.
    at_once: bool,
}

impl ListLimits {
    /// The list limits of a device of `limits` and `features`.
    pub(super) fn of(limits: &wgpu::Limits, features: wgpu::Features) -> Self {
        let align = limits.min_storage_buffer_offset_alignment / WORD_BYTES as u32;
        let at_once = features.contains(MESHLET_DRAW_FEATURES);
        Self {
            align: match at_once {
                true => 1,
                false => align.max(1),
            },
            max_bytes: limits
                .max_storage_buffer_binding_size
                .min(limits.max_buffer_size),
            at_once,
        }
    }

    /// Whether one multi-draw draws every meshlet: the device has
    /// [`MESHLET_DRAW_FEATURES`].
    pub(super) fn at_once(self) -> bool {
        self.at_once
    }

    /// Words between two meshlets' first instances for lists `stride`
    /// words apart: `stride` when one multi-draw draws them all, `0` when
    /// each meshlet binds its own list.
    pub(super) fn base_stride(self, stride: u32) -> u32 {
        match self.at_once {
            true => stride,
            false => 0,
        }
    }

    /// The list groups of `meshlets` meshlets' lists of `region` slots:
    /// how many (one over all the lists for a multi-draw, at most one,
    /// else one per meshlet) and the size each binds ([`None`]: to the
    /// buffer's end).
    pub(super) fn groups(self, meshlets: u32, region: u32) -> (u32, Option<NonZeroU64>) {
        match self.at_once {
            true => (meshlets.min(1), None),
            false => (
                meshlets,
                NonZeroU64::new(u64::from(region.max(1)) * WORD_BYTES),
            ),
        }
    }

    /// Words between two lists of a culler with `region` slots per region:
    /// the region rounded up to the alignment, at least one slot.
    pub(super) fn stride(self, region: u32) -> u32 {
        region.max(1).next_multiple_of(self.align)
    }

    /// Deferred pairs the two-phase culling has room for: every pair of
    /// `meshlets` meshlets and a region of `region` slots each, at most
    /// what one late dispatch of `group_limit` workgroups covers and what
    /// one storage binding holds (the pairs, then their count).
    pub(super) fn deferred_room(self, (meshlets, region): (u32, u32), group_limit: u32) -> u32 {
        let pairs = u64::from(meshlets) * u64::from(region);
        let dispatch = u64::from(group_limit) * u64::from(WORKGROUP);
        let binding = (self.max_bytes / (WORD_BYTES * PAIR_WORDS)).saturating_sub(1);
        u32::try_from(pairs.min(dispatch).min(binding)).unwrap_or(u32::MAX)
    }

    /// Bytes of the lists of `meshlets` meshlets `stride` words apart, when
    /// they fit; [`None`] when they pass one storage binding or `u32`
    /// words.
    pub(super) fn output_bytes(self, meshlets: u32, stride: u32) -> Option<u64> {
        let words = u64::from(meshlets) * u64::from(stride);
        words
            .checked_mul(WORD_BYTES)
            .filter(|&bytes| bytes <= self.max_bytes && words <= u64::from(u32::MAX))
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

impl MeshletCull {
    /// Grows the lists to `geometry`'s meshlets of the levels up to the
    /// level limit at a stride holding `region` slots each, and the draw
    /// buffer to its records; the stride,
    /// or [`None`] (nothing grown) when the lists pass one storage binding.
    pub(super) fn fit_lists(
        &mut self,
        device: &wgpu::Device,
        region: u32,
        geometry: &MeshletGeometry,
    ) -> Option<u32> {
        let stride = self.list_limits.stride(region);
        let room = drawn_meshlets(&geometry.levels, self.level_limit);
        let output = self.list_limits.output_bytes(room, stride);
        output.map(|bytes| {
            let lists = ("meshlet lists", OUTPUT_USAGE);
            self.output = grown(device, (&self.output, bytes), lists);
            // The deferred count of the two-phase culling follows the
            // records, then the triangle stream's words.
            let tail = WORD_BYTES + super::stream::STREAM_TAIL_BYTES;
            let draws = (&self.draw, geometry.draws.size() + tail);
            self.draw = grown(device, draws, ("meshlet draws", DRAW_USAGE));
            stride
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::{ListLimits, drawn_meshlets};
    use crate::meshlet_cull::MESHLET_DRAW_FEATURES;

    /// Limits of a 256-byte storage alignment and a 1 KiB binding on a
    /// device of `features`.
    fn small_of(features: wgpu::Features) -> ListLimits {
        let limits = wgpu::Limits {
            min_storage_buffer_offset_alignment: 256,
            max_storage_buffer_binding_size: 1024,
            ..wgpu::Limits::default()
        };
        ListLimits::of(&limits, features)
    }

    /// [`small_of`] without the multi-draw: one list group per meshlet.
    fn small() -> ListLimits {
        small_of(wgpu::Features::empty())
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
        let huge = ListLimits::of(
            &wgpu::Limits {
                max_storage_buffer_binding_size: u64::MAX,
                max_buffer_size: u64::MAX,
                ..wgpu::Limits::default()
            },
            wgpu::Features::empty(),
        );
        assert_eq!(huge.output_bytes(1 << 16, 1 << 16), None, "past u32 words");
        assert_eq!(huge.output_bytes(1 << 15, 1 << 16), Some(1_u64 << 33));
    }

    #[test]
    fn one_multi_draw_binds_every_list_at_once() {
        let at_once = small_of(MESHLET_DRAW_FEATURES);
        assert!(at_once.at_once() && !small().at_once());
        assert_eq!(at_once.stride(65), 65, "no offset to align");
        assert_eq!(at_once.base_stride(65), 65);
        assert_eq!(small().base_stride(128), 0, "each list from instance 0");
        assert_eq!(at_once.groups(7, 65), (1, None));
        assert_eq!(at_once.groups(0, 65), (0, None));
        assert_eq!(small().groups(7, 65), (7, NonZeroU64::new(260)));
    }

    #[test]
    fn the_deferred_room_fits_the_pairs_the_dispatch_and_the_binding() {
        // 1 KiB holds 128 pairs of two words, less the count's slot.
        assert_eq!(small().deferred_room((4, 8), 9), 32, "every pair");
        assert_eq!(small().deferred_room((4, 8), 0), 0, "no dispatch");
        assert_eq!(small().deferred_room((64, 64), 1), 64, "one workgroup");
        assert_eq!(small().deferred_room((64, 64), 9), 127, "one binding");
    }

    #[test]
    fn the_drawn_meshlets_end_at_the_last_drawn_level() {
        assert_eq!(drawn_meshlets(&[0..5, 5..7, 7..9], 2), 7);
        assert_eq!(drawn_meshlets(&[0..5, 5..7], 0), 0);
        assert_eq!(drawn_meshlets(std::slice::from_ref(&(0..5)), 4), 5);
    }
}
