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
//! * `libm::floorf`/`copysignf`/`fabsf`/`modff` and the math functions
//!   (`sinf`/`cosf`/`tanf`/`expf`/`logf`/`sqrtf`/`powf`/`atan2f`/`fmodf`) are a
//!   third-party `no_std` crate from crates.io, used the way a real kernel
//!   would. Their software bodies are exactly the kind of IR the translator
//!   cannot lower (`f64`, integer tables, a `phi` forest); a call that survives
//!   inlining must become a WGSL builtin instead. `copysignf` still proves the
//!   ordinary linked-body path. `modff` returns a literal `{ float, float }`,
//!   kept at a call boundary by [`split_pair`].
//!
//! `libm` is also what the host build runs, so [`evaluate`] is the parity
//! oracle: the GPU result of the same expression has to match it.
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
/// Field tag of a `u32` in `ornis_gpu.types`.
const TAG_U32: u8 = ornis_gpu_shader::TYPE_TAG_U32;

/// Field index of the wave weight in [`CrossParams`].
pub const WEIGHT_FIELD: usize = 1;
/// Field index of the loop's trip count in [`CrossParams`].
///
/// The count comes from the uniform rather than a constant on purpose: with a
/// constant `n` the caller's `weighted_sum` is inlined and fully unrolled, so
/// the checked-in WGSL would contain a straight-line expression and prove
/// nothing about lowering a loop from another crate. A runtime trip count keeps
/// the `loop` in the artifact.
pub const TERMS_FIELD: usize = 2;

/// Half-width of the `smoothstep` window [`evaluate`] shapes the wave with.
const BUMP_EDGE: f32 = 1.0;
/// Scale applied to the wave before the floor, so the result steps visibly.
const FLOOR_SCALE: f32 = 4.0;
/// Bias that keeps a rounded wave from landing on a step boundary.
const FLOOR_BIAS: f32 = 0.5;
/// `z` value whose `libm::copysignf` result flips the bump's sign.
const SIGN_PIVOT: f32 = 0.25;
/// Scale applied before the trigonometry, keeping `tan` away from its poles.
const TRIG_SCALE: f32 = 0.5;
/// Offset that keeps `log`, `sqrt` and `pow` on positive inputs.
const DOMAIN_BIAS: f32 = 2.0;
/// Exponent of the `pow` term; unlike `sqrtf`, it also exercises `powf`.
const ROOT_POWER: f32 = 0.5;
/// Offset of the `atan2` denominator, so it never crosses zero.
const DIRECTION_PIVOT: f32 = 3.0;
/// Scale and bias of the `fmod` dividend.
const WRAP_SCALE: f32 = 4.0;
/// Bias of the `fmod` dividend.
const WRAP_BIAS: f32 = 1.0;
/// Divisor of the `fmod` term.
const WRAP_DIVISOR: f32 = 2.0;

/// Group-0 binding-0 uniform: one `vec4`, the weight, and the loop's trip count.
///
/// The leading `vec4` keeps the weight at a 16-byte boundary, which is where a
/// std140 scalar after a vector lives; a single-field struct would not exercise
/// the field table the translator walks.
pub struct CrossParams;

impl GpuStruct for CrossParams {
    const ID: u32 = 0;
    const FIELD_TAGS: &'static [u8] = &[TAG_VEC4, TAG_F32, TAG_U32];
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
    let terms = params.field_u32::<TERMS_FIELD>();
    dst.store(id, evaluate(x, y, z, phase, weight, terms));
}

/// Split `z` into its fractional and integral parts through `libm::modff`.
///
/// `#[inline(never)]` keeps the `{ float, float }` return at a function boundary:
/// once LLVM inlines the call, rustc scalarizes the pair and the IR no longer
/// carries the aggregate `call`/`extractvalue` this fixture exists to exercise.
#[inline(never)]
#[must_use]
fn split_pair(z: f32) -> (f32, f32) {
    libm::modff(z)
}

/// The shader expression, callable from the host as the parity oracle.
///
/// `cs_main` calls it, and the parity test calls it with the same arguments it
/// binds on the GPU. The `#[inline(always)]` only affects how the *host* build
/// compiles it; inside the kernel the body is inlined into the entry, while the
/// cross-crate calls it makes stay calls.
#[inline(always)]
#[must_use]
pub fn evaluate(x: f32, y: f32, z: f32, phase: f32, weight: f32, terms: u32) -> f32 {
    // Workspace crate, three calls, none of them inlineable across the boundary.
    let waved = ornis_gpu_wave::wave(x, phase);
    let bump = ornis_gpu_wave::smoothstep(y - BUMP_EDGE, y + BUMP_EDGE, z);
    // Third-party `no_std` crate: a bit-twiddling floor and a sign transfer.
    let floored = libm::floorf(waved * FLOOR_SCALE + FLOOR_BIAS);
    let signed = libm::copysignf(bump, z - SIGN_PIVOT);
    // `modff`'s pair crosses a real aggregate return, so the linked call carries
    // `{ float, float }` across a function. Scale one member and subtract the
    // other: swapping the fields changes the host oracle, not just the GPU.
    let (fraction, integral) = split_pair(z);
    let magnitude = integral * 2.0 - fraction;
    // A real loop in the workspace crate: `terms` is a uniform, so the trip
    // count is unknown at compile time and the loop survives into the WGSL.
    let sum = ornis_gpu_wave::weighted_sum(weight, terms);
    // The remaining f32 math of the third-party crate. Their software bodies
    // compute in `f64` or walk integer tables, neither of which WGSL has, so a
    // surviving call becomes a builtin. `logf`'s f32-only body is inlined by
    // rustc at this opt level and lowers directly; every operation is still
    // here, so the parity gate covers the whole set on a real GPU.
    let angle = waved * TRIG_SCALE;
    let trig = libm::sinf(angle) + libm::cosf(angle) + libm::tanf(angle);
    let domain = magnitude + DOMAIN_BIAS;
    let growth = libm::expf(phase);
    let decay = libm::logf(domain);
    let root = libm::sqrtf(domain);
    let power = libm::powf(root, ROOT_POWER);
    // A negative base with an integer exponent is the domain WGSL `pow`
    // leaves undefined; `terms` is the uniform's integer count, so the sign
    // is well defined and the parity sweep covers even and odd exponents.
    let negative_power = libm::powf(-domain, terms as f32);
    let direction = libm::atan2f(y, x + DIRECTION_PIVOT);
    let wrap = libm::fmodf(waved * WRAP_SCALE + WRAP_BIAS, WRAP_DIVISOR);
    floored
        + signed
        + magnitude
        + sum
        + trig
        + growth
        + decay
        + root
        + power
        + negative_power
        + direction
        + wrap
}
