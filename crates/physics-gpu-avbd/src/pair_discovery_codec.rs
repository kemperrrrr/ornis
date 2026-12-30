//! Host-side existing-pair hashing, bitonic stage layout, and readback decoding.

use glam::Vec3;
use ornis_gpu_avbd::broadphase::{
    COUNTER_CANDIDATES, COUNTER_DISCOVERED, COUNTER_OVERFLOW, D_EXISTS, D_IA, D_IB, D_MU1, D_MU2,
    D_NORMAL, D_POINTS, D_POINTS_OFF, D_SIGNED, D_TRIGGER, D_WAKE, DISCOVERED_WORDS, EXISTING_A,
    EXISTING_B, EXISTING_N, EXISTING_WORDS, MAX_BODIES, MAX_POINTS, SORT_SENTINEL,
};

use super::types::{
    EXISTING_PROBES, GpuDiscoveredPair, GpuExistingPair, GpuPairDiscoveryError,
    GpuPairDiscoveryOutput, next_power_of_two,
};

const LEVER_WORDS: usize = 6;
const HASH_MULTIPLIER: u32 = 0x9E37_79B9;
const HASH_SHIFT: u32 = 16;
const MIN_EXISTING_TABLE_SLOTS: u32 = 16;
const J_SHIFT_BITS: u32 = 8;

pub(super) fn pack_existing_table(
    existing: &[GpuExistingPair],
    sort_capacity: u32,
) -> Result<(u32, Vec<f32>), GpuPairDiscoveryError> {
    let table_words = next_power_of_two(
        u32::try_from(existing.len().saturating_mul(EXISTING_PROBES)).unwrap_or(u32::MAX),
    )
    .max(MIN_EXISTING_TABLE_SLOTS)
    .min(sort_capacity * 2);
    if existing.len() * EXISTING_PROBES > table_words as usize {
        return Err(GpuPairDiscoveryError::Capacity {
            resource: "existing pairs",
            needed: (existing.len() * EXISTING_PROBES) as u64,
            capacity: table_words as u64,
        });
    }
    let mut words = vec![0.0f32; table_words as usize * EXISTING_WORDS as usize];
    for word in words.chunks_exact_mut(EXISTING_WORDS as usize) {
        word[EXISTING_A as usize] = f32::from_bits(u32::MAX);
        word[EXISTING_B as usize] = f32::from_bits(u32::MAX);
    }
    for pair in existing {
        let key = pair.a * (MAX_BODIES + 1) + pair.b;
        let hash = key.wrapping_mul(HASH_MULTIPLIER) ^ (key >> HASH_SHIFT);
        let mut placed = false;
        for probe in 0..EXISTING_PROBES {
            let slot = ((hash + probe as u32) & (table_words - 1)) as usize;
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
    Ok((table_words, words))
}

pub(super) fn bitonic_stage_shifts(sort_capacity: u32, uniform_align: u64) -> Vec<(u64, u32)> {
    let log2 = u32::BITS - sort_capacity.leading_zeros() - 1;
    let mut stages = Vec::new();
    for k_shift in 1..=log2 {
        for j_shift in (0..k_shift).rev() {
            let offset = (stages.len() as u64 + 1) * uniform_align;
            stages.push((offset, k_shift | (j_shift << J_SHIFT_BITS)));
        }
    }
    stages
}

pub(super) fn decode_readback(
    counters: &[u32],
    keys: &[u32],
    discovered: &[f32],
    sort_capacity: u32,
) -> Result<GpuPairDiscoveryOutput, GpuPairDiscoveryError> {
    let count = counters[COUNTER_DISCOVERED as usize];
    let candidate_count = counters[COUNTER_CANDIDATES as usize];
    if counters[COUNTER_OVERFLOW as usize] != 0 {
        return Err(GpuPairDiscoveryError::Overflow {
            candidates: candidate_count,
            discovered: count,
            capacity: sort_capacity,
        });
    }
    let count = count.min(sort_capacity);
    let mut out = Vec::with_capacity(count as usize);
    for slot in 0..count as usize {
        let key = keys[slot * 2];
        if key == SORT_SENTINEL {
            return Err(GpuPairDiscoveryError::MalformedSortKey { slot: slot as u32 });
        }
        let origin = keys[slot * 2 + 1] as usize;
        if origin >= sort_capacity as usize {
            return Err(GpuPairDiscoveryError::MalformedSortKey { slot: slot as u32 });
        }
        let at = origin * DISCOVERED_WORDS as usize;
        let points = discovered[at + D_POINTS as usize] as u32;
        let mut levers = Vec::with_capacity(points.min(MAX_POINTS) as usize);
        for p in 0..points.min(MAX_POINTS) as usize {
            let pa = at + D_POINTS_OFF as usize + p * LEVER_WORDS;
            levers.push((
                Vec3::new(discovered[pa], discovered[pa + 1], discovered[pa + 2]),
                Vec3::new(discovered[pa + 3], discovered[pa + 4], discovered[pa + 5]),
            ));
        }
        out.push(GpuDiscoveredPair {
            ia: discovered[at + D_IA as usize] as u32,
            ib: discovered[at + D_IB as usize] as u32,
            trigger: discovered[at + D_TRIGGER as usize] != 0.0,
            exists: discovered[at + D_EXISTS as usize] != 0.0,
            wake_vote: discovered[at + D_WAKE as usize] != 0.0,
            normal: Vec3::new(
                discovered[at + D_NORMAL as usize],
                discovered[at + D_NORMAL as usize + 1],
                discovered[at + D_NORMAL as usize + 2],
            ),
            mu1: discovered[at + D_MU1 as usize],
            mu2: discovered[at + D_MU2 as usize],
            signed: discovered[at + D_SIGNED as usize],
            points: levers,
        });
    }
    Ok(GpuPairDiscoveryOutput {
        pairs: out,
        candidates: candidate_count,
    })
}
