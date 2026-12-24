//! CSS helpers shared by the components and the host page.
//!
//! The overlay targets the CSS subset Blitz implements, so a later move to
//! Dioxus Native keeps the look: flex layout (`display:flex`, `gap`,
//! `align-items`, `justify-content`), box properties (`padding`, `margin`,
//! `width`, `height`, `max-width`, `max-height`), `position`
//! (`relative`/`absolute`/`fixed`) with `top`/`right`/`bottom`/`left`,
//! borders with `border-radius` and `border-image`, `overflow`,
//! typography (`font-family`, `font-size`, `font-weight`, `line-height`,
//! `color`, `text-align`) and `background-color`. Browser-only effects
//! (backdrop filters, blend modes, animations) stay out.
//!
//! Everything here is plain data → string: no browser API, unit-testable.

use std::fmt::Write as _;

use crate::text::FontWeight;

/// Height of one log row in CSS pixels (scroll math).
pub const LOG_ROW_PX: u32 = 20;

/// One `src` of an `@font-face`: URL plus its CSS `format()` hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontSource {
    /// File URL relative to the page.
    pub url: String,
    /// CSS format name (`woff2`, `truetype`).
    pub format: String,
}

impl FontSource {
    /// A WOFF2 source.
    pub fn woff2(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            format: "woff2".into(),
        }
    }

    /// A TrueType source.
    pub fn ttf(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            format: "truetype".into(),
        }
    }
}

/// One `@font-face` declaration: a family loaded from files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontFace {
    /// Family name referenced by components.
    pub family: String,
    /// Weight this face covers.
    pub weight: FontWeight,
    /// Candidate files, in order.
    pub sources: Vec<FontSource>,
}

impl FontFace {
    /// A face for `family` with no sources yet.
    pub fn new(family: impl Into<String>) -> Self {
        Self {
            family: family.into(),
            weight: FontWeight::Regular,
            sources: Vec::new(),
        }
    }

    /// Builder: adds one source file.
    pub fn with_source(mut self, source: FontSource) -> Self {
        self.sources.push(source);
        self
    }

    /// The `@font-face` block, ready for a `<style>` element.
    ///
    /// Unsafe source URLs (such as `javascript:`, quotes or control
    /// characters) are dropped; family, URL and format strings are CSS-escaped.
    pub fn css(&self) -> String {
        let sources: Vec<String> = self
            .sources
            .iter()
            .filter(|source| is_safe_asset_url(&source.url))
            .map(|source| {
                format!(
                    "url(\"{}\") format(\"{}\")",
                    escape_css_string(&source.url),
                    escape_css_string(&source.format)
                )
            })
            .collect();
        if sources.is_empty() {
            return String::new();
        }
        format!(
            "@font-face {{ font-family: \"{}\"; font-weight: {}; src: {}; }}",
            escape_css_string(&self.family),
            self.weight.css_value(),
            sources.join(", ")
        )
    }
}

/// Whether `url` is a safe relative asset path or `http(s)://` URL.
///
/// Rejects empty strings, leading/trailing whitespace, control characters,
/// quotes, angle brackets, backslashes, protocol-relative `//` URLs and any
/// non-HTTP(S) scheme (such as `javascript:` or `data:`).
pub(crate) fn is_safe_asset_url(url: &str) -> bool {
    if url.is_empty() || url.trim() != url {
        return false;
    }
    if url
        .chars()
        .any(|ch| ch.is_control() || matches!(ch, '"' | '\'' | '<' | '>' | '\\'))
    {
        return false;
    }
    let scheme_end = url.find([':', '/', '?', '#']);
    if let Some(colon) = scheme_end
        && url.as_bytes()[colon] == b':'
    {
        let scheme = &url[..colon];
        let rest = &url[colon + 1..];
        return (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            && rest.starts_with("//");
    }
    !url.starts_with("//")
}

/// Escapes a string for safe inclusion inside CSS double quotes in a `<style>`
/// block.
fn escape_css_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\0' => out.push_str("\\fffd "),
            '<' => out.push_str("\\3c "),
            ch if ch.is_control() => {
                let _ = write!(out, "\\{:x} ", u32::from(ch));
            }
            ch => out.push(ch),
        }
    }
    out
}

/// 9-patch panel: one image whose corners keep their size while the edges
/// stretch, expressed through CSS `border-image`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NinePatch {
    /// Image URL served by the host page.
    pub image: &'static str,
    /// Slice width in image pixels (the corner size).
    pub slice: u32,
    /// Rendered border width in CSS pixels.
    pub width: u32,
}

impl NinePatch {
    /// The `border-width`/`style` declarations the image needs.
    pub fn border(&self) -> String {
        format!("border: {}px solid transparent;", self.width)
    }

    /// The `border-image` declaration: slice, fill the centre, stretch the
    /// edges.
    pub fn border_image(&self) -> String {
        format!(
            "border-image: url(\"{}\") {} fill / {}px stretch;",
            self.image, self.slice, self.width
        )
    }

    /// Both declarations, for an inline `style` attribute.
    pub fn css(&self) -> String {
        format!("{}{}", self.border(), self.border_image())
    }
}

/// Default HUD frame: the 9-patch panel drawn by `game.css`.
pub const HUD_PATCH: NinePatch = NinePatch {
    image: "/assets/ui/panel-9patch.svg",
    slice: 12,
    width: 12,
};

/// Where a HUD element docks inside the overlay.
///
/// The classes are pure CSS anchors (`position: absolute` plus edge
/// offsets), so the layout is independent of the game camera and survives
/// window resizes without any pixel math in Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// Top-left corner.
    TopLeft,
    /// Top-right corner.
    TopRight,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom-right corner.
    BottomRight,
    /// Centred in the overlay.
    Center,
}

impl Anchor {
    /// CSS class implementing the anchor.
    // qual:allow(dry, repeated_matches) reason: "one class per anchor is the mapping itself; a lookup table would be the same match with worse types"
    pub fn class(self) -> &'static str {
        match self {
            Self::TopLeft => "ui-anchor-top-left",
            Self::TopRight => "ui-anchor-top-right",
            Self::BottomLeft => "ui-anchor-bottom-left",
            Self::BottomRight => "ui-anchor-bottom-right",
            Self::Center => "ui-anchor-center",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_face_lists_sources_in_order() {
        let face = FontFace::new("Inter")
            .with_source(FontSource::woff2("Inter-Regular.woff2"))
            .with_source(FontSource::ttf("fonts/Inter-Regular.ttf"));
        assert_eq!(
            face.css(),
            "@font-face { font-family: \"Inter\"; font-weight: 400; \
             src: url(\"Inter-Regular.woff2\") format(\"woff2\"), \
             url(\"fonts/Inter-Regular.ttf\") format(\"truetype\"); }"
        );
    }

    #[test]
    fn nine_patch_slices_and_stretches() {
        let patch = HUD_PATCH;
        assert_eq!(
            patch.css(),
            "border: 12px solid transparent;\
             border-image: url(\"/assets/ui/panel-9patch.svg\") 12 fill / 12px stretch;"
        );
    }

    #[test]
    fn anchors_map_to_one_stable_class_each() {
        let classes = [
            Anchor::TopLeft.class(),
            Anchor::TopRight.class(),
            Anchor::BottomLeft.class(),
            Anchor::BottomRight.class(),
            Anchor::Center.class(),
        ];
        let mut unique = classes.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), classes.len(), "one class per anchor");
        assert_eq!(Anchor::Center.class(), "ui-anchor-center");
    }

    #[test]
    fn font_face_escapes_css_strings_and_rejects_unsafe_urls() {
        let face = FontFace::new("Inter\"; }</style><script>\n\r\0\\")
            .with_source(FontSource::woff2("javascript:alert(1)"))
            .with_source(FontSource::woff2("JAVASCRIPT:alert(1)"))
            .with_source(FontSource::woff2("data:text/html,<script>"))
            .with_source(FontSource::woff2("bad\";url(x)"))
            .with_source(FontSource::woff2("bad\nline.woff2"))
            .with_source(FontSource {
                url: "/fonts/Inter.woff2".into(),
                format: "woff2\"</style>".into(),
            });
        let css = face.css();
        assert!(!css.contains("javascript:"), "js scheme dropped: {css}");
        assert!(!css.contains("data:"), "data scheme dropped: {css}");
        assert!(!css.contains("</style>"), "tag breakout escaped: {css}");
        assert!(!css.contains('\n'), "newline escaped: {css}");
        assert!(!css.contains('\r'), "cr escaped: {css}");
        assert!(!css.contains('\0'), "nul escaped: {css}");
        assert!(
            css.contains("/fonts/Inter.woff2"),
            "valid source kept: {css}"
        );
        assert!(css.contains("\\3c /style>"), "angle bracket escaped: {css}");

        let only_bad = FontFace::new("Inter").with_source(FontSource::woff2("javascript:alert(1)"));
        assert!(
            only_bad.css().is_empty(),
            "face with no safe sources emits nothing"
        );
    }
}
