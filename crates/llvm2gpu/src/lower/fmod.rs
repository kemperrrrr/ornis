//! The exact IEEE 754 `fmodf` as described in the libm contract.

use super::emit::scalar;
use super::flow::loop_statement;
use super::lowerer::Lowerer;
use crate::error::TranslateError;
use crate::parse::Operand;

/// Sign bit of an `f32`: the one bit `fmodf` copies from the dividend.
const SIGN_BIT: u32 = 1 << 31;

/// The `f32` exponent field: eight bits between the sign and the mantissa.
///
/// It is both the mask that extracts the exponent (`abs & EXPONENT_BITS`) and
/// the bit pattern of infinity (all exponent bits set, mantissa zero).
const EXPONENT_BITS: u32 = 0x7f80_0000;

/// The 23 stored mantissa bits, without the implicit leading one.
const MANTISSA_MASK: u32 = 0x007f_ffff;

/// The leading one bit a normal number does not store.
const IMPLICIT_BIT: u32 = 0x0080_0000;

/// Width of the exponent field, i.e. the shift that moves the sign bit out.
const EXPONENT_SHIFT: u32 = 23;

/// Bits folded into the remainder per loop iteration of `fmodf`'s reduction.
///
/// Seven keeps `r << k` inside the 32-bit word for a 24-bit remainder.
const FMOD_STEP_BITS: u32 = 7;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// The exact IEEE 754 `fmodf(x, y)` using the musl integer reduction algorithm.
    ///
    /// Returns `NaN` if `|x|` is infinite or NaN, or if `|y|` is NaN or zero.
    /// If `|y|` is infinite or `|x| < |y|`, returns `x`.
    /// Otherwise computes the remainder in significand space with a 7-bit loop,
    /// scales back to `|x|`'s exponent, and applies the dividend's sign.
    pub(crate) fn fmod_call(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let (x, y) = self.two_operands(out, args)?;
        let u32_ty = scalar(&mut self.builders.module, naga::ScalarKind::Uint);
        let sign_mask = self.u32_literal(out, SIGN_BIT);
        let magnitude_mask = self.u32_literal(out, !SIGN_BIT);
        let zero_word = self.u32_literal(out, 0);
        let one_word = self.u32_literal(out, 1);
        let twenty_three = self.u32_literal(out, EXPONENT_SHIFT);
        let infinity_bits = self.u32_literal(out, EXPONENT_BITS);
        let x_bits = self.as_word(out, x);
        let y_bits = self.as_word(out, y);
        let x_sign = self.binary(out, naga::BinaryOperator::And, x_bits, sign_mask);
        let x_abs = self.binary(out, naga::BinaryOperator::And, x_bits, magnitude_mask);
        let y_abs = self.binary(out, naga::BinaryOperator::And, y_bits, magnitude_mask);

        // 1. The `NaN` cases: `|x|` infinite or NaN, `|y|` NaN, or `y` zero.
        let invalid = self.fmod_classify_invalid(out, x_abs, y_abs, infinity_bits, zero_word);

        // 2. `|y| = inf` (with finite `x`) and `|x| < |y|` both return `x`.
        let keep_x = self.fmod_should_keep_x(out, x_abs, y_abs, infinity_bits);

        // 3. The significands: unpack exponent and mantissa fields.
        let (x_mantissa, y_mantissa, x_shift, y_shift) =
            self.fmod_unpack(out, x_abs, y_abs, twenty_three, one_word, zero_word);

        // The reduction state lives in locals: a loop body cannot define the
        // value it reads next iteration as an SSA expression.
        let shift_var = self.local_variable("fmod.shift", u32_ty);
        let remainder_var = self.local_variable("fmod.remainder", u32_ty);
        let divisor_var = self.local_variable("fmod.divisor", u32_ty);
        // `|x| >= |y| > 0` here, so the first remainder is defined and the
        // shift is non-negative.
        let first_remainder =
            self.binary(out, naga::BinaryOperator::Modulo, x_mantissa, y_mantissa);
        let first_shift = self.binary(out, naga::BinaryOperator::Subtract, x_shift, y_shift);
        self.store_local(out, shift_var, first_shift);
        self.store_local(out, remainder_var, first_remainder);
        self.store_local(out, divisor_var, y_mantissa);
        self.fmod_reduction_loop(out, shift_var, remainder_var, divisor_var);

        // 4. `r · 2^e_y`: the remainder is scaled back to `|x|`'s exponent.
        let remainder = self.load_local(out, remainder_var);
        let magnitude = self.fmod_scale_back(out, remainder, y_shift, twenty_three, one_word);

        // The sign bit is copied over: `r · 2^e_y` is positive, and a zero
        // remainder is `+0`, so the OR yields `±0` in the dividend's sign.
        let reduced = {
            let bits = self.as_word(out, magnitude);
            let signed = self.binary(out, naga::BinaryOperator::InclusiveOr, bits, x_sign);
            self.bitcast_float(out, signed)
        };

        let finite = self.select_expr(out, keep_x, x, reduced);
        let nan = self.float_bits(out, crate::libm::CANONICAL_NAN_BITS);
        Ok(self.select_expr(out, invalid, nan, finite))
    }

    /// Classify whether the fmod result should be NaN.
    ///
    /// Returns true if `|x|` is infinite or NaN, or if `|y|` is NaN or zero.
    fn fmod_classify_invalid(
        &mut self,
        out: &mut naga::Block,
        x_abs: naga::Handle<naga::Expression>,
        y_abs: naga::Handle<naga::Expression>,
        infinity_bits: naga::Handle<naga::Expression>,
        zero_word: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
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
        let a = self.binary(out, naga::BinaryOperator::LogicalOr, x_not_finite, y_nan);
        self.binary(out, naga::BinaryOperator::LogicalOr, a, y_zero)
    }

    /// Test whether the fmod result should return the dividend unchanged.
    ///
    /// Returns true if `|y|` is infinite or `|x| < |y|`.
    fn fmod_should_keep_x(
        &mut self,
        out: &mut naga::Block,
        x_abs: naga::Handle<naga::Expression>,
        y_abs: naga::Handle<naga::Expression>,
        infinity_bits: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let y_is_infinity = self.binary(out, naga::BinaryOperator::Equal, y_abs, infinity_bits);
        let smaller = self.binary(out, naga::BinaryOperator::Less, x_abs, y_abs);
        self.binary(out, naga::BinaryOperator::LogicalOr, y_is_infinity, smaller)
    }

    /// Unpack the exponent and mantissa fields of `x` and `y`.
    ///
    /// Returns `(x_mantissa, y_mantissa, x_shift, y_shift)` where the mantissas
    /// include the implicit leading one (for normal numbers) and the exponents
    /// are unbiased.
    fn fmod_unpack(
        &mut self,
        out: &mut naga::Block,
        x_abs: naga::Handle<naga::Expression>,
        y_abs: naga::Handle<naga::Expression>,
        twenty_three: naga::Handle<naga::Expression>,
        one_word: naga::Handle<naga::Expression>,
        zero_word: naga::Handle<naga::Expression>,
    ) -> (
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
        naga::Handle<naga::Expression>,
    ) {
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

        let x_shift =
            self.fmod_exponent_of(out, x_exp, x_normal, twenty_three, one_word, zero_word);
        let y_shift =
            self.fmod_exponent_of(out, y_exp, y_normal, twenty_three, one_word, zero_word);

        (x_mantissa, y_mantissa, x_shift, y_shift)
    }

    /// Extract the unbiased exponent from the exponent field.
    fn fmod_exponent_of(
        &mut self,
        out: &mut naga::Block,
        exp: naga::Handle<naga::Expression>,
        normal: naga::Handle<naga::Expression>,
        twenty_three: naga::Handle<naga::Expression>,
        one_word: naga::Handle<naga::Expression>,
        zero_word: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let field = self.binary(out, naga::BinaryOperator::ShiftRight, exp, twenty_three);
        let bias = self.select_expr(out, normal, one_word, zero_word);
        self.binary(out, naga::BinaryOperator::Subtract, field, bias)
    }

    /// Scale the remainder back to the original exponent.
    ///
    /// Computes `r · 2^e_y` where `r` is the remainde and `e_y` is the divisor's exponent.
    fn fmod_scale_back(
        &mut self,
        out: &mut naga::Block,
        remainder: naga::Handle<naga::Expression>,
        y_shift: naga::Handle<naga::Expression>,
        twenty_three: naga::Handle<naga::Expression>,
        one_word: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let scale_bits = {
            let small = self.binary(out, naga::BinaryOperator::Less, y_shift, twenty_three);
            // `2^k` as a literal exponent field while the field can hold it,
            // and as the exponent field alone once it cannot.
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

    /// `while shift != 0 { k = min(shift, 7); r = (r << k) % divisor; shift -= k }`
    ///
    /// The `u32` remainder of the significand walk that [`Self::fmod_call`]
    /// needs; `shift` counts the powers of two still to fold in.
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
