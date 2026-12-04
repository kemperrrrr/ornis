//! F0 derive integration: `RegisterComponent` generates canonical names.

use ornis_core::{ComponentRegistry, RegisterComponent, SmartStore};
use ornis_macros::RegisterComponent;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, RegisterComponent)]
struct AutoNamed {
    v: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "custom_health")]
struct CustomNamed {
    hp: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "preset")]
enum Preset {
    Flat,
    Detailed { depth: u32 },
}

#[test]
fn register_component_derive_uses_canonical_name() {
    assert_eq!(AutoNamed::COMPONENT_NAME, "AutoNamed");
    assert_eq!(CustomNamed::COMPONENT_NAME, "custom_health");

    let mut registry = ComponentRegistry::new();
    registry.register_component::<AutoNamed>();
    registry.register_component::<CustomNamed>();

    assert!(registry.by_name("AutoNamed").is_some());
    assert!(registry.by_name("custom_health").is_some());
    assert_eq!(
        registry.by_name("AutoNamed").unwrap().type_id(),
        std::any::TypeId::of::<AutoNamed>()
    );

    // Registry ops work through the derived name.
    let mut store = SmartStore::new();
    let e = store.create_entity();
    registry
        .by_name("custom_health")
        .unwrap()
        .set_json(&mut store, e, &serde_json::json!({"hp": 42}))
        .unwrap();
    assert_eq!(
        registry.by_name("custom_health").unwrap().lane_len(&store),
        1
    );
}

#[test]
fn register_component_derive_emits_field_schema() {
    use ornis_core::FieldMeta;

    assert_eq!(
        AutoNamed::FIELDS,
        &[FieldMeta {
            name: "v",
            path: "v",
            type_name: "u32",
            writable: true,
        }]
    );
    assert_eq!(
        CustomNamed::FIELDS,
        &[FieldMeta {
            name: "hp",
            path: "hp",
            type_name: "u32",
            writable: true,
        }]
    );

    // Schema travels into the registry.
    let mut registry = ComponentRegistry::new();
    registry.register_component::<CustomNamed>();
    assert_eq!(
        registry.by_name("custom_health").unwrap().fields(),
        CustomNamed::FIELDS
    );
}

#[test]
fn register_component_derive_emits_variant_schema_for_enums() {
    use ornis_core::{FieldMeta, VariantMeta};

    // An enum exposes its variants, not top-level fields.
    assert!(Preset::FIELDS.is_empty());
    assert_eq!(
        Preset::VARIANTS,
        &[
            VariantMeta {
                name: "Flat",
                path: "Flat",
                fields: &[],
            },
            VariantMeta {
                name: "Detailed",
                path: "Detailed",
                fields: &[FieldMeta {
                    name: "depth",
                    path: "Detailed.depth",
                    type_name: "u32",
                    writable: true,
                }],
            },
        ]
    );

    // The variant schema travels into the registry.
    let mut registry = ComponentRegistry::new();
    registry.register_component::<Preset>();
    let meta = registry.by_name("preset").expect("preset row");
    assert_eq!(meta.variants(), Preset::VARIANTS);
    assert!(meta.fields().is_empty());
}
