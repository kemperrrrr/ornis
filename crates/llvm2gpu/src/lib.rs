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
//! re-declares the same kernel's textures as multisampled images with
//! sample-0 loads, which is the 4x AO variant.
//!
//! A raster entry has no parameters: builtins and `@location` values are
//! `ornis_gpu` imports (`vertex_index`, `instance_index`,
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
//! infinity (WGSL has no literal for either), and a `bool` that is one byte
//! wide in the IR. Everything else is rejected with the instruction named —
//! there is no silent substitution for a body the translator cannot read.
//!
//! Only functions the entries reach are lowered. A dependency carries all of
//! its code — `f64` transcendental tables, panic shims — and lowering it would
//! reject a shader for a construct it never calls.

#![warn(missing_docs)]

mod emit;
mod error;
mod inline;
mod lower;
pub mod meta;
mod parse;
mod site;
mod symbol;

pub use emit::Translated;
pub use error::TranslateError;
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
    translate_module(
        llvm_ir,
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
    translate_module(
        llvm_ir,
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
    translate_funcs(
        merge_modules(modules)?,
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
    translate_funcs(
        merge_modules(modules)?,
        Some(entry),
        sampling,
        Workgroup::PerEntry,
        Tables::FromMeta,
    )
}

/// Everything the parser and the metadata reader produced for a closure.
///
/// A single-module call fills it from one text; a linked closure merges one
/// entry per crate.
struct ClosedModule {
    /// Functions that parsed, entries and helpers alike.
    funcs: Vec<parse::LlvmFunc>,
    /// Names of the stage entries the caller's own module declares.
    ///
    /// `--entry all` means "every entry of this shader", not "every entry of
    /// every crate linked into it": a dependency may have an entry of its own
    /// (the quad vertex stage is a `no_std` crate's `#[gpu_entry]`), and
    /// emitting it into another pass's module would add a function nobody
    /// asked for.
    entries: Vec<String>,
    /// Helpers the per-module parse rejected, with the reason a call names.
    skipped: Vec<(String, String)>,
    /// `noreturn` declarations of every crate (each has its own panic shims).
    noreturn: Vec<String>,
    /// The `#[gpu_entry]` records of every crate.
    meta: Vec<meta::ShaderMeta>,
}

/// Parse every module of a closure and merge the definitions into one set.
///
/// `modules[0]` is the shader crate itself, and its stage entries are the ones
/// an "every entry" translation emits. A name two modules define is kept once
/// when both bodies are the same — the `linkonce_odr` generic instantiation
/// `llvm-link` would fold, or a crate's own helper a shader crate re-exported —
/// and rejected otherwise, because picking one silently would translate a
/// different program than the linker would.
fn merge_modules(modules: &[&str]) -> Result<ClosedModule, TranslateError> {
    let mut closure = ClosedModule {
        funcs: Vec::new(),
        entries: Vec::new(),
        skipped: Vec::new(),
        noreturn: Vec::new(),
        meta: Vec::new(),
    };
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (index, text) in modules.iter().enumerate() {
        let parsed = parse::parse_module(text)?;
        closure.meta.extend(meta::extract(text)?);
        closure.skipped.extend(parsed.skipped);
        closure.noreturn.extend(parsed.noreturn);
        if index == 0 {
            closure.entries = parsed
                .funcs
                .iter()
                .filter(|func| parse::is_entry(&func.name))
                .map(|func| func.name.clone())
                .collect();
        }
        for func in parsed.funcs {
            match seen.get(&func.name) {
                Some(&seen_at) => {
                    if !same_definition(&closure.funcs[seen_at], &func) {
                        return Err(TranslateError::UnsupportedType(format!(
                            "`{}` is defined in two linked modules with different bodies; the \
                             closure is not consistent, so no one body can be translated",
                            func.name
                        )));
                    }
                }
                None => {
                    seen.insert(func.name.clone(), closure.funcs.len());
                    closure.funcs.push(func);
                }
            }
        }
    }
    Ok(closure)
}

/// Whether two modules define `name` with the same signature and body.
fn same_definition(left: &parse::LlvmFunc, right: &parse::LlvmFunc) -> bool {
    left.ret_ty == right.ret_ty && left.params == right.params && left.blocks == right.blocks
}

/// Translate every entry, or only `entry` when one is named.
///
/// `workgroup` is [`Workgroup::PerEntry`] for a kernel built with
/// `#[gpu_entry]`, whose metadata carries the size, and a fixed size for the
/// hand-written IR of the tests, which has no metadata to read it from.
fn translate_module(
    llvm_ir: &str,
    only: Option<&str>,
    sampling: TextureSampling,
    workgroup: Workgroup,
    tables: Tables<'_>,
) -> Result<Translated, TranslateError> {
    // Every define is parsed: a kernel may call a function of its own crate,
    // and those helpers are lowered into the same module. A helper whose
    // signature carries a pointer is inlined first — WGSL has no pointer
    // parameters — so its body is lowered where the pointer's base is known.
    let parsed = parse::parse_module(llvm_ir)?;
    let metas = match workgroup {
        Workgroup::PerEntry => meta::extract(llvm_ir)?,
        Workgroup::Fixed(_) => Vec::new(),
    };
    let entries = parsed
        .funcs
        .iter()
        .filter(|func| parse::is_entry(&func.name))
        .map(|func| func.name.clone())
        .collect();
    translate_funcs(
        ClosedModule {
            funcs: parsed.funcs,
            entries,
            skipped: parsed.skipped,
            noreturn: parsed.noreturn,
            meta: metas,
        },
        only,
        sampling,
        workgroup,
        tables,
    )
}

/// Lower the closure's functions and emit the module.
fn translate_funcs(
    closure: ClosedModule,
    only: Option<&str>,
    sampling: TextureSampling,
    workgroup: Workgroup,
    tables: Tables<'_>,
) -> Result<Translated, TranslateError> {
    let struct_vecs: Vec<Vec<u8>> = match tables {
        Tables::FromMeta => merge_tables(&closure.meta)?,
        Tables::Explicit(structs) => structs.iter().map(|tags| tags.to_vec()).collect(),
    };
    let structs: Vec<&[u8]> = struct_vecs.iter().map(Vec::as_slice).collect();
    let module = inline::inline_pointer_calls(closure.funcs)?;
    let funcs: Vec<&parse::LlvmFunc> = match only {
        Some(entry) => vec![
            module
                .iter()
                .find(|func| func.name == entry)
                .ok_or_else(TranslateError::unsupported)?,
        ],
        None => closure
            .entries
            .iter()
            .filter_map(|entry| module.iter().find(|func| func.name == *entry))
            .collect(),
    };
    if funcs.is_empty() {
        return Err(TranslateError::unsupported());
    }
    let mut lowering = lower::Lowering::new(&structs, sampling);
    lowering.reserve_skipped(closure.skipped);
    lowering.reserve_noreturn(closure.noreturn);
    lowering.reserve_diverging(&module);
    lowering.reserve_definitions(&module);
    lowering.reserve_barriers(&module);
    lowering.add_helpers(&module, &funcs)?;
    for func in &funcs {
        let size = match workgroup {
            Workgroup::PerEntry => closure
                .meta
                .iter()
                .find(|meta| meta.entry == func.name)
                .map_or(ornis_gpu_abi::symbols::CS_WORKGROUP, |meta| meta.workgroup),
            Workgroup::Fixed(size) => size,
        };
        lowering.push(func, size)?;
    }
    emit::emit(&lowering.finish())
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
    translate_funcs(
        merge_modules(modules)?,
        None,
        TextureSampling::SingleSample,
        Workgroup::Fixed(workgroup),
        Tables::Explicit(structs),
    )
}

/// Whether `llvm_ir` calls a function the module does not define.
///
/// A `declare` that some `define` does not satisfy is a call into another
/// crate: rustc emits the callee there and expects the linker to bring the body
/// in. `xtask build-shaders` uses this to skip the dependency-closure build for
/// the many shaders that only call `ornis_gpu` imports — those translate from
/// their own module alone, exactly as before.
///
/// Intrinsics (`llvm.*`) and the `ornis_gpu` ABI imports are declared and never
/// defined, and the translator lowers them itself, so a module that calls only
/// those answers `false`.
#[must_use]
pub fn needs_dependency_closure(llvm_ir: &str) -> bool {
    let Ok(parsed) = parse::parse_module(llvm_ir) else {
        // A module that does not parse is reported by the translator itself;
        // asking for the closure here would only move the error.
        return false;
    };
    let defined: std::collections::HashSet<&str> =
        parsed.funcs.iter().map(|func| func.name.as_str()).collect();
    declared_calls(llvm_ir)
        .into_iter()
        .any(|callee| !defined.contains(callee) && !is_boundary_symbol(callee))
}

/// Every `@callee` a `call` in `llvm_ir` names.
fn declared_calls(llvm_ir: &str) -> Vec<&str> {
    llvm_ir
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let at = line.find("call ")?;
            let rest = &line[at..];
            let name = rest.find('@')?;
            let rest = &rest[name + 1..];
            Some(rest.split('(').next()?.trim().trim_matches('"'))
        })
        .collect()
}

/// Whether `callee` is lowered by the translator rather than linked in.
///
/// Two kinds of declaration never get a definition in any module and are not a
/// cross-crate call:
///
/// * the `llvm.*` intrinsics, which the translator turns into WGSL builtins;
/// * the `ornis_gpu` ABI, which the SDK wrappers call. Those wrappers are
///   `#[inline(always)]` and vanish into the caller, and the declarations they
///   leave behind carry the SDK crate in their mangled name.
///
/// Everything else the module does not define is another crate's function: its
/// body is in that crate's module.
fn is_boundary_symbol(callee: &str) -> bool {
    callee.starts_with("llvm.")
        || callee.contains("ornis_gpu_shader")
        || callee.contains("ornis_gpu_abi")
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
    translate_module(
        llvm_ir,
        None,
        TextureSampling::SingleSample,
        Workgroup::Fixed(workgroup),
        Tables::Explicit(structs),
    )
}
