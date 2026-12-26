//! Textual LLVM IR -> small AST covering the spike-B subset.
//!
//! The parser accepts the shape stable `rustc` emits for a scalar compute
//! kernel after `SROA`: basic blocks, `phi`, conditional/unconditional
//! branches, scalar arithmetic/comparisons, and `ornis_gpu` ABI calls.
//! `phi`/`br` are structured by the lowerer into Naga `If`/`Loop`; linear
//! memory (`load`, `store`, `getelementptr`) and unsupported opcodes are
//! rejected with `Unsupported`, so an unknown shape never silently becomes
//! a wrong shader.

use crate::error::TranslateError;

/// One LLVM operation result name without the leading `%`.
pub(super) type Name = String;

/// A local name after inlining's renaming and parameter substitution.
fn namespaced(
    name: &str,
    prefix: &str,
    subst: &std::collections::HashMap<String, Operand>,
) -> Result<String, TranslateError> {
    match subst.get(name) {
        Some(Operand::Local(replacement)) => Ok(replacement.clone()),
        // A name is required here — the caller is rewriting a `ptr` operand, or
        // the destination of an instruction — so a constant argument has
        // nowhere to go. `Operand` positions substitute the constant itself.
        Some(other) => Err(TranslateError::UnsupportedType(format!(
            "`{name}` is used as a pointer inside the inlined helper but was called with {other:?}: \
             a pointer has to be a local or a global, and inlining cannot carry a constant address"
        ))),
        None => Ok(format!("{prefix}{name}")),
    }
}

/// A scalar operand: a `%local` or a literal.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Operand {
    /// `%x` without the percent sign.
    Local(Name),
    /// Float literal.
    F32(f32),
    /// Unsigned integer literal.
    U32(u32),
    /// Iota of one bit.
    Bool(bool),
    /// A module symbol (`@alloc_…`, a string constant).
    ///
    /// It only appears as the location argument of a panic call, which the
    /// translator drops: a shader has no diagnostic buffer to write it to.
    Symbol(String),
}

/// Value type of an operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ty {
    /// `float`.
    Float,
    /// `i32`.
    I32,
    /// `i8`.
    ///
    /// A byte value is carried as one 32-bit word whose upper bits are zero,
    /// so `-1i8` is `0xFF` here, not `0xFFFF_FFFF`. Arithmetic on it is
    /// rejected: only [`Instr::Cast`], `phi`, `select`, calls, returns, and
    /// `switch` carry the type.
    I8,
    /// `i24`.
    ///
    /// LLVM emits this width when it bit-reverses a value whose high bits it
    /// proved zero (the Van der Corput radical inverse of a small index). The
    /// 24-bit value is carried as a zero-extended word, like [`Ty::I8`].
    I24,
    /// `i1`.
    I1,
    /// A literal `{ float, float }` aggregate.
    ///
    /// It is one SSA value in the IR — a helper's return type, or the result of
    /// `insertvalue` — and lowers to a struct of two `f32` fields. Other
    /// literal structs stay outside the subset: every member would need a type
    /// of its own, and no kernel or `no_std` dependency has produced one yet.
    FloatPair,
    /// `void`.
    Void,
    /// `ptr` (pointer, opaque).
    Ptr,
}

/// Where a pointer value starts.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum PtrBase {
    /// A module-level constant, by symbol name without `@`.
    Global(String),
    /// A local `alloca`, by SSA name.
    Local(Name),
}

/// One internal constant the module indexes through memory.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct GlobalConst {
    /// Symbol name without `@`.
    pub(super) name: String,
    /// Raw contents, little-endian.
    pub(super) bytes: Vec<u8>,
}

/// The integer-width change one [`Instr::Cast`] performs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CastOp {
    /// `zext`: fill the wider word with zeros.
    Zext,
    /// `sext`: fill the wider word with the sign bit.
    Sext,
    /// `trunc`: keep the low bits.
    Trunc,
}

/// One supported instruction.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Instr {
    /// `fadd float %a, %b`
    FAdd { dst: Name, a: Operand, b: Operand },
    /// `fmul float %a, %b`
    FMul { dst: Name, a: Operand, b: Operand },
    /// `fsub float %a, %b`
    FSub { dst: Name, a: Operand, b: Operand },
    /// `fdiv float %a, %b`
    FDiv { dst: Name, a: Operand, b: Operand },
    /// `fneg float %a`
    FNeg { dst: Name, a: Operand },
    /// `add i32 %a, %b`
    Add { dst: Name, a: Operand, b: Operand },
    /// `sub i32 %a, %b`
    Sub { dst: Name, a: Operand, b: Operand },
    /// `mul i32 %a, %b`
    Mul { dst: Name, a: Operand, b: Operand },
    /// `udiv i32 %a, %b`
    UDiv { dst: Name, a: Operand, b: Operand },
    /// `sdiv i32 %a, %b`
    SDiv { dst: Name, a: Operand, b: Operand },
    /// `urem i32 %a, %b`
    URem { dst: Name, a: Operand, b: Operand },
    /// `srem i32 %a, %b`
    SRem { dst: Name, a: Operand, b: Operand },
    /// `and i32 %a, %b`
    And { dst: Name, a: Operand, b: Operand },
    /// `or i32 %a, %b`
    Or { dst: Name, a: Operand, b: Operand },
    /// `xor i1 %a, %b` / `xor i32 %a, %b`.
    ///
    /// The type decides the meaning: `i1` is a boolean xor, which WGSL spells
    /// as `!`/`!=`, every wider integer one is bitwise.
    Xor {
        dst: Name,
        ty: Ty,
        a: Operand,
        b: Operand,
    },
    /// `shl i32 %a, %b`
    Shl { dst: Name, a: Operand, b: Operand },
    /// `lshr i32 %a, %b`
    LShr { dst: Name, a: Operand, b: Operand },
    /// `ashr i32 %a, %b`
    AShr { dst: Name, a: Operand, b: Operand },
    /// `fcmp <pred> float %a, %b`
    Fcmp {
        dst: Name,
        pred: String,
        a: Operand,
        b: Operand,
    },
    /// `icmp <pred> i32 %a, %b`
    Icmp {
        dst: Name,
        pred: String,
        a: Operand,
        b: Operand,
    },
    /// `select i1 %c, float %a, float %b`
    Select {
        dst: Name,
        /// Type of the selected values: the IR spells it on the operands, and
        /// it is what a value spilled out of a loop needs.
        ty: Ty,
        c: Operand,
        a: Operand,
        b: Operand,
    },
    /// `uitofp i32 %a to float` / `uitofp i8 %a to float`.
    Uitofp { dst: Name, from: Ty, a: Operand },
    /// `sitofp i32 %a to float` — the value is a two's-complement integer.
    Sitofp { dst: Name, from: Ty, a: Operand },
    /// `fptoui float %a to i32` / `fptoui float %a to i8`.
    Fptoui { dst: Name, to: Ty, a: Operand },
    /// `fptosi float %a to i32` / `fptosi float %a to i8`. The result keeps
    /// its two's-complement bits and is canonicalized to the byte for `i8`.
    Fptosi { dst: Name, to: Ty, a: Operand },
    /// `bitcast i32 %a to float` / `bitcast float %a to i32`
    Bitcast {
        dst: Name,
        from: Ty,
        to: Ty,
        a: Operand,
    },
    /// `zext i8 %a to i32` / `sext i8 %a to i32` / `trunc i32 %a to i8`.
    Cast {
        dst: Name,
        op: CastOp,
        from: Ty,
        to: Ty,
        a: Operand,
    },
    /// `freeze i32 %a` — LLVM's promise that the value is stable.
    ///
    /// Every value the translator reads is already treated that way, so the
    /// instruction is the operand itself. The type travels with it because a
    /// value that crosses a loop still has to be spilled at its width.
    Freeze { dst: Name, ty: Ty, a: Operand },
    /// `call float @name(...)`
    Call {
        dst: Name,
        /// Result type the IR spells on the call (`call float @x`,
        /// `call noundef i32 @y`). It used to be guessed from the callee's
        /// name, so an intrinsic the list did not know was taken for `f32`.
        ty: Ty,
        callee: String,
        args: Vec<Operand>,
    },
    /// `call void @name(...)` without assignment.
    CallVoid { callee: String, args: Vec<Operand> },
    /// `ret float %a` (kept only for single-block compatibility; actual
    /// function exit is the block terminator)
    Ret { a: Operand },
    /// `ret void`
    RetVoid,
    /// `%x = phi float [ %a, %pred1 ], [ %b, %pred2 ]`
    Phi {
        dst: Name,
        ty: Ty,
        incoming: Vec<(Operand, String)>,
    },
    /// `%p = alloca [4 x float], align 4` — `bytes` is the allocation size.
    ///
    /// The allocation becomes a private array of 4-byte words; `bytes` is
    /// therefore a multiple of four.
    Alloca { dst: Name, bytes: u32 },
    /// `%p = getelementptr <ty>, ptr <base>, i32 <index>`.
    ///
    /// `stride` is the size of `<ty>` in bytes, so the pointer moves
    /// `index * stride` bytes. An aggregate type with an unknown layout is
    /// rejected at parse time.
    GetElementPtr {
        dst: Name,
        base: PtrBase,
        stride: u32,
        index: Operand,
    },
    /// `%x = load float, ptr %p`
    Load { dst: Name, ptr: Name, ty: Ty },
    /// `store float %v, ptr %p`
    Store { ptr: Name, value: Operand, ty: Ty },
    /// `%x = extractvalue { float, float } %pair, 0`
    ///
    /// The aggregate is an SSA value; the lowerer reads the member out of it
    /// with a naga `AccessIndex`, which is a value expression for a struct as
    /// well as for a vector.
    ExtractValue {
        dst: Name,
        aggregate: Operand,
        index: u32,
    },
    /// `%x = insertvalue { float, float } %pair, float %v, 1`
    ///
    /// `aggregate` is `None` for the `undef`/`poison`/`zeroinitializer`
    /// base rustc prints before the first field is inserted: those members are
    /// zero, exactly what `parse_typed_operand` already picks for scalars.
    InsertValue {
        dst: Name,
        aggregate: Option<Operand>,
        value: Operand,
        index: u32,
    },
}

/// Block terminator.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Terminator {
    /// Return with optional scalar value.
    Ret(Option<Operand>),
    /// Unconditional branch to a label.
    BrUncond(String),
    /// Conditional branch.
    BrCond {
        cond: Operand,
        true_label: String,
        false_label: String,
    },
    /// `unreachable`: the panic path of the kernel.
    ///
    /// The path is undefined behaviour in LLVM; the translator ends it with a
    /// `return` instead of pretending it cannot happen.
    Unreachable,
    /// `switch i32 %x, label %default [ i32 0, label %a i32 1, label %b ]`
    ///
    /// The selector is an `i32` — or an `i8`, which `libm` uses for the sign
    /// of a comparison — carried as a `u32` or a byte of one. Case values keep
    /// the same representation: the low byte for `i8`, so `i8 -1` is `255`.
    Switch {
        /// Width of the selector and its case values.
        ty: Ty,
        /// Value the switch dispatches on.
        selector: Operand,
        /// Label taken when no case matches.
        default: String,
        /// Case value and its label, in IR order.
        cases: Vec<(u32, String)>,
    },
}

/// One basic block.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BasicBlock {
    /// Label without the trailing `:` (e.g. `start`, `bb2`).
    pub(super) label: String,
    /// Instructions before the terminator (including `phi` at the head).
    pub(super) instrs: Vec<Instr>,
    /// Terminator; `None` until closed (fallthrough to next block).
    pub(super) term: Terminator,
}

/// One LLVM function definition.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LlvmFunc {
    /// Function name without `@`.
    pub(super) name: String,
    /// Ret type: `float` or `void`.
    pub(super) ret_ty: Ty,
    /// Parameters: (type, name without `%`).
    pub(super) params: Vec<(Ty, Name)>,
    /// Basic blocks in declaration order.
    pub(super) blocks: Vec<BasicBlock>,
    /// Module-level constants the function can index.
    pub(super) globals: Vec<GlobalConst>,
}

impl LlvmFunc {
    /// A hash of the definition that survives a rebuild's crate hashes.
    ///
    /// Two symbols can normalize to one WGSL name when they differ only in a
    /// disambiguator: two versions of a crate, or two monomorphizations of one
    /// generic in the legacy scheme. The body, not the symbol, is the stable
    /// difference. The hash walks the parsed definition itself: `Debug` output
    /// is a formatting detail of `std`, and a toolchain that changed it would
    /// silently renumber every collision suffix and with it the emitted
    /// artifacts. Call targets are normalised before they are folded in, so a
    /// callee's environment hash cannot leak back into the result. Name
    /// collisions on top of equal bodies are resolved by the caller with an
    /// ordinal.
    pub(crate) fn stable_fingerprint(&self) -> u64 {
        let mut hash = crate::render::FNV_OFFSET_BASIS;
        hash = crate::render::fnv_hash_str(hash, crate::render::ty_tag(self.ret_ty));
        for (ty, name) in &self.params {
            hash = crate::render::fnv_hash_str(hash, crate::render::ty_tag(*ty));
            hash = crate::render::fnv_hash_str(hash, name);
        }
        hash = crate::render::fnv_hash_u32(hash, self.blocks.len() as u32);
        for block in &self.blocks {
            hash = crate::render::fnv_hash_str(hash, &block.label);
            hash = crate::render::fnv_hash_u32(hash, block.instrs.len() as u32);
            for instr in &block.instrs {
                // `Operand::Symbol` and `Call` callees carry the callee's
                // environment hash; `normalized_render` replaces it so two
                // builds of one crate fingerprint the same.
                hash = crate::render::fnv_hash_str(hash, &crate::render::normalized_render(instr));
            }
            hash = crate::render::fnv_hash_str(hash, &block.term.label());
        }
        hash = crate::render::fnv_hash_u32(hash, self.globals.len() as u32);
        for global in &self.globals {
            hash = crate::render::fnv_hash_str(hash, &global.name);
            hash = crate::render::fnv_hash_u32(hash, global.bytes.len() as u32);
            for byte in &global.bytes {
                hash = crate::render::fnv_hash_byte(hash, *byte);
            }
        }
        hash
    }
}

/// Everything one module's functions say about themselves.
pub(super) struct Module {
    /// Functions that parsed, entries and helpers alike.
    pub(super) funcs: Vec<LlvmFunc>,
    /// Functions outside the subset and why, so a call can name the fix.
    pub(super) skipped: Vec<(String, String)>,
    /// Declared functions LLVM marks `noreturn` (the panic shims).
    pub(super) noreturn: Vec<String>,
    /// Stage entries whose body did not parse, with the failure.
    ///
    /// One unreadable entry must not hide the entries next to it: the caller
    /// tries every one and reports these per function.
    pub(super) entry_errors: Vec<(String, TranslateError)>,
}

/// Parse every function the module defines, entries and helpers alike.
///
/// A helper the kernel calls is lowered into the same Naga module; one that is
/// outside the subset is skipped here, with the reason, and only reported if a
/// kernel calls it. A module with no function at all is not an error: a crate
/// whose every function is `#[inline(always)]` legitimately emits one, and a
/// linked closure may hold several.
pub(super) fn parse_module(text: &str) -> Result<Module, TranslateError> {
    let globals = parse_globals(text);
    let mut module = parse_header(text, &globals)?;
    module.noreturn = parse_noreturn(text);
    Ok(module)
}

/// Names of declared functions LLVM marks `noreturn`.
///
/// Rust's panic shims are external declarations with a `ptr` argument, so the
/// translator cannot lower them; `noreturn` is what says a call never comes
/// back, which is enough to drop the call and let the caller's `unreachable`
/// end the invocation.
fn parse_noreturn(text: &str) -> Vec<String> {
    let groups: Vec<(&str, bool)> = text
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("attributes #")?;
            let (group, body) = rest.split_once('=')?;
            Some((group.trim(), body.contains("noreturn")))
        })
        .collect();
    text.lines()
        .filter(|line| line.trim_start().starts_with("declare "))
        .filter_map(|line| {
            let name = line.find('@').map(|at| &line[at + 1..])?;
            let name = name.split('(').next()?.trim().trim_matches('"').to_string();
            let inline = line.rsplit(')').next().unwrap_or("").contains("noreturn");
            let group = line
                .split_whitespace()
                .last()
                .and_then(|last| last.strip_prefix('#'))
                .and_then(|id| groups.iter().find(|(group, _)| *group == id))
                .is_some_and(|(_, noreturn)| *noreturn);
            (inline || group).then_some(name)
        })
        .collect()
}

/// Whether `name` is a shader entry point rather than a helper.
pub(super) fn is_entry(name: &str) -> bool {
    let prefixes = [
        ornis_gpu_abi::symbols::CS_MAIN,
        ornis_gpu_abi::symbols::VS_MAIN,
        ornis_gpu_abi::symbols::FS_MAIN,
    ];
    prefixes.iter().any(|prefix| name.starts_with(prefix))
}

/// Decode one `c"…"` LLVM byte string, escapes included.
fn decode_byte_string(line: &str) -> Option<Vec<u8>> {
    let rest = line.strip_prefix("c\"")?;
    let mut bytes = Vec::new();
    let mut chars = rest.bytes();
    loop {
        match chars.next()? {
            b'"' => return Some(bytes),
            b'\\' => {
                let high = chars.next()?;
                let low = chars.next()?;
                let text = [high, low];
                let text = core::str::from_utf8(&text).ok()?;
                bytes.push(u8::from_str_radix(text, HEX_RADIX).ok()?);
            }
            byte => bytes.push(byte),
        }
    }
}

/// Decode a `[N x float]` initializer into little-endian bytes.
///
/// LLVM prints a float constant either as a decimal literal or as a 16-digit
/// hexadecimal double whose value is exactly representable as `f32`; the
/// switch tables rustc emits use the hexadecimal form.
fn decode_float_array(tail: &str) -> Option<Vec<u8>> {
    let type_start = tail.find('[')?;
    let type_end = tail[type_start..].find(']')? + type_start;
    let (count, element) = tail[type_start + 1..type_end].trim().split_once(" x ")?;
    if element.trim() != "float" {
        return None;
    }
    let count: usize = count.trim().parse().ok()?;
    let values_start = tail[type_end + 1..].find('[')? + type_end + 1;
    let values_end = tail[values_start..].find(']')? + values_start;
    let mut bytes = Vec::with_capacity(count * core::mem::size_of::<f32>());
    let mut parsed = 0;
    for value in tail[values_start + 1..values_end].split(',') {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        let (ty, literal) = value.split_once(' ')?;
        if ty != "float" {
            return None;
        }
        bytes.extend_from_slice(&decode_float(literal.trim())?.to_le_bytes());
        parsed += 1;
    }
    (parsed == count).then_some(bytes)
}

/// One LLVM float literal: decimal or a hexadecimal double bit pattern.
fn decode_float(text: &str) -> Option<f32> {
    match text.strip_prefix("0x") {
        Some(bits) => Some(f64::from_bits(u64::from_str_radix(bits, HEX_RADIX).ok()?) as f32),
        None => text.parse().ok(),
    }
}

/// Module-level constants that hold a byte initializer.
fn parse_globals(text: &str) -> Vec<GlobalConst> {
    let mut globals = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix('@') else {
            continue;
        };
        let Some((name, tail)) = rest.split_once('=') else {
            continue;
        };
        if !tail.contains("constant ") {
            continue;
        }
        let bytes = match line.find("c\"") {
            Some(start) => decode_byte_string(&line[start..]),
            None => decode_float_array(tail),
        };
        let Some(bytes) = bytes else {
            continue;
        };
        globals.push(GlobalConst {
            name: name.trim().trim_matches('"').to_string(),
            bytes,
        });
    }
    globals
}

/// Parse every `define ... { ... }` block.
///
/// A function outside the subset is skipped; the reason is kept so a call that
/// reaches it can report it. An entry that does not parse is recorded in
/// [`Module::entry_errors`] rather than failing the module: its siblings still
/// translate, and the closure reports the failure against the entry's name.
fn parse_header(text: &str, globals: &[GlobalConst]) -> Result<Module, TranslateError> {
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    let mut entry_errors = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if !trimmed.starts_with("define") {
            continue;
        }
        // The body is read first: it has to be consumed even when the header
        // is outside the subset.
        let mut body = Vec::new();
        loop {
            let Some(inner) = lines.next() else {
                return Err(TranslateError::Parse("unterminated function".to_string()));
            };
            if inner.trim() == "}" {
                break;
            }
            body.push(inner.to_string());
        }
        let parsed = parse_define_header(trimmed)
            .and_then(|(name, ret_ty, params)| parse_body(&name, ret_ty, &params, &body, globals));
        match parsed {
            Ok(func) => out.push(func),
            // An entry that does not parse is recorded, not returned: a module
            // can carry several entries, and one unreadable body must not hide
            // the ones before it. The closure translates the rest and reports
            // this failure against the entry it belongs to.
            Err(error) if is_entry(&define_name(trimmed)) => {
                entry_errors.push((define_name(trimmed), error));
            }
            Err(error) => skipped.push((define_name(trimmed), error.to_string())),
        }
    }
    Ok(Module {
        funcs: out,
        skipped,
        noreturn: Vec::new(),
        entry_errors,
    })
}

/// One terminator line, joining a `switch` case list that spans lines.
///
/// The list has to reach the parser as one line: rustc prints one `case` per
/// line and the closing `]` on the last one.
fn collect_terminator<'a>(
    first: &str,
    lines: &mut impl Iterator<Item = &'a String>,
) -> Result<String, TranslateError> {
    let mut term_line = first.to_string();
    if !term_line.starts_with("switch ") {
        return Ok(term_line);
    }
    while !term_line.contains(']') {
        let Some(next) = lines.next() else {
            return Err(TranslateError::Parse("unterminated switch".to_string()));
        };
        term_line.push(' ');
        term_line.push_str(next.split(';').next().unwrap_or("").trim());
    }
    Ok(term_line)
}

/// Parse one function body: blocks, instructions, and terminators.
/// Close a basic block: its label, the instructions collected so far, its term.
fn closed_block(label: String, instrs: Vec<Instr>, term: Terminator) -> BasicBlock {
    BasicBlock {
        label,
        instrs,
        term,
    }
}

fn parse_body(
    name: &str,
    ret_ty: Ty,
    params: &[(Ty, Name)],
    body: &[String],
    globals: &[GlobalConst],
) -> Result<LlvmFunc, TranslateError> {
    let mut blocks: Vec<BasicBlock> = Vec::new();
    let mut cur_label = "start".to_string();
    let mut cur_instrs: Vec<Instr> = Vec::new();
    let mut cur_term: Option<Terminator> = None;
    let mut saw_ret = false;
    let mut lines = body.iter();
    crate::site::enter_function(name);
    while let Some(line) = lines.next() {
        // Strip an inline comment (`; preds = %a, %b`) before parsing.
        let inner = line.split(';').next().unwrap_or("").trim();
        if inner.is_empty() {
            continue;
        }
        crate::site::enter_instruction(inner);
        // A basic-block label.
        if inner.ends_with(':') && !inner.contains('=') {
            crate::site::enter_block(inner.trim_end_matches(':'));
            // Close previous block if needed.
            if let Some(term) = cur_term.take() {
                // previous block already terminated; start new
                let instrs = std::mem::take(&mut cur_instrs);
                blocks.push(closed_block(cur_label.clone(), instrs, term));
            } else if !cur_instrs.is_empty() {
                // Fallthrough without explicit terminator: synthesize ret.
                return Err(TranslateError::unsupported());
            }
            cur_label = inner.trim_end_matches(':').to_string();
            continue;
        }
        let term_line = collect_terminator(inner, &mut lines)?;
        // Normalize once for the whole body pass: both parsers below see the
        // same text, and no instruction form gets a second scanner path.
        let normalized = strip_default_address_spaces(&term_line)?;
        if let Some(term) = parse_term(&normalized)? {
            cur_term = Some(term);
            // `unreachable` ends a path just like `ret`: the panic shim is a
            // function whose only terminator is `unreachable`.
            saw_ret |= matches!(cur_term, Some(Terminator::Ret(_) | Terminator::Unreachable));
            // Terminator closes the block; the next label begins a new one.
            continue;
        }
        if let Some(instr) = parse_instr(&normalized)? {
            cur_instrs.push(instr);
        }
    }
    // Close the last block.
    if let Some(term) = cur_term.take() {
        saw_ret |= matches!(term, Terminator::Ret(_) | Terminator::Unreachable);
        blocks.push(closed_block(cur_label, cur_instrs, term));
    } else if !cur_instrs.is_empty() {
        return Err(TranslateError::Parse(
            "block without terminator".to_string(),
        ));
    }
    if !saw_ret {
        return Err(TranslateError::Parse("function without ret".to_string()));
    }
    Ok(LlvmFunc {
        name: name.to_string(),
        ret_ty,
        params: params.to_vec(),
        blocks,
        globals: globals.to_vec(),
    })
}

/// Name a `define` declares, without the `@`.
///
/// Best effort: a header the parser rejects still has to be reported by name.
fn define_name(line: &str) -> String {
    let Some(at) = line.find('@') else {
        return line.to_string();
    };
    let after = &line[at + 1..];
    after
        .find('(')
        .map_or(after, |open| &after[..open])
        .trim()
        .trim_matches('"')
        .to_string()
}

/// `define dso_local noundef float @cs_main(i32 noundef %id) ... {`
type Header = (String, Ty, Vec<(Ty, Name)>);

#[allow(clippy::type_complexity)]
fn parse_define_header(line: &str) -> Result<Header, TranslateError> {
    let normalized = strip_default_address_spaces(line)?;
    let line = normalized.as_str();
    let at = line
        .find('@')
        .ok_or_else(|| TranslateError::Parse("define without @".to_string()))?;
    let after_at = &line[at + 1..];
    let open = after_at
        .find('(')
        .ok_or_else(|| TranslateError::Parse("define without (".to_string()))?;
    let name = after_at[..open].trim().trim_matches('"').to_string();
    // Ret type is the last type before the `@`, stripping linkage/attrs. A
    // literal struct is several whitespace-separated words, so the suffix is
    // taken as one token rather than word by word.
    let before_at = &line[..at];
    let ret_ty = last_type_suffix(before_at)
        .ok_or_else(|| TranslateError::Parse("define without ret type".to_string()))?;
    let ret_ty = parse_ty(ret_ty)?;
    // Params inside parentheses (handle nested `captures(none)` parens).
    let close = find_matching_paren(after_at, open)
        .ok_or_else(|| TranslateError::Parse("define without )".to_string()))?;
    let inner = &after_at[open + 1..close];
    let mut params = Vec::new();
    if !inner.trim().is_empty() {
        for param in split_top(inner) {
            let param = param.trim();
            let mut pct = None;
            for token in param.split_whitespace() {
                let t = token.trim_matches(',');
                if t.starts_with('%') {
                    pct = Some(t.trim_start_matches('%').to_string());
                }
            }
            let (ty, _) = split_type_prefix(param)?;
            let name =
                pct.ok_or_else(|| TranslateError::Parse(format!("param without %: {param}")))?;
            params.push((ty, name));
        }
    }
    Ok((name, ret_ty, params))
}

/// Index of the `)` matching the `(` at `open`.
fn find_matching_paren(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, ch) in text.char_indices() {
        if i < open {
            continue;
        }
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn parse_ty(word: &str) -> Result<Ty, TranslateError> {
    let word = word.trim();
    match word {
        "float" => Ok(Ty::Float),
        "i32" => Ok(Ty::I32),
        "i8" => Ok(Ty::I8),
        "i24" => Ok(Ty::I24),
        "i1" => Ok(Ty::I1),
        "void" => Ok(Ty::Void),
        "ptr" => Ok(Ty::Ptr),
        // A wide integer is not a malformed line: it is a value the subset
        // cannot carry, and the reader deserves the width named.
        "i16" | "i64" | "i128" => Err(wide_int_type(word)),
        _ if word.starts_with('{') => parse_struct_ty(word),
        _ => Err(TranslateError::Parse(format!("unknown llvm type {word}"))),
    }
}

impl Ty {
    /// How IR spells this type, for a message that quotes the instruction.
    pub(super) fn spelling(self) -> &'static str {
        match self {
            Ty::Float => "float",
            Ty::I32 => "i32",
            Ty::I8 => "i8",
            Ty::I24 => "i24",
            Ty::I1 => "i1",
            Ty::FloatPair => "{ float, float }",
            Ty::Void => "void",
            Ty::Ptr => "ptr",
        }
    }
}

/// Rejection for an integer wider than the one 32-bit word the translator has.
fn wide_int_type(ty: &str) -> TranslateError {
    TranslateError::UnsupportedType(format!(
        "{}: `{ty}` values are outside the subset — every integer the translator lowers is one \
         32-bit word, so a value the IR keeps in `{ty}` has no representation; keep the \
         kernel's arithmetic in `i32`/`u32`",
        crate::site::describe()
    ))
}

/// The one literal struct the subset carries: `{ float, float }`.
fn parse_struct_ty(word: &str) -> Result<Ty, TranslateError> {
    let inner = word
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
        .ok_or_else(|| TranslateError::Parse(format!("unterminated struct type {word}")))?;
    let fields = split_top(inner);
    if fields.len() == 2 && fields.iter().all(|field| field.trim() == "float") {
        return Ok(Ty::FloatPair);
    }
    Err(TranslateError::UnsupportedType(format!(
        "literal struct {word} is outside the subset: only `{{ float, float }}` is carried as \
         one value; keep the members as separate scalars instead"
    )))
}

/// Split one type off the front of `text`, returning it with the rest.
///
/// A struct type contains spaces, so splitting on whitespace would see `{`
/// as a type of its own. Braces are balanced here and the whole literal struct
/// reaches `parse_ty` as one token.
fn split_type_prefix(text: &str) -> Result<(Ty, &str), TranslateError> {
    let text = text.trim_start();
    if text.starts_with('{') {
        let end = text
            .find('}')
            .ok_or_else(|| TranslateError::Parse("unterminated struct type".to_string()))?;
        let ty = parse_ty(&text[..=end])?;
        return Ok((ty, text[end + 1..].trim_start()));
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let ty = parse_ty(&text[..end])?;
    Ok((ty, text[end..].trim_start()))
}

/// The type token at the end of `text`, braces included.
fn last_type_suffix(text: &str) -> Option<&str> {
    let text = text.trim_end();
    if text.ends_with('}') {
        let start = text.rfind('{')?;
        return Some(&text[start..]);
    }
    let start = text
        .rfind(char::is_whitespace)
        .map(|index| index + 1)
        .unwrap_or(0);
    (!text[start..].is_empty()).then_some(&text[start..])
}

fn parse_ret(rhs: &str) -> Result<Instr, TranslateError> {
    let (ty, rest) = split_type_prefix(rhs)?;
    if ty == Ty::Void {
        return Ok(Instr::RetVoid);
    }
    if rest.is_empty() {
        return Err(TranslateError::Parse("ret without value".to_string()));
    }
    Ok(Instr::Ret {
        a: parse_typed_operand(rest.trim(), ty)?,
    })
}

/// Parse a terminator line: `ret ...`, `br label ...`, `br i1 ..., label ..., label ...`.
///
/// `line` has already been through [`strip_default_address_spaces`] by the
/// body loop.
fn parse_term(line: &str) -> Result<Option<Terminator>, TranslateError> {
    let trimmed = line.trim();
    if let Some(rhs) = trimmed.strip_prefix("ret ") {
        let instr = parse_ret(rhs)?;
        let value = match instr {
            Instr::Ret { a } => Some(a),
            Instr::RetVoid => None,
            _ => return Err(TranslateError::unsupported()),
        };
        return Ok(Some(Terminator::Ret(value)));
    }
    if let Some(rest) = trimmed.strip_prefix("br ") {
        let rest = rest.trim();
        // `br label %merge`
        if let Some(label) = rest.strip_prefix("label %") {
            let label = label.trim().trim_matches(',').to_string();
            return Ok(Some(Terminator::BrUncond(label)));
        }
        // `br i1 %c, label %then, label %else`
        let mut parts = rest.split(',');
        let cond_part = parts
            .next()
            .ok_or(TranslateError::Parse("br cond".to_string()))?;
        let cond_tokens: Vec<&str> = cond_part.split_whitespace().collect();
        if cond_tokens.len() < 2 || cond_tokens[0] != "i1" {
            return Err(TranslateError::Parse("br cond type".to_string()));
        }
        let cond = parse_operand(cond_tokens[1].trim())?;
        let true_part = parts
            .next()
            .ok_or(TranslateError::Parse("br true".to_string()))?;
        let false_part = parts
            .next()
            .ok_or(TranslateError::Parse("br false".to_string()))?;
        let parse_label = |s: &str| -> Result<String, TranslateError> {
            let t = s.trim();
            let t = t.strip_prefix("label %").unwrap_or(t);
            Ok(t.trim().trim_matches('"').to_string())
        };
        return Ok(Some(Terminator::BrCond {
            cond,
            true_label: parse_label(true_part)?,
            false_label: parse_label(false_part)?,
        }));
    }
    if let Some(rest) = trimmed.strip_prefix("switch ") {
        return Ok(Some(parse_switch(rest)?));
    }
    if trimmed == "unreachable" {
        return Ok(Some(Terminator::Unreachable));
    }
    Ok(None)
}

/// Mask that folds an `i8` literal into the byte the translator carries.
const BYTE_VALUE_MASK: u32 = 0xFF;
/// Mask of a 24-bit value carried in one word.
const I24_VALUE_MASK: u32 = 0x00FF_FFFF;

/// `i32 %x, label %default [ i32 0, label %a i32 1, label %b ]`.
///
/// The case list is scanned token by token: `i32 <value>, label %<name>`
/// pairs are separated by whitespace, and the last one may or may not carry a
/// trailing comma, which is how rustc and hand-written IR both spell it.
fn parse_switch(rest: &str) -> Result<Terminator, TranslateError> {
    let (head, cases) = rest
        .split_once('[')
        .ok_or_else(|| TranslateError::Parse("switch without case list".to_string()))?;
    let cases = cases
        .trim_end()
        .strip_suffix(']')
        .ok_or_else(|| TranslateError::Parse("switch case list is not closed".to_string()))?;
    let mut parts = head.trim().splitn(2, ',');
    let head = parts.next().unwrap_or_default();
    let default = parts
        .next()
        .ok_or_else(|| TranslateError::Parse("switch default".to_string()))?;
    let mut head = head.split_whitespace();
    let token = head
        .next()
        .ok_or_else(|| TranslateError::Parse("switch selector".to_string()))?;
    let ty = parse_ty(token)?;
    if !matches!(ty, Ty::I8 | Ty::I32) {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: `switch` on `{}` is outside the subset — only `i32` and `i8` \
             selectors are lowered",
            crate::site::describe(),
            ty.spelling(),
        )));
    }
    let selector = head
        .next()
        .ok_or_else(|| TranslateError::Parse("switch selector".to_string()))?;
    let selector = parse_operand(selector)?;
    let mut parsed = Vec::new();
    let mut tokens = cases.split_whitespace();
    while let Some(token) = tokens.next() {
        let case_ty = parse_ty(token)?;
        if case_ty != ty {
            return Err(TranslateError::Parse(format!(
                "switch case type `{token}` does not match selector `{}`",
                ty.spelling()
            )));
        }
        let value = tokens
            .next()
            .ok_or_else(|| TranslateError::Parse("switch case value".to_string()))?;
        let value: i64 = value
            .trim_end_matches(',')
            .parse()
            .map_err(|_| TranslateError::Parse(format!("switch case value `{value}`")))?;
        let value = match ty {
            Ty::I8 => value as u32 & BYTE_VALUE_MASK,
            _ => value as u32,
        };
        if tokens.next() != Some("label") {
            return Err(TranslateError::Parse(
                "switch case target is not a label".to_string(),
            ));
        }
        let label = tokens
            .next()
            .ok_or_else(|| TranslateError::Parse("switch case label".to_string()))?;
        let label = label
            .strip_prefix('%')
            .ok_or_else(|| TranslateError::Parse("switch case label".to_string()))?;
        parsed.push((value, label.to_string()));
    }
    Ok(Terminator::Switch {
        ty,
        selector,
        default: switch_label(default)?,
        cases: parsed,
    })
}

/// `label %name` → `name`.
fn switch_label(text: &str) -> Result<String, TranslateError> {
    let label = text
        .trim()
        .strip_prefix("label %")
        .ok_or_else(|| TranslateError::Parse("switch label".to_string()))?;
    Ok(label.trim().to_string())
}

/// `alloca [4 x float], align 4` → the allocation size in bytes.
fn parse_alloca(dst: &str, rhs: &str) -> Result<Instr, TranslateError> {
    let rest = rhs
        .strip_prefix("alloca ")
        .ok_or_else(|| TranslateError::Parse("alloca without a type".to_string()))?;
    let ty = rest.split(',').next().unwrap_or(rest).trim();
    let bytes = type_bytes(ty)?;
    Ok(Instr::Alloca {
        dst: dst.to_string(),
        bytes,
    })
}

/// `getelementptr inbounds nuw [4 x float], ptr @G, i32 %i`.
fn parse_gep(dst: &str, rhs: &str) -> Result<Instr, TranslateError> {
    let (ty, base, indices) = split_gep(rhs)?;
    // The instruction carries one stride and one index, so what it accepts is
    // exactly one dynamic index into the memory the base points at.
    //
    // `gep [N x T], ptr %a, i32 0, i32 %i` is the same address as
    // `gep T, ptr %a, i32 %i` — the leading constant `0` dereferences the
    // aggregate itself — and it is the form rustc emits for `a[i]` before
    // instcombine flattens it. Rejecting it refused the first index-into-array
    // a kernel happened to write, so the leading zero is folded here. Any
    // other second index selects a field inside the element, whose offset this
    // instruction has no place to carry: that stays a rejection, and so does a
    // third index.
    let (stride, index) = match indices.as_slice() {
        [only] => (type_bytes(&ty)?, only),
        [zero, only] if index_is_zero(zero) => (element_stride(&ty)?, only),
        _ => {
            return Err(TranslateError::UnsupportedType(format!(
                "{}: a getelementptr with {} indices is outside the subset — the translator \
                 walks one element stride at a time, so the only form it folds is a leading \
                 constant `0` followed by one index; index the buffer to the element you need \
                 instead of reading a field through a second index",
                crate::site::describe(),
                indices.len()
            )));
        }
    };
    Ok(Instr::GetElementPtr {
        dst: dst.to_string(),
        base: pointer_base(&base)?,
        stride,
        index: parse_operand(index)?,
    })
}

/// Whether a GEP index is the literal constant `0`.
fn index_is_zero(index: &str) -> bool {
    index
        .split_whitespace()
        .next_back()
        .is_some_and(|value| value == "0")
}

/// Bytes one element of the aggregate type `ty` occupies.
///
/// Only the array form is answered: a struct `{ … }` would need the field
/// table, which is what the second-index rejection above is about.
fn element_stride(ty: &str) -> Result<u32, TranslateError> {
    let trimmed = ty.trim();
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .or_else(|| {
            trimmed
                .strip_prefix('<')
                .and_then(|rest| rest.strip_suffix('>'))
        })
        .ok_or_else(|| {
            TranslateError::UnsupportedType(format!(
                "{}: a getelementptr with a leading zero index needs an array source type, not \
                 `{trimmed}`",
                crate::site::describe()
            ))
        })?;
    let (_, element) = inner.split_once(" x ").ok_or_else(|| {
        TranslateError::Parse(format!("aggregate type `{trimmed}` has no element count"))
    })?;
    type_bytes(element)
}

/// `(source type, base, indices)` of a `getelementptr`.
fn split_gep(rhs: &str) -> Result<(String, String, Vec<String>), TranslateError> {
    let rest = rhs
        .strip_prefix("getelementptr")
        .ok_or_else(|| TranslateError::Parse("getelementptr".to_string()))?;
    // Drop the `inbounds`/`nuw`/`nusw` markers before the source type.
    let rest = rest.trim();
    let rest = rest
        .strip_prefix("inbounds ")
        .unwrap_or(rest)
        .trim_start_matches("nuw ")
        .trim_start_matches("nusw ")
        .trim();
    let (ty, tail) = rest
        .split_once(',')
        .ok_or_else(|| TranslateError::Parse("getelementptr without a base".to_string()))?;
    let tail = tail.trim();
    let tail = tail
        .strip_prefix("ptr ")
        .ok_or_else(|| TranslateError::Parse("getelementptr base is not a pointer".to_string()))?
        .trim_start();
    let (base, indices) = tail
        .split_once(',')
        .ok_or_else(|| TranslateError::Parse("getelementptr without an index".to_string()))?;
    let indices = split_top(indices)
        .iter()
        .map(|index| {
            // `i32 %j` and `i32 1`: the value is the last token.
            index
                .split_whitespace()
                .next_back()
                .map(str::to_string)
                .ok_or_else(|| TranslateError::Parse("getelementptr index".to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((ty.trim().to_string(), base.trim().to_string(), indices))
}

/// `@name` / `%name` of a `getelementptr` base.
fn pointer_base(base: &str) -> Result<PtrBase, TranslateError> {
    if let Some(name) = base.strip_prefix('@') {
        return Ok(PtrBase::Global(name.trim_matches('"').to_string()));
    }
    if let Some(name) = base.strip_prefix('%') {
        return Ok(PtrBase::Local(name.to_string()));
    }
    Err(TranslateError::Parse(format!(
        "getelementptr base `{base}` is not a symbol"
    )))
}

/// Parse a call whose result is discarded: `call void @name(...)`.
///
/// A discarded `ptr` result is still outside the subset; reject it here rather
/// than dropping the type and producing an untyped `CallVoid`.
fn parse_call_void(line: &str) -> Result<Instr, TranslateError> {
    let (ty, callee, args) = parse_call(line)?;
    if ty == Some(Ty::Ptr) {
        return Err(TranslateError::pointer_returning_call(&callee));
    }
    Ok(Instr::CallVoid { callee, args })
}

/// A line without a result: `store`, `call void`, or nothing this subset knows.
fn parse_void_line(line: &str) -> Result<Option<Instr>, TranslateError> {
    if let Some(rest) = line.strip_prefix("store ") {
        return Ok(Some(parse_store(rest)?));
    }
    if line.starts_with("call ") {
        return Ok(Some(parse_call_void(line)?));
    }
    if line.starts_with("load ") || line.contains("getelementptr") || line.contains("call") {
        return Err(TranslateError::unsupported());
    }
    Ok(None)
}

/// Drop the `volatile` access marker from a memory instruction.
///
/// The GPU has no volatile memory this subset could address, so a volatile
/// access is lowered exactly like a plain one. Only the marker is erased; the
/// pointer, the type and the value keep their meaning.
fn strip_volatile(rest: &str) -> &str {
    rest.strip_prefix("volatile ").unwrap_or(rest)
}

/// Reject an atomic access instead of letting the type parser call it an
/// unknown type.
///
/// The subset has no ordering or atomicity guarantee to give a GPU access, so
/// `atomic` is a boundary whether or not `volatile` follows it.
fn reject_atomic(rest: &str) -> Result<(), TranslateError> {
    if rest.starts_with("atomic ") {
        return Err(TranslateError::Parse(
            "atomic memory is outside the supported subset; only plain and volatile accesses are translated"
                .to_string(),
        ));
    }
    Ok(())
}

/// Prefix of an LLVM pointer address-space qualifier.
const ADDRESS_SPACE_PREFIX: &str = "addrspace(";

/// Whether `space` is LLVM's default address space.
///
/// The contents must be a decimal space number: a missing close would otherwise
/// make the rest of the line look like a huge, non-default space.
fn require_default_address_space(space: &str) -> Result<(), TranslateError> {
    let Ok(space) = space.trim().parse::<u32>() else {
        return Err(TranslateError::Parse(
            "malformed pointer address space".to_string(),
        ));
    };
    if space == 0 {
        return Ok(());
    }
    Err(TranslateError::Parse(
        "non-default pointer address spaces are outside the supported subset".to_string(),
    ))
}

/// Remove every explicit `addrspace(0)` from one instruction or terminator
/// line.
///
/// Every pointer-bearing form shares this normalization: `load` and `store`
/// operands, `getelementptr` bases, `phi` and `select` pointer types, compares,
/// call result types, call arguments, terminators, and `define` headers. A
/// non-zero space keeps the named rejection; an unterminated qualifier is a
/// parse error.
fn strip_default_address_spaces(text: &str) -> Result<String, TranslateError> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(ADDRESS_SPACE_PREFIX) {
        out.push_str(&rest[..open]);
        let after = &rest[open + ADDRESS_SPACE_PREFIX.len()..];
        let close = after
            .find(')')
            .ok_or_else(|| TranslateError::Parse("malformed pointer address space".to_string()))?;
        require_default_address_space(&after[..close])?;
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Strip the `ptr ` prefix and return the pointer name. `side` names the
/// operand in the error, such as `load source`.
fn parse_memory_pointer<'a>(tail: &'a str, side: &str) -> Result<&'a str, TranslateError> {
    let ptr = tail
        .trim()
        .strip_prefix("ptr ")
        .ok_or_else(|| TranslateError::Parse(format!("{side} is not a pointer")))?;
    Ok(ptr
        .split(',')
        .next()
        .unwrap_or(ptr)
        .trim()
        .trim_start_matches('%'))
}

/// Parse one call argument.
fn parse_call_argument(arg: &str) -> Result<Operand, TranslateError> {
    let arg = arg.trim();
    let value = arg
        .split_whitespace()
        .next_back()
        .ok_or_else(|| TranslateError::Parse("empty call argument".to_string()))?;
    parse_operand(value)
}

/// `load float, ptr %p, align 4` or `load volatile float, ptr %p, align 4`.
fn parse_load(dst: &str, rhs: &str) -> Result<Instr, TranslateError> {
    let rest = rhs
        .strip_prefix("load ")
        .ok_or_else(|| TranslateError::Parse("load".to_string()))?;
    let rest = strip_volatile(rest);
    reject_atomic(rest)?;
    let (ty, tail) = rest
        .split_once(',')
        .ok_or_else(|| TranslateError::Parse("load without a pointer".to_string()))?;
    let ty = parse_ty(ty.trim())?;
    let ptr = parse_memory_pointer(tail, "load source")?.to_string();
    Ok(Instr::Load {
        dst: dst.to_string(),
        ptr,
        ty,
    })
}

/// `store float %v, ptr %p, align 4` or `store volatile float %v, ptr %p`.
fn parse_store(rhs: &str) -> Result<Instr, TranslateError> {
    let rhs = strip_volatile(rhs);
    reject_atomic(rhs)?;
    let (ty, tail) = rhs
        .split_once(',')
        .ok_or_else(|| TranslateError::Parse("store without a pointer".to_string()))?;
    let mut parts = ty.split_whitespace();
    let ty = parse_ty(
        parts
            .next()
            .ok_or_else(|| TranslateError::Parse("store without a type".to_string()))?,
    )?;
    let value = parts
        .next()
        .ok_or_else(|| TranslateError::Parse("store without a value".to_string()))?;
    let ptr = parse_memory_pointer(tail, "store target")?.to_string();
    Ok(Instr::Store {
        ptr,
        value: parse_operand(value)?,
        ty,
    })
}

/// Byte size of the scalar types the memory subset accepts.
const WORD_BYTES: u32 = 4;
/// Byte size of a 16-bit scalar.
const HALF_WORD_BYTES: u32 = 2;
/// Byte size of an 8-bit scalar.
const BYTE_BYTES: u32 = 1;

/// Size of a type the translator can lay out, in bytes.
///
/// Scalars are one, two, or four bytes, `[N x T]` is `N` times `T`, and
/// `<N x T>` is a vector of `N` lanes. A struct or an opaque pointer has no
/// layout here. The loop walks nested aggregates without recursing, so a
/// deeply nested type cannot overflow the stack.
fn type_bytes(ty: &str) -> Result<u32, TranslateError> {
    let mut rest = ty.trim();
    let mut total = 1u32;
    loop {
        let (inner, close) = match rest.strip_prefix('[') {
            Some(inner) => (inner, ']'),
            None => match rest.strip_prefix('<') {
                Some(inner) => (inner, '>'),
                None => {
                    let size = match rest {
                        "float" | "i32" | "u32" => WORD_BYTES,
                        "i16" | "u16" => HALF_WORD_BYTES,
                        "i8" | "u8" => BYTE_BYTES,
                        _ => return Err(TranslateError::unsupported()),
                    };
                    return total
                        .checked_mul(size)
                        .ok_or_else(|| TranslateError::Parse(format!("type `{ty}` overflows")));
                }
            },
        };
        let (count, element) = inner
            .split_once(" x ")
            .ok_or_else(|| TranslateError::Parse(format!("aggregate type `{ty}`")))?;
        let count: u32 = count
            .trim()
            .parse()
            .map_err(|_| TranslateError::Parse(format!("length in `{ty}`")))?;
        total = total
            .checked_mul(count)
            .ok_or_else(|| TranslateError::Parse(format!("type `{ty}` overflows")))?;
        rest = element
            .trim_end()
            .strip_suffix(close)
            .ok_or_else(|| TranslateError::Parse(format!("aggregate type `{ty}`")))?
            .trim();
    }
}

/// `%x = phi float [ %a, %pred ], [ 1.0, %pred2 ]`
fn parse_phi(rhs: &str, ty: Ty) -> Result<Vec<(Operand, String)>, TranslateError> {
    let mut out = Vec::new();
    for part in split_top(rhs) {
        let part = part.trim().trim_start_matches('[').trim_end_matches(']');
        if part.is_empty() {
            continue;
        }
        let mut sub = part.split(',');
        let value = sub
            .next()
            .ok_or(TranslateError::Parse("phi val".to_string()))?;
        let pred = sub
            .next()
            .ok_or(TranslateError::Parse("phi pred".to_string()))?;
        let pred = pred.trim().trim_start_matches('%').trim().to_string();
        out.push((parse_typed_operand(value.trim(), ty)?, pred));
    }
    if out.is_empty() {
        return Err(TranslateError::Parse("phi without incoming".to_string()));
    }
    Ok(out)
}

/// Tail-position markers LLVM prints before `call`.
///
/// They qualify the call's position, not its meaning, and the subset has no
/// tail calls to distinguish.
const CALL_MARKERS: [&str; 3] = ["tail", "musttail", "notail"];

/// Drop the tail-position markers LLVM prints before `call`.
///
/// The marker is erased so the call is judged by its own form. Without this,
/// a marked spelling would fall through to the generic subset rejection and
/// lose the named error for the call it holds.
fn strip_call_markers(line: &str) -> &str {
    let mut rest = line.trim();
    while let Some((first, tail)) = rest.split_once(' ')
        && CALL_MARKERS.contains(&first)
    {
        rest = tail.trim_start();
    }
    rest
}

/// Reject a literal-aggregate `phi`/`select` by name.
///
/// Without this, `phi { float, float } …` falls into `split_type_prefix` and
/// reports an unterminated struct type, which names neither the instruction nor
/// the aggregate rule. Aggregates travel through returns, calls,
/// `extractvalue` and `insertvalue`; choosing between two aggregates would
/// need a Naga struct select the lowerer does not have.
fn reject_aggregate_type(tokens: &[String], opcode: &str) -> Result<(), TranslateError> {
    if tokens.iter().any(|token| token.starts_with('{')) {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: literal aggregate `{{ float, float }}` is carried through returns, calls, extractvalue and insertvalue only; aggregate {opcode} is outside the subset",
            crate::site::describe()
        )));
    }
    Ok(())
}

fn parse_instr(line: &str) -> Result<Option<Instr>, TranslateError> {
    // `call void @name(...)` without assignment.
    let stripped = strip_call_markers(line);
    if stripped.starts_with("call ") {
        return Ok(Some(parse_call_void(stripped)?));
    }
    // `%dst = ...`
    let Some((lhs, rhs)) = line.split_once('=') else {
        return parse_void_line(stripped);
    };
    let dst = lhs.trim().trim_start_matches('%').to_string();
    let rhs = strip_call_markers(rhs);
    if rhs.starts_with("call ") {
        let (ty, callee, args) = parse_call(rhs)?;
        let ty = ty.ok_or_else(|| TranslateError::Parse("void call with a result".to_string()))?;
        return Ok(Some(Instr::Call {
            dst,
            ty,
            callee,
            args,
        }));
    }
    let tokens: Vec<String> = rhs.split_whitespace().map(String::from).collect();
    if tokens.is_empty() {
        return Err(TranslateError::Parse("empty instruction".to_string()));
    }
    match tokens[0].as_str() {
        "alloca" => Ok(Some(parse_alloca(&dst, rhs)?)),
        "getelementptr" => Ok(Some(parse_gep(&dst, rhs)?)),
        "load" => Ok(Some(parse_load(&dst, rhs)?)),
        "phi" => {
            reject_aggregate_type(&tokens, "phi")?;
            let ty = parse_ty(&tokens[1])?;
            // `parse_phi` expects the tail after `phi <type>`.
            let tail = rhs.split_whitespace().skip(2).collect::<Vec<_>>().join(" ");
            let incoming = parse_phi(&tail, ty)?;
            Ok(Some(Instr::Phi { dst, ty, incoming }))
        }
        "fadd" | "fmul" | "fsub" | "fdiv" => {
            let (_, a, b) = parse_bin_operands(&tokens)?;
            let op = |a: Operand, b: Operand| match tokens[0].as_str() {
                "fadd" => Instr::FAdd {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "fmul" => Instr::FMul {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "fsub" => Instr::FSub {
                    dst: dst.clone(),
                    a,
                    b,
                },
                _ => Instr::FDiv {
                    dst: dst.clone(),
                    a,
                    b,
                },
            };
            Ok(Some(op(a, b)))
        }
        "fneg" => {
            let a = parse_operand(tokens[operand_index(&tokens, 1)?].trim_end_matches(','))?;
            Ok(Some(Instr::FNeg { dst, a }))
        }
        "add" | "sub" | "mul" | "udiv" | "sdiv" | "urem" | "srem" | "and" | "or" | "xor"
        | "shl" | "lshr" | "ashr" => {
            let (ty, a, b) = parse_bin_operands(&tokens)?;
            check_int_ty(ty, tokens[0].as_str())?;
            let op = |a: Operand, b: Operand| match tokens[0].as_str() {
                "add" => Instr::Add {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "sub" => Instr::Sub {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "mul" => Instr::Mul {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "udiv" => Instr::UDiv {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "sdiv" => Instr::SDiv {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "urem" => Instr::URem {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "srem" => Instr::SRem {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "and" => Instr::And {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "or" => Instr::Or {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "xor" => Instr::Xor {
                    dst: dst.clone(),
                    ty,
                    a,
                    b,
                },
                "shl" => Instr::Shl {
                    dst: dst.clone(),
                    a,
                    b,
                },
                "lshr" => Instr::LShr {
                    dst: dst.clone(),
                    a,
                    b,
                },
                _ => Instr::AShr {
                    dst: dst.clone(),
                    a,
                    b,
                },
            };
            Ok(Some(op(a, b)))
        }
        "fcmp" => {
            let (pred, ty, a, b) = parse_compare(&tokens)?;
            check_float_ty(ty)?;
            Ok(Some(Instr::Fcmp { dst, pred, a, b }))
        }
        "icmp" => {
            let (pred, ty, a, b) = parse_compare(&tokens)?;
            check_int_ty(ty, "icmp")?;
            Ok(Some(Instr::Icmp { dst, pred, a, b }))
        }
        "select" => {
            // `select i1 %c, float %a, float %b`
            reject_aggregate_type(&tokens, "select")?;
            let value_ty = parse_ty(&tokens[3])?;
            let c = parse_operand(tokens[2].trim_end_matches(','))?;
            let a = parse_typed_operand(tokens[4].trim_end_matches(','), value_ty)?;
            let b = parse_typed_operand(tokens[6].trim_end_matches(','), value_ty)?;
            Ok(Some(Instr::Select {
                dst,
                ty: value_ty,
                c,
                a,
                b,
            }))
        }
        "uitofp" | "sitofp" => {
            // `uitofp nneg i32 %a to float` — rustc marks unsigned casts `nneg`.
            let (from, to, a) = parse_convert(&tokens)?;
            check_int_to_float(&tokens[0], from, to)?;
            if tokens[0] == "sitofp" {
                return Ok(Some(Instr::Sitofp { dst, from, a }));
            }
            Ok(Some(Instr::Uitofp { dst, from, a }))
        }
        "fptoui" | "fptosi" => {
            let (from, to, a) = parse_convert(&tokens)?;
            check_float_to_int(&tokens[0], from, to)?;
            if tokens[0] == "fptosi" {
                return Ok(Some(Instr::Fptosi { dst, to, a }));
            }
            Ok(Some(Instr::Fptoui { dst, to, a }))
        }
        "zext" | "sext" | "trunc" => parse_cast(&dst, &tokens),
        "freeze" => {
            // `freeze i64 %x` — the type is read so a wide value is named,
            // but the value itself is the instruction.
            let mut index = 1;
            while index < tokens.len() && is_flag(&tokens[index]) {
                index += 1;
            }
            let ty = parse_ty(
                tokens
                    .get(index)
                    .ok_or_else(|| TranslateError::Parse("freeze without a type".to_string()))?,
            )?;
            let a = tokens
                .get(index + 1)
                .ok_or_else(|| TranslateError::Parse("freeze without a value".to_string()))?;
            Ok(Some(Instr::Freeze {
                dst,
                ty,
                a: parse_operand(a.trim_end_matches(','))?,
            }))
        }
        "bitcast" => {
            // `bitcast i32 %a to float`
            let from = parse_ty(&tokens[1])?;
            let a = parse_operand(tokens[2].trim_end_matches(','))?;
            let to = parse_ty(&tokens[4])?;
            Ok(Some(Instr::Bitcast { dst, from, to, a }))
        }
        "extractvalue" => Ok(Some(parse_extractvalue(&dst, rhs)?)),
        "insertvalue" => Ok(Some(parse_insertvalue(&dst, rhs)?)),
        "br" | "switch" => Err(TranslateError::unsupported()),
        "ptrtoint" | "inttoptr" => Err(TranslateError::UnsupportedType(
            "a GPU buffer address is not a number: `ptrtoint`/`inttoptr` are outside the \
             subset; index the buffer by element instead of casting a pointer"
                .to_string(),
        )),
        // Any other opcode is outside the translated subset.
        _ => Err(TranslateError::unsupported()),
    }
}

/// `extractvalue { float, float } %pair, 0`.
fn parse_extractvalue(dst: &str, rhs: &str) -> Result<Instr, TranslateError> {
    let rest = rhs
        .strip_prefix("extractvalue ")
        .ok_or_else(|| TranslateError::Parse("extractvalue without a type".to_string()))?;
    let (ty, rest) = split_type_prefix(rest)?;
    if ty != Ty::FloatPair {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: extractvalue is carried only for `{{ float, float }}`, not `{ty:?}`",
            crate::site::describe()
        )));
    }
    let parts = split_top(rest);
    if parts.len() != 2 {
        return Err(TranslateError::Parse(format!(
            "extractvalue takes an aggregate and one index, got {} parts",
            parts.len()
        )));
    }
    let aggregate = parse_operand(parts[0].trim())?;
    if !matches!(aggregate, Operand::Local(_)) {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: extractvalue's aggregate has to be an SSA value, not {aggregate:?}",
            crate::site::describe()
        )));
    }
    let index = parse_struct_index(parts[1].trim())?;
    Ok(Instr::ExtractValue {
        dst: dst.to_string(),
        aggregate,
        index,
    })
}

/// The aggregate, one value and one index.
const INSERTVALUE_PARTS: usize = 3;

/// `insertvalue { float, float } %pair, float %v, 1`.
fn parse_insertvalue(dst: &str, rhs: &str) -> Result<Instr, TranslateError> {
    let rest = rhs
        .strip_prefix("insertvalue ")
        .ok_or_else(|| TranslateError::Parse("insertvalue without a type".to_string()))?;
    let (ty, rest) = split_type_prefix(rest)?;
    if ty != Ty::FloatPair {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: insertvalue is carried only for `{{ float, float }}`, not `{ty:?}`",
            crate::site::describe()
        )));
    }
    let parts = split_top(rest);
    if parts.len() != INSERTVALUE_PARTS {
        return Err(TranslateError::Parse(format!(
            "insertvalue takes an aggregate, one value and one index, got {} parts",
            parts.len()
        )));
    }
    let aggregate = match parts[0].trim().trim_matches(',') {
        "undef" | "poison" | "zeroinitializer" => None,
        other => {
            let operand = parse_operand(other)?;
            if !matches!(operand, Operand::Local(_)) {
                return Err(TranslateError::UnsupportedType(format!(
                    "{}: insertvalue's aggregate has to be an SSA value, not {operand:?}",
                    crate::site::describe()
                )));
            }
            Some(operand)
        }
    };
    let value = parts[1]
        .split_whitespace()
        .next_back()
        .ok_or_else(|| TranslateError::Parse("insertvalue without a value".to_string()))?;
    let value = parse_typed_operand(value, Ty::Float)?;
    let index = parse_struct_index(parts[2].trim())?;
    Ok(Instr::InsertValue {
        dst: dst.to_string(),
        aggregate,
        value,
        index,
    })
}

/// A literal `{ float, float }` member index: `0` or `1`.
fn parse_struct_index(word: &str) -> Result<u32, TranslateError> {
    let index: u32 = word
        .trim()
        .trim_end_matches(',')
        .parse()
        .map_err(|_| TranslateError::Parse(format!("struct member index `{word}`")))?;
    if index < 2 {
        return Ok(index);
    }
    Err(TranslateError::UnsupportedType(format!(
        "{}: a two-field struct has no member {index}",
        crate::site::describe()
    )))
}

/// Instruction flags rustc/LLVM may print between an opcode and its type.
fn is_flag(token: &str) -> bool {
    matches!(
        token.trim_end_matches(','),
        "nuw"
            | "nsw"
            | "exact"
            | "fast"
            | "nnan"
            | "ninf"
            | "nsz"
            | "arcp"
            | "contract"
            | "afn"
            | "reassoc"
            | "samesign"
            | "disjoint"
            | "nneg"
    )
}

fn is_type_token(token: &str) -> bool {
    matches!(
        token.trim_end_matches(','),
        "float" | "i1" | "i8" | "i24" | "i32" | "void" | "ptr"
    )
}

/// Index of the first token at or after `from` that is not an instruction
/// flag (`nneg`, `nuw`, `fast`, …).
fn skip_flags(tokens: &[String], from: usize) -> usize {
    let mut index = from;
    while index < tokens.len() && is_flag(&tokens[index]) {
        index += 1;
    }
    index
}

/// Index of the first operand token after `from`, skipping flags and types.
fn operand_index(tokens: &[String], from: usize) -> Result<usize, TranslateError> {
    let mut index = from;
    while index < tokens.len() && (is_flag(&tokens[index]) || is_type_token(&tokens[index])) {
        index += 1;
    }
    if index >= tokens.len() {
        return Err(TranslateError::Parse(
            "instruction without operand".to_string(),
        ));
    }
    Ok(index)
}

fn parse_bin_operands(tokens: &[String]) -> Result<(Ty, Operand, Operand), TranslateError> {
    let ty = parse_ty(
        tokens
            .get(skip_flags(tokens, 1))
            .ok_or_else(|| TranslateError::Parse("binary without type".to_string()))?,
    )?;
    let index = operand_index(tokens, 1)?;
    let a = parse_operand(tokens[index].trim_end_matches(','))?;
    let b = parse_operand(
        tokens
            .get(index + 1)
            .ok_or(TranslateError::Parse("binary without rhs".to_string()))?
            .trim_end_matches(','),
    )?;
    Ok((ty, a, b))
}

/// Reject an integer operation whose type is carried but never computed on.
fn check_int_ty(ty: Ty, opcode: &str) -> Result<(), TranslateError> {
    if matches!(ty, Ty::I32 | Ty::I1) {
        return Ok(());
    }
    let fix = if ty == Ty::I8 {
        "a byte value is carried as a zero-extended word but is not computed on, so widen \
         it with `zext`/`sext` to `i32` first"
    } else {
        "integer operations here read one 32-bit word, so keep the value in `i32`"
    };
    Err(TranslateError::UnsupportedType(format!(
        "{}: `{opcode}` on `{}` is outside the subset — {fix}",
        crate::site::describe(),
        ty.spelling()
    )))
}

/// Reject a floating comparison whose type is not the one `f32`.
fn check_float_ty(ty: Ty) -> Result<(), TranslateError> {
    if ty == Ty::Float {
        return Ok(());
    }
    Err(TranslateError::UnsupportedType(format!(
        "{}: `fcmp` on `{}` is outside the subset — only `float` comparisons are lowered",
        crate::site::describe(),
        ty.spelling()
    )))
}

/// The type a comparison reads, with the non-scalar shapes named.
///
/// The IR spells a vector type as `<4 x float>`; reading only the first token
/// would report `unknown llvm type <4`, and a `ptr` comparison would otherwise
/// fall through to the integer path with a message about bytes.
fn parse_compare_ty(op: &str, token: &str) -> Result<Ty, TranslateError> {
    if token == "ptr" {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: `{op}` on `ptr` is outside the subset — pointers only reach memory here, \
             so compare the values a load returns instead",
            crate::site::describe()
        )));
    }
    if token.starts_with('<') {
        return Err(TranslateError::UnsupportedType(format!(
            "{}: `{op}` on a vector is outside the subset — compare one lane at a time",
            crate::site::describe()
        )));
    }
    parse_ty(token)
}

/// `fcmp <flags> <pred> <type> %a, %b` / `icmp <flags> <pred> <type> …`.
fn parse_compare(tokens: &[String]) -> Result<(String, Ty, Operand, Operand), TranslateError> {
    let mut index = skip_flags(tokens, 1);
    let pred = tokens
        .get(index)
        .ok_or_else(|| TranslateError::Parse("compare without predicate".to_string()))?
        .clone();
    index = skip_flags(tokens, index + 1);
    let ty = parse_compare_ty(
        &tokens[0],
        tokens
            .get(index)
            .ok_or_else(|| TranslateError::Parse("compare without type".to_string()))?,
    )?;
    index += 1;
    let a = parse_operand(
        tokens
            .get(index)
            .ok_or(TranslateError::Parse("compare without lhs".to_string()))?
            .trim_end_matches(','),
    )?;
    let b = parse_operand(
        tokens
            .get(index + 1)
            .ok_or(TranslateError::Parse("compare without rhs".to_string()))?
            .trim_end_matches(','),
    )?;
    Ok((pred, ty, a, b))
}

/// Parse `call float @name(float %a, float %b)`.
///
/// The result type comes from the IR: `call` is followed by attributes and the
/// type (`call noundef i32 @x`). Reading it here is what lets an intrinsic the
/// translator does not know still have the right type.
fn parse_call(rhs: &str) -> Result<(Option<Ty>, String, Vec<Operand>), TranslateError> {
    let at = rhs
        .find('@')
        .ok_or(TranslateError::Parse("call without @".to_string()))?;
    let ty = last_type_suffix(&rhs[..at])
        .ok_or_else(|| TranslateError::Parse("call without a result type".to_string()))?;
    // A token between `call` and the type is an attribute, not the type; the
    // suffix helper already answered with a type, so an attribute there would
    // have to be the last word and is rejected by `parse_ty`.
    let ty = parse_ty(ty.trim())?;
    let after = &rhs[at + 1..];
    let open = after
        .find('(')
        .ok_or(TranslateError::Parse("call without (".to_string()))?;
    let callee = after[..open].trim().trim_matches('"').to_string();
    let close = after
        .rfind(')')
        .ok_or(TranslateError::Parse("call without )".to_string()))?;
    let inner = &after[open + 1..close];
    let result = (ty != Ty::Void).then_some(ty);
    let mut args = Vec::new();
    if inner.trim().is_empty() {
        return Ok((result, callee, args));
    }
    for arg in split_top(inner) {
        // `metadata !159` is an annotation, not an argument: the noalias-scope
        // intrinsics take nothing else, and the call is dropped at lowering.
        if arg
            .split_whitespace()
            .next_back()
            .is_some_and(|value| value.starts_with('!'))
        {
            continue;
        }
        // `i32 noundef %id` and `float 1.0`: the declared type is the first
        // token `parse_ty` understands, the value the last token. An `i8`
        // literal is folded into that byte.
        let arg_ty = arg
            .split_whitespace()
            .find_map(|token| parse_ty(token).ok());
        let operand = parse_call_argument(&arg)?;
        args.push(match arg_ty {
            Some(ty) => canonical_i8(ty, operand),
            None => operand,
        });
    }
    Ok((result, callee, args))
}

/// Fold an `i8` integer literal into the low byte, the canonical carrier.
///
/// LLVM prints `i8 -1` as a negative decimal. Keeping the `i32` bit pattern
/// (`0xFFFFFFFF`) beside the canonical `0xFF` would make one byte two words,
/// so every typed site that admits a literal funnels it through here.
fn canonical_i8(ty: Ty, operand: Operand) -> Operand {
    match (ty, operand) {
        (Ty::I8, Operand::U32(value)) => Operand::U32(value & BYTE_VALUE_MASK),
        (Ty::I24, Operand::U32(value)) => Operand::U32(value & I24_VALUE_MASK),
        (_, operand) => operand,
    }
}

/// An operand whose `poison`/`undef` becomes a zero of the expected type.
///
/// LLVM marks values it proved unobservable as `poison`; a shader has to pick
/// something, and any value is as good as another because observing one is
/// undefined behaviour in LLVM too.
fn parse_typed_operand(word: &str, ty: Ty) -> Result<Operand, TranslateError> {
    let word = word.trim().trim_matches(',');
    if word != "poison" && word != "undef" {
        return Ok(canonical_i8(ty, parse_operand(word)?));
    }
    Ok(match ty {
        Ty::Float => Operand::F32(0.0),
        Ty::I1 => Operand::Bool(false),
        Ty::I8 | Ty::I24 | Ty::I32 | Ty::Ptr => Operand::U32(0),
        Ty::FloatPair => {
            return Err(TranslateError::UnsupportedType(format!(
                "{}: an aggregate `poison`/`undef` has no scalar zero; insert both \
                 `{{ float, float }}` members explicitly instead",
                crate::site::describe()
            )));
        }
        // `void` has no value to fill; spelling it out keeps a new `Ty`
        // variant from silently becoming a zero word.
        Ty::Void => return Err(TranslateError::unsupported()),
    })
}

fn parse_operand(word: &str) -> Result<Operand, TranslateError> {
    let w = word.trim().trim_matches(',');
    if let Some(name) = w.strip_prefix('%') {
        return Ok(Operand::Local(name.to_string()));
    }
    if let Some(name) = w.strip_prefix('@') {
        return Ok(Operand::Symbol(name.trim_matches('"').to_string()));
    }
    if w == "true" {
        return Ok(Operand::Bool(true));
    }
    if w == "false" {
        return Ok(Operand::Bool(false));
    }
    if let Some(value) = llvm_hex_f32(w) {
        return Ok(Operand::F32(value));
    }
    if let Ok(value) = w.parse::<f32>()
        && (w.contains('.') || w.contains('e') || w.contains('E'))
    {
        return Ok(Operand::F32(value));
    }
    if let Ok(value) = w.parse::<i64>() {
        // LLVM prints i32 masks as negative decimal; keep the bit pattern.
        return Ok(Operand::U32(value as u32));
    }
    Err(TranslateError::Parse(format!("unknown operand {w}")))
}

/// Hex digits in the `f64` pattern LLVM prints for an `f32` immediate.
const LLVM_F32_HEX_DIGITS: usize = 16;
/// Radix of that pattern.
const HEX_RADIX: u32 = 16;

/// `uitofp`/`sitofp`/`fptosi`/`fptoui`: `op <from> %v to <to>`.
///
/// Both types are part of the semantics: a byte is carried zero-extended, so
/// a conversion that reads the word instead of the byte turns `-1i8` into
/// `255.0`.
fn parse_convert(tokens: &[String]) -> Result<(Ty, Ty, Operand), TranslateError> {
    let mut parts = tokens[skip_flags(tokens, 1)..].iter();
    let from =
        parse_ty(parts.next().ok_or_else(|| {
            TranslateError::Parse("conversion without a source type".to_string())
        })?)?;
    let value = parts
        .next()
        .ok_or_else(|| TranslateError::Parse("conversion without a value".to_string()))?;
    if parts.next().map(String::as_str) != Some("to") {
        return Err(TranslateError::Parse("conversion without `to`".to_string()));
    }
    let to =
        parse_ty(parts.next().ok_or_else(|| {
            TranslateError::Parse("conversion without a destination".to_string())
        })?)?;
    Ok((from, to, parse_typed_operand(value, from)?))
}

/// The integer a float conversion may start from.
fn check_int_to_float(op: &str, from: Ty, to: Ty) -> Result<(), TranslateError> {
    if to != Ty::Float {
        return Err(convert_error(op, from, to, "only `float` is converted to"));
    }
    if !matches!(from, Ty::I8 | Ty::I32) {
        return Err(convert_error(
            op,
            from,
            to,
            "an integer converts to `float` from `i8` or `i32`",
        ));
    }
    Ok(())
}

/// The integer a float conversion may land in.
fn check_float_to_int(op: &str, from: Ty, to: Ty) -> Result<(), TranslateError> {
    if from != Ty::Float {
        return Err(convert_error(
            op,
            from,
            to,
            "only `float` is converted from",
        ));
    }
    if !matches!(to, Ty::I8 | Ty::I32) {
        return Err(convert_error(
            op,
            from,
            to,
            "a float converts to `i8` or `i32`",
        ));
    }
    Ok(())
}

/// The named rejection for an unsupported conversion width pair.
fn convert_error(op: &str, from: Ty, to: Ty, fix: &str) -> TranslateError {
    TranslateError::UnsupportedType(format!(
        "{}: `{op}` from `{}` to `{}` is outside the subset — {fix}",
        crate::site::describe(),
        from.spelling(),
        to.spelling()
    ))
}

/// `zext nneg i1 %c to i32` / `sext i8 %a to i32` / `trunc i32 %a to i8`.
///
/// The leading flags (`nneg` on a widening of a value rustc proved
/// non-negative, `nuw`/`nsw` on a truncation) are hints the lowering already
/// satisfies, so they are skipped rather than read as a type.
fn parse_cast(dst: &str, tokens: &[String]) -> Result<Option<Instr>, TranslateError> {
    let op = match tokens[0].as_str() {
        "zext" => CastOp::Zext,
        "sext" => CastOp::Sext,
        _ => CastOp::Trunc,
    };
    let mut index = skip_flags(tokens, 1);
    let from = parse_ty(
        tokens
            .get(index)
            .ok_or_else(|| TranslateError::Parse("cast without a type".to_string()))?,
    )?;
    index += 1;
    let value = tokens
        .get(index)
        .ok_or_else(|| TranslateError::Parse("cast without a value".to_string()))?;
    let value = parse_typed_operand(value.trim_end_matches(','), from)?;
    if tokens.get(index + 1).map(String::as_str) != Some("to") {
        return Err(TranslateError::Parse("cast without `to`".to_string()));
    }
    let to = parse_ty(
        tokens
            .get(index + 2)
            .ok_or_else(|| TranslateError::Parse("cast without a destination".to_string()))?,
    )?;
    check_cast(op, &tokens[0], from, to)?;
    // Counting a bool is already the select the rest of the subset uses.
    if op == CastOp::Zext && from == Ty::I1 {
        return Ok(Some(Instr::Select {
            dst: dst.to_string(),
            ty: to,
            c: value,
            a: Operand::U32(1),
            b: Operand::U32(0),
        }));
    }
    Ok(Some(Instr::Cast {
        dst: dst.to_string(),
        op,
        from,
        to,
        a: value,
    }))
}

/// The width changes the one-word representation can express.
fn check_cast(op: CastOp, opcode: &str, from: Ty, to: Ty) -> Result<(), TranslateError> {
    let allowed = match op {
        CastOp::Zext => matches!(
            (from, to),
            (Ty::I1, Ty::I8 | Ty::I32) | (Ty::I8, Ty::I32) | (Ty::I24, Ty::I32)
        ),
        CastOp::Sext => matches!((from, to), (Ty::I8, Ty::I32)),
        CastOp::Trunc => {
            matches!(
                (from, to),
                (Ty::I8 | Ty::I32, Ty::I8) | (Ty::I8 | Ty::I32, Ty::I1) | (Ty::I32, Ty::I24)
            )
        }
    };
    if allowed {
        return Ok(());
    }
    Err(TranslateError::UnsupportedType(format!(
        "{}: `{opcode} {} to {}` is outside the subset — the translator carries `i1`, \
         `i8`, `i24` and `i32` in one 32-bit word, so only those widths can be widened or \
         truncated",
        crate::site::describe(),
        from.spelling(),
        to.spelling()
    )))
}

/// LLVM prints an `f32` immediate as the 64-bit pattern of that value widened
/// to `f64` (`0x401ABD0AE0000000`). Narrowing recovers the original `f32`.
fn llvm_hex_f32(word: &str) -> Option<f32> {
    let hex = word.strip_prefix("0x")?;
    if hex.len() != LLVM_F32_HEX_DIGITS || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let bits = u64::from_str_radix(hex, HEX_RADIX).ok()?;
    Some(f64::from_bits(bits) as f32)
}

impl Instr {
    /// Rewrite the names an inlined body defines and the values it reads.
    ///
    /// `prefix` namespaces every local of the inlined function so it cannot
    /// collide with the caller's, and `subst` replaces the inlined parameters
    /// with the arguments at the call site (a parameter is never reassigned, so
    /// substitution is sound).
    ///
    /// # Errors
    ///
    /// [`TranslateError::Unsupported`] when a parameter the body dereferences
    /// was passed as something other than a local name, because only a name can
    /// be a pointer here.
    // qual:allow(srp, nms) reason: "the method rewrites the instruction it is called on; the mutation happens through the destructured fields, which the needless-&mut-self check does not see"
    pub(super) fn inline_rename(
        &mut self,
        prefix: &str,
        subst: &std::collections::HashMap<String, Operand>,
    ) -> Result<(), TranslateError> {
        let mut apply = |operand: &mut Operand| -> Result<(), TranslateError> {
            let Operand::Local(name) = operand else {
                return Ok(());
            };
            // A parameter bound to a constant becomes that constant: the call
            // site's `i32 0` is a value, and turning it into a name was what
            // made a helper with a constant offset un-inlinable.
            match subst.get(name.as_str()) {
                Some(replacement) => {
                    *operand = replacement.clone();
                    Ok(())
                }
                None => {
                    *name = format!("{prefix}{name}");
                    Ok(())
                }
            }
        };
        let define = |dst: &mut String| *dst = format!("{prefix}{dst}");
        let pointer = |name: &mut String| -> Result<(), TranslateError> {
            *name = namespaced(name, prefix, subst)?;
            Ok(())
        };
        match self {
            Self::FAdd { dst, a, b }
            | Self::FMul { dst, a, b }
            | Self::FSub { dst, a, b }
            | Self::FDiv { dst, a, b }
            | Self::Add { dst, a, b }
            | Self::Sub { dst, a, b }
            | Self::Mul { dst, a, b }
            | Self::UDiv { dst, a, b }
            | Self::SDiv { dst, a, b }
            | Self::URem { dst, a, b }
            | Self::SRem { dst, a, b }
            | Self::And { dst, a, b }
            | Self::Or { dst, a, b }
            | Self::Xor { dst, a, b, .. }
            | Self::Shl { dst, a, b }
            | Self::LShr { dst, a, b }
            | Self::AShr { dst, a, b }
            | Self::Fcmp { dst, a, b, .. }
            | Self::Icmp { dst, a, b, .. } => {
                define(dst);
                apply(a)?;
                apply(b)?;
            }
            Self::FNeg { dst, a }
            | Self::Uitofp { dst, a, .. }
            | Self::Sitofp { dst, a, .. }
            | Self::Fptoui { dst, a, .. }
            | Self::Fptosi { dst, a, .. }
            | Self::Bitcast { dst, a, .. }
            | Self::Cast { dst, a, .. }
            | Self::Freeze { dst, a, .. } => {
                define(dst);
                apply(a)?;
            }
            Self::Select {
                dst,
                ty: _,
                c,
                a,
                b,
            } => {
                define(dst);
                apply(c)?;
                apply(a)?;
                apply(b)?;
            }
            Self::Call { dst, args, .. } => {
                define(dst);
                args.iter_mut().try_for_each(&mut apply)?;
            }
            Self::CallVoid { args, .. } => args.iter_mut().try_for_each(&mut apply)?,
            Self::Ret { a } => apply(a)?,
            Self::RetVoid => {}
            Self::Phi { dst, incoming, .. } => {
                define(dst);
                for (value, predecessor) in incoming {
                    apply(value)?;
                    // Predecessors are blocks of the callee: they always move
                    // into the inlined namespace. Leaving them unprefixed made
                    // the edge from the prefixed latch unfindable at lowering.
                    *predecessor = format!("{prefix}{predecessor}");
                }
            }
            Self::Alloca { dst, .. } => define(dst),
            Self::GetElementPtr {
                dst, base, index, ..
            } => {
                define(dst);
                apply(index)?;
                if let PtrBase::Local(name) = base {
                    pointer(name)?;
                }
            }
            Self::Load { dst, ptr, .. } => {
                define(dst);
                pointer(ptr)?;
            }
            Self::Store { ptr, value, .. } => {
                pointer(ptr)?;
                apply(value)?;
            }
            Self::ExtractValue { dst, aggregate, .. } => {
                define(dst);
                apply(aggregate)?;
            }
            Self::InsertValue {
                dst,
                aggregate,
                value,
                ..
            } => {
                define(dst);
                if let Some(aggregate) = aggregate {
                    apply(aggregate)?;
                }
                apply(value)?;
            }
        }
        Ok(())
    }

    /// Every value this instruction reads.
    pub(super) fn each_operand<'a>(&'a self, mut visit: impl FnMut(&'a Operand)) {
        match self {
            Self::FAdd { a, b, .. }
            | Self::FMul { a, b, .. }
            | Self::FSub { a, b, .. }
            | Self::FDiv { a, b, .. }
            | Self::Add { a, b, .. }
            | Self::Sub { a, b, .. }
            | Self::Mul { a, b, .. }
            | Self::UDiv { a, b, .. }
            | Self::SDiv { a, b, .. }
            | Self::URem { a, b, .. }
            | Self::SRem { a, b, .. }
            | Self::And { a, b, .. }
            | Self::Or { a, b, .. }
            | Self::Xor { a, b, .. }
            | Self::Shl { a, b, .. }
            | Self::LShr { a, b, .. }
            | Self::AShr { a, b, .. }
            | Self::Fcmp { a, b, .. }
            | Self::Icmp { a, b, .. } => visit_pair(a, b, &mut visit),
            Self::FNeg { a, .. }
            | Self::Uitofp { a, .. }
            | Self::Sitofp { a, .. }
            | Self::Fptoui { a, .. }
            | Self::Fptosi { a, .. }
            | Self::Bitcast { a, .. }
            | Self::Cast { a, .. }
            | Self::Freeze { a, .. }
            | Self::Ret { a } => {
                visit(a);
            }
            Self::Select { c, a, b, .. } => visit_triple(c, a, b, &mut visit),
            Self::GetElementPtr { index, .. } => visit(index),
            Self::Store { value, .. } => visit(value),
            Self::ExtractValue { aggregate, .. } => visit(aggregate),
            Self::InsertValue {
                aggregate, value, ..
            } => {
                if let Some(aggregate) = aggregate {
                    visit(aggregate);
                }
                visit(value);
            }
            Self::Alloca { .. } | Self::Load { .. } => {}
            Self::Call { args, .. } | Self::CallVoid { args, .. } => {
                args.iter().for_each(&mut visit);
            }
            Self::Phi { incoming, .. } => {
                incoming.iter().for_each(|(value, _)| visit(value));
            }
            Self::RetVoid => {}
        }
    }

    /// Name this instruction writes, when it writes one.
    pub(super) fn defined(&self) -> Option<&str> {
        match self {
            Self::CallVoid { .. } | Self::Store { .. } | Self::Ret { .. } | Self::RetVoid => None,
            Self::FAdd { dst, .. }
            | Self::FMul { dst, .. }
            | Self::FSub { dst, .. }
            | Self::FDiv { dst, .. }
            | Self::FNeg { dst, .. }
            | Self::Add { dst, .. }
            | Self::Sub { dst, .. }
            | Self::Mul { dst, .. }
            | Self::UDiv { dst, .. }
            | Self::SDiv { dst, .. }
            | Self::URem { dst, .. }
            | Self::SRem { dst, .. }
            | Self::And { dst, .. }
            | Self::Or { dst, .. }
            | Self::Xor { dst, .. }
            | Self::Shl { dst, .. }
            | Self::LShr { dst, .. }
            | Self::AShr { dst, .. }
            | Self::Fcmp { dst, .. }
            | Self::Icmp { dst, .. }
            | Self::Select { dst, .. }
            | Self::Uitofp { dst, .. }
            | Self::Sitofp { dst, .. }
            | Self::Fptoui { dst, .. }
            | Self::Fptosi { dst, .. }
            | Self::Bitcast { dst, .. }
            | Self::Cast { dst, .. }
            | Self::Freeze { dst, .. }
            | Self::Call { dst, .. }
            | Self::Phi { dst, .. }
            | Self::Alloca { dst, .. }
            | Self::GetElementPtr { dst, .. }
            | Self::ExtractValue { dst, .. }
            | Self::InsertValue { dst, .. }
            | Self::Load { dst, .. } => Some(dst),
        }
    }

    /// Whether this instruction writes `name`.
    pub(super) fn defines(&self, name: &str) -> bool {
        match self {
            Self::CallVoid { .. } | Self::Store { .. } | Self::Ret { .. } | Self::RetVoid => false,
            Self::FAdd { dst, .. }
            | Self::FMul { dst, .. }
            | Self::FSub { dst, .. }
            | Self::FDiv { dst, .. }
            | Self::FNeg { dst, .. }
            | Self::Add { dst, .. }
            | Self::Sub { dst, .. }
            | Self::Mul { dst, .. }
            | Self::UDiv { dst, .. }
            | Self::SDiv { dst, .. }
            | Self::URem { dst, .. }
            | Self::SRem { dst, .. }
            | Self::And { dst, .. }
            | Self::Or { dst, .. }
            | Self::Xor { dst, .. }
            | Self::Shl { dst, .. }
            | Self::LShr { dst, .. }
            | Self::AShr { dst, .. }
            | Self::Fcmp { dst, .. }
            | Self::Icmp { dst, .. }
            | Self::Select { dst, .. }
            | Self::Uitofp { dst, .. }
            | Self::Sitofp { dst, .. }
            | Self::Fptoui { dst, .. }
            | Self::Fptosi { dst, .. }
            | Self::Bitcast { dst, .. }
            | Self::Cast { dst, .. }
            | Self::Freeze { dst, .. }
            | Self::Call { dst, .. }
            | Self::Phi { dst, .. }
            | Self::Alloca { dst, .. }
            | Self::GetElementPtr { dst, .. }
            | Self::ExtractValue { dst, .. }
            | Self::InsertValue { dst, .. }
            | Self::Load { dst, .. } => dst == name,
        }
    }

    /// Result type, when the opcode determines it.
    pub(super) fn value_ty(&self) -> Option<Ty> {
        match self {
            Self::FAdd { .. }
            | Self::FMul { .. }
            | Self::FSub { .. }
            | Self::FDiv { .. }
            | Self::FNeg { .. }
            | Self::Uitofp { .. }
            | Self::Sitofp { .. } => Some(Ty::Float),
            Self::Add { .. }
            | Self::Sub { .. }
            | Self::Mul { .. }
            | Self::UDiv { .. }
            | Self::SDiv { .. }
            | Self::URem { .. }
            | Self::SRem { .. }
            | Self::And { .. }
            | Self::Or { .. }
            | Self::Shl { .. }
            | Self::LShr { .. }
            | Self::AShr { .. } => Some(Ty::I32),
            Self::Xor { ty, .. } => Some(*ty),
            Self::Fptoui { to, .. } | Self::Fptosi { to, .. } => Some(*to),
            Self::Fcmp { .. } | Self::Icmp { .. } => Some(Ty::I1),
            Self::ExtractValue { .. } => Some(Ty::Float),
            Self::InsertValue { .. } => Some(Ty::FloatPair),
            Self::Phi { ty, .. } => Some(*ty),
            Self::Bitcast { to, .. } => Some(*to),
            Self::Cast { to, .. } => Some(*to),
            Self::Freeze { ty, .. } => Some(*ty),
            Self::Select { ty, .. } => Some(*ty),
            Self::Call { ty, .. } => Some(*ty),
            Self::Load { ty, .. } => Some(*ty),
            Self::Alloca { .. } | Self::GetElementPtr { .. } | Self::Store { .. } => None,
            Self::CallVoid { .. } | Self::Ret { .. } | Self::RetVoid => None,
        }
    }
}

fn visit_pair<'a>(a: &'a Operand, b: &'a Operand, visit: &mut impl FnMut(&'a Operand)) {
    visit(a);
    visit(b);
}

fn visit_triple<'a>(
    a: &'a Operand,
    b: &'a Operand,
    c: &'a Operand,
    visit: &mut impl FnMut(&'a Operand),
) {
    visit(a);
    visit(b);
    visit(c);
}

/// Split on `,` ignoring nesting depth.
///
/// Braces matter as much as parentheses here: `{ float, float }` is one
/// literal struct, and splitting inside it turns one parameter or instruction
/// operand into two pieces of nonsense.
fn split_top(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for ch in text.chars() {
        match ch {
            '(' | '<' | '[' | '{' => {
                depth += 1;
                current.push(ch);
            }
            ')' | '>' | ']' | '}' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                out.push(current);
                current = String::new();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        out.push(current);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Instr, Operand, Terminator, Ty, parse_body};

    /// Run one instruction through the body parser, which owns the single
    /// address-space scan, and return the instruction it produced.
    fn body_instr(line: &str) -> Instr {
        let body = vec![
            "start:".to_string(),
            line.to_string(),
            "ret void".to_string(),
        ];
        let func = parse_body("f", Ty::Void, &[], &body, &[]).expect(line);
        assert_eq!(func.blocks.len(), 1, "{line}");
        func.blocks[0].instrs[0].clone()
    }

    /// Every instruction form that can spell a pointer type accepts the
    /// explicit default space exactly like a bare `ptr`.
    #[test]
    fn explicit_default_address_space_is_stripped_from_pointer_operands() {
        let local = |name: &str| Operand::Local(name.to_string());
        let cases = [
            (
                "%p = phi ptr addrspace(0) [ %a, %left ], [ %b, %right ]",
                Instr::Phi {
                    dst: "p".to_string(),
                    ty: Ty::Ptr,
                    incoming: vec![
                        (local("a"), "left".to_string()),
                        (local("b"), "right".to_string()),
                    ],
                },
            ),
            (
                "%s = select i1 %c, ptr addrspace(0) %a, ptr addrspace(0) %b",
                Instr::Select {
                    dst: "s".to_string(),
                    ty: Ty::Ptr,
                    c: local("c"),
                    a: local("a"),
                    b: local("b"),
                },
            ),
            (
                "store ptr addrspace(0) %v, ptr %slot",
                Instr::Store {
                    ptr: "slot".to_string(),
                    value: local("v"),
                    ty: Ty::Ptr,
                },
            ),
            (
                "%r = call ptr addrspace(0) @f()",
                Instr::Call {
                    dst: "r".to_string(),
                    ty: Ty::Ptr,
                    callee: "f".to_string(),
                    args: Vec::new(),
                },
            ),
        ];
        for (line, expected) in cases {
            assert_eq!(body_instr(line), expected, "{line}");
        }
        // `addrspace(0)` is stripped before the pointer rule, so `icmp` on a
        // pointer names that rule instead of an unknown `addrspace` token.
        let line = "%c = icmp eq ptr addrspace(0) %a, %b";
        let body = vec![
            "start:".to_string(),
            line.to_string(),
            "ret void".to_string(),
        ];
        let message = parse_body("f", Ty::Void, &[], &body, &[])
            .expect_err(line)
            .to_string();
        assert!(
            message.contains("ptr") && !message.contains("unknown llvm type"),
            "{line}: {message}"
        );
    }

    /// The body owns the single address-space scan and hands the normalized
    /// terminator to `parse_term`.
    #[test]
    fn explicit_default_address_space_is_stripped_from_a_body_terminator() {
        let body = vec!["start:".to_string(), "ret ptr addrspace(0) %p".to_string()];
        let func = parse_body("f", Ty::Void, &[], &body, &[]).expect("ret");
        assert_eq!(
            func.blocks[0].term,
            Terminator::Ret(Some(Operand::Local("p".to_string())))
        );
    }

    /// A discarded `void` call keeps its arguments whatever marker precedes it,
    /// because the marker qualifies the call's position and not its shape.
    #[test]
    fn a_tail_marker_is_dropped_before_a_discarded_call() {
        for line in [
            "call void @f()",
            "tail call void @f()",
            "musttail call void @f()",
            "notail call void @f()",
        ] {
            assert_eq!(
                body_instr(line),
                Instr::CallVoid {
                    callee: "f".to_string(),
                    args: Vec::new(),
                },
                "{line}"
            );
        }
    }

    /// A discarded `ptr` result is rejected by name at the parse step, so it
    /// never becomes an untyped `CallVoid` that lowering cannot check.
    #[test]
    fn a_discarded_pointer_call_is_rejected_at_the_parse_step() {
        for line in [
            "call ptr @f()",
            "tail call ptr @f()",
            "musttail call ptr @f()",
            "notail call ptr @f()",
        ] {
            let body = vec![
                "start:".to_string(),
                line.to_string(),
                "ret void".to_string(),
            ];
            let error = parse_body("f", Ty::Void, &[], &body, &[]).expect_err(line);
            let message = error.to_string();
            assert!(
                message.contains("call to `f` returns a pointer"),
                "{line}: {message}"
            );
        }
    }

    /// A tail marker drops but does not change the result type or arguments of
    /// a call with a typed result, like a float-returning one.
    #[test]
    fn a_tail_marker_is_dropped_before_a_valued_call() {
        let local = |name: &str| Operand::Local(name.to_string());
        for line in [
            "%v = call float @g()",
            "%v = tail call float @g()",
            "%v = musttail call float @g()",
            "%v = notail call float @g()",
        ] {
            assert_eq!(
                body_instr(line),
                Instr::Call {
                    dst: "v".to_string(),
                    ty: Ty::Float,
                    callee: "g".to_string(),
                    args: Vec::new(),
                },
                "{line}"
            );
        }
        for line in [
            "%v = call float @g(float %x)",
            "%v = tail call float @g(float %x)",
            "%v = musttail call float @g(float %x)",
            "%v = notail call float @g(float %x)",
        ] {
            assert_eq!(
                body_instr(line),
                Instr::Call {
                    dst: "v".to_string(),
                    ty: Ty::Float,
                    callee: "g".to_string(),
                    args: vec![local("x")],
                },
                "{line}"
            );
        }
    }
}
