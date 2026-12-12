//! Uniform field tags of a parameter's `GpuStruct` type.
//!
//! The attribute cannot read another trait's associated constants, so it does
//! not know the tags at expansion time. It therefore reads them from the type
//! in a `const` context while the shader crate is compiled, which keeps the
//! published table and the fields the kernel reads in step. A hand-written
//! `uniform_tags = […]` list could drift; the first form of this attribute
//! accepted one without checking it against anything.

use quote::quote;
use syn::Ident;

/// Prefix of the metadata global's export name; the entry name follows it.
///
/// The attribute cannot read `ornis_gpu_shader::meta::GLOBAL` here (that path
/// belongs to the generated crate, not to this macro), and both sides need the
/// same spelling: the translator finds a record by looking for `GLOBAL` in the
/// global's name, so the prefix has to start with it. `gpu-shader`'s
/// `raster_entry` test pins the resulting symbols against the reader's
/// expectations.
const META_PREFIX: &str = "ornis_gpu_shader_meta_";

/// A uniform parameter the record must describe.
///
/// The metadata constants are named after the entry *and* the parameter: a pass
/// crate carries several entries (a vertex and a fragment stage, an indirect
/// variant), and two of them binding the same `GpuStruct` would otherwise
/// declare the same module-level `const` twice.
pub(super) struct UniformParam {
    /// The struct type the parameter is a `Uniform` of.
    pub(super) ty: syn::Type,
    /// The parameter's name, which names its metadata constants.
    pub(super) ident: Ident,
}

/// Emit the record global and the per-parameter metadata constants.
///
/// `workgroup` is already validated by the caller; `uniforms` is in signature
/// order, which is the order the record lists them in.
// qual:allow(complexity, max_function_lines=100) reason: "one expansion: the tag tables, the length arithmetic and the record fold are the same value, written once"
pub(super) fn emit(
    entry: &Ident,
    workgroup: [u32; 3],
    uniforms: &[UniformParam],
) -> proc_macro2::TokenStream {
    let prefix_text = format!(
        "entry={entry};workgroup={},{},{}",
        workgroup[0], workgroup[1], workgroup[2]
    );
    let prefix = syn::LitByteStr::new(prefix_text.as_bytes(), entry.span());
    let prefix_len = prefix_text.len();
    let entry_upper = entry.to_string().to_uppercase();
    let names: Vec<(Ident, Ident)> = uniforms
        .iter()
        .map(|param| {
            let upper = format!("{entry_upper}_{}", param.ident.to_string().to_uppercase());
            (
                Ident::new(&format!("ORNIS_GPU_TAGS_{upper}"), param.ident.span()),
                Ident::new(&format!("ORNIS_GPU_ID_{upper}"), param.ident.span()),
            )
        })
        .collect();
    let definitions = uniforms.iter().zip(&names).map(|(param, (tags, id))| {
        let ty = &param.ty;
        quote! {
            const #tags: &'static [u8] = <#ty as ::ornis_gpu_shader::GpuStruct>::FIELD_TAGS;
            const #id: u32 = <#ty as ::ornis_gpu_shader::GpuStruct>::ID;
        }
    });
    // The tag list and the reachable nested structs of each parameter, so the
    // record carries what the translator needs to lay a block out: a nested
    // field names its struct by id, and the id alone says nothing.
    let tag_lists: Vec<proc_macro2::TokenStream> =
        names.iter().map(|(tags, _)| quote! { #tags }).collect();
    let nested_lists: Vec<proc_macro2::TokenStream> = uniforms
        .iter()
        .map(|param| {
            let ty = &param.ty;
            quote! { <#ty as ::ornis_gpu_shader::GpuStruct>::NESTED }
        })
        .collect();
    let total = quote! {
        ::ornis_gpu_shader::meta::len(
            #prefix,
            &[#(#tag_lists),*],
            &[#(#nested_lists),*],
        )
    };
    // Fold the record left to right: each step starts where the previous one
    // ended, and `meta::cursor` computes that offset from the same tag lists.
    let mut record = quote! {
        ::ornis_gpu_shader::meta::entry::<{ #total }>(#prefix)
    };
    for (index, ((tags, id), param)) in names.iter().zip(uniforms).enumerate() {
        let first = index == 0;
        let index = syn::Index::from(index);
        let ty = &param.ty;
        record = quote! {
            ::ornis_gpu_shader::meta::with_uniforms(
                #record,
                ::ornis_gpu_shader::meta::cursor(
                    #prefix_len,
                    &[#(#tag_lists),*],
                    &[#(#nested_lists),*],
                    #index,
                ),
                #first,
                #id,
                #tags,
                <#ty as ::ornis_gpu_shader::GpuStruct>::NESTED,
            )
        };
    }
    // One symbol per entry, so a shader crate can carry a vertex and a fragment
    // entry (a pass assembles them into one module) and the builder can tell
    // their records apart. The record itself still names its entry.
    let static_name = Ident::new(
        &format!("ORNIS_GPU_SHADER_META_{}", entry.to_string().to_uppercase()),
        entry.span(),
    );
    let export_name = format!("{META_PREFIX}{entry}");
    let export_name = syn::LitStr::new(&export_name, entry.span());
    quote! {
        #(#definitions)*

        // Public so a test of the same crate reads the record without an
        // `unsafe` extern block; `export_name` is what the translator sees.
        #[doc(hidden)]
        #[used]
        #[cfg_attr(
            target_arch = "wasm32",
            unsafe(link_section = "ornis_gpu.shader_meta")
        )]
        #[unsafe(export_name = #export_name)]
        pub static #static_name: [u8; { #total }] = #record;
    }
}
