//! The level records of the meshlet culling (#235): one per dispatch, a
//! uniform offset apart in one buffer the dispatches bind at a dynamic
//! offset.

use super::PARAMS_BYTES;
use crate::meshlet_cull::{MeshletFrame, MeshletParams, meshlet_chunks};

/// Bytes between two level records under `limits`.
pub(super) fn record_stride(limits: &wgpu::Limits) -> u64 {
    PARAMS_BYTES.next_multiple_of(u64::from(limits.min_uniform_buffer_offset_alignment))
}

/// Bytes of a record buffer holding `count` records `stride` apart,
/// rounded up to a power of two of records (at least one).
pub(super) fn records_bytes(stride: u64, count: usize) -> u64 {
    stride * (count.max(1) as u64).next_power_of_two()
}

/// The dynamic offset of record `index`, `stride` bytes apart.
///
/// The records stay far below `u32::MAX` bytes: at most a chunk per
/// `rows` meshlets of each of the `MAX_LOD_LEVELS` levels, `rows` the
/// device's workgroup limit (65 535 by default), so with `u32` meshlets
/// about 2¹⁸ records, 64 MiB at a 256-byte stride. Only the gate's lowered
/// `rows` (`limit_rows`) could pass it, which the debug assertion catches;
/// a release build would bind the unaligned `u32::MAX`, which wgpu's
/// validation rejects, and never read another record.
pub(super) fn record_offset(index: usize, stride: u64) -> u32 {
    let offset = index as u64 * stride;
    debug_assert!(
        offset <= u64::from(u32::MAX),
        "record {index} at {offset} bytes passes a dynamic offset"
    );
    u32::try_from(offset).unwrap_or(u32::MAX)
}

/// The records of every drawn level of `levels` under `frame`: one per
/// chunk of at most `rows` meshlets ([`meshlet_chunks`]), each numbered by
/// its place.
pub(super) fn level_records(
    frame: &MeshletFrame,
    levels: &[std::ops::Range<u32>],
    drawn: u32,
    rows: u32,
) -> Vec<MeshletParams> {
    levels
        .iter()
        .take(drawn as usize)
        .zip(0..)
        .flat_map(|(meshlets, level)| {
            meshlet_chunks(meshlets, rows).map(move |chunk| frame.level(level, &chunk))
        })
        .zip(0..)
        .map(|(params, record)| MeshletParams { record, ..params })
        .collect()
}

/// The bytes of `records` at `stride` bytes each (at least one record's
/// room), as the record buffer holds them.
pub(super) fn record_bytes(records: &[MeshletParams], stride: u64) -> Vec<u8> {
    let stride = usize::try_from(stride).unwrap_or(usize::MAX);
    let mut bytes = vec![0u8; stride * records.len().max(1)];
    for (chunk, record) in bytes.chunks_exact_mut(stride).zip(records) {
        chunk[..size_of::<MeshletParams>()].copy_from_slice(bytemuck::bytes_of(record));
    }
    bytes
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};

    use super::{level_records, record_offset};
    use crate::meshlet_cull::{MeshletFrame, MeshletScreen, MeshletView};

    #[test]
    fn the_records_are_numbered_by_their_place() {
        let view = MeshletView {
            view_proj: Mat4::IDENTITY,
            eye: Vec3::ZERO,
            backface: false,
            screen: None,
            lod_scale: None,
            reverse_z: false,
        };
        let frame = MeshletFrame {
            group_limit: 9,
            ..MeshletFrame::new(&view, 100, 50)
        };
        // Two levels of 5 and 2 meshlets in chunks of at most 2, the third
        // level not drawn.
        let records = level_records(&frame, &[0..5, 5..7, 7..9], 2, 2);
        let numbers: Vec<u32> = records.iter().map(|record| record.record).collect();
        assert_eq!(numbers, [0, 1, 2, 3]);
        let chunks: Vec<(u32, u32)> = records
            .iter()
            .map(|record| (record.first_meshlet, record.meshlets))
            .collect();
        assert_eq!(chunks, [(0, 2), (2, 2), (4, 1), (5, 2)]);
        assert!(records.iter().all(|record| record.group_limit == 9));
    }

    #[test]
    fn every_record_carries_the_frame_s_projection() {
        // The triangle stream's pass binds record 0 only (dynamic offset
        // 0) for the projection, the target and the cone switch: every
        // record of every level and chunk must carry the frame's.
        let view_proj = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let view = MeshletView {
            view_proj,
            eye: Vec3::ONE,
            backface: true,
            screen: Some(MeshletScreen {
                view_proj,
                size: (640, 480),
            }),
            lod_scale: None,
            reverse_z: false,
        };
        let frame = MeshletFrame::new(&view, 100, 50);
        let records = level_records(&frame, &[0..5, 5..7, 7..9], 3, 2);
        assert!(records.len() > 1);
        let shared: Vec<_> = records
            .iter()
            .map(|record| {
                (
                    record.view_proj,
                    record.width,
                    record.height,
                    record.backface,
                )
            })
            .collect();
        let first = (view_proj.to_cols_array_2d(), 640, 480, 1);
        assert!(shared.iter().all(|&record| record == first), "{shared:?}");
    }

    #[test]
    fn a_record_offset_is_its_index_times_the_stride() {
        assert_eq!(record_offset(0, 256), 0);
        assert_eq!(record_offset(3, 256), 768);
    }
}
