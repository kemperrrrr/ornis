//! A stable text spelling of the parsed IR, for body fingerprints.
//!
//! [`LlvmFunc::stable_fingerprint`](super::LlvmFunc::stable_fingerprint) hashes
//! the body of a function to tell apart two symbols that normalise to one WGSL
//! name. It has to hash *the IR*, not `#[derive(Debug)]` output: a `Debug`
//! format change in `std` would renumber every collision suffix and move the
//! checked-in artifacts. Every operand is therefore spelled here explicitly,
//! and a call target is normalised so a rebuild's crate hash cannot leak in.

use crate::parse::{CastOp, Instr, Operand, Terminator, Ty};

/// FNV-1a's 64-bit offset basis, for the body fingerprint.
pub(crate) const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a's 64-bit prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

impl Instr {
    /// Write a stable, `Debug`-independent spelling of the instruction.
    pub(crate) fn render(&self, out: &mut String) {
        use std::fmt::Write;
        match self {
            Self::FAdd { dst, a, b } => render_binary(out, "fadd", dst, a, b),
            Self::FMul { dst, a, b } => render_binary(out, "fmul", dst, a, b),
            Self::FSub { dst, a, b } => render_binary(out, "fsub", dst, a, b),
            Self::FDiv { dst, a, b } => render_binary(out, "fdiv", dst, a, b),
            Self::Add { dst, a, b } => render_binary(out, "add", dst, a, b),
            Self::Sub { dst, a, b } => render_binary(out, "sub", dst, a, b),
            Self::Mul { dst, a, b } => render_binary(out, "mul", dst, a, b),
            Self::UDiv { dst, a, b } => render_binary(out, "udiv", dst, a, b),
            Self::SDiv { dst, a, b } => render_binary(out, "sdiv", dst, a, b),
            Self::URem { dst, a, b } => render_binary(out, "urem", dst, a, b),
            Self::SRem { dst, a, b } => render_binary(out, "srem", dst, a, b),
            Self::And { dst, a, b } => render_binary(out, "and", dst, a, b),
            Self::Or { dst, a, b } => render_binary(out, "or", dst, a, b),
            Self::Xor { dst, a, b } => render_binary(out, "xor", dst, a, b),
            Self::Shl { dst, a, b } => render_binary(out, "shl", dst, a, b),
            Self::LShr { dst, a, b } => render_binary(out, "lshr", dst, a, b),
            Self::AShr { dst, a, b } => render_binary(out, "ashr", dst, a, b),
            Self::FNeg { dst, a } => render_unary(out, "fneg", dst, a),
            Self::Uitofp { dst, from, a } => render_typed_unary(out, "uitofp", dst, *from, a),
            Self::Sitofp { dst, from, a } => render_typed_unary(out, "sitofp", dst, *from, a),
            Self::Fptoui { dst, to, a } => render_typed_unary(out, "fptoui", dst, *to, a),
            Self::Fptosi { dst, to, a } => render_typed_unary(out, "fptosi", dst, *to, a),
            Self::Bitcast {
                dst, from, to, a, ..
            } => render_bitcast(out, dst, *from, *to, a),
            Self::Cast {
                dst,
                op,
                from,
                to,
                a,
            } => render_cast(out, dst, *op, (*from, *to), a),
            Self::Freeze { dst, ty, a } => render_typed_unary(out, "freeze", dst, *ty, a),
            Self::Fcmp { dst, pred, a, b } | Self::Icmp { dst, pred, a, b } => {
                render_cmp(out, dst, pred, a, b)
            }
            Self::Select {
                dst, ty, c, a, b, ..
            } => {
                let _ = write!(out, "{dst}=select:{} ", ty_tag(*ty));
                c.render(out);
                out.push(' ');
                a.render(out);
                out.push(' ');
                b.render(out);
            }
            Self::Phi { dst, ty, incoming } => render_phi(out, dst, *ty, incoming),
            Self::Call {
                dst,
                ty,
                callee,
                args: list,
            } => render_call(out, dst, *ty, callee, list),
            Self::CallVoid { callee, args: list } => render_call_void(out, callee, list),
            Self::Ret { a } => render_ret(out, a),
            Self::RetVoid => out.push_str("ret:void"),
            Self::Alloca { dst, bytes } => {
                let _ = write!(out, "{dst}=alloca:{bytes}");
            }
            Self::GetElementPtr {
                dst,
                base,
                stride,
                index,
            } => render_gep(out, dst, *stride, base, index),
            Self::Load { dst, ptr, ty } => {
                let _ = write!(out, "{dst}=load:{}({ptr})", ty_tag(*ty));
            }
            Self::Store { ptr, value, ty } => render_store(out, ptr, value, *ty),
            Self::ExtractValue {
                dst,
                aggregate,
                index,
            } => render_extract(out, dst, aggregate, *index),
            Self::InsertValue {
                dst,
                aggregate,
                value,
                index,
            } => render_insert(out, dst, aggregate.as_ref(), value, *index),
        }
    }
}

fn render_extract(out: &mut String, dst: &str, aggregate: &Operand, index: u32) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=extract:{index} ");
    aggregate.render(out);
}

fn render_insert(
    out: &mut String,
    dst: &str,
    aggregate: Option<&Operand>,
    value: &Operand,
    index: u32,
) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=insert:{index}");
    if let Some(aggregate) = aggregate {
        out.push(' ');
        aggregate.render(out);
    }
    out.push(' ');
    value.render(out);
}

impl Operand {
    /// A stable spelling; a `Symbol` keeps its normalised text so a rebuild's
    /// crate hash does not change it.
    pub(crate) fn render(&self, out: &mut String) {
        match self {
            Self::Local(name) => {
                out.push('%');
                out.push_str(name);
            }
            Self::F32(value) => out.push_str(&format!("f32:{:08x}", value.to_bits())),
            Self::U32(value) => out.push_str(&format!("u32:{value}")),
            Self::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Self::Symbol(name) => out.push_str(&format!("sym:{name}")),
        }
    }
}

pub(crate) fn ty_tag(ty: Ty) -> &'static str {
    match ty {
        Ty::Float => "f",
        Ty::I32 => "i",
        Ty::I8 => "i8",
        Ty::I1 => "b",
        Ty::FloatPair => "pair",
        Ty::Void => "v",
        Ty::Ptr => "p",
    }
}

pub(crate) fn fnv_hash_byte(hash: u64, byte: u8) -> u64 {
    (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
}

pub(crate) fn fnv_hash_u32(hash: u64, value: u32) -> u64 {
    value.to_le_bytes().into_iter().fold(hash, fnv_hash_byte)
}

pub(crate) fn fnv_hash_str(hash: u64, text: &str) -> u64 {
    let hash = fnv_hash_u32(hash, text.len() as u32);
    text.bytes().fold(hash, fnv_hash_byte)
}

/// The normalised text [`Instr::render`] produces: the instruction with every
/// environment hash replaced, which is what a body fingerprint hashes.
pub(crate) fn normalized_render(instr: &Instr) -> String {
    let mut text = String::new();
    instr.render(&mut text);
    crate::symbol::normalize_environment_hashes(&text)
}

fn render_binary(out: &mut String, op: &str, dst: &str, a: &Operand, b: &Operand) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}={op} ");
    a.render(out);
    out.push(' ');
    b.render(out);
}

fn render_unary(out: &mut String, op: &str, dst: &str, a: &Operand) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}={op} ");
    a.render(out);
}

/// A unary op whose width is part of the IR (`sitofp i8` is not `sitofp i32`).
fn render_typed_unary(out: &mut String, op: &str, dst: &str, ty: Ty, a: &Operand) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}={op}:{} ", ty_tag(ty));
    a.render(out);
}

/// `zext` / `sext` / `trunc`, spelled with both widths.
fn render_cast(out: &mut String, dst: &str, op: CastOp, ends: (Ty, Ty), a: &Operand) {
    let (from, to) = ends;
    let name = if matches!(op, CastOp::Zext) {
        "zext"
    } else if matches!(op, CastOp::Sext) {
        "sext"
    } else {
        "trunc"
    };
    {
        use std::fmt::Write;
        let _ = write!(out, "{dst}={name}:{}>{} ", ty_tag(from), ty_tag(to));
        a.render(out);
    }
}

fn render_bitcast(out: &mut String, dst: &str, from: Ty, to: Ty, a: &Operand) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=bitcast:{}>{} ", ty_tag(from), ty_tag(to));
    a.render(out);
}

fn render_cmp(out: &mut String, dst: &str, pred: &str, a: &Operand, b: &Operand) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=cmp:{pred} ");
    a.render(out);
    out.push(' ');
    b.render(out);
}

fn render_phi(out: &mut String, dst: &str, ty: Ty, incoming: &[(Operand, String)]) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=phi:{}", ty_tag(ty));
    for (op, label) in incoming {
        out.push(' ');
        op.render(out);
        let _ = write!(out, "@{label}");
    }
}

fn render_operands(out: &mut String, list: &[Operand]) {
    for op in list {
        out.push(' ');
        op.render(out);
    }
}

fn render_call(out: &mut String, dst: &str, ty: Ty, callee: &str, args: &[Operand]) {
    use std::fmt::Write;
    let _ = write!(out, "{dst}=call:{callee}:{}", ty_tag(ty));
    render_operands(out, args);
}

fn render_call_void(out: &mut String, callee: &str, args: &[Operand]) {
    out.push_str("call:");
    out.push_str(callee);
    render_operands(out, args);
}

fn render_ret(out: &mut String, a: &Operand) {
    out.push_str("ret ");
    a.render(out);
}

fn render_gep(
    out: &mut String,
    dst: &str,
    stride: u32,
    base: &crate::parse::PtrBase,
    index: &Operand,
) {
    use std::fmt::Write;
    let base_spelling = match base {
        crate::parse::PtrBase::Global(name) => format!("@{name}"),
        crate::parse::PtrBase::Local(name) => name.to_string(),
    };
    let _ = write!(out, "{dst}=gep:{stride}:{base_spelling} ");
    index.render(out);
}

fn render_store(out: &mut String, ptr: &str, value: &Operand, ty: Ty) {
    use std::fmt::Write;
    let _ = write!(out, "store:{}[{ptr}] ", ty_tag(ty));
    value.render(out);
}

impl Terminator {
    /// A stable spelling used by [`LlvmFunc::stable_fingerprint`].
    pub(crate) fn label(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        match self {
            Self::Ret(value) => {
                out.push_str("ret");
                if let Some(value) = value {
                    out.push(' ');
                    value.render(&mut out);
                }
            }
            Self::BrUncond(label) => {
                let _ = write!(out, "br {label}");
            }
            Self::BrCond {
                cond,
                true_label,
                false_label,
            } => {
                out.push_str("brc ");
                cond.render(&mut out);
                let _ = write!(out, " {true_label} {false_label}");
            }
            Self::Unreachable => out.push_str("unreachable"),
            Self::Switch {
                ty,
                selector,
                default,
                cases,
            } => {
                let _ = write!(out, "switch:{} ", ty_tag(*ty));
                selector.render(&mut out);
                let _ = write!(out, " {default}");
                for (value, label) in cases {
                    let _ = write!(out, " {value}:{label}");
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::normalized_render;
    use crate::parse::{Instr, Operand, Terminator, Ty};

    /// The rendered text is the same for two symbols that differ only in a
    /// crate hash: that hash must not reach a body fingerprint.
    #[test]
    fn a_call_targets_environment_hash_does_not_reach_the_text() {
        let call = |callee: &str| Instr::Call {
            dst: "v".to_string(),
            ty: Ty::Float,
            callee: callee.to_string(),
            args: vec![Operand::F32(1.5)],
        };
        let first = normalized_render(&call("_RNvNtNtCsFIRST_4libm4math4sinf4sinf"));
        let rebuilt = normalized_render(&call("_RNvNtNtCsOTHER_4libm4math4sinf4sinf"));
        assert_eq!(first, rebuilt);
        assert!(first.contains("4libm4math4sinf4sinf"), "{first}");
    }

    /// Different bodies render differently, so the fingerprint separates them.
    #[test]
    fn different_instructions_render_differently() {
        let add = Instr::FAdd {
            dst: "r".to_string(),
            a: Operand::Local("x".to_string()),
            b: Operand::Local("y".to_string()),
        };
        let mul = Instr::FMul {
            dst: "r".to_string(),
            a: Operand::Local("x".to_string()),
            b: Operand::Local("y".to_string()),
        };
        assert_ne!(normalized_render(&add), normalized_render(&mul));
    }

    /// An `f32` literal renders by its bits, so `-0.0` and `0.0` differ while
    /// two spellings of one value do not.
    #[test]
    fn a_float_literal_renders_by_bits() {
        let neg_zero = Operand::F32(-0.0);
        let zero = Operand::F32(0.0);
        let mut one = String::new();
        let mut other = String::new();
        neg_zero.render(&mut one);
        zero.render(&mut other);
        assert_ne!(one, other);
        assert!(one.starts_with("f32:80000000"), "{one}");
    }

    /// A terminator renders its targets rather than its `Debug` shape.
    #[test]
    fn a_terminator_renders_its_targets() {
        let unconditional = Terminator::BrUncond("exit".to_string());
        let other = Terminator::BrUncond("loop".to_string());
        assert_ne!(unconditional.label(), other.label());
        assert_eq!(Terminator::Ret(None).label(), "ret");
    }
}
