//! Byte-width casts: `zext i8`, `sext i8`, and truncation to `i8`/`i1`.
//!
//! A byte travels as the low byte of a zero-extended 32-bit word, so widening
//! is a mask or a sign-extension and narrowing is the same mask. The parser
//! admits only the width pairs this module can express; the error in
//! [`Lowerer::emit_cast`] is the backstop for a pair that slips through.

use super::lowerer::Lowerer;
use super::memory::{BYTE_BITS, BYTE_MASK, I24_MASK, WORD_BITS};
use crate::error::TranslateError;
use crate::parse::{CastOp, Instr, Operand, Ty};

impl<'a, 'b> Lowerer<'a, 'b> {
    /// The low byte of a word, zero-extended: the canonical `i8` value.
    pub(crate) fn mask_u8(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let mask = self.u32_literal(out, BYTE_MASK);
        self.binary(out, naga::BinaryOperator::And, value, mask)
    }

    /// The low 24 bits of a word, zero-extended: the canonical `i24` value.
    pub(crate) fn mask_u24(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let mask = self.u32_literal(out, I24_MASK);
        self.binary(out, naga::BinaryOperator::And, value, mask)
    }

    /// The low byte of a word, sign-extended to 32 bits.
    ///
    /// `(x << 24) >> 24` in `i32`: the left shift drops the upper bytes, the
    /// arithmetic right shift copies the byte's sign bit into them, and the
    /// result is the stored `u32` word again.
    pub(crate) fn sign_extend_u8(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let low = self.mask_u8(out, value);
        let shift = self.u32_literal(out, WORD_BITS - BYTE_BITS);
        let low = self.binary(out, naga::BinaryOperator::ShiftLeft, low, shift);
        let signed = self.bitcast_sint(out, low);
        let high = self.binary(out, naga::BinaryOperator::ShiftRight, signed, shift);
        self.bitcast_uint(out, high)
    }

    /// Whether the low bit of a word is set: `trunc <int> to i1`.
    pub(crate) fn low_bit(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let one = self.u32_literal(out, 1);
        let bit = self.binary(out, naga::BinaryOperator::And, value, one);
        let zero = self.u32_literal(out, 0);
        self.binary(out, naga::BinaryOperator::NotEqual, bit, zero)
    }

    /// `uitofp`/`sitofp`/`fptosi`/`fptoui`: the byte is widened before the
    /// conversion, or masked after it.
    ///
    /// The IR spells both widths, so a byte is never read as the zero-extended
    /// word that carries it: `sitofp i8` sign-extends first (a canonical
    /// `0xFF` becomes `-1.0`, not `255.0`) and `fptosi i8` masks the result.
    ///
    /// # Errors
    ///
    /// [`TranslateError::UnsupportedType`] for a width pair the parser let
    /// through but the value model cannot express.
    pub(crate) fn emit_convert(
        &mut self,
        out: &mut naga::Block,
        instr: &Instr,
    ) -> Result<(), TranslateError> {
        match instr {
            Instr::Uitofp { dst, from, a } => {
                let value = self.int_to_float(out, "uitofp", *from, a, false)?;
                self.bind(dst, value, out);
            }
            Instr::Sitofp { dst, from, a } => {
                let value = self.int_to_float(out, "sitofp", *from, a, true)?;
                self.bind(dst, value, out);
            }
            Instr::Fptoui { dst, to, a } => {
                let value = self.float_to_int(out, "fptoui", *to, a, false)?;
                self.bind(dst, value, out);
            }
            Instr::Fptosi { dst, to, a } => {
                let value = self.float_to_int(out, "fptosi", *to, a, true)?;
                self.bind(dst, value, out);
            }
            _ => return Err(TranslateError::unsupported()),
        }
        Ok(())
    }

    /// An integer widened to its value before converting to `float`.
    fn int_to_float(
        &mut self,
        out: &mut naga::Block,
        op: &str,
        from: Ty,
        a: &Operand,
        signed: bool,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let value = self.operand(out, a)?;
        let value = match (from, signed) {
            (Ty::I8, false) => self.mask_u8(out, value),
            (Ty::I8, true) => self.sign_extend_u8(out, value),
            (Ty::I32, _) => value,
            _ => {
                return Err(TranslateError::UnsupportedType(format!(
                    "{}: `{op}` from `{}` is outside the subset — a conversion reads an \
                     `i8` or `i32` source",
                    crate::site::describe(),
                    from.spelling()
                )));
            }
        };
        let kind = naga::ScalarKind::Float;
        Ok(if signed {
            self.cast_signed_expr(out, value, kind)
        } else {
            self.cast_expr(out, value, kind)
        })
    }

    /// A float converted to an integer, masked when it lands in a byte.
    fn float_to_int(
        &mut self,
        out: &mut naga::Block,
        op: &str,
        to: Ty,
        a: &Operand,
        signed: bool,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let value = self.operand(out, a)?;
        let kind = if signed {
            naga::ScalarKind::Sint
        } else {
            naga::ScalarKind::Uint
        };
        let value = self.cast_expr(out, value, kind);
        Ok(match (to, signed) {
            (Ty::I8, true) => {
                let value = self.bitcast_uint(out, value);
                self.mask_u8(out, value)
            }
            (Ty::I8, false) => self.mask_u8(out, value),
            (Ty::I32, true) => self.bitcast_uint(out, value),
            (Ty::I32, false) => value,
            _ => {
                return Err(TranslateError::UnsupportedType(format!(
                    "{}: `{op}` to `{}` is outside the subset — a conversion lands in \
                     `i8` or `i32`",
                    crate::site::describe(),
                    to.spelling()
                )));
            }
        })
    }

    /// `zext`/`sext`/`trunc` between the widths one word can carry.
    ///
    /// The [`Instr`] is taken whole so the instruction dispatcher needs no
    /// cast table of its own; only `Instr::Cast` reaches the lowering.
    ///
    /// # Errors
    ///
    /// [`TranslateError::UnsupportedType`] for a width pair the parser let
    /// through but the representation cannot express.
    pub(crate) fn emit_cast(
        &mut self,
        out: &mut naga::Block,
        instr: &Instr,
    ) -> Result<(), TranslateError> {
        let Instr::Cast {
            dst,
            op,
            from,
            to,
            a,
        } = instr
        else {
            return Err(TranslateError::unsupported());
        };
        let value = self.operand(out, a)?;
        let value = match (op, from, to) {
            (CastOp::Zext, Ty::I8, Ty::I32) | (CastOp::Trunc, Ty::I32 | Ty::I8, Ty::I8) => {
                self.mask_u8(out, value)
            }
            (CastOp::Zext, Ty::I24, Ty::I32) | (CastOp::Trunc, Ty::I32, Ty::I24) => {
                self.mask_u24(out, value)
            }
            (CastOp::Sext, Ty::I8, Ty::I32) => self.sign_extend_u8(out, value),
            (CastOp::Trunc, Ty::I32 | Ty::I8, Ty::I1) => self.low_bit(out, value),
            _ => {
                return Err(TranslateError::UnsupportedType(format!(
                    "{}: cast from `{}` to `{}` is outside the subset",
                    crate::site::describe(),
                    from.spelling(),
                    to.spelling()
                )));
            }
        };
        self.bind(dst, value, out);
        Ok(())
    }
}
