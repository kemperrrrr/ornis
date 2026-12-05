//! `#[derive(RegisterComponent)]` — F0 derive sugar for the component registry.
//!
//! Generates `impl ornis_core::registry::RegisterComponent for T` with a
//! `COMPONENT_NAME` associated constant plus a schema: `FIELDS` (one entry
//! per named field, for structs with named fields; empty otherwise) and
//! `VARIANTS` (one entry per variant tag, for enums; empty otherwise).
//! The registry's typed helper `register_component::<T>()` then registers
//! `T` under that name without repeating the string at every call site.
//!
//! # Attributes
//!
//! - `#[component(name = "Custom")]` overrides the default (type ident).
//! - Without the attribute the name defaults to `stringify!(Type)`.
//! - Field schema follows the Rust field idents and variant tags follow the
//!   Rust variant idents, so the derive *rejects* any serde option that
//!   would change the JSON shape (`rename`, `rename_all`, `skip`,
//!   `skip_serializing`, `flatten`, `tag`, `content`, `untagged`): the
//!   schema paths must address the values that are actually on the wire.
//!   A component that needs such an option is registered with an explicit
//!   schema via `register_with_schema` instead of this derive.

use proc_macro::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Fields, Meta, Token, parse_macro_input};

/// Serde options that change the JSON shape of a component.
///
/// The generated schema paths follow the Rust field and variant names, so
/// any of these options would make the schema address values that are not
/// on the wire (or hide values the schema promises).
const SHAPE_CHANGING_SERDE_OPTIONS: &[&str] = &[
    "rename",
    "rename_all",
    "skip",
    "skip_serializing",
    "flatten",
    "tag",
    "content",
    "untagged",
];

fn component_name_from_attrs(input: &DeriveInput) -> syn::Result<Option<String>> {
    for attr in &input.attrs {
        if !attr.path().is_ident("component") {
            continue;
        }
        let mut name: Option<String> = None;
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                let value = meta.value()?;
                let lit: syn::LitStr = value.parse()?;
                name = Some(lit.value());
                Ok(())
            } else {
                Err(meta.error("unsupported component attribute, expected `name = \"...\"`"))
            }
        })?;
        if let Some(n) = name {
            return Ok(Some(n));
        }
        return Err(syn::Error::new_spanned(
            attr,
            "component attribute requires `name = \"...\"`",
        ));
    }
    Ok(None)
}

/// One `FieldMeta` entry per named field (raw idents unprefixed to match
/// serde's JSON keys); anything else gets the trait's empty default.
///
/// `prefix` is the path of the enclosing variant (empty for a struct
/// component): a variant field is addressed from the component root, so
/// its path is `Dielectric.base_color`, not `base_color`.
fn field_entries(fields: &Fields, prefix: &str) -> Vec<proc_macro2::TokenStream> {
    let Fields::Named(named) = fields else {
        return Vec::new();
    };
    named
        .named
        .iter()
        .filter_map(|field| {
            let ident = field.ident.as_ref()?;
            let raw = ident.to_string();
            let name = raw
                .strip_prefix("r#")
                .unwrap_or(&raw)
                .trim_end_matches('#')
                .to_string();
            let name_lit = syn::LitStr::new(&name, ident.span());
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}.{name}")
            };
            let path_lit = syn::LitStr::new(&path, ident.span());
            let ty = &field.ty;
            Some(quote! {
                ::ornis_core::FieldMeta {
                    name: #name_lit,
                    path: #path_lit,
                    type_name: stringify!(#ty),
                    writable: true,
                }
            })
        })
        .collect()
}

/// One `VariantMeta` entry per enum variant: the tag and that variant's
/// named fields (unit variants carry none).
fn variant_entries(data: &syn::DataEnum) -> Vec<proc_macro2::TokenStream> {
    data.variants
        .iter()
        .map(|variant| {
            let ident = &variant.ident;
            let raw = ident.to_string();
            let name = raw
                .strip_prefix("r#")
                .unwrap_or(&raw)
                .trim_end_matches('#')
                .to_string();
            let name_lit = syn::LitStr::new(&name, ident.span());
            let fields = field_entries(&variant.fields, &name);
            quote! {
                ::ornis_core::VariantMeta {
                    name: #name_lit,
                    path: #name_lit,
                    fields: &[ #(#fields),* ],
                }
            }
        })
        .collect()
}

/// The first shape-changing serde option on `attrs`, with the span of the
/// attribute that carries it.
fn shape_changing_serde_option(attrs: &[syn::Attribute]) -> Option<(String, proc_macro2::Span)> {
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let Ok(options) = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        else {
            continue;
        };
        for option in options {
            let Some(ident) = option.path().get_ident() else {
                continue;
            };
            let name = ident.to_string();
            if SHAPE_CHANGING_SERDE_OPTIONS.contains(&name.as_str()) {
                return Some((name, attr.span()));
            }
        }
    }
    None
}

/// Rejects components whose serde options would break the schema contract.
///
/// The schema paths are the Rust names, so a renamed, hidden or re-nested
/// value would be addressed by a path that does not exist on the wire (or
/// promised for a value that is not sent). The error names the option and
/// points at the manual registration that replaces the derive.
fn check_json_shape(input: &DeriveInput) -> syn::Result<()> {
    let reject = |(option, span): (String, proc_macro2::Span)| {
        syn::Error::new(
            span,
            format!(
                "`serde({option})` changes the JSON shape of a registered component: the \
                 generated schema paths follow the Rust names, so the editor would address \
                 values that are not on the wire — register the schema manually with \
                 `register_with_schema` instead of deriving it"
            ),
        )
    };
    if let Some(found) = shape_changing_serde_option(&input.attrs) {
        return Err(reject(found));
    }
    let fields = match &input.data {
        Data::Struct(data) => data.fields.iter().collect::<Vec<_>>(),
        Data::Enum(data) => data
            .variants
            .iter()
            .flat_map(|variant| match &variant.fields {
                Fields::Named(named) => named.named.iter().collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .collect::<Vec<_>>(),
        Data::Union(_) => Vec::new(),
    };
    for field in fields {
        if let Some(found) = shape_changing_serde_option(&field.attrs) {
            return Err(reject(found));
        }
    }
    if let Data::Enum(data) = &input.data {
        for variant in data.variants.iter() {
            if let Some(found) = shape_changing_serde_option(&variant.attrs) {
                return Err(reject(found));
            }
        }
    }
    Ok(())
}

pub fn derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let ident = &input.ident;
    if let Err(error) = check_json_shape(&input) {
        return error.to_compile_error().into();
    }
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let name_literal = match component_name_from_attrs(&input) {
        Ok(Some(n)) => n,
        Ok(None) => ident.to_string(),
        Err(e) => return e.to_compile_error().into(),
    };
    let name_lit = syn::LitStr::new(&name_literal, ident.span());

    // Structs expose their named fields; enums expose their variants (each
    // with its own fields). The other shape stays empty.
    let (field_entries, variant_entries) = match &input.data {
        Data::Struct(data) => (field_entries(&data.fields, ""), Vec::new()),
        Data::Enum(data) => (Vec::new(), variant_entries(data)),
        Data::Union(_) => (Vec::new(), Vec::new()),
    };

    let expanded = quote! {
        impl #impl_generics ::ornis_core::RegisterComponent for #ident #ty_generics #where_clause {
            const COMPONENT_NAME: &'static str = #name_lit;
            const FIELDS: &'static [::ornis_core::FieldMeta] = &[ #(#field_entries),* ];
            const VARIANTS: &'static [::ornis_core::VariantMeta] = &[ #(#variant_entries),* ];
        }
    };
    expanded.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first shape-changing option among `attrs`, if any.
    fn detected(attrs: Vec<syn::Attribute>) -> Option<String> {
        shape_changing_serde_option(&attrs).map(|(option, _span)| option)
    }

    #[test]
    fn shape_changing_serde_options_are_detected() {
        let renamed: syn::Attribute = syn::parse_quote!(#[serde(rename = "other")]);
        assert_eq!(detected(vec![renamed]), Some("rename".to_string()));
        let renamed_all: syn::Attribute = syn::parse_quote!(#[serde(rename_all = "camelCase")]);
        assert_eq!(detected(vec![renamed_all]), Some("rename_all".to_string()));
        let hidden: syn::Attribute = syn::parse_quote!(#[serde(skip)]);
        assert_eq!(detected(vec![hidden]), Some("skip".to_string()));
        let flattened: syn::Attribute = syn::parse_quote!(#[serde(flatten)]);
        assert_eq!(detected(vec![flattened]), Some("flatten".to_string()));
        let tagged: syn::Attribute = syn::parse_quote!(#[serde(tag = "kind")]);
        assert_eq!(detected(vec![tagged]), Some("tag".to_string()));
    }

    #[test]
    fn value_only_serde_options_stay_allowed() {
        // `with`/`default`/`skip_serializing_if` change the value, not the
        // key: the schema paths still address the wire JSON.
        let with: syn::Attribute = syn::parse_quote!(#[serde(with = "crate::wire::vec3")]);
        assert_eq!(detected(vec![with]), None);
        let default: syn::Attribute = syn::parse_quote!(#[serde(default)]);
        assert_eq!(detected(vec![default]), None);
        let skip_if: syn::Attribute =
            syn::parse_quote!(#[serde(skip_serializing_if = "Option::is_none")]);
        assert_eq!(detected(vec![skip_if]), None);
        let unrelated: syn::Attribute = syn::parse_quote!(#[component(name = "Custom")]);
        assert_eq!(detected(vec![unrelated]), None);
    }
}
