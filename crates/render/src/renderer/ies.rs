//! IES photometric atlas: profile packing, slot validation and upload.
//!
//! A parsed `IesProfile` is sampled into one 128×128 slot of the shared
//! atlas (`ornis_texture` owns the layout): slot 0 is the flat-1.0 sentinel
//! for "no profile", slots `1..=accepted` carry the uploaded profiles.
//! `GpuLight::direction.w` carries the slot a light uses; the lighting shader
//! reads the profile by direction and multiplies its radiance, so a slot of 0
//! is the exact old result.
//!
//! Validation is explicit rather than silent: profiles past the atlas
//! capacity are dropped with a warning, and a light that names a slot past
//! the uploaded profiles falls back to slot 0 with a warning (never a clamp
//! into a neighbouring profile).

use ornis_assets::ies::IesProfile;
use ornis_assets::scene::LightDesc;
use ornis_texture::IES_ATLAS_SIZE;
use ornis_texture::IES_MAX_PROFILES;
use ornis_texture::IES_NO_PROFILE_SLOT;
use ornis_texture::IES_SLOT_COUNT;
use ornis_texture::IES_SLOT_SIZE;
use ornis_texture::IesAtlasImage;

/// Profiles the IES atlas holds: the 64 slots minus the no-profile
/// sentinel.
pub const MAX_IES_PROFILES: u32 = IES_MAX_PROFILES;

/// Report of one [`crate::Renderer3D::set_ies_profiles`] upload.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IesProfileStats {
    /// Profiles written into slots `1..=accepted`.
    pub accepted: u32,
    /// Profiles (or LM-63 records) dropped past the atlas capacity or
    /// unparsable.
    pub rejected: u32,
}

/// GPU side of the atlas: one `R32Float` texture bound to the lighting pass.
pub(super) struct IesAtlas {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl IesAtlas {
    /// Allocates the atlas. Contents are written by
    /// [`IesAtlas::write`] before any slot is read: a light with slot 0
    /// short-circuits in the shader, so the uninitialized texture is never
    /// sampled.
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ies atlas"),
            size: wgpu::Extent3d {
                width: IES_ATLAS_SIZE,
                height: IES_ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self { texture, view }
    }

    /// The full-array view the lighting bind group samples.
    pub(super) fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Uploads every texel of `image`.
    pub(super) fn write(&self, queue: &wgpu::Queue, image: &IesAtlasImage) {
        let texel_bytes = std::mem::size_of::<f32>() as u32;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(image.texels()),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(IES_ATLAS_SIZE * texel_bytes),
                rows_per_image: Some(IES_ATLAS_SIZE),
            },
            wgpu::Extent3d {
                width: IES_ATLAS_SIZE,
                height: IES_ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
        );
    }
}

/// Horizontal angle a slot column spans: a full turn.
const IES_HORIZONTAL_DEG: f32 = 360.0;
/// Vertical angle a slot row spans: nadir to zenith.
const IES_VERTICAL_DEG: f32 = 180.0;

/// IES atlas slot of one light: `0` for every kind that does not use a
/// profile (directional, and area lights whose `direction.w` is reserved as
/// 0, #304), otherwise the caller's slot for light `index`.
pub(super) fn ies_slot_for(light: &LightDesc, index: usize, ies_slots: &[u32]) -> u32 {
    match light {
        LightDesc::Point { .. } | LightDesc::Spot { .. } => {
            ies_slots.get(index).copied().unwrap_or(0)
        }
        _ => 0,
    }
}

/// Packs `profiles` into atlas slots `1..`, returning the image and what fit.
///
/// Slot 0 stays the flat-1.0 sentinel. Profiles past [`IES_MAX_PROFILES`]
/// are rejected with a warning (the caller learns the counts from the
/// returned stats).
// qual:allow(iosp) reason: "one pass over the profiles: assign a slot, sample it into the atlas and count the overflow"
pub(super) fn pack_ies_atlas(profiles: &[IesProfile]) -> (IesAtlasImage, IesProfileStats) {
    let mut image = IesAtlasImage::sentinel();
    let mut accepted = 0u32;
    let mut rejected = 0u32;
    for profile in profiles {
        if accepted >= IES_MAX_PROFILES {
            rejected += 1;
            continue;
        }
        let slot = accepted + 1;
        image.fill_slot(slot, |horizontal, vertical| {
            profile.relative_intensity(horizontal * IES_HORIZONTAL_DEG, vertical * IES_VERTICAL_DEG)
        });
        accepted += 1;
    }
    if rejected > 0 {
        eprintln!(
            "IES: {rejected} profile(s) dropped: the atlas holds {IES_MAX_PROFILES} \
             ({IES_SLOT_COUNT} slots of {IES_SLOT_SIZE}×{IES_SLOT_SIZE}, slot 0 is the \
             no-profile sentinel)"
        );
    }
    (image, IesProfileStats { accepted, rejected })
}

/// Per-light slots validated against the uploaded profile count.
///
/// `slots[i]` is the atlas slot for light `i` (missing entries mean 0). A
/// slot is kept when it is 0 or `<= accepted` (and inside the atlas);
/// anything else becomes 0 with one warning for the whole call.
pub(super) fn resolve_ies_slots(slots: &[u32], light_count: usize, accepted: u32) -> Vec<u32> {
    let mut resolved = Vec::with_capacity(light_count);
    let mut rejected = 0usize;
    for index in 0..light_count {
        let slot = slots.get(index).copied().unwrap_or(IES_NO_PROFILE_SLOT);
        let valid = slot <= accepted && slot < IES_SLOT_COUNT;
        if slot != IES_NO_PROFILE_SLOT && !valid {
            rejected += 1;
            resolved.push(IES_NO_PROFILE_SLOT);
        } else {
            resolved.push(slot);
        }
    }
    if rejected > 0 {
        eprintln!(
            "IES: {rejected} light(s) reference a profile slot outside 0..={accepted}; \
             falling back to slot 0 (no profile)"
        );
    }
    resolved
}

impl super::Renderer3D {
    /// Uploads `profiles` into the IES atlas and returns what fit.
    ///
    /// Profiles land in slots `1..=accepted`; the first
    /// `ornis_texture::IES_MAX_PROFILES` are kept and the rest are rejected
    /// with a warning. Slot 0 stays the flat-1.0 sentinel, so lights without
    /// a profile are unaffected. The next light upload may reference slots
    /// `1..=accepted`.
    ///
    /// Applied by the deferred lighting pass. The forward PBR pass
    /// (transparent surfaces) still ignores profiles; that is a follow-up.
    pub fn set_ies_profiles(
        &self,
        queue: &wgpu::Queue,
        profiles: &[IesProfile],
    ) -> IesProfileStats {
        let (image, stats) = pack_ies_atlas(profiles);
        self.ies_atlas.write(queue, &image);
        self.ies_profile_count
            .store(stats.accepted, std::sync::atomic::Ordering::Relaxed);
        *super::write_lock(&self.last_ies_stats) = stats;
        stats
    }

    /// Parses and uploads LM-63 files: broken records are rejected with a
    /// warning, the rest go through [`set_ies_profiles`](Self::set_ies_profiles).
    // qual:allow(iosp) reason: "parse-and-upload loop: each record either becomes a profile or is skipped with a warning"
    // qual:api — public render API; in-tree callers are the IES GPU tests.
    pub fn set_ies_profiles_from_lm63(
        &self,
        queue: &wgpu::Queue,
        sources: &[&[u8]],
    ) -> IesProfileStats {
        let mut profiles = Vec::new();
        let mut rejected = 0u32;
        for source in sources {
            match IesProfile::parse_lm63(source) {
                Ok(profile) => profiles.push(profile),
                Err(error) => {
                    rejected += 1;
                    eprintln!("IES: profile rejected: {error}");
                }
            }
        }
        let mut stats = self.set_ies_profiles(queue, &profiles);
        stats.rejected += rejected;
        *super::write_lock(&self.last_ies_stats) = stats;
        stats
    }

    /// Report of the last [`set_ies_profiles`](Self::set_ies_profiles) call.
    // qual:api — public render API; in-tree callers are the IES GPU tests.
    pub fn ies_profile_stats(&self) -> IesProfileStats {
        *super::read_lock(&self.last_ies_stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_profile(candela: f32) -> IesProfile {
        let header = "[TEST] flat\nTILT=NONE\n";
        let counts = "1 1000 1.0 2 2 1 2 0.1 0.1 0.0\n";
        let angles = "0 90\n0 90\n";
        let values = format!("{candela} {candela}\n{candela} {candela}\n");
        IesProfile::parse_lm63(format!("{header}{counts}{angles}{values}").as_bytes())
            .expect("flat profile")
    }

    #[test]
    fn the_first_profile_lands_in_slot_one_and_the_sentinel_stays_flat() {
        let (image, stats) = pack_ies_atlas(&[flat_profile(4.0)]);
        assert_eq!(
            stats,
            IesProfileStats {
                accepted: 1,
                rejected: 0
            }
        );
        assert_eq!(image.texel(0, 0, 0), Some(1.0));
        assert_eq!(image.texel(0, 127, 127), Some(1.0));
        assert_eq!(image.texel(1, 0, 0), Some(1.0));
        assert_eq!(
            image.texel(2, 0, 0),
            Some(1.0),
            "unused slot stays sentinel"
        );
    }

    #[test]
    fn profiles_past_the_capacity_are_rejected_not_overwritten() {
        let profiles: Vec<IesProfile> = (0..64).map(|_| flat_profile(1.0)).collect();
        let (image, stats) = pack_ies_atlas(&profiles);
        assert_eq!(stats.accepted, IES_MAX_PROFILES);
        assert_eq!(stats.rejected, 64 - IES_MAX_PROFILES);
        assert!(image.texel(IES_MAX_PROFILES, 0, 0).is_some());
        assert!(image.texel(IES_MAX_PROFILES + 1, 0, 0).is_none());
    }

    #[test]
    // qual:allow(test_quality, no_sut) reason: "the subject is the shared constant table; there is no function under test"
    fn the_shader_and_texture_atlas_layouts_agree() {
        use ornis_texture::IES_SLOT_SIZE;
        use ornis_texture::IES_SLOTS_PER_AXIS;
        assert_eq!(ornis_gpu_pbr::IES_SLOT_SIZE, IES_SLOT_SIZE);
        assert_eq!(ornis_gpu_pbr::IES_SLOTS_PER_AXIS, IES_SLOTS_PER_AXIS);
        assert_eq!(ornis_gpu_pbr::IES_HORIZONTAL_DEG, IES_HORIZONTAL_DEG);
        assert_eq!(ornis_gpu_pbr::IES_VERTICAL_DEG, IES_VERTICAL_DEG);
        assert_eq!(ornis_gpu_pbr::LIGHT_IES_SLOT_WORD, 7, "direction.w");
    }

    #[test]
    fn a_slot_past_the_uploaded_profiles_falls_back_to_zero() {
        // 0 is always fine, 1 is the only uploaded profile, 2 and 99 are not.
        assert_eq!(resolve_ies_slots(&[0, 1, 2, 99], 4, 1), vec![0, 1, 0, 0]);
        // Missing entries are no-profile.
        assert_eq!(resolve_ies_slots(&[1], 2, 1), vec![1, 0]);
        // A slot past the atlas is rejected even when the count claims it.
        assert_eq!(
            resolve_ies_slots(&[IES_SLOT_COUNT], 1, IES_MAX_PROFILES),
            vec![0]
        );
    }
}
