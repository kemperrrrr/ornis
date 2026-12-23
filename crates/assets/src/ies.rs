//! IESNA LM-63 photometric profiles (IES type C).
//!
//! A luminaire catalogue ships its light distribution as an LM-63 text file:
//! a keyword header, a `TILT` line, one line of counts and photometric type,
//! then the vertical angles, the horizontal angles and a candela value for
//! every (horizontal, vertical) pair, horizontal-major. Type C is the
//! conventional web: the polar axis is the luminaire's nadir and the
//! azimuth wraps a full turn around it.
//!
//! `IesProfile` keeps that table as parsed and samples it bilinearly:
//! `IesProfile::candela` for the absolute value and
//! `IesProfile::relative_intensity` for the value divided by the profile's
//! peak, which is what the renderer's atlas stores (the light's own intensity
//! carries the absolute scale).

use thiserror::Error;

mod lm63;

use lm63::sorted_unique;
use lm63::split_lm63;
/// Largest vertical angle of a type-C web, in degrees (straight up).
const MAX_VERTICAL_DEG: f32 = 180.0;
/// Full turn of the horizontal angle, in degrees.
const FULL_TURN_DEG: f32 = 360.0;
/// Cap on the candela entries one file may declare: the counts are file input,
/// so a corrupt header must not allocate unbounded memory.
const MAX_CANDELA_ENTRIES: usize = 1_000_000;
/// Smallest denominator the interpolation uses.
const EPS: f32 = 1e-9;

/// Why an LM-63 file was rejected.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum IesError {
    /// The file ended before the `TILT` line.
    #[error("LM-63: missing TILT line")]
    MissingTilt,
    /// The `TILT` line names an orientation or tilt file the parser does not
    /// apply; silently ignoring it would report the wrong distribution.
    #[error("LM-63: unsupported TILT specification '{0}' (only TILT=NONE is read)")]
    UnsupportedTilt(String),
    /// The photometric type is not C (1).
    #[error("LM-63: photometric type {0} is not type C (1)")]
    NotTypeC(u32),
    /// A required number is missing from the numeric body.
    #[error("LM-63: missing {0}")]
    MissingNumber(&'static str),
    /// A token that should be a number is not one.
    #[error("LM-63: '{0}' is not a number")]
    InvalidNumber(String),
    /// An angle or candela count is zero or not a whole positive number.
    #[error("LM-63: {0} count is invalid ({1})")]
    InvalidCount(&'static str, f32),
    /// The header declares more candela entries than the parser accepts.
    #[error("LM-63: {0} candela entries exceed the entry limit")]
    TooManyEntries(usize),
    /// One angle is NaN or infinite; clamping cannot repair it.
    #[error("LM-63: {0} angle is not finite")]
    NonFiniteAngle(&'static str),
    /// The candela multiplier is NaN or infinite.
    #[error("LM-63: candela multiplier is not finite")]
    NonFiniteMultiplier,
    /// The file has no candela values at all.
    #[error("LM-63: no candela entries")]
    EmptyTable,
}

/// One type-C photometric web, sampled by (horizontal, vertical) angle.
///
/// Angles are degrees. The horizontal axis is periodic over a full turn; the
/// vertical axis is clamped to the file's own range (0° nadir to 180° zenith
/// in the usual files). Candela values are already multiplied by the file's
/// candela multiplier and sanitized: non-finite or negative entries are 0.
#[derive(Debug, Clone, PartialEq)]
pub struct IesProfile {
    /// Ascending vertical angles, degrees, `0..=180`.
    vertical: Vec<f32>,
    /// Ascending horizontal angles, degrees, `0..=360`.
    horizontal: Vec<f32>,
    /// Candela values, horizontal-major: `candela[h * vertical.len() + v]`.
    candela: Vec<f32>,
    /// Largest candela value, `0` for an all-dark profile.
    max_candela: f32,
}

impl IesProfile {
    /// Parses an LM-63 (IES type C) file.
    ///
    /// The header keywords are skipped, `TILT=NONE` is required, and the
    /// numeric body is read as: lamp count, lumens per lamp, candela
    /// multiplier, vertical count, horizontal count, photometric type, units
    /// type, width, length, height (older revisions stop at height; the
    /// ballast and watt fields are ignored), then the angle lists and the
    /// candela table. Trailing values (ballast lamp lumens, input watts) are
    /// ignored.
    ///
    /// # Errors
    ///
    /// [`IesError`] names the malformed field: a missing header, a tilt or
    /// photometric type the format does not cover, a truncated or non-numeric
    /// body, a non-finite angle or multiplier, or a table past the entry
    /// limit.
    // qual:allow(iosp) reason: "one reader over the numeric body: each token is parsed and dispatched to its table; splitting further would scatter the count-vs-stream invariants"
    pub fn parse_lm63(bytes: &[u8]) -> Result<Self, IesError> {
        let body = split_lm63(bytes)?;
        let multiplier = body.multiplier;
        if !multiplier.is_finite() {
            return Err(IesError::NonFiniteMultiplier);
        }
        if body.photometric_type != 1.0 {
            return Err(IesError::NotTypeC(body.photometric_type as u32));
        }
        let vertical_count = body.vertical_count;
        let horizontal_count = body.horizontal_count;
        let entries = vertical_count
            .checked_mul(horizontal_count)
            .filter(|entries| *entries <= MAX_CANDELA_ENTRIES)
            .ok_or(IesError::TooManyEntries(
                vertical_count.saturating_mul(horizontal_count),
            ))?;
        let mut cursor = 0usize;
        let mut next = || -> Result<f32, IesError> {
            let token = body
                .tokens
                .get(cursor)
                .ok_or(IesError::MissingNumber("numeric field"))?;
            cursor += 1;
            token
                .parse::<f32>()
                .map_err(|_| IesError::InvalidNumber(token.clone()))
        };
        let mut vertical = Vec::with_capacity(vertical_count);
        for _ in 0..vertical_count {
            vertical.push(next()?);
        }
        let mut horizontal = Vec::with_capacity(horizontal_count);
        for _ in 0..horizontal_count {
            horizontal.push(next()?);
        }
        let mut candela = Vec::with_capacity(entries);
        for _ in 0..entries {
            candela.push(next()?);
        }
        Self::from_table(vertical, horizontal, candela, multiplier)
    }

    /// Sanitizes, sorts and deduplicates a parsed table (the parser's tail).
    fn from_table(
        vertical: Vec<f32>,
        horizontal: Vec<f32>,
        candela: Vec<f32>,
        multiplier: f32,
    ) -> Result<Self, IesError> {
        let vertical: Vec<f32> = vertical
            .into_iter()
            .map(|a| sanitize_angle(a, MAX_VERTICAL_DEG, "vertical"))
            .collect::<Result<_, _>>()?;
        let horizontal: Vec<f32> = horizontal
            .into_iter()
            .map(|a| sanitize_angle(a, FULL_TURN_DEG, "horizontal"))
            .collect::<Result<_, _>>()?;
        if vertical.is_empty() || horizontal.is_empty() || candela.is_empty() {
            return Err(IesError::EmptyTable);
        }
        let source_v = vertical.len();
        // Horizontal-major source order: the h-th block holds one value per
        // vertical angle. Sort each axis and drop duplicate angles, keeping
        // the first value of a repeated angle.
        let (vertical, vertical_order) = sorted_unique(vertical);
        let (horizontal, horizontal_order) = sorted_unique(horizontal);
        let v_len = vertical.len();
        let mut sorted = Vec::with_capacity(v_len * horizontal.len());
        for &h in &horizontal_order {
            for &v in &vertical_order {
                sorted.push(candela[h * source_v + v]);
            }
        }
        let multiplier = multiplier.max(0.0);
        for value in &mut sorted {
            let scaled = *value * multiplier;
            // A huge candela times a huge multiplier overflows to infinity;
            // the peak would then be infinite and every relative intensity
            // zero. Clamp to the largest finite value instead.
            *value = if scaled.is_finite() {
                scaled.max(0.0)
            } else if scaled > 0.0 {
                f32::MAX
            } else {
                0.0
            };
        }
        let max_candela = sorted.iter().copied().fold(0.0f32, f32::max);
        Ok(Self {
            vertical,
            horizontal,
            candela: sorted,
            max_candela,
        })
    }

    /// Largest candela value in the table (`0` for an all-dark profile).
    pub fn max_candela(&self) -> f32 {
        self.max_candela
    }

    /// Candela in the direction (`horizontal_deg`, `vertical_deg`), linearly
    /// interpolated between the measured angles.
    ///
    /// The horizontal axis wraps a full turn; the vertical axis clamps to the
    /// measured range. Never NaN for finite input.
    pub fn candela(&self, horizontal_deg: f32, vertical_deg: f32) -> f32 {
        let v_len = self.vertical.len();
        let (h0, h1, t) = periodic_segment(&self.horizontal, horizontal_deg);
        let sample_block = |index: usize| -> f32 {
            let block = &self.candela[index * v_len..(index + 1) * v_len];
            interpolate_clamped(&self.vertical, block, vertical_deg)
        };
        let a = sample_block(h0);
        let b = sample_block(h1);
        a + (b - a) * t
    }

    /// [`candela`](Self::candela) divided by the profile's peak.
    ///
    /// `0` for an all-dark profile, `1` at the brightest direction; this is
    /// the value the renderer's atlas stores.
    pub fn relative_intensity(&self, horizontal_deg: f32, vertical_deg: f32) -> f32 {
        if self.max_candela <= 0.0 {
            return 0.0;
        }
        self.candela(horizontal_deg, vertical_deg) / self.max_candela
    }
}

/// Clamps a finite angle into `0..=max`, rejecting NaN/infinity.
fn sanitize_angle(angle: f32, max: f32, axis: &'static str) -> Result<f32, IesError> {
    if !angle.is_finite() {
        return Err(IesError::NonFiniteAngle(axis));
    }
    Ok(angle.clamp(0.0, max))
}

/// Whole positive count from the header, as a `usize`.
fn angle_count(axis: &'static str, count: f32) -> Result<usize, IesError> {
    if !count.is_finite() || count < 1.0 || count.fract() != 0.0 {
        return Err(IesError::InvalidCount(axis, count));
    }
    Ok(count as usize)
}

/// Clamp `x` into the measured range and linearly interpolate `values`.
fn interpolate_clamped(angles: &[f32], values: &[f32], x: f32) -> f32 {
    if angles.len() == 1 {
        return values[0];
    }
    if x <= angles[0] {
        return values[0];
    }
    let last = angles.len() - 1;
    if x >= angles[last] {
        return values[last];
    }
    for (i, pair) in angles.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        if x >= a && x <= b {
            let t = (x - a) / (b - a).max(EPS);
            return values[i] + (values[i + 1] - values[i]) * t;
        }
    }
    values[last]
}

/// The two measured angles around `x` on a periodic axis plus the blend
/// factor: `(lower index, upper index, t)`.
fn periodic_segment(angles: &[f32], x: f32) -> (usize, usize, f32) {
    if angles.len() == 1 {
        return (0, 0, 0.0);
    }
    // Fold `x` into [first, first + 360).
    let base = angles[0];
    let mut h = x - base;
    h -= (h / FULL_TURN_DEG).floor() * FULL_TURN_DEG;
    let x = base + h;
    let last = angles.len() - 1;
    for (i, &a) in angles.iter().enumerate() {
        let b = if i < last {
            angles[i + 1]
        } else {
            angles[0] + FULL_TURN_DEG
        };
        if x >= a && x <= b {
            let t = ((x - a) / (b - a).max(EPS)).clamp(0.0, 1.0);
            return (i, (i + 1) % angles.len(), t);
        }
    }
    (last, 0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal type-C file: one lamp, two vertical angles, three horizontal
    /// angles. The candela block is horizontal-major.
    fn sample_file() -> String {
        let header = "[TEST] sample\n[MANUFAC] ornis\nTILT=NONE\n";
        // lamps, lumens, multiplier, n_v, n_h, type C, units (meters), w, l, h
        let counts = "1 1000 1.0 2 3 1 2 0.1 0.1 0.0\n";
        // vertical 0 90, horizontal 0 90 180
        let angles = "0 90\n0 90 180\n";
        // h=0: v=0 -> 10, v=90 -> 5; h=90: 1, 1; h=180: 0, 2
        let candela = "10 5\n1 1\n0 2\n";
        format!("{header}{counts}{angles}{candela}")
    }

    #[test]
    fn type_c_table_round_trips_and_clamps() {
        let profile = IesProfile::parse_lm63(sample_file().as_bytes()).expect("valid file");
        assert_eq!(profile.vertical.as_slice(), &[0.0, 90.0]);
        assert_eq!(profile.horizontal.as_slice(), &[0.0, 90.0, 180.0]);
        assert_eq!(profile.max_candela, 10.0);
        // Measured corners come back exactly.
        assert_eq!(profile.candela(0.0, 0.0), 10.0);
        assert_eq!(profile.candela(90.0, 90.0), 1.0);
        assert_eq!(profile.candela(180.0, 90.0), 2.0);
        // Halfway between two horizontal blocks is their mean.
        let mid = profile.candela(45.0, 0.0);
        assert!((mid - 5.5).abs() < 1e-5, "{mid}");
        // Vertical clamps beyond the measured range.
        assert_eq!(profile.relative_intensity(0.0, 179.0), 0.5);
        // Horizontal wraps: 270 is halfway from 180 back to 0 (through 360).
        let wrap = profile.candela(270.0, 0.0);
        assert!((wrap - 5.0).abs() < 1e-5, "{wrap}");
    }

    #[test]
    fn a_2002_header_with_13_fields_does_not_shift_the_angles() {
        // The three trailing header fields (ballast factor, future, watts)
        // stay on the header line and are not read as the first angles.
        let text = sample_file().replace("0.1 0.1 0.0\n", "0.1 0.1 0.0 1.0 0 100.0\n");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.vertical.as_slice(), &[0.0, 90.0]);
        assert_eq!(profile.max_candela, 10.0);
        assert_eq!(profile.candela(0.0, 0.0), 10.0);
    }

    #[test]
    fn an_all_dark_profile_is_zero_not_nan() {
        let text = sample_file().replace("10 5\n1 1\n0 2", "0 0\n0 0\n0 0");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.max_candela, 0.0);
        assert_eq!(profile.candela(12.0, 34.0), 0.0);
        assert_eq!(profile.relative_intensity(12.0, 34.0), 0.0);
    }

    #[test]
    fn an_overflowing_product_stays_finite() {
        let text = sample_file()
            .replace("1 1000 1.0 2 3 1 2", "1 1000 3e38 2 3 1 2")
            .replace("10 5\n1 1\n0 2", "3e38 3e38\n3e38 3e38\n3e38 3e38");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.max_candela(), f32::MAX);
        assert_eq!(profile.relative_intensity(0.0, 0.0), 1.0);
    }

    #[test]
    fn negative_and_nan_candela_become_zero() {
        let text = sample_file().replace("10 5\n1 1\n0 2", "10 -5\nNaN 1\n0 2");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.max_candela, 10.0);
        assert_eq!(profile.candela(0.0, 90.0), 0.0);
        assert_eq!(profile.candela(90.0, 0.0), 0.0);
    }

    #[test]
    fn angles_clamp_into_the_type_c_range() {
        let text = sample_file().replace("0 90\n0 90 180\n", "-4 200\n-10 90 400\n");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.vertical.as_slice(), &[0.0, 180.0]);
        assert_eq!(profile.horizontal.as_slice(), &[0.0, 90.0, 360.0]);
    }

    #[test]
    fn unsorted_angles_are_sorted_with_their_values() {
        let text = sample_file().replace("0 90\n0 90 180\n", "90 0\n0 90 180\n");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.vertical.as_slice(), &[0.0, 90.0]);
        // The h=0 block was "10 5" in source order "v=90, v=0": after the
        // sort the v=0 value (5) leads and the v=90 value (10) follows.
        assert_eq!(profile.candela(0.0, 0.0), 5.0);
        assert_eq!(profile.candela(0.0, 90.0), 10.0);
    }

    #[test]
    fn broken_records_are_rejected_with_their_field() {
        assert_eq!(
            IesProfile::parse_lm63(b"[TEST] only\n"),
            Err(IesError::MissingTilt)
        );
        assert!(matches!(
            IesProfile::parse_lm63(b"TILT=INCLUDE\n1 2 3\n"),
            Err(IesError::UnsupportedTilt(_))
        ));
        let text = sample_file().replace("1 1000 1.0 2 3 1 2", "1 1000 1.0 2 3 2 2");
        assert_eq!(
            IesProfile::parse_lm63(text.as_bytes()),
            Err(IesError::NotTypeC(2))
        );
        let text = sample_file().replace("1 1000 1.0 2 3 1 2", "1 1000 1.0 2 0 1 2");
        assert!(matches!(
            IesProfile::parse_lm63(text.as_bytes()),
            Err(IesError::InvalidCount("horizontal", 0.0))
        ));
        let text = sample_file().replace("1 1000 1.0", "1 1000 NaN");
        assert_eq!(
            IesProfile::parse_lm63(text.as_bytes()),
            Err(IesError::NonFiniteMultiplier)
        );
        let text = sample_file().replace("0 90\n0 90 180\n", "0 NaN\n0 90 180\n");
        assert_eq!(
            IesProfile::parse_lm63(text.as_bytes()),
            Err(IesError::NonFiniteAngle("vertical"))
        );
        // Truncated candela block.
        let text = sample_file().replace("10 5\n1 1\n0 2\n", "10 5\n");
        assert_eq!(
            IesProfile::parse_lm63(text.as_bytes()),
            Err(IesError::MissingNumber("numeric field"))
        );
    }

    #[test]
    fn a_single_horizontal_angle_is_rotationally_symmetric() {
        let text = sample_file()
            .replace("2 3 1 2", "2 1 1 2")
            .replace("0 90\n0 90 180\n", "0 90\n0\n");
        // Two horizontal blocks became one: keep only the h=0 values.
        let text = text.replace("10 5\n1 1\n0 2\n", "10 5\n");
        let profile = IesProfile::parse_lm63(text.as_bytes()).expect("valid file");
        assert_eq!(profile.candela(0.0, 0.0), profile.candela(123.0, 0.0));
        assert_eq!(profile.candela(0.0, 0.0), profile.candela(359.0, 0.0));
    }
}
