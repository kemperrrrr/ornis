//! A runtime-opaque zero for materialising non-finite `f32` bit patterns.
//!
//! WGSL has no `NaN`/infinity literal and Naga rejects one, so a non-finite
//! immediate is written as `bitcast<f32>(bits)`. That is a constant
//! expression: Tint (the browser compiler) folds it to `NaN`/`+inf` and then
//! rejects the whole module. XOR-ing the bits with a private variable that is
//! zero and never written keeps the exact value at run time while staying
//! non-constant, so nothing folds it.

use super::builders::Builders;
use super::emit::scalar;

impl Builders {
    /// The private zero `u32` global, created on first use.
    ///
    /// One per module: the value is never written, so every reader can share
    /// it. The name is the WGSL identifier; a collision with a kernel name is
    /// resolved by Naga's namer like any other.
    pub(crate) fn opaque_zero(&mut self) -> naga::Handle<naga::GlobalVariable> {
        if let Some(handle) = self.opaque_zero_var {
            return handle;
        }
        let ty = scalar(&mut self.module, naga::ScalarKind::Uint);
        let init = self.module.global_expressions.append(
            naga::Expression::Literal(naga::Literal::U32(0)),
            naga::Span::default(),
        );
        let handle = self.module.global_variables.append(
            naga::GlobalVariable {
                name: Some("opaque_zero".to_string()),
                space: naga::AddressSpace::Private,
                binding: None,
                ty,
                init: Some(init),
                memory_decorations: naga::MemoryDecorations::empty(),
            },
            naga::Span::default(),
        );
        self.opaque_zero_var = Some(handle);
        handle
    }
}
