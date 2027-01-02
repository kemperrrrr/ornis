//! Host-side existing-pair hashing and compacted-readback decoding.

use glam::Vec3;
use ornis_gpu_avbd::broadphase::{
    D_EXISTS, D_IA, D_IB, D_MU1, D_MU2, D_NORMAL, D_POINTS, D_POINTS_OFF, D_SIGNED, D_TRIGGER,
    D_WAKE, DISCOVERED_WORDS, EXISTING_A, EXISTING_B, EXISTING_N, EXISTING_WORDS, MAX_BODIES,
    MAX_POINTS,
};

use super::types::{
    EXISTING_PROBES, EXISTING_SLOTS_PER_PAIR, GpuContactPoints, GpuDiscoveredPair, GpuExistingPair,
    GpuPairDiscoveryError, next_power_of_two,
};

const LEVER_WORDS: usize = 6;
const HASH_MULTIPLIER: u32 = 0x9E37_79B9;
const HASH_SHIFT: u32 = 16;
const MIN_EXISTING_TABLE_SLOTS: u32 = 16;

/// Power-of-two slot count of the existing-pair hash table for `existing_len`
/// staged pairs, bounded by the existing section of `capacity` discovered
/// pairs.
///
/// # Errors
/// Returns [`GpuPairDiscoveryError::Capacity`] when the table cannot hold
/// every pair within [`EXISTING_PROBES`] linear probes.
pub(super) fn existing_table_words(
    existing_len: usize,
    capacity: u32,
) -> Result<u32, GpuPairDiscoveryError> {
    let max_slots = capacity.saturating_mul(EXISTING_SLOTS_PER_PAIR);
    let table_words = next_power_of_two(
        u32::try_from(existing_len.saturating_mul(EXISTING_PROBES)).unwrap_or(u32::MAX),
    )
    .max(MIN_EXISTING_TABLE_SLOTS);
    if existing_len * EXISTING_PROBES > table_words as usize || table_words > max_slots {
        return Err(GpuPairDiscoveryError::Capacity {
            resource: "existing pairs",
            needed: table_words as u64,
            capacity: max_slots as u64,
        });
    }
    Ok(table_words)
}

/// Pack `existing` into a sentinel-initialized `words` hash table.
///
/// # Errors
/// Returns [`GpuPairDiscoveryError::Overflow`] when a pair cannot be placed
/// within [`EXISTING_PROBES`] linear probes.
pub(super) fn pack_existing_table(
    existing: &[GpuExistingPair],
    table_words: u32,
    words: &mut [f32],
) -> Result<(), GpuPairDiscoveryError> {
    for word in words.chunks_exact_mut(EXISTING_WORDS as usize) {
        word[EXISTING_A as usize] = f32::from_bits(u32::MAX);
        word[EXISTING_B as usize] = f32::from_bits(u32::MAX);
    }
    for pair in existing {
        let key = pair.a * (MAX_BODIES + 1) + pair.b;
        let hash = key.wrapping_mul(HASH_MULTIPLIER) ^ (key >> HASH_SHIFT);
        let mut placed = false;
        for probe in 0..EXISTING_PROBES {
            // Wrapping add matches the shader's hash probing; a debug build
            // must not panic when `hash + probe` crosses `u32::MAX`.
            let slot = (hash.wrapping_add(probe as u32) & (table_words - 1)) as usize;
            let at = slot * EXISTING_WORDS as usize;
            if words[at + EXISTING_A as usize].to_bits() == u32::MAX {
                words[at + EXISTING_A as usize] = f32::from_bits(pair.a);
                words[at + EXISTING_B as usize] = f32::from_bits(pair.b);
                let n = at + EXISTING_N as usize;
                words[n..n + 3].copy_from_slice(&pair.normal.to_array());
                placed = true;
                break;
            }
        }
        if !placed {
            return Err(GpuPairDiscoveryError::Overflow {
                candidates: 0,
                discovered: 0,
                capacity: table_words,
            });
        }
    }
    Ok(())
}

/// Decode `count` compacted records starting at word offset `offset_words`
/// into `out` in canonical `(ia, ib)` order, sorting only lightweight
/// `(ia, ib, record offset)` keys instead of the decoded records.
// qual:allow(complexity, magic_numbers) reason: "sort-key bit packing of the compacted readback records"
pub(super) fn decode_sorted(
    records: &[f32],
    offset_words: usize,
    count: usize,
    out: &mut Vec<GpuDiscoveredPair>,
) {
    let mut keys = Vec::with_capacity(count);
    collect_record_keys(records, offset_words, count, &mut keys);
    keys.sort_unstable();
    for &key in &keys {
        out.push(decode_record(records, (key & 0xFFFF_FFFF) as usize));
    }
}

/// Record one `(ia, ib, record offset)` sort key per compacted record.
// qual:allow(complexity, magic_numbers) reason: "record stride and sort-key bit packing of the compacted readback"
pub(super) fn collect_record_keys(
    records: &[f32],
    offset_words: usize,
    count: usize,
    keys: &mut Vec<u64>,
) {
    for i in 0..count {
        let at = offset_words + i * DISCOVERED_WORDS as usize;
        let ia = records[at + D_IA as usize] as u32;
        let ib = records[at + D_IB as usize] as u32;
        keys.push(((ia as u64) << 48) | ((ib as u64) << 32) | (at as u64));
    }
}

/// Decode the compacted record at word offset `at` into a pair.
pub(super) fn decode_record(records: &[f32], at: usize) -> GpuDiscoveredPair {
    let ia = records[at + D_IA as usize] as u32;
    let ib = records[at + D_IB as usize] as u32;
    let points = records[at + D_POINTS as usize] as u32;
    let mut levers = GpuContactPoints::new();
    for p in 0..points.min(MAX_POINTS) as usize {
        let pa = at + D_POINTS_OFF as usize + p * LEVER_WORDS;
        levers.push(
            Vec3::new(records[pa], records[pa + 1], records[pa + 2]),
            Vec3::new(records[pa + 3], records[pa + 4], records[pa + 5]),
        );
    }
    GpuDiscoveredPair {
        ia,
        ib,
        trigger: records[at + D_TRIGGER as usize] != 0.0,
        exists: records[at + D_EXISTS as usize] != 0.0,
        wake_vote: records[at + D_WAKE as usize] != 0.0,
        normal: Vec3::new(
            records[at + D_NORMAL as usize],
            records[at + D_NORMAL as usize + 1],
            records[at + D_NORMAL as usize + 2],
        ),
        mu1: records[at + D_MU1 as usize],
        mu2: records[at + D_MU2 as usize],
        signed: records[at + D_SIGNED as usize],
        points: levers,
    }
}
