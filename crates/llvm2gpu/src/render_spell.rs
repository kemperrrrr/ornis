//! Fingerprint spellings for aggregate `extractvalue` and `insertvalue`.
//!
//! Kept out of `render` so that module stays within the file-length cap.

use std::fmt::Write;

use crate::parse::{Instr, Operand};

/// Spell an `extractvalue` or `insertvalue`.
///
/// `Instr::render` forwards both variants here so its own match stays
/// within the function-length cap. Any other instruction is not a field
/// operation and is left unspelled.
pub(crate) fn render_aggregate(instr: &Instr, out: &mut String) {
    if let Instr::ExtractValue {
        dst,
        aggregate,
        index,
    } = instr
    {
        render_extract(out, dst, aggregate, *index);
    } else if let Instr::InsertValue {
        dst,
        aggregate,
        value,
        index,
    } = instr
    {
        render_insert(out, dst, aggregate.as_ref(), value, *index);
    }
}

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
