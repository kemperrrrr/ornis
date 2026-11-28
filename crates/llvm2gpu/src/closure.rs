//! Linking a shader crate's dependency closure into one LLVM module.
//!
//! A kernel that calls a non-`#[inline]` function of another crate gets an
//! external `declare` in the caller's IR; the body lives in the dependency's
//! module, and only linking the whole closure (or `-C lto`) puts both in one
//! place. This module is the translator's half of that link: it merges the
//! per-crate modules the way `llvm-link` merges them, and answers whether a
//! module needs the closure at all.
//!
//! The merge is order-independent. Two modules that define one symbol keep it
//! once when the bodies agree and are rejected when they do not, so a collision
//! can never silently pick one body. The merged functions are ordered by name
//! rather than by the order the modules arrived in: cargo reports artifacts in
//! build-completion order, which a parallel build does not keep stable, and the
//! emitted WGSL follows the function order.

use crate::emit::{self, Translated};
use crate::error::TranslateError;
use crate::meta;
use crate::parse;
use crate::parse::LlvmFunc;
use crate::{Tables, TextureSampling, Workgroup, inline, lower, merge_tables};

/// Everything the parser and the metadata reader produced for a closure.
///
/// A single-module call fills it from one text; a linked closure merges one
/// entry per crate.
pub(crate) struct ClosedModule {
    /// Functions that parsed, entries and helpers alike.
    pub(crate) funcs: Vec<LlvmFunc>,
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

/// Parse one module: the shader crate's own IR, translated on its own.
pub(crate) fn from_single(
    llvm_ir: &str,
    workgroup: Workgroup,
) -> Result<ClosedModule, TranslateError> {
    // Every define is parsed: a kernel may call a function of its own crate,
    // and those helpers are lowered into the same module. A helper whose
    // signature carries a pointer is inlined first — WGSL has no pointer
    // parameters — so its body is lowered where the pointer's base is known.
    let parsed = parse::parse_module(llvm_ir)?;
    let meta = match workgroup {
        Workgroup::PerEntry => meta::extract(llvm_ir)?,
        Workgroup::Fixed(_) => Vec::new(),
    };
    let entries = entry_names(&parsed.funcs);
    Ok(ClosedModule {
        funcs: parsed.funcs,
        entries,
        skipped: parsed.skipped,
        noreturn: parsed.noreturn,
        meta,
    })
}

/// Parse every module of a closure and merge the definitions into one set.
///
/// `modules[0]` is the shader crate itself, and its stage entries are the ones
/// an "every entry" translation emits. A name two modules define is kept once
/// when both bodies are the same — the `linkonce_odr` generic instantiation
/// `llvm-link` would fold, or a crate's own helper a shader crate re-exported —
/// and rejected otherwise, because picking one silently would translate a
/// different program than the linker would.
pub(crate) fn merge(modules: &[&str]) -> Result<ClosedModule, TranslateError> {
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
            closure.entries = entry_names(&parsed.funcs);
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
    // The order the modules arrive in is the order cargo finished building
    // them, which a parallel build does not keep stable between machines. The
    // emitted WGSL follows the function order, so it is sorted by name here:
    // one input set must translate to one text, whoever built it.
    closure
        .funcs
        .sort_by(|left, right| left.name.cmp(&right.name));
    Ok(closure)
}

/// The stage entries of one module, in declaration order.
fn entry_names(funcs: &[LlvmFunc]) -> Vec<String> {
    funcs
        .iter()
        .filter(|func| parse::is_entry(&func.name))
        .map(|func| func.name.clone())
        .collect()
}

/// Whether two modules define `name` with the same signature and body.
fn same_definition(left: &LlvmFunc, right: &LlvmFunc) -> bool {
    left.ret_ty == right.ret_ty && left.params == right.params && left.blocks == right.blocks
}

/// Lower a closure's functions and emit its module.
pub(crate) fn translate(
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
    let funcs: Vec<&LlvmFunc> = match only {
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

/// Remove coverage instrumentation from a flag string.
///
/// `cargo llvm-cov` instruments through `-C instrument-coverage` (or the
/// nightly `-Zinstrument-coverage`) plus its own `RUSTC_WRAPPER` and
/// `__CARGO_LLVM_COV_*` variables. A nested build that keeps any of it fails:
/// `wasm32-unknown-unknown` ships no `profiler_builtins`, so the shader compile
/// stops with `error[E0463]: can't find crate for \`profiler_builtins\`` —
/// which is what made Coverage Nightly red on master.
///
/// Both `xtask build-shaders` and the shader tests build wasm32 in-process, so
/// this lives here and is called from both: one implementation is what keeps
/// them stripping the same flags. The `-C` that introduced the flag goes with
/// it, so no orphaned `-C` is left to swallow the next one.
#[must_use]
pub fn without_coverage_instrumentation(flags: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut tokens = flags.split_whitespace().peekable();
    while let Some(token) = tokens.next() {
        match token {
            "-C" if tokens.peek() == Some(&"instrument-coverage") => {
                tokens.next();
            }
            "-Zinstrument-coverage" => {}
            _ => kept.push(token),
        }
    }
    kept.join(" ")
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
/// The crate name is matched as a whole mangling segment (`16ornis_gpu_shader`,
/// the length prefix included), not as a substring: `ornis-gpu-shaders` and
/// `ornis-gpu-shaders-cross-crate` are ordinary crates whose functions must pull
/// the closure in, and their symbols contain `ornis_gpu_shader` too.
///
/// Everything else the module does not define is another crate's function: its
/// body is in that crate's module.
fn is_boundary_symbol(callee: &str) -> bool {
    callee.starts_with("llvm.")
        || names_crate(callee, SDK_CRATE)
        || names_crate(callee, ABI_CRATE)
        // A bare name is not a Rust symbol: rustc always mangles its own
        // functions, so an unmangled callee can only be one of the module's
        // `ornis_gpu` imports (`storage_write_f32` in hand-written IR, and the
        // same names in the SDK's own `extern "C"` declarations).
        || !is_mangled(callee)
}

/// The shader SDK crate, whose `import_*` wrappers lower to WGSL builtins.
const SDK_CRATE: &str = "ornis_gpu_shader";
/// The raw ABI crate the SDK wraps; a kernel may call it directly in tests.
const ABI_CRATE: &str = "ornis_gpu_abi";

/// Whether `symbol` is a mangled Rust name rather than a bare IR name.
///
/// `_R` is the v0 scheme and `_ZN` the legacy one; the ABI is also reached
/// through `extern "C"` declarations, which are never mangled.
fn is_mangled(symbol: &str) -> bool {
    symbol.starts_with("_R") || symbol.starts_with("_ZN")
}

/// Whether a mangled `symbol` names `crate_` as one whole segment.
///
/// Both Rust mangling schemes spell an identifier as its decimal length
/// followed by that many characters — `ornis_gpu_shader` is
/// `16ornis_gpu_shader` in v0 and in legacy `_ZN` symbols alike. The check is
/// therefore not "does the text appear", but "does the decimal run immediately
/// before it equal its length": that keeps
/// `ornis_gpu_shaders_cross_crate` (`29ornis_gpu_shaders_cross_crate`, which
/// merely *starts* with the name) and any longer segment ending in it
/// (`26ornis_gpu_shader`) from matching, which a substring test would accept.
fn names_crate(symbol: &str, crate_: &str) -> bool {
    symbol.match_indices(crate_).any(|(at, _)| {
        let digits: String = symbol[..at]
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        digits.parse::<usize>() == Ok(crate_.len())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both spellings go, together with the `-C` that introduced them, and an
    /// unrelated flag that merely mentions the text is left alone.
    #[test]
    fn every_spelling_of_the_instrumentation_flag_is_stripped() {
        let strip = without_coverage_instrumentation;
        assert_eq!(strip("-C instrument-coverage"), "");
        assert_eq!(strip("-Zinstrument-coverage"), "");
        assert_eq!(
            strip("-Zinstrument-coverage -C opt-level=1"),
            "-C opt-level=1"
        );
        assert_eq!(
            strip("-C  instrument-coverage  -C debuginfo=0"),
            "-C debuginfo=0"
        );
        assert_eq!(
            strip("-C link-arg=-fuse-ld=mold"),
            "-C link-arg=-fuse-ld=mold"
        );
        assert_eq!(strip(""), "");
    }

    /// A module whose entry calls `callee` without defining it.
    fn caller_of(callee: &str) -> String {
        format!(
            r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @{callee}(float)
define dso_local void @cs_main(i32 %id) {{
start:
  %v = call float @{callee}(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}}
"#
        )
    }

    /// A call into another crate needs the closure; a call to an intrinsic or
    /// to an SDK wrapper does not, because the translator lowers those itself.
    #[test]
    fn only_a_call_the_module_does_not_define_needs_the_closure() {
        let foreign = caller_of("_RNvCs1234_7mycrate5twice");
        assert!(
            needs_dependency_closure(&foreign),
            "a foreign call needs it"
        );

        let intrinsic = caller_of("llvm.fabs.f32");
        assert!(
            !needs_dependency_closure(&intrinsic),
            "an intrinsic is lowered by the translator"
        );

        let sdk = caller_of("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi17import_vertex_index");
        assert!(
            !needs_dependency_closure(&sdk),
            "an SDK wrapper is not a cross-crate body"
        );

        let defined = r#"
define dso_local float @_RNvCs1234_7mycrate5twice(float %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
"#;
        assert!(
            !needs_dependency_closure(defined),
            "a module that defines everything it calls needs nothing"
        );
    }

    /// `ornis-gpu-shaders` is an ordinary crate: its name starts with the SDK's,
    /// so a substring test would classify its functions as SDK wrappers and skip
    /// the closure build. Only the whole mangled segment counts.
    #[test]
    fn a_crate_whose_name_starts_with_the_sdk_is_still_foreign() {
        // `ornis_gpu_shaders_cross_crate` is `29ornis_gpu_shaders_cross_crate`
        // in a v0 symbol. That does *not* contain `16ornis_gpu_shader` (the
        // digit in front changes it), which is exactly why the length prefix
        // has to be part of the match; a plain `contains("ornis_gpu_shader")`
        // would still hit.
        let sibling = "_RNvCs1234_29ornis_gpu_shaders_cross_crate10wave4wave";
        assert!(
            !names_crate(sibling, SDK_CRATE),
            "the sibling crate must not match the SDK segment"
        );
        assert!(
            needs_dependency_closure(&caller_of(sibling)),
            "a function of a sibling crate needs the closure"
        );
        assert!(
            needs_dependency_closure(&caller_of("_RNvCs1234_17ornis_gpu_shaders10twice")),
            "a plain ornis-gpu-shaders function needs the closure"
        );
        assert!(
            names_crate(
                "_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi17import_vertex_index",
                SDK_CRATE
            ),
            "the SDK segment itself still matches"
        );
        assert!(
            names_crate("_RNvNtCs7qzl3DdH8fB_13ornis_gpu_abi3a4read", ABI_CRATE),
            "the ABI crate matches by its own segment"
        );
    }

    /// Only a segment whose own length prefix equals its length matches.
    ///
    /// `26ornis_gpu_shader` is a different crate whose segment merely *ends*
    /// with the SDK's name, so only the length prefix separates them. A check
    /// that merely looked for "a non-digit in front of the name" would accept
    /// it: the letter before `16` there is part of a longer production.
    #[test]
    fn only_a_segment_with_its_own_length_prefix_matches() {
        assert!(
            !names_crate("_RNvCs1_26ornis_gpu_shader4call", SDK_CRATE),
            "a longer segment ending in the name is another crate"
        );
        assert!(
            !names_crate("_RNvXs1_26ornis_gpu_shader3foo", SDK_CRATE),
            "the same, behind a different path prefix"
        );
        assert!(
            names_crate("_RNvCs1_16ornis_gpu_shader4call", SDK_CRATE),
            "the whole segment matches"
        );
        // The legacy `_ZN` scheme spells the same length-prefixed production.
        assert!(
            names_crate("_ZN16ornis_gpu_shader4callE", SDK_CRATE),
            "legacy mangling matches too"
        );
        assert!(
            !names_crate("_ZN26ornis_gpu_shader4callE", SDK_CRATE),
            "legacy mangling with a different length is another crate"
        );
    }

    /// A bare (unmangled) callee is one of the module's `ornis_gpu` imports.
    ///
    /// rustc always mangles its own functions, so an unmangled name can only be
    /// an `extern "C"` declaration: hand-written IR, or the SDK's own import
    /// declarations. It is not a cross-crate body and must not pull the closure
    /// in — otherwise every hand-written test kernel would build it for nothing.
    #[test]
    fn a_bare_callee_is_an_abi_import_not_a_cross_crate_body() {
        assert!(
            !needs_dependency_closure(&caller_of("storage_write_f32")),
            "a bare ABI import needs no closure"
        );
        assert!(
            !needs_dependency_closure(&caller_of("uniform_field_f32")),
            "another bare ABI import needs no closure"
        );
        // A `#[no_mangle]` function of a dependency is a bare name too, and the
        // answer is the same "no closure": by name alone it cannot be told from
        // an import, and the translator reports the call it cannot lower with
        // the callee named rather than silently substituting anything.
        assert!(
            !needs_dependency_closure(&caller_of("my_dependency_helper")),
            "an unmangled name is treated as an import, and the translator names it if unknown"
        );
    }

    /// A module that does not parse must not request the closure: the
    /// translator reports the parse error itself, and asking here would only
    /// move where it surfaces.
    #[test]
    fn an_unparsable_module_does_not_request_the_closure() {
        assert!(!needs_dependency_closure("this is not llvm ir"));
        assert!(!needs_dependency_closure(""));
    }
}
