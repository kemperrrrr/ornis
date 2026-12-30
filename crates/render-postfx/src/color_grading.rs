// qual:allow(srp, file_length=710) reason: "one module: the CPU reference chain, its settings types and the LUT loader mirror the single GPU pass (half-texel sampling, domain and display-space order included)"
//! Color grading of the final HDR image (#164): tonemapper selection, a 3D
//! LUT, white balance, lift/gamma/gain, contrast, saturation and vignette.
//!
//! The CPU functions in this module are the reference the GPU HDR composite
//! mirrors (`crates/gpu-hdr-composite`): the same operation order, the same
//! constants. [`ColorGrading::grade_pixel`] is the single-pixel reference of
//! the whole enabled chain; the individual helpers ([`tonemap`], [`Lut3d`],
//! [`vignette_factor`], …) are pure and unit-tested on control values.
//!
//! With [`ColorGrading::enabled`] `false` (the default) the composite keeps
//! the master path exactly: ACES only, bit-identical frames. Enabling the
//! chain is what opts a frame into the new arithmetic.
//!
//! The LUT is sampled in **sRGB-encoded display space**: `.cube` files are
//! authored against display-referred values by convention, so the graded
//! linear color is encoded, looked up, and decoded again before the
//! surface's own sRGB encode. Sampling in log space would need to know which
//! log curve a given LUT was authored for, which the `.cube` format does not
//! carry. Contrast and saturation run in that same encoded space (their 0.5
//! pivot is display mid-grey there); the enabled chain clamps its output to
//! `[0, 1]` so grain cannot depend on the target format.
//!
//! [`tonemap`]: crate::color_grading::tonemap
//! [`vignette_factor`]: crate::color_grading::vignette_factor

use std::sync::Arc;

use bytemuck::Pod;
use bytemuck::Zeroable;
use serde::Deserialize;
use serde::Serialize;

/// Rec.709 luma weights of linear RGB.
pub const REC709_LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Neutral color temperature in Kelvin (no white-balance change).
pub const NEUTRAL_TEMPERATURE: f32 = 6500.0;

/// Default edge length of a 3D LUT (`32³`).
// qual:api — the default the renderer allocates and tests read.
pub const DEFAULT_LUT_SIZE: u32 = 32;

/// Smallest accepted LUT edge (a `2³` cube still interpolates).
const MIN_LUT_SIZE: u32 = 2;
/// Largest accepted LUT edge (guards the allocation against a bad header).
///
/// 65³ is the largest `.cube` grid seen in practice, and it keeps the host
/// vectors plus the f16 upload well under a few MiB; a 256³ cube would hold
/// 16.7 million texels (over 450 MiB across the f32 source, the f16 upload
/// and the texture).
const MAX_LUT_SIZE: u32 = 65;

/// Relative tolerance under which a LUT counts as the identity grid.
const IDENTITY_EPSILON: f32 = 1e-4;

/// Number of color channels in an RGB triple.
const CHANNELS: usize = 3;

/// Smallest gamma the shader accepts (guards the reciprocal).
const MIN_GAMMA: f32 = 0.01;

/// Smallest vignette softness (guards the smoothstep span).
const MIN_VIGNETTE_SOFTNESS: f32 = 0.01;

/// Vignette softness used when the setting is absent or non-finite.
const DEFAULT_VIGNETTE_SOFTNESS: f32 = 0.5;

/// Half of the unit range: the contrast pivot, flag threshold and midpoint.
const HALF: f32 = 0.5;

/// Smallest divisor a channel gain clamps to.
const MIN_CHANNEL: f32 = 1e-4;

/// sRGB encode: linear cutoff of the slope segment (IEC 61966-2-1).
const SRGB_LINEAR_CUTOFF: f32 = 0.003_130_8;
/// sRGB decode: encoded cutoff of the slope segment.
const SRGB_ENCODED_CUTOFF: f32 = 0.040_45;
/// sRGB slope of the linear segment.
const SRGB_SLOPE: f32 = 12.92;
/// sRGB scale of the power segment.
const SRGB_SCALE: f32 = 1.055;
/// sRGB offset of the power segment.
const SRGB_OFFSET: f32 = 0.055;
/// sRGB exponent denominator.
const SRGB_EXPONENT: f32 = 2.4;

/// Lowest white-balance temperature (Kelvin).
const MIN_TEMPERATURE: f32 = 1000.0;
/// Highest white-balance temperature (Kelvin).
const MAX_TEMPERATURE: f32 = 20_000.0;

/// Divisor turning Kelvin into the Tanner Helland fit's domain.
const KELVIN_SCALE: f32 = 100.0;
/// Lowest fit-domain temperature.
const KELVIN_FIT_MIN: f32 = 10.0;
/// Highest fit-domain temperature.
const KELVIN_FIT_MAX: f32 = 400.0;
/// Temperature above which the red term follows the power branch.
const KELVIN_RED_PIVOT: f32 = 66.0;
/// Full byte value of the fit.
const KELVIN_BYTE_MAX: f32 = 255.0;
/// Red term: power-branch scale.
const KELVIN_RED_SCALE: f32 = 329.698_73;
/// Red term: power-branch exponent.
const KELVIN_RED_EXPONENT: f32 = -0.133_204_76;
/// Temperature the red/green power branches are relative to.
const KELVIN_POWER_OFFSET: f32 = 60.0;
/// Green term: log-branch scale.
const KELVIN_GREEN_SCALE: f32 = 99.470_8;
/// Green term: log-branch offset.
const KELVIN_GREEN_OFFSET: f32 = 161.119_57;
/// Green term: power-branch scale.
const KELVIN_GREEN_SCALE_HIGH: f32 = 288.122_16;
/// Green term: power-branch exponent.
const KELVIN_GREEN_EXPONENT: f32 = -0.075_514_85;
/// Temperature below which the blue term is zero.
const KELVIN_BLUE_MIN: f32 = 19.0;
/// Blue term: log-branch scale.
const KELVIN_BLUE_SCALE: f32 = 138.517_73;
/// Blue term: log-branch offset.
const KELVIN_BLUE_OFFSET: f32 = 305.044_8;
/// Blue term: log-branch input offset.
const KELVIN_BLUE_BASE: f32 = 10.0;

/// Smallest absolute input span a LUT domain may declare before it counts as
/// degenerate.
const MIN_DOMAIN_SPAN: f32 = 1e-6;

/// Vignette radius origin (frame center).
const VIGNETTE_CENTER: f32 = 0.5;
/// Vignette radius normalization (corner radius² is `0.5`).
const VIGNETTE_RADIUS_SCALE: f32 = 2.0;

/// Grain hash: first coordinate weight.
const GRAIN_HASH_X: f32 = 12.9898;
/// Grain hash: second coordinate weight.
const GRAIN_HASH_Y: f32 = 78.233;
/// Grain hash: final scale.
const GRAIN_HASH_SCALE: f32 = 43_758.547;
/// Grain hash: midpoint of `[0, 1]` (zero grain).
const GRAIN_MIDPOINT: f32 = 0.5;

/// Smoothstep polynomial: quadratic coefficient.
const SMOOTHSTEP_QUADRATIC: f32 = 3.0;
/// Smoothstep polynomial: cubic coefficient.
const SMOOTHSTEP_CUBIC: f32 = -2.0;

/// AgX: floor before `log2` (black stays finite).
const AGX_LOG_FLOOR: f32 = 1e-10;
/// AgX: exponent of the display transform's final power.
const AGX_POWER: f32 = 2.2;
/// AgX contrast polynomial: sixth-degree coefficient.
const AGX_CONTRAST_6: f32 = 15.5;
/// AgX contrast polynomial: fifth-degree coefficient.
const AGX_CONTRAST_5: f32 = -40.14;
/// AgX contrast polynomial: fourth-degree coefficient.
const AGX_CONTRAST_4: f32 = 31.96;
/// AgX contrast polynomial: third-degree coefficient.
const AGX_CONTRAST_3: f32 = -6.868;
/// AgX contrast polynomial: quadratic coefficient.
const AGX_CONTRAST_2: f32 = 0.4298;
/// AgX contrast polynomial: linear coefficient.
const AGX_CONTRAST_1: f32 = 0.1191;
/// AgX contrast polynomial: constant term.
const AGX_CONTRAST_0: f32 = -0.00232;

/// Khronos PBR Neutral: darkest channel below which the toe is quadratic.
const KHRONOS_TOE_THRESHOLD: f32 = 0.08;
/// Khronos PBR Neutral: quadratic toe coefficient.
const KHRONOS_TOE_SCALE: f32 = 6.25;
/// Khronos PBR Neutral: constant toe offset above the threshold.
const KHRONOS_TOE_OFFSET: f32 = 0.04;

/// One channel of the linear segment of the sRGB encode.
fn srgb_encode_slope(value: f32) -> f32 {
    SRGB_SLOPE * value
}

/// One channel of the power segment of the sRGB encode.
fn srgb_encode_power(value: f32) -> f32 {
    SRGB_SCALE * value.powf(1.0 / SRGB_EXPONENT) - SRGB_OFFSET
}

/// One channel of the linear segment of the sRGB decode.
fn srgb_decode_slope(value: f32) -> f32 {
    value / SRGB_SLOPE
}

/// One channel of the power segment of the sRGB decode.
fn srgb_decode_power(value: f32) -> f32 {
    ((value + SRGB_OFFSET) / SRGB_SCALE).powf(SRGB_EXPONENT)
}

/// Exact id of [`Tonemapper::None`] in the packed uniform.
const TONEMAPPER_NONE_ID: u32 = 3;

/// Selects the tone curve applied after exposure and before the display-space
/// grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tonemapper {
    /// ACES filmic fit (Narkowicz) — the master default.
    #[default]
    Aces,
    /// AgX-style filmic curve: log2 encode, inset matrix, sigmoid, outset.
    AgX,
    /// Khronos PBR Neutral: preserves in-range colors, compresses the peak.
    KhronosNeutral,
    /// No curve: clamp to `[0, 1]`.
    None,
}

impl Tonemapper {
    /// Stable id the packed uniform carries to the shader.
    #[must_use]
    pub fn shader_id(self) -> u32 {
        match self {
            Self::Aces => 0,
            Self::AgX => 1,
            Self::KhronosNeutral => 2,
            Self::None => TONEMAPPER_NONE_ID,
        }
    }

    /// Inverse of [`shader_id`](Self::shader_id); `None` for an unknown id.
    // qual:api — inverse of the id mapping; hosts and tests round-trip it.
    #[must_use]
    pub fn from_shader_id(id: u32) -> Option<Self> {
        match id {
            0 => Some(Self::Aces),
            1 => Some(Self::AgX),
            2 => Some(Self::KhronosNeutral),
            TONEMAPPER_NONE_ID => Some(Self::None),
            _ => None,
        }
    }
}

/// White-balance knobs: the assumed scene illuminant.
///
/// `temperature` is in Kelvin ([`NEUTRAL_TEMPERATURE`] is the exact no-op);
/// `tint` is the green–magenta trim, positive toward magenta.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WhiteBalance {
    /// Assumed illuminant temperature in Kelvin.
    pub temperature: f32,
    /// Green–magenta trim in `[-1, 1]`; `0` is neutral.
    pub tint: f32,
}

impl Default for WhiteBalance {
    fn default() -> Self {
        Self {
            temperature: NEUTRAL_TEMPERATURE,
            tint: 0.0,
        }
    }
}

/// Radial corner darkening.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vignette {
    /// Darkening at the corners, `0` (off) … `1`.
    pub intensity: f32,
    /// Width of the falloff toward the corners, `0` (hard) … `1` (wide).
    pub softness: f32,
}

/// Full color-grading configuration of the HDR composite.
///
/// Every field carries its neutral value in [`Default`]; `enabled` gates the
/// whole chain, so the default frame is the master ACES path bit for bit.
/// The LUT is not serialized (`#[serde(skip)]`): hosts load a `.cube` file and
/// attach it with [`with_lut`](Self::with_lut), while the resource payload
/// stays small and clone-cheap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorGrading {
    /// Opt into the grading chain. `false` renders the master ACES path.
    pub enabled: bool,
    /// Tone curve applied before the display-space grade.
    ///
    /// Only used when [`enabled`](Self::enabled) is set: the disabled path is
    /// the master ACES expression, bit for bit.
    pub tonemapper: Tonemapper,
    /// White balance applied in linear light before the tone curve.
    pub white_balance: WhiteBalance,
    /// Contrast around display mid-grey in sRGB-encoded space (`1` is
    /// neutral).
    pub contrast: f32,
    /// Saturation around Rec.709 luma (`1` is neutral).
    pub saturation: f32,
    /// Per-channel lift added before the tone curve (`0` is neutral).
    pub lift: [f32; 3],
    /// Per-channel gamma after lift (`1` is neutral); the shader reads its
    /// reciprocal.
    pub gamma: [f32; 3],
    /// Per-channel gain multiplied before lift (`1` is neutral).
    pub gain: [f32; 3],
    /// Corner darkening (off by default).
    pub vignette: Vignette,
    /// Radial chromatic-aberration amount (off by default).
    pub chromatic_aberration: f32,
    /// Monochrome film-grain amount (off by default).
    pub film_grain: f32,
    /// Optional 3D LUT; an identity LUT is treated as absent.
    #[serde(skip)]
    pub lut: Option<Arc<Lut3d>>,
}

impl Default for ColorGrading {
    fn default() -> Self {
        Self {
            enabled: false,
            tonemapper: Tonemapper::default(),
            white_balance: WhiteBalance::default(),
            contrast: 1.0,
            saturation: 1.0,
            lift: [0.0; CHANNELS],
            gamma: [1.0; CHANNELS],
            gain: [1.0; CHANNELS],
            vignette: Vignette::default(),
            chromatic_aberration: 0.0,
            film_grain: 0.0,
            lut: None,
        }
    }
}

impl ColorGrading {
    /// Attach a LUT (builder style). `None` detaches it.
    // qual:api — builder for hosts loading a .cube file; the tests are the in-tree caller.
    #[must_use]
    pub fn with_lut(mut self, lut: Option<Arc<Lut3d>>) -> Self {
        self.lut = lut;
        self
    }

    /// Whether the shader samples the LUT: one is attached and it is not the
    /// identity grid (an identity LUT is skipped so the frame stays
    /// bit-identical to the no-LUT path).
    #[must_use]
    pub fn lut_enabled(&self) -> bool {
        self.lut.as_deref().is_some_and(|lut| !lut.is_identity())
    }

    /// Pack the settings into the uniform the shader reads.
    ///
    /// This is also the CPU reference's parameter source: [`grade_pixel`]
    /// reads the packed lanes, so the two sides cannot drift on a clamp or a
    /// derived value (white-balance gains, reciprocal gamma).
    ///
    /// [`grade_pixel`]: Self::grade_pixel
    #[must_use]
    pub fn pack(&self) -> GradeUniform {
        self.pack_with_fade(crate::screen_fade::ScreenFade::OFF)
    }

    /// Pack the settings together with a fullscreen [`ScreenFade`](crate::ScreenFade).
    ///
    /// When `fade` is [`ScreenFade::OFF`](crate::ScreenFade::OFF), the fade slot is all
    /// zeros and the shader skips the blend branch.
    #[must_use]
    pub fn pack_with_fade(&self, fade: crate::screen_fade::ScreenFade) -> GradeUniform {
        let wb = white_balance_gains(self.white_balance);
        let inv_gamma = self.gamma.map(|gamma| {
            if gamma.is_finite() {
                1.0 / gamma.max(MIN_GAMMA)
            } else {
                1.0
            }
        });
        // The shader normalizes the LUT input by the `.cube` domain and needs
        // the edge length for the half-texel correction; without a LUT the
        // neutral `[0, 1]` domain and a 1³ size keep the lanes finite.
        let (domain_min, domain_max) = self
            .lut
            .as_deref()
            .map(Lut3d::domain)
            .unwrap_or(([0.0; CHANNELS], [1.0; CHANNELS]));
        let domain_scale: [f32; CHANNELS] = std::array::from_fn(|channel| {
            let span = domain_max[channel] - domain_min[channel];
            if span.abs() > MIN_DOMAIN_SPAN {
                1.0 / span
            } else {
                0.0
            }
        });
        let lut_size = self.lut.as_deref().map_or(1, Lut3d::size) as f32;
        GradeUniform {
            flags: [
                f32::from(u8::from(self.enabled)),
                self.tonemapper.shader_id() as f32,
                f32::from(u8::from(self.lut_enabled())),
                f32::from(u8::from(
                    self.vignette.intensity > 0.0 && self.vignette.intensity.is_finite(),
                )),
            ],
            white_balance: [wb[0], wb[1], wb[2], finite_or(self.contrast, 1.0)],
            lift_saturation: [
                finite_or(self.lift[0], 0.0),
                finite_or(self.lift[1], 0.0),
                finite_or(self.lift[2], 0.0),
                finite_or(self.saturation, 1.0),
            ],
            gamma_gain: [
                inv_gamma[0],
                inv_gamma[1],
                inv_gamma[2],
                finite_or(self.gain[0], 1.0),
            ],
            gain_vignette: [
                finite_or(self.gain[1], 1.0),
                finite_or(self.gain[2], 1.0),
                finite_or(self.vignette.intensity, 0.0).clamp(0.0, 1.0),
                finite_or(self.vignette.softness, DEFAULT_VIGNETTE_SOFTNESS)
                    .clamp(MIN_VIGNETTE_SOFTNESS, 1.0),
            ],
            extras: [
                finite_or(self.film_grain, 0.0).max(0.0),
                0.0,
                finite_or(self.chromatic_aberration, 0.0).clamp(0.0, 1.0),
                0.0,
            ],
            lut_domain: [domain_min[0], domain_min[1], domain_min[2], lut_size],
            lut_range: [domain_scale[0], domain_scale[1], domain_scale[2], 0.0],
            fade: fade.to_uniform(),
        }
    }

    /// CPU reference of one graded pixel: the enabled chain, or the master
    /// ACES path when disabled.
    ///
    /// `hdr` is the linear color after the exposure multiplier (what the
    /// composite hands to the tone curve); `uv` is the full-screen coordinate
    /// in `[0, 1]`, used by the vignette and the grain. Chromatic aberration
    /// offsets the *source* samples in the shader, so it is not part of this
    /// single-color reference.
    // qual:api — CPU reference for the shader; the GPU parity test is the in-tree caller.
    #[must_use]
    pub fn grade_pixel(&self, hdr: [f32; 3], uv: [f32; 2]) -> [f32; 3] {
        if !self.enabled {
            return tonemap(Tonemapper::Aces, hdr);
        }
        let p = self.pack();
        let white_balance = [p.white_balance[0], p.white_balance[1], p.white_balance[2]];
        let contrast = p.white_balance[3];
        let lift = [
            p.lift_saturation[0],
            p.lift_saturation[1],
            p.lift_saturation[2],
        ];
        let saturation = p.lift_saturation[3];
        let inv_gamma = [p.gamma_gain[0], p.gamma_gain[1], p.gamma_gain[2]];
        let gain = [p.gamma_gain[3], p.gain_vignette[0], p.gain_vignette[1]];
        // White balance and lift/gamma/gain are linear-light, pre-curve.
        let mut color = [0.0_f32; CHANNELS];
        for (channel, value) in color.iter_mut().enumerate() {
            let lit = hdr[channel].max(0.0) * white_balance[channel];
            *value = (lit * gain[channel] + lift[channel])
                .max(0.0)
                .powf(inv_gamma[channel]);
        }
        color = tonemap(self.tonemapper, color);
        // Contrast and saturation are display-space operations, like the LUT:
        // encode first so the 0.5 pivot is display mid-grey, not linear 0.5.
        color = color.map(srgb_encode);
        for channel in &mut color {
            *channel = (*channel - HALF) * contrast + HALF;
        }
        let luma = dot3(color, REC709_LUMA);
        for channel in &mut color {
            *channel = luma + (*channel - luma) * saturation;
        }
        let encoded = color;
        if p.flags[2] > HALF
            && let Some(lut) = self.lut.as_deref()
        {
            color = lut.sample(encoded).map(srgb_decode);
        } else {
            color = encoded.map(srgb_decode);
        }
        if p.flags[3] > HALF {
            let factor = vignette_factor(
                Vignette {
                    intensity: p.gain_vignette[2],
                    softness: p.gain_vignette[3],
                },
                uv,
            );
            for channel in &mut color {
                *channel *= factor;
            }
        }
        let grain = (grain_noise(p.extras[0], p.extras[1], uv) - GRAIN_MIDPOINT) * p.extras[0];
        for channel in &mut color {
            *channel += grain;
        }
        // The enabled chain is display-referred: clamp so grain (or a LUT that
        // overshoots) cannot depend on whether the target format clamps.
        color.map(|channel| channel.clamp(0.0, 1.0))
    }
}

/// One lane of a `max` that keeps `NaN` out of the shader.
fn maxf(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// One lane of a `min`.
fn minf(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// Replaces `NaN`/infinite values with `fallback`.
fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

/// Three-lane dot product.
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// sRGB encode (linear → display-referred), the LUT input domain.
#[must_use]
pub fn srgb_encode(value: f32) -> f32 {
    if value <= SRGB_LINEAR_CUTOFF {
        srgb_encode_slope(value)
    } else {
        srgb_encode_power(value)
    }
}

/// sRGB decode (display-referred → linear), the LUT output domain.
#[must_use]
pub fn srgb_decode(value: f32) -> f32 {
    if value <= SRGB_ENCODED_CUTOFF {
        srgb_decode_slope(value)
    } else {
        srgb_decode_power(value)
    }
}

/// White-balance channel gains for [`WhiteBalance`].
///
/// The gains are the ratio between the neutral illuminant's RGB and the
/// selected one, normalized to Rec.709 unit luma so the correction changes
/// hue, not brightness. `6500 K` with zero tint is exactly `[1, 1, 1]`.
#[must_use]
pub fn white_balance_gains(white_balance: WhiteBalance) -> [f32; 3] {
    let temperature = finite_or(white_balance.temperature, NEUTRAL_TEMPERATURE)
        .clamp(MIN_TEMPERATURE, MAX_TEMPERATURE);
    let reference = kelvin_rgb(NEUTRAL_TEMPERATURE);
    let selected = kelvin_rgb(temperature);
    let mut gains = [0.0; CHANNELS];
    for (gain, (reference, selected)) in gains.iter_mut().zip(reference.iter().zip(selected.iter()))
    {
        *gain = reference / selected.max(MIN_CHANNEL);
    }
    // Green–magenta trim: positive tint pulls green down (magenta).
    let tint = finite_or(white_balance.tint, 0.0).clamp(-1.0, 1.0);
    gains[1] = (gains[1] * (1.0 - tint)).max(MIN_CHANNEL);
    // Preserve luminance so a white-balance change is not an exposure change.
    let luma = dot3(gains, REC709_LUMA).max(MIN_CHANNEL);
    gains.map(|gain| gain / luma)
}

/// Approximate RGB of a black-body illuminant at `kelvin` (Tanner Helland
/// fit), in `[0, 1]`.
fn kelvin_rgb(kelvin: f32) -> [f32; 3] {
    let t = (kelvin / KELVIN_SCALE).clamp(KELVIN_FIT_MIN, KELVIN_FIT_MAX);
    let red = if t <= KELVIN_RED_PIVOT {
        KELVIN_BYTE_MAX
    } else {
        KELVIN_RED_SCALE * (t - KELVIN_POWER_OFFSET).powf(KELVIN_RED_EXPONENT)
    };
    let green = if t <= KELVIN_RED_PIVOT {
        KELVIN_GREEN_SCALE * t.ln() - KELVIN_GREEN_OFFSET
    } else {
        KELVIN_GREEN_SCALE_HIGH * (t - KELVIN_POWER_OFFSET).powf(KELVIN_GREEN_EXPONENT)
    };
    let blue = if t >= KELVIN_RED_PIVOT {
        KELVIN_BYTE_MAX
    } else if t <= KELVIN_BLUE_MIN {
        0.0
    } else {
        KELVIN_BLUE_SCALE * (t - KELVIN_BLUE_BASE).ln() - KELVIN_BLUE_OFFSET
    };
    [red, green, blue].map(|channel| (channel / KELVIN_BYTE_MAX).clamp(0.0, 1.0))
}

/// Vignette multiplier at `uv`: `1` in the center, falling toward the corners.
///
/// `radius²` is measured from the frame center in UV space (corners at
/// `0.5`), so the falloff is elliptical on non-square targets by design: an
/// aspect-corrected circular vignette would need the target aspect in the
/// grade uniform. Monotone in the radius for every `intensity > 0`.
#[must_use]
pub fn vignette_factor(vignette: Vignette, uv: [f32; 2]) -> f32 {
    let intensity = finite_or(vignette.intensity, 0.0).clamp(0.0, 1.0);
    if intensity == 0.0 {
        return 1.0;
    }
    let softness =
        finite_or(vignette.softness, DEFAULT_VIGNETTE_SOFTNESS).clamp(MIN_VIGNETTE_SOFTNESS, 1.0);
    let dx = uv[0] - VIGNETTE_CENTER;
    let dy = uv[1] - VIGNETTE_CENTER;
    let radius2 = dx * dx + dy * dy;
    // Normalize the corner radius² (`0.5`) to one and shape the falloff.
    let normalized = (radius2 * VIGNETTE_RADIUS_SCALE).clamp(0.0, 1.0);
    1.0 - intensity * smoothstep(1.0 - softness, 1.0, normalized)
}

/// Deterministic monochrome grain in `[0, 1]` for `uv` and `seed`.
#[must_use]
pub fn grain_noise(amount: f32, seed: f32, uv: [f32; 2]) -> f32 {
    if amount <= 0.0 {
        return GRAIN_MIDPOINT;
    }
    let x = uv[0] + seed;
    let y = uv[1] + seed;
    let hashed = (x * GRAIN_HASH_X + y * GRAIN_HASH_Y).sin() * GRAIN_HASH_SCALE;
    hashed - hashed.floor()
}

/// Hermite smoothstep (the WGSL instruction's polynomial).
fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let span = high - low;
    if span <= 0.0 {
        return 0.0;
    }
    let t = ((x - low) / span).clamp(0.0, 1.0);
    t * t * (SMOOTHSTEP_QUADRATIC + SMOOTHSTEP_CUBIC * t)
}

/// Apply a tone curve to one linear RGB color.
///
/// [`Tonemapper::Aces`] is the master ACES fit unchanged; the other curves
/// clamp negative input first (they assume non-negative radiance).
#[must_use]
pub fn tonemap(tonemapper: Tonemapper, color: [f32; 3]) -> [f32; 3] {
    match tonemapper {
        Tonemapper::Aces => ornis_render_core::aces_tonemap(glam::Vec3::from(color)).to_array(),
        Tonemapper::AgX => agx(color.map(|channel| channel.max(0.0))),
        Tonemapper::KhronosNeutral => khronos_neutral(color.map(|channel| channel.max(0.0))),
        Tonemapper::None => color.map(|channel| channel.clamp(0.0, 1.0)),
    }
}

/// Lowest log2 exposure the AgX curve maps to zero.
const AGX_MIN_EV: f32 = -12.473_93;
/// Highest log2 exposure the AgX curve maps to one.
const AGX_MAX_EV: f32 = 4.026_069;

// The reference implementation (three.js) lists both AgX matrices in GLSL
// `mat3(...)` order, which is column-major. The constants below are the
// transpose of that literal list, i.e. the mathematical matrix in row-major
// order: every row sums to one so white stays white, and a neutral grey maps
// to a neutral grey.

/// AgX inset matrix row 0, column 0 (linear sRGB → AgX working space).
const AGX_INSET_00: f32 = 0.856_627_15;
/// AgX inset matrix row 0, column 1.
const AGX_INSET_01: f32 = 0.095_121_24;
/// AgX inset matrix row 0, column 2.
const AGX_INSET_02: f32 = 0.048_251_61;
/// AgX inset matrix row 1, column 0.
const AGX_INSET_10: f32 = 0.137_318_97;
/// AgX inset matrix row 1, column 1.
const AGX_INSET_11: f32 = 0.761_242;
/// AgX inset matrix row 1, column 2.
const AGX_INSET_12: f32 = 0.101_439_04;
/// AgX inset matrix row 2, column 0.
const AGX_INSET_20: f32 = 0.111_898_21;
/// AgX inset matrix row 2, column 1.
const AGX_INSET_21: f32 = 0.076_799_42;
/// AgX inset matrix row 2, column 2.
const AGX_INSET_22: f32 = 0.811_302_37;
/// AgX outset matrix row 0, column 0 (AgX working space → linear sRGB).
const AGX_OUTSET_00: f32 = 1.127_100_6;
/// AgX outset matrix row 0, column 1.
const AGX_OUTSET_01: f32 = -0.110_606_64;
/// AgX outset matrix row 0, column 2.
const AGX_OUTSET_02: f32 = -0.016_493_94;
/// AgX outset matrix row 1, column 0.
const AGX_OUTSET_10: f32 = -0.141_329_76;
/// AgX outset matrix row 1, column 1.
const AGX_OUTSET_11: f32 = 1.157_823_7;
/// AgX outset matrix row 1, column 2.
const AGX_OUTSET_12: f32 = -0.016_493_94;
/// AgX outset matrix row 2, column 0.
const AGX_OUTSET_20: f32 = -0.141_329_76;
/// AgX outset matrix row 2, column 1.
const AGX_OUTSET_21: f32 = -0.110_606_64;
/// AgX outset matrix row 2, column 2.
const AGX_OUTSET_22: f32 = 1.251_936_4;

/// AgX-style filmic curve: log2 encode, inset matrix, sigmoid, outset.
fn agx(color: [f32; 3]) -> [f32; 3] {
    let inset_matrix = [
        [AGX_INSET_00, AGX_INSET_01, AGX_INSET_02],
        [AGX_INSET_10, AGX_INSET_11, AGX_INSET_12],
        [AGX_INSET_20, AGX_INSET_21, AGX_INSET_22],
    ];
    let outset_matrix = [
        [AGX_OUTSET_00, AGX_OUTSET_01, AGX_OUTSET_02],
        [AGX_OUTSET_10, AGX_OUTSET_11, AGX_OUTSET_12],
        [AGX_OUTSET_20, AGX_OUTSET_21, AGX_OUTSET_22],
    ];
    let inset = mat3_mul(inset_matrix, color);
    let log = inset.map(|channel| channel.max(AGX_LOG_FLOOR).log2());
    let normalized =
        log.map(|value| ((value - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV)).clamp(0.0, 1.0));
    let contrasted = normalized.map(|x| {
        let x2 = x * x;
        let x4 = x2 * x2;
        (AGX_CONTRAST_6 * x4 * x2
            + AGX_CONTRAST_5 * x4 * x
            + AGX_CONTRAST_4 * x4
            + AGX_CONTRAST_3 * x2 * x
            + AGX_CONTRAST_2 * x2
            + AGX_CONTRAST_1 * x
            + AGX_CONTRAST_0)
            .clamp(0.0, 1.0)
    });
    let powered = contrasted.map(|x| x.powf(AGX_POWER));
    mat3_mul(outset_matrix, powered).map(|channel| channel.max(0.0))
}

/// Khronos PBR Neutral tone curve.
fn khronos_neutral(color: [f32; 3]) -> [f32; 3] {
    /// Peak below which the curve is the identity.
    const START_COMPRESSION: f32 = 0.8 - 0.04;
    /// How much the compressed peak desaturates.
    const DESATURATION: f32 = 0.15;
    let min = minf(color[0], minf(color[1], color[2]));
    let offset = if min < KHRONOS_TOE_THRESHOLD {
        min - KHRONOS_TOE_SCALE * min * min
    } else {
        KHRONOS_TOE_OFFSET
    };
    let shifted = color.map(|channel| channel - offset);
    let peak = maxf(shifted[0], maxf(shifted[1], shifted[2]));
    if peak < START_COMPRESSION {
        return shifted;
    }
    let distance = 1.0 - START_COMPRESSION;
    let new_peak = 1.0 - distance * distance / (peak + distance - START_COMPRESSION);
    let scale = new_peak / peak;
    let compressed = shifted.map(|channel| channel * scale);
    let blend = 1.0 - 1.0 / (DESATURATION * (peak - new_peak) + 1.0);
    compressed.map(|channel| channel + (new_peak - channel) * blend)
}

/// Row-major 3×3 matrix times a column vector.
fn mat3_mul(matrix: [[f32; 3]; 3], vector: [f32; 3]) -> [f32; 3] {
    [
        dot3(matrix[0], vector),
        dot3(matrix[1], vector),
        dot3(matrix[2], vector),
    ]
}

/// One `32³` 3D LUT: RGB triples indexed red-fastest, as `.cube` stores them.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut3d {
    size: u32,
    domain_min: [f32; 3],
    domain_max: [f32; 3],
    texels: Vec<[f32; 3]>,
}

impl Lut3d {
    /// The identity LUT of `size³` grid points (`texel(r, g, b) = (r, g, b) /
    /// (size - 1)`), the neutral baseline.
    #[must_use]
    pub fn identity(size: u32) -> Self {
        let size = size.clamp(MIN_LUT_SIZE, MAX_LUT_SIZE);
        let last = (size - 1) as f32;
        let mut texels = Vec::with_capacity((size * size * size) as usize);
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    texels.push([r as f32 / last, g as f32 / last, b as f32 / last]);
                }
            }
        }
        Self {
            size,
            domain_min: [0.0; CHANNELS],
            domain_max: [1.0; CHANNELS],
            texels,
        }
    }

    /// Parse a `.cube` 3D LUT.
    ///
    /// Accepts `TITLE`, `LUT_3D_SIZE`, `DOMAIN_MIN`/`DOMAIN_MAX` and one
    /// `r g b` triple per grid point (red fastest). `1D` LUTs are rejected.
    ///
    /// # Errors
    ///
    /// Returns [`LutError`] when the header is missing or malformed, the
    /// size is out of range, or the entry count does not match `size³`.
    // qual:api — file loader entry point; hosts call it when reading a .cube.
    pub fn from_cube(text: &str) -> Result<Self, LutError> {
        let mut size = None;
        let mut domain_min = [0.0_f32; CHANNELS];
        let mut domain_max = [1.0_f32; CHANNELS];
        let mut texels = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut words = line.split_whitespace();
            let first = words.next().unwrap_or("");
            match first {
                "TITLE" => {}
                "LUT_3D_SIZE" => {
                    let value: u32 = words
                        .next()
                        .and_then(|word| word.parse().ok())
                        .ok_or(LutError::MalformedHeader { line: index + 1 })?;
                    if !(MIN_LUT_SIZE..=MAX_LUT_SIZE).contains(&value) {
                        return Err(LutError::SizeOutOfRange { size: value });
                    }
                    size = Some(value);
                }
                "LUT_1D_SIZE" => return Err(LutError::OneDimensional),
                "DOMAIN_MIN" => domain_min = parse_triple(&mut words, index)?,
                "DOMAIN_MAX" => domain_max = parse_triple(&mut words, index)?,
                _ => {
                    // The size is validated before any texel is read, and a
                    // file with more entries than `size³` stops here instead
                    // of growing without bound.
                    let declared = size.ok_or(LutError::MissingSize)?;
                    if texels.len() >= entry_count(declared) {
                        return Err(entry_count_error(declared, texels.len() + 1));
                    }
                    let mut triple = [0.0_f32; CHANNELS];
                    triple[0] = first
                        .parse()
                        .map_err(|_| LutError::MalformedEntry { line: index + 1 })?;
                    for channel in &mut triple[1..] {
                        *channel = words
                            .next()
                            .and_then(|word| word.parse().ok())
                            .ok_or(LutError::MalformedEntry { line: index + 1 })?;
                    }
                    texels.push(triple);
                }
            }
        }
        let size = size.ok_or(LutError::MissingSize)?;
        if texels.len() != entry_count(size) {
            return Err(entry_count_error(size, texels.len()));
        }
        Ok(Self {
            size,
            domain_min,
            domain_max,
            texels,
        })
    }

    /// Edge length `N` of the `N³` cube.
    #[must_use]
    pub fn size(&self) -> u32 {
        self.size
    }

    /// Input range the LUT expects on each axis.
    #[must_use]
    pub fn domain(&self) -> ([f32; 3], [f32; 3]) {
        (self.domain_min, self.domain_max)
    }

    /// Grid texel `(r, g, b)`; coordinates saturate to the cube.
    #[must_use]
    pub fn texel(&self, r: u32, g: u32, b: u32) -> [f32; 3] {
        let last = self.size - 1;
        let index = r.min(last) + g.min(last) * self.size + b.min(last) * self.size * self.size;
        self.texels[index as usize]
    }

    /// Raw texel triples, red fastest.
    #[must_use]
    pub fn texels(&self) -> &[[f32; 3]] {
        &self.texels
    }

    /// Whether every texel sits on the identity grid (within a small
    /// relative tolerance); such a LUT is skipped by the composite.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        if self.domain_min != [0.0; CHANNELS] || self.domain_max != [1.0; CHANNELS] {
            return false;
        }
        let last = (self.size - 1) as f32;
        (0..self.size).all(|b| {
            (0..self.size).all(|g| {
                (0..self.size).all(|r| {
                    let expected = [r as f32 / last, g as f32 / last, b as f32 / last];
                    let texel = self.texel(r, g, b);
                    (0..CHANNELS).all(|channel| {
                        (texel[channel] - expected[channel]).abs() <= IDENTITY_EPSILON
                    })
                })
            })
        })
    }

    /// Trilinear sample in node space: the `.cube` nodes sit at `i / (N - 1)`,
    /// so the address of `input` is `input * (N - 1)` after domain
    /// normalization, clamped to the cube (edge texels replicate).
    ///
    /// The shader reads the same volume through a `texture_3d`, whose texel
    /// centers sit at `(i + 0.5) / N`; it converts this node address to
    /// `(address + 0.5) / N` before the fetch, so both sides agree on the
    /// value at every node.
    #[must_use]
    pub fn sample(&self, input: [f32; 3]) -> [f32; 3] {
        let last = (self.size - 1) as f32;
        let mut coordinate = [0.0_f32; CHANNELS];
        for (channel, coordinate) in coordinate.iter_mut().enumerate() {
            let span = self.domain_max[channel] - self.domain_min[channel];
            let normalized = if span.abs() > MIN_DOMAIN_SPAN {
                (input[channel] - self.domain_min[channel]) / span
            } else {
                0.0
            };
            *coordinate = (normalized * last).clamp(0.0, last);
        }
        let base = coordinate.map(|value| value.floor());
        let fraction = [
            coordinate[0] - base[0],
            coordinate[1] - base[1],
            coordinate[2] - base[2],
        ];
        let low = base.map(|value| value as u32);
        let high = low.map(|value| (value + 1).min(self.size - 1));
        let mut out = [0.0_f32; CHANNELS];
        for (channel, out_channel) in out.iter_mut().enumerate() {
            let c000 = self.texel(low[0], low[1], low[2])[channel];
            let c100 = self.texel(high[0], low[1], low[2])[channel];
            let c010 = self.texel(low[0], high[1], low[2])[channel];
            let c110 = self.texel(high[0], high[1], low[2])[channel];
            let c001 = self.texel(low[0], low[1], high[2])[channel];
            let c101 = self.texel(high[0], low[1], high[2])[channel];
            let c011 = self.texel(low[0], high[1], high[2])[channel];
            let c111 = self.texel(high[0], high[1], high[2])[channel];
            let x00 = c000 + (c100 - c000) * fraction[0];
            let x10 = c010 + (c110 - c010) * fraction[0];
            let x01 = c001 + (c101 - c001) * fraction[0];
            let x11 = c011 + (c111 - c011) * fraction[0];
            let y0 = x00 + (x10 - x00) * fraction[1];
            let y1 = x01 + (x11 - x01) * fraction[1];
            *out_channel = y0 + (y1 - y0) * fraction[2];
        }
        out
    }
}

/// Number of grid points an `N³` cube holds.
fn entry_count(size: u32) -> usize {
    (size as usize) * (size as usize) * (size as usize)
}

/// [`LutError::EntryCount`] for a cube of `size` that carried `found`
/// entries; the streaming bound and the final check share it so they cannot
/// disagree on the count.
fn entry_count_error(size: u32, found: usize) -> LutError {
    LutError::EntryCount {
        size,
        expected: entry_count(size),
        found,
    }
}

/// Parse three finite floats for a `DOMAIN_MIN`/`DOMAIN_MAX` line.
///
/// A non-finite domain would poison the packed uniform, so it is rejected
/// like a malformed header.
fn parse_triple<'a>(
    words: &mut impl Iterator<Item = &'a str>,
    index: usize,
) -> Result<[f32; 3], LutError> {
    let mut triple = [0.0_f32; CHANNELS];
    for channel in &mut triple {
        let value: f32 = words
            .next()
            .and_then(|word| word.parse().ok())
            .ok_or(LutError::MalformedHeader { line: index + 1 })?;
        if !value.is_finite() {
            return Err(LutError::MalformedHeader { line: index + 1 });
        }
        *channel = value;
    }
    Ok(triple)
}

/// Why a `.cube` LUT could not be loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LutError {
    /// A header line was not understood.
    #[error("malformed LUT header on line {line}")]
    MalformedHeader {
        /// One-based line number.
        line: usize,
    },
    /// A texel line was not three floats.
    #[error("malformed LUT entry on line {line}")]
    MalformedEntry {
        /// One-based line number.
        line: usize,
    },
    /// The file carries no `LUT_3D_SIZE`.
    #[error("LUT has no LUT_3D_SIZE header")]
    MissingSize,
    /// The declared edge is outside `[2, 65]`.
    #[error("LUT size {size} is outside [2, 65]")]
    SizeOutOfRange {
        /// Declared edge length.
        size: u32,
    },
    /// The entry count does not match `size³`.
    #[error("LUT of size {size} needs {expected} entries, found {found}")]
    EntryCount {
        /// Declared edge length.
        size: u32,
        /// `size³`.
        expected: usize,
        /// Entries actually parsed.
        found: usize,
    },
    /// `LUT_1D_SIZE` files are not supported.
    #[error("1D LUTs are not supported; a 3D .cube is required")]
    OneDimensional,
}

/// Uniform block of the color-grade chain, mirroring the shader's
/// `GradeParams` field for field.
///
/// Every field is one `vec4` slot, so the std140 layout is a plain `[f32; 4]`
/// sequence and the shader reads lanes by `(field, lane)`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable, ornis_macros::WgslStruct)]
#[wgsl(name = "GradeParams")]
pub struct GradeUniform {
    /// `[enabled, tonemapper id, LUT enabled, vignette enabled]`.
    pub flags: [f32; 4],
    /// `[white-balance r, g, b, contrast]`.
    pub white_balance: [f32; 4],
    /// `[lift r, g, b, saturation]`.
    pub lift_saturation: [f32; 4],
    /// `[1/gamma r, g, b, gain r]`.
    pub gamma_gain: [f32; 4],
    /// `[gain g, b, vignette intensity, vignette softness]`.
    pub gain_vignette: [f32; 4],
    /// `[grain amount, grain seed, chromatic aberration, reserved]`.
    pub extras: [f32; 4],
    /// `[LUT domain min r, g, b, LUT edge length]`.
    pub lut_domain: [f32; 4],
    /// `[LUT domain scale r, g, b, reserved]` (reciprocal of `max - min`).
    pub lut_range: [f32; 4],
    /// `[fade linear r, g, b, alpha]` (zero alpha skips the fade branch).
    pub fade: [f32; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    fn assert_close(actual: [f32; 3], expected: [f32; 3], tolerance: f32) {
        for channel in 0..3 {
            assert!(
                close(actual[channel], expected[channel], tolerance),
                "channel {channel}: {} vs {}",
                actual[channel],
                expected[channel]
            );
        }
    }

    #[test]
    fn aces_matches_the_master_fit() {
        for value in [0.0, 0.18, 0.5, 1.0, 4.0] {
            let expected = ornis_render_core::aces_tonemap(glam::Vec3::splat(value));
            let actual = tonemap(Tonemapper::Aces, [value; 3]);
            assert_eq!(actual[0].to_bits(), expected.x.to_bits());
        }
    }

    #[test]
    fn none_clamps_to_the_unit_range() {
        assert_eq!(tonemap(Tonemapper::None, [-1.0, 0.5, 2.0]), [0.0, 0.5, 1.0]);
    }

    #[test]
    fn every_tonemapper_is_monotone_and_maps_black_to_black() {
        for tonemapper in [
            Tonemapper::Aces,
            Tonemapper::AgX,
            Tonemapper::KhronosNeutral,
            Tonemapper::None,
        ] {
            let black = tonemap(tonemapper, [0.0; CHANNELS]);
            assert!(
                black.iter().all(|channel| channel.abs() < 1e-3),
                "{tonemapper:?} black {black:?}"
            );
            let mut previous = -1.0;
            for step in 0..=64 {
                let value = step as f32 / 32.0;
                let mapped = tonemap(tonemapper, [value; 3])[1];
                assert!(
                    mapped >= previous - 1e-4,
                    "{tonemapper:?} must be monotone at {value}: {mapped} < {previous}"
                );
                previous = mapped;
            }
        }
    }

    #[test]
    fn tonemappers_compress_above_one() {
        for tonemapper in [
            Tonemapper::Aces,
            Tonemapper::AgX,
            Tonemapper::KhronosNeutral,
        ] {
            let bright = tonemap(tonemapper, [16.0; 3])[1];
            assert!(
                bright <= 1.1,
                "{tonemapper:?} must compress 16.0, got {bright}"
            );
            assert!(bright > 0.5, "{tonemapper:?} must not crush 16.0 to black");
        }
    }

    /// Every curve keeps a neutral grey neutral: the channels of `[g; 3]`
    /// stay within 1e-3 over the HDR ramp. This is the check a transposed AgX
    /// matrix fails (grey picks up a blue tint).
    #[test]
    fn every_tonemapper_preserves_neutral_grey() {
        for tonemapper in [
            Tonemapper::Aces,
            Tonemapper::AgX,
            Tonemapper::KhronosNeutral,
            Tonemapper::None,
        ] {
            for step in 1..=1600 {
                let value = step as f32 * 0.01;
                let mapped = tonemap(tonemapper, [value; 3]);
                assert!(
                    close(mapped[0], mapped[1], 1e-3) && close(mapped[1], mapped[2], 1e-3),
                    "{tonemapper:?} tints neutral {value}: {mapped:?}"
                );
            }
        }
    }

    #[test]
    fn khronos_neutral_leaves_in_range_colors_alone() {
        // No toe offset (min >= 0.08) and below the compression knee: the
        // curve is exactly the 0.04 shift of the reference implementation.
        let color = [0.2, 0.4, 0.2];
        let expected = [0.16, 0.36, 0.16];
        assert_close(tonemap(Tonemapper::KhronosNeutral, color), expected, 1e-6);
    }

    #[test]
    fn srgb_roundtrips() {
        for value in [0.0, 0.01, 0.18, 0.5, 1.0] {
            assert!(close(srgb_decode(srgb_encode(value)), value, 1e-5));
        }
        assert_eq!(srgb_encode(0.0), 0.0);
        assert!(close(srgb_encode(1.0), 1.0, 1e-6));
    }

    #[test]
    fn white_balance_is_neutral_at_6500k() {
        let gains = white_balance_gains(WhiteBalance::default());
        assert_close(gains, [1.0; CHANNELS], 1e-5);
    }

    #[test]
    fn warmer_assumed_light_adds_blue() {
        let warm = white_balance_gains(WhiteBalance {
            temperature: 3200.0,
            tint: 0.0,
        });
        let cool = white_balance_gains(WhiteBalance {
            temperature: 9000.0,
            tint: 0.0,
        });
        assert!(
            warm[2] > cool[2],
            "warm light needs more blue: {warm:?} {cool:?}"
        );
        assert!(
            cool[0] > warm[0],
            "cool light needs more red: {warm:?} {cool:?}"
        );
    }

    #[test]
    fn vignette_darkens_corners_monotonically() {
        let vignette = Vignette {
            intensity: 1.0,
            softness: 0.5,
        };
        assert_eq!(vignette_factor(vignette, [0.5, 0.5]), 1.0);
        let mut previous = 1.0;
        for step in 0..=10 {
            let offset = step as f32 / 20.0;
            let factor = vignette_factor(vignette, [0.5 + offset, 0.5 + offset]);
            assert!(factor <= previous + 1e-6, "must darken outward");
            previous = factor;
        }
        assert!(previous < 0.1, "corner must be dark, got {previous}");
        assert_eq!(
            vignette_factor(Vignette::default(), [0.0, 0.0]),
            1.0,
            "zero intensity is the exact no-op"
        );
    }

    #[test]
    fn grain_is_deterministic_and_bounded() {
        let a = grain_noise(0.1, 3.0, [0.2, 0.7]);
        assert_eq!(a, grain_noise(0.1, 3.0, [0.2, 0.7]));
        assert_ne!(a, grain_noise(0.1, 3.0, [0.3, 0.7]));
        for step in 0..100 {
            let value = grain_noise(0.1, 1.0, [step as f32 / 100.0, 0.5]);
            assert!((0.0..=1.0).contains(&value));
        }
        assert_eq!(grain_noise(0.0, 1.0, [0.2, 0.3]), 0.5, "off is neutral");
    }

    #[test]
    fn identity_lut_is_detected_and_sampled_as_identity() {
        let lut = Lut3d::identity(DEFAULT_LUT_SIZE);
        assert!(lut.is_identity());
        // The node-space address puts every node on its texel: sampling the
        // identity grid is the identity at the nodes and between them.
        for value in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
            let sampled = lut.sample([value; 3]);
            assert_close(sampled, [value; 3], 1e-5);
        }
        let grading = ColorGrading {
            enabled: true,
            lut: Some(Arc::new(lut)),
            ..ColorGrading::default()
        };
        assert!(
            !grading.lut_enabled(),
            "identity LUT is still skipped as an optimization"
        );
    }

    /// A `.cube` domain other than `[0, 1]` normalizes the input on the CPU
    /// reference (the GPU reads the same domain from the packed uniform).
    #[test]
    fn lut_domain_normalizes_the_input() {
        let text = "\
LUT_3D_SIZE 2
DOMAIN_MIN 0 0 0
DOMAIN_MAX 2 2 2
0 0 0
0.5 0 0
0 0.5 0
0.5 0.5 0
0 0 0.5
0.5 0 0.5
0 0.5 0.5
0.5 0.5 0.5
";
        let lut = Lut3d::from_cube(text).expect("domain LUT");
        assert_eq!(lut.domain(), ([0.0; 3], [2.0; 3]));
        assert_close(lut.sample([0.0; 3]), [0.0; 3], 1e-6);
        assert_close(lut.sample([1.0; 3]), [0.25; 3], 1e-6);
        assert_close(lut.sample([2.0; 3]), [0.5; 3], 1e-6);
    }

    #[test]
    fn cube_parsing_reads_a_2x2x2_lut() {
        let text = "\
# a tiny LUT
TITLE \"test\"
LUT_3D_SIZE 2
0 0 0
1 0 0
0 1 0
1 1 0
0 0 1
1 0 1
0 1 1
1 1 1
";
        let lut = Lut3d::from_cube(text).expect("parse");
        assert_eq!(lut.size(), 2);
        assert_eq!(lut.texel(0, 0, 0), [0.0, 0.0, 0.0]);
        assert_eq!(lut.texel(1, 0, 0), [1.0, 0.0, 0.0]);
        assert_eq!(lut.texel(0, 1, 0), [0.0, 1.0, 0.0]);
        assert_eq!(lut.texel(0, 0, 1), [0.0, 0.0, 1.0]);
        assert_eq!(lut.texel(1, 1, 1), [1.0, 1.0, 1.0]);
        assert!(lut.is_identity());
        // A corner coordinate clamps to the edge texel.
        assert_eq!(lut.sample([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
        assert_eq!(lut.sample([1.0, 1.0, 1.0]), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn cube_parsing_rejects_bad_input() {
        assert_eq!(Lut3d::from_cube("0 0 0\n"), Err(LutError::MissingSize));
        assert_eq!(
            Lut3d::from_cube("LUT_3D_SIZE 2\n0 0 0\n"),
            Err(LutError::EntryCount {
                size: 2,
                expected: 8,
                found: 1
            })
        );
        assert_eq!(
            Lut3d::from_cube("LUT_1D_SIZE 4\n"),
            Err(LutError::OneDimensional)
        );
        assert!(matches!(
            Lut3d::from_cube("LUT_3D_SIZE 2\n0 0\n0 0 0\n"),
            Err(LutError::MalformedEntry { .. })
        ));
        assert!(matches!(
            Lut3d::from_cube("LUT_3D_SIZE 1\n"),
            Err(LutError::SizeOutOfRange { .. })
        ));
        assert!(matches!(
            Lut3d::from_cube("LUT_3D_SIZE 2\nDOMAIN_MAX 1 1 inf\n"),
            Err(LutError::MalformedHeader { .. })
        ));
    }

    #[test]
    fn disabled_grading_is_the_master_aces_path() {
        let grading = ColorGrading::default();
        for value in [0.0, 0.18, 0.5, 1.0] {
            let expected = ornis_render_core::aces_tonemap(glam::Vec3::splat(value)).to_array();
            assert_eq!(grading.grade_pixel([value; 3], [0.5, 0.5]), expected);
        }
    }

    #[test]
    fn enabled_neutral_grading_stays_close_to_aces() {
        let grading = ColorGrading {
            enabled: true,
            ..ColorGrading::default()
        };
        for value in [0.05, 0.18, 0.5, 1.0] {
            let reference = tonemap(Tonemapper::Aces, [value; 3]);
            assert_close(grading.grade_pixel([value; 3], [0.5, 0.5]), reference, 1e-3);
        }
    }

    #[test]
    fn contrast_and_saturation_are_neutral_at_one() {
        let grading = ColorGrading {
            enabled: true,
            ..ColorGrading::default()
        };
        let color = [0.3, 0.6, 0.1];
        let reference = tonemap(Tonemapper::Aces, color);
        assert_close(grading.grade_pixel(color, [0.5, 0.5]), reference, 1e-3);
    }

    /// The enabled chain is display-referred: a strong contrast, grain or LUT
    /// overshoot still lands in `[0, 1]`, independent of the target format.
    #[test]
    fn enabled_chain_clamps_to_the_display_range() {
        let grading = ColorGrading {
            enabled: true,
            contrast: 3.0,
            film_grain: 2.0,
            ..ColorGrading::default()
        };
        for value in [0.0, 0.05, 0.5, 1.0, 16.0] {
            let pixel = grading.grade_pixel([value; 3], [0.3, 0.7]);
            assert!(
                pixel.iter().all(|channel| (0.0..=1.0).contains(channel)),
                "out of range at {value}: {pixel:?}"
            );
        }
    }

    #[test]
    fn zero_saturation_yields_gray() {
        let grading = ColorGrading {
            enabled: true,
            saturation: 0.0,
            ..ColorGrading::default()
        };
        let pixel = grading.grade_pixel([0.8, 0.2, 0.1], [0.5, 0.5]);
        assert!(close(pixel[0], pixel[1], 1e-5));
        assert!(close(pixel[1], pixel[2], 1e-5));
    }

    #[test]
    fn pack_layout_is_nine_vec4_slots() {
        assert_eq!(std::mem::size_of::<GradeUniform>(), 144);
        assert_eq!(std::mem::offset_of!(GradeUniform, flags), 0);
        assert_eq!(std::mem::offset_of!(GradeUniform, white_balance), 16);
        assert_eq!(std::mem::offset_of!(GradeUniform, lift_saturation), 32);
        assert_eq!(std::mem::offset_of!(GradeUniform, gamma_gain), 48);
        assert_eq!(std::mem::offset_of!(GradeUniform, gain_vignette), 64);
        assert_eq!(std::mem::offset_of!(GradeUniform, extras), 80);
        assert_eq!(std::mem::offset_of!(GradeUniform, lut_domain), 96);
        assert_eq!(std::mem::offset_of!(GradeUniform, lut_range), 112);
        assert_eq!(std::mem::offset_of!(GradeUniform, fade), 128);
        let packed = ColorGrading::default().pack();
        assert_eq!(
            packed.fade,
            [0.0, 0.0, 0.0, 0.0],
            "default fade is disabled"
        );
        assert_eq!(packed.flags[0], 0.0, "default grading is disabled");
        assert_eq!(packed.white_balance[3], 1.0, "neutral contrast");
        assert_eq!(packed.lut_domain, [0.0, 0.0, 0.0, 1.0], "no LUT");
        assert_eq!(packed.lut_range, [1.0, 1.0, 1.0, 0.0], "unit domain");
    }

    /// The packed LUT domain is the `.cube` domain and its reciprocal span,
    /// plus the edge length the shader needs for the half-texel correction.
    #[test]
    fn pack_carries_the_lut_domain_and_size() {
        let text = "\
LUT_3D_SIZE 2
DOMAIN_MIN -1 -1 -1
DOMAIN_MAX 1 1 3
0 0 0
1 0 0
0 1 0
1 1 0
0 0 1
1 0 1
0 1 1
1 1 1
";
        let lut = Lut3d::from_cube(text).expect("domain LUT");
        let packed = ColorGrading {
            lut: Some(Arc::new(lut)),
            ..ColorGrading::default()
        }
        .pack();
        assert_eq!(packed.lut_domain, [-1.0, -1.0, -1.0, 2.0]);
        assert_eq!(packed.lut_range, [0.5, 0.5, 0.25, 0.0]);
    }

    /// The declared size is validated before any texel is read, and a file
    /// with more entries than `size³` stops at the first excess line.
    #[test]
    fn lut_size_is_capped_before_reading_entries() {
        assert_eq!(
            Lut3d::from_cube("LUT_3D_SIZE 66\n"),
            Err(LutError::SizeOutOfRange { size: 66 })
        );
        let mut text = String::from("LUT_3D_SIZE 2\n");
        for _ in 0..9 {
            text.push_str("0 0 0\n");
        }
        assert_eq!(
            Lut3d::from_cube(&text),
            Err(LutError::EntryCount {
                size: 2,
                expected: 8,
                found: 9
            })
        );
    }

    #[test]
    fn pack_sanitizes_non_finite_values() {
        let grading = ColorGrading {
            enabled: true,
            contrast: f32::NAN,
            saturation: f32::INFINITY,
            gamma: [0.0, f32::NAN, 1.0],
            ..ColorGrading::default()
        };
        let packed = grading.pack();
        assert_eq!(packed.white_balance[3], 1.0);
        assert_eq!(packed.lift_saturation[3], 1.0);
        assert_eq!(packed.gamma_gain[0], 100.0, "gamma 0 clamps to 0.01");
        assert_eq!(packed.gamma_gain[1], 1.0);
    }

    #[test]
    fn shader_ids_roundtrip() {
        for tonemapper in [
            Tonemapper::Aces,
            Tonemapper::AgX,
            Tonemapper::KhronosNeutral,
            Tonemapper::None,
        ] {
            assert_eq!(
                Tonemapper::from_shader_id(tonemapper.shader_id()),
                Some(tonemapper)
            );
        }
        assert_eq!(Tonemapper::from_shader_id(7), None);
    }
}
