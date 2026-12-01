//! Recognition of the libm/C `f32` math calls the translator replaces.
//!
//! `libm::sinf` and friends are portable software implementations: they
//! evaluate in `f64` or walk integer tables, neither of which WGSL has. A
//! shader does not need that body at all — the GPU executes the operation as a
//! builtin — so the lowerer emits the builtin and the closure never lowers (or
//! even has to link) the software implementation.
//!
//! `sincosf` is deliberately absent: its `{ float, float }` result is the
//! aggregate return of issue #292, and until that lands the call is rejected
//! rather than folded into one of the two results.
//!
//! # Replacement contract
//!
//! This is a domain contract, not bit-for-bit parity with libm:
//!
//! * `powf` with a negative base and a runtime integer exponent is lowered to
//!   `sign * pow(abs(x), y)`, with the sign taken from the exponent's parity.
//!   A runtime non-integer exponent on a negative base becomes `NaN`, and `0`
//!   raised to a negative power becomes `+inf`, matching C; signed zero and
//!   NaN payloads are not preserved. The branch is not emitted for a constant
//!   exponent (`2.0` becomes `x * x`, every other constant is plain `pow`) or
//!   for a base the lowerer can prove non-negative (`abs`, `sqrt`, `exp`,
//!   `max(x, 0)`), so a constant power of a negative base stays in WGSL's
//!   undefined domain.
//! * `logf` is only defined for `x > 0`, `sqrtf` only for `x >= 0`. Outside
//!   those domains libm returns `NaN` or `-inf`, while WGSL leaves the
//!   builtin's result undefined; a shader must not rely on a particular value.
//! * `sin`/`cos` are guaranteed on `[-π, π]`; outside it the backend chooses
//!   the range reduction. `tan`, `exp` and `pow` are not ~1 ulp accurate.
//!   Parity tests therefore compare at `1e-4` relative and keep their inputs
//!   where both implementations are defined.
//!
//! See `docs/rendering/rust-to-wgsl-architecture.md` for the same contract in
//! the shader pipeline documentation.

use crate::symbol;

/// A libm math call with a WGSL builtin counterpart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MathCall {
    /// `sinf`.
    Sin,
    /// `cosf`.
    Cos,
    /// `tanf`.
    Tan,
    /// `expf`.
    Exp,
    /// `logf` (natural logarithm).
    Log,
    /// `sqrtf`.
    Sqrt,
    /// `powf`.
    Pow,
    /// `atan2f`.
    Atan2,
    /// `fmodf`, spelled `x - y * trunc(x / y)`.
    Fmod,
    /// `floorf`.
    Floor,
}

/// The builtin `callee` names, or `None` for an ordinary function.
///
/// Bare names are accepted for hand-written IR (the same spelling the C
/// library uses); a mangled Rust symbol must name the `libm` crate, so a
/// kernel helper that merely ends in `sinf` is not replaced.
pub(crate) fn callee(callee: &str) -> Option<MathCall> {
    match library_name(callee)? {
        "sinf" => Some(MathCall::Sin),
        "cosf" => Some(MathCall::Cos),
        "tanf" => Some(MathCall::Tan),
        "expf" => Some(MathCall::Exp),
        "logf" => Some(MathCall::Log),
        "sqrtf" => Some(MathCall::Sqrt),
        "powf" => Some(MathCall::Pow),
        "atan2f" => Some(MathCall::Atan2),
        "fmodf" => Some(MathCall::Fmod),
        "floorf" => Some(MathCall::Floor),
        // TODO(#292): `sincosf` returns a `{ float, float }` pair; lower it
        // to `sin` and `cos` once aggregate returns land.
        _ => None,
    }
}

/// The function name `callee` carries, when it is a libm call.
///
/// An unmangled name is the hand-written-IR spelling. A mangled one is a real
/// `libm` symbol: v0 (`_RNv…4libm…4sinf4sinf`) ends in the identifier, while
/// legacy (`_ZN4libm…5sinf17h…E`) ends in the hash, which has to be skipped.
fn library_name(callee: &str) -> Option<&str> {
    if !symbol::is_mangled(callee) {
        return Some(callee);
    }
    if !symbol::names_crate(callee, "libm") {
        return None;
    }
    if callee.starts_with("_ZN") {
        legacy_function(callee)
    } else {
        Some(symbol::imported(callee))
    }
}

/// Whether `callee` is LLVM's C-`fmod` remainder intrinsic.
///
/// `llvm.frem` and `llvm.fmod` both follow the sign of the dividend, which is
/// the C `fmodf` contract; neither is a naga [`naga::MathFunction`].
pub(crate) fn fmod_intrinsic(callee: &str) -> bool {
    let name = symbol::imported(callee);
    name == "llvm.fmod.f32" || name == "llvm.frem.f32"
}

/// Last identifier of a legacy `_ZN` symbol, skipping its trailing hash.
fn legacy_function(symbol: &str) -> Option<&str> {
    let inner = symbol.strip_prefix("_ZN")?.strip_suffix('E')?;
    let mut rest = inner;
    let mut previous = None;
    let mut last = None;
    while !rest.is_empty() {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        let length: usize = rest.get(..digits)?.parse().ok()?;
        let end = digits.checked_add(length)?;
        let name = rest.get(digits..end)?;
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            return None;
        }
        previous = last;
        last = Some(name);
        rest = &rest[end..];
    }
    let last = last?;
    if is_legacy_hash(last) {
        previous
    } else {
        Some(last)
    }
}

/// Length of the trailing `h<16 hex digits>` of a legacy symbol.
const LEGACY_HASH_LEN: usize = 17;

/// Whether `name` is the trailing `h<16 hex digits>` of a legacy symbol.
fn is_legacy_hash(name: &str) -> bool {
    name.len() == LEGACY_HASH_LEN
        && name.starts_with('h')
        && name[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::{MathCall, callee};

    const V0_SIN: &str = "_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf";
    const V0_FLOOR: &str = "_RNvNtNtCsgbZAWc0afCF_4libm4math5floor6floorf";
    const LEGACY_SIN: &str = "_ZN4libm4math4sinf4sinf17h0123456789abcdefE";
    const LEGACY_FLOOR: &str = "_ZN4libm4math5floor6floorf17hfedcba9876543210E";

    #[test]
    fn bare_and_mangled_libm_names_map_to_the_same_builtin() {
        for (name, expected) in [
            ("sinf", MathCall::Sin),
            (V0_SIN, MathCall::Sin),
            (LEGACY_SIN, MathCall::Sin),
            ("floorf", MathCall::Floor),
            (V0_FLOOR, MathCall::Floor),
            (LEGACY_FLOOR, MathCall::Floor),
            ("cosf", MathCall::Cos),
            ("tanf", MathCall::Tan),
            ("expf", MathCall::Exp),
            ("logf", MathCall::Log),
            ("sqrtf", MathCall::Sqrt),
            ("powf", MathCall::Pow),
            ("atan2f", MathCall::Atan2),
            ("fmodf", MathCall::Fmod),
        ] {
            assert_eq!(callee(name), Some(expected), "{name}");
        }
    }

    #[test]
    fn the_llvm_fmod_intrinsics_are_recognised_but_not_other_names() {
        assert!(super::fmod_intrinsic("llvm.fmod.f32"));
        assert!(super::fmod_intrinsic("llvm.frem.f32"));
        assert!(!super::fmod_intrinsic("llvm.fmod.f64"));
        assert!(!super::fmod_intrinsic("fmodf"));
    }

    #[test]
    fn sincosf_and_unrelated_names_are_not_replaced() {
        // #292 owns the pair return; matching `llvm.sin` by prefix used to
        // swallow `llvm.sincos`, which this must never do.
        assert_eq!(callee("_RNvNtNtCs1_4libm4math7sincosf7sincosf"), None);
        assert_eq!(callee("sincosf"), None);
        assert_eq!(callee("sinf_helper"), None);
        assert_eq!(callee("my_sinf"), None);
        assert_eq!(callee("_RNvCs1_7mycrate4sinf"), None);
        assert_eq!(callee("_RNvCs1_7mycrate5floor"), None);
        assert_eq!(callee("llvm.sin.f32"), None);
        assert_eq!(callee("llvm.sincos.f32"), None);
    }
}
