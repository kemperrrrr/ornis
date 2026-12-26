//! Sky and environment maps: equirectangular HDR → cube, Preetham procedural
//! sky, CPU colour sampling for later fog (#165), and the bake cache that
//! keeps a static sky from rebuilding IBL every frame.
//!
//! Default scenes never construct a [`SkyEnvironment`]; the renderer stays
//! on the black IBL placeholder and a black clear, bit-identical to master.

use ornis_core::units::{Color, UnitVec3};
use ornis_texture::EquirectHdr;

use crate::ibl::{CubeFace, EnvironmentCube, texel_direction};
use crate::sky_preetham::preetham_rgb;

/// Default cube edge used when a scene does not name one.
pub const DEFAULT_SKY_FACE: u32 = 32;
/// Sun-direction change (radians) that forces a procedural IBL rebake.
pub const SUN_REBAKE_RADIANS: f32 = 0.02;
/// Minimum frames between procedural rebakes while the sun is moving.
pub const IBL_REBAKE_BUDGET_FRAMES: u32 = 8;

/// Why a sky or environment map could not be built.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SkyError {
    /// HDR decode failed.
    #[error(transparent)]
    Hdr(#[from] ornis_texture::HdrDecodeError),
    /// Cube construction failed.
    #[error(transparent)]
    Cube(#[from] crate::ibl::CubeBuildError),
    /// Face size 0 is not a cube.
    #[error("sky cube face size must be at least 1")]
    EmptyFace,
    /// The HDRI path could not be read.
    #[error("sky HDRI file could not be read")]
    Io,
}

/// Authored sky source. [`SkySource::Off`] is the master path.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum SkySource {
    /// No skybox and no environment cube.
    #[default]
    Off,
    /// Equirectangular HDR already decoded on the CPU.
    Hdri(EquirectHdr),
    /// Preetham analytic sky driven by the directional sun.
    Procedural {
        /// Atmospheric turbidity (Preetham). Typical daylight is `2..6`.
        turbidity: f32,
        /// Linear radiance scale applied after the model.
        intensity: f32,
    },
}

/// Baked sky ready to draw and to light: the radiance cube plus the sun
/// that produced a procedural bake.
#[derive(Debug, Clone, PartialEq)]
pub struct SkyEnvironment {
    /// Authored source of this bake.
    pub source: SkySource,
    /// Radiance cube sampled by the skybox and the IBL bake.
    pub cube: EnvironmentCube,
    /// Sun direction of the last bake (procedural) or the requested sun.
    pub sun: UnitVec3,
    /// Bake generation, bumped whenever the cube is rebuilt.
    pub generation: u64,
}

impl SkyEnvironment {
    /// Builds a sky from `source`. [`SkySource::Off`] returns `None`.
    ///
    /// # Errors
    ///
    /// [`SkyError`] when the cube edge is 0 or a face cannot be filled.
    pub fn bake(
        source: SkySource,
        sun: UnitVec3,
        face_size: u32,
    ) -> Result<Option<Self>, SkyError> {
        match source {
            SkySource::Off => Ok(None),
            other => Ok(Some(bake_on(other, sun, face_size)?)),
        }
    }

    /// Linear sky radiance in `dir`. Fog (#165) reads this.
    pub fn sample(&self, dir: UnitVec3) -> Color {
        sample_sky(self, dir)
    }
}

/// CPU cache: skip a rebake when the source and sun have not moved enough.
#[derive(Debug, Clone)]
pub struct SkyCache {
    current: Option<SkyEnvironment>,
    frames_since_bake: u32,
}

impl Default for SkyCache {
    fn default() -> Self {
        Self {
            current: None,
            frames_since_bake: IBL_REBAKE_BUDGET_FRAMES,
        }
    }
}

impl SkyCache {
    /// Empty cache (sky off).
    pub fn new() -> Self {
        Self::default()
    }

    /// Last baked environment, if the sky is on.
    pub fn current(&self) -> Option<&SkyEnvironment> {
        self.current.as_ref()
    }

    /// Updates the cache for this frame. Returns `true` when the cube was
    /// rebuilt and IBL must be uploaded again.
    ///
    /// # Errors
    ///
    /// [`SkyError`] from [`SkyEnvironment::bake`].
    pub fn update(
        &mut self,
        source: SkySource,
        sun: UnitVec3,
        face_size: u32,
    ) -> Result<bool, SkyError> {
        self.frames_since_bake = self.frames_since_bake.saturating_add(1);
        if matches!(source, SkySource::Off) {
            let changed = self.current.is_some();
            self.current = None;
            return Ok(changed);
        }
        if !needs_rebake(self, &source, sun, face_size) {
            return Ok(false);
        }
        let Some(mut baked) = SkyEnvironment::bake(source, sun, face_size)? else {
            return Ok(false);
        };
        baked.generation = next_generation(self.current.as_ref());
        self.current = Some(baked);
        self.frames_since_bake = 0;
        Ok(true)
    }
}

/// Builds a [`SkySource`] from a scene [`ornis_assets::scene::SkyDesc`].
///
/// # Errors
///
/// [`SkyError`] when an HDRI path cannot be read or decoded.
pub fn source_from_desc(desc: &ornis_assets::scene::SkyDesc) -> Result<SkySource, SkyError> {
    match desc.mode.as_str() {
        "hdri" => load_hdri_source(&desc.hdri),
        "procedural" => Ok(SkySource::Procedural {
            turbidity: desc.turbidity,
            intensity: desc.intensity,
        }),
        _ => Ok(SkySource::Off),
    }
}

fn load_hdri_source(path: &str) -> Result<SkySource, SkyError> {
    let bytes = std::fs::read(path).map_err(|_| SkyError::Io)?;
    Ok(SkySource::Hdri(ornis_texture::decode_environment(&bytes)?))
}

/// Converts an equirectangular HDR into a cube of `face_size`.
///
/// Face centres look down the wgpu axes; seams share the same world
/// direction on both faces, so a continuous equirect stays continuous.
///
/// # Errors
///
/// [`SkyError::EmptyFace`] when `face_size` is 0.
pub fn cube_from_equirect(
    image: &EquirectHdr,
    face_size: u32,
) -> Result<EnvironmentCube, SkyError> {
    if face_size == 0 {
        return Err(SkyError::EmptyFace);
    }
    let faces = std::array::from_fn(|face| equirect_face(image, CubeFace::ALL[face], face_size));
    Ok(EnvironmentCube::from_faces(face_size, faces)?)
}

/// Preetham radiance in `dir` for a sun at `sun`.
pub fn procedural_radiance(dir: UnitVec3, sun: UnitVec3, turbidity: f32, intensity: f32) -> Color {
    let rgb = preetham_rgb(dir.get(), sun.get(), turbidity.max(MIN_TURBIDITY));
    Color::linear_rgb(
        rgb[0] * intensity.max(0.0),
        rgb[1] * intensity.max(0.0),
        rgb[2] * intensity.max(0.0),
    )
}

/// Fills a cube by evaluating [`procedural_radiance`] at each texel centre.
///
/// # Errors
///
/// [`SkyError::EmptyFace`] when `face_size` is 0.
pub fn cube_from_procedural(
    sun: UnitVec3,
    turbidity: f32,
    intensity: f32,
    face_size: u32,
) -> Result<EnvironmentCube, SkyError> {
    if face_size == 0 {
        return Err(SkyError::EmptyFace);
    }
    let faces = std::array::from_fn(|face| {
        procedural_face(CubeFace::ALL[face], face_size, sun, turbidity, intensity)
    });
    Ok(EnvironmentCube::from_faces(face_size, faces)?)
}

/// Direction of equirect `(u, v)` in the renderer's Y-up world.
// qual:api — inverse of [`direction_to_equirect`]; GPU gates and tools rebuild
// axis colours from this mapping.
pub fn equirect_direction(u: f32, v: f32) -> glam::Vec3 {
    let phi = (u - HALF) * TAU;
    let theta = v * PI;
    let sin_theta = theta.sin();
    glam::Vec3::new(sin_theta * phi.cos(), theta.cos(), sin_theta * phi.sin())
}

/// Equirect `(u, v)` of a world direction.
pub fn direction_to_equirect(dir: glam::Vec3) -> (f32, f32) {
    let n = dir.normalize_or_zero();
    let u = n.z.atan2(n.x) / TAU + HALF;
    let v = n.y.clamp(-1.0, 1.0).acos() / PI;
    (wrap01(u), v.clamp(0.0, 1.0))
}

fn bake_on(source: SkySource, sun: UnitVec3, face_size: u32) -> Result<SkyEnvironment, SkyError> {
    let cube = match &source {
        SkySource::Off => EnvironmentCube::solid(Color::BLACK, face_size.max(1)),
        SkySource::Hdri(image) => cube_from_equirect(image, face_size)?,
        SkySource::Procedural {
            turbidity,
            intensity,
        } => cube_from_procedural(sun, *turbidity, *intensity, face_size)?,
    };
    Ok(SkyEnvironment {
        source,
        cube,
        sun,
        generation: 1,
    })
}

fn sample_sky(sky: &SkyEnvironment, dir: UnitVec3) -> Color {
    match &sky.source {
        SkySource::Procedural {
            turbidity,
            intensity,
        } => procedural_radiance(dir, sky.sun, *turbidity, *intensity),
        _ => sky.cube.sample(dir),
    }
}

fn needs_rebake(cache: &SkyCache, source: &SkySource, sun: UnitVec3, face_size: u32) -> bool {
    let Some(current) = cache.current.as_ref() else {
        return true;
    };
    if current.source != *source || current.cube.face_size() != face_size {
        return true;
    }
    if !matches!(source, SkySource::Procedural { .. }) {
        return false;
    }
    sun_moved(current.sun, sun) && cache.frames_since_bake >= IBL_REBAKE_BUDGET_FRAMES
}

fn sun_moved(previous: UnitVec3, next: UnitVec3) -> bool {
    previous.get().dot(next.get()) < SUN_REBAKE_RADIANS.cos()
}

fn next_generation(current: Option<&SkyEnvironment>) -> u64 {
    current
        .map(|sky| sky.generation.saturating_add(1))
        .unwrap_or(1)
}

fn equirect_face(image: &EquirectHdr, face: CubeFace, size: u32) -> Vec<Color> {
    let mut texels = Vec::with_capacity((size * size) as usize);
    for y in 0..size {
        for x in 0..size {
            texels.push(equirect_texel(image, face, size, x, y));
        }
    }
    texels
}

fn equirect_texel(image: &EquirectHdr, face: CubeFace, size: u32, x: u32, y: u32) -> Color {
    let dir = texel_direction(face, size, x, y);
    let (u, v) = direction_to_equirect(dir);
    let rgb = image.sample(u, v);
    Color::linear_rgb(rgb[0], rgb[1], rgb[2])
}

fn procedural_face(
    face: CubeFace,
    size: u32,
    sun: UnitVec3,
    turbidity: f32,
    intensity: f32,
) -> Vec<Color> {
    let mut texels = Vec::with_capacity((size * size) as usize);
    for y in 0..size {
        for x in 0..size {
            let dir = texel_direction(face, size, x, y).normalize_or_zero();
            let unit = UnitVec3::new(dir).unwrap_or(UnitVec3::Y);
            texels.push(procedural_radiance(unit, sun, turbidity, intensity));
        }
    }
    texels
}

fn wrap01(u: f32) -> f32 {
    let wrapped = u - u.floor();
    if wrapped >= 1.0 { 0.0 } else { wrapped }
}

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;
const HALF: f32 = 0.5;
const MIN_TURBIDITY: f32 = 1.0;

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_texture::EquirectHdr;

    fn axis_equirect() -> EquirectHdr {
        // 64×32: +X red, −X cyan, +Y white, −Y black, +Z green, −Z blue.
        let width = 64;
        let height = 32;
        let mut rgb = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let u = (x as f32 + 0.5) / width as f32;
                let v = (y as f32 + 0.5) / height as f32;
                rgb.extend_from_slice(&axis_color(equirect_direction(u, v)));
            }
        }
        EquirectHdr::from_rgb(width, height, rgb).expect("equirect")
    }

    fn axis_color(dir: glam::Vec3) -> [f32; 3] {
        let a = dir.abs();
        if a.x >= a.y && a.x >= a.z {
            if dir.x >= 0.0 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 1.0]
            }
        } else if a.y >= a.z {
            if dir.y >= 0.0 {
                [1.0, 1.0, 1.0]
            } else {
                [0.05, 0.05, 0.05]
            }
        } else if dir.z >= 0.0 {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        }
    }

    #[test]
    fn equirect_face_centres_match_axis_colours() {
        let cube = cube_from_equirect(&axis_equirect(), 16).expect("cube");
        assert_axis(&cube, UnitVec3::X, [1.0, 0.0, 0.0]);
        assert_axis(&cube, UnitVec3::Y, [1.0, 1.0, 1.0]);
        assert_axis(&cube, UnitVec3::Z, [0.0, 1.0, 0.0]);
        let neg_x = UnitVec3::new(glam::Vec3::NEG_X).unwrap();
        let neg_z = UnitVec3::new(glam::Vec3::NEG_Z).unwrap();
        assert_axis(&cube, neg_x, [0.0, 1.0, 1.0]);
        assert_axis(&cube, neg_z, [0.0, 0.0, 1.0]);
    }

    #[test]
    fn equirect_seams_agree_across_faces() {
        let cube = cube_from_equirect(&axis_equirect(), 16).expect("cube");
        let seam = UnitVec3::new(glam::Vec3::new(1.0, 0.0, 1.0).normalize()).unwrap();
        let sample = cube.sample(seam).to_linear_rgb().as_array();
        assert!(sample[0] + sample[1] > 0.2, "{sample:?}");
    }

    #[test]
    fn procedural_zenith_horizon_and_sun_sit_in_range() {
        let sun = UnitVec3::new(glam::Vec3::new(0.0, 0.4, 1.0).normalize()).unwrap();
        let zenith = procedural_radiance(UnitVec3::Y, sun, 2.5, 1.0)
            .to_linear_rgb()
            .as_array();
        let horizon = procedural_radiance(UnitVec3::Z, sun, 2.5, 1.0)
            .to_linear_rgb()
            .as_array();
        let toward = procedural_radiance(sun, sun, 2.5, 1.0)
            .to_linear_rgb()
            .as_array();
        let away = procedural_radiance(UnitVec3::new(-sun.get()).unwrap(), sun, 2.5, 1.0)
            .to_linear_rgb()
            .as_array();
        assert!(luma(zenith) > 0.0, "zenith {zenith:?}");
        assert!(luma(horizon) > 0.0, "horizon {horizon:?}");
        assert!(luma(toward) > luma(away), "sun {toward:?} away {away:?}");
        assert!(
            zenith[2] > zenith[0] * 0.5,
            "zenith stays bluish {zenith:?}"
        );
    }

    #[test]
    fn cache_skips_a_static_hdri_and_budgets_sun_motion() {
        let mut cache = SkyCache::new();
        let image = axis_equirect();
        let sun = UnitVec3::Y;
        assert!(
            cache
                .update(SkySource::Hdri(image.clone()), sun, 8)
                .expect("bake")
        );
        assert!(
            !cache
                .update(SkySource::Hdri(image), sun, 8)
                .expect("cached")
        );
        let procedural = SkySource::Procedural {
            turbidity: 2.5,
            intensity: 1.0,
        };
        assert!(cache.update(procedural.clone(), sun, 8).expect("proc"));
        let moved = UnitVec3::new(glam::Vec3::new(0.2, 1.0, 0.0).normalize()).unwrap();
        assert!(
            !cache.update(procedural.clone(), moved, 8).expect("budget"),
            "budget holds the previous bake"
        );
        for _ in 0..IBL_REBAKE_BUDGET_FRAMES {
            let _ = cache.update(procedural.clone(), moved, 8);
        }
        assert!(cache.current().is_some());
    }

    fn assert_axis(cube: &EnvironmentCube, dir: UnitVec3, expect: [f32; 3]) {
        let got = cube.sample(dir).to_linear_rgb().as_array();
        for i in 0..3 {
            assert!(
                (got[i] - expect[i]).abs() < 0.25,
                "dir {:?} got {got:?} expect {expect:?}",
                dir.get()
            );
        }
    }

    fn luma(rgb: [f32; 3]) -> f32 {
        0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
    }
}
