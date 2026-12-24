//! Styled text runs: spans with colour and font attributes, highlighting
//! and character-budget wrapping that preserves every fragment's style.
//!
//! A [`RichLine`] is a sequence of [`TextSpan`]s. The browser wraps
//! proportional text with CSS; [`RichLine::wrap`] is the deterministic
//! counterpart for fixed-width HUD lines (the event log) and for the
//! golden-frame test. Both paths consume the same spans, so a highlighted
//! fragment keeps its colour whichever one breaks the line. Counting is by
//! `char`, never by byte: Cyrillic and other non-ASCII text wrap correctly.

use std::fmt::Write as _;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::color::Rgba;

/// Default paragraph font size in CSS pixels.
pub const DEFAULT_FONT_PX: u16 = 14;
/// Smallest font size that still renders a glyph.
const MIN_FONT_PX: u16 = 1;
/// CSS weight of a regular run.
const WEIGHT_REGULAR: &str = "400";
/// CSS weight of a bold run.
const WEIGHT_BOLD: &str = "700";

/// Font size in CSS pixels; zero is clamped to one pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FontSize(#[serde(deserialize_with = "deserialize_font_size")] u16);

impl FontSize {
    /// Constructs a size, clamping `0` to the smallest visible size.
    pub fn px(px: u16) -> Self {
        Self(px.max(MIN_FONT_PX))
    }

    /// The size in pixels.
    pub fn get(self) -> u16 {
        self.0
    }
}

fn deserialize_font_size<'de, D>(deserializer: D) -> Result<u16, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(u16::deserialize(deserializer)?.max(MIN_FONT_PX))
}

impl Default for FontSize {
    fn default() -> Self {
        Self::px(DEFAULT_FONT_PX)
    }
}

/// CSS font weight of a text run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FontWeight {
    /// Body weight (`400`).
    #[default]
    Regular,
    /// Emphasized weight (`700`).
    Bold,
}

impl FontWeight {
    /// The numeric CSS weight.
    pub fn css_value(self) -> &'static str {
        match self {
            Self::Regular => WEIGHT_REGULAR,
            Self::Bold => WEIGHT_BOLD,
        }
    }
}

/// Colour and font attributes of one text run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextStyle {
    /// Text colour.
    pub color: Rgba,
    /// Overrides the paragraph size when set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<FontSize>,
    /// Weight of the run.
    #[serde(default)]
    pub weight: FontWeight,
}

impl TextStyle {
    /// Colour only: size and weight are inherited from the paragraph.
    pub const fn colored(color: Rgba) -> Self {
        Self {
            color,
            size: None,
            weight: FontWeight::Regular,
        }
    }

    /// Builder: bold weight.
    pub const fn bold(mut self) -> Self {
        self.weight = FontWeight::Bold;
        self
    }

    /// Inline CSS declarations for this run (`color:…;font-size:…px`).
    pub fn css(&self) -> String {
        let mut css = format!("color:{}", self.color);
        if let Some(size) = self.size {
            let _ = write!(css, ";font-size:{}px", size.get());
        }
        if self.weight != FontWeight::Regular {
            let _ = write!(css, ";font-weight:{}", self.weight.css_value());
        }
        css
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        Self::colored(Rgba::WHITE)
    }
}

/// One run of text sharing a single style.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSpan {
    /// The run's text.
    pub text: String,
    /// Style applied to every character of the run.
    pub style: TextStyle,
}

/// A line of styled text: consecutive spans, each with its own style.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RichLine {
    /// The runs, in reading order.
    spans: Vec<TextSpan>,
}

impl RichLine {
    /// Empty line.
    pub fn new() -> Self {
        Self::default()
    }

    /// One unstyled-white run.
    pub fn plain(text: impl Into<String>) -> Self {
        Self::styled(text, TextStyle::default())
    }

    /// One run with an explicit style.
    pub fn styled(text: impl Into<String>, style: TextStyle) -> Self {
        let mut line = Self::new();
        line.push(text, style);
        line
    }

    /// Appends text, merging it into the previous span when the style
    /// matches. Empty text adds nothing.
    pub fn push(&mut self, text: impl Into<String>, style: TextStyle) -> &mut Self {
        let text = text.into();
        if text.is_empty() {
            return self;
        }
        if let Some(last) = self.spans.last_mut()
            && last.style == style
        {
            last.text.push_str(&text);
        } else {
            self.spans.push(TextSpan { text, style });
        }
        self
    }

    /// The runs, in reading order.
    pub fn spans(&self) -> &[TextSpan] {
        &self.spans
    }

    /// Concatenated text without styles.
    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }

    /// Length in characters (not bytes).
    pub fn char_len(&self) -> usize {
        self.spans
            .iter()
            .map(|span| span.text.chars().count())
            .sum()
    }

    /// Whether the line carries no text.
    pub fn is_empty(&self) -> bool {
        self.char_len() == 0
    }

    /// Re-styles the characters in `range` (character indices, end
    /// exclusive) with `style`, splitting spans at the boundaries.
    ///
    /// A range outside the line is clamped; an empty range changes
    /// nothing.
    pub fn highlight(&mut self, range: Range<usize>, style: TextStyle) -> &mut Self {
        if range.is_empty() {
            return self;
        }
        let old = std::mem::take(&mut self.spans);
        let mut offset = 0;
        for span in old {
            let len = span.text.chars().count();
            let start = offset;
            let end = offset + len;
            offset = end;
            let from = range.start.clamp(start, end) - start;
            let to = range.end.clamp(start, end) - start;
            if from >= to {
                self.push(span.text, span.style);
                continue;
            }
            let (head, rest) = split_at_chars(&span.text, from);
            let (middle, tail) = split_at_chars(&rest, to - from);
            self.push(head, span.style)
                .push(middle, style)
                .push(tail, span.style);
        }
        self
    }

    /// Wraps the line into at most `max_chars` characters per output line.
    ///
    /// Greedy word wrapping: a word moves to the next line when it does
    /// not fit, a word longer than a whole line is hard-broken, spaces at a
    /// line start or end are dropped, and an explicit `\n` always breaks.
    /// Every fragment keeps its style; `max_chars` of zero behaves like
    /// one. At least one line is returned.
    // qual:allow(iosp) reason: "wrapping is one scan: classify the next token, then place it; the per-token work lives in place_word and from_chars"
    pub fn wrap(&self, max_chars: usize) -> Vec<Self> {
        let max = max_chars.max(1);
        let chars = self.chars_with_style();
        let mut lines = Vec::new();
        let mut line: Vec<(char, TextStyle)> = Vec::new();
        let mut pending_space: Option<TextStyle> = None;
        let mut index = 0;
        while index < chars.len() {
            let (ch, style) = chars[index];
            if ch == '\n' {
                lines.push(Self::from_chars(&line));
                line.clear();
                pending_space = None;
                index += 1;
            } else if ch.is_whitespace() {
                if !line.is_empty() {
                    pending_space = Some(style);
                }
                index += 1;
            } else {
                let start = index;
                while index < chars.len() && !chars[index].0.is_whitespace() {
                    index += 1;
                }
                Self::place_word(
                    &chars[start..index],
                    max,
                    &mut line,
                    &mut pending_space,
                    &mut lines,
                );
            }
        }
        if !line.is_empty() || lines.is_empty() {
            lines.push(Self::from_chars(&line));
        }
        lines
    }

    /// Places one word, wrapping and hard-breaking as needed.
    // qual:allow(iosp) reason: "space, fill and hard break are one placement decision per word; splitting them would repeat the line bookkeeping"
    fn place_word(
        word: &[(char, TextStyle)],
        max: usize,
        line: &mut Vec<(char, TextStyle)>,
        pending_space: &mut Option<TextStyle>,
        lines: &mut Vec<Self>,
    ) {
        let mut rest = word;
        loop {
            if !line.is_empty()
                && let Some(style) = pending_space.take()
            {
                if line.len().saturating_add(1).saturating_add(rest.len()) > max {
                    lines.push(Self::from_chars(line));
                    line.clear();
                } else {
                    line.push((' ', style));
                }
            }
            let room = max.saturating_sub(line.len()).max(1);
            let take = room.min(rest.len());
            line.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if rest.is_empty() {
                return;
            }
            lines.push(Self::from_chars(line));
            line.clear();
        }
    }

    /// Flattens the spans into one styled character per item.
    fn chars_with_style(&self) -> Vec<(char, TextStyle)> {
        self.spans
            .iter()
            .flat_map(|span| span.text.chars().map(move |ch| (ch, span.style)))
            .collect()
    }

    /// Converts a styled character buffer back into merged spans.
    fn from_chars(chars: &[(char, TextStyle)]) -> Self {
        let mut line = Self::new();
        for (ch, style) in chars {
            line.push(ch.to_string(), *style);
        }
        line
    }
}

/// Splits `text` at character index `at` (clamped); byte-safe.
fn split_at_chars(text: &str, at: usize) -> (String, String) {
    let byte = text
        .char_indices()
        .nth(at)
        .map_or(text.len(), |(index, _)| index);
    (text[..byte].to_owned(), text[byte..].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red(text: &str) -> RichLine {
        RichLine::styled(text, TextStyle::colored(Rgba::hex(0xFF_00_00)))
    }

    fn texts(lines: &[RichLine]) -> Vec<String> {
        lines.iter().map(RichLine::plain_text).collect()
    }

    #[test]
    fn push_merges_equal_styles_and_keeps_others() {
        let mut line = RichLine::new();
        line.push("abc", TextStyle::default())
            .push("", TextStyle::default())
            .push("de", TextStyle::default())
            .push("f", TextStyle::colored(Rgba::hex(0xFF_00_00)));
        // Same style merges; a different style starts a new span.
        assert_eq!(line.spans().len(), 2);
        assert_eq!(line.spans()[0].text, "abcde");
        assert_eq!(line.plain_text(), "abcdef");
        assert_eq!(line.char_len(), 6);
    }

    #[test]
    fn highlight_splits_spans_and_is_unicode_safe() {
        let mut line = RichLine::plain("привет, мир");
        let red = TextStyle::colored(Rgba::hex(0xFF_00_00));
        line.highlight(8..11, red);
        let spans = line.spans();
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].text, "привет, ");
        assert_eq!(spans[1].text, "мир");
        assert_eq!(spans[1].style, red);
        assert_eq!(line.plain_text(), "привет, мир");
    }

    #[test]
    fn highlight_clamps_out_of_range_and_ignores_empty() {
        let mut line = RichLine::plain("abc");
        let red = TextStyle::colored(Rgba::hex(0xFF_00_00));
        line.highlight(1..99, red);
        assert_eq!(line.spans()[1].text, "bc");
        assert_eq!(line.spans()[1].style, red);
        line.highlight(1..1, TextStyle::default());
        assert_eq!(line.spans().len(), 2);
    }

    #[test]
    fn wrap_breaks_between_words() {
        let line = RichLine::plain("alpha beta gamma");
        assert_eq!(
            texts(&line.wrap(11)),
            vec!["alpha beta", "gamma"],
            "a word that does not fit moves to the next line"
        );
        assert_eq!(
            texts(&line.wrap(13)),
            vec!["alpha beta", "gamma"],
            "a word that partially fits still moves whole to the next line"
        );
        assert_eq!(texts(&line.wrap(5)), vec!["alpha", "beta", "gamma"]);
        // Zero behaves like one: every character sits on its own line.
        let one_per_line = texts(&line.wrap(0));
        assert_eq!(
            one_per_line.len(),
            line.char_len() - 2,
            "two spaces stay dropped"
        );
        assert!(one_per_line.iter().all(|text| text.chars().count() == 1));
    }

    #[test]
    fn wrap_counts_characters_not_bytes_for_cyrillic() {
        let line = RichLine::plain("Привет мир");
        assert_eq!(texts(&line.wrap(6)), vec!["Привет", "мир"]);
        assert_eq!(texts(&line.wrap(7)), vec!["Привет", "мир"]);
        assert_eq!(texts(&line.wrap(9)), vec!["Привет", "мир"]);
    }

    #[test]
    fn wrap_preserves_span_styles_across_the_break() {
        let mut line = RichLine::plain("aaa ");
        line.push("bbb", TextStyle::colored(Rgba::hex(0x00_FF_00)));
        let wrapped = line.wrap(4);
        assert_eq!(texts(&wrapped), vec!["aaa", "bbb"]);
        assert_eq!(
            wrapped[1].spans()[0].style.color,
            Rgba::hex(0x00_FF_00),
            "the coloured fragment keeps its colour on the next line"
        );
        // Highlight crossing the break keeps its style on both lines.
        let mut line = RichLine::plain("aa bb cc");
        let red = TextStyle::colored(Rgba::hex(0xFF_00_00));
        line.highlight(3..8, red);
        let wrapped = line.wrap(5);
        assert_eq!(texts(&wrapped), vec!["aa bb", "cc"]);
        assert_eq!(wrapped[0].spans().last().expect("span").style, red);
        assert_eq!(wrapped[1].spans()[0].style, red);
    }

    #[test]
    fn wrap_hard_breaks_long_words_and_honours_newlines() {
        let line = RichLine::plain("abcdefgh");
        assert_eq!(texts(&line.wrap(3)), vec!["abc", "def", "gh"]);
        let line = RichLine::plain("a abcdef");
        assert_eq!(texts(&line.wrap(4)), vec!["a", "abcd", "ef"]);
        let line = RichLine::plain("one\ntwo\n\nthree");
        assert_eq!(texts(&line.wrap(80)), vec!["one", "two", "", "three"]);
    }

    #[test]
    fn wrap_drops_horizontal_space_at_line_edges() {
        let line = RichLine::plain("  alpha   beta  ");
        assert_eq!(texts(&line.wrap(6)), vec!["alpha", "beta"]);
        assert_eq!(texts(&line.wrap(80)), vec!["alpha beta"]);
    }

    #[test]
    fn css_carries_colour_size_and_weight() {
        let style = TextStyle {
            size: Some(FontSize::px(18)),
            ..TextStyle::colored(Rgba::hex(0x11_22_33)).bold()
        };
        assert_eq!(style.css(), "color:#112233;font-size:18px;font-weight:700");
        assert_eq!(TextStyle::default().css(), "color:#ffffff");
        assert_eq!(FontSize::px(0).get(), 1, "zero clamps to one pixel");
        assert_eq!(FontSize::default().get(), DEFAULT_FONT_PX);
        let parsed: FontSize = serde_json::from_str("0").expect("font size parses");
        assert_eq!(parsed, FontSize::px(1), "deserialized zero clamps to one");
        assert_eq!(
            serde_json::to_string(&parsed).expect("font size serializes"),
            "1"
        );
    }

    #[test]
    fn deserialize_font_size_clamps_zero_and_keeps_positive_values() {
        let mut zero = serde_json::Deserializer::from_str("0");
        assert_eq!(
            deserialize_font_size(&mut zero).expect("zero deserializes"),
            MIN_FONT_PX
        );
        let mut positive = serde_json::Deserializer::from_str("18");
        assert_eq!(
            deserialize_font_size(&mut positive).expect("positive deserializes"),
            18
        );
        let mut invalid = serde_json::Deserializer::from_str("\"bad\"");
        assert!(deserialize_font_size(&mut invalid).is_err());
    }

    #[test]
    fn lines_serialize_as_span_arrays() {
        let line = red("ab");
        let json = serde_json::to_string(&line).expect("line serializes");
        assert!(json.starts_with("[{\"text\":\"ab\""));
        let back: RichLine = serde_json::from_str(&json).expect("line parses");
        assert_eq!(back, line);
    }
}
