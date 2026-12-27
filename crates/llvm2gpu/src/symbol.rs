//! The ABI symbol a call names, exactly.
//!
//! A call reaches the translator as the Rust symbol rustc emitted —
//! `_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi19import_vertex_index` — while
//! the hand-written IR of the tests names the same import bare
//! (`vertex_index`). Matching used to be `callee.contains(symbol)`, which
//! answers for names it was never asked about: a kernel helper called
//! `import_vertex_index_extra` was lowered as `@builtin(vertex_index)`, and a
//! helper whose body left the subset disappeared entirely because its call fell
//! through to the import dispatch.
//!
//! [`imported`] reduces both forms to the symbol and the call sites compare it
//! whole. Whether a callee is a *helper* is not a name question at all: it is
//! decided by whether the module defines it.
//!
//! [`stable_module`] rewrites the emitted names once, before validation, so a
//! build-host crate hash cannot reach WGSL or SPIR-V.

/// The ABI symbol `callee` names — `vertex_index` for both mangled and bare
/// forms of the import.
///
/// A mangled Rust symbol ends in `<len>import_<symbol>`, so the tail after the
/// last `import_` is the symbol; a name that does not look like that is
/// returned unchanged, which leaves `llvm.fabs.f32`-style intrinsics and bare
/// test IR intact. A kernel helper named `import_<symbol>` would be
/// indistinguishable from the import — the SDK owns the `import_` prefix, and
/// [`crate::lower`] never dispatches a name the module defines.
pub(crate) fn imported(callee: &str) -> &str {
    let name = if is_mangled(callee) {
        segment(callee).unwrap_or(callee)
    } else {
        callee
    };
    // Several SDK shims are named `import_<symbol>` because they exist only to
    // declare the import; the ABI symbol is the part after the prefix.
    name.strip_prefix("import_").unwrap_or(name)
}

/// Whether `symbol` is a mangled Rust name rather than a bare IR name.
///
/// `_R` is the v0 scheme and `_ZN` the legacy one. The check is not cosmetic:
/// a bare ABI name such as `texture_load_2d_f32x4` ends in `3` + `2x4`, which
/// a length-prefixed scan would happily read as a segment.
pub(crate) fn is_mangled(symbol: &str) -> bool {
    symbol.starts_with("_R") || symbol.starts_with("_ZN")
}

/// A build-environment-independent spelling of a mangled Rust symbol.
///
/// rustc's disambiguators (`Cs…_` in v0 and the trailing `17h…` in the
/// legacy scheme) hash the build environment, so writing them into WGSL makes
/// an artifact differ between machines even when the IR is identical. This
/// replaces each hash with a fixed marker while keeping the symbol's path and
/// function name; a bare name is returned unchanged. It is not a demangler:
/// the rest of the symbol is left as rustc spelled it.
pub(crate) fn stable_name(symbol: &str) -> String {
    if symbol.starts_with("_R") {
        stable_v0(symbol)
    } else if symbol.starts_with("_ZN") {
        stable_legacy(symbol)
    } else {
        symbol.to_string()
    }
}

/// Replace every v0 crate disambiguator (`Cs` + base62 + `_`) with `Cs_`.
///
/// v0 spells every identifier as a decimal length followed by that many
/// characters. The scan therefore copies a length-prefixed segment whole and
/// only looks for a disambiguator between productions. That keeps an ordinary
/// identifier starting with `Cs` untouched even when the preceding production
/// ends in a digit (`…3f32Cs…_…`): `3f32` is skipped as a segment, while the
/// `Cs…_` after it is seen as a production.
fn stable_v0(symbol: &str) -> String {
    let bytes = symbol.as_bytes();
    let mut stable = String::with_capacity(symbol.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() {
            let mut digits_end = at;
            while digits_end < bytes.len() && bytes[digits_end].is_ascii_digit() {
                digits_end += 1;
            }
            let length = symbol[at..digits_end].parse::<usize>().unwrap_or(0);
            let end = digits_end.saturating_add(length);
            if length > 0
                && end <= bytes.len()
                && bytes[digits_end..end]
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            {
                stable.push_str(&symbol[at..end]);
                at = end;
                continue;
            }
        }
        if let Some(end) = v0_disambiguator_end(bytes, at) {
            stable.push_str("Cs_");
            at = end;
            continue;
        }
        // A bare `s<base-62>_` is the impl/trait disambiguator. It must be
        // consumed whole: the digit after `s` would otherwise read as a
        // `<length><identifier>` production and swallow the `_Cs…` that
        // follows it (`…Ms5_Cs3dkc…` lost its crate hash that way).
        if let Some(end) = v0_disambiguator_tag_end(bytes, at) {
            stable.push_str(&symbol[at..end]);
            at = end;
            continue;
        }
        stable.push(bytes[at] as char);
        at += 1;
    }
    stable
}

/// End just past a v0 disambiguator at `at`: the `tag` bytes, a base-62 run
/// and the closing `_`.
fn disambiguator_end(bytes: &[u8], at: usize, tag: &[u8]) -> Option<usize> {
    if !bytes.get(at..)?.starts_with(tag) {
        return None;
    }
    let mut end = at + tag.len();
    while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
        end += 1;
    }
    (end > at + tag.len() && bytes.get(end) == Some(&b'_')).then_some(end + 1)
}

/// End just past a bare v0 `s` + base-62 + `_` disambiguator at `at`.
fn v0_disambiguator_tag_end(bytes: &[u8], at: usize) -> Option<usize> {
    disambiguator_end(bytes, at, b"s")
}

/// The end just past a v0 `Cs` + base62 + `_` disambiguator starting at `at`.
pub(crate) fn v0_disambiguator_end(bytes: &[u8], at: usize) -> Option<usize> {
    disambiguator_end(bytes, at, b"Cs")
}

/// Replace environment hashes inside arbitrary text, for stable fingerprints.
///
/// Unlike [`stable_name`], this does not need a symbol boundary: it is used on
/// debug text of a function body, where call targets appear inside quotes and
/// only the hash itself matters. Every `Cs` + base62 + `_` and every legacy
/// `17h` + 16 hex digits is replaced by a fixed marker.
pub(crate) fn normalize_environment_hashes(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut stable = String::with_capacity(text.len());
    let mut at = 0;
    while at < bytes.len() {
        if let Some(end) = v0_disambiguator_end(bytes, at) {
            stable.push_str("Cs_");
            at = end;
            continue;
        }
        const HASH_LEN: usize = 19;
        if at + HASH_LEN <= bytes.len()
            && &bytes[at..at + 3] == b"17h"
            && bytes[at + 3..at + HASH_LEN]
                .iter()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            stable.push_str("17h");
            at += HASH_LEN;
            continue;
        }
        // `at` only stops between characters: every branch above either
        // advances past an ASCII run or copies one whole `char`.
        let ch = text[at..].chars().next().unwrap_or('\0');
        stable.push(ch);
        at += ch.len_utf8();
    }
    stable
}

/// Drop the legacy scheme's final `17h` + 16 hex-digit hash.
fn stable_legacy(symbol: &str) -> String {
    let Some(body) = symbol.strip_suffix('E') else {
        return symbol.to_string();
    };
    const HASH_LEN: usize = 19;
    if body.len() < HASH_LEN {
        return symbol.to_string();
    }
    let hash_at = body.len() - HASH_LEN;
    let hash = &body[hash_at..];
    if hash.starts_with("17h") && hash[3..].bytes().all(|byte| byte.is_ascii_hexdigit()) {
        format!("{}E", &body[..hash_at])
    } else {
        symbol.to_string()
    }
}

/// Whether a mangled `symbol` belongs to the crate named `crate_`.
///
/// The test is not "does this text appear anywhere in the path" but "is this
/// the crate the symbol was defined in". A path module can be spelled like a
/// crate: `mycrate::libm::sinf` mangles to `_RNvNtCs…_7mycrate4libm4sinf`,
/// which a segment-at-any-depth test reads as libm and lowers to a builtin —
/// silently replacing the kernel's own `libm` module. [`crate_name`] answers
/// from the one position that names the crate root, so only a real `libm`
/// symbol matches.
pub(crate) fn names_crate(symbol: &str, crate_: &str) -> bool {
    crate_name(symbol) == Some(crate_)
}

/// The crate a mangled `symbol` was defined in, by its mangling path.
///
/// Both schemes spell a path as `<length><identifier>` productions, and both
/// name the crate root in a fixed position:
///
/// * v0 puts it right after the crate disambiguator: `_RNvNtNtCs<hash>_4libm…`
///   is crate `libm`, module `math`;
/// * legacy puts it first: `_ZN4libm4math…E`.
///
/// Reading the root instead of scanning for the text keeps a module of the same
/// name (`mycrate::libm`) and a longer crate that ends in the name
/// (`26ornis_gpu_shader` is not `16ornis_gpu_shader`) from matching. A bare
/// name is not a Rust symbol and has no crate.
pub(crate) fn crate_name(symbol: &str) -> Option<&str> {
    if let Some(inner) = symbol.strip_prefix("_ZN").and_then(|s| s.strip_suffix('E')) {
        return production(inner).map(|(name, _)| name);
    }
    if !symbol.starts_with("_R") {
        return None;
    }
    let bytes = symbol.as_bytes();
    // Past the `_R` scheme prefix: the scheme tag is a bare letter.
    let mut at = 2;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() {
            // An ordinary `<length><identifier>` production, which may itself
            // begin with `Cs` (`9Cs123_foo` is one identifier, not a hash).
            let Some((_, end)) = production(&symbol[at..]) else {
                at += 1;
                continue;
            };
            at += end;
            continue;
        }
        if let Some(end) =
            v0_disambiguator_end(bytes, at).or_else(|| normalized_disambiguator_end(bytes, at))
        {
            // The production right after the crate disambiguator is the crate.
            return production(&symbol[end..]).map(|(name, _)| name);
        }
        at += 1;
    }
    None
}

/// One `<length><identifier>` production: the identifier and the bytes it spans.
pub(crate) fn production(text: &str) -> Option<(&str, usize)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let length: usize = text.get(..digits)?.parse().ok()?;
    let end = digits.checked_add(length)?;
    let name = text.get(digits..end)?;
    name.bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        .then_some((name, end))
}

/// End just past an already-normalised `Cs_` disambiguator at `at`.
///
/// Length of the normalized disambiguator prefix "Cs_".
const NORMALIZED_DISAMBIGUATOR_PREFIX_LEN: usize = 3;

/// [`stable_name`] replaces every `Cs<hash>_` with `Cs_`, and normalisation has
/// to stay idempotent: a second pass over `…Cs_4libm…` must read the same
/// crate. [`v0_disambiguator_end`] requires at least one hash character, so the
/// empty form needs its own check.
pub(crate) fn normalized_disambiguator_end(bytes: &[u8], at: usize) -> Option<usize> {
    (bytes.get(at) == Some(&b'C')
        && bytes.get(at + 1) == Some(&b's')
        && bytes.get(at + 2) == Some(&b'_'))
    .then_some(at + NORMALIZED_DISAMBIGUATOR_PREFIX_LEN)
}

/// Last `<length><identifier>` production of a mangled Rust symbol.
///
/// A v0 symbol is a sequence of productions and the identifier is one of them,
/// each spelled as its decimal length followed by that many identifier chars
/// (`29texture_sample_level_2d_f32x4`). The length makes the boundary exact
/// without parsing the rest of the symbol, which is why this is not a
/// demangler: only the tail is needed, and a name that is not mangled has no
/// such production and is returned whole by the caller.
///
/// The tail is found by scanning backwards for a digit run that ends with
/// the tail's length, but a match only counts when the digits start at a
/// production boundary the left-to-right walk in `tiling_boundaries` actually
/// lands on. A crate hash is base-62 text (`hEXr42qLEY2`): the `42` inside it
/// equals the length of the long suffix after it, so an unguarded scan
/// returned that suffix as the segment and the `gpu_dot3_xyz` import never
/// matched. Names the walk cannot tile fall back to the scan alone, which
/// keeps its previous answers for them.
fn segment(symbol: &str) -> Option<&str> {
    let boundaries = tiling_boundaries(symbol);
    segment_backward(symbol, &boundaries).or_else(|| segment_backward(symbol, &[]))
}

/// Production boundaries a left-to-right walk of a v0 symbol lands on.
///
/// `Cs<base62>_` crate disambiguators, bare `s<base62>_` impl disambiguators
/// and `B<base62>_` path references are consumed whole, so their digits are
/// never read as a length prefix; a `<length><identifier>` production
/// records its starting position and is jumped over, so digits inside an
/// identifier are not read as one either. This is the same walking
/// discipline `stable_v0` uses, kept separate because the two passes need
/// different things from it.
fn tiling_boundaries(symbol: &str) -> Vec<usize> {
    let bytes = symbol.as_bytes();
    let mut boundaries = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let tag = match bytes[at] {
            b'C' if bytes.get(at + 1) == Some(&b's') => 2,
            b's' => 1,
            _ => 0,
        };
        let mut end = at + tag;
        while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
            end += 1;
        }
        if tag > 0 && end > at + tag && bytes.get(end) == Some(&b'_') {
            at = end + 1;
            continue;
        }
        if bytes[at] == b'B' && end > at + 1 && bytes.get(end) == Some(&b'_') {
            at = end + 1;
            continue;
        }
        if bytes[at].is_ascii_digit() {
            let mut digits_end = at;
            while digits_end < bytes.len() && bytes[digits_end].is_ascii_digit() {
                digits_end += 1;
            }
            let length = symbol[at..digits_end].parse::<usize>().unwrap_or(0);
            let production_end = digits_end.saturating_add(length);
            if length > 0
                && production_end <= bytes.len()
                && bytes[digits_end..production_end]
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            {
                boundaries.push(at);
                at = production_end;
                continue;
            }
        }
        at += 1;
    }
    boundaries
}

/// The backward scan itself: the longest tail whose preceding digit run ends
/// with the tail's length. The run may continue into the previous production
/// (`…2M413normal_matrix`: the run is `413`, the length prefix is its `13`
/// suffix), so every suffix of the run is tried; with `boundaries` non-empty
/// a suffix only counts when it starts at a walked boundary, and empty
/// boundaries accept any start.
fn segment_backward(symbol: &str, boundaries: &[usize]) -> Option<&str> {
    let bytes = symbol.as_bytes();
    for length in (1..=symbol.len()).rev() {
        let start = symbol.len() - length;
        let candidate = &symbol[start..];
        if !candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            break;
        }
        let mut run_start = start;
        while run_start > 0 && bytes[run_start - 1].is_ascii_digit() {
            run_start -= 1;
        }
        for split in run_start..start {
            if symbol[split..start].parse::<usize>() == Ok(length)
                && (boundaries.is_empty() || boundaries.contains(&split))
            {
                return Some(candidate);
            }
        }
    }
    None
}

/// Strip build-host hashes from every function, entry, constant and global name.
///
/// Rust v0 symbols carry the crate disambiguator as a `Cs<base62>_` production.
/// Its hash changes with the build environment, so two machines translating the
/// same closure would otherwise emit different WGSL and SPIR-V names. The
/// rewrite uses [`stable_name`] and happens in place: the module can be
/// hundreds of functions and cloning it just to rename them is wasted work.
// qual:allow(complexity, max_cognitive=24) reason: "one loop per named arena (functions, locals, expressions, entry points) is the whole pass"
pub(crate) fn stable_module(module: &mut naga::Module) {
    for (_, function) in module.functions.iter_mut() {
        if let Some(name) = function.name.as_mut() {
            *name = stable_module_name(name);
        }
        // Naga names locals after the Rust value they carry (`_RNv…_sink`),
        // and those names reach WGSL as `var` declarations.
        for (_, local) in function.local_variables.iter_mut() {
            if let Some(name) = local.name.as_mut() {
                *name = stable_module_name(name);
            }
        }
        for (_, name) in function.named_expressions.iter_mut() {
            *name = stable_module_name(name);
        }
    }
    for entry in &mut module.entry_points {
        entry.name = stable_module_name(&entry.name);
        // An entry point owns a separate `Function`, so its locals are not
        // reached by the loop above.
        for (_, local) in entry.function.local_variables.iter_mut() {
            if let Some(name) = local.name.as_mut() {
                *name = stable_module_name(name);
            }
        }
        for (_, name) in entry.function.named_expressions.iter_mut() {
            *name = stable_module_name(name);
        }
    }
    for (_, constant) in module.constants.iter_mut() {
        if let Some(name) = constant.name.as_mut() {
            *name = stable_module_name(name);
        }
    }
    for (_, global) in module.global_variables.iter_mut() {
        if let Some(name) = global.name.as_mut() {
            *name = stable_module_name(name);
        }
    }
}

/// A Naga name, which may carry the translator's `const_` prefix before a
/// Rust symbol (`const__RNv...`) or embed one after a field prefix
/// (`out.RNv...`, escaped as `out_u002e_RNv...`).
fn stable_module_name(name: &str) -> String {
    let stable = match name.strip_prefix("const_") {
        Some(symbol) => format!("const_{}", stable_name(symbol)),
        None => stable_name(name),
    };
    // Embedded symbols are not at the start of the name, so the whole-symbol
    // rewrite above leaves them; the text-level hash normalizer catches them.
    normalize_environment_hashes(&stable)
}

#[cfg(test)]
mod tests {
    use super::{
        imported, normalize_environment_hashes, stable_module, stable_module_name, stable_name,
    };

    /// Both spellings of an import reduce to the bare symbol, and names that
    /// merely contain it do not.
    #[test]
    fn a_symbol_is_the_tail_of_the_mangled_name() {
        assert_eq!(
            imported("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi19import_vertex_index"),
            "vertex_index"
        );
        assert_eq!(
            imported("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi22import_vertex_position"),
            "vertex_position"
        );
        assert_eq!(imported("vertex_index"), "vertex_index");
        assert_eq!(imported("llvm.fabs.f32"), "llvm.fabs.f32");
        assert_eq!(
            imported("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi21texture_load_2d_f32x4"),
            "texture_load_2d_f32x4",
            "a segment without the `import_` prefix is not an import name"
        );
    }

    /// A digit run inside the base-62 crate hash is not a length prefix: in
    /// `hEXr42qLEY2` the `42` equals the 42 characters after it, and an
    /// unguarded backward scan returned that whole suffix as the segment, so
    /// the `gpu_dot3_xyz` import never matched and entries calling it failed
    /// to translate.
    #[test]
    fn a_digit_run_in_the_crate_hash_is_not_a_length_prefix() {
        assert_eq!(
            imported("_RNvNtCshEXr42qLEY2_16ornis_gpu_shader3abi12gpu_dot3_xyz"),
            "gpu_dot3_xyz"
        );
    }

    /// Production boundaries are walked, not guessed: a path through a
    /// `B<base62>_` reference keeps its final identifier even though the
    /// digit run before it (`413`) continues into the previous production's
    /// last digit.
    #[test]
    fn a_referenced_paths_final_identifier_survives_the_scan() {
        assert_eq!(
            imported("_RNvMs_NtCs7qzl3DdH8fB_12ornis_gpu_ik4mathNtB5_2M413normal_matrix"),
            "normal_matrix"
        );
    }

    /// A generated artifact must not depend on rustc's environment hash.
    #[test]
    fn stable_names_drop_build_environment_hashes() {
        let a = stable_name("_RNvNtNtCsgbZAWc0afCF_4libm4math8copysign9copysignf");
        let b = stable_name("_RNvNtNtCs2xIMOK3TZhz_4libm4math8copysign9copysignf");
        assert_eq!(a, b);
        assert_eq!(a, "_RNvNtNtCs_4libm4math8copysign9copysignf");
        assert_eq!(
            stable_name("_ZN4libm4math4sinf4sinf17h0123456789abcdefE"),
            "_ZN4libm4math4sinf4sinfE"
        );
        assert_eq!(stable_name("cs_main"), "cs_main");
        assert_eq!(stable_name("llvm.sin.f32"), "llvm.sin.f32");
        assert_eq!(
            stable_name("_RNvNt4demo9Cs123_foo"),
            "_RNvNt4demo9Cs123_foo",
            "an identifier that merely starts with `Cs` is not a disambiguator"
        );
        assert_eq!(
            stable_name("_RNvNtNt3f32CsgbZAWc0afCF_4libm4math4sinf4sinf"),
            "_RNvNtNt3f32Cs_4libm4math4sinf4sinf",
            "a disambiguator after an identifier ending in a digit is still a hash"
        );
    }

    /// An `s<base-62>_` impl disambiguator precedes the crate root. Reading the
    /// digit after `s` as a length prefix swallowed `_Cs…` and left the hash in
    /// the name, so two build environments emitted different WGSL.
    #[test]
    fn impl_disambiguators_do_not_swallow_the_crate_hash() {
        let a = stable_name("_RNvMs5_Cs3dkc1Qms593_14ornis_gpu_avbd25stamp_pair_contacts");
        let b = stable_name("_RNvMs5_CseRMdckaoQ4A_14ornis_gpu_avbd25stamp_pair_contacts");
        assert_eq!(a, b);
        assert_eq!(a, "_RNvMs5_Cs_14ornis_gpu_avbd25stamp_pair_contacts");
    }

    /// Naga expression names embed a symbol after a field prefix, where the
    /// whole-symbol rewrite cannot see it; the text normalizer reaches it.
    #[test]
    fn embedded_symbols_lose_their_environment_hash() {
        assert_eq!(
            normalize_environment_hashes(
                "out_u002e_RNvMs5_Cs3dkc1Qms593_14ornis_gpu_avbdNtB5_9JointDual"
            ),
            "out_u002e_RNvMs5_Cs_14ornis_gpu_avbdNtB5_9JointDual"
        );
    }

    /// Naga local variables reach WGSL as `var` declarations, so their names
    /// need the same normalization as globals and functions.
    #[test]
    fn local_variable_names_are_normalized() {
        let mut module = naga::Module::default();
        let ty = module.types.insert(
            naga::Type {
                name: None,
                inner: naga::TypeInner::Scalar(naga::Scalar {
                    kind: naga::ScalarKind::Uint,
                    width: 4,
                }),
            },
            naga::Span::default(),
        );
        let mut function = naga::Function::default();
        function.local_variables.append(
            naga::LocalVariable {
                name: Some("_RNvCs1234_7mycrate5twice".to_string()),
                ty,
                init: None,
            },
            naga::Span::default(),
        );
        module.functions.append(function, naga::Span::default());
        stable_module(&mut module);
        let name = module
            .functions
            .iter()
            .next()
            .and_then(|(_, function)| function.local_variables.iter().next())
            .and_then(|(_, local)| local.name.as_deref());
        assert_eq!(name, Some("_RNvCs_7mycrate5twice"));
    }

    /// A longer name that contains a symbol is a different symbol: this is the
    /// substitution the previous `contains` matching allowed.
    #[test]
    fn a_longer_name_is_not_the_symbol() {
        assert_ne!(
            imported("_RNxxxx25import_vertex_input_u32x4"),
            "vertex_input_u32"
        );
        assert_eq!(
            imported("_RNxxxx25import_vertex_input_u32x4"),
            "vertex_input_u32x4"
        );
        assert_ne!(
            imported("_RNxxxx29import_fragment_uv_lane_extra"),
            "fragment_uv_lane"
        );
    }

    /// The SDK's shim name is what the call names, not the link name: a shim
    /// called `texture_sample_level_f32x4` reaches the translator as
    /// `...29texture_sample_level_2d_f32x4` because that is its Rust name.
    #[test]
    fn a_shim_keeps_its_own_spelling() {
        assert_eq!(
            imported("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi29texture_sample_level_2d_f32x4"),
            "texture_sample_level_2d_f32x4"
        );
        assert_eq!(
            imported("_RNvNtCs7qzl3DdH8fB_16ornis_gpu_shader3abi23import_fragment_uv_lane"),
            "fragment_uv_lane"
        );
    }

    #[test]
    fn crate_hashes_are_replaced_with_the_stable_marker() {
        assert_eq!(
            stable_name("_RNvNtCs1a2b_6kernel16load_checked"),
            "_RNvNtCs_6kernel16load_checked"
        );
        assert_eq!(
            stable_name("_RNvNtNtCsgbZAWc0afCF_4libm4math5floor6floorf"),
            "_RNvNtNtCs_4libm4math5floor6floorf"
        );
        assert_eq!(
            stable_name("_RNvCs1234_7mycrate5twice"),
            "_RNvCs_7mycrate5twice"
        );
    }

    /// Generic instantiations put `I` between the path and the crate root;
    /// the old preceding-tag scan missed this real `libm::fmaximum` symbol.
    #[test]
    fn generic_instantiations_are_normalized() {
        assert_eq!(
            stable_name("_RINvNtNtNtCsgbZAWc0afCF_4libm4math7generic8fmaximum8fmaximumdEB8_"),
            "_RINvNtNtNtCs_4libm4math7generic8fmaximum8fmaximumdEB8_"
        );
    }

    /// Closures and trait impls spell their disambiguator after `NC` and `Y`,
    /// neither of which is a path tag. Both must still be stripped.
    #[test]
    fn closures_and_impls_are_normalized() {
        assert_eq!(
            stable_name("_RNCNCs1234_7mycrate4main0"),
            "_RNCNCs_7mycrate4main0"
        );
        assert_eq!(
            stable_name("_RNvYCs1234_7mycrate5Trait4call"),
            "_RNvYCs_7mycrate5Trait4call"
        );
    }

    /// A translator global is `const_` + symbol; only the symbol is rewritten.
    #[test]
    fn constant_prefixes_are_preserved() {
        assert_eq!(
            stable_module_name("const__RNvCs1234_7mycrate5twice"),
            "const__RNvCs_7mycrate5twice"
        );
        assert_eq!(stable_module_name("cs_main"), "cs_main");
    }

    /// The translator prefixes constant globals too, so the module pass must
    /// route them through the same prefix-aware normalization.
    #[test]
    fn a_constant_global_is_normalized_behind_its_prefix() {
        let mut module = naga::Module::default();
        let ty = module.types.insert(
            naga::Type {
                name: None,
                inner: naga::TypeInner::Scalar(naga::Scalar {
                    kind: naga::ScalarKind::Uint,
                    width: 4,
                }),
            },
            naga::Span::default(),
        );
        module.global_variables.append(
            naga::GlobalVariable {
                name: Some("const__RNvCs1234_7mycrate5twice".to_string()),
                space: naga::AddressSpace::Private,
                binding: None,
                ty,
                init: None,
                memory_decorations: naga::MemoryDecorations::empty(),
            },
            naga::Span::default(),
        );
        stable_module(&mut module);
        let name = module
            .global_variables
            .iter()
            .next()
            .and_then(|(_, global)| global.name.as_deref());
        assert_eq!(name, Some("const__RNvCs_7mycrate5twice"));
    }

    #[test]
    fn names_without_a_crate_disambiguator_are_unchanged() {
        assert_eq!(stable_name("cs_main"), "cs_main");
        // The identifier itself is length-prefixed, so its leading `Cs` is not
        // a crate root and must survive.
        assert_eq!(stable_name("_RNv6Csharp3new"), "_RNv6Csharp3new");
    }

    #[test]
    fn legacy_hashes_are_removed() {
        assert_eq!(
            stable_name("_ZN6kernel5twice17h0123456789abcdefE"),
            "_ZN6kernel5twiceE"
        );
    }
}
