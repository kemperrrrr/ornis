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

/// The records of every drawn level of `levels` under `frame`: one per
/// chunk of at most `rows` meshlets ([`meshlet_chunks`]).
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
