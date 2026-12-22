//! The LM-63 header reader: keywords, `TILT`, and the numeric body stream.
//!
//! Split from the profile itself so the parent module keeps one concern
//! (the photometric table and its sampling) and this one owns the file
//! syntax: metadata lines, the required `TILT=NONE`, the header line whose
//! revision decides how many tokens belong to it, and the angle/candela
//! token stream that follows.

use super::IesError;
use super::angle_count;

/// Header fields on the LM-63-1986 numeric line (through the luminaire height).
const HEADER_FIELDS_LEGACY: usize = 10;
/// Header fields on the LM-63-2002 line (ballast factor, future, input watts).
const HEADER_FIELDS_2002: usize = 13;

/// Header of an LM-63 file plus the numeric tokens after it.
pub(super) struct Lm63Body {
    /// Candela multiplier from the header.
    pub(super) multiplier: f32,
    /// Number of vertical angles.
    pub(super) vertical_count: usize,
    /// Number of horizontal angles.
    pub(super) horizontal_count: usize,
    /// Photometric type (1 = type C).
    pub(super) photometric_type: f32,
    /// Angle and candela tokens after the header line.
    pub(super) tokens: Vec<String>,
}

/// Splits an LM-63 file into its header fields and the angle/candela tokens.
///
/// Leading `[KEYWORD]` metadata is skipped, `TILT=NONE` is required, and the
/// first numeric line is read as the header: the counts and photometric type
/// live there, and any trailing header fields (the 2002 revision) are dropped
/// so the angle stream starts where the file says it does.
pub(super) fn split_lm63(bytes: &[u8]) -> Result<Lm63Body, IesError> {
    let text = String::from_utf8_lossy(bytes);
    // A UTF-8 BOM before the first keyword is common in files that went
    // through a Windows editor; without stripping it the first line is
    // not recognized as a keyword.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut lines = text.lines();
    let tilt = loop {
        let Some(line) = lines.next() else {
            return Err(IesError::MissingTilt);
        };
        let line = line.trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        break line;
    };
    if !tilt.eq_ignore_ascii_case("TILT=NONE") {
        let spec = tilt.strip_prefix("TILT=").unwrap_or(tilt);
        return Err(IesError::UnsupportedTilt(spec.to_string()));
    }
    let header_line = lines
        .find(|line| !line.trim().is_empty())
        .ok_or(IesError::MissingNumber("header line"))?;
    let header: Vec<&str> = header_line.split_whitespace().collect();
    if header.len() < HEADER_FIELDS_LEGACY {
        return Err(IesError::MissingNumber("header line"));
    }
    let consumed = header.len().min(HEADER_FIELDS_2002);
    let parse = |token: &str| -> Result<f32, IesError> {
        token
            .parse::<f32>()
            .map_err(|_| IesError::InvalidNumber(token.to_string()))
    };
    let multiplier = parse(header[2])?;
    let vertical_count = angle_count("vertical", parse(header[3])?)?;
    let horizontal_count = angle_count("horizontal", parse(header[4])?)?;
    let photometric_type = parse(header[5])?;
    let mut tokens: Vec<String> = header[consumed..]
        .iter()
        .map(|token| (*token).to_string())
        .collect();
    tokens.extend(
        lines
            .flat_map(|line| line.split_whitespace())
            .map(|token| token.to_string()),
    );
    Ok(Lm63Body {
        multiplier,
        vertical_count,
        horizontal_count,
        photometric_type,
        tokens,
    })
}

/// Ascending copy of `angles` plus the source indices it kept, one per
/// distinct angle (the first occurrence wins).
pub(super) fn sorted_unique(mut angles: Vec<f32>) -> (Vec<f32>, Vec<usize>) {
    let mut order: Vec<usize> = (0..angles.len()).collect();
    order.sort_by(|&a, &b| {
        angles[a]
            .partial_cmp(&angles[b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut kept: Vec<usize> = Vec::with_capacity(order.len());
    for index in order {
        if kept
            .last()
            .is_none_or(|&last| angles[last] != angles[index])
        {
            kept.push(index);
        }
    }
    let sorted = kept.iter().map(|&index| angles[index]).collect();
    // `angles` is not read afterwards; sorting in place would only reorder it.
    angles.clear();
    (sorted, kept)
}
