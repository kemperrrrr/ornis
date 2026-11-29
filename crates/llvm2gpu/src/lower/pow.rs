//! Sign-aware `powf` lowering for the domain WGSL `pow` leaves undefined.
//!
//! WGSL only defines `pow(x, y)` for `x >= 0`; C's `powf` also signs an
//! integer power of a negative base, returns `NaN` for a non-integer one, and
//! returns `+inf` for `0` raised to a negative power. The lowering keeps the
//! builtin for the magnitude and selects the C result around it.

use super::lowerer::Lowerer;

/// C's canonical quiet `NaN`, returned for a negative base with a
/// non-integer exponent.
const CANONICAL_NAN_BITS: u32 = 0x7fc0_0000;

/// The `+inf` C returns for `0` raised to a negative power.
const POSITIVE_INFINITY_BITS: u32 = 0x7f80_0000;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// `powf` with the negative-base domain WGSL `pow` leaves undefined.
    ///
    /// For an integer exponent the sign is the exponent's parity and the
    /// magnitude is `pow(abs(x), y)`; a non-integer exponent gives the `NaN` C
    /// returns, and `0` raised to a negative power gives `+inf`. Signed zero,
    /// NaN payloads and overflow still follow the backend, not libm.
    pub(super) fn pow_call(
        &mut self,
        out: &mut naga::Block,
        base: naga::Handle<naga::Expression>,
        exponent: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let floor = self.math_expr(out, naga::MathFunction::Floor, exponent, None);
        let is_integer = self.binary(out, naga::BinaryOperator::Equal, exponent, floor);
        let half = self.expr(out, naga::Expression::Literal(naga::Literal::F32(0.5)));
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
        self.select_expr(out, zero_negative, infinity, with_nan)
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
