//! libm call helper functions extracted to reduce calls.rs size.

use super::lowerer::Lowerer;
use crate::error::TranslateError;
use crate::parse::Operand;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// Lower one libm `f32` call to the WGSL builtin with the same meaning.
    pub(super) fn libm_call(
        &mut self,
        out: &mut naga::Block,
        call: crate::libm::MathCall,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        use crate::libm::MathCall;
        use naga::MathFunction as F;
        let (fun, argc) = match call {
            MathCall::Sin => (F::Sin, 1),
            MathCall::Cos => (F::Cos, 1),
            MathCall::Tan => (F::Tan, 1),
            MathCall::Exp => (F::Exp, 1),
            MathCall::Log => (F::Log, 1),
            MathCall::Sqrt => (F::Sqrt, 1),
            MathCall::Floor => (F::Floor, 1),
            MathCall::Pow => (F::Pow, 2),
            MathCall::Atan2 => (F::Atan2, 2),
            // WGSL has no `fmod` builtin, and `x - y * trunc(x / y)` is not C's
            // remainder: the quotient rounds, so a large one comes back wrong
            // (`fmodf(1e8, 3)` would be `0`), `y = ±inf` gives `NaN` instead of
            // `x`, and the sign of a zero result is lost. The exact remainder is
            // computed from the bit patterns instead.
            MathCall::Fmod => return self.fmod_call(out, args),
        };
        if args.len() != argc {
            return Err(TranslateError::unsupported());
        }
        if fun == F::Pow {
            return self.pow_call(out, &args[0], &args[1]);
        }
        if fun == F::Atan2 {
            // See `libm`'s contract: the origin is documented, not repaired.
            let a = self.operand(out, &args[0])?;
            let b = self.operand(out, &args[1])?;
            return Ok(self.math_binary(out, F::Atan2, a, b));
        }
        let arg = self.operand(out, &args[0])?;
        let arg1 = if argc == 2 {
            Some(self.operand(out, &args[1])?)
        } else {
            None
        };
        Ok(self.expr(
            out,
            naga::Expression::Math {
                fun,
                arg,
                arg1,
                arg2: None,
                arg3: None,
            },
        ))
    }

    /// The two operands of a binary call, rejecting any other arity.
    pub(super) fn two_operands(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<
        (
            naga::Handle<naga::Expression>,
            naga::Handle<naga::Expression>,
        ),
        TranslateError,
    > {
        if args.len() != 2 {
            return Err(TranslateError::unsupported());
        }
        Ok((self.operand(out, &args[0])?, self.operand(out, &args[1])?))
    }
}
