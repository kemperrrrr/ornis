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

use crate::emit::{self, EntryFailure, Translated};
use crate::error::TranslateError;
use crate::meta;
use crate::parse;
use crate::parse::LlvmFunc;
use crate::symbol::{is_mangled, names_crate};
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
    /// Entries whose body did not parse, with the failure that rejected them.
    entry_errors: Vec<(String, TranslateError)>,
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
    let entries = entry_names(&parsed.funcs, &parsed.entry_errors);
    Ok(ClosedModule {
        funcs: parsed.funcs,
        entries,
        skipped: parsed.skipped,
        noreturn: parsed.noreturn,
        meta,
        entry_errors: parsed.entry_errors,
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
        entry_errors: Vec::new(),
    };
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (index, text) in modules.iter().enumerate() {
        let parsed = parse::parse_module(text)?;
        closure.meta.extend(meta::extract(text)?);
        closure.skipped.extend(parsed.skipped);
        closure.noreturn.extend(parsed.noreturn);
        if index == 0 {
            closure.entries = entry_names(&parsed.funcs, &parsed.entry_errors);
        }
        closure.entry_errors.extend(parsed.entry_errors);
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
    // emitted WGSL follows the function order, so it is sorted by the stable
    // spelling here: the raw symbols contain environment hashes, and sorting
    // those would order two crates (or two versions of one) differently on
    // every build. The body fingerprint breaks a tie between symbols that
    // normalize to the same name without reintroducing the hash. When both the
    // stable name and fingerprint are equal, the functions are identical and
    // the order does not matter; use an insertion-order ordinal that does not
    // depend on the hash.
    let mut ordinal_index: std::collections::HashMap<(String, u64), usize> =
        std::collections::HashMap::new();
    let mut ordinal_counter = 0;
    for func in &closure.funcs {
        let key = (
            crate::symbol::stable_name(&func.name).to_string(),
            func.stable_fingerprint(),
        );
        ordinal_index.entry(key).or_insert_with(|| {
            ordinal_counter += 1;
            ordinal_counter - 1
        });
    }
    closure.funcs.sort_by(|left, right| {
        let left_stable = crate::symbol::stable_name(&left.name);
        let right_stable = crate::symbol::stable_name(&right.name);
        match left_stable.cmp(&right_stable) {
            std::cmp::Ordering::Equal => {
                let left_fp = left.stable_fingerprint();
                let right_fp = right.stable_fingerprint();
                match left_fp.cmp(&right_fp) {
                    std::cmp::Ordering::Equal => {
                        let left_key = (left_stable.to_string(), left_fp);
                        let right_key = (right_stable.to_string(), right_fp);
                        ordinal_index[&left_key].cmp(&ordinal_index[&right_key])
                    }
                    other => other,
                }
            }
            other => other,
        }
    });
    Ok(closure)
}

/// The stage entries of one module, in declaration order.
///
/// An entry whose body failed to parse is still an entry: it is appended after
/// the ones that parsed so the translator can report it against its own name
/// while the rest of the module goes through.
fn entry_names(funcs: &[LlvmFunc], errors: &[(String, TranslateError)]) -> Vec<String> {
    let mut names: Vec<String> = funcs
        .iter()
        .filter(|func| parse::is_entry(&func.name))
        .map(|func| func.name.clone())
        .collect();
    for (name, _) in errors {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

/// Whether two modules define `name` with the same signature and body.
fn same_definition(left: &LlvmFunc, right: &LlvmFunc) -> bool {
    left.ret_ty == right.ret_ty && left.params == right.params && left.blocks == right.blocks
}

/// Lower a closure's functions and emit its module.
pub(crate) fn translate(
    mut closure: ClosedModule,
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
    let mut failures = entry_failures(&mut closure, only)?;
    let module = inline::inline_pointer_calls(closure.funcs)?;
    let funcs = select_entries(&module, &closure.entries, only)?;
    if funcs.is_empty() {
        return Err(first_failure(failures));
    }
    let mut lowering = lower::Lowering::new(&structs, sampling);
    lowering.reserve_skipped(closure.skipped);
    lowering.reserve_noreturn(closure.noreturn);
    lowering.reserve_diverging(&module);
    lowering.reserve_definitions(&module);
    lowering.reserve_barriers(&module);
    lowering.add_helpers(&module, &funcs)?;
    let (translated, rejected) = lower_entries(&mut lowering, &funcs, &closure.meta, workgroup);
    // An all-entry run reports each failure as an `EntryFailure`, whose Display
    // already names the entry. A selected entry returns the error itself, so
    // wrap it here to keep that caller-facing message explicit.
    failures.extend(if only.is_some() {
        rejected
            .into_iter()
            .map(|failure| EntryFailure {
                error: entry_rejected(&failure.entry, failure.error),
                entry: failure.entry,
            })
            .collect()
    } else {
        rejected
    });
    if translated == 0 {
        return Err(first_failure(failures));
    }
    let mut emitted = emit::emit(lowering.finish())?;
    emitted.failures = failures;
    Ok(emitted)
}

/// Seed failures from entries whose body did not parse.
///
/// A selected entry reports its parse error immediately; an all-entry
/// translation keeps the failures of the caller's own entries and lowers the
/// rest of the module.
fn entry_failures(
    closure: &mut ClosedModule,
    only: Option<&str>,
) -> Result<Vec<EntryFailure>, TranslateError> {
    match only {
        Some(entry) => {
            if let Some(index) = closure
                .entry_errors
                .iter()
                .position(|(name, _)| name == entry)
            {
                let (_, error) = closure.entry_errors.swap_remove(index);
                return Err(entry_rejected(entry, error));
            }
            Ok(Vec::new())
        }
        None => {
            let entries = closure.entries.clone();
            Ok(closure
                .entry_errors
                .drain(..)
                .filter(|(entry, _)| entries.contains(entry))
                .map(|(entry, error)| EntryFailure { entry, error })
                .collect())
        }
    }
}

/// The functions to lower, in the caller's entry order or as one selection.
fn select_entries<'a>(
    module: &'a [LlvmFunc],
    entries: &[String],
    only: Option<&str>,
) -> Result<Vec<&'a LlvmFunc>, TranslateError> {
    match only {
        Some(entry) => module
            .iter()
            .find(|func| func.name == entry)
            .map(|func| vec![func])
            .ok_or_else(TranslateError::unsupported),
        None => Ok(entries
            .iter()
            .filter_map(|entry| module.iter().find(|func| func.name == *entry))
            .collect()),
    }
}

/// The error that ends a translation when no entry survived.
fn first_failure(failures: Vec<EntryFailure>) -> TranslateError {
    failures
        .into_iter()
        .next()
        .map_or_else(TranslateError::unsupported, |failure| failure.error)
}

/// Lower every selected entry, restoring the module after each rejection.
///
/// One entry's failure must not leave a half-built function, global or type
/// behind: the module is restored to the state before the attempt and the next
/// entry starts from there. Cloning is cheap next to lowering a body, and it
/// keeps the module independent of the order entries happen to fail in.
fn lower_entries(
    lowering: &mut lower::Lowering,
    funcs: &[&LlvmFunc],
    shader_meta: &[meta::ShaderMeta],
    workgroup: Workgroup,
) -> (usize, Vec<EntryFailure>) {
    let mut translated = 0usize;
    let mut failures = Vec::new();
    for func in funcs {
        let size = match workgroup {
            Workgroup::PerEntry => shader_meta
                .iter()
                .find(|meta| meta.entry == func.name)
                .map_or(ornis_gpu_abi::symbols::CS_WORKGROUP, |meta| meta.workgroup),
            Workgroup::Fixed(size) => size,
        };
        let before = lowering.clone();
        if let Err(error) = lowering.push(func, size) {
            *lowering = before;
            failures.push(EntryFailure {
                entry: func.name.clone(),
                error,
            });
            continue;
        }
        translated += 1;
    }
    (translated, failures)
}

/// Wrap an entry's rejection with the entry it belongs to.
///
/// Lowering already names the function, block and instruction when it can; a
/// parse failure of the body does not, and the caller of the whole module still
/// has to see *which* entry it can drop.
fn entry_rejected(entry: &str, error: TranslateError) -> TranslateError {
    TranslateError::UnsupportedType(format!("entry `{entry}` cannot be translated: {error}"))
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
        .any(|callee| !defined.contains(callee) && !is_boundary_symbol(callee, &defined))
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
/// * the libm math functions, which lower to the same builtins instead of to
///   the crate's software body (see [`crate::libm`]);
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
fn is_boundary_symbol(callee: &str, defined: &std::collections::HashSet<&str>) -> bool {
    callee.starts_with("llvm.")
        || crate::libm::replacement(
            callee,
            if defined.contains(callee) {
                crate::libm::Owner::Defined
            } else {
                crate::libm::Owner::Imported
            },
        )
        .is_some()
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

#[cfg(test)]
mod tests {
    use super::*;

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

        let libm = caller_of("_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf");
        assert!(
            !needs_dependency_closure(&libm),
            "libm math is lowered to a WGSL builtin, not linked"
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
        // A longer length prefix that merely ends in "16": the digits are
        // maximal, so they read as 116, which is not this crate's length.
        assert!(
            !names_crate("_RNvCs1_116ornis_gpu_shader4call", SDK_CRATE),
            "a 116-digit segment is another crate"
        );
        assert!(
            !names_crate("_ZN116ornis_gpu_shader4callE", SDK_CRATE),
            "the same under legacy mangling"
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
        // ... and that "if unknown" is a real, named failure rather than a
        // silently wrong shader: the translation stops and says which callee it
        // could not resolve.
        let error = crate::translate(&caller_of("my_dependency_helper"))
            .expect_err("an unknown bare callee cannot be lowered");
        let message = error.to_string();
        assert!(
            message.contains("my_dependency_helper"),
            "the message must name the callee: {message}"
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

    /// `names_crate` reads the crate root, not any path segment.
    ///
    /// A module of the kernel's own can be called `libm`: replacing
    /// `mycrate::libm::sinf` with the `sin` builtin would translate a program
    /// the crate never wrote.
    #[test]
    fn a_crate_name_is_read_from_the_crate_root() {
        use super::names_crate;
        // v0: the crate root follows the crate disambiguator.
        assert!(names_crate("_RNvNtNtCs1_4libm4math4sinf4sinf", "libm"));
        assert!(!names_crate("_RNvNtNtCs1_7mycrate4libm4sinf", "libm"));
        // Legacy: the crate root is the first production.
        assert!(names_crate(
            "_ZN4libm4math4sinf4sinf17h0123456789abcdefE",
            "libm"
        ));
        assert!(!names_crate("_ZN7mycrate4libm4sinfE", "libm"));
        // A longer crate name is another crate, in both schemes.
        assert!(!names_crate("_RNvNtCs1_9mylibm4sinf4sinf", "libm"));
        assert!(!names_crate(
            "_ZN26ornis_gpu_shader4callE",
            "ornis_gpu_shader"
        ));
        // The disambiguator still separates the SDK from its longer sibling.
        assert!(names_crate(
            "_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi17import_vertex_index",
            "ornis_gpu_shader"
        ));
        assert!(!names_crate(
            "_RNvCs1234_29ornis_gpu_shaders_cross_crate10wave4wave",
            "ornis_gpu_shader"
        ));
        // An already-normalised symbol still names its crate.
        assert!(names_crate("_RNvNtNtCs_4libm4math4sinf4sinf", "libm"));
        // A bare name has no crate at all.
        assert!(!names_crate("sinf", "libm"));
        assert!(!names_crate("llvm.sin.f32", "libm"));
    }

    /// The body fingerprint is a property of the IR, not of `Debug` output.
    ///
    /// It is what distinguishes two symbols that normalise to one name, so it
    /// has to change when the body changes and stay the same across rebuilds —
    /// including for a callee whose own symbol carries a crate hash.
    #[test]
    fn the_body_fingerprint_tracks_the_body_not_the_formatting() {
        let one = crate::translate(
            r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @_RNvNtNtCsFIRST_4demo3run3run(float %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @_RNvNtNtCsFIRST_4demo3run3run(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#,
        )
        .expect("a helper translates");
        let rebuilt = crate::translate(
            r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @_RNvNtNtCsOTHER_4demo3run3run(float %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @_RNvNtNtCsOTHER_4demo3run3run(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#,
        )
        .expect("the same helper under another hash translates");
        assert_eq!(
            one.wgsl, rebuilt.wgsl,
            "the crate hash must not reach the fingerprint"
        );
    }

    #[test]
    fn deterministic_sort_with_equal_stable_name_and_fingerprint() {
        // Test with two pairs: same function body but different hashes (varying lengths)
        let pair_a_long = r#"
define dso_local float @_RNvNtNtCsVERYLONGHASH_4demo3run3run(float %x) {
start:
  ret float %x
}
"#;
        let pair_b_long = r#"
define dso_local float @_RNvNtNtCsANOTHERLONGHASH_4demo3run3run(float %x) {
start:
  ret float %x
}
"#;
        let merged_ab = super::merge(&[pair_a_long, pair_b_long]).expect("a then b merge");
        let names_ab: Vec<String> = merged_ab.funcs.iter().map(|f| f.name.clone()).collect();

        let merged_ba = super::merge(&[pair_b_long, pair_a_long]).expect("b then a merge");
        let names_ba: Vec<String> = merged_ba.funcs.iter().map(|f| f.name.clone()).collect();

        assert_eq!(names_ab.len(), 2, "should have 2 functions");
        assert_eq!(names_ba.len(), 2, "should have 2 functions");

        assert_eq!(
            crate::symbol::stable_name(&names_ab[0]),
            crate::symbol::stable_name(&names_ab[1]),
            "both should have same stable_name"
        );

        assert!(
            names_ab[0] != names_ab[1],
            "raw names must differ (different hashes)"
        );

        assert_eq!(
            names_ab[0], names_ba[1],
            "order depends on input module order, not hash: a_long first in ab, second in ba"
        );
        assert_eq!(
            names_ab[1], names_ba[0],
            "order depends on input module order, not hash: b_long second in ab, first in ba"
        );
    }
}
