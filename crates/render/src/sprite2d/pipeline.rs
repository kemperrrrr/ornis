//! Pipeline, sampler and blend state of the 2D sprite pass.
//!
//! One vertex layout (position, UV, tint) and one shader pair serve all
//! draws; only the blend state differs per run. Samplers are cached by the
//! batch's (filter, address) pair so nearest-filtered pixel art and
//! linear-filtered art share the pass.

use crate::sprite2d::batch::{AddressMode, FilterMode, SpriteBatch, VERTEX_FLOATS};
use crate::sprite2d::sprite::SpriteBlend;

/// Bytes of one vertex: position `xy`, uv `uv`, color `rgba`.
pub(super) const VERTEX_STRIDE: u64 = (VERTEX_FLOATS * std::mem::size_of::<f32>()) as u64;
/// Vertex attribute slot of the position.
const POSITION_SLOT: u32 = 0;
/// Vertex attribute slot of the UV.
const UV_SLOT: u32 = 1;
/// Vertex attribute slot of the color.
const COLOR_SLOT: u32 = 2;

/// Sampler parameters that select one cached sampler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct SamplerKey {
    filter: FilterMode,
    address: AddressMode,
}

impl SamplerKey {
    /// Key of `batch`'s sampler settings.
    pub(super) fn of(batch: &SpriteBatch) -> Self {
        Self {
            filter: batch.filter,
            address: batch.address,
        }
    }

    /// wgpu filter for this key.
    fn filter(self) -> wgpu::FilterMode {
        match self.filter {
            FilterMode::Nearest => wgpu::FilterMode::Nearest,
            FilterMode::Linear => wgpu::FilterMode::Linear,
        }
    }

    /// wgpu mip filter for this key: the atlas has one level, but the
    /// descriptor still pairs the filter with the same mode.
    fn mipmap_filter(self) -> wgpu::MipmapFilterMode {
        match self.filter {
            FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
            FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
        }
    }

    /// wgpu address mode for this key.
    fn address(self) -> wgpu::AddressMode {
        match self.address {
            AddressMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
            AddressMode::Repeat => wgpu::AddressMode::Repeat,
            AddressMode::MirrorRepeat => wgpu::AddressMode::MirrorRepeat,
        }
    }

    /// The sampler descriptor of this key.
    pub(super) fn descriptor(self) -> wgpu::SamplerDescriptor<'static> {
        let filter = self.filter();
        wgpu::SamplerDescriptor {
            label: Some("sprite2d atlas sampler"),
            address_mode_u: self.address(),
            address_mode_v: self.address(),
            address_mode_w: self.address(),
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: self.mipmap_filter(),
            ..wgpu::SamplerDescriptor::default()
        }
    }
}

/// Index of `blend` in the pipeline table.
pub(super) fn blend_index(blend: SpriteBlend) -> usize {
    match blend {
        SpriteBlend::Alpha => 0,
        SpriteBlend::Additive => 1,
        SpriteBlend::Opaque => 2,
    }
}

/// Blend state of `blend`; `None` is a plain replace.
// qual:allow(dry, boilerplate) reason: "wgpu blend descriptors are struct literals with one non-default field each"
pub(super) fn blend_state(blend: SpriteBlend) -> Option<wgpu::BlendState> {
    let add = wgpu::BlendOperation::Add;
    match blend {
        SpriteBlend::Alpha => Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: add,
            },
        }),
        SpriteBlend::Additive => Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: add,
            },
        }),
        SpriteBlend::Opaque => None,
    }
}

/// Shader and target inputs of one pipeline build.
pub(super) struct SpriteTargets<'a> {
    /// Pipeline layout (one bind group: camera, atlas, sampler).
    pub(super) layout: &'a wgpu::PipelineLayout,
    /// Vertex module (`vs_main`).
    pub(super) vertex: &'a wgpu::ShaderModule,
    /// Fragment module (`fs_main`).
    pub(super) fragment: &'a wgpu::ShaderModule,
    /// Blend mode of the pipeline.
    pub(super) blend: SpriteBlend,
    /// Color target format.
    pub(super) format: wgpu::TextureFormat,
    /// Color target sample count.
    pub(super) sample_count: u32,
}

/// A WGSL shader module.
pub(super) fn shader_module(
    device: &wgpu::Device,
    label: &str,
    source: &str,
) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

/// One sprite pipeline for the targets' blend mode over the shared vertex
/// layout.
pub(super) fn sprite_pipeline(
    device: &wgpu::Device,
    targets: &SpriteTargets<'_>,
) -> wgpu::RenderPipeline {
    const ATTRIBUTES: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x2,
        2 => Float32x4
    ];
    let label = format!("sprite2d {:?}", targets.blend);
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(&label),
        layout: Some(targets.layout),
        vertex: wgpu::VertexState {
            module: targets.vertex,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: VERTEX_STRIDE,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &ATTRIBUTES,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: targets.fragment,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: targets.format,
                blend: blend_state(targets.blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: targets.sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

// The vertex attribute slots are the shader's location numbers and the
// interleaved stride is the vertex struct's size.
const _: () = {
    assert!(POSITION_SLOT == 0);
    assert!(UV_SLOT == 1);
    assert!(COLOR_SLOT == 2);
    assert!(VERTEX_STRIDE == 32);
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite2d::atlas::{SpriteSheet, UvRect};
    use crate::sprite2d::batch::SpriteBatch;
    use crate::sprite2d::sprite::Sprite;
    use crate::textures::TextureHandle;

    #[test]
    fn blend_table_is_total_and_distinct() {
        let indices = [
            blend_index(SpriteBlend::Alpha),
            blend_index(SpriteBlend::Additive),
            blend_index(SpriteBlend::Opaque),
        ];
        assert_eq!(indices, [0, 1, 2]);
        assert!(blend_state(SpriteBlend::Alpha).is_some());
        assert!(blend_state(SpriteBlend::Additive).is_some());
        assert!(blend_state(SpriteBlend::Opaque).is_none());
    }

    #[test]
    fn sampler_key_maps_every_variant() {
        for filter in [FilterMode::Nearest, FilterMode::Linear] {
            for address in [
                AddressMode::ClampToEdge,
                AddressMode::Repeat,
                AddressMode::MirrorRepeat,
            ] {
                let key = SamplerKey { filter, address };
                let descriptor = key.descriptor();
                assert_eq!(descriptor.mag_filter, key.filter());
                assert_eq!(descriptor.min_filter, key.filter());
                assert_eq!(descriptor.mipmap_filter, key.mipmap_filter());
                assert_eq!(descriptor.address_mode_u, key.address());
                assert_eq!(descriptor.address_mode_v, key.address());
            }
        }
        assert_eq!(
            SamplerKey {
                filter: FilterMode::Nearest,
                address: AddressMode::ClampToEdge
            }
            .filter(),
            wgpu::FilterMode::Nearest
        );
        assert_eq!(
            SamplerKey {
                filter: FilterMode::Linear,
                address: AddressMode::Repeat
            }
            .address(),
            wgpu::AddressMode::Repeat
        );
    }

    #[test]
    fn sampler_key_follows_the_batch_settings() {
        let mut batch = SpriteBatch::new(
            SpriteSheet::new(TextureHandle::from_raw(0), [8, 8], [4, 4]).expect("sheet"),
        );
        batch.push(Sprite::new(UvRect::FULL, [4.0, 4.0]));
        assert_eq!(
            SamplerKey::of(&batch),
            SamplerKey {
                filter: FilterMode::Nearest,
                address: AddressMode::ClampToEdge
            }
        );
        batch.filter = FilterMode::Linear;
        batch.address = AddressMode::MirrorRepeat;
        assert_eq!(
            SamplerKey::of(&batch),
            SamplerKey {
                filter: FilterMode::Linear,
                address: AddressMode::MirrorRepeat
            }
        );
    }
}
