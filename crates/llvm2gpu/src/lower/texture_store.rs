//! Write-only 3D storage textures lowered to Naga store statements.
//!
//! The store is the injection half of the froxel grid: a compute pass writes
//! one RGBA texel per invocation into a `texture_storage_3d<rgba16float, write>`
//! binding. It lives apart from the sampling paths because its operand list is
//! its own: a binding pair, a texel coordinate and four scalar lanes.

use super::VEC4_LANES;
use super::emit::const_u32;
use super::flow::vec_f32_type;
use super::image_cache::ImageRequest;
use super::lowerer::Lowerer;
use super::texture::TextureKind;
use crate::error::TranslateError;
use crate::parse::Operand;

/// Operands of `texture_store_3d_f32x4`: the binding pair, the texel
/// coordinate and the four RGBA lanes.
const STORE_VOLUME_ARGS: usize = 9;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// `texture_store_3d_f32x4(group, binding, x, y, z, r, g, b, a)`.
    ///
    /// The storage binding is write-only `rgba16float`; the four scalar
    /// operands become one `vec4<f32>` for Naga's `ImageStore` statement.
    pub(crate) fn texture_store_volume(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<(), TranslateError> {
        if args.len() != STORE_VOLUME_ARGS {
            return Err(TranslateError::unsupported());
        }
        let group = const_u32(&args[0])?;
        let binding = const_u32(&args[1])?;
        let coordinate = self.texel_coord(out, &[&args[2], &args[3], &args[4]])?;
        let mut components = Vec::with_capacity(VEC4_LANES as usize);
        for arg in &args[5..] {
            components.push(self.operand(out, arg)?);
        }
        let value_ty = vec_f32_type(&mut self.builders.module, VEC4_LANES)
            .ok_or_else(TranslateError::unsupported)?;
        let value = self.expr(
            out,
            naga::Expression::Compose {
                ty: value_ty,
                components,
            },
        );
        let image = self.builders.texture_of(
            group,
            binding,
            TextureKind::Storage,
            naga::ImageDimension::D3,
            false,
        )?;
        let image = self.image_expr(
            out,
            ImageRequest::Global(image),
            naga::Expression::GlobalVariable(image),
        );
        // `texture_of` rejects sampled/storage aliasing at one binding, so no
        // cached read can observe this barrier in the current write-only subset.
        out.push(
            naga::Statement::ImageStore {
                image,
                coordinate,
                array_index: None,
                value,
            },
            naga::Span::default(),
        );
        Ok(())
    }
}
