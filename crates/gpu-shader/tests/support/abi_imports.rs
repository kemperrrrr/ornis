//! Wasm import metadata parsing for the typed/raw ABI parity tests.
//!
//! LLVM parameter attributes such as `noundef` do not change the wasm ABI, so
//! the comparison keeps scalar types and ignores those attributes.

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportSignature {
    pub(crate) module: String,
    pub(crate) name: String,
    pub(crate) params: String,
    pub(crate) result: String,
}

fn attribute_value(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Imports called by the entry body, including their module and full scalar
/// signature. Typed kernels carry a mangled Rust name plus LLVM import
/// attributes; raw kernels carry the same attributes on their extern block.
pub(crate) fn import_signatures(ir: &str) -> Vec<ImportSignature> {
    // Attribute groups carry the import module and name; declarations point
    // at a group.
    let mut groups: std::collections::BTreeMap<String, (String, String)> =
        std::collections::BTreeMap::new();
    for line in ir.lines() {
        if !line.starts_with("attributes #") {
            continue;
        }
        let Some(id) = line
            .strip_prefix("attributes #")
            .and_then(|rest| rest.split_whitespace().next())
        else {
            continue;
        };
        let Some(name) = attribute_value(line, "wasm-import-name") else {
            continue;
        };
        let module = attribute_value(line, "wasm-import-module").unwrap_or_default();
        groups.insert(id.to_string(), (name, module));
    }
    let mut linked: std::collections::BTreeMap<String, ImportSignature> =
        std::collections::BTreeMap::new();
    for line in ir.lines() {
        let Some(body) = line.strip_prefix("declare ") else {
            continue;
        };
        let Some(at) = body.find('@').map(|at| at + 1) else {
            continue;
        };
        let Some(open) = body.find('(') else {
            continue;
        };
        if open < at {
            continue;
        }
        let Some(close) = body[open + 1..].find(')').map(|end| end + open + 1) else {
            continue;
        };
        let Some(group) = body.rsplit('#').next().map(str::trim) else {
            continue;
        };
        let Some((name, module)) = groups.get(group) else {
            continue;
        };
        let params = body[open + 1..close]
            .split(',')
            .map(|param| {
                param
                    .split_whitespace()
                    .find(|word| {
                        !matches!(
                            *word,
                            "noundef"
                                | "nonnull"
                                | "zeroext"
                                | "signext"
                                | "byval"
                                | "sret"
                                | "nest"
                                | "returned"
                        )
                    })
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(",");
        let result = body[..at - 1]
            .split_whitespace()
            .rfind(|word| !matches!(*word, "dso_local" | "noundef" | "unnamed_addr"))
            .unwrap_or_default()
            .to_string();
        linked.insert(
            body[at..open].to_string(),
            ImportSignature {
                module: module.clone(),
                name: name.clone(),
                params,
                result,
            },
        );
    }
    let Some(body) = ir
        .split("define dso_local void @cs_main")
        .nth(1)
        .and_then(|rest| rest.split("\n}").next())
    else {
        return Vec::new();
    };
    let mut called: Vec<ImportSignature> = Vec::new();
    for line in body.lines() {
        let Some(at) = line.find("call").and_then(|_| line.find('@')) else {
            continue;
        };
        let start = at + 1;
        let Some(end) = line[start..].find('(').map(|end| end + start) else {
            continue;
        };
        let callee = &line[start..end];
        if let Some(import) = linked.get(callee) {
            called.push(import.clone());
        } else if !callee.contains("llvm") {
            // Keep an unresolved call visible instead of silently dropping
            // it; a missing import attribute must not make the test vacuous.
            called.push(ImportSignature {
                module: String::new(),
                name: callee.to_string(),
                params: String::new(),
                result: String::new(),
            });
        }
    }
    called
}

/// Import names, retained for the original name-only parity assertions.
pub(crate) fn imports(ir: &str) -> Vec<String> {
    import_signatures(ir)
        .into_iter()
        .map(|import| import.name)
        .collect()
}
