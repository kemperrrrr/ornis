//! Shared shader bind-group resource tables and compute-pipeline builder.

/// The WGSL type name for buffers comes from the Rust side
/// (`WgslStruct::WGSL_NAME` for derived layouts, `OPENPBR_WGSL_NAME` for the
/// shared material) — never a retyped string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// `var<uniform> name: Ty`.
    Uniform(&'static str),
    /// `var<storage, read> name: Ty`.
    StorageRead(&'static str),
    /// `var<storage, read> name: array<Ty>`.
    StorageReadArray(&'static str),
    /// `var<storage, read_write> name: Ty`.
    StorageRw(&'static str),
    /// `var name: texture_2d<f32>`.
    TextureFloat,
    /// `var name: texture_2d<f32>` bound to a non-filterable format
    /// (`R32Float`): `textureLoad` only, no sampler.
    TextureFloatUnfilterable,
    /// `var name: texture_2d<u32>`.
    TextureUint,
    /// `var name: texture_depth_2d`.
    TextureDepth,
    /// `var name: texture_depth_2d_array` (shadow-map layers).
    TextureDepthArray,
    /// `var name: texture_depth_cube_array` (point-light shadow cubes).
    TextureDepthCubeArray,
    /// `var name: texture_cube<f32>` (prefiltered specular / irradiance).
    TextureCube,
    /// `var name: texture_3d<f32>` (the volumetric density grid).
    Texture3d,
    /// `var name: texture_storage_3d<rgba16float, write>` (compute injection).
    StorageTexture3d,
    /// `var name: sampler`.
    Sampler,
    /// `var name: sampler_comparison` (shadow PCF).
    SamplerComparison,
}

impl ResourceKind {
    /// Full WGSL type spelling for a `var` declaration. Array wrappers are
    /// structural (a separate variant), so element type names always come
    /// from the Rust side.
    pub fn wgsl_ty_full(&self) -> String {
        match self {
            Self::Uniform(ty) | Self::StorageRead(ty) | Self::StorageRw(ty) => ty.to_string(),
            Self::StorageReadArray(elem) => format!("array<{elem}>"),
            Self::TextureFloat => "texture_2d<f32>".to_string(),
            Self::TextureFloatUnfilterable => "texture_2d<f32>".to_string(),
            Self::TextureUint => "texture_2d<u32>".to_string(),
            Self::TextureDepth => "texture_depth_2d".to_string(),
            Self::TextureDepthArray => "texture_depth_2d_array".to_string(),
            Self::TextureDepthCubeArray => "texture_depth_cube_array".to_string(),
            Self::TextureCube => "texture_cube<f32>".to_string(),
            Self::Texture3d => "texture_3d<f32>".to_string(),
            Self::StorageTexture3d => "texture_storage_3d<rgba16float, write>".to_string(),
            Self::Sampler => "sampler".to_string(),
            Self::SamplerComparison => "sampler_comparison".to_string(),
        }
    }

    /// Full WGSL type spelling for a `var` declaration at a sample count:
    /// the single-sample spelling, except depth and integer layers in MSAA
    /// mode, which spell the multisampled texture types (see
    /// [`resource_stays_multisampled`]) and load sample 0 with the unchanged
    /// `textureLoad` call text.
    pub fn wgsl_ty_for_samples(&self, sample_count: u32) -> String {
        if sample_count > 1 && resource_stays_multisampled(self) {
            self.wgsl_ty_multisampled()
        } else {
            self.wgsl_ty_full()
        }
    }

    /// Multisampled WGSL type spelling of a texture resource (the AO raw
    /// pass keeps its normal per-sample too, so a pass that selects this
    /// spelling does so through its own resource table).
    pub fn wgsl_ty_multisampled(&self) -> String {
        match self {
            Self::TextureFloat => "texture_multisampled_2d<f32>".to_string(),
            Self::TextureUint => "texture_multisampled_2d<u32>".to_string(),
            Self::TextureDepth => "texture_depth_multisampled_2d".to_string(),
            _ => self.wgsl_ty_full(),
        }
    }

    /// The matching `wgpu` binding type; `multisampled` threads the runtime
    /// MSAA flag through to texture resources.
    pub fn bgl_ty(&self, multisampled: bool) -> wgpu::BindingType {
        match self {
            Self::Uniform(_) => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            Self::StorageRead(_) | Self::StorageReadArray(_) => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            Self::StorageRw(_) => wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: false },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            Self::TextureFloat => wgpu::BindingType::Texture {
                // Multisampled floats are not filterable (wgpu): the MSAA
                // normal is `textureLoad`ed per sample, never sampled.
                sample_type: wgpu::TextureSampleType::Float {
                    filterable: !multisampled,
                },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled,
            },
            Self::TextureFloatUnfilterable => wgpu::BindingType::Texture {
                // `R32Float` without the float32-filterable feature: the IES
                // atlas is `textureLoad`ed at computed texels, never sampled.
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled,
            },
            Self::TextureUint => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Uint,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled,
            },
            Self::TextureDepth => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled,
            },
            Self::TextureDepthArray => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2Array,
                multisampled,
            },
            Self::TextureDepthCubeArray => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::CubeArray,
                multisampled,
            },
            Self::TextureCube => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::Cube,
                multisampled,
            },
            Self::Texture3d => wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D3,
                // A 3D texture has no multisampled form.
                multisampled: false,
            },
            Self::StorageTexture3d => wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: wgpu::TextureFormat::Rgba16Float,
                view_dimension: wgpu::TextureViewDimension::D3,
            },
            Self::Sampler => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            Self::SamplerComparison => {
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)
            }
        }
    }
}

/// One pass resource: where it binds, when it is visible, under what WGSL
/// name. A pass's `*_RESOURCES` table is the single source of truth for the
/// `wgpu` layout entry ([`bgl_entry`]) and for the artifact tests that parse
/// the checked-in WGSL back — the numbers cannot drift between shader and
/// pipeline layout.
#[derive(Debug, Clone, Copy)]
pub struct Resource {
    /// `@group` index.
    pub group: u32,
    /// `@binding` index.
    pub binding: u32,
    /// Shader stages that can see this resource.
    pub visibility: wgpu::ShaderStages,
    /// WGSL variable name (`camera`, `materials`, …).
    pub name: &'static str,
    /// Address space / resource class.
    pub kind: ResourceKind,
    /// Minimum buffer binding size in bytes (`Some` only where the
    /// handwritten layout carried an explicit size); ignored for
    /// textures/samplers.
    pub min_size: Option<u64>,
}

/// Whether a resource bound to an MSAA target keeps multisampled storage
/// instead of resolving into a single-sample texture upstream.
///
/// Float color layers resolve (`resolve_target`) into single-sample textures,
/// so they stay plain `texture_2d` in both WGSL and layout. Depth
/// ([`ResourceKind::TextureDepth`]) and the integer material-id layer
/// ([`ResourceKind::TextureUint`], loaded but never filtered) have no resolve
/// target in `wgpu` render passes, so they stay multisampled and shaders load
/// sample 0. Shadow-map arrays/cubes stay single-sample (the shadow pre-pass
/// never runs MSAA).
pub fn resource_stays_multisampled(kind: &ResourceKind) -> bool {
    matches!(kind, ResourceKind::TextureDepth | ResourceKind::TextureUint)
}

/// Runtime bind-group entries from a [`Resource`] table: binding numbers
/// come from the table (single source with the WGSL decls and the BGL),
/// so a table reorder propagates here by construction. Only the
/// name → live resource mapping stays per call site.
///
/// Returns `None` when any row fails to resolve — callers skip the pass
/// (or the probe bind group) instead of panicking on a table/call-site drift.
pub fn bind_group_entries<'a>(
    table: &[Resource],
    resolve: impl Fn(&Resource) -> Option<wgpu::BindingResource<'a>>,
) -> Option<Vec<wgpu::BindGroupEntry<'a>>> {
    table
        .iter()
        .map(|r| {
            Some(wgpu::BindGroupEntry {
                binding: r.binding,
                resource: resolve(r)?,
            })
        })
        .collect()
}

/// `wgpu` bind-group-layout entry for one [`Resource`]; `multisampled`
/// threads the runtime MSAA flag through to texture resources.
pub fn bgl_entry(r: &Resource, multisampled: bool) -> wgpu::BindGroupLayoutEntry {
    let min_binding_size = match (r.min_size, &r.kind) {
        (
            Some(bytes),
            ResourceKind::Uniform(_)
            | ResourceKind::StorageRead(_)
            | ResourceKind::StorageReadArray(_)
            | ResourceKind::StorageRw(_),
        ) => std::num::NonZeroU64::new(bytes),
        _ => None,
    };
    wgpu::BindGroupLayoutEntry {
        binding: r.binding,
        visibility: r.visibility,
        ty: match r.kind.bgl_ty(multisampled) {
            wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset,
                ..
            } => wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset,
                min_binding_size,
            },
            other => other,
        },
        count: None,
    }
}

/// `wgpu` bind-group-layout entry for one [`Resource`] at a sample count:
/// identical to [`bgl_entry`] with `false` at 1x; in MSAA mode only the
/// layers that stay multisampled bind multisampled (see
/// [`resource_stays_multisampled`]) — resolved float layers bind the
/// single-sample resolve textures.
pub fn bgl_entry_for_samples(r: &Resource, sample_count: u32) -> wgpu::BindGroupLayoutEntry {
    bgl_entry(r, sample_count > 1 && resource_stays_multisampled(&r.kind))
}

/// Builds a single-entry compute pipeline.
pub fn compute_pipeline(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    shader: &wgpu::ShaderModule,
    entry_point: &str,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        module: shader,
        entry_point: Some(entry_point),
        compilation_options: Default::default(),
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::ResourceKind;

    #[test]
    fn storage_texture_3d_has_a_matching_host_and_shader_contract() {
        let kind = ResourceKind::StorageTexture3d;
        assert_eq!(
            kind.wgsl_ty_full(),
            "texture_storage_3d<rgba16float, write>"
        );
        assert_eq!(kind.wgsl_ty_for_samples(4), kind.wgsl_ty_full());
        assert!(matches!(
            kind.bgl_ty(false),
            wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: wgpu::TextureFormat::Rgba16Float,
                view_dimension: wgpu::TextureViewDimension::D3,
            }
        ));
        // A 3D storage texture has no multisampled form.
        assert!(matches!(
            kind.bgl_ty(true),
            wgpu::BindingType::StorageTexture { .. }
        ));
    }
}
