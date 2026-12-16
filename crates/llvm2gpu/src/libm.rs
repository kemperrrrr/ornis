//! Recognition of the libm/C `f32` math calls the translator replaces.
//!
//! `libm::sinf` and friends are portable software implementations: they
//! evaluate in `f64` or walk integer tables, neither of which WGSL has. A
//! shader does not need that body at all — the GPU executes the operation as a
//! builtin — so the lowerer emits the builtin and the closure never lowers (or
//! even has to link) the software implementation.
//!
//! `sincosf` is deliberately absent: its `{ float, float }` result is an
//! aggregate return. Aggregates landed with issue #292, but `sincosf` is not
//! lowered to the `sin`/`cos` pair yet, so the call is rejected rather than
//! folded into one of the two results.
//!
//! # Replacement contract
//!
//! This is a domain contract, not bit-for-bit parity with libm. It is written
//! and tested against C/libm, and every divergence below is deliberate.
//!
//! ## The model assumed
//!
//! The replacement contract **assumes finite math**: the shader's arithmetic is
//! taken to produce finite `f32` values, and the translator does not try to
//! reproduce libm's `NaN`/`±inf` results in general. The concrete consequences:
//!
//! * where libm returns `NaN` or `±inf` for an input outside a function's
//!   domain, WGSL leaves the builtin's result undefined — the implementation is
//!   free to return any value, including one the C library would not;
//! * `NaN` payloads and signs are not preserved; a `NaN` the lowering itself
//!   produces ([`CANONICAL_NAN_BITS`]) is the canonical quiet one, not the
//!   operand's;
//! * signed zero is preserved only where the lowering is written from bit
//!   patterns (`fmodf`, `copysignf`) and follows the backend elsewhere.
//!
//! Exception: `fmodf` is implemented from bit patterns rather than delegated to
//! a backend builtin (WGSL has none), so it *does* follow C for `-0`, `±inf` and
//! a large quotient — those cases are part of its contract, not a divergence.
//!
//! ## Per function
//!
//! * `powf` with a negative base and a runtime integer exponent is lowered to
//!   `sign * pow(abs(x), y)`, with the sign taken from the exponent's parity.
//!   A runtime non-integer exponent on a negative base becomes the canonical
//!   `NaN`, and `0` raised to a negative power becomes `+inf`, matching C.
//!   A constant integer exponent on a base that may be negative keeps the
//!   builtin for the magnitude and flips the sign with one `select`
//!   (`select(pow(abs(x), c), -pow(abs(x), c), x < 0)` for odd `c`), so
//!   `powf(-2.0, 3.0)` is `-8`. A constant non-integer exponent on such a base
//!   is still plain `pow`: C returns `NaN` there and WGSL's domain is undefined.
//!   A constant integer exponent on a zero base with negative exponent
//!   (`pow(abs(0), -c)`) emits plain `pow`, which is undefined in WGSL;
//!   the runtime path correctly returns `+inf` matching C.
//! * `atan2f` is WGSL's `atan2` with one explicit case: at the origin
//!   (`atan2f(±0, ±0)`) C returns `±0` for `x = +0` and `±π` for `x = -0`, with
//!   the sign of the zero in `y`, while WGSL does not bound the result. The
//!   lowering does not reconstruct that quadrant from the sign bits: the
//!   argument is finite math, so an exactly-zero numerator and denominator is
//!   not expected to carry meaning. `atan2f(0, 0)` is therefore **unsupported**
//!   rather than mapped to a value C does not promise.
//! * `fmodf` is computed from bit patterns and follows C exactly for every
//!   input: the sign of `x` (including `fmodf(-0, y) = -0` for `y != 0`), a
//!   large quotient (`fmodf(1e8, 3) = 1`, not `0`), `fmodf(x, ±inf) = x` for
//!   finite `x`, and `NaN` for `fmodf(±inf, y)` and `fmodf(x, 0)`. See
//!   [`crate::lower::fmod::Lowerer::fmod_call`].
//! * `logf` is only defined for `x > 0`, `sqrtf` only for `x >= 0`. Outside
//!   those domains libm returns `NaN` or `-inf`, while WGSL leaves the
//!   builtin's result undefined; a shader must not rely on a particular value.
//! * `sin`/`cos` are guaranteed on `[-π, π]`; outside it the backend chooses
//!   the range reduction. `tan`, `exp` and `pow` are not ~1 ulp accurate.
//!   Parity tests therefore compare with a relative tolerance that is derived
//!   from those guarantees, not asserted per operation — see
//!   `crates/llvm2gpu/tests/llvm_e2e.rs`.
//!
//! See `docs/rendering/rust-to-wgsl-architecture.md` for the same contract in
//! the shader pipeline documentation.

use crate::symbol;

/// The canonical quiet `NaN` the lowering produces where C returns one.
pub(crate) const CANONICAL_NAN_BITS: u32 = 0x7fc0_0000;

/// The `+inf` C returns for `0` raised to a negative power.
pub(crate) const POSITIVE_INFINITY_BITS: u32 = 0x7f80_0000;

/// What the emitted `fmodf` computes, as a host-side reference.
///
/// The shader's `fmodf` is written from bit patterns, so the same arithmetic
/// runs here on the CPU: the parity gate compares the GPU result against this
/// and against C, and a test that only compared with C would not tell which of
/// the two the WGSL implements. Implements the musl integer reduction algorithm
/// with the same guard against infinite iterations for edge cases (`invalid || |x| < |y|`);
/// the integration test asserts the results agree on corner cases.
#[must_use]
pub fn fmod_reference(x: f32, y: f32) -> f32 {
    const SIGN: u32 = 1 << 31;
    const INFINITY: u32 = 0x7f80_0000;
    const IMPLICIT: u32 = 0x0080_0000;
    /// Bits folded in per loop iteration; seven keeps `r << k` in the word.
    const STEP_BITS: u32 = 7;
    /// Width of the `f32` exponent field: the shift that moves it into the sign.
    const EXPONENT_SHIFT: u32 = 23;

    let x_bits = x.to_bits();
    let y_bits = y.to_bits();
    let x_sign = x_bits & SIGN;
    let x_abs = x_bits & !SIGN;
    let y_abs = y_bits & !SIGN;
    // The cases C answers with NaN.
    let y_nan = y_abs > INFINITY;
    if x_abs >= INFINITY || y_nan || y_abs == 0 {
        return f32::from_bits(CANONICAL_NAN_BITS);
    }
    // `|y|` infinite, or `|x| < |y|`: `x` itself.
    if y_abs == INFINITY || x_abs < y_abs {
        return x;
    }
    // Significands: a normal number stores its leading one implicitly.
    let x_exp = x_abs & INFINITY;
    let y_exp = y_abs & INFINITY;
    let x_normal = x_exp >= IMPLICIT;
    let y_normal = y_exp >= IMPLICIT;
    let x_mantissa = if x_normal {
        (x_abs & !INFINITY) | IMPLICIT
    } else {
        x_abs
    };
    let y_mantissa = if y_normal {
        (y_abs & !INFINITY) | IMPLICIT
    } else {
        y_abs
    };
    let exponent_of = |exp: u32, normal: bool| (exp >> EXPONENT_SHIFT) - u32::from(normal);
    let x_shift = exponent_of(x_exp, x_normal);
    let y_shift = exponent_of(y_exp, y_normal);
    let mut shift = x_shift - y_shift;
    let mut remainder = x_mantissa % y_mantissa;
    while shift != 0 {
        let step = shift.min(STEP_BITS);
        remainder = (remainder << step) % y_mantissa;
        shift -= step;
    }
    // `2^y_shift`, as a literal while the exponent field can hold it.
    let scale_bits = if y_shift < EXPONENT_SHIFT {
        1u32 << y_shift
    } else {
        (y_shift - (EXPONENT_SHIFT - 1)) << EXPONENT_SHIFT
    };
    let magnitude = (remainder as f32) * f32::from_bits(scale_bits);
    f32::from_bits(magnitude.to_bits() | x_sign)
}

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
    /// `fmodf`, computed from bit patterns.
    Fmod,
    /// `floorf`.
    Floor,
}

/// Who defines the symbol a call names.
///
/// A bare `powf` is the C spelling *and* the spelling of a dependency's own
/// `#[no_mangle] fn powf`. Nothing in the name tells them apart, so the module
/// has to: a definition wins over the builtin, and only an import is libm's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    /// The module under translation defines this exact symbol.
    Defined,
    /// The symbol is declared and never defined here: a foreign body.
    Imported,
}

/// The builtin `call` replaces for a callee that `owner` describes.
///
/// A mangled symbol must name the `libm` crate at its crate root, so a kernel
/// helper that merely ends in `sinf` — or whose module is called `libm` — is not
/// replaced. An unmangled name is the C spelling used by hand-written IR and by
/// the C library itself; it is only libm's when this module does not define it.
pub(crate) fn replacement(callee: &str, owner: Owner) -> Option<MathCall> {
    let name = if symbol::is_mangled(callee) {
        if !symbol::names_crate(callee, "libm") {
            return None;
        }
        last_identifier(callee)?
    } else {
        if owner == Owner::Defined {
            return None;
        }
        callee
    };
    call_of(name)
}

/// The builtin a libm function name maps to, or `None` for anything else.
fn call_of(name: &str) -> Option<MathCall> {
    match name {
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
        // TODO: `sincosf` returns a `{ float, float }` pair; lower it to
        // `sin` and `cos` on top of the aggregate support from #292.
        _ => None,
    }
}

/// The last identifier of a mangled Rust symbol.
///
/// v0 and legacy both spell an identifier as `<length><name>`, so the tail is
/// the name itself; the legacy scheme adds a trailing `17h…` hash after it,
/// which [`legacy_function`] skips.
fn last_identifier(callee: &str) -> Option<&str> {
    if callee.starts_with("_ZN") {
        return legacy_function(callee);
    }
    if !callee.starts_with("_R") {
        return None;
    }
    let bytes = callee.as_bytes();
    // Past the `_R` scheme prefix: the scheme tag (`N`, `C`, `X`, …) is a bare
    // letter, not a length-prefixed production, so the scan steps over
    // anything that is neither a production nor a disambiguator.
    let mut at = 2;
    let mut last = None;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() {
            let Some((name, end)) = symbol::production(&callee[at..]) else {
                at += 1;
                continue;
            };
            last = Some(name);
            at += end;
            continue;
        }
        if let Some(end) = symbol::v0_disambiguator_end(bytes, at)
            .or_else(|| symbol::normalized_disambiguator_end(bytes, at))
        {
            at = end;
            continue;
        }
        at += 1;
    }
    last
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
    use super::{MathCall, Owner, replacement};

    const V0_SIN: &str = "_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf";
    const V0_FLOOR: &str = "_RNvNtNtCsgbZAWc0afCF_4libm4math5floor6floorf";
    const LEGACY_SIN: &str = "_ZN4libm4math4sinf4sinf17h0123456789abcdefE";
    const LEGACY_FLOOR: &str = "_ZN4libm4math5floor6floorf17hfedcba9876543210E";

    fn imported(name: &str) -> Option<MathCall> {
        replacement(name, Owner::Imported)
    }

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
            assert_eq!(imported(name), Some(expected), "{name}");
        }
    }

    #[test]
    fn sincosf_and_unrelated_names_are_not_replaced() {
        // #292 owns the pair return; matching `llvm.sin` by prefix used to
        // swallow `llvm.sincos`, which this must never do.
        assert_eq!(imported("_RNvNtNtCs1_4libm4math7sincosf7sincosf"), None);
        assert_eq!(imported("sincosf"), None);
        assert_eq!(imported("sinf_helper"), None);
        assert_eq!(imported("my_sinf"), None);
        assert_eq!(imported("_RNvCs1_7mycrate4sinf"), None);
        assert_eq!(imported("_RNvCs1_7mycrate5floor"), None);
        assert_eq!(imported("llvm.sin.f32"), None);
        assert_eq!(imported("llvm.sincos.f32"), None);
        // Intrinsics `llvm.fmod.f32` and `llvm.frem.f32` do not exist. LLVM `frem`
        // is the f32 remainder instruction, not an intrinsic. The instruction is unsupported.
        assert_eq!(imported("llvm.fmod.f32"), None);
        assert_eq!(imported("llvm.frem.f32"), None);
    }

    /// A module of the kernel's own called `libm` is not the `libm` crate.
    ///
    /// Only the crate root decides, so `mycrate::libm::sinf` keeps its own
    /// body instead of being replaced by `sin`.
    #[test]
    fn a_module_named_libm_is_not_the_libm_crate() {
        assert_eq!(imported("_RNvNtNtCs1_7mycrate4libm4sinf4sinf"), None);
        assert_eq!(imported("_ZN7mycrate4libm4sinfE"), None);
        // ... while the crate root itself is still matched, at any depth.
        assert_eq!(
            imported("_RNvNtNtNtCs1_4libm4math4arch4sinf4sinf"),
            Some(MathCall::Sin)
        );
        // A crate whose name merely ends in the text is another crate.
        assert_eq!(imported("_RNvNtCs1_9mylibm4sinf4sinf"), None);
    }

    /// A bare `powf` the module itself defines is that function's body.
    #[test]
    fn a_defined_bare_name_is_not_the_c_library() {
        assert_eq!(imported("powf"), Some(MathCall::Pow));
        assert_eq!(replacement("powf", Owner::Defined), None);
        // A mangled libm symbol is replaced even when the closure linked its
        // body: the body computes in `f64` and cannot be lowered anyway.
        assert_eq!(replacement(V0_SIN, Owner::Defined), Some(MathCall::Sin));
    }

    /// Normalisation is idempotent, so a already-stable symbol still resolves.
    #[test]
    fn a_normalized_symbol_names_the_same_crate() {
        assert_eq!(
            imported("_RNvNtNtCs_4libm4math4sinf4sinf"),
            Some(MathCall::Sin)
        );
    }

    /// Every `fmodf` case the contract names agrees with C, bit for bit.
    ///
    /// The reference is compared with the host's `f32` remainder, which is C's
    /// `fmodf`, so this pins the algorithm the shader runs: the previous
    /// `x - y * trunc(x / y)` spelling failed the large-quotient and `±inf`
    /// rows and lost the sign of `fmodf(-0, y)`.
    #[test]
    fn fmod_matches_c_on_every_documented_case() {
        let cases: &[(f32, f32, f32)] = &[
            // A quotient past 2^24: the rounded quotient used to return 0.
            (1e8, 3.0, 1.0),
            (1e8, 7.0, 2.0),
            (-1e8, 3.0, -1.0),
            (1e7, 3.0, 1.0),
            // The sign of a zero result follows the dividend.
            (-0.0, 3.0, -0.0),
            (0.0, -3.0, 0.0),
            (-6.0, 3.0, -0.0),
            (6.0, 3.0, 0.0),
            // An infinite divisor leaves a finite dividend alone.
            (1.0, f32::INFINITY, 1.0),
            (1.0, f32::NEG_INFINITY, 1.0),
            (-2.5, f32::INFINITY, -2.5),
            // The NaN cases.
            (f32::INFINITY, 3.0, f32::NAN),
            (f32::NEG_INFINITY, 3.0, f32::NAN),
            (3.0, 0.0, f32::NAN),
            (0.0, 0.0, f32::NAN),
            (-0.0, 0.0, f32::NAN),
            (3.0, f32::NAN, f32::NAN),
            (f32::NAN, 3.0, f32::NAN),
            // Ordinary remainders, and `|x| < |y|`.
            (5.5, 2.0, 1.5),
            (-5.5, 2.0, -1.5),
            (1.0, 3.0, 1.0),
            (0.5, 0.25, 0.0),
            // Subnormal divisor and dividend.
            (f32::MAX, f32::MIN_POSITIVE, 0.0),
            (1e-38, 1e-45, 0.0),
        ];
        for &(x, y, expected) in cases {
            let got = super::fmod_reference(x, y);
            let want = x % y;
            assert!(
                if expected.is_nan() {
                    got.is_nan() && want.is_nan()
                } else {
                    got.to_bits() == want.to_bits() && got.to_bits() == expected.to_bits()
                },
                "fmodf({x:e}, {y:e}): reference {got:e} ({:#010x}), C {want:e} ({:#010x}), \
                 contract {expected:e}",
                got.to_bits(),
                want.to_bits()
            );
        }
    }

    /// The reference agrees with C on a wide sweep of bit patterns.
    ///
    /// A deterministic `xorshift` walk over both operands hits subnormals,
    /// infinities and NaNs as well as ordinary values; any disagreement means
    /// the shader's `fmodf` diverges from C somewhere.
    #[test]
    fn the_fmod_reference_agrees_with_c_on_random_bit_patterns() {
        let mut state: u32 = 0x1234_5678;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };
        for _ in 0..20_000 {
            let x = f32::from_bits(next());
            let y = f32::from_bits(next());
            let got = super::fmod_reference(x, y);
            let want = x % y;
            assert!(
                if want.is_nan() {
                    got.is_nan()
                } else {
                    got.to_bits() == want.to_bits()
                },
                "fmodf({x:e} [{:#010x}], {y:e} [{:#010x}]): got {got:e} [{:#010x}], \
                 C {want:e} [{:#010x}]",
                x.to_bits(),
                y.to_bits(),
                got.to_bits(),
                want.to_bits()
            );
        }
    }
}
