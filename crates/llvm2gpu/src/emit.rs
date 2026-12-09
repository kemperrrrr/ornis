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
/// shadow pool) behind `CUBE_ARRAY_TEXTURES`; everything else this translator
/// emits is core. Asking for the capability only when the module declares such
/// a type keeps the gate meaningful for every other pass.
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
    capabilities
}

// qual:allow(iosp) reason: "one pass sorts a declaration block or leaves an initializer in source order"
/// Sorts a run of `var` declarations by variable name.
///
/// LLVM's SROA pass names those locals the same way on every platform and
/// then emits them in an order that depends on the host. WGSL uses the
/// names. A run containing an initializer stays in source order, because
/// sorting it could put `var b = a` above `var a`. SPIR-V is emitted from
/// the naga module, not from this text. Line endings become `\n`.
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
        if block.iter().all(|declaration| !declaration.contains('=')) {
            block.sort_by(|left, right| var_name(left).cmp(var_name(right)));
        }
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
    let wgsl = canonical_wgsl(
        &naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
            .map_err(|err| entry_context(&entries, err.to_string()))?,
    );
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

    #[test]
    fn leading_var_declarations_sort_by_name() {
        let swapped = "fn main() {\n    var b: i32;\n    var a: i32;\n    let x = a;\n}\n";
        let sorted = "fn main() {\n    var a: i32;\n    var b: i32;\n    let x = a;\n}\n";
        assert_eq!(canonical_wgsl(swapped), sorted);
        assert_eq!(canonical_wgsl(sorted), sorted);
    }

    #[test]
    fn an_initializer_keeps_declaration_order() {
        let source = "var b = a;\nvar a: i32;\n";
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
