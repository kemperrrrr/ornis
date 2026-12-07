//! CPU material images and their lossless scene transport representation.

use ornis_texture::{CpuImage, Ktx2Image, TextureImage};
use serde::{Deserialize, Serialize};

/// Imported images and glTF map factors, independent of GPU texture handles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaterialImages {
    /// Base-color image.
    #[serde(default, with = "image")]
    pub base_color: Option<TextureImage>,
    /// Metallic-roughness image.
    #[serde(default, with = "image")]
    pub metallic_roughness: Option<TextureImage>,
    /// Emissive image.
    #[serde(default, with = "image")]
    pub emissive: Option<TextureImage>,
    /// Tangent-space normal image.
    #[serde(default, with = "image")]
    pub normal: Option<TextureImage>,
    /// Ambient occlusion image.
    #[serde(default, with = "image")]
    pub occlusion: Option<TextureImage>,
    /// Normal-map XY multiplier.
    #[serde(default = "one")]
    pub normal_scale: f32,
    /// Occlusion-map strength.
    #[serde(default = "one")]
    pub occlusion_strength: f32,
}

fn one() -> f32 {
    1.0
}

impl Default for MaterialImages {
    fn default() -> Self {
        Self {
            base_color: None,
            metallic_roughness: None,
            emissive: None,
            normal: None,
            occlusion: None,
            normal_scale: 1.0,
            occlusion_strength: 1.0,
        }
    }
}

#[cfg(feature = "gltf")]
// qual:allow(dry, boilerplate) reason: "the image set is the loaded material's five slots; cloning them is the conversion"
impl From<&ornis_gltf::LoadedMaterial> for MaterialImages {
    fn from(material: &ornis_gltf::LoadedMaterial) -> Self {
        Self {
            base_color: material.textures.base_color_texture.clone(),
            metallic_roughness: material.textures.metallic_roughness_texture.clone(),
            emissive: material.textures.emissive_texture.clone(),
            normal: material.textures.normal_texture.clone(),
            occlusion: material.textures.occlusion_texture.clone(),
            normal_scale: material.normal_scale,
            occlusion_strength: material.occlusion_strength,
        }
    }
}

mod image {
    use super::{CpuImage, Ktx2Image, TextureImage};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize)]
    enum ImageRef<'a> {
        Rgba8 {
            width: u32,
            height: u32,
            pixels: &'a [u8],
        },
        Ktx2(&'a [u8]),
    }

    #[derive(Deserialize)]
    enum ImageOwned {
        Rgba8 {
            width: u32,
            height: u32,
            pixels: Vec<u8>,
        },
        Ktx2(Vec<u8>),
    }

    // qual:allow(test_quality, untested) reason: "serde(with) calls this; the material-image round trip is the test"
    pub(super) fn serialize<S: Serializer>(
        value: &Option<TextureImage>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let value = value.as_ref().map(|image| match image {
            TextureImage::Rgba8(image) => ImageRef::Rgba8 {
                width: image.width,
                height: image.height,
                pixels: &image.pixels,
            },
            TextureImage::Ktx2(image) => ImageRef::Ktx2(image.bytes()),
        });
        value.serialize(serializer)
    }

    // qual:allow(test_quality, untested) reason: "serde(with) calls this; the material-image round trip is the test"
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<TextureImage>, D::Error> {
        let value = Option::<ImageOwned>::deserialize(deserializer)?;
        value
            .map(|image| match image {
                ImageOwned::Rgba8 {
                    width,
                    height,
                    pixels,
                } => CpuImage::from_rgba8(width, height, pixels).map(TextureImage::Rgba8),
                ImageOwned::Ktx2(bytes) => Ktx2Image::from_bytes(bytes).map(TextureImage::Ktx2),
            })
            .transpose()
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_default_and_invalid_images_are_rejected() {
        let empty: MaterialImages = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, MaterialImages::default());
        assert!(
            serde_json::from_str::<MaterialImages>(
                r#"{"base_color":{"Rgba8":{"width":2,"height":2,"pixels":[1,2,3,4]}}}"#
            )
            .is_err()
        );
        assert!(serde_json::from_str::<MaterialImages>(r#"{"normal":{"Ktx2":[1,2,3]}}"#).is_err());
    }
}
