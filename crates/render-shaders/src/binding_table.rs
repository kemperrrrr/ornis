//! Shared check that a translated artifact declares the bindings its resource
//! table lists.
//!
//! The table is the single source of truth for a pass: the pipeline layout and
//! the artifact both come from it. This helper parses an artifact back and
//! compares it with the table, so a binding that was renumbered, dropped or
//! given another resource class fails here instead of at the first draw.

use crate::{Resource, ResourceKind};

/// Asserts that `source` declares exactly one global per resource of
/// `resources`, at the same `(group, binding)`, and that every declaration
/// has a type `kind_matches` accepts for its resource class.
///
/// `kind_matches` receives the table's resource class and the declared type:
/// the caller knows which naga type its own classes lower to.
pub(crate) fn assert_bindings_match_table(
    source: &str,
    resources: &[Resource],
    kind_matches: impl Fn(&ResourceKind, &naga::TypeInner) -> bool,
) {
    let module = naga::front::wgsl::parse_str(source).expect("artifact parses");
    let mut declared = Vec::new();
    for (_, global) in module.global_variables.iter() {
        if let Some(binding) = &global.binding {
            declared.push((binding.group, binding.binding, global.ty));
        }
    }
    assert_eq!(declared.len(), resources.len());
    for resource in resources {
        let found = declared
            .iter()
            .find(|(group, binding, _)| *group == resource.group && *binding == resource.binding)
            .unwrap_or_else(|| panic!("binding {} is not declared", resource.binding));
        let ty = &module.types[found.2];
        assert!(
            kind_matches(&resource.kind, &ty.inner),
            "binding {} is declared with the wrong type for {:?}",
            resource.binding,
            resource.kind
        );
    }
}
