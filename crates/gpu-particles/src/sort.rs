//! Bitonic sort stages over the destination list.
//!
//! One dispatch per compare-exchange stage: a stage reads and writes the same
//! storage buffer, so the barrier wgpu inserts between passes is the global
//! sync a workgroup-local sort cannot provide across workgroups. The host
//! dispatches `log2(capacity) * (log2(capacity) + 1) / 2` stages with
//! `(k_shift, j_shift)` in the parameter uniform.
//!
//! The list is padded to the power-of-two capacity with sentinel keys
//! ([`SENTINEL_KEY`]) before the first
//! stage, so the network always sorts a full power of two and the live records
//! end up in its first `count` slots. Only the key (and the sentinel birth id,
//! for readbacks) of a padded slot is written: the slot is never drawn.

use ornis_gpu_abi::particles::BIRTH;
use ornis_gpu_abi::particles::COL_LIST;
use ornis_gpu_abi::particles::EVENT_DROPS;
use ornis_gpu_abi::particles::EVENT_HEAD;
use ornis_gpu_abi::particles::KEY;
use ornis_gpu_abi::particles::QUERY_COUNTER;
use ornis_gpu_abi::particles::RECORD_WORDS;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::gpu_entry;

use crate::Params;
use crate::ParticleParams;
use crate::column;
use crate::record::swap_dst;
use ornis_gpu_abi::particles::SENTINEL_BIRTH;
use ornis_gpu_abi::particles::SENTINEL_KEY;
use ornis_gpu_shader::Uniform;

/// The destination counter word of the ping-pong pair.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn write_word(params: Params) -> u32 {
    let (_, counter_write, _, _) = column::<{ COL_LIST }>(params);
    counter_write as u32
}

/// List capacity in records (a power of two).
#[inline(always)]
fn capacity(params: Params) -> u32 {
    let (capacity, _, _, _) = column::<{ COL_LIST }>(params);
    capacity as u32
}

/// Zeroes the destination counter word, the event ring and the collider
/// query counter of this frame, so the simulate and spawn dispatches of the
/// same recording start from an empty list, an empty ring and a zero query
/// count.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(1)))]
pub fn cs_main_clear(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
) {
    let word = write_word(params);
    let old = counters.atomic_add(word, 0);
    counters.atomic_add(word, 0u32.wrapping_sub(old));
    let head = counters.atomic_add(EVENT_HEAD, 0);
    counters.atomic_add(EVENT_HEAD, 0u32.wrapping_sub(head));
    let drops = counters.atomic_add(EVENT_DROPS, 0);
    counters.atomic_add(EVENT_DROPS, 0u32.wrapping_sub(drops));
    let queries = counters.atomic_add(QUERY_COUNTER, 0);
    counters.atomic_add(QUERY_COUNTER, 0u32.wrapping_sub(queries));
}

/// Overwrites every slot past the live count with a sentinel key, so the
/// bitonic network sorts a full padded list.
///
/// Only the sort key (and the sentinel id, for readbacks) is written: the
/// padded slots are never drawn, and storing a whole constant record lowers
/// to a constant memcpy the shader subset does not support.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_pad(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
) {
    let count = counters.atomic_add(write_word(params), 0);
    let capacity = capacity(params);
    let live = if count < capacity { count } else { capacity };
    let slot = live + id;
    if slot < capacity {
        // The padded slots are never drawn: the sort compares the key only,
        // so the sentinel writes its maximal key and id instead of a whole
        // constant record (a full-record store lowers to a constant memcpy
        // the shader subset does not support).
        dst.store(slot * RECORD_WORDS + KEY, SENTINEL_KEY);
        dst.store(slot * RECORD_WORDS + BIRTH, SENTINEL_BIRTH);
    }
}

/// One bitonic compare-exchange stage: thread `id` handles the pair
/// `(i, i ^ j)` of the `i` with bit `j` clear.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_sort(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
) {
    let (capacity, _, k_shift, j_shift) = column::<{ COL_LIST }>(params);
    let capacity = capacity as u32;
    let k = 1u32 << (k_shift as u32);
    let j = 1u32 << (j_shift as u32);
    let shift = j_shift as u32;
    let i = ((id >> shift) << (shift + 1)) | (id & (j - 1));
    if i < capacity {
        let partner = i ^ j;
        let first = i * RECORD_WORDS;
        let second = partner * RECORD_WORDS;
        let key_first = dst.load(first + KEY);
        let key_second = dst.load(second + KEY);
        let ascending = (i & k) == 0;
        let mut exchange = false;
        if ascending {
            if key_first > key_second {
                exchange = true;
            }
        } else {
            if key_first < key_second {
                exchange = true;
            }
        }
        if exchange {
            swap_dst(dst, first, second);
        }
    }
}
