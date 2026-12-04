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
#[must_use]
pub fn decode_component(value: &str) -> String {
    const HEX_RADIX: u32 = 16;
    const ESCAPE_LEN: usize = 3;
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(byte) = u8::from_str_radix(&value[index + 1..index + ESCAPE_LEN], HEX_RADIX)
        {
            out.push(byte);
            index += ESCAPE_LEN;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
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
