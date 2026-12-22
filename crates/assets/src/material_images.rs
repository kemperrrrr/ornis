//! CPU material images and their lossless scene transport representation.

use crate::scene::RenderTextureId;
use ornis_texture::{CpuImage, Ktx2Image, TextureImage, TextureRole};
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

/// Camera output textures bound to material image slots, by texture name.
///
/// One optional [`RenderTextureId`] per [`TextureRole`]: when a slot names a
/// texture, the material samples the image a camera renders into that
/// texture instead of a CPU image ([`MaterialImages`] keeps both kinds, so a
/// scene can mix them). The link is by name, not by GPU handle: a resize or a
/// cache renumber re-resolves it and never breaks the binding.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialRenderTargets {
    /// Base-color slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_color: Option<RenderTextureId>,
    /// Metallic-roughness slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic_roughness: Option<RenderTextureId>,
    /// Emissive slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<RenderTextureId>,
    /// Normal slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal: Option<RenderTextureId>,
    /// Occlusion slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occlusion: Option<RenderTextureId>,
}

impl MaterialRenderTargets {
    /// True when no slot names a texture (the default, absent on the wire).
    pub fn is_empty(&self) -> bool {
        self.base_color.is_none()
            && self.metallic_roughness.is_none()
            && self.emissive.is_none()
            && self.normal.is_none()
            && self.occlusion.is_none()
    }

    /// Texture named for `role`, if any.
    pub fn get(&self, role: TextureRole) -> Option<&RenderTextureId> {
        match role {
            TextureRole::BaseColor => self.base_color.as_ref(),
            TextureRole::MetallicRoughness => self.metallic_roughness.as_ref(),
            TextureRole::Emissive => self.emissive.as_ref(),
            TextureRole::Normal => self.normal.as_ref(),
            TextureRole::Occlusion => self.occlusion.as_ref(),
        }
    }

    /// Names `id` for `role`, replacing a previous target.
    pub fn set(&mut self, role: TextureRole, id: RenderTextureId) {
        match role {
            TextureRole::BaseColor => self.base_color = Some(id),
            TextureRole::MetallicRoughness => self.metallic_roughness = Some(id),
            TextureRole::Emissive => self.emissive = Some(id),
            TextureRole::Normal => self.normal = Some(id),
            TextureRole::Occlusion => self.occlusion = Some(id),
        }
    }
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
    /// Camera output textures per slot, by name. Empty on the wire when no
    /// slot names one.
    #[serde(default, skip_serializing_if = "MaterialRenderTargets::is_empty")]
    pub render_targets: MaterialRenderTargets,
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

/// Shares one pixel buffer across equal images loaded into one scene.
///
/// Deserialization builds a fresh `Arc` per entity. Dedup then compares those
/// bytes on every frame. Sharing once at load makes later equality an
/// `Arc::ptr_eq`.
#[derive(Default)]
pub(crate) struct ImageShare {
    rgba: std::collections::HashMap<u64, Vec<CpuImage>>,
    ktx2: std::collections::HashMap<u64, Vec<Ktx2Image>>,
}

impl ImageShare {
    fn share_owned(&mut self, image: TextureImage) -> TextureImage {
        match image {
            TextureImage::Rgba8(cpu) => TextureImage::Rgba8(self.share_rgba(cpu)),
            TextureImage::Ktx2(image) => TextureImage::Ktx2(self.share_ktx2(image)),
        }
    }

    fn share_rgba(&mut self, image: CpuImage) -> CpuImage {
        let bucket = self.rgba.entry(image.content_id()).or_default();
        if let Some(existing) = bucket.iter().find(|known| *known == &image) {
            return existing.clone();
        }
        bucket.push(image.clone());
        image
    }

    fn share_ktx2(&mut self, image: Ktx2Image) -> Ktx2Image {
        let bucket = self.ktx2.entry(image.content_id()).or_default();
        if let Some(existing) = bucket.iter().find(|known| *known == &image) {
            return existing.clone();
        }
        bucket.push(image.clone());
        image
    }
}

impl MaterialImages {
    pub(crate) fn share_with(&mut self, share: &mut ImageShare) {
        for slot in [
            &mut self.base_color,
            &mut self.metallic_roughness,
            &mut self.emissive,
            &mut self.normal,
            &mut self.occlusion,
        ] {
            if let Some(image) = slot.take() {
                *slot = Some(share.share_owned(image));
            }
        }
    }
}

impl Default for MaterialImages {
    fn default() -> Self {
        Self {
            base_color: None,
            metallic_roughness: None,
            emissive: None,
            normal: None,
            occlusion: None,
            render_targets: MaterialRenderTargets::default(),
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
            ..Default::default()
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
    let mut pixels = Vec::with_capacity(cpu.pixels().len());
    for texel in cpu.pixels().chunks_exact(4) {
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

    fn rgba_channels() -> u8 {
        4
    }

    fn stored_channels(channels: u8) -> u8 {
        const MIN_SOURCE_CHANNELS: u8 = 1;
        const MAX_SOURCE_CHANNELS: u8 = 4;
        if (MIN_SOURCE_CHANNELS..=MAX_SOURCE_CHANNELS).contains(&channels) {
            channels
        } else {
            MAX_SOURCE_CHANNELS
        }
    }

    #[derive(Serialize)]
    enum ImageRef<'a> {
        Rgba8 {
            width: u32,
            height: u32,
            #[serde(serialize_with = "pixels_b64")]
            pixels: &'a [u8],
            source_channels: u8,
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
            #[serde(default = "rgba_channels")]
            source_channels: u8,
        },
        Ktx2(#[serde(deserialize_with = "pixels_any")] Vec<u8>),
    }

    // qual:allow(test_quality, untested) reason: "serde(with) calls this; the material-image round trip is the test"
    pub(super) fn serialize<S: Serializer>(
        value: &Option<TextureImage>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if let Some(TextureImage::Rgba8(image)) = value
            && image.pixels().len() > ornis_texture::MAX_STORED_RGBA_BYTES
        {
            return Err(serde::ser::Error::custom(
                "image exceeds the stored texture budget",
            ));
        }
        let value = value.as_ref().map(|image| match image {
            TextureImage::Rgba8(image) => ImageRef::Rgba8 {
                width: image.width,
                height: image.height,
                pixels: image.pixels(),
                source_channels: image.source_channels,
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
                    source_channels,
                } => CpuImage::from_stored(width, height, pixels)
                    .map(|image| image.with_source_channels(stored_channels(source_channels)))
                    .map(TextureImage::Rgba8),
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
    fn pixels_any<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        use base64::Engine;
        let value = PixelBlob::deserialize(deserializer)?;
        match value {
            PixelBlob::Base64(text) => {
                // Base64 of the largest KTX2 file `Ktx2Image::from_bytes` accepts.
                // An RGBA8 payload is checked again, after decode, against
                // [`ornis_texture::MAX_STORED_RGBA_BYTES`]. A 4096² map is
                // about 89 million characters and must pass this gate.
                const MAX_CONTAINER_BYTES: usize = 512 * 1024 * 1024;
                const MAX_BASE64_CHARS: usize = MAX_CONTAINER_BYTES.div_ceil(3) * 4;
                if text.len() > MAX_BASE64_CHARS {
                    return Err(serde::de::Error::custom(
                        "image base64 exceeds the stored texture budget",
                    ));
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
    fn render_targets_round_trip_and_stay_absent_when_empty() {
        let empty = MaterialImages::default();
        let json = serde_json::to_string(&empty).unwrap();
        assert!(!json.contains("render_targets"), "{json}");
        let id = RenderTextureId::new("screen").unwrap();
        let images = MaterialImages {
            render_targets: MaterialRenderTargets {
                base_color: Some(id.clone()),
                emissive: Some(id),
                ..Default::default()
            },
            ..Default::default()
        };
        let decoded: MaterialImages =
            serde_json::from_str(&serde_json::to_string(&images).unwrap()).unwrap();
        assert_eq!(decoded, images);
        assert_eq!(
            decoded.render_targets.get(TextureRole::BaseColor),
            Some(&RenderTextureId::new("screen").unwrap())
        );
        assert!(decoded.render_targets.get(TextureRole::Normal).is_none());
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
    fn a_four_k_rgba_image_round_trips() {
        const EDGE: usize = 4096;
        let pixels = vec![0; EDGE * EDGE * 4];
        let images = MaterialImages {
            base_color: Some(TextureImage::Rgba8(
                CpuImage::new(EDGE as u32, EDGE as u32, pixels).with_source_channels(4),
            )),
            ..Default::default()
        };
        let encoded = serde_json::to_string(&images).unwrap();
        assert!(encoded.len() > 64 * 1024 * 1024);
        let decoded: MaterialImages = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, images);
    }

    #[test]
    fn a_loaded_scene_shares_one_buffer_for_equal_images() {
        let images = MaterialImages {
            base_color: Some(TextureImage::Rgba8(
                CpuImage::from_rgba8(2, 2, vec![7; 16]).unwrap(),
            )),
            ..Default::default()
        };
        let json = serde_json::to_string(&images).unwrap();
        let mut first: MaterialImages = serde_json::from_str(&json).unwrap();
        let mut second: MaterialImages = serde_json::from_str(&json).unwrap();
        let first_pixels = first
            .base_color
            .as_ref()
            .unwrap()
            .rgba8()
            .unwrap()
            .pixels()
            .as_ptr();
        let second_pixels = second
            .base_color
            .as_ref()
            .unwrap()
            .rgba8()
            .unwrap()
            .pixels()
            .as_ptr();
        assert_ne!(first_pixels, second_pixels);
        let mut share = ImageShare::default();
        first.share_with(&mut share);
        second.share_with(&mut share);
        assert!(
            first
                .base_color
                .as_ref()
                .unwrap()
                .rgba8()
                .unwrap()
                .same_buffer(second.base_color.as_ref().unwrap().rgba8().unwrap())
        );
        let mut scene = crate::scene::Scene {
            name: "shared".into(),
            entities: vec![loaded_entity("a", first), loaded_entity("b", second)],
            lights: Vec::new(),
            camera: crate::scene::CameraDesc::default(),
            ambient: [0.0; 3],
            ..crate::scene::Scene::default()
        };
        scene.share_material_images();
        let shared = scene.entities[0]
            .material_images
            .as_ref()
            .unwrap()
            .base_color
            .as_ref()
            .unwrap()
            .rgba8()
            .unwrap();
        let other = scene.entities[1]
            .material_images
            .as_ref()
            .unwrap()
            .base_color
            .as_ref()
            .unwrap()
            .rgba8()
            .unwrap();
        assert!(shared.same_buffer(other));
    }

    fn loaded_entity(name: &str, images: MaterialImages) -> crate::scene::EntityDesc {
        crate::scene::EntityDesc {
            name: name.into(),
            transform: crate::scene::TransformDesc::from_translation(glam::Vec3::ZERO),
            mesh: crate::scene::MeshDesc::default(),
            material: crate::scene::MaterialDesc::default(),
            mesh_attributes: None,
            material_images: Some(images),
            ..crate::scene::EntityDesc::default()
        }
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

    #[test]
    fn source_channels_round_trip_and_out_of_range_becomes_rgba() {
        let images = MaterialImages {
            base_color: Some(TextureImage::Rgba8(
                CpuImage::new(1, 1, vec![1, 2, 3, 4]).with_source_channels(2),
            )),
            ..Default::default()
        };
        let decoded: MaterialImages =
            serde_json::from_str(&serde_json::to_string(&images).unwrap()).unwrap();
        let TextureImage::Rgba8(image) = decoded.base_color.unwrap() else {
            panic!("rgba");
        };
        assert_eq!(image.source_channels, 2);
        let odd = r#"{"base_color":{"Rgba8":{"width":1,"height":1,"pixels":[1,2,3,4],"source_channels":9}}}"#;
        let decoded: MaterialImages = serde_json::from_str(odd).unwrap();
        let TextureImage::Rgba8(image) = decoded.base_color.unwrap() else {
            panic!("rgba");
        };
        assert_eq!(image.source_channels, 4);
    }

    #[cfg(feature = "gltf")]
    #[test]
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
        assert_eq!(normal.pixels(), &[10, 200, 0, 255]);
    }
}
