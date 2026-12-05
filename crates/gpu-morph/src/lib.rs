//! Morph targets ("blend shapes") as a compute pre-pass (issue #153).
//!
//! One invocation per *vertex slot* reads the base vertex row, the staged
//! morph record and the per-instance weights, and writes the morphed row to a
//! second vertex buffer. Classic, skinned, forward and shadow pipelines then
//! read that output **unchanged**, so one morphed buffer serves the colour and
//! the depth pass of the same draw — and a morph is applied once per slot
//! instead of once per index occurrence.
//!
//! # Why a pre-pass and not the vertex stage
//!
//! Morph deltas are indexed by *vertex slot*. In an indexed draw,
//! `@builtin(vertex_index)` is the **index value**, not the slot, so a vertex
//! stage would have to bind the index buffer as storage to find the delta — and
//! it would still re-apply that delta once per triangle sharing the slot. The
//! pre-pass has neither problem.
//!
//! # Order
//!
//! Morphs apply **before** skinning: this pass morphs the bind pose, and the
//! skinned vertex stage blends the result. That matches
//! `ornis_animation::apply_morphs` feeding `ornis_animation::skin_vertices`.
//!
//! # Layout
//!
//! Bindings are word-addressed (`Storage<u32>`), the shape the skinning stage
//! reads its palette with: the host stages `#[repr(C)]` rows, deltas are read
//! with `f32::from_bits`, and the two header counts are plain `u32` words. See
//! `ornis_render::morph` for the staging side.
//!
//! | binding | words | meaning |
//! |---|---|---|
//! | 0 | `vertex_count · words_per_vertex` | base vertex rows |
//! | 1 | the instance's morph record | active count, then weights + deltas |
//! | 2 | `vertex_count · words_per_vertex` | morphed rows (read-write) |
//! | 3 | `vertex_count`, `rec`, `words_per_vertex`, pad | dispatch params |
//!
//! `words_per_vertex` is a uniform, not a constant: the classic row is 13 words
//! (position, normal, uv, tangent, handedness) and the skinned row is 21 (the same prefix
//! plus joints and influence weights), so one kernel serves both. Words this
//! pass does not morph — the uv pair and, for skinned rows, the joint and
//! weight lanes — are copied verbatim, which keeps a morphed skinned row usable
//! by `vs_main_skinned`.
//!
//! # Zero weights
//!
//! `rec == MORPH_OFFSET_NONE`, or a record whose active-target count is zero,
//! takes the **copy path**: every word is copied without arithmetic, so the
//! output is bit-for-bit the input. That is the contract
//! `ornis_animation::apply_morphs` gives for weight `0`, and it is why the host
//! can skip the pass entirely for an instance with no active target.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_U32;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::normalize_lane;

/// Dispatch params: vertex count, record word offset, row width, padding.
pub struct Params;

impl GpuStruct for Params {
    /// The only uniform struct in this crate.
    const ID: u32 = 0;
    /// Three `u32` values and the padding the 16-byte uniform block needs.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_U32, TYPE_TAG_U32, TYPE_TAG_U32, TYPE_TAG_U32];
}

/// Field index of the vertex count.
const VERTEX_COUNT: usize = 0;
/// Field index of the morph record offset (`MORPH_OFFSET_NONE` for none).
const RECORD: usize = 1;
/// Field index of the row width in words.
const WORDS_PER_VERTEX: usize = 2;

/// `rec` value meaning "this instance has no active morph".
pub const MORPH_OFFSET_NONE: u32 = u32::MAX;

/// Header words before the active-target list of a record.
const HEADER_WORDS: u32 = 4;
/// Word of the active-target count in a record header.
const ACTIVE_COUNT_WORD: u32 = 0;
/// Words before a target's dense deltas: its weight.
const TARGET_HEADER_WORDS: u32 = 1;
/// Delta words per vertex and target: three position, three normal, three
/// tangent lanes.
const DELTA_WORDS_PER_VERTEX: u32 = 9;
/// Lanes in one triple (a position, normal or tangent).
const LANES: u32 = 3;

/// Word of the position triple in a vertex row.
const POSITION_WORD: u32 = 0;
/// Word of the normal triple in a vertex row.
const NORMAL_WORD: u32 = 3;
/// Word of the uv pair in a vertex row (copied verbatim).
const UV_WORD: u32 = 6;
/// Word of the tangent triple in a vertex row.
const TANGENT_WORD: u32 = 8;
/// First row word after the morphed prefix (just past the tangent); every
/// word from here to the row width is copied verbatim — that is where a
/// skinned row keeps its joints and influence weights.
const TAIL_WORD: u32 = 11;
/// Squared length below which a morphed normal or tangent counts as
/// degenerate and keeps the base direction instead of a `NaN`.
const DEGENERATE_SQUARED: f32 = 1e-12;

/// Morph one vertex row: `base[slot]` plus the staged deltas into `out[slot]`.
///
/// `slot` is a vertex index; `base`/`out` are whole vertex buffers and `morph`
/// the record buffer. The copy path (no active target) copies the row verbatim.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `export_name`.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main(
    id: u32,
    #[gpu(storage_buffer, group = 0, binding = 0, read_only)] base: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] morph: Storage<u32>,
    #[gpu(storage_buffer, group = 0, binding = 2)] out: Storage<u32, ReadWrite>,
    #[gpu(uniform, group = 0, binding = 3)] params: Uniform<Params>,
) {
    let vertex_count = params.field_u32::<VERTEX_COUNT>();
    if id >= vertex_count {
        return;
    }
    let stride = params.field_u32::<WORDS_PER_VERTEX>();
    let row = id * stride;
    let rec = params.field_u32::<RECORD>();
    let mut active_count = 0u32;
    if rec != MORPH_OFFSET_NONE {
        active_count = morph.load(rec + ACTIVE_COUNT_WORD);
    }
    if active_count == 0u32 {
        // Nothing active: copy the row word by word with no arithmetic, so
        // the output equals the input bit for bit.
        copy_row(&base, &out, row, stride);
        return;
    }
    let base_position = load_triple(&base, row, POSITION_WORD);
    let base_normal = load_triple(&base, row, NORMAL_WORD);
    let base_tangent = load_triple(&base, row, TANGENT_WORD);
    let mut position = base_position;
    let mut normal = base_normal;
    let mut tangent = base_tangent;
    let target_stride = TARGET_HEADER_WORDS + DELTA_WORDS_PER_VERTEX * vertex_count;
    let slot_position = id * LANES;
    let slot_normal = slot_position + vertex_count * LANES;
    let slot_tangent = slot_position + vertex_count * 2u32 * LANES;
    let mut target = 0u32;
    while target < active_count {
        // Dense SoA per target: one weight word, then every vertex's three
        // delta triples. Missing lanes were staged as zero by the host, so the
        // shader never tests a length.
        let weight_word = rec + HEADER_WORDS + target * target_stride;
        let target_base = weight_word + TARGET_HEADER_WORDS;
        let weight = f32::from_bits(morph.load(weight_word));
        position = accumulate(
            position,
            load_triple(&morph, target_base, slot_position),
            weight,
        );
        normal = accumulate(
            normal,
            load_triple(&morph, target_base, slot_normal),
            weight,
        );
        tangent = accumulate(
            tangent,
            load_triple(&morph, target_base, slot_tangent),
            weight,
        );
        target += 1u32;
    }
    store_triple(&out, row, POSITION_WORD, position);
    store_renormalized(&out, row, NORMAL_WORD, normal, base_normal);
    store_renormalized(&out, row, TANGENT_WORD, tangent, base_tangent);
    out.store(row + UV_WORD, base.load(row + UV_WORD));
    out.store(row + UV_WORD + 1u32, base.load(row + UV_WORD + 1u32));
    if stride > TAIL_WORD {
        copy_row_from(&base, &out, row + TAIL_WORD, stride - TAIL_WORD);
    }
}

/// Copy `words` words starting at row word `first` from `base` to `out`.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn copy_row_from(
    base: &Storage<u32, 0, 0>,
    out: &Storage<u32, 0, 2, ReadWrite>,
    first: u32,
    words: u32,
) {
    let mut offset = 0u32;
    while offset < words {
        out.store(first + offset, base.load(first + offset));
        offset += 1u32;
    }
}

/// Copy a whole vertex row of `words` words.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn copy_row(base: &Storage<u32, 0, 0>, out: &Storage<u32, 0, 2, ReadWrite>, row: u32, words: u32) {
    copy_row_from(base, out, row, words);
}

/// Three `f32` lanes read from a row: a position, normal or tangent.
///
/// A named local pair of three scalars, not an array: the translator keeps
/// `[f32; 3]` locals in registers as long as they are only ever copied whole.
/// It is what lets the loads and stores live in helpers instead of being written
/// out lane by lane in the entry.
#[derive(Clone, Copy)]
struct Triple {
    /// X lane.
    x: f32,
    /// Y lane.
    y: f32,
    /// Z lane.
    z: f32,
}

/// Reads the triple at row word `word` (three `f32` bit patterns).
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn load_triple<const B: u32>(source: &Storage<u32, 0, B>, row: u32, word: u32) -> Triple {
    Triple {
        x: f32::from_bits(source.load(row + word)),
        y: f32::from_bits(source.load(row + word + 1u32)),
        z: f32::from_bits(source.load(row + word + 2u32)),
    }
}

/// `base + weight · delta`, lane by lane.
#[inline(always)]
fn accumulate(base: Triple, delta: Triple, weight: f32) -> Triple {
    Triple {
        x: base.x + weight * delta.x,
        y: base.y + weight * delta.y,
        z: base.z + weight * delta.z,
    }
}

/// Writes `value` at row word `word`.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn store_triple(out: &Storage<u32, 0, 2, ReadWrite>, row: u32, word: u32, value: Triple) {
    out.store(row + word, value.x.to_bits());
    out.store(row + word + 1u32, value.y.to_bits());
    out.store(row + word + 2u32, value.z.to_bits());
}

/// Write a renormalized triple at row word `word`, falling back to the base
/// direction when the morphed vector is degenerate.
///
/// A zero-length normal would make every downstream `normalize` produce `NaN`,
/// so a target that cancels its own normal keeps the base one — the same rule
/// `apply_morphs` applies on the CPU.
// qual:allow(test_quality, untested) reason: "shader helper; the host parity gates run the generated WGSL, not this Rust function"
#[inline(always)]
fn store_renormalized(
    out: &Storage<u32, 0, 2, ReadWrite>,
    row: u32,
    word: u32,
    value: Triple,
    fallback: Triple,
) {
    let squared = value.x * value.x + value.y * value.y + value.z * value.z;
    let mut result = fallback;
    if squared > DEGENERATE_SQUARED {
        result = Triple {
            x: normalize_lane::<0>(value.x, value.y, value.z),
            y: normalize_lane::<1>(value.x, value.y, value.z),
            z: normalize_lane::<2>(value.x, value.y, value.z),
        };
    }
    store_triple(out, row, word, result);
}
