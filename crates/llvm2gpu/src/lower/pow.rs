//! Sign-aware `powf` lowering for the domain WGSL `pow` leaves undefined.
//!
//! WGSL only defines `pow(x, y)` for `x >= 0`; C's `powf` also signs an
//! integer power of a negative base, returns `NaN` for a non-integer one, and
//! returns `+inf` for `0` raised to a negative power. The lowering keeps the
//! builtin for the magnitude and selects the C result around it.
//!
//! How much of that is emitted depends on what the lowerer can prove:
//!
//! * a base proven non-negative (`abs`, `sqrt`, `exp`, `max(x, 0)`) is a plain
//!   `pow` — there is no negative-base domain to repair;
//! * a constant integer exponent on a possibly-negative base is
//!   `select(pow(abs(x), c), -pow(abs(x), c), x < 0)` for an odd `c`, and a
//!   plain `pow(abs(x), c)` for an even one: one `select`, no runtime branch on
//!   the exponent, and `powf(-2.0, 3.0)` is `-8` as in C;
//! * a runtime exponent on a possibly-negative base gets the full branch: sign
//!   from the exponent's parity, `NaN` for a non-integer exponent, `+inf` for
//!   `0` raised to a negative power.

use super::lowerer::Lowerer;
use crate::error::TranslateError;
use crate::libm::{CANONICAL_NAN_BITS, POSITIVE_INFINITY_BITS};
use crate::parse::Operand;

/// The exponent lowered to multiplication instead of a builtin call.
const SQUARE_EXPONENT: f32 = 2.0;

/// The fractional part shared by every odd integer.
const HALF: f32 = 0.5;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// `powf` with the negative-base domain WGSL `pow` leaves undefined.
    ///
    /// A constant integer exponent keeps the builtin for the magnitude and
    /// repairs the sign with one `select` when it is odd; `2.0` becomes
    /// `x * x`. A constant non-integer exponent on a possibly-negative base is a
    /// plain `pow`: C returns `NaN` there and WGSL's domain is undefined, so
    /// there is no value to select between.
    ///
    /// A runtime exponent on a possibly-negative base emits the full branch:
    /// for an integer exponent the sign is its parity and the magnitude is
    /// `pow(abs(x), y)`; a non-integer exponent gives the `NaN` C returns, and
    /// `0` raised to a negative power gives `+inf`. Signed zero, NaN payloads
    /// and overflow still follow the backend, not libm.
    pub(super) fn pow_call(
        &mut self,
        out: &mut naga::Block,
        base: &Operand,
        exponent_operand: &Operand,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let base = self.operand(out, base)?;
        let exponent = self.operand(out, exponent_operand)?;
        if let Some(result) = self.pow_const_exponent(out, base, exponent, exponent_operand) {
            return Ok(result);
        }
        if self.known_non_negative(base) {
            return Ok(self.math_expr(out, naga::MathFunction::Pow, base, Some(exponent)));
        }
        let (is_integer, is_odd) = self.pow_classify_runtime_exp(out, exponent);
        let abs_base = self.math_expr(out, naga::MathFunction::Abs, base, None);
        let magnitude = self.math_expr(out, naga::MathFunction::Pow, abs_base, Some(exponent));
        let zero = self.expr(out, naga::Expression::Literal(naga::Literal::F32(0.0)));
        let negative_base = self.binary(out, naga::BinaryOperator::Less, base, zero);
        let negative = self.expr(
            out,
            naga::Expression::Unary {
                op: naga::UnaryOperator::Negate,
                expr: magnitude,
            },
        );
        let signed = self.select_expr(out, is_odd, negative, magnitude);
        let negative_integer = self.binary(
            out,
            naga::BinaryOperator::LogicalAnd,
            negative_base,
            is_integer,
        );
        let not_integer = self.negate(out, is_integer);
        let negative_non_integer = self.binary(
            out,
            naga::BinaryOperator::LogicalAnd,
            negative_base,
            not_integer,
        );
        let nan = self.float_bits(out, CANONICAL_NAN_BITS);
        let with_integer = self.select_expr(out, negative_integer, signed, magnitude);
        let with_nan = self.select_expr(out, negative_non_integer, nan, with_integer);
        let negative_exponent = self.binary(out, naga::BinaryOperator::Less, exponent, zero);
        let zero_base = self.binary(out, naga::BinaryOperator::Equal, base, zero);
        let zero_negative = self.binary(
            out,
            naga::BinaryOperator::LogicalAnd,
            zero_base,
            negative_exponent,
        );
        let infinity = self.float_bits(out, POSITIVE_INFINITY_BITS);
        Ok(self.select_expr(out, zero_negative, infinity, with_nan))
    }

    fn pow_const_exponent(
        &mut self,
        out: &mut naga::Block,
        base: naga::Handle<naga::Expression>,
        exponent: naga::Handle<naga::Expression>,
        exponent_operand: &Operand,
    ) -> Option<naga::Handle<naga::Expression>> {
        if let Operand::F32(value) = exponent_operand {
            let value = *value;
            if value == SQUARE_EXPONENT {
                return Some(self.binary(out, naga::BinaryOperator::Multiply, base, base));
            }
            if value.fract() == 0.0 && value.is_finite() {
                let abs_base = self.math_expr(out, naga::MathFunction::Abs, base, None);
                let magnitude =
                    self.math_expr(out, naga::MathFunction::Pow, abs_base, Some(exponent));
                if value % SQUARE_EXPONENT == 0.0 {
                    return Some(magnitude);
                }
                let zero = self.expr(out, naga::Expression::Literal(naga::Literal::F32(0.0)));
                let negative_base = self.binary(out, naga::BinaryOperator::Less, base, zero);
                let negative = self.expr(
                    out,
                    naga::Expression::Unary {
                        op: naga::UnaryOperator::Negate,
                        expr: magnitude,
                    },
                );
                return Some(self.select_expr(out, negative_base, negative, magnitude));
            }
            return Some(self.math_expr(out, naga::MathFunction::Pow, base, Some(exponent)));
        }
        None
    }

    fn pow_classify_runtime_exp(
        &mut self,
        out: &mut naga::Block,
        exponent: naga::Handle<naga::Expression>,
    ) -> (
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
    ) {
        let floor = self.math_expr(out, naga::MathFunction::Floor, exponent, None);
        let is_integer = self.binary(out, naga::BinaryOperator::Equal, exponent, floor);
        let half = self.expr(out, naga::Expression::Literal(naga::Literal::F32(HALF)));
        let abs_exponent = self.math_expr(out, naga::MathFunction::Abs, exponent, None);
        let scaled = self.binary(out, naga::BinaryOperator::Multiply, abs_exponent, half);
        let fraction = self.math_expr(out, naga::MathFunction::Fract, scaled, None);
        let is_odd = self.binary(out, naga::BinaryOperator::Equal, fraction, half);
        (is_integer, is_odd)
    }

    /// Whether the lowerer can prove `expr >= 0` without evaluating it.
    ///
    /// The sign-aware branch only repairs a negative base. A base that is
    /// already non-negative — `abs`, `sqrt`, `exp`, `length`, `max(x, 0)` —
    /// never takes it, so emitting it would only cost instructions. The check
    /// is deliberately shallow: it recognises the shapes the shader code
    /// produces, not arithmetic identities.
    fn known_non_negative(&self, expr: naga::Handle<naga::Expression>) -> bool {
        use naga::MathFunction as F;
        match &self.func.expressions[expr] {
            naga::Expression::Math { fun, arg, arg1, .. } => match fun {
                F::Abs | F::Sqrt | F::Exp | F::Fract | F::Length | F::Distance | F::Saturate => {
                    true
                }
                F::Max => {
                    self.non_negative_leaf(*arg)
                        || arg1.is_some_and(|handle| self.non_negative_leaf(handle))
                }
                F::Min => {
                    self.non_negative_leaf(*arg)
                        && arg1.is_some_and(|handle| self.non_negative_leaf(handle))
                }
                F::Clamp => arg1.is_some_and(|handle| self.non_negative_leaf(handle)),
                _ => false,
            },
            _ => self.non_negative_leaf(expr),
        }
    }

    /// The non-recursive part of [`Self::known_non_negative`].
    fn non_negative_leaf(&self, expr: naga::Handle<naga::Expression>) -> bool {
        use naga::MathFunction as F;
        match &self.func.expressions[expr] {
            naga::Expression::Literal(naga::Literal::F32(value)) => *value >= 0.0,
            naga::Expression::Math { fun, .. } => matches!(
                fun,
                F::Abs | F::Sqrt | F::Exp | F::Fract | F::Length | F::Distance | F::Saturate
            ),
            _ => false,
        }
    }
}
