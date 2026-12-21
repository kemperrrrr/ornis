//! WGSL text rewrites that make Naga's output acceptable to Tint.
//!
//! Naga and Tint (Chrome's WGSL compiler) disagree on a few literal forms.
//! Naga prints a module that its own front end accepts; Tint rejects some of
//! those literals before rounding them, which fails the whole module in the
//! browser even though the native renderer (wgpu/Naga) is fine. The rewrites
//! here preserve the value each literal denotes.

/// Rewrites integer-form `f32` literals that Tint rejects.
///
/// Naga prints an `f32` literal as its shortest decimal form, which for
/// `f32::MAX` is the 39-digit integer `340282350000000000000000000000000000000f`.
/// WGSL accepts an integer literal as `f32` only when it is exactly
/// representable; that one is not, so Tint rejects the module while naga
/// rounds it to `f32::MAX`. The literal is rewritten as the shortest
/// round-trip decimal of the `f32` it denotes, which naga parses to the same
/// value and Tint accepts (see [`TINT_SAFE_F32_MAX`] for the one value where
/// those two forms differ).
pub(crate) fn tint_safe_float_literals(wgsl: &str) -> String {
    let mut out = String::with_capacity(wgsl.len());
    let mut token = String::new();
    for character in wgsl.chars() {
        let word = character.is_ascii_alphanumeric() || character == '_' || character == '.';
        if word {
            token.push(character);
        } else {
            flush_token(&mut token, &mut out);
            out.push(character);
        }
    }
    flush_token(&mut token, &mut out);
    out
}

/// Appends the fixed `token` to `out` and clears it.
fn flush_token(token: &mut String, out: &mut String) {
    out.push_str(&fixed_literal(token));
    token.clear();
}

/// `f32::MAX` as a decimal Tint accepts.
///
/// Tint compares a float literal against `f32::MAX` before rounding and
/// rejects anything larger; `f32::MAX`'s shortest round-trip form
/// (`3.4028235e38`) is larger. This one is smaller and still rounds back to
/// `f32::MAX` under round-to-nearest.
const TINT_SAFE_F32_MAX: &str = "3.4028234e38";

/// `token` unchanged, or the round-trip form of an integer `f32` literal.
fn fixed_literal(token: &str) -> String {
    let Some(digits) = token.strip_suffix('f') else {
        return token.to_string();
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return token.to_string();
    }
    let Ok(value) = digits.parse::<f64>() else {
        return token.to_string();
    };
    let rounded = value as f32;
    if !rounded.is_finite() || f64::from(rounded) == value {
        return token.to_string();
    }
    if rounded == f32::MAX {
        return format!("{TINT_SAFE_F32_MAX}f");
    }
    format!("{rounded:?}f")
}

#[cfg(test)]
mod tests {
    use super::tint_safe_float_literals;

    #[test]
    fn integer_float_literals_become_tint_safe() {
        // Naga's form of `f32::MAX`: the integer is not exactly representable,
        // so Tint rejects it while naga rounds.
        assert_eq!(
            tint_safe_float_literals("bounds = 340282350000000000000000000000000000000f;"),
            "bounds = 3.4028234e38f;"
        );
        // Exactly representable literals and non-literals stay byte-identical.
        for text in [
            "x = 1f;",
            "y = 1.5f;",
            "z = -2.0e3f;",
            "id = 1234u;",
            "hex = 0x7f;",
            "var _e12f: f32;",
            "name_42 = other_7f;",
        ] {
            assert_eq!(tint_safe_float_literals(text), text);
        }
        // The rewrite is only correct if a round-to-nearest parser gives the
        // maximum back.
        assert_eq!("3.4028234e38".parse::<f32>(), Ok(f32::MAX));
    }
}
