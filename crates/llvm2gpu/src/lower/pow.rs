//! Sign-aware `powf` lowering for the domain WGSL `pow` leaves undefined.
//!
//! WGSL only defines `pow(x, y)` for `x >= 0`; C's `powf` also signs an
//! integer power of a negative base, returns `NaN` for a non-integer one, and
//! returns `+inf` for `0` raised to a negative power. The lowering keeps the
//! builtin for the magnitude and selects the C result around it.
//!
//! The select is only emitted when the sign can vary at runtime: a constant
//! exponent is folded (`2.0` to `x * x`, the rest to a plain `pow`) and a base
//! proven non-negative is a plain `pow`.

use super::lowerer::Lowerer;
use crate::error::TranslateError;
use crate::parse::Operand;

/// C's canonical quiet `NaN`, returned for a negative base with a
/// non-integer exponent.
const CANONICAL_NAN_BITS: u32 = 0x7fc0_0000;

/// The `+inf` C returns for `0` raised to a negative power.
const POSITIVE_INFINITY_BITS: u32 = 0x7f80_0000;

/// The exponent lowered to multiplication instead of a builtin call.
const SQUARE_EXPONENT: f32 = 2.0;

/// The fractional part shared by every odd integer.
const HALF: f32 = 0.5;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// `powf` with the negative-base domain WGSL `pow` leaves undefined.
    ///
    /// A constant exponent never emits the runtime branch: `2.0` becomes
    /// `x * x`, every other constant stays a plain `pow`, and a base the
    /// lowerer can prove non-negative (`abs`, `sqrt`, `exp`, `max(x, 0)`) is
    /// plain too. Only a runtime exponent on a possibly-negative base gets the
    /// C parity handling below.
    ///
    /// For such an integer exponent the sign is the exponent's parity and the
    /// magnitude is `pow(abs(x), y)`; a non-integer exponent gives the `NaN` C
    /// returns, and `0` raised to a negative power gives `+inf`. Signed zero,
    /// NaN payloads and overflow still follow the backend, not libm.
    pub(super) fn pow_call(
        &mut self,
        out: &mut naga::Block,
        base: &Operand,
        exponent: &Operand,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let exponent_operand = exponent;
        let base = self.operand(out, base)?;
        let exponent = self.operand(out, exponent)?;
        // A constant exponent cannot change the sign of the result at runtime:
        // the C branch is either always taken or never taken. Emitting it would
        // expand every `powf(x, 2.0)` in a production shader. `x * x` is also
        // cheaper than the builtin and exact for finite `x`.
        if let Operand::F32(value) = exponent_operand {
            if *value == SQUARE_EXPONENT {
                return Ok(self.binary(out, naga::BinaryOperator::Multiply, base, base));
            }
            return Ok(self.math_expr(out, naga::MathFunction::Pow, base, Some(exponent)));
        }
        // A non-negative base has no negative-base domain for the branch to
        // repair; `max(dot, 0)` is the common PBR shape.
        if self.known_non_negative(base) {
            return Ok(self.math_expr(out, naga::MathFunction::Pow, base, Some(exponent)));
        }
        let floor = self.math_expr(out, naga::MathFunction::Floor, exponent, None);
        let is_integer = self.binary(out, naga::BinaryOperator::Equal, exponent, floor);
        let half = self.expr(out, naga::Expression::Literal(naga::Literal::F32(HALF)));
        let abs_exponent = self.math_expr(out, naga::MathFunction::Abs, exponent, None);
        let scaled = self.binary(out, naga::BinaryOperator::Multiply, abs_exponent, half);
        let fraction = self.math_expr(out, naga::MathFunction::Fract, scaled, None);
        let is_odd = self.binary(out, naga::BinaryOperator::Equal, fraction, half);
        let abs_base = self.math_expr(out, naga::MathFunction::Abs, base, None);
        let magnitude = self.math_expr(out, naga::MathFunction::Pow, abs_base, Some(exponent));
        let negative = self.expr(
            out,
            naga::Expression::Unary {
                op: naga::UnaryOperator::Negate,
                expr: magnitude,
            },
        );
        let signed = self.select_expr(out, is_odd, negative, magnitude);
        let zero = self.expr(out, naga::Expression::Literal(naga::Literal::F32(0.0)));
        let negative_base = self.binary(out, naga::BinaryOperator::Less, base, zero);
        let negative_integer = self.binary(
            out,
            naga::BinaryOperator::LogicalAnd,
            negative_base,
            is_integer,
        );
        let not_integer = self.expr(
            out,
            naga::Expression::Unary {
                op: naga::UnaryOperator::LogicalNot,
                expr: is_integer,
            },
        );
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

    /// One `naga::Expression::Math` node; the four AST fields are otherwise
    /// repeated at every call site.
    fn math_expr(
        &mut self,
        out: &mut naga::Block,
        fun: naga::MathFunction,
        arg: naga::Handle<naga::Expression>,
        arg1: Option<naga::Handle<naga::Expression>>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::Math {
                fun,
                arg,
                arg1,
                arg2: None,
                arg3: None,
            },
        )
    }

    /// One `naga::Expression::Select` node.
    fn select_expr(
        &mut self,
        out: &mut naga::Block,
        condition: naga::Handle<naga::Expression>,
        accept: naga::Handle<naga::Expression>,
        reject: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::Select {
                condition,
                accept,
                reject,
            },
        )
    }
}
