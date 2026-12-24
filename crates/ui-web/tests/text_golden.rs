//! Golden-frame check of the HUD text layout.
//!
//! Rasterizes exactly what the overlay lays out (span colours and
//! character-budget wrapping) with the same Inter face the page loads
//! through `@font-face`, using a deterministic CPU rasterizer, then
//! compares the frame against `golden/text_frame.png` with a tolerance
//! gate (never bytewise: rasterizer versions may shift antialiasing).
//!
//! Regenerate after an intentional layout change with
//! `ORNIS_UPDATE_GOLDEN=1 cargo test -p ornis-ui-web --test text_golden`.

use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};
use ornis_ui_web::Rgba as UiRgba;
use ornis_ui_web::text::{RichLine, TextStyle};

/// Output frame width in pixels.
const FRAME_WIDTH: u32 = 360;
/// Output frame height in pixels.
const FRAME_HEIGHT: u32 = 128;
/// Left/top margin before the first glyph.
const MARGIN: i32 = 8;
/// Rasterized font size in pixels.
const FONT_PX: f32 = 14.0;
/// Baseline-to-baseline distance.
const LINE_PX: i32 = 18;
/// Wrapping budget of the demo lines.
const MAX_CHARS: usize = 35;
/// Colour of the 3D scene behind the transparent overlay.
const SCENE: UiRgba = UiRgba::hex(0x20_24_2C);
/// Colour of the highlighted fragment.
const HIGHLIGHT: UiRgba = UiRgba::hex(0xE8_A3_3D);
/// Colour of the secondary highlighted fragment.
const ACCENT: UiRgba = UiRgba::hex(0x57_C7_85);
/// Largest tolerated per-channel difference on one pixel.
const TOLERANCE: u8 = 12;
/// Largest tolerated fraction of differing pixels.
const MAX_DIFF_FRACTION: f64 = 0.005;
/// Environment variable that rewrites the golden instead of comparing.
const UPDATE_ENV: &str = "ORNIS_UPDATE_GOLDEN";

/// Absolute path of the bundled Inter face (served by `editor-v2`).
fn font_path() -> String {
    format!(
        "{}/../../editor-v2/fonts/Inter-Regular.ttf",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// Absolute path of the checked-in golden frame.
fn golden_path() -> String {
    format!("{}/tests/golden/text_frame.png", env!("CARGO_MANIFEST_DIR"))
}

/// The demo lines: a title, a score line with one highlighted fragment, and
/// a wrapped paragraph whose colour fragments cross line breaks.
fn demo_lines() -> Vec<RichLine> {
    let title = RichLine::styled("ORNIS HUD", TextStyle::default().bold());
    let mut score = RichLine::plain("score: 1234  hp: 42/100");
    score.highlight(7..11, TextStyle::colored(HIGHLIGHT));
    let mut story =
        RichLine::plain("The quick brown fox jumps over the lazy dog and keeps running far away.");
    story
        .highlight(4..9, TextStyle::colored(HIGHLIGHT))
        .highlight(20..25, TextStyle::colored(ACCENT));
    let mut lines = vec![title];
    lines.extend(score.wrap(MAX_CHARS));
    lines.extend(story.wrap(MAX_CHARS));
    lines
}

/// Alpha-blends one glyph pixel over the frame.
fn blend(frame: &mut RgbaImage, x: i32, y: i32, color: UiRgba, coverage: f32) {
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
        return;
    };
    let Some(pixel) = frame.get_pixel_mut_checked(x, y) else {
        return;
    };
    let alpha = coverage * f32::from(color.a) / f32::from(u8::MAX);
    let mix = |under: u8, over: u8| -> u8 {
        (f32::from(under) * (1.0 - alpha) + f32::from(over) * alpha).round() as u8
    };
    *pixel = Rgba([
        mix(pixel.0[0], color.r),
        mix(pixel.0[1], color.g),
        mix(pixel.0[2], color.b),
        u8::MAX,
    ]);
}

/// Rasterizes wrapped lines onto the scene background.
fn render(lines: &[RichLine]) -> RgbaImage {
    let bytes = std::fs::read(font_path()).expect("bundled Inter font is readable");
    let font = FontArc::try_from_vec(bytes).expect("bundled Inter font is valid");
    let scaled = font.as_scaled(PxScale::from(FONT_PX));
    let mut frame = RgbaImage::from_pixel(
        FRAME_WIDTH,
        FRAME_HEIGHT,
        Rgba([SCENE.r, SCENE.g, SCENE.b, u8::MAX]),
    );
    let mut baseline = MARGIN as f32 + scaled.ascent();
    for line in lines {
        let mut pen = MARGIN as f32;
        for span in line.spans() {
            for ch in span.text.chars() {
                // `scaled_glyph` has no pen position yet: place it on the
                // baseline at the current advance.
                let mut glyph = scaled.scaled_glyph(ch);
                glyph.position = ab_glyph::point(pen, baseline);
                if let Some(outlined) = scaled.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, coverage| {
                        blend(
                            &mut frame,
                            bounds.min.x as i32 + gx as i32,
                            bounds.min.y as i32 + gy as i32,
                            span.style.color,
                            coverage,
                        );
                    });
                }
                pen += scaled.h_advance(scaled.glyph_id(ch));
            }
        }
        baseline += LINE_PX as f32;
    }
    frame
}

/// Compares `frame` against the checked-in golden (or rewrites it when the
/// update variable is set).
fn assert_matches_golden(frame: &RgbaImage) {
    let path = golden_path();
    if std::env::var(UPDATE_ENV).is_ok() {
        frame.save(&path).expect("golden frame written");
        return;
    }
    let golden = image::open(&path)
        .expect("checked-in golden frame (regenerate with ORNIS_UPDATE_GOLDEN=1)")
        .to_rgba8();
    assert_eq!(
        frame.dimensions(),
        golden.dimensions(),
        "frame size changed"
    );
    let mut differing = 0usize;
    let mut worst = 0u8;
    for (actual, expected) in frame.pixels().zip(golden.pixels()) {
        let max = actual.0[..3]
            .iter()
            .zip(&expected.0[..3])
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        worst = worst.max(max);
        if max > TOLERANCE {
            differing += 1;
        }
    }
    let total = usize::try_from(FRAME_WIDTH * FRAME_HEIGHT).unwrap_or(usize::MAX);
    let fraction = differing as f64 / total as f64;
    assert!(
        fraction <= MAX_DIFF_FRACTION,
        "text frame drifted from the golden: {differing} pixels differ \
         (worst channel {worst}, tolerance {TOLERANCE}); regenerate with {UPDATE_ENV}=1"
    );
}

#[test]
fn wrapped_hud_text_matches_the_golden_frame() {
    let lines = demo_lines();
    // The paragraph must actually wrap: one line would not exercise the
    // break-preserving span path.
    assert!(lines.len() > 3, "demo text wraps into several lines");
    let frame = render(&lines);
    assert_matches_golden(&frame);
}
