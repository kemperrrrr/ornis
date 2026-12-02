//! The exact IEEE 754 `fmodf` as described in the libm contract.
//!
//! Uses the musl integer reduction algorithm for bit-exact computation with C.

use super::emit::scalar;
use super::flow::loop_statement;
use super::lowerer::Lowerer;
use crate::error::TranslateError;
use crate::parse::Operand;

const SIGN_BIT: u32 = 1 << 31;
const EXPONENT_BITS: u32 = 0x7f80_0000;
const MANTISSA_MASK: u32 = 0x007f_ffff;
const IMPLICIT_BIT: u32 = 0x0080_0000;
const EXPONENT_SHIFT: u32 = 23;
const FMOD_STEP_BITS: u32 = 7;

impl<'a, 'b> Lowerer<'a, 'b> {
    pub(crate) fn fmod_call(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let (x, y) = self.two_operands(out, args)?;
        let u32_ty = scalar(&mut self.builders.module, naga::ScalarKind::Uint);
        let (x_sign, x_abs, y_abs) = self.fmod_classify(out, x, y);
        let (x_mantissa, y_mantissa, x_shift, y_shift) = self.fmod_unpack(out, x_abs, y_abs);
        let (invalid, keep_x) = self.fmod_checks(out, x_abs, y_abs);
        let shift_var = self.local_variable("fmod.shift", u32_ty);
        let remainder_var = self.local_variable("fmod.remainder", u32_ty);
        let divisor_var = self.local_variable("fmod.divisor", u32_ty);
        let first_remainder =
            self.binary(out, naga::BinaryOperator::Modulo, x_mantissa, y_mantissa);
        let first_shift = self.binary(out, naga::BinaryOperator::Subtract, x_shift, y_shift);
        let zero_word = self.u32_literal(out, 0);
        let invalid_or_keep = self.binary(out, naga::BinaryOperator::LogicalOr, invalid, keep_x);
        let initial_shift = self.select_expr(out, invalid_or_keep, zero_word, first_shift);
        self.store_local(out, shift_var, initial_shift);
        self.store_local(out, remainder_var, first_remainder);
        self.store_local(out, divisor_var, y_mantissa);
        self.fmod_reduction_loop(out, shift_var, remainder_var, divisor_var);
        let magnitude = self.fmod_scale_result(out, remainder_var, y_shift);
        let reduced = {
            let bits = self.as_word(out, magnitude);
            let signed = self.binary(out, naga::BinaryOperator::InclusiveOr, bits, x_sign);
            self.bitcast_float(out, signed)
        };
        let finite = self.select_expr(out, keep_x, x, reduced);
        let nan = self.float_bits(out, crate::libm::CANONICAL_NAN_BITS);
        Ok(self.select_expr(out, invalid, nan, finite))
    }

    fn fmod_classify(
        &mut self,
        out: &mut naga::Block,
        x: naga::Handle<naga::Expression>,
        y: naga::Handle<naga::Expression>,
    ) -> (
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
    ) {
        let sign_mask = self.u32_literal(out, SIGN_BIT);
        let magnitude_mask = self.u32_literal(out, !SIGN_BIT);
        let x_bits = self.as_word(out, x);
        let y_bits = self.as_word(out, y);
        let x_sign = self.binary(out, naga::BinaryOperator::And, x_bits, sign_mask);
        let x_abs = self.binary(out, naga::BinaryOperator::And, x_bits, magnitude_mask);
        let y_abs = self.binary(out, naga::BinaryOperator::And, y_bits, magnitude_mask);
        (x_sign, x_abs, y_abs)
    }

    fn fmod_unpack(
        &mut self,
        out: &mut naga::Block,
        x_abs: naga::Handle<naga::Expression>,
        y_abs: naga::Handle<naga::Expression>,
    ) -> (
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
    ) {
        let twenty_three = self.u32_literal(out, EXPONENT_SHIFT);
        let one_word = self.u32_literal(out, 1);
        let zero_word = self.u32_literal(out, 0);
        let implicit = self.u32_literal(out, IMPLICIT_BIT);
        let exp_mask = self.u32_literal(out, EXPONENT_BITS);
        let mantissa_mask = self.u32_literal(out, MANTISSA_MASK);
        let x_exp = self.binary(out, naga::BinaryOperator::And, x_abs, exp_mask);
        let y_exp = self.binary(out, naga::BinaryOperator::And, y_abs, exp_mask);
        let x_normal = self.binary(out, naga::BinaryOperator::GreaterEqual, x_exp, implicit);
        let y_normal = self.binary(out, naga::BinaryOperator::GreaterEqual, y_exp, implicit);
        let x_mantissa = {
            let field = self.binary(out, naga::BinaryOperator::And, x_abs, mantissa_mask);
            let with_implicit =
                self.binary(out, naga::BinaryOperator::InclusiveOr, field, implicit);
            self.select_expr(out, x_normal, with_implicit, x_abs)
        };
        let y_mantissa = {
            let field = self.binary(out, naga::BinaryOperator::And, y_abs, mantissa_mask);
            let with_implicit =
                self.binary(out, naga::BinaryOperator::InclusiveOr, field, implicit);
            self.select_expr(out, y_normal, with_implicit, y_abs)
        };
        let x_shift = {
            let field = self.binary(out, naga::BinaryOperator::ShiftRight, x_exp, twenty_three);
            let bias = self.select_expr(out, x_normal, one_word, zero_word);
            self.binary(out, naga::BinaryOperator::Subtract, field, bias)
        };
        let y_shift = {
            let field = self.binary(out, naga::BinaryOperator::ShiftRight, y_exp, twenty_three);
            let bias = self.select_expr(out, y_normal, one_word, zero_word);
            self.binary(out, naga::BinaryOperator::Subtract, field, bias)
        };
        (x_mantissa, y_mantissa, x_shift, y_shift)
    }

    fn fmod_checks(
        &mut self,
        out: &mut naga::Block,
        x_abs: naga::Handle<naga::Expression>,
        y_abs: naga::Handle<naga::Expression>,
    ) -> (
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
    ) {
        let zero_word = self.u32_literal(out, 0);
        let infinity_bits = self.u32_literal(out, EXPONENT_BITS);
        let x_not_finite = self.binary(
            out,
            naga::BinaryOperator::GreaterEqual,
            x_abs,
            infinity_bits,
        );
        let y_is_infinity = self.binary(out, naga::BinaryOperator::Equal, y_abs, infinity_bits);
        let y_nan = {
            let at_least_inf = self.binary(
                out,
                naga::BinaryOperator::GreaterEqual,
                y_abs,
                infinity_bits,
            );
            let not_infinity = self.negate(out, y_is_infinity);
            self.binary(
                out,
                naga::BinaryOperator::LogicalAnd,
                at_least_inf,
                not_infinity,
            )
        };
        let y_zero = self.binary(out, naga::BinaryOperator::Equal, y_abs, zero_word);
        let invalid = {
            let a = self.binary(out, naga::BinaryOperator::LogicalOr, x_not_finite, y_nan);
            self.binary(out, naga::BinaryOperator::LogicalOr, a, y_zero)
        };
        let smaller = self.binary(out, naga::BinaryOperator::Less, x_abs, y_abs);
        let keep_x = self.binary(out, naga::BinaryOperator::LogicalOr, y_is_infinity, smaller);
        (invalid, keep_x)
    }

    fn fmod_scale_result(
        &mut self,
        out: &mut naga::Block,
        remainder_var: naga::Handle<naga::LocalVariable>,
        y_shift: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let twenty_three = self.u32_literal(out, EXPONENT_SHIFT);
        let one_word = self.u32_literal(out, 1);
        let remainder = self.load_local(out, remainder_var);
        let scale_bits = {
            let small = self.binary(out, naga::BinaryOperator::Less, y_shift, twenty_three);
            let literal = self.binary(out, naga::BinaryOperator::ShiftLeft, one_word, y_shift);
            let exponent_field = self.u32_literal(out, EXPONENT_SHIFT - 1);
            let field = self.binary(out, naga::BinaryOperator::Subtract, y_shift, exponent_field);
            let field = self.binary(out, naga::BinaryOperator::ShiftLeft, field, twenty_three);
            self.select_expr(out, small, literal, field)
        };
        let remainder_float = self.word_to_float(out, remainder);
        let scale_float = self.bitcast_float(out, scale_bits);
        self.binary(
            out,
            naga::BinaryOperator::Multiply,
            remainder_float,
            scale_float,
        )
    }

    fn fmod_reduction_loop(
        &mut self,
        out: &mut naga::Block,
        shift_var: naga::Handle<naga::LocalVariable>,
        remainder_var: naga::Handle<naga::LocalVariable>,
        divisor_var: naga::Handle<naga::LocalVariable>,
    ) {
        let mut body = naga::Block::new();
        let shift = self.load_local(&mut body, shift_var);
        let zero = self.u32_literal(&mut body, 0);
        let finished = self.binary(&mut body, naga::BinaryOperator::Equal, shift, zero);
        let mut update = naga::Block::new();
        let step_limit = self.u32_literal(&mut update, FMOD_STEP_BITS);
        let step = self.math_expr(
            &mut update,
            naga::MathFunction::Min,
            shift,
            Some(step_limit),
        );
        let remainder = self.load_local(&mut update, remainder_var);
        let divisor = self.load_local(&mut update, divisor_var);
        let widened = self.binary(
            &mut update,
            naga::BinaryOperator::ShiftLeft,
            remainder,
            step,
        );
        let reduced = self.binary(&mut update, naga::BinaryOperator::Modulo, widened, divisor);
        self.store_local(&mut update, remainder_var, reduced);
        let left = self.binary(&mut update, naga::BinaryOperator::Subtract, shift, step);
        self.store_local(&mut update, shift_var, left);
        let mut accept = naga::Block::new();
        accept.push(naga::Statement::Break, naga::Span::default());
        body.push(
            naga::Statement::If {
                condition: finished,
                accept,
                reject: update,
            },
            naga::Span::default(),
        );
        out.push(loop_statement(body), naga::Span::default());
    }
}
