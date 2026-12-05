//! `/api/schema` snapshot mirror: the component schema of the live engine.
//!
//! The engine owns the component registry, so it publishes the schema the
//! editor renders and edits from: which components exist, which top-level
//! fields they expose, and — for enum components — which variants they
//! have. The frontend builds its inspector from this description instead of
//! hard-coding a section per component, so a new field shows up without
//! frontend code.
//!
//! The wire shape is intentionally flat: one entry per *addressable* value.
//! Nested values (a color inside a material variant) are addressed by their
//! dotted path and described by the shape of their JSON value, not by a
//! nested schema tree.

use serde::{Deserialize, Serialize};

/// One addressable field of a component (or of an enum variant).
///
/// `path` is the dotted address of the value inside the component's
/// canonical JSON form (`translation`, `Dielectric.base_color`) — the key
/// the generic field mutation writes to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldSchema {
    /// JSON key of the field.
    pub name: String,
    /// Dotted path from the component root to the value.
    pub path: String,
    /// Rust type of the field (diagnostics and widget hints only).
    pub type_name: String,
    /// Whether the field accepts writes.
    #[serde(default)]
    pub writable: bool,
}

/// One variant of an enum component.
///
/// Externally tagged enums serialize as `{ "Variant": { … } }`, so the
/// variant tag is the path prefix of its fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantSchema {
    /// Variant tag (the serde name of the variant).
    pub name: String,
    /// Dotted path of the variant from the component root.
    pub path: String,
    /// Top-level fields of this variant.
    #[serde(default)]
    pub fields: Vec<FieldSchema>,
}

/// One registered component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentSchema {
    /// Registry name (the protocol key: "Transform", "Material", ...).
    pub name: String,
    /// Rust type of the component (diagnostics only).
    #[serde(default)]
    pub type_name: String,
    /// Top-level fields (struct components).
    #[serde(default)]
    pub fields: Vec<FieldSchema>,
    /// Variants (enum components); empty for structs.
    #[serde(default)]
    pub variants: Vec<VariantSchema>,
    /// JSON of a default instance of the component (the editor adds the
    /// component with this value).
    ///
    /// `None` — the component type has no default instance, so the editor
    /// cannot add it on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
}

impl ComponentSchema {
    /// Whether the component is an enum (its variants are the addressable
    /// top-level values).
    pub fn is_enum(&self) -> bool {
        !self.variants.is_empty()
    }

    /// Field by its dotted path.
    pub fn field(&self, path: &str) -> Option<&FieldSchema> {
        self.fields.iter().find(|field| field.path == path)
    }

    /// Variant by its tag.
    pub fn variant(&self, name: &str) -> Option<&VariantSchema> {
        self.variants.iter().find(|variant| variant.name == name)
    }
}

/// Placeholder schema served before the engine published one.
///
/// The backend serves it until the first real snapshot arrives, so the
/// frontend can render before the engine boots. One definition for both
/// sides of the wire.
pub const EMPTY_SCHEMA: &str = r#"{"version":0,"components":[],"sequence":0}"#;

/// Root object of `GET /api/schema`.
///
/// `version` is the content version of the schema (a hash of the component
/// list): the frontend compares it to notice a schema change without
/// diffing the whole payload. `sequence` is transport metadata assigned by
/// the backend cache, independent of the schema version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSnapshot {
    /// Content version of the schema.
    #[serde(default)]
    pub version: u64,
    /// Registered components, in registration order.
    #[serde(default)]
    pub components: Vec<ComponentSchema>,
    /// Transport sequence assigned by the backend cache.
    #[serde(default)]
    pub sequence: u64,
}

impl SchemaSnapshot {
    /// Builds a snapshot whose `version` is derived from the component
    /// list: the same schema always yields the same version.
    pub fn new(components: Vec<ComponentSchema>) -> Self {
        Self {
            version: content_version(&components),
            components,
            sequence: 0,
        }
    }

    /// Schema of one component by its registry name.
    pub fn component(&self, name: &str) -> Option<&ComponentSchema> {
        self.components
            .iter()
            .find(|component| component.name == name)
    }

    /// Whether the snapshot describes no component at all (the backend's
    /// pre-engine placeholder).
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }
}

/// FNV-1a hash of the canonical component list.
///
/// The schema is static per build, so a content hash is a stable version:
/// it changes exactly when the registered components or their fields
/// change, and never because of a republish.
fn content_version(components: &[ComponentSchema]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

    let mut hash = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    let Ok(json) = serde_json::to_string(components) else {
        return FNV_OFFSET;
    };
    feed(json.as_bytes());
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SchemaSnapshot {
        SchemaSnapshot::new(vec![
            ComponentSchema {
                name: "Transform".into(),
                type_name: "TransformDesc".into(),
                fields: vec![
                    FieldSchema {
                        name: "translation".into(),
                        path: "translation".into(),
                        type_name: "Vec3".into(),
                        writable: true,
                    },
                    FieldSchema {
                        name: "rotation".into(),
                        path: "rotation".into(),
                        type_name: "UnitQuat".into(),
                        writable: true,
                    },
                ],
                variants: Vec::new(),
                default: Some(serde_json::json!({"translation": [0.0, 0.0, 0.0]})),
            },
            ComponentSchema {
                name: "Material".into(),
                type_name: "MaterialDesc".into(),
                fields: Vec::new(),
                variants: vec![VariantSchema {
                    name: "Dielectric".into(),
                    path: "Dielectric".into(),
                    fields: vec![FieldSchema {
                        name: "roughness".into(),
                        path: "Dielectric.roughness".into(),
                        type_name: "Clamped01".into(),
                        writable: true,
                    }],
                }],
                default: None,
            },
        ])
    }

    #[test]
    fn schema_round_trips_through_json() {
        let schema = sample();
        let json = serde_json::to_string(&schema).expect("schema serializes");
        let parsed: SchemaSnapshot = serde_json::from_str(&json).expect("schema parses");
        assert_eq!(parsed, schema);
        assert_eq!(parsed.sequence, 0);
    }

    #[test]
    fn components_are_addressable_by_name_and_path() {
        let schema = sample();
        let transform = schema.component("Transform").expect("transform row");
        assert!(transform.variants.is_empty());
        assert_eq!(
            transform
                .field("translation")
                .map(|field| field.type_name.as_str()),
            Some("Vec3")
        );
        assert!(transform.field("scale").is_none());
        let material = schema.component("Material").expect("material row");
        assert!(!material.variants.is_empty());
        let variant = material
            .variants
            .iter()
            .find(|variant| variant.name == "Dielectric")
            .expect("variant row");
        assert_eq!(variant.fields[0].path, "Dielectric.roughness");
        assert!(
            !material
                .variants
                .iter()
                .any(|variant| variant.name == "Metal")
        );
    }

    #[test]
    fn version_is_content_derived_and_stable() {
        let first = sample();
        let second = sample();
        assert_eq!(first.version, second.version);
        assert_ne!(first.version, 0);
        // A different field list is a different schema.
        let mut components = sample().components;
        components[0].fields.pop();
        let changed = SchemaSnapshot::new(components);
        assert_ne!(changed.version, first.version);
    }

    #[test]
    fn empty_snapshot_parses_as_placeholder() {
        let schema: SchemaSnapshot =
            serde_json::from_str(r#"{"version":0,"components":[],"sequence":0}"#)
                .expect("placeholder parses");
        assert!(schema.is_empty());
        assert_eq!(schema.component("Transform"), None);
    }
}
