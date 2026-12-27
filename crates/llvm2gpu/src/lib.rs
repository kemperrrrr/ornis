//! Offline translator from LLVM IR (stable `rustc`) to WGSL and SPIR-V.
//!
//! The translator covers the compute and raster subset: `cs_main`, `vs_main`,
//! and `fs_main` built from `SROA`-scalarized arithmetic, comparisons,
//! `select`, signed and unsigned integer bit/arithmetic ops, the
//! `sqrt`/`sin` family, the `ornis_gpu` storage/uniform/texture ABI,
//! structured `if`/`loop` control flow with `phi` values (nested loops and
//! early returns included), nested uniform struct fields with metadata from
//! `ornis_gpu.types`, and workgroup memory/atomics. A scalar `-> f32` result is
//! stored to `storage_0_0` at the invocation id, exactly like the toy
//! `compute` kernel `wasm2gpu` already tests. `TextureSampling::Multisampled`
//! re-declares the same kernel's textures as multisampled images: a load
//! without a sample operand reads sample 0 (the 4x AO variant), while a load
//! with one reads that sample (the decal kernel passes
//! `@builtin(sample_index)`).
//!
//! A raster entry has no parameters: builtins and `@location` values are
//! `ornis_gpu` imports (`vertex_index`, `instance_index`, `sample_index`,
//! `vertex_input_lane`, `fragment_input_lane`) and outputs are stores
//! (`vertex_position`, `vertex_store_*`, `fragment_store_location`). The lowerer
//! reads the interface back out of those calls, so the declared `vecN` width of
//! each location is the highest lane the body touches. A vertex entry returns
//! a struct with `@builtin(position)`; a fragment entry returns the bare
//! `@location(0) vec4<f32>` when that is its only target.
//!
//! Values keep their LLVM bit pattern: `i32` lives as WGSL `u32`, and signed
//! operators bitcast around the operation, so `ashr`/`sdiv`/`srem`/`sitofp`/
//! `icmp s*`/`llvm.smin`/`llvm.smax` keep two's-complement semantics. `fcmp`
//! unordered predicates (`u*`, `uno`) stay true for NaN while `ord`/`one` are
//! ordered. Integer division/remainder use WGSL's runtime contract where LLVM
//! would be undefined: a zero divisor or `i32::MIN / -1` returns the numerator
//! for division and zero for remainder (not Rust's panicking operators).
//! A workgroup barrier is accepted only in straight-line code: the
//! lowerer does not prove branch or trip-count uniformity, so a barrier inside
//! an `if`/`loop` or after an arm that returned is rejected instead of
//! emitting WGSL Tint refuses (or native UB).
//!
//! Linear memory outside `alloca`-backed locals and module constants,
//! irreducible CFGs, and multi-exit loops are rejected so an unknown shape
//! never becomes a wrong shader; every rejection names the function, block, and
//! instruction it refused (see [`TranslateError`]).
//!
//! Kernels written against the typed SDK (`ornis-gpu-shader`) lower to the same
//! IR as the raw `extern "C"` ones, so nothing here knows about `Storage` or
//! `Uniform`: the wrapper methods inline into direct `ornis_gpu` import calls,
//! and the entry, workgroup, and field tags come from the record
//! [`ShaderMeta`] describes.
//!
//! # Cross-crate code
//!
//! A shader may call functions of another crate — another workspace crate, or a
//! `no_std` crate from crates.io — as long as their bodies stay in the same
//! subset. rustc emits such a call as an external `declare` in the caller's
//! module, so the callee's body has to be linked in first:
//! [`translate_modules_with_meta_and_sampling`] takes one IR text per crate of
//! the dependency closure and merges them the way `llvm-link` does.
//! `xtask build-shaders` collects the closure (`--emit=llvm-ir` for every
//! wasm32 library of the build) and only pays for it when
//! [`needs_dependency_closure`] sees a call the shader's own module does not
//! define.
//!
//! Cross-crate calls bring shapes a hand-written kernel never produces, so the
//! subset covers them explicitly: `llvm.copysign`, `llvm.trunc`/`rint`, the
//! `ctlz`/`cttz`/`ctpop` bit counts, `f32` immediates that are `NaN` or an
//! infinity (WGSL has no literal for either), a `bool` that is one byte wide
//! in the IR, `i8` values (a byte is carried as a zero-extended word, which is
//! what lets `switch i8` dispatch on one and make a `switch` whose every arm
//! returns terminal), `i24` values LLVM emits for a narrowed
//! `llvm.bitreverse` (carried as a zero-extended word; the reverse is WGSL
//! `reverseBits` shifted back into those 24 bits), a `freeze` (its operand: the translator never invents
//! poison), the `llvm.scmp`/`llvm.ucmp` three-way compare (two `select`s
//! yielding `-1`, `0`, or `1`), and instruction flags such as `nneg`, which
//! are hints rather than types. Everything else is rejected with the
//! instruction named — there is no silent substitution for a body the
//! translator cannot read.
//!
//! Integer widths are the boundary `libm` runs into: all integer arithmetic is
//! one 32-bit word, so `i16`/`i64`/`i128` are rejected by width. When a call
//! is lowered by translating its body, the body stops at its first such value:
//! `powf` stops at `sqrtf`'s `i16` load and `fmodf` at its first `i64` cast.
//! A call the translator maps to a builtin never reads that body.
//!
//! A helper may also return a literal `{ float, float }` — the shape
//! `libm::sincosf` and `libm::modff` use — and its caller can read the members
//! back with `extractvalue` or replace one with `insertvalue`. The aggregate
//! lowers to a two-field struct, so it stays one value through a `ret` or a
//! `call`; other literal structs are still rejected.
//!
//! One entry leaving the subset does not hide the entries beside it: their
//! bodies are lowered independently, the survivors are emitted together, and
//! the rejected names and errors are returned in [`Translated::failures`].
//! Translation fails outright only when no entry survives.
//!
//! Only functions the entries reach are lowered. A dependency carries all of
//! its code — `f64` transcendental tables, panic shims — and lowering it would
//! reject a shader for a construct it never calls.

#![warn(missing_docs)]

mod closure;
mod emit;
mod error;
mod inline;
mod libm;
mod lower;
pub mod meta;
mod parse;
mod render;
mod render_spell;
mod site;
mod symbol;

pub use closure::needs_dependency_closure;
#[doc(hidden)]
pub use emit::canonical_wgsl;
pub use emit::{EntryFailure, Translated};
pub use error::TranslateError;
pub use libm::fmod_reference;
pub use meta::{
    ShaderMeta, extract as extract_meta, extract_entry as extract_meta_for, parse as parse_meta,
};

/// How the translator declares texture bindings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TextureSampling {
    /// `texture_2d<f32>` / `texture_depth_2d`; `textureLoad` reads mip 0.
    #[default]
    SingleSample,
    /// `texture_multisampled_2d<f32>` / `texture_depth_multisampled_2d`;
    /// `textureLoad` reads sample 0. This is the 4x MSAA build of the same
    /// kernel: the body is unchanged, only the declared texture type is.
    Multisampled,
    /// Only the listed `(group, binding)` textures are multisampled.
    ///
    /// A pass can bind a resolved colour target next to an unresolved
    /// multisampled depth buffer (fog reads HDR at 1x and g-buffer depth at
    /// 4x), so the sampling mode belongs to the binding, not to the module.
    Listed(Vec<(u32, u32)>),
}

impl TextureSampling {
    /// Whether the texture at `(group, binding)` lowers to a multisampled type.
    fn multisampled_at(&self, group: u32, binding: u32) -> bool {
        match self {
            Self::SingleSample => false,
            Self::Multisampled => true,
            Self::Listed(bindings) => bindings.contains(&(group, binding)),
        }
    }

    /// Whether any texture of this build is multisampled.
    ///
    /// `@builtin(sample_index)` (and naga's `MULTISAMPLED_SHADING`) is only
    /// declared then: at 1x the kernel's sample index is the constant 0.
    pub(crate) fn any_multisampled(&self) -> bool {
        match self {
            Self::SingleSample => false,
            Self::Multisampled => true,
            Self::Listed(bindings) => !bindings.is_empty(),
        }
    }
}

/// Translate using the metadata emitted by `#[gpu_entry]`.
///
/// Every entry point the module defines goes into one WGSL module, in the
/// order the IR declares them: a pass ships `vs_main` and `fs_main` together,
/// sharing the bindings both stages read. A shader without a metadata record
/// (older kernels) falls back to the scalar toy defaults.
///
/// # Errors
///
/// [`TranslateError::Unsupported`] when an entry is not `cs_main`, `vs_main`,
/// or `fs_main`, or a body leaves the translated subset, and
/// [`TranslateError::UnsupportedType`] when the metadata names a uniform
/// struct the translator cannot lay out, or two entries declare the same
/// struct id with different tags.
pub fn translate_with_meta(llvm_ir: &str) -> Result<Translated, TranslateError> {
    translate_with_meta_and_sampling(llvm_ir, TextureSampling::SingleSample)
}

/// Translate using `#[gpu_entry]` metadata and an explicit texture sampling.
///
/// [`TextureSampling::Multisampled`] turns every texture binding into its
/// multisampled counterpart and reads sample 0, which is how the 4x AO pass
/// binds its g-buffer.
///
/// # Errors
///
/// Same as [`translate_with_meta`].
pub fn translate_with_meta_and_sampling(
    llvm_ir: &str,
    sampling: TextureSampling,
) -> Result<Translated, TranslateError> {
    closure::translate(
        closure::from_single(llvm_ir, Workgroup::PerEntry)?,
        None,
        sampling,
        Workgroup::PerEntry,
        Tables::FromMeta,
    )
}

/// Translate one named entry: the single-entry form `xtask build-shaders
/// --entry …` uses, so the other entries stay out of the emitted module.
///
/// # Errors
///
/// Same as [`translate_with_meta`], plus [`TranslateError::Unsupported`] when
/// the module defines no entry called `entry`.
pub fn translate_entry_with_sampling(
    llvm_ir: &str,
    entry: &str,
    sampling: TextureSampling,
) -> Result<Translated, TranslateError> {
    closure::translate(
        closure::from_single(llvm_ir, Workgroup::PerEntry)?,
        Some(entry),
        sampling,
        Workgroup::PerEntry,
        Tables::FromMeta,
    )
}

/// Translate the linked closure of a shader crate: one IR text per crate.
///
/// A kernel that calls a non-`#[inline]` function of another crate needs that
/// crate's module linked in, because rustc emits the callee as an external
/// `declare` in the caller's IR and only linking the whole closure (or `-C lto`)
/// puts its body in the same module. `xtask build-shaders` collects the
/// per-crate `.ll` files of the shader's dependency closure and passes them
/// here.
///
/// The modules are merged the way `llvm-link` merges them: a symbol defined in
/// more than one module (`linkonce_odr`, a generic instantiation two crates
/// share) is kept once when the definitions agree, and rejected when they do
/// not, so a collision can never pick one body silently. Only functions the
/// entries actually reach are lowered, so a dependency's unused code (its panic
/// shims, its `f64` transcendental tables) cannot fail a shader that never calls
/// it.
///
/// # Errors
///
/// Same as [`translate_with_meta`], plus [`TranslateError::UnsupportedType`]
/// when two modules define one symbol differently, and
/// [`TranslateError::Unsupported`] when none of them defines a stage entry.
pub fn translate_modules_with_meta_and_sampling(
    modules: &[&str],
    sampling: TextureSampling,
) -> Result<Translated, TranslateError> {
    if let [only] = modules {
        return translate_with_meta_and_sampling(only, sampling);
    }
    closure::translate(
        closure::merge(modules)?,
        None,
        sampling,
        Workgroup::PerEntry,
        Tables::FromMeta,
    )
}

/// Translate one named entry of a linked closure.
///
/// # Errors
///
/// Same as [`translate_modules_with_meta_and_sampling`], plus
/// [`TranslateError::Unsupported`] when the closure defines no entry called
/// `entry`.
pub fn translate_modules_entry_with_sampling(
    modules: &[&str],
    entry: &str,
    sampling: TextureSampling,
) -> Result<Translated, TranslateError> {
    if let [only] = modules {
        return translate_entry_with_sampling(only, entry, sampling);
    }
    closure::translate(
        closure::merge(modules)?,
        Some(entry),
        sampling,
        Workgroup::PerEntry,
        Tables::FromMeta,
    )
}

/// Where the uniform-struct table comes from.
#[derive(Clone, Copy)]
enum Tables<'a> {
    /// The `ornis_gpu.types` records of the module, one table per crate.
    FromMeta,
    /// A table the caller passes, as the hand-written IR of the tests does.
    Explicit(&'a [&'a [u8]]),
}

/// Where an entry's `@workgroup_size` comes from.
#[derive(Clone, Copy)]
enum Workgroup {
    /// From the `#[gpu_entry]` metadata of each entry.
    PerEntry,
    /// One size for every entry: hand-written IR declares none.
    Fixed([u32; 3]),
}

/// Merge the uniform-struct tables of every entry record.
///
/// Struct ids are assigned by the kernel author and shared per crate, so two
/// entries that use the same id must agree on it. Disagreeing tags would make
/// one entry read the other's layout, so that is an error rather than a
/// last-one-wins merge.
fn merge_tables(metas: &[meta::ShaderMeta]) -> Result<Vec<Vec<u8>>, TranslateError> {
    let mut merged: Vec<Vec<u8>> = Vec::new();
    for meta in metas {
        for (id, tags) in meta.structs.iter() {
            let index = *id as usize;
            if merged.len() <= index {
                merged.resize(index + 1, Vec::new());
            }
            let slot = &mut merged[index];
            if slot.is_empty() {
                *slot = tags.clone();
            } else if slot != tags {
                return Err(TranslateError::UnsupportedType(format!(
                    "uniform struct {id} has different fields in two entries"
                )));
            }
        }
    }
    Ok(merged)
}

/// Parse textual LLVM IR and lower the entry point it defines.
///
/// Requires stable `rustc` with the `wasm32-unknown-unknown` target,
/// `panic=abort`, and an exported `cs_main`, `vs_main`, or `fs_main` compiled
/// with `--emit=llvm-ir`. `xtask build-shaders` builds the checked-in
/// production artifacts at `opt-level=1`, which keeps dynamic loops
/// structured; `3` may unroll them into a CFG shape this translator rejects.
///
/// Uniform struct fields need layout metadata; use
/// [`translate_with_types`] for kernels that call `uniform_field_*`.
///
/// # Errors
///
/// Same as [`translate_with_types`].
pub fn translate(llvm_ir: &str) -> Result<Translated, TranslateError> {
    translate_with_types(llvm_ir, &[])
}

/// Translate with `ornis_gpu.types` field-tag payloads, one slice per
/// struct id (`SID`).
///
/// This is the same metadata the `gpu_struct!` macro exposes as
/// `FIELD_TAGS` and `wasm2gpu` reads from its custom section. A call to
/// `uniform_field_f32`/`uniform_field_u32` requires the `SID` to be present
/// here; otherwise it is rejected as an unsupported type.
///
/// # Errors
///
/// [`TranslateError::Parse`] for IR outside the accepted grammar,
/// [`TranslateError::Unsupported`] for constructs the lowered subset does not
/// cover, and [`TranslateError::UnsupportedType`] for a uniform field the
/// metadata does not declare.
pub fn translate_with_types(
    llvm_ir: &str,
    structs: &[&[u8]],
) -> Result<Translated, TranslateError> {
    translate_with_types_and_workgroup(llvm_ir, structs, ornis_gpu_abi::symbols::CS_WORKGROUP)
}

/// Translate the linked closure of a crate that has no `#[gpu_entry]` metadata.
///
/// The hand-written-IR form of [`translate_with_types_and_workgroup`]: a kernel
/// whose entry is a bare `cs_main` with the caller's uniform table and a fixed
/// workgroup, but which still calls functions of its dependency crates.
///
/// # Errors
///
/// Same as [`translate_with_types_and_workgroup`], plus
/// [`TranslateError::UnsupportedType`] when two modules define one symbol
/// differently.
pub fn translate_types_modules_and_workgroup(
    modules: &[&str],
    structs: &[&[u8]],
    workgroup: [u32; 3],
) -> Result<Translated, TranslateError> {
    if let [only] = modules {
        return translate_with_types_and_workgroup(only, structs, workgroup);
    }
    closure::translate(
        closure::merge(modules)?,
        None,
        TextureSampling::SingleSample,
        Workgroup::Fixed(workgroup),
        Tables::Explicit(structs),
    )
}

/// Translate with uniform metadata and an explicit `@workgroup_size(x,y,z)`.
///
/// Production kernels choose their own workgroup (culling uses 64); the
/// scalar toy entry keeps [`CS_WORKGROUP`](ornis_gpu_abi::symbols::CS_WORKGROUP).
///
/// # Errors
///
/// Same as [`translate_with_types`].
pub fn translate_with_types_and_workgroup(
    llvm_ir: &str,
    structs: &[&[u8]],
    workgroup: [u32; 3],
) -> Result<Translated, TranslateError> {
    let workgroup = Workgroup::Fixed(workgroup);
    closure::translate(
        closure::from_single(llvm_ir, workgroup)?,
        None,
        TextureSampling::SingleSample,
        workgroup,
        Tables::Explicit(structs),
    )
}
