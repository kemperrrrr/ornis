//! CPU material images and their lossless scene transport representation.

use ornis_texture::{CpuImage, Ktx2Image, TextureImage};
use serde::{Deserialize, Serialize};

/// How a normal map stores its tangent-space vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum NormalMapFormat {
    /// Three encoded components, including signed Z. This is the glTF default.
    #[default]
    Rgb,
    /// Encoded X and Y. The shader reconstructs a positive Z.
    TwoChannel,
}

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
    /// Layout of [`Self::normal`]. Missing on older scenes, which are RGB.
    #[serde(default)]
    pub normal_format: NormalMapFormat,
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
            normal_format: NormalMapFormat::Rgb,
        }
    }
}

#[cfg(feature = "gltf")]
// qual:allow(dry, boilerplate) reason: "the image set is the loaded material's five slots; cloning them is the conversion"
impl From<&ornis_gltf::LoadedMaterial> for MaterialImages {
    fn from(material: &ornis_gltf::LoadedMaterial) -> Self {
        let normal = expand_luma_alpha_normal(material.textures.normal_texture.clone());
        Self {
            base_color: material.textures.base_color_texture.clone(),
            metallic_roughness: material.textures.metallic_roughness_texture.clone(),
            emissive: material.textures.emissive_texture.clone(),
            normal_format: normal_format_of(normal.as_ref()),
            normal,
            occlusion: material.textures.occlusion_texture.clone(),
            normal_scale: material.normal_scale,
            occlusion_strength: material.occlusion_strength,
        }
    }
}

#[cfg(feature = "gltf")]
// qual:allow(complexity, magic_numbers) reason: "LA expands to (L, A, 0, 255): unused blue and opaque alpha"
fn expand_luma_alpha_normal(image: Option<TextureImage>) -> Option<TextureImage> {
    let Some(TextureImage::Rgba8(cpu)) = &image else {
        return image;
    };
    if cpu.source_channels != 2 {
        return image;
    }
    // `image` expands gray+alpha to (L, L, L, A). The second authored channel
    // is alpha, and a two-channel normal decode reads Y from green.
    let mut pixels = Vec::with_capacity(cpu.pixels.len());
    for texel in cpu.pixels.chunks_exact(4) {
        pixels.extend_from_slice(&[texel[0], texel[3], 0, 255]);
    }
    Some(TextureImage::Rgba8(
        CpuImage::new(cpu.width, cpu.height, pixels).with_source_channels(2),
    ))
}

#[cfg(feature = "gltf")]
fn normal_format_of(image: Option<&ornis_texture::TextureImage>) -> NormalMapFormat {
    match image {
        Some(ornis_texture::TextureImage::Rgba8(image)) if image.source_channels == 2 => {
            NormalMapFormat::TwoChannel
        }
        Some(ornis_texture::TextureImage::Ktx2(image)) if image.is_two_channel() => {
            NormalMapFormat::TwoChannel
        }
        _ => NormalMapFormat::Rgb,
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
            #[serde(serialize_with = "pixels_b64")]
            pixels: &'a [u8],
        },
        Ktx2(#[serde(serialize_with = "pixels_b64")] &'a [u8]),
    }

    #[derive(Deserialize)]
    enum ImageOwned {
        Rgba8 {
            width: u32,
            height: u32,
            #[serde(deserialize_with = "pixels_any")]
            pixels: Vec<u8>,
        },
        Ktx2(#[serde(deserialize_with = "pixels_any")] Vec<u8>),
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
                } => CpuImage::from_stored(width, height, pixels).map(TextureImage::Rgba8),
                ImageOwned::Ktx2(bytes) => Ktx2Image::from_bytes(bytes).map(TextureImage::Ktx2),
            })
            .transpose()
            .map_err(serde::de::Error::custom)
    }

    // qual:allow(test_quality, untested) reason: "serde(with) calls this; the material-image round trip is the test"
    fn pixels_b64<S: Serializer>(pixels: &&[u8], serializer: S) -> Result<S::Ok, S::Error> {
        use base64::Engine;
        serializer.serialize_str(&base64::engine::general_purpose::STANDARD.encode(pixels))
    }

    // qual:allow(test_quality, untested) reason: "serde(with) calls this; the material-image round trip is the test"
    // qual:allow(complexity, magic_numbers) reason: "64 MiB is the stored-image cap, written as 64 * 1024 * 1024"
    fn pixels_any<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        use base64::Engine;
        let value = PixelBlob::deserialize(deserializer)?;
        match value {
            PixelBlob::Base64(text) => {
                const MAX_BASE64_CHARS: usize = 64 * 1024 * 1024;
                if text.len() > MAX_BASE64_CHARS {
                    return Err(serde::de::Error::custom("image base64 exceeds 64 MiB"));
                }
                base64::engine::general_purpose::STANDARD
                    .decode(text)
                    .map_err(serde::de::Error::custom)
            }
            PixelBlob::Numbers(bytes) => Ok(bytes),
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum PixelBlob {
        Base64(String),
        Numbers(Vec<u8>),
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

    #[test]
    fn an_image_past_the_upload_edge_still_round_trips() {
        let width = ornis_texture::MAX_TEXTURE_EDGE + 1;
        let pixels = vec![0; width as usize * 4];
        let images = MaterialImages {
            base_color: Some(TextureImage::Rgba8(
                CpuImage::new(width, 1, pixels).with_source_channels(4),
            )),
            ..Default::default()
        };
        assert!(CpuImage::from_rgba8(width, 1, vec![0; width as usize * 4]).is_err());
        let decoded: MaterialImages =
            serde_json::from_str(&serde_json::to_string(&images).unwrap()).unwrap();
        assert_eq!(decoded, images);
    }

    #[test]
    fn rgba_pixels_round_trip_as_base64_and_still_accept_number_arrays() {
        let images = MaterialImages {
            base_color: Some(TextureImage::Rgba8(CpuImage::new(
                1,
                1,
                vec![10, 20, 30, 255],
            ))),
            normal_format: NormalMapFormat::TwoChannel,
            ..Default::default()
        };
        let json = serde_json::to_string(&images).unwrap();
        assert!(json.contains("\"pixels\":\"ChQe/w==\""), "{json}");
        let decoded: MaterialImages = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, images);
        let legacy = r#"{"base_color":{"Rgba8":{"width":1,"height":1,"pixels":[10,20,30,255]}},"normal_format":"TwoChannel"}"#;
        assert_eq!(
            serde_json::from_str::<MaterialImages>(legacy).unwrap(),
            images
        );
    }

    #[cfg(feature = "gltf")]
    #[test]
    // qual:allow(complexity, magic_numbers) reason: "the fixture is one LA texel and its swizzled RGBA"
    fn luma_alpha_png_normal_moves_the_second_channel_into_green() {
        // `to_rgba8` of a gray+alpha texel is (L, L, L, A). The import test
        // in `ornis-gltf` checks that a real LA PNG arrives in this shape.
        let source =
            TextureImage::Rgba8(CpuImage::new(1, 1, vec![10, 10, 10, 200]).with_source_channels(2));
        let images = MaterialImages::from(&ornis_gltf::LoadedMaterial {
            base_color: [1.0, 1.0, 1.0],
            metallic: 0.0,
            roughness: 1.0,
            emission: [0.0, 0.0, 0.0],
            normal_scale: 1.0,
            occlusion_strength: 1.0,
            textures: ornis_gltf::LoadedTextures {
                normal_texture: Some(source),
                ..Default::default()
            },
        });
        assert_eq!(images.normal_format, NormalMapFormat::TwoChannel);
        let TextureImage::Rgba8(normal) = images.normal.as_ref().expect("normal") else {
            panic!("rgba normal");
        };
        assert_eq!(normal.pixels.as_ref(), &[10, 200, 0, 255]);
    }
}
