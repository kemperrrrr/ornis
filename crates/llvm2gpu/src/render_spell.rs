//! Fingerprint spellings for aggregate `extractvalue` and `insertvalue`.
//!
//! Kept out of `render` so that module stays within the file-length cap.

use std::fmt::Write;

use crate::parse::Operand;

/// `dst=extract:index aggregate`
pub(crate) fn render_extract(out: &mut String, dst: &str, aggregate: &Operand, index: u32) {
    let _ = write!(out, "{dst}=extract:{index} ");
    aggregate.render(out);
}

/// `dst=insert:index [aggregate] value`
pub(crate) fn render_insert(
    out: &mut String,
    dst: &str,
    aggregate: Option<&Operand>,
    value: &Operand,
    index: u32,
) {
    let _ = write!(out, "{dst}=insert:{index}");
    if let Some(aggregate) = aggregate {
        out.push(' ');
        aggregate.render(out);
    }
    out.push(' ');
    value.render(out);
}
