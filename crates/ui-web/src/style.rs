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
    pub fn css(&self) -> String {
        let sources: Vec<String> = self
            .sources
            .iter()
            .map(|source| format!("url(\"{}\") format(\"{}\")", source.url, source.format))
            .collect();
        format!(
            "@font-face {{ font-family: \"{}\"; font-weight: {}; src: {}; }}",
            self.family,
            self.weight.css_value(),
            sources.join(", ")
        )
    }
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
}
