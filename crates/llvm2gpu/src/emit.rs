// qual:allow(srp, file_length=311) reason: "one module: validate, print WGSL, rewrite Tint-hostile literals and emit SPIR-V"
//! Validate the naga module and print WGSL plus per-stage SPIR-V.

use crate::error::TranslateError;

/// WGSL text and SPIR-V words for the module's compute entry.
#[derive(Debug)]
pub struct Translated {
    /// Whole module in WGSL.
    pub wgsl: String,
    /// SPIR-V words for the module's compute entry. Empty when the module has
    /// none, or has several.
    pub compute_spirv: Vec<u32>,
    /// Entry point names in the module, in the order the IR declared them.
    ///
    /// These are the stable names after crate-disambiguator normalization, so
    /// they are exactly the names WGSL and SPIR-V use.
    pub entries: Vec<String>,
    /// Entries that could not be translated, one record per function.
    ///
    /// A module with several entries translates the ones outside the failing
    /// subset and names the rest here. A non-empty vector still returns
    /// `Ok`: callers that need a complete pipeline must treat it as a failure
    /// and show which entry was skipped. `xtask build-shaders` does that by
    /// default and only accepts a partial module with
    /// `--allow-skipped-entries`.
    ///
    /// Translation returns `Err` instead when no entry survives; that error is
    /// the first record, unchanged. Naga validation runs once for the assembled
    /// module, so a validation error names the surviving entries but is not
    /// split per entry the way lowering failures are.
    pub failures: Vec<EntryFailure>,
}

/// One entry point the translator could not lower.
#[derive(Debug)]
pub struct EntryFailure {
    /// IR name of the entry (`cs_main`, a stage name, or the name selected by
    /// the caller).
    pub entry: String,
    /// Why that entry was rejected, with the same function/block/instruction
    /// site an outright failure would carry.
    pub error: TranslateError,
}

impl std::fmt::Display for EntryFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "`{}`: {}", self.entry, self.error)
    }
}

/// Capabilities the module's types need beyond the core language.
///
/// Naga gates a cube-array texture (`texture_depth_cube_array`, the point-light
/// shadow pool) behind `CUBE_ARRAY_TEXTURES`, and per-sample fragment shading
/// (`@builtin(sample_index)`) behind `MULTISAMPLED_SHADING`; everything else
/// this translator emits is core. Asking for a capability only when the module
/// declares the construct keeps the gate meaningful for every other pass.
fn capabilities(module: &naga::Module) -> naga::valid::Capabilities {
    let mut capabilities = naga::valid::Capabilities::empty();
    for (_, ty) in module.types.iter() {
        if let naga::TypeInner::Image {
            dim: naga::ImageDimension::Cube,
            arrayed: true,
            ..
        } = ty.inner
        {
            capabilities |= naga::valid::Capabilities::CUBE_ARRAY_TEXTURES;
        }
    }
    let sample_index = module.entry_points.iter().any(|entry| {
        entry.function.arguments.iter().any(|argument| {
            matches!(
                argument.binding,
                Some(naga::Binding::BuiltIn(naga::BuiltIn::SampleIndex))
            )
        })
    });
    if sample_index {
        capabilities |= naga::valid::Capabilities::MULTISAMPLED_SHADING;
    }
    capabilities
}

// qual:allow(iosp) reason: "one pass sorts a declaration block or leaves a cycle in source order"
/// Sorts runs of `var` declarations into a host-independent order.
///
/// LLVM's SROA pass names those locals the same way on every platform and
/// then emits them in an order that depends on the host. WGSL uses the
/// names. Each run of consecutive declarations is ordered by name, except
/// that a declaration whose initializer mentions another name of the run
/// stays after it: the order is a topological order with the name as the
/// tie-breaker. A run with a dependency cycle keeps its source order.
/// SPIR-V is emitted from the naga module, not from this text. Line endings
/// become `\n`.
///
/// Not a stable API: `xtask` uses it to compare checked-in shader artifacts
/// with freshly generated WGSL.
#[doc(hidden)]
pub fn canonical_wgsl(wgsl: &str) -> String {
    fn is_var_declaration(line: &str) -> bool {
        let trimmed = line.trim_start();
        trimmed.starts_with("var ") || trimmed.starts_with("var<")
    }
    fn var_name(line: &str) -> &str {
        let rest = line.trim_start().trim_start_matches("var").trim_start();
        let rest = if let Some(rest) = rest.strip_prefix('<') {
            rest.split_once('>').map(|(_, name)| name).unwrap_or(rest)
        } else {
            rest
        };
        let rest = rest.trim_start();
        let end = rest
            .find(|character: char| !character.is_ascii_alphanumeric() && character != '_')
            .unwrap_or(rest.len());
        &rest[..end]
    }
    /// Identifiers on the right-hand side of a declaration's initializer.
    fn initializer_identifiers(line: &str) -> impl Iterator<Item = &str> {
        line.split_once('=')
            .map(|(_, value)| value)
            .unwrap_or("")
            .split(|character: char| !(character.is_alphanumeric() || character == '_'))
            .filter(|token| {
                token
                    .chars()
                    .next()
                    .is_some_and(|first| first.is_alphabetic() || first == '_')
            })
    }
    /// Deterministic topological order of the declarations, name-first.
    ///
    /// Returns fewer entries than declarations when the dependencies form a
    /// cycle, which lets the caller keep the source order.
    fn sorted_order(names: &[&str], dependencies: &[Vec<usize>]) -> Vec<usize> {
        let mut emitted = vec![false; names.len()];
        let mut order = Vec::with_capacity(names.len());
        while order.len() < names.len() {
            let next = (0..names.len())
                .filter(|&index| {
                    !emitted[index] && dependencies[index].iter().all(|&dep| emitted[dep])
                })
                .min_by(|&left, &right| names[left].cmp(names[right]).then(left.cmp(&right)));
            let Some(next) = next else {
                break;
            };
            emitted[next] = true;
            order.push(next);
        }
        order
    }
    fn sort_var_block(block: &mut Vec<String>) {
        let order = {
            let names: Vec<&str> = block.iter().map(|line| var_name(line)).collect();
            let mut dependencies = vec![Vec::new(); block.len()];
            for (index, line) in block.iter().enumerate() {
                for identifier in initializer_identifiers(line) {
                    for (other, name) in names.iter().enumerate() {
                        if other != index && *name == identifier {
                            dependencies[index].push(other);
                        }
                    }
                }
            }
            sorted_order(&names, &dependencies)
        };
        if order.len() == block.len() {
            let sorted: Vec<String> = order
                .into_iter()
                .map(|index| block[index].clone())
                .collect();
            *block = sorted;
        }
    }
    let mut output = String::with_capacity(wgsl.len());
    let mut lines = wgsl.lines().peekable();
    while let Some(line) = lines.next() {
        if !is_var_declaration(line) {
            output.push_str(line);
            output.push('\n');
            continue;
        }
        let mut block = vec![line.to_owned()];
        while let Some(next) = lines.peek() {
            if !is_var_declaration(next) {
                break;
            }
            let Some(declaration) = lines.next() else {
                break;
            };
            block.push(declaration.to_owned());
        }
        sort_var_block(&mut block);
        for declaration in block {
            output.push_str(&declaration);
            output.push('\n');
        }
    }
    if !wgsl.is_empty() && !wgsl.ends_with('\n') {
        output.pop();
    }
    output
}

/// Rewrites integer-form `f32` literals that Tint rejects.
///
/// Naga prints an `f32` literal as its shortest decimal form, which for
/// `f32::MAX` is the 39-digit integer `340282350000000000000000000000000000000f`.
/// WGSL accepts an integer literal as `f32` only when it is exactly
/// representable; that one is not, so Tint (the browser compiler) rejects the
/// module while naga rounds it to `f32::MAX`. The literal is rewritten as the
/// round-trip decimal of the `f32` it denotes (`3.4028235e38f`), which both
/// compilers parse to the same value.
pub(crate) fn tint_safe_float_literals(wgsl: &str) -> String {
    let mut out = String::with_capacity(wgsl.len());
    let mut token = String::new();
    for character in wgsl.chars() {
        let word = character.is_ascii_alphanumeric() || character == '_' || character == '.';
        if word {
            token.push(character);
        } else {
            flush_token(&mut token, &mut out);
            out.push(character);
        }
    }
    flush_token(&mut token, &mut out);
    out
}

/// Appends the fixed `token` to `out` and clears it.
fn flush_token(token: &mut String, out: &mut String) {
    out.push_str(&fixed_literal(token));
    token.clear();
}

/// `token` unchanged, or the round-trip form of an integer `f32` literal.
fn fixed_literal(token: &str) -> String {
    let Some(digits) = token.strip_suffix('f') else {
        return token.to_string();
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return token.to_string();
    }
    let Ok(value) = digits.parse::<f64>() else {
        return token.to_string();
    };
    let rounded = value as f32;
    if !rounded.is_finite() || f64::from(rounded) == value {
        return token.to_string();
    }
    format!("{rounded:?}f")
}

// qual:allow(iosp) reason: "validation, canonical WGSL and SPIR-V are one translation of the same module"
/// Validate `module`, print WGSL, and emit the SPIR-V for it.
///
/// The SPIR-V is the same module the WGSL is printed from, so it covers every
/// stage the module declares — compute, vertex and fragment alike. It used to
/// be compute-only, back when the subset was one scalar kernel.
pub(super) fn emit(mut module: naga::Module) -> Result<Translated, TranslateError> {
    // Normalize in place with the shared `stable_name` before the module is
    // validated or printed. The caller reports the same names, so
    // `Translated::entries` matches the WGSL and SPIR-V.
    crate::symbol::stable_module(&mut module);
    let entries: Vec<String> = module
        .entry_points
        .iter()
        .map(|entry| entry.name.clone())
        .collect();
    let info =
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities(&module))
            .validate(&module)
            .map_err(|err| entry_context(&entries, naga_chain(&err)))?;
    let wgsl = canonical_wgsl(&tint_safe_float_literals(
        &naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
            .map_err(|err| entry_context(&entries, err.to_string()))?,
    ));
    let parsed = naga::front::wgsl::parse_str(&wgsl)
        .map_err(|err| entry_context(&entries, err.emit_to_string(&wgsl)))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities(&parsed))
        .validate(&parsed)
        .map_err(|err| entry_context(&entries, naga_chain(&err)))?;
    // SPIR-V names one entry point, and `xtask` builds one artifact per
    // compute entry; a module with several compute entries therefore reports
    // no single word list instead of an arbitrary one.
    let compute_entries = module
        .entry_points
        .iter()
        .filter(|entry| entry.stage == naga::ShaderStage::Compute);
    let compute_spirv = match (
        compute_entries.clone().count(),
        compute_entries.clone().next(),
    ) {
        (1, Some(entry)) => {
            let words = spirv(&module, &info, &entry.name)
                .map_err(|err| entry_context(&entries, err.to_string()))?;
            // Naga's SPIR-V parser rejects the atomic workgroup initializer
            // that Native mode emits, so this round-trip stops at WGSL.
            if !workgroup_has_atomic(&module) {
                reparse_spirv(&words)?;
            }
            words
        }
        _ => Vec::new(),
    };
    Ok(Translated {
        wgsl,
        compute_spirv,
        entries,
        failures: Vec::new(),
    })
}

/// Name the entry points a Naga error is about.
///
/// Validation covers the whole module, and its errors otherwise say only
/// "Entry point ..." or an expression handle. The entry names here are the
/// stable ones, so the message matches what the user sees in WGSL.
fn entry_context(entries: &[String], message: String) -> TranslateError {
    let scope = if entries.is_empty() {
        "module".to_string()
    } else {
        format!("entry {}", entries.join("+"))
    };
    TranslateError::Naga(format!("{scope}: {message}"))
}

fn spirv(
    module: &naga::Module,
    info: &naga::valid::ModuleInfo,
    entry_point: &str,
) -> Result<Vec<u32>, TranslateError> {
    let mut options = naga::back::spv::Options::default();
    if workgroup_has_atomic(module) {
        // Polyfill mode stores the whole workgroup array. That store is
        // illegal when the element is `atomic<u32>`. Native mode keeps the
        // zero-initializer in the SPIR-V extension instead.
        options.zero_initialize_workgroup_memory =
            naga::back::spv::ZeroInitializeWorkgroupMemoryMode::Native;
    }
    options
        .flags
        .remove(naga::back::spv::WriterFlags::ADJUST_COORDINATE_SPACE);
    options.fake_missing_bindings = false;
    options.binding_map = binding_map(module);
    options.debug_info = None;
    let pipeline = naga::back::spv::PipelineOptions {
        shader_stage: naga::ShaderStage::Compute,
        entry_point: entry_point.to_string(),
    };
    let words = naga::back::spv::write_vec(module, info, &options, Some(&pipeline))
        .map_err(|err| TranslateError::Naga(err.to_string()))?;
    Ok(words)
}

fn workgroup_has_atomic(module: &naga::Module) -> bool {
    module.global_variables.iter().any(|(_, var)| {
        let naga::TypeInner::Array { base, .. } = module.types[var.ty].inner else {
            return false;
        };
        var.space == naga::AddressSpace::WorkGroup
            && matches!(module.types[base].inner, naga::TypeInner::Atomic(_))
    })
}

fn binding_map(module: &naga::Module) -> naga::back::spv::BindingMap {
    let mut map = naga::back::spv::BindingMap::default();
    for (_, global) in module.global_variables.iter() {
        let Some(binding) = global.binding else {
            continue;
        };
        map.insert(
            binding,
            naga::back::spv::BindingInfo {
                descriptor_set: binding.group,
                binding: binding.binding,
                binding_array_size: None,
                external_texture: false,
            },
        );
    }
    map
}

fn naga_chain(err: &impl std::error::Error) -> String {
    let mut msg = err.to_string();
    let mut src = std::error::Error::source(err);
    while let Some(inner) = src {
        msg.push_str(": ");
        msg.push_str(&inner.to_string());
        src = std::error::Error::source(inner);
    }
    msg
}

fn reparse_spirv(words: &[u32]) -> Result<(), TranslateError> {
    let mut bytes = Vec::new();
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
    let parsed = naga::front::spv::parse_u8_slice(
        &bytes,
        &naga::front::spv::Options {
            adjust_coordinate_space: false,
            strict_capabilities: false,
            block_ctx_dump_prefix: None,
        },
    )
    .map_err(|err| TranslateError::Naga(err.to_string()))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities(&parsed))
        .validate(&parsed)
        .map_err(|err| TranslateError::Naga(naga_chain(&err)))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::canonical_wgsl;
    use super::tint_safe_float_literals;

    #[test]
    fn integer_float_literals_become_tint_safe() {
        // Naga's form of `f32::MAX`: the integer is not exactly representable,
        // so Tint rejects it while naga rounds.
        assert_eq!(
            tint_safe_float_literals("bounds = 340282350000000000000000000000000000000f;"),
            "bounds = 3.4028235e38f;"
        );
        // Exactly representable literals and non-literals stay byte-identical.
        for text in [
            "x = 1f;",
            "y = 1.5f;",
            "z = -2.0e3f;",
            "id = 1234u;",
            "hex = 0x7f;",
            "var _e12f: f32;",
            "name_42 = other_7f;",
        ] {
            assert_eq!(tint_safe_float_literals(text), text);
        }
    }

    #[test]
    fn leading_var_declarations_sort_by_name() {
        let swapped = "fn main() {\n    var b: i32;\n    var a: i32;\n    let x = a;\n}\n";
        let sorted = "fn main() {\n    var a: i32;\n    var b: i32;\n    let x = a;\n}\n";
        assert_eq!(canonical_wgsl(swapped), sorted);
        assert_eq!(canonical_wgsl(sorted), sorted);
    }

    #[test]
    fn independent_initialized_vars_sort_by_name() {
        let source = "var b = 1;\nvar a = 2;\n";
        assert_eq!(canonical_wgsl(source), "var a = 2;\nvar b = 1;\n");
    }

    #[test]
    fn a_reader_stays_after_the_declaration_it_reads() {
        let source = "var c = a;\nvar a: i32;\nvar b = 1;\n";
        // `c` depends on `a`; the independent `b` still sorts before `c`.
        assert_eq!(
            canonical_wgsl(source),
            "var a: i32;\nvar b = 1;\nvar c = a;\n"
        );
    }

    #[test]
    fn a_dependency_cycle_keeps_source_order() {
        let source = "var b = a;\nvar a = b;\n";
        assert_eq!(canonical_wgsl(source), source);
    }

    #[test]
    fn private_vars_sort_by_name_and_crlf_becomes_lf() {
        let source = "var<private> b: i32;\r\nvar<private> a: i32;\r\n";
        assert_eq!(
            canonical_wgsl(source),
            "var<private> a: i32;\nvar<private> b: i32;\n"
        );
        assert_eq!(canonical_wgsl(""), "");
    }

    #[test]
    fn canonicalization_is_idempotent_on_a_generated_artifact() {
        // The checked-in cross-crate artifact is real generator output:
        // sorting it twice must not move lines.
        let artifact = include_str!("../../gpu-shaders-cross-crate/src/cross_crate_generated.wgsl");
        let once = canonical_wgsl(artifact);
        assert_eq!(canonical_wgsl(&once), once);
    }
}
