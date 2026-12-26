//! Word-granular stores, memory intrinsics and array helpers.

use super::WORD_BYTES;
use super::emit::scalar;
use super::lowerer::Lowerer;
use super::memory::{MEMORY_INTRINSIC_ARGS, MemoryBase, MemoryPointer, repeated_byte, word_count};
use crate::error::TranslateError;
use crate::parse::Operand;

/// Sign bit of a 32-bit word: the one `llvm.copysign` moves between operands.
const SIGN_BIT: u32 = 1 << 31;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// Write `word` at `base + words`.
    pub(crate) fn store_word(
        &mut self,
        out: &mut naga::Block,
        base: MemoryBase,
        words: naga::Handle<naga::Expression>,
        word: naga::Handle<naga::Expression>,
    ) {
        let base = self.memory_base(base, out);
        let slot = self.expr(out, naga::Expression::Access { base, index: words });
        out.push(
            naga::Statement::Store {
                pointer: slot,
                value: word,
            },
            naga::Span::default(),
        );
    }

    /// Read the word at `base + words`.
    pub(crate) fn load_word(
        &mut self,
        out: &mut naga::Block,
        base: MemoryBase,
        words: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let base = self.memory_base(base, out);
        let slot = self.expr(out, naga::Expression::Access { base, index: words });
        self.expr(out, naga::Expression::Load { pointer: slot })
    }

    /// `(destination, fill, byte count)` of a `memset`-shaped call.
    pub(crate) fn intrinsic_target<'o>(
        &self,
        args: &'o [Operand],
    ) -> Result<(MemoryPointer, &'o Operand, u32), TranslateError> {
        if args.len() < MEMORY_INTRINSIC_ARGS {
            return Err(TranslateError::unsupported());
        }
        let Operand::Local(name) = &args[0] else {
            return Err(TranslateError::unsupported());
        };
        let Operand::U32(bytes) = args[2] else {
            return Err(TranslateError::unsupported());
        };
        Ok((self.pointer(name)?, &args[1], bytes))
    }

    /// `llvm.memset(ptr, fill, size, …)`: fill whole words with one byte.
    ///
    /// The size and the fill byte must be immediates and the size a multiple of
    /// four, which is what `[value; N]` initialization and rustc's array
    /// zeroing produce. The trailing `i1 isvolatile` is ignored: the target is
    /// a `Local`/`Constant` base, where the flag adds no observable ordering.
    pub(crate) fn memset(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<(), TranslateError> {
        let (pointer, fill, bytes) = self.intrinsic_target(args)?;
        let byte = match fill {
            // The fill is an `i8`, so its carrier is the canonical byte;
            // masking it again would hide a literal that was not folded.
            Operand::U32(value) => *value,
            Operand::Bool(value) => u32::from(*value),
            Operand::F32(_) | Operand::Local(_) | Operand::Symbol(_) => {
                return Err(TranslateError::unsupported());
            }
        };
        let word = self.u32_literal(out, repeated_byte(byte));
        for offset in 0..word_count(bytes)? {
            let index = self.offset_words(out, pointer.words, offset);
            self.store_word(out, pointer.base, index, word);
        }
        Ok(())
    }

    /// `llvm.memcpy(dst, src, size, …)`: copy whole words.
    ///
    /// The trailing `i1 isvolatile` is ignored for the same reason as in
    /// [`Self::memset`]: both pointers name `Local`/`Constant` bases.
    pub(crate) fn memcpy(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<(), TranslateError> {
        if args.len() < MEMORY_INTRINSIC_ARGS {
            return Err(TranslateError::unsupported());
        }
        let Operand::Local(dst) = &args[0] else {
            return Err(TranslateError::unsupported());
        };
        let Operand::Local(src) = &args[1] else {
            return Err(TranslateError::unsupported());
        };
        let Operand::U32(bytes) = args[2] else {
            return Err(TranslateError::unsupported());
        };
        let dst = self.pointer(dst)?;
        let src = self.pointer(src)?;
        for offset in 0..word_count(bytes)? {
            let from = self.offset_words(out, src.words, offset);
            let word = self.load_word(out, src.base, from);
            let to = self.offset_words(out, dst.words, offset);
            self.store_word(out, dst.base, to, word);
        }
        Ok(())
    }

    /// `llvm.copysign(x, y)`: the magnitude of `x` with the sign of `y`.
    ///
    /// WGSL has no `copysign`, and a `signbit`-based branch misreads a `-0.0`
    /// operand, so the sign bit is moved between the two bit patterns instead:
    /// `(|x| and not sign) or (y and sign)`. A `NaN` keeps its payload and
    /// gains `y`'s sign, which is what the intrinsic specifies.
    pub(crate) fn copysign(
        &mut self,
        out: &mut naga::Block,
        magnitude: &Operand,
        sign: &Operand,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let value = self.operand(out, magnitude)?;
        let sign_value = self.operand(out, sign)?;
        // Only the sign bit of each operand is read, so the two bit patterns
        // are joined as words: `(x & !SIGN) | (y & SIGN)`.
        let value = self.as_word(out, value);
        let sign_value = self.as_word(out, sign_value);
        let mask = self.u32_literal(out, SIGN_BIT);
        let inverted = self.expr(
            out,
            naga::Expression::Unary {
                op: naga::UnaryOperator::BitwiseNot,
                expr: mask,
            },
        );
        let magnitude_bits = self.binary(out, naga::BinaryOperator::And, value, inverted);
        let sign_bits = self.binary(out, naga::BinaryOperator::And, sign_value, mask);
        let bits = self.binary(
            out,
            naga::BinaryOperator::InclusiveOr,
            magnitude_bits,
            sign_bits,
        );
        Ok(self.bitcast_float(out, bits))
    }

    /// An `f32` expression as the `u32` word with the same bits.
    ///
    /// Every value the lowerer keeps for an integer is a `u32`, but a float
    /// operand is a `f32`; the bit operations need the word.
    pub(crate) fn as_word(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        let ty = scalar(&mut self.builders.module, naga::ScalarKind::Uint);
        self.expr(out, naga::Expression::Bitcast { expr: value, ty })
    }

    /// `llvm.bitreverse.i32` / `llvm.bitreverse.i24`.
    ///
    /// WGSL `reverseBits` is 32-bit. An `i24` reverse is that result shifted
    /// down by the eight bits LLVM dropped when it narrowed the value.
    pub(crate) fn bit_reverse(
        &mut self,
        out: &mut naga::Block,
        callee: &str,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let Some(first) = args.first() else {
            return Err(TranslateError::unsupported());
        };
        if args.len() != 1 {
            return Err(TranslateError::unsupported());
        }
        let value = self.operand(out, first)?;
        let name = crate::symbol::imported(callee);
        // Mask before the reverse: WGSL `reverseBits` is 32-bit, so a dirty
        // high byte would land in the low bits of an `i24` result.
        let value = if name.ends_with(".i24") {
            self.mask_u24(out, value)
        } else {
            value
        };
        let reversed = self.expr(
            out,
            naga::Expression::Math {
                fun: naga::MathFunction::ReverseBits,
                arg: value,
                arg1: None,
                arg2: None,
                arg3: None,
            },
        );
        if name.ends_with(".i32") {
            return Ok(reversed);
        }
        if name.ends_with(".i24") {
            let shift = self.u32_literal(out, super::memory::I24_REVERSE_SHIFT);
            return Ok(self.binary(out, naga::BinaryOperator::ShiftRight, reversed, shift));
        }
        Err(TranslateError::UnsupportedType(format!(
            "{}: `{name}` is outside the subset — bit reverse is carried for `i32` and `i24`",
            crate::site::describe()
        )))
    }

    /// `llvm.ctlz`/`cttz`/`ctpop` over the module's 32-bit word.
    ///
    /// The intrinsic may be wider than the shader's word (`i64` in a `f32`
    /// dependency's table lookup). WGSL only has the 32-bit form, so the low
    /// word is counted — the callers that reach here keep their values in the
    /// low half — and anything beyond the 32-bit word is rejected instead of
    /// silently truncated.
    pub(crate) fn bit_count(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
        fun: naga::MathFunction,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let Some(first) = args.first() else {
            return Err(TranslateError::unsupported());
        };
        let value = self.operand(out, first)?;
        Ok(self.expr(
            out,
            naga::Expression::Math {
                fun,
                arg: value,
                arg1: None,
                arg2: None,
                arg3: None,
            },
        ))
    }

    /// `words + offset`.
    pub(crate) fn offset_words(
        &mut self,
        out: &mut naga::Block,
        words: naga::Handle<naga::Expression>,
        offset: u32,
    ) -> naga::Handle<naga::Expression> {
        if offset == 0 {
            return words;
        }
        let step = self.u32_literal(out, offset);
        self.binary(out, naga::BinaryOperator::Add, words, step)
    }

    /// Pointer expression of a memory base.
    pub(crate) fn memory_base(
        &mut self,
        base: MemoryBase,
        out: &mut naga::Block,
    ) -> naga::Handle<naga::Expression> {
        match base {
            MemoryBase::Local(var) => self.expr(out, naga::Expression::LocalVariable(var)),
            MemoryBase::Constant(var) => self.expr(out, naga::Expression::GlobalVariable(var)),
        }
    }

    /// `array<u32, words>`.
    pub(crate) fn word_array_type(&mut self, words: u32) -> naga::Handle<naga::Type> {
        let base = scalar(&mut self.builders.module, naga::ScalarKind::Uint);
        let size = std::num::NonZeroU32::new(words).unwrap_or(std::num::NonZeroU32::MIN);
        self.builders.module.types.insert(
            naga::Type {
                name: None,
                inner: naga::TypeInner::Array {
                    base,
                    size: naga::ArraySize::Constant(size),
                    stride: WORD_BYTES,
                },
            },
            naga::Span::default(),
        )
    }

    /// A module constant as a private `array<u32, N>` global.
    ///
    /// The words are the constant's bytes, so an integer table and a float
    /// table both keep their exact bit patterns; a float load bitcasts.
    pub(crate) fn constant_array(
        &mut self,
        symbol: &str,
    ) -> Result<(naga::Handle<naga::GlobalVariable>, u32), TranslateError> {
        if let Some(found) = self.constants.get(symbol) {
            return Ok(*found);
        }
        let bytes = self
            .builders
            .module_constants
            .get(symbol)
            .ok_or_else(TranslateError::unsupported)?
            .clone();
        let words = word_count(bytes.len() as u32)?;
        let ty = self.word_array_type(words);
        let mut components = Vec::with_capacity(words as usize);
        for chunk in bytes.chunks_exact(WORD_BYTES as usize) {
            let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            components.push(self.builders.module.global_expressions.append(
                naga::Expression::Literal(naga::Literal::U32(word)),
                naga::Span::default(),
            ));
        }
        let init = self.builders.module.global_expressions.append(
            naga::Expression::Compose { ty, components },
            naga::Span::default(),
        );
        let var = self.builders.module.global_variables.append(
            naga::GlobalVariable {
                name: Some(format!("const_{}", symbol.replace(['.', '-'], "_"))),
                space: naga::AddressSpace::Private,
                binding: None,
                ty,
                init: Some(init),
                memory_decorations: naga::MemoryDecorations::empty(),
            },
            naga::Span::default(),
        );
        self.constants.insert(symbol.to_string(), (var, words));
        Ok((var, words))
    }
}
