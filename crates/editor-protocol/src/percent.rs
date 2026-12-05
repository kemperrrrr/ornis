//! Percent-encoding of URI components, shared by the engine and the browser.
//!
//! The frontend and the backend both put workspace-relative paths into a
//! query string, so both need the same encoding rules: `+` is not a space
//! (the launcher's `encodeURIComponent` does not produce one) and an
//! invalid escape passes through instead of failing the request.

/// Percent-decodes one URI component (`%XX` escapes; `+` stays `+`).
///
/// Invalid escapes pass through unchanged: a malformed path must not take
/// the whole request down, it must simply not resolve.
///
/// The scan is byte-wise on purpose: the input comes straight from a
/// request target, so a `%` may be followed by a multi-byte character.
/// Slicing the string at the escape's byte offsets would then cut a UTF-8
/// character in half and panic — a malformed path must never take the
/// server down.
#[must_use]
pub fn decode_component(value: &str) -> String {
    const ESCAPE_LEN: usize = 3;
    const HEX_BASE: u32 = 16;
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_digit(bytes[index + 1]), hex_digit(bytes[index + 2]))
        {
            out.push((high * HEX_BASE + low) as u8);
            index += ESCAPE_LEN;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// One hexadecimal digit of an escape; `None` for any other byte.
fn hex_digit(byte: u8) -> Option<u32> {
    (byte as char).to_digit(16)
}

/// Percent-encodes one URI component in pure Rust.
///
/// The browser has `js_sys::encode_uri_component`, but the engine and the
/// host tests must build the same URL off-wasm, so the encoder lives here
/// next to its decoder.
#[must_use]
pub fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding_undoes_encoding() {
        for raw in ["assets", "assets/scenes", "a b", "секрет", "100%"] {
            let encoded = encode_component(raw);
            assert_eq!(decode_component(&encoded), raw, "raw: {raw}");
        }
    }

    #[test]
    fn invalid_escapes_pass_through() {
        assert_eq!(decode_component("100%"), "100%");
        assert_eq!(decode_component("%zz"), "%zz");
        assert_eq!(decode_component("%2"), "%2");
    }

    #[test]
    fn a_multi_byte_character_after_the_percent_sign_does_not_panic() {
        // The decoder used to slice the string at the escape's byte offsets:
        // a multi-byte character right after `%` was cut in half and the
        // panic killed the whole server (a malformed path must not).
        assert_eq!(decode_component("%€"), "%€");
        assert_eq!(decode_component("%🙂"), "%🙂");
        assert_eq!(decode_component("a%€b"), "a%€b");
        assert_eq!(decode_component("%ф"), "%ф");
        assert_eq!(decode_component("100%"), "100%");
    }

    #[test]
    fn an_escape_next_to_a_multi_byte_character_still_decodes() {
        // The byte-wise scan must not lose the escape that follows the
        // multi-byte character.
        assert_eq!(decode_component("%€%41"), "%€A");
        assert_eq!(decode_component("%41%€"), "A%€");
    }

    #[test]
    fn plus_is_not_a_space() {
        assert_eq!(decode_component("a+b"), "a+b");
    }

    #[test]
    fn encoding_keeps_unreserved_characters() {
        assert_eq!(encode_component("a-b_c.d~e"), "a-b_c.d~e");
        assert_eq!(encode_component("a/b"), "a%2Fb");
        assert_eq!(encode_component("a b"), "a%20b");
    }
}
