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
        Self {
            base_color: material.textures.base_color_texture.clone(),
            metallic_roughness: material.textures.metallic_roughness_texture.clone(),
            emissive: material.textures.emissive_texture.clone(),
            normal: material.textures.normal_texture.clone(),
            occlusion: material.textures.occlusion_texture.clone(),
            normal_scale: material.normal_scale,
            occlusion_strength: material.occlusion_strength,
            normal_format: normal_format_of(material.textures.normal_texture.as_ref()),
        }
    }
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
                } => CpuImage::from_rgba8(width, height, pixels).map(TextureImage::Rgba8),
                ImageOwned::Ktx2(bytes) => Ktx2Image::from_bytes(bytes).map(TextureImage::Ktx2),
            })
            .transpose()
            .map_err(serde::de::Error::custom)
    }

    fn pixels_b64<S: Serializer>(pixels: &&[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&encode_b64(pixels))
    }

    fn pixels_any<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let value = PixelBlob::deserialize(deserializer)?;
        match value {
            PixelBlob::Base64(text) => decode_b64(&text).map_err(serde::de::Error::custom),
            PixelBlob::Numbers(bytes) => Ok(bytes),
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum PixelBlob {
        Base64(String),
        Numbers(Vec<u8>),
    }

    fn encode_b64(bytes: &[u8]) -> String {
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
            let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
            let packed = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((packed >> 18) & 63) as usize] as char);
            out.push(TABLE[((packed >> 12) & 63) as usize] as char);
            out.push(if chunk.len() > 1 {
                TABLE[((packed >> 6) & 63) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                TABLE[(packed & 63) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    fn decode_b64(text: &str) -> Result<Vec<u8>, &'static str> {
        fn value(byte: u8) -> Result<u8, &'static str> {
            match byte {
                b'A'..=b'Z' => Ok(byte - b'A'),
                b'a'..=b'z' => Ok(byte - b'a' + 26),
                b'0'..=b'9' => Ok(byte - b'0' + 52),
                b'+' => Ok(62),
                b'/' => Ok(63),
                _ => Err("pixel base64"),
            }
        }
        let bytes = text.as_bytes();
        if !bytes.len().is_multiple_of(4) {
            return Err("pixel base64 length");
        }
        let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
        for chunk in bytes.chunks(4) {
            let pad = chunk.iter().filter(|byte| **byte == b'=').count();
            if pad > 2 {
                return Err("pixel base64 padding");
            }
            let packed = (u32::from(value(chunk[0])?) << 18)
                | (u32::from(value(chunk[1])?) << 12)
                | (u32::from(if chunk[2] == b'=' {
                    0
                } else {
                    value(chunk[2])?
                }) << 6)
                | u32::from(if chunk[3] == b'=' {
                    0
                } else {
                    value(chunk[3])?
                });
            out.push((packed >> 16) as u8);
            if pad < 2 {
                out.push((packed >> 8) as u8);
            }
            if pad < 1 {
                out.push(packed as u8);
            }
        }
        Ok(out)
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
}
