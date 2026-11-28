//! Shader kernel that calls across crate boundaries.
//!
//! The kernel itself is one short `#[gpu_entry]`; what it proves is the calls:
//!
//! * `ornis_gpu_wave::wave`/`smoothstep`/`weighted_sum` are ordinary `pub fn`
//!   of another workspace crate, deliberately not `#[inline]`, so rustc emits
//!   them as external `declare`s in this crate's IR. Before the closure was
//!   linked into one module, translating this kernel failed on the first call
//!   (`llvm ir is outside the supported subset … Call { callee: …
//!   ornis_gpu_wave4wave }`).
//! * `libm::floorf`/`copysignf`/`fabsf` are a third-party `no_std` crate from
//!   crates.io, used the way a real kernel would. `floorf` alone is a bit-twiddling
//!   body with a module constant table and a five-arm `phi`, which is exactly the
//!   IR a hand-written kernel never produces.
//!
//! `libm` is also what the host build runs, so `cross_crate_reference` below is
//! the parity oracle: the GPU result of the same expression has to match it.
//! `ornis-gpu-wave` is `no_std` too, so the host build of this crate computes
//! with the same functions the shader calls.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;

/// `f32` words in one input record: `(x, y, z, phase)`.
pub const RECORD_WORDS: u32 = 4;

/// Word offset of the record's `x` within a record [`RECORD_WORDS`] wide.
const LANE_X: u32 = 0;
/// Word offset of `y`.
const LANE_Y: u32 = 1;
/// Word offset of `z`.
const LANE_Z: u32 = 2;
/// Word offset of the wave phase.
const LANE_PHASE: u32 = 3;

/// Field tag of a `vec4<f32>` in `ornis_gpu.types`.
const TAG_VEC4: u8 = ornis_gpu_shader::TYPE_TAG_VEC4;
/// Field tag of an `f32` in `ornis_gpu.types`.
const TAG_F32: u8 = ornis_gpu_shader::TYPE_TAG_F32;

/// Field index of the wave weight in [`CrossParams`].
pub const WEIGHT_FIELD: usize = 1;

/// Half-width of the `smoothstep` window [`evaluate`] shapes the wave with.
const BUMP_EDGE: f32 = 1.0;
/// Scale applied to the wave before the floor, so the result steps visibly.
const FLOOR_SCALE: f32 = 4.0;
/// Bias that keeps a rounded wave from landing on a step boundary.
const FLOOR_BIAS: f32 = 0.5;
/// `z` value whose `libm::copysignf` result flips the bump's sign.
const SIGN_PIVOT: f32 = 0.25;
/// Terms [`ornis_gpu_wave::weighted_sum`] adds: one small bounded loop.
const WEIGHTED_TERMS: u32 = 3;

/// Group-0 binding-0 uniform: one `vec4` the kernel never reads and the weight.
///
/// The leading `vec4` keeps the weight at a 16-byte boundary, which is where a
/// std140 scalar after a vector lives; a single-field struct would not exercise
/// the field table the translator walks.
pub struct CrossParams;

impl GpuStruct for CrossParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[TAG_VEC4, TAG_F32];
}

/// One shader invocation: a cross-crate wave plus the `libm` floor and sign.
///
/// The expression is the one [`evaluate`] computes on the host, so a GPU result
/// that disagrees with the reference means the linked call was translated
/// differently — the parity gate this file exists for.
#[gpu_entry(compute(threads(64)))]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
pub fn cs_main(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<CrossParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
) {
    if id >= src.len() / RECORD_WORDS {
        return;
    }
    let base = id * RECORD_WORDS;
    let x = src.load(base + LANE_X);
    let y = src.load(base + LANE_Y);
    let z = src.load(base + LANE_Z);
    let phase = src.load(base + LANE_PHASE);
    let weight = params.field_f32::<WEIGHT_FIELD>();
    dst.store(id, evaluate(x, y, z, phase, weight));
}

/// The shader expression, callable from the host as the parity oracle.
///
/// Kept next to [`cs_main`] and identical to it so the reference is written
/// once: the entry would otherwise have to duplicate the arithmetic, and a
/// parity test comparing two hand-copied expressions proves nothing.
///
/// The `#[inline(always)]` here is for the *host* build only — this function is
/// not part of the kernel — and it is what keeps the cross-crate calls visible
/// instead of hiding them behind a local helper.
#[inline(always)]
#[must_use]
pub fn evaluate(x: f32, y: f32, z: f32, phase: f32, weight: f32) -> f32 {
    // Workspace crate, three calls, none of them inlineable across the boundary.
    let waved = ornis_gpu_wave::wave(x, phase);
    let bump = ornis_gpu_wave::smoothstep(y - BUMP_EDGE, y + BUMP_EDGE, z);
    // Third-party `no_std` crate: a bit-twiddling floor and a sign transfer.
    let floored = libm::floorf(waved * FLOOR_SCALE + FLOOR_BIAS);
    let signed = libm::copysignf(bump, z - SIGN_PIVOT);
    let magnitude = libm::fabsf(z);
    // One bounded loop, in the workspace crate, weighted by the uniform.
    let sum = ornis_gpu_wave::weighted_sum(weight, WEIGHTED_TERMS);
    floored + signed + magnitude + sum
}
