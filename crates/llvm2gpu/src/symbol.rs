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
/// A disambiguator follows a production character, so requiring an alphabetic
/// byte before it keeps an ordinary identifier that happens to start with
/// `Cs` (a length-prefixed segment follows a digit) untouched.
fn stable_v0(symbol: &str) -> String {
    let bytes = symbol.as_bytes();
    let mut stable = String::with_capacity(symbol.len());
    let mut at = 0;
    while at < bytes.len() {
        let is_disambiguator = bytes[at] == b'C'
            && bytes.get(at + 1) == Some(&b's')
            && at > 0
            && bytes[at - 1].is_ascii_alphabetic();
        if is_disambiguator {
            let mut end = at + 2;
            while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
                end += 1;
            }
            if end > at + 2 && bytes.get(end) == Some(&b'_') {
                stable.push_str("Cs_");
                at = end + 1;
                continue;
            }
        }
        stable.push(bytes[at] as char);
        at += 1;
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
pub(crate) fn names_crate(symbol: &str, crate_: &str) -> bool {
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

/// Last `<length><identifier>` production of a mangled Rust symbol.
///
/// A v0 symbol is a sequence of productions and the identifier is one of them,
/// each spelled as its decimal length followed by that many identifier chars
/// (`29texture_sample_level_2d_f32x4`). The length makes the boundary exact
/// without parsing the rest of the symbol, which is why this is not a
/// demangler: only the tail is needed, and a name that is not mangled has no
/// such production and is returned whole by the caller.
fn segment(symbol: &str) -> Option<&str> {
    for length in (1..=symbol.len()).rev() {
        let start = symbol.len() - length;
        let candidate = &symbol[start..];
        if !candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            break;
        }
        let prefix = &symbol[..start];
        let digits: String = prefix
            .chars()
            .rev()
            .take_while(char::is_ascii_digit)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if !digits.is_empty() && digits.parse::<usize>() == Ok(length) {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{imported, stable_name};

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
            stable_name("_RNvNt4demo8Cs123_foo"),
            "_RNvNt4demo8Cs123_foo",
            "an identifier that merely starts with `Cs` is not a disambiguator"
        );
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
}
