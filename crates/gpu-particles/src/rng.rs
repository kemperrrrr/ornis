//! Stateless hash used by the spawn kernel and the host reference.
//!
//! A particle's initial state is a pure function of the emitter seed and the
//! particle's birth id: no frame counter, no shared random state. That keeps
//! spawns in any order (threads, workgroups, whole frames) producing the same
//! record, which is what lets the host reference compare against the GPU
//! element by element after sorting by birth id.

use ornis_gpu_abi::particles::HASH_MANTISSA_SHIFT;
use ornis_gpu_abi::particles::HASH_MUL_A;
use ornis_gpu_abi::particles::HASH_MUL_B;
use ornis_gpu_abi::particles::HASH_SHIFT_A;
use ornis_gpu_abi::particles::HASH_SHIFT_B;
use ornis_gpu_abi::particles::HASH_SHIFT_C;
use ornis_gpu_abi::particles::STREAM_GOLDEN;
use ornis_gpu_abi::particles::UNIT_SCALE;

/// Finalizer hash of one `u32` (the murmur-style avalanche).
///
/// Pure wrapping arithmetic: the host reference calls this same function, so
/// the CPU and the GPU see the identical bit pattern.
#[must_use]
// qual:allow(dry, duplicate) reason: "the host reference mirrors this finalizer on purpose: a parity gate must not share the code it checks"
pub fn hash_u32(value: u32) -> u32 {
    let mut x = value;
    x ^= x >> HASH_SHIFT_A;
    x = x.wrapping_mul(HASH_MUL_A);
    x ^= x >> HASH_SHIFT_B;
    x = x.wrapping_mul(HASH_MUL_B);
    x ^= x >> HASH_SHIFT_C;
    x
}

/// Uniform in `[0, 1)` of stream `stream` for `seed`.
///
/// The top 24 bits of the hash are exact in `f32`, so the conversion never
/// rounds differently on the two sides.
#[must_use]
pub fn hash_unit(seed: u32, stream: u32) -> f32 {
    let stream_hash = hash_u32(stream.wrapping_add(STREAM_GOLDEN));
    let hash = hash_u32(seed ^ stream_hash);
    (hash >> HASH_MANTISSA_SHIFT) as f32 * UNIT_SCALE
}
