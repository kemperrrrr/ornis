//! Value and void calls: ABI import dispatch and argument decoding.

use super::MAX_UNIFORM_BYTES;
use super::UNIFORM_LANE_BYTES;
use super::VEC2_LANES;
use super::VEC3_LANES;
use super::emit::{const_u32, scalar};
use super::flow::loop_statement;
use super::helpers::{
    binary_math, derivative_axis, load_global, load_uniform, min_max, ternary_math, unary_math,
};
use super::lowerer::Lowerer;
use super::stage::IoValue;
use super::stage_io::INPUT_LANE_ARGS;
use super::texture::{Elem, TextureKind, compare_import, sample_import};
use crate::error::TranslateError;
use crate::parse::Operand;
use crate::symbol;
use ornis_gpu_abi::symbols as sym;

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
    /// Value-returning call: math or storage read / atomic add.
    /// Handle the void calls that are not ABI imports: a helper of this crate
    /// and the memory intrinsics. Returns whether the call was consumed.
    pub(crate) fn staged_void_call(
        &mut self,
        out: &mut naga::Block,
        callee: &str,
        args: &[Operand],
    ) -> Result<bool, TranslateError> {
        if self.builders.diverging.contains(callee) {
            // The panic path: the caller's own `unreachable` ends the
            // invocation, so the call itself has nothing to translate.
            return Ok(true);
        }
        if let Some(reason) = self.builders.skipped_helpers.get(callee) {
            return Err(TranslateError::UnsupportedType(format!(
                "`{callee}` cannot be lowered ({reason}); mark it `#[inline(always)]` so its body \
                 is compiled into the caller, or keep the pointer out of the helper's signature"
            )));
        }
        if let Some(helper) = self.builders.helpers.get(callee).copied() {
            if self.builders.barriered.contains(callee)
                && (self.divergent_depth > 0 || self.diverged)
            {
                return Err(TranslateError::UnsupportedType(format!(
                    "`{callee}` reaches workgroup_barrier and is called in divergent control flow: \
                     every invocation of a workgroup must reach a barrier together"
                )));
            }
            self.call_helper_void(out, helper, args)?;
            return Ok(true);
        }
        if symbol::imported(callee).starts_with("llvm.memset") {
            self.memset(out, args)?;
            return Ok(true);
        }
        if symbol::imported(callee).starts_with("llvm.memcpy") {
            self.memcpy(out, args)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(crate) fn call_value(
        &mut self,
        out: &mut naga::Block,
        callee: &str,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        // A libm math call is the operation itself: its software body is not
        // part of the shader, and it may well be outside the subset (f64,
        // integer tables). Recognise it before the helper table, because a
        // linked libm module defines the same name. A bare C spelling the
        // module itself defines is that function, not the C library.
        let owner = if self.builders.defined.contains(callee) {
            crate::libm::Owner::Defined
        } else {
            crate::libm::Owner::Imported
        };
        if let Some(call) = crate::libm::replacement(callee, owner) {
            return self.libm_call(out, call, args);
        }
        if let Some(reason) = self.builders.skipped_helpers.get(callee) {
            return Err(TranslateError::UnsupportedType(format!(
                "`{callee}` cannot be lowered ({reason}); mark it `#[inline(always)]` so its body \
                 is compiled into the caller, or keep the pointer out of the helper's signature"
            )));
        }
        if let Some(helper) = self.builders.helpers.get(callee).copied() {
            return self.call_helper(out, helper, args);
        }
        if symbol::imported(callee).starts_with("llvm.fptosi.sat") {
            if args.len() != 1 {
                return Err(TranslateError::unsupported());
            }
            let value = self.cast(out, &args[0], naga::ScalarKind::Sint)?;
            return Ok(self.bitcast_uint(out, value));
        }
        if symbol::imported(callee).starts_with("llvm.fptoui.sat") {
            if args.len() != 1 {
                return Err(TranslateError::unsupported());
            }
            return self.cast(out, &args[0], naga::ScalarKind::Uint);
        }
        if let Some(fun) = min_max(callee) {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            // `llvm.smin`/`smax` compare signed values; WGSL picks the
            // signed overload from the operand type.
            let signed = symbol::imported(callee).starts_with("llvm.smin")
                || symbol::imported(callee).starts_with("llvm.smax");
            let mut arg = self.operand(out, &args[0])?;
            let mut arg1 = self.operand(out, &args[1])?;
            if signed {
                arg = self.bitcast_sint(out, arg);
                arg1 = self.bitcast_sint(out, arg1);
            }
            let value = self.expr(
                out,
                naga::Expression::Math {
                    fun,
                    arg,
                    arg1: Some(arg1),
                    arg2: None,
                    arg3: None,
                },
            );
            return Ok(if signed {
                self.bitcast_uint(out, value)
            } else {
                value
            });
        }
        if symbol::imported(callee).starts_with("llvm.copysign") {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            return self.copysign(out, &args[0], &args[1]);
        }
        if symbol::imported(callee).starts_with("llvm.ctlz") {
            return self.bit_count(out, args, naga::MathFunction::CountLeadingZeros);
        }
        if symbol::imported(callee).starts_with("llvm.cttz") {
            return self.bit_count(out, args, naga::MathFunction::CountTrailingZeros);
        }
        if symbol::imported(callee).starts_with("llvm.ctpop") {
            return self.bit_count(out, args, naga::MathFunction::CountOneBits);
        }
        if symbol::imported(callee) == sym::GLOBAL_INVOCATION_LANE {
            return self.global_invocation_lane(out, args);
        }
        if symbol::imported(callee) == sym::VERTEX_INDEX {
            return self.vertex_index.ok_or_else(TranslateError::unsupported);
        }
        if symbol::imported(callee) == sym::INSTANCE_INDEX {
            return self.instance_index.ok_or_else(TranslateError::unsupported);
        }
        if symbol::imported(callee) == sym::LOCAL_INVOCATION_INDEX {
            return self.local_index.ok_or_else(TranslateError::unsupported);
        }
        if symbol::imported(callee) == sym::FRAGMENT_UV_LANE {
            return self.input_lane(
                out,
                0,
                args.first().ok_or_else(TranslateError::unsupported)?,
            );
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::VERTEX_INPUT_U32X4 {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            return self.input_word_lane(
                out,
                const_u32(&args[0])?,
                const_u32(&args[1])?,
                IoValue::U32x4,
            );
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::FRAGMENT_INPUT_U32
            || symbol::imported(callee) == ornis_gpu_abi::symbols::VERTEX_INPUT_U32
        {
            return self.input_word(const_u32(
                args.first().ok_or_else(TranslateError::unsupported)?,
            )?);
        }
        if symbol::imported(callee) == sym::VERTEX_INPUT_LANE
            || symbol::imported(callee) == sym::FRAGMENT_INPUT_LANE
        {
            if args.len() != INPUT_LANE_ARGS {
                return Err(TranslateError::unsupported());
            }
            return self.input_lane(out, const_u32(&args[0])?, &args[2]);
        }
        if symbol::imported(callee) == sym::FRAGMENT_POSITION_LANE {
            return self.fragment_position(out, args);
        }
        if symbol::imported(callee) == sym::WORKGROUP_ATOMIC_ADD_U32 {
            return self.workgroup_atomic_add(out, args);
        }
        if symbol::imported(callee) == sym::WORKGROUP_ATOMIC_LOAD_U32 {
            return self.workgroup_load(out, args, true);
        }
        if symbol::imported(callee) == sym::WORKGROUP_LOAD_U32 {
            return self.workgroup_load(out, args, false);
        }
        if let Some((shape, level)) = sample_import(callee) {
            return self.image_sample_lane(out, args, shape, level);
        }
        if let Some(shape) = compare_import(callee) {
            return self.image_sample_compare(out, args, shape);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_LOAD_2D_F32X4_SAMPLE {
            return self.texture_load_lane_sample(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_LOAD_2D_U32_SAMPLE {
            return self.texture_load_sample_of(out, args, TextureKind::Unsigned, None);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_LOAD_2D_F32_SAMPLE {
            return self.texture_load_sample_of(out, args, TextureKind::Depth, None);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_LOAD_2D_U32 {
            return self.texture_load_u32(out, args);
        }
        if symbol::imported(callee) == sym::TEXTURE_LOAD_2D_F32X4 {
            return self.texture_load_lane(out, args);
        }
        if symbol::imported(callee) == sym::TEXTURE_LOAD_2D_F32 {
            return self.texture_load_f32(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_WIDTH_2D_F32X4 {
            return self.texture_size(out, args, 0, TextureKind::Sampled);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::TEXTURE_HEIGHT_2D_F32X4 {
            return self.texture_size(out, args, 1, TextureKind::Sampled);
        }
        if symbol::imported(callee) == sym::TEXTURE_WIDTH_2D {
            return self.texture_size(out, args, 0, TextureKind::Depth);
        }
        if symbol::imported(callee) == sym::TEXTURE_HEIGHT_2D {
            return self.texture_size(out, args, 1, TextureKind::Depth);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_NESTED_VEC4_LANE {
            return self.uniform_nested_vec4_lane(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_NESTED_ARRAY_VEC4_LANE {
            return self.uniform_nested_array_vec4_lane(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_ARRAY_VEC4_LANE {
            return self.uniform_array_vec4_lane(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_NESTED_FIELD_F32 {
            return self.uniform_nested_field(out, args, ornis_gpu_abi::TYPE_TAG_F32);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_NESTED_FIELD_U32 {
            return self.uniform_nested_field(out, args, ornis_gpu_abi::TYPE_TAG_U32);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_FIELD_VEC4_PLANE_DOT {
            return self.uniform_plane_dot(out, args);
        }
        if symbol::imported(callee) == ornis_gpu_abi::symbols::UNIFORM_FIELD_VEC4_COMPONENT_F32 {
            return self.uniform_field_vec4_component(out, args);
        }
        if symbol::imported(callee) == sym::UNIFORM_FIELD_F32 {
            return self.uniform_field(out, args, ornis_gpu_abi::TYPE_TAG_F32);
        }
        if symbol::imported(callee) == sym::UNIFORM_FIELD_U32 {
            return self.uniform_field(out, args, ornis_gpu_abi::TYPE_TAG_U32);
        }
        if symbol::imported(callee) == sym::UNIFORM_READ_F32 {
            if args.len() != 4 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let len = const_u32(&args[2])?;
            if len == 0
                || len
                    .checked_mul(UNIFORM_LANE_BYTES)
                    .is_none_or(|b| b > MAX_UNIFORM_BYTES)
            {
                return Err(TranslateError::UnsupportedType(
                    "uniform array exceeds 64KiB".to_string(),
                ));
            }
            let index = self.operand(out, &args[3])?;
            let global = self.builders.uniform_global(group, binding, len);
            return load_uniform(&mut self.func, out, global, index);
        }
        if symbol::imported(callee) == sym::STORAGE_LEN_F32 {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::F32, false)?;
            let base = self.expr(out, naga::Expression::GlobalVariable(global));
            return Ok(self.expr(out, naga::Expression::ArrayLength(base)));
        }
        if symbol::imported(callee) == sym::STORAGE_LEN_U32 {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::U32, false)?;
            let base = self.expr(out, naga::Expression::GlobalVariable(global));
            return Ok(self.expr(out, naga::Expression::ArrayLength(base)));
        }
        if symbol::imported(callee) == sym::STORAGE_LEN_U32X4 {
            if args.len() != 2 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::Vec4U32, false)?;
            let base = self.expr(out, naga::Expression::GlobalVariable(global));
            return Ok(self.expr(out, naga::Expression::ArrayLength(base)));
        }
        if symbol::imported(callee) == sym::STORAGE_READ_U32_LANE {
            if args.len() != 4 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let index = self.operand(out, &args[2])?;
            let lane = const_u32(&args[3])?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::Vec4U32, false)?;
            let base = self.expr(out, naga::Expression::GlobalVariable(global));
            let chunk = self.expr(out, naga::Expression::Access { base, index });
            let pointer = self.expr(
                out,
                naga::Expression::AccessIndex {
                    base: chunk,
                    index: lane,
                },
            );
            return Ok(self.expr(out, naga::Expression::Load { pointer }));
        }
        if symbol::imported(callee) == sym::STORAGE_READ_F32 {
            let (group, binding, index) = self.storage_args(out, args, 3)?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::F32, false)?;
            return load_global(&mut self.func, out, global, index);
        }
        if symbol::imported(callee) == sym::STORAGE_READ_U32 {
            let (group, binding, index) = self.storage_args(out, args, 3)?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::U32, false)?;
            return load_global(&mut self.func, out, global, index);
        }
        if symbol::imported(callee) == sym::STORAGE_ATOMIC_ADD_U32 {
            if args.len() != 4 {
                return Err(TranslateError::unsupported());
            }
            let group = const_u32(&args[0])?;
            let binding = const_u32(&args[1])?;
            let index = self.operand(out, &args[2])?;
            let value = self.operand(out, &args[3])?;
            let global = self
                .builders
                .storage_global(group, binding, Elem::AtomicU32, true)?;
            let base = self.expr(out, naga::Expression::GlobalVariable(global));
            let pointer = self.expr(out, naga::Expression::Access { base, index });
            let ty = scalar(&mut self.builders.module, naga::ScalarKind::Uint);
            let result = self.func.expressions.append(
                naga::Expression::AtomicResult {
                    ty,
                    comparison: false,
                },
                naga::Span::default(),
            );
            out.push(
                naga::Statement::Atomic {
                    pointer,
                    fun: naga::AtomicFunction::Add,
                    value,
                    result: Some(result),
                },
                naga::Span::default(),
            );
            return Ok(result);
        }
        if let Some(axis) = derivative_axis(callee) {
            let expr = self.operand(out, &args[0])?;
            return Ok(self.expr(
                out,
                naga::Expression::Derivative {
                    axis,
                    ctrl: naga::DerivativeControl::None,
                    expr,
                },
            ));
        }
        // The SDK spells these `gpu_<op>_<shape>`; the hand-written IR of the
        // tests names the operation bare, so both are accepted.
        use ornis_gpu_abi::symbols as abi;
        if matches!(symbol::imported(callee), "cross3" | abi::GPU_CROSS3_LANE) {
            return self.cross3_lane(out, args);
        }
        if matches!(
            symbol::imported(callee),
            "normalize3" | abi::GPU_NORMALIZE3_LANE
        ) {
            return self.normalize3_lane(out, args);
        }
        if matches!(symbol::imported(callee), "dot2" | abi::GPU_DOT2_XY)
            && args.len() == VEC2_LANES as usize + VEC2_LANES as usize
        {
            let va = self.vec2_of(out, args, 0)?;
            let vb = self.vec2_of(out, args, VEC2_LANES)?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun: naga::MathFunction::Dot,
                    arg: va,
                    arg1: Some(vb),
                    arg2: None,
                    arg3: None,
                },
            ));
        }
        if matches!(symbol::imported(callee), "dot3" | abi::GPU_DOT3_XYZ)
            && args.len() == VEC3_LANES as usize + VEC3_LANES as usize
        {
            let va = self.vec3_of(out, args, 0)?;
            let vb = self.vec3_of(out, args, VEC3_LANES)?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun: naga::MathFunction::Dot,
                    arg: va,
                    arg1: Some(vb),
                    arg2: None,
                    arg3: None,
                },
            ));
        }
        if matches!(symbol::imported(callee), "length3" | abi::GPU_LENGTH3_XYZ)
            && args.len() == VEC3_LANES as usize
        {
            let va = self.vec3_of(out, args, 0)?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun: naga::MathFunction::Length,
                    arg: va,
                    arg1: None,
                    arg2: None,
                    arg3: None,
                },
            ));
        }
        if let Some(fun) = binary_math(callee, args.len()) {
            if fun == naga::MathFunction::Pow {
                return self.pow_call(out, &args[0], &args[1]);
            }
            let arg = self.operand(out, &args[0])?;
            let arg1 = self.operand(out, &args[1])?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun,
                    arg,
                    arg1: Some(arg1),
                    arg2: None,
                    arg3: None,
                },
            ));
        }
        if let Some(fun) = ternary_math(callee, args.len()) {
            let arg = self.operand(out, &args[0])?;
            let arg1 = self.operand(out, &args[1])?;
            let arg2 = self.operand(out, &args[2])?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun,
                    arg,
                    arg1: Some(arg1),
                    arg2: Some(arg2),
                    arg3: None,
                },
            ));
        }
        if args.len() == 1 {
            let Some(fun) = unary_math(callee) else {
                return Err(TranslateError::unsupported());
            };
            let arg = self.operand(out, &args[0])?;
            return Ok(self.expr(
                out,
                naga::Expression::Math {
                    fun,
                    arg,
                    arg1: None,
                    arg2: None,
                    arg3: None,
                },
            ));
        }
        Err(TranslateError::unsupported())
    }

    /// Lower one libm `f32` call to the WGSL builtin with the same meaning.
    fn libm_call(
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
    fn two_operands(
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

    /// C `fmodf`: the exact remainder `x - trunc(x / y) * y`.
    ///
    /// `x - y * trunc(x / y)` in `f32` is *not* that remainder: `x / y` rounds,
    /// so `trunc` sees a quotient off by a whole multiple of `y` whenever
    /// `|x / y|` exceeds `2^24` (`fmodf(1e8, 3)` would be `0`, C returns `1`),
    /// and `y = ±inf` divides to `0` and yields `NaN` where C returns `x`. The
    /// remainder is computed on the integer significands instead, which is
    /// exact for every finite input, so the result matches C bit for bit —
    /// including the sign of the zero (`fmodf(-0, y)` is `-0`).
    ///
    /// The shape follows musl and `libm::fmod`:
    ///
    /// 1. the cases C answers with `NaN` (`|x|` infinite or `NaN`, `|y|` `NaN`
    ///    or zero);
    /// 2. `|y| = inf`, or `|x| < |y|`, return `x` unchanged;
    /// 3. otherwise reduce `mₓ · 2^shift mod m_y` on the 24-bit significands,
    ///    a bounded number of bits at a time, and scale the remainder back by
    ///    `2^shift_y`.
    ///
    /// The reduction loops at most 37 times with a 7-bit step, which is what a
    /// bit-precise remainder costs when the backend has no instruction for it.
    /// The step is capped below eight because `r << k` has to stay inside the
    /// 32-bit word.
    fn fmod_call(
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

        // 2. `|y| = inf` (with finite `x`) and `|x| < |y|` both return `x`.
        let smaller = self.binary(out, naga::BinaryOperator::Less, x_abs, y_abs);
        let keep_x = self.binary(out, naga::BinaryOperator::LogicalOr, y_is_infinity, smaller);

        // 3. The significands: a normal number stores its leading one
        // implicitly, a subnormal does not. The exponent is the biased field
        // minus that implicit bit, so `|x| = mₓ · 2^eₓ` in both forms.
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
        let exponent_of = |lowerer: &mut Self, out: &mut naga::Block, exp, normal| {
            let field = lowerer.binary(out, naga::BinaryOperator::ShiftRight, exp, twenty_three);
            let bias = lowerer.select_expr(out, normal, one_word, zero_word);
            lowerer.binary(out, naga::BinaryOperator::Subtract, field, bias)
        };
        let x_shift = exponent_of(self, out, x_exp, x_normal);
        let y_shift = exponent_of(self, out, y_exp, y_normal);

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
        // Both factors are exact and the product is below `|y|`, so no
        // rounding — and no overflow — is possible.
        let remainder = self.load_local(out, remainder_var);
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
        let magnitude = self.binary(
            out,
            naga::BinaryOperator::Multiply,
            remainder_float,
            scale_float,
        );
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
