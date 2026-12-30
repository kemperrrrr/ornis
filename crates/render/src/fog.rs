//! Exponential height fog and Henyey–Greenstein directional sun inscattering (#165).
//!
//! Provides the CPU reference math matching `crates/gpu-fog` (analytical ray
//! integral of `density * exp(-falloff * (y - base_height))` with stable
//! small-slope Taylor expansion, normalized Henyey–Greenstein phase function),
//! sky-horizon colour derivation from #157 (`SkyEnvironment::sample`), and
//! conversion from the scene `Fog` component (`FogDesc`) into `FogState`.

use ornis_core::units::{Clamped01, LinearRgb, UnitVec3};

use crate::frame_passes::{FogDensity, FogSettings, FogState};
use crate::sky::SkyEnvironment;

/// Clamp for `exp` arguments so extreme heights never overflow `f32`.
const MAX_EXPONENT: f32 = 80.0;
/// Threshold for `|falloff * dy|` below which `(1 - exp(-t)) / t` uses its
/// quadratic Taylor expansion `1 - t/2 + t^2/6`.
const SMALL_SLOPE_EPS: f32 = 1.0e-4;
/// Minimum ray distance below which view direction normalization is skipped.
const MIN_RAY_DIST: f32 = 1.0e-5;
/// Maximum absolute anisotropy `|g|` so the phase denominator stays positive.
pub(crate) const MAX_ANISOTROPY: f32 = 0.99;
/// Linear coefficient of `(1 - exp(-t)) / t` Taylor series.
const TAYLOR_HALF: f32 = 0.5;
/// Quadratic coefficient `1/6` of `(1 - exp(-t)) / t` Taylor series.
const TAYLOR_INV_SIX: f32 = 1.0 / 6.0;
/// `4 * pi` steradians of the unit sphere.
const FOUR_PI: f32 = 4.0 * std::f32::consts::PI;
/// RGB channel count.
const RGB_CHANNELS: usize = 3;
/// Elevation angle above the horizon used when sampling sky colour for fog.
const HORIZON_SAMPLE_Y: f32 = 0.05;

/// Analytical optical depth of exponential height fog along a ray from
/// `camera_y` to `world_y` of Euclidean length `distance`.
///
/// Integrates `density * exp(-height_falloff * (y(s) - base_height))` for
/// `s in [0, distance]`. When `height_falloff <= 0`, degrades identically to
/// classic uniform distance fog `density * distance`.
///
/// Uses the symmetric identity
/// `(exp(u0) - exp(u1)) / (u0 - u1) = exp(max(u0, u1)) * (1 - exp(-|u0 - u1|)) / |u0 - u1|`
/// so the inner exponent is always `<= 0` and switches to `1 - t/2 + t^2/6`
/// when `|u0 - u1| < 1e-4`.
/// Vertical span of one view ray used by the height-fog integral.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightFogRay {
    /// Camera elevation in meters.
    pub camera_y: f32,
    /// Elevation of the reconstructed surface or far point, in meters.
    pub world_y: f32,
    /// Euclidean distance from the camera to that point, in meters.
    pub distance: f32,
}

/// Exponential height profile: base density, vertical falloff, and reference height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightFogProfile {
    /// Base density at [`Self::base_height`].
    pub density: FogDensity,
    /// Vertical falloff in 1/m. Non-positive values mean uniform distance fog.
    pub height_falloff: f32,
    /// Reference elevation in meters where density equals [`Self::density`].
    pub base_height: f32,
}

/// Analytical optical depth of exponential height fog along `ray`.
///
/// Integrates `density * exp(-height_falloff * (y(s) - base_height))` for
/// `s in [0, distance]`. When `height_falloff <= 0`, degrades identically to
/// classic uniform distance fog `density * distance`.
///
/// Uses the symmetric identity
/// `(exp(u0) - exp(u1)) / (u0 - u1) = exp(max(u0, u1)) * (1 - exp(-|u0 - u1|)) / |u0 - u1|`
/// so the inner exponent is always `<= 0` and switches to `1 - t/2 + t^2/6`
/// when `|u0 - u1| < 1e-4`.
pub fn height_fog_optical_depth(ray: HeightFogRay, profile: HeightFogProfile) -> f32 {
    let HeightFogRay {
        camera_y,
        world_y,
        distance,
    } = ray;
    let HeightFogProfile {
        density,
        height_falloff,
        base_height,
    } = profile;
    if !distance.is_finite() || distance <= 0.0 {
        return 0.0;
    }
    let falloff = if height_falloff.is_finite() {
        height_falloff.max(0.0)
    } else {
        0.0
    };
    if falloff <= 0.0 {
        return (density.get() * distance).clamp(0.0, MAX_EXPONENT);
    }
    let base = if base_height.is_finite() {
        base_height
    } else {
        0.0
    };
    let u0 = -falloff * (camera_y - base);
    let u1 = -falloff * (world_y - base);
    let max_u = u0.max(u1);
    let diff = (u0 - u1).abs();
    let clamped_max = max_u.clamp(-MAX_EXPONENT, MAX_EXPONENT);
    let line_avg = if diff < SMALL_SLOPE_EPS {
        1.0 - TAYLOR_HALF * diff + (diff * diff) * TAYLOR_INV_SIX
    } else {
        (1.0 - (-diff).exp()) / diff
    };
    (density.get() * distance * clamped_max.exp() * line_avg).clamp(0.0, MAX_EXPONENT)
}

/// Height-fog opacity factor `1 - exp(-tau)` in `[0, 1)`.
pub fn height_fog_factor(ray: HeightFogRay, profile: HeightFogProfile) -> Clamped01 {
    let tau = height_fog_optical_depth(ray, profile);
    Clamped01::new(1.0 - (-tau).exp())
}

/// Normalized Henyey–Greenstein phase function `p(cos_theta, g)`.
///
/// Integrates to `1.0` over the unit sphere (`4 * pi` steradians).
/// `anisotropy` is clamped to `[-0.99, 0.99]`; positive values concentrate
/// scattering in the forward direction (`cos_theta -> +1`, looking toward the
/// sun).
pub fn henyey_greenstein_phase(cos_theta: f32, anisotropy: f32) -> f32 {
    let g = if anisotropy.is_finite() {
        anisotropy.clamp(-MAX_ANISOTROPY, MAX_ANISOTROPY)
    } else {
        0.0
    };
    let c = if cos_theta.is_finite() {
        cos_theta.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let g2 = g * g;
    let denom_base = 1.0 + g2 - 2.0 * g * c;
    let denom = denom_base * denom_base.sqrt();
    (1.0 - g2) / (FOUR_PI * denom)
}

/// Derives the linear base fog colour from an active sky (#157) by averaging
/// four cardinal horizon directions slightly above the horizon.
pub fn sky_horizon_color(sky: &SkyEnvironment) -> LinearRgb {
    let dirs = [
        [1.0, HORIZON_SAMPLE_Y, 0.0],
        [-1.0, HORIZON_SAMPLE_Y, 0.0],
        [0.0, HORIZON_SAMPLE_Y, 1.0],
        [0.0, HORIZON_SAMPLE_Y, -1.0],
    ];
    let mut sum = [0.0f32; RGB_CHANNELS];
    for raw in dirs {
        let dir = UnitVec3::normalize(glam::Vec3::from_array(raw)).unwrap_or(UnitVec3::X);
        let sample = sky.sample(dir).to_linear_rgb().as_array();
        sum[0] += sample[0];
        sum[1] += sample[1];
        sum[2] += sample[2];
    }
    let inv = 1.0 / dirs.len() as f32;
    LinearRgb::new([sum[0] * inv, sum[1] * inv, sum[2] * inv])
}

/// Pure CPU reference for height fog + Henyey–Greenstein directional sun
/// inscattering (linear HDR space, before ACES tonemapping).
///
/// Matches `crates/gpu-fog` for a given camera position, reconstructed world
/// position, and [`FogState`]. Returns `color` unchanged when fog is disabled.
pub fn apply_height_fog(
    color: [f32; 3],
    camera_pos: [f32; 3],
    world_pos: [f32; 3],
    fog: FogState,
) -> [f32; 3] {
    let FogState::Enabled(settings) = fog else {
        return color;
    };
    let delta = glam::Vec3::from_array(world_pos) - glam::Vec3::from_array(camera_pos);
    let dist = delta.length();
    let factor = height_fog_factor(
        HeightFogRay {
            camera_y: camera_pos[1],
            world_y: world_pos[1],
            distance: dist,
        },
        HeightFogProfile {
            density: settings.density,
            height_falloff: settings.height_falloff,
            base_height: settings.base_height,
        },
    )
    .get();
    let mut fog_color = settings.color.as_array();
    if settings.inscatter_intensity > 0.0 && dist > MIN_RAY_DIST {
        let cos_theta = (delta / dist).dot(glam::Vec3::from_array(settings.sun_direction));
        let scale = settings.inscatter_intensity
            * henyey_greenstein_phase(cos_theta, settings.inscatter_anisotropy);
        let sun_rgb = settings.sun_color.as_array();
        fog_color[0] += sun_rgb[0] * scale;
        fog_color[1] += sun_rgb[1] * scale;
        fog_color[2] += sun_rgb[2] * scale;
    }
    [
        color[0] + (fog_color[0] - color[0]) * factor,
        color[1] + (fog_color[1] - color[1]) * factor,
        color[2] + (fog_color[2] - color[2]) * factor,
    ]
}

/// Converts a scene `Fog` component plus the scene's lights into a runtime
/// [`FogState`]. Disabled or non-positive density maps to [`FogState::Disabled`].
pub fn fog_state_from_desc(
    desc: &ornis_assets::scene::FogDesc,
    lights: &[ornis_assets::scene::LightDesc],
) -> FogState {
    if !desc.enabled {
        return FogState::Disabled;
    }
    let Some(settings) = FogSettings::try_from_raw(desc.color, desc.density) else {
        return FogState::Disabled;
    };
    let (sun_dir, sun_color) = lights
        .iter()
        .find_map(|light| match light {
            ornis_assets::scene::LightDesc::Directional {
                direction,
                color,
                intensity,
                ..
            } => Some((
                direction.get().to_array(),
                LinearRgb::new([
                    color[0] * *intensity,
                    color[1] * *intensity,
                    color[2] * *intensity,
                ]),
            )),
            _ => None,
        })
        .unwrap_or(([0.0, 1.0, 0.0], LinearRgb::new([1.0, 1.0, 1.0])));
    let settings = settings
        .with_height(desc.height_falloff, desc.base_height)
        .with_inscattering(
            sun_dir,
            sun_color,
            desc.inscatter_intensity,
            desc.inscatter_anisotropy,
        )
        .with_sky_color(desc.use_sky_color);
    FogState::Enabled(settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::SkySource;

    /// High-resolution midpoint numerical quadrature of
    /// `integral_0^distance density * exp(-falloff * (y(s) - base_height)) ds`.
    fn numerical_height_optical_depth(
        ray: HeightFogRay,
        density: f32,
        falloff: f32,
        base_height: f32,
        steps: usize,
    ) -> f64 {
        let HeightFogRay {
            camera_y,
            world_y,
            distance,
        } = ray;
        let ds = f64::from(distance) / steps as f64;
        let mut acc = 0.0f64;
        for i in 0..steps {
            let t = (i as f64 + 0.5) / steps as f64;
            let y = f64::from(camera_y) + t * (f64::from(world_y) - f64::from(camera_y));
            acc += f64::from(density) * (-f64::from(falloff) * (y - f64::from(base_height))).exp();
        }
        acc * ds
    }

    #[test]
    fn analytical_height_integral_matches_numerical_quadrature() {
        let cases = [
            (2.0f32, 18.0f32, 40.0f32, 0.05f32, 0.15f32, 0.0f32),
            (25.0, 1.0, 60.0, 0.04, 0.2, 5.0),
            (4.0, 4.0001, 50.0, 0.08, 0.3, 2.0),
            (4.0, 4.0, 50.0, 0.08, 0.3, 2.0),
            (50.0, 80.0, 100.0, 0.1, 0.1, 0.0),
            (-10.0, -2.0, 15.0, 0.01, 0.25, 0.0),
            (0.0, 100.0, 200.0, 0.03, 0.05, 10.0),
        ];
        for (cam_y, world_y, dist, density_raw, falloff, base_height) in cases {
            let density = FogDensity::expect_valid(density_raw);
            let ray = HeightFogRay {
                camera_y: cam_y,
                world_y,
                distance: dist,
            };
            let analytical = f64::from(height_fog_optical_depth(
                ray,
                HeightFogProfile {
                    density,
                    height_falloff: falloff,
                    base_height,
                },
            ));
            let numerical =
                numerical_height_optical_depth(ray, density_raw, falloff, base_height, 8192);
            let rel_err = (analytical - numerical).abs() / numerical.max(1e-6);
            assert!(
                rel_err < 1e-4,
                "case ({cam_y}, {world_y}, {dist}, {density_raw}, {falloff}, {base_height}): analytical={analytical} vs numerical={numerical} (rel_err={rel_err})"
            );
        }
    }

    #[test]
    fn zero_falloff_matches_classic_distance_fog() {
        let density = FogDensity::expect_valid(0.07);
        for dist in [0.0f32, 1.0, 12.5, 80.0] {
            let h = height_fog_factor(
                HeightFogRay {
                    camera_y: 10.0,
                    world_y: -5.0,
                    distance: dist,
                },
                HeightFogProfile {
                    density,
                    height_falloff: 0.0,
                    base_height: 3.0,
                },
            )
            .get();
            let d = crate::frame_passes::fog_factor(dist, density).get();
            assert!(
                (h - d).abs() < 1e-6,
                "dist={dist}: height={h} vs classic={d}"
            );
        }
    }

    #[test]
    fn henyey_greenstein_integrates_to_unity_over_sphere() {
        let steps = 16_384usize;
        let dmu = 2.0f64 / steps as f64;
        for g in [-0.7f32, -0.3, 0.0, 0.3, 0.7, 0.9] {
            let mut sum = 0.0f64;
            for i in 0..steps {
                let mu = -1.0 + (i as f64 + 0.5) * dmu;
                sum += f64::from(henyey_greenstein_phase(mu as f32, g));
            }
            let integral = 2.0 * std::f64::consts::PI * sum * dmu;
            assert!(
                (integral - 1.0).abs() < 1e-3,
                "g={g}: spherical integral = {integral}, expected 1.0"
            );
        }
        let toward = henyey_greenstein_phase(1.0, 0.7);
        let side = henyey_greenstein_phase(0.0, 0.7);
        let away = henyey_greenstein_phase(-1.0, 0.7);
        assert!(toward > side && side > away);
    }

    #[test]
    fn sky_horizon_color_samples_procedural_sky() {
        let sun = UnitVec3::normalize(glam::Vec3::new(0.0, 0.5, 0.866)).unwrap();
        let sky = SkyEnvironment::bake(
            SkySource::Procedural {
                turbidity: 2.5,
                intensity: 1.0,
            },
            sun,
            16,
        )
        .expect("bake")
        .expect("some sky");
        let color = sky_horizon_color(&sky).as_array();
        assert!(
            color[0] > 0.0 && color[1] > 0.0 && color[2] > 0.0,
            "procedural sky horizon must be positive linear RGB, got {color:?}"
        );
    }

    #[test]
    fn fog_state_from_desc_defaults_to_disabled() {
        assert_eq!(
            fog_state_from_desc(&ornis_assets::scene::FogDesc::default(), &[]),
            FogState::Disabled
        );
        let zero_density = ornis_assets::scene::FogDesc {
            enabled: true,
            density: 0.0,
            ..Default::default()
        };
        assert_eq!(fog_state_from_desc(&zero_density, &[]), FogState::Disabled);
    }
}
