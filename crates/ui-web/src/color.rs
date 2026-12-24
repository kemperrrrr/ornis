//! RGBA colour for game UI text and widgets.
//!
//! Colours are sRGB bytes with an alpha channel. They serialize over the
//! engine ↔ UI wire as a four-byte array (`[r, g, b, a]`) and render to CSS
//! as `#rrggbb` when opaque or `rgba(r, g, b, a)` otherwise.

use std::fmt;

/// Fully opaque alpha.
const OPAQUE: u8 = u8::MAX;
/// Largest channel value, for alpha normalization.
const CHANNEL_MAX: f32 = u8::MAX as f32;
/// Bit offset of the red channel in a packed `0xRRGGBB` literal.
const RED_SHIFT: u32 = 16;
/// Bit offset of the green channel in a packed `0xRRGGBB` literal.
const GREEN_SHIFT: u32 = 8;

/// sRGB colour with an alpha channel, rendered as a CSS colour.
///
/// ```
/// use ornis_ui_web::Rgba;
/// assert_eq!(Rgba::hex(0xFF_80_00).to_string(), "#ff8000");
/// assert_eq!(
///     Rgba::hex(0xFF_80_00).with_alpha(128).to_string(),
///     "rgba(255, 128, 0, 0.50)"
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(from = "[u8; 4]", into = "[u8; 4]")]
pub struct Rgba {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel (`255` is opaque).
    pub a: u8,
}

impl Rgba {
    /// Opaque white.
    pub const WHITE: Self = Self::hex(0xFF_FF_FF);
    /// Opaque black.
    pub const BLACK: Self = Self::hex(0);
    /// Fully transparent.
    pub const TRANSPARENT: Self = Self::hex(0).with_alpha(0);

    /// Builds a colour from its four channels.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Opaque colour from a packed `0xRRGGBB` literal.
    pub const fn hex(rgb: u32) -> Self {
        Self {
            r: (rgb >> RED_SHIFT) as u8,
            g: (rgb >> GREEN_SHIFT) as u8,
            b: rgb as u8,
            a: OPAQUE,
        }
    }

    /// Same colour with another alpha.
    pub const fn with_alpha(mut self, a: u8) -> Self {
        self.a = a;
        self
    }
}

// qual:allow(dry, boilerplate) reason: "serde `from`/`into` on Rgba needs the array conversions; a manual Serialize impl would be more code than the derive"
impl From<[u8; 4]> for Rgba {
    fn from([r, g, b, a]: [u8; 4]) -> Self {
        Self::new(r, g, b, a)
    }
}

impl From<Rgba> for [u8; 4] {
    fn from(color: Rgba) -> Self {
        [color.r, color.g, color.b, color.a]
    }
}

impl fmt::Display for Rgba {
    /// CSS colour: `#rrggbb` when opaque, `rgba(…, 0.50)` otherwise.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.a == OPAQUE {
            write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            let alpha = f32::from(self.a) / CHANNEL_MAX;
            write!(f, "rgba({}, {}, {}, {alpha:.2})", self.r, self.g, self.b)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_literals_split_into_channels() {
        assert_eq!(Rgba::hex(0x12_34_56), Rgba::new(0x12, 0x34, 0x56, 255));
        assert_eq!(Rgba::WHITE, Rgba::new(255, 255, 255, 255));
        assert_eq!(Rgba::BLACK, Rgba::new(0, 0, 0, 255));
    }

    #[test]
    fn css_is_hex_when_opaque_and_rgba_otherwise() {
        assert_eq!(Rgba::hex(0x00_FF_00).to_string(), "#00ff00");
        assert_eq!(
            Rgba::WHITE.with_alpha(0).to_string(),
            "rgba(255, 255, 255, 0.00)"
        );
        assert_eq!(Rgba::hex(0x10_20_30).with_alpha(255).to_string(), "#102030");
    }

    #[test]
    fn wire_shape_is_four_bytes() {
        let color = Rgba::new(1, 2, 3, 4);
        let json = serde_json::to_string(&color).expect("colour serializes");
        assert_eq!(json, "[1,2,3,4]");
        let back: Rgba = serde_json::from_str(&json).expect("colour parses");
        assert_eq!(back, color);
    }
}
