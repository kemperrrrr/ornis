//! Thin `Renderer3D` upload wrapper over `ornis_render_shadows::ies`.

use ornis_assets::ies::IesProfile;

pub use ornis_render_shadows::ies::*;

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
