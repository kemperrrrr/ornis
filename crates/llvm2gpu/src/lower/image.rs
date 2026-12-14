//! Image loads, texel coordinates and numeric casts.

use super::SCALAR_WIDTH;
use super::VEC2_LANES;
use super::VEC3_LANES;
use super::VEC4_LANES;
use super::emit::const_u32;
use super::emit::scalar;
use super::helpers::{UNIFORM_PREFIX, texture_xy};
use super::image_cache::ImageRequest;
use super::lowerer::Lowerer;
use super::texture::TextureKind;
use crate::error::TranslateError;
use crate::parse::Operand;

/// Operands of a volume texel load: group, binding, x, y, z, lane.
const VOLUME_LOAD_ARGS: usize = 6;

/// Components of `ImageQuery::Size` for `dim`.
///
/// A 3D texture reports `(x, y, z)`, a 2D or cube `(x, y)`, a 1D `(x)`.
/// Arrayed forms append the layer count, which no caller of this subset asks
/// for.
fn size_axes(dim: naga::ImageDimension) -> u32 {
    match dim {
        naga::ImageDimension::D1 => 1,
        naga::ImageDimension::D3 => VEC3_LANES,
        naga::ImageDimension::D2 | naga::ImageDimension::Cube => VEC2_LANES,
    }
}

impl<'a, 'b> Lowerer<'a, 'b> {
    /// The expression `request` already emitted in this basic block, else
    /// `expr` appended now and remembered for the next lane in the block.
    pub(crate) fn image_expr(
        &mut self,
        out: &mut naga::Block,
        request: ImageRequest,
        expr: naga::Expression,
    ) -> naga::Handle<naga::Expression> {
        if let Some(handle) = self.images.get(&request) {
            return *handle;
        }
        let handle = self.expr(out, expr);
        self.images.insert(request, handle);
        handle
    }

    /// `texture_load_2d_f32x4(group, binding, x, y, lane)` at mip 0.
    /// One lane of the `vec4<f32>` a sampled `texture_2d<f32>` returns.
    pub(crate) fn texture_load_lane(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        if args.len() != UNIFORM_PREFIX + 1 {
            return Err(TranslateError::unsupported());
        }
        let lane = const_u32(&args[UNIFORM_PREFIX])?;
        if lane >= VEC4_LANES {
            return Err(TranslateError::unsupported());
        }
        self.texture_load_lane_of(out, &args[..UNIFORM_PREFIX], TextureKind::Sampled, lane)
    }

    /// `textureLoad` of a `kind` image at mip 0, spelled by the arguments.
    pub(crate) fn image_load_args(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
        kind: TextureKind,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let (group, binding, x, y) = texture_xy(args)?;
        let image = self.builders.texture(group, binding, kind)?;
        let multisampled = self.builders.sampling.multisampled_at(group, binding);
        self.image_load(out, image, multisampled, x, y, None)
    }

    /// `textureLoad` at mip 0, lane `lane` of the loaded texel.
    pub(crate) fn texture_load_lane_of(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
        kind: TextureKind,
        lane: u32,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let texel = self.image_load_args(out, args, kind)?;
        Ok(self.expr(
            out,
            naga::Expression::AccessIndex {
                base: texel,
                index: lane,
            },
        ))
    }

    /// `textureLoad` at mip 0. Depth images yield `f32`; sampled images yield `vec4<f32>`.
    ///
    /// `sample` names the sample to read; `None` reads sample zero, which is
    /// what a pass that only needs one sample of a 4x target binds.
    pub(crate) fn image_load(
        &mut self,
        out: &mut naga::Block,
        image: naga::Handle<naga::GlobalVariable>,
        multisampled: bool,
        x: &Operand,
        y: &Operand,
        sample: Option<&Operand>,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let coordinate = self.texel_coord(out, &[x, y])?;
        self.image_load_at(out, image, multisampled, coordinate, sample)
    }

    /// `textureLoad` at an already-composed coordinate (a `vec3<i32>` for a
    /// volume, a `vec2<i32>` otherwise).
    pub(crate) fn image_load_at(
        &mut self,
        out: &mut naga::Block,
        image: naga::Handle<naga::GlobalVariable>,
        multisampled: bool,
        coordinate: naga::Handle<naga::Expression>,
        sample: Option<&Operand>,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let (sample, level) = if multisampled {
            // A multisampled image has samples, not mip levels.
            let sample = match sample {
                Some(sample) => self.operand(out, sample)?,
                None => self.expr(out, naga::Expression::Literal(naga::Literal::U32(0))),
            };
            (Some(sample), None)
        } else {
            let level = self.expr(out, naga::Expression::Literal(naga::Literal::I32(0)));
            (None, Some(level))
        };
        let handle = self.image_expr(
            out,
            ImageRequest::Global(image),
            naga::Expression::GlobalVariable(image),
        );
        Ok(self.image_expr(
            out,
            ImageRequest::Load {
                image: handle,
                coordinate,
                array_index: None,
                sample,
                level,
            },
            naga::Expression::ImageLoad {
                image: handle,
                coordinate,
                array_index: None,
                sample,
                level,
            },
        ))
    }

    /// `texture_width_2d` / `texture_height_2d(group, binding)`, or one axis
    /// of a 3D texture's size.
    pub(crate) fn texture_size(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
        axis: u32,
        kind: TextureKind,
        dim: naga::ImageDimension,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        if args.len() != 2 {
            return Err(TranslateError::unsupported());
        }
        let group = const_u32(&args[0])?;
        let binding = const_u32(&args[1])?;
        if axis >= size_axes(dim) {
            // A 2D size has no z component: asking for one is a caller bug,
            // not an empty result.
            return Err(TranslateError::unsupported());
        }
        let image = self.builders.texture_of(group, binding, kind, dim, false)?;
        let handle = self.image_expr(
            out,
            ImageRequest::Global(image),
            naga::Expression::GlobalVariable(image),
        );
        let size = self.image_expr(
            out,
            ImageRequest::Size {
                image: handle,
                level: None,
            },
            naga::Expression::ImageQuery {
                image: handle,
                query: naga::ImageQuery::Size { level: None },
            },
        );
        Ok(self.expr(
            out,
            naga::Expression::AccessIndex {
                base: size,
                index: axis,
            },
        ))
    }

    pub(crate) fn cast(
        &mut self,
        out: &mut naga::Block,
        value: &Operand,
        kind: naga::ScalarKind,
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let expr = self.operand(out, value)?;
        Ok(self.cast_expr(out, expr, kind))
    }

    /// `As`-convert an expression that is already emitted.
    pub(crate) fn cast_expr(
        &mut self,
        out: &mut naga::Block,
        expr: naga::Handle<naga::Expression>,
        kind: naga::ScalarKind,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::As {
                expr,
                target: naga::Scalar {
                    kind,
                    width: SCALAR_WIDTH,
                },
            },
        )
    }

    /// `As` of an expression whose bits are a two's-complement integer.
    pub(crate) fn cast_signed_expr(
        &mut self,
        out: &mut naga::Block,
        expr: naga::Handle<naga::Expression>,
        kind: naga::ScalarKind,
    ) -> naga::Handle<naga::Expression> {
        let expr = self.bitcast_sint(out, expr);
        self.cast_expr(out, expr, kind)
    }

    /// `vecN<i32>` from `N` `u32` operands (a texel coordinate).
    ///
    /// One path for the 2D and volume forms: the vector width is the operand
    /// count.
    pub(crate) fn texel_coord(
        &mut self,
        out: &mut naga::Block,
        coords: &[&Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        let mut components = Vec::with_capacity(coords.len());
        for coord in coords {
            let value = self.operand(out, coord)?;
            let ty = scalar(&mut self.builders.module, naga::ScalarKind::Sint);
            components.push(self.expr(out, naga::Expression::Bitcast { expr: value, ty }));
        }
        let ty = if coords.len() == VEC2_LANES as usize {
            self.builders.ivec2()
        } else if coords.len() == VEC3_LANES as usize {
            self.builders.ivec3()
        } else {
            return Err(TranslateError::unsupported());
        };
        Ok(self.expr(out, naga::Expression::Compose { ty, components }))
    }

    /// Lane of `textureLoad(volume, vec3<i32>(x, y, z), 0)`.
    ///
    /// Operands: group, binding, x, y, z, lane.
    pub(crate) fn texture_load_volume(
        &mut self,
        out: &mut naga::Block,
        args: &[Operand],
    ) -> Result<naga::Handle<naga::Expression>, TranslateError> {
        if args.len() != VOLUME_LOAD_ARGS {
            return Err(TranslateError::unsupported());
        }
        let lane = const_u32(&args[VOLUME_LOAD_ARGS - 1])?;
        if lane >= VEC4_LANES {
            return Err(TranslateError::unsupported());
        }
        let group = const_u32(&args[0])?;
        let binding = const_u32(&args[1])?;
        let image = self.builders.texture_of(
            group,
            binding,
            TextureKind::Sampled,
            naga::ImageDimension::D3,
            false,
        )?;
        let coordinate = self.texel_coord(out, &[&args[2], &args[3], &args[4]])?;
        let texel = self.image_load_at(out, image, false, coordinate, None)?;
        Ok(self.expr(
            out,
            naga::Expression::AccessIndex {
                base: texel,
                index: lane,
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::size_axes;

    #[test]
    fn a_size_axis_follows_the_dimension() {
        // The guard rejects axis 2 for a 2D size and accepts it for a volume.
        assert!(2 >= size_axes(naga::ImageDimension::D2));
        assert!(2 < size_axes(naga::ImageDimension::D3));
        assert!(1 >= size_axes(naga::ImageDimension::D1));
    }
}
