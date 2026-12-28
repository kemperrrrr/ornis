//! Texture cache, dynamic and 3D volume textures, GPU upload helpers,
//! and material image resolution for `ornis-render`.

#![warn(missing_docs)]

pub mod camera_bindings;
pub mod material_images;
pub mod texture_upload;
pub mod textures;

pub use camera_bindings::CameraTextureBindings;
pub use textures::{
    CpuImage, DynamicTexture, DynamicTextureError, GpuTexture, GpuTexture3d, MAX_TEXTURE_EDGE,
    MaterialTextureSet, NormalMapFormat, TextureCache, TextureHandle, TextureRole,
    TextureUploadError, VolumeSize, sample_albedo_linear, sample_metallic_roughness,
    sampler_descriptor_for_role, upload_texture_3d, write_volume,
};
