//! One punctual light: where its record lives, its direction and its radiance.
//!
//! The fragment's cell names `count` clustered lights; those come after the
//! `light_count` uniform lights, so the index list turns a loop counter into a
//! record offset and the shading body is the same for both families. Radiance
//! is where the three shadow selectors live: cascaded, spot/atlas and cube.

use ornis_gpu_openpbr::layers::normalize3;
use ornis_gpu_openpbr::math::add3;
use ornis_gpu_openpbr::math::disk_closest;
use ornis_gpu_openpbr::math::rectangle_closest_offset;
use ornis_gpu_openpbr::math::rectangle_radius;
use ornis_gpu_openpbr::math::scale3;
use ornis_gpu_openpbr::math::sub3;
use ornis_gpu_openpbr::math::v3;
use ornis_gpu_shader::ComparisonSampler;
use ornis_gpu_shader::DepthCubeArray;
use ornis_gpu_shader::DepthTexture2dArray;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::length3;
use ornis_gpu_shader::mix;
use ornis_gpu_shader::smoothstep;

use crate::layout::GROUP;
use crate::layout::LANE_W;
use crate::layout::LANE_Y;
use crate::layout::LANE_Z;
use crate::layout::LIGHT_COLOR_WORD;
use crate::layout::LIGHT_DIRECTION_WORD;
use crate::layout::LIGHT_INTENSITY_WORD;
use crate::layout::LIGHT_KIND_WORD;
use crate::layout::LIGHT_PARAMS_WORD;
use crate::layout::LIGHT_POSITION_WORD;
use crate::layout::LIGHT_SHADOW_LAYER_WORD;
use crate::layout::LIGHT_STRIDE;
use crate::layout::Lighting;
use crate::layout::light_word;
use crate::shadows::csm_visibility;
use crate::shadows::point_shadow;
use crate::shadows::spot_shadow;

/// Smallest value a divisor or a cosine is allowed to take.
const EPS: f32 = 0.000001;
/// `kind` at or above which a light is point or spot.
pub const POINT_OR_SPOT_KIND_EDGE: f32 = 0.5;
/// `kind` at or above which a point light is a spot.
pub const SPOT_KIND_EDGE: f32 = 1.5;
/// `kind` at or above which a light is an area emitter (rectangle/disk).
pub const AREA_KIND_EDGE: f32 = 2.5;
/// Kind scalar of a disk area light (`LIGHT_KIND_DISK`).
pub const DISK_KIND: f32 = 4.0;
/// Fraction of the range at which the cutoff starts falling off.
const RANGE_CUTOFF_INNER_FRACTION: f32 = 0.99;
/// `params.x` at or above which a directional light casts cascaded shadows.
pub const CSM_ACTIVE_EDGE: f32 = 0.5;
/// Selector threshold shared by the light-family switches.
pub const LIGHT_SELECTOR_SPLIT: f32 = 0.5;

/// `1.0` when `x >= edge`, `0.0` otherwise — the WGSL `step`.
#[inline(always)]
fn step(edge: f32, x: f32) -> f32 {
    if x < edge { 0.0 } else { 1.0 }
}

/// WGSL `max(a, b)` for two scalars.
#[inline(always)]
fn max_f32(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// Everything the walk needs that does not change between lights.
pub struct Frame {
    /// Fragment position in world space.
    pub world_pos: Vec3,
    /// Eye position.
    pub cam_pos: Vec3,
    /// Shading normal.
    pub n: Vec3,
    /// Eye direction.
    pub v: Vec3,
    /// Tangent frame's first axis.
    pub t: Vec3,
    /// Tangent frame's second axis.
    pub b: Vec3,
    /// `dot(n, v)`, floored at `EPS`.
    pub nov: f32,
    /// Thin-film modulation of the base layer.
    pub thin_film_mod: Vec3,
    /// How far the coat darkens the layers under it.
    pub coat_darken: Vec3,
}

/// `mix(a, b, t)` lane by lane.
#[inline(always)]
fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    v3(mix(a.x, b.x, t), mix(a.y, b.y, t), mix(a.z, b.z, t))
}

/// The light record the current iteration shades and where it lives.
pub struct LightRef {
    /// Word offset of the record inside `clustered_lights`.
    pub(crate) base: u32,
}

impl LightRef {
    /// The record that starts at word offset `base`.
    #[inline(always)]
    #[must_use]
    pub fn at(base: u32) -> Self {
        Self { base }
    }

    /// `f32` word `word` of this record.
    #[inline(always)]
    pub fn word<const LIGHTS_B: u32>(
        &self,
        lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
        word: u32,
    ) -> f32 {
        light_word::<LIGHTS_B>(lights, self.base, word)
    }

    /// Lanes `x`, `y`, `z` of the `vec4` at `word`.
    #[inline(always)]
    pub fn xyz<const LIGHTS_B: u32>(
        &self,
        lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
        word: u32,
    ) -> Vec3 {
        v3(
            self.word::<LIGHTS_B>(lights, word),
            self.word::<LIGHTS_B>(lights, word + 1),
            self.word::<LIGHTS_B>(lights, word + 2),
        )
    }
}

/// Word offset of the record the `k`-th iteration shades.
///
/// The uniform array is indexed directly; the clustered tail goes through the
/// cell's list, which stores light indices rather than offsets.
#[inline(always)]
pub fn light_base<const CIB: u32>(
    indices: &Storage<u32, GROUP, CIB, ReadOnly>,
    k: u32,
    light_count: u32,
    span_offset: u32,
) -> u32 {
    if k >= light_count {
        indices.load(span_offset + (k - light_count)) * LIGHT_STRIDE
    } else {
        k * LIGHT_STRIDE
    }
}

/// Closest point on the emitter to `p`: the rectangle or disk surface for
/// area lights, the light centre for punctual kinds.
///
/// Area layout (no struct growth): a rectangle carries its centre in
/// `position.xyz`, its `u` axis in `direction.xyz` and its `v` axis in
/// `kind.yzw`; a disk carries its centre in `position.xyz` and its normal in
/// `kind.yzw`. `direction.w` is unused (`0`).
#[inline(always)]
pub fn light_surface_point<const LIGHTS_B: u32>(
    lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
    light: &LightRef,
    p: Vec3,
) -> Vec3 {
    let kind = light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD);
    let center = light.xyz::<LIGHTS_B>(lights, LIGHT_POSITION_WORD);
    if kind < AREA_KIND_EDGE {
        return center;
    }
    let shape = v3(
        light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD + LANE_Y),
        light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD + LANE_Z),
        light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD + LANE_W),
    );
    if kind < DISK_KIND {
        let u = normalize3(light.xyz::<LIGHTS_B>(lights, LIGHT_DIRECTION_WORD));
        let hx = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 1);
        let hy = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 2);
        return add3(
            center,
            rectangle_closest_offset(sub3(p, center), u, normalize3(shape), hx, hy),
        );
    }
    let radius = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 1);
    disk_closest(center, normalize3(shape), radius, p)
}

/// Radius of the sphere that encloses the emitter: the rectangle's half
/// diagonal `sqrt(hx² + hy²)`, the disk radius, `0` for punctual kinds.
#[inline(always)]
pub fn light_described_radius<const LIGHTS_B: u32>(
    lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
    light: &LightRef,
) -> f32 {
    let kind = light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD);
    if kind < AREA_KIND_EDGE {
        return 0.0;
    }
    if kind < DISK_KIND {
        let hx = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 1);
        let hy = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 2);
        return rectangle_radius(hx, hy);
    }
    light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 1)
}

/// Angular radius of the emitter seen from `p`, used to widen the specular
/// lobe: `0` for punctual lights and for zero-size emitters, so an area light
/// of size zero shades bit-exactly like a point light.
#[inline(always)]
pub fn light_area_spread<const LIGHTS_B: u32>(
    lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
    light: &LightRef,
    p: Vec3,
) -> f32 {
    let radius = light_described_radius::<LIGHTS_B>(lights, light);
    if radius <= 0.0 {
        return 0.0;
    }
    let offset = sub3(light_surface_point::<LIGHTS_B>(lights, light, p), p);
    let dist = length3(offset.x, offset.y, offset.z);
    clamp(radius / max_f32(dist, EPS), 0.0, 1.0)
}

/// Unit vector toward the light: the stored direction for a directional or spot
/// light, the direction to the light centre for a point light and to the
/// nearest emitter point for an area light.
#[inline(always)]
pub fn light_dir<const LIGHTS_B: u32>(
    lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
    light: &LightRef,
    frame: &Frame,
) -> Vec3 {
    let kind = light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD);
    let to_light = sub3(
        light_surface_point::<LIGHTS_B>(lights, light, frame.world_pos),
        frame.world_pos,
    );
    let dist = length3(to_light.x, to_light.y, to_light.z);
    let to_point = scale3(to_light, 1.0 / max_f32(dist, EPS));
    let use_point = step(POINT_OR_SPOT_KIND_EDGE, kind);
    let dir = normalize3(light.xyz::<LIGHTS_B>(lights, LIGHT_DIRECTION_WORD));
    // A zero-size area emitter is a point light: take the punctual path with
    // the point direction word so the result is bit-identical (the mix at
    // factor 1 is not exactly its second argument in floating point).
    let is_area = step(AREA_KIND_EDGE, kind);
    let is_zero = 1.0 - step(EPS, light_described_radius::<LIGHTS_B>(lights, light));
    if is_area * is_zero > LIGHT_SELECTOR_SPLIT {
        return normalize3(mix3(v3(0.0, 0.0, 1.0), to_point, use_point));
    }
    normalize3(mix3(dir, to_point, use_point))
}

/// Radiance arriving from one light: colour × intensity, range cutoff, spot
/// cone, distance attenuation and shadow.
// qual:allow(srp, max_parameters=8) reason: "the two shadow families and the cascade block are three different bindings; bundling them would be a struct the translator has to keep in registers"
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn shaded_radiance<
    const LB: u32,
    const STB: u32,
    const SCB: u32,
    const CSMB: u32,
    const SSB: u32,
    const LIGHTS_B: u32,
>(
    lighting: &Uniform<Lighting, GROUP, LB>,
    shadow_tex: &DepthTexture2dArray<GROUP, STB>,
    shadow_cube_tex: &DepthCubeArray<GROUP, SCB>,
    csm_tex: &DepthTexture2dArray<GROUP, CSMB>,
    shadow_sampler: ComparisonSampler<GROUP, SSB>,
    light: &LightRef,
    lights: &Storage<u32, GROUP, LIGHTS_B, ReadOnly>,
    frame: &Frame,
) -> Vec3 {
    let world_pos = &frame.world_pos;
    let cam_pos = &frame.cam_pos;
    let kind = light.word::<LIGHTS_B>(lights, LIGHT_KIND_WORD);
    let surface = light_surface_point::<LIGHTS_B>(lights, light, *world_pos);
    let to_light = sub3(surface, *world_pos);
    let dist = length3(to_light.x, to_light.y, to_light.z);
    let use_point = step(POINT_OR_SPOT_KIND_EDGE, kind);
    let range = light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD);
    let edge0 = range * RANGE_CUTOFF_INNER_FRACTION;
    let range_cut = mix(1.0, 1.0 - smoothstep(edge0, range, dist), use_point);
    let color = light.xyz::<LIGHTS_B>(lights, LIGHT_COLOR_WORD);
    let intensity = light.word::<LIGHTS_B>(lights, LIGHT_INTENSITY_WORD);
    let to_frag = normalize3(sub3(
        *world_pos,
        light.xyz::<LIGHTS_B>(lights, LIGHT_POSITION_WORD),
    ));
    let axis = normalize3(light.xyz::<LIGHTS_B>(lights, LIGHT_DIRECTION_WORD));
    let cos_theta = dot3(axis.x, axis.y, axis.z, to_frag.x, to_frag.y, to_frag.z);
    // Area lights have no cone: only a genuine spot applies the falloff.
    let is_spot = step(SPOT_KIND_EDGE, kind) * (1.0 - step(AREA_KIND_EDGE, kind));
    let cone = mix(
        1.0,
        smoothstep(
            light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 2),
            light.word::<LIGHTS_B>(lights, LIGHT_PARAMS_WORD + 1),
            cos_theta,
        ),
        is_spot,
    );
    let attenuation = mix(1.0, 1.0 / max_f32(dist * dist, EPS), use_point);
    let mut radiance = scale3(
        scale3(scale3(color, intensity), attenuation * range_cut),
        cone,
    );
    let is_point = step(POINT_OR_SPOT_KIND_EDGE, kind) * (1.0 - step(SPOT_KIND_EDGE, kind));
    let is_csm = (1.0 - step(POINT_OR_SPOT_KIND_EDGE, kind)) * step(CSM_ACTIVE_EDGE, range);
    if is_csm > LIGHT_SELECTOR_SPLIT {
        radiance = scale3(
            radiance,
            csm_visibility::<LB, CSMB, SSB>(
                lighting,
                csm_tex,
                shadow_sampler,
                *world_pos,
                *cam_pos,
            ),
        );
    }
    if light.word::<LIGHTS_B>(lights, LIGHT_SHADOW_LAYER_WORD) >= 0.0 {
        if is_point <= LIGHT_SELECTOR_SPLIT {
            radiance = scale3(
                radiance,
                spot_shadow::<STB, SSB, LIGHTS_B>(
                    shadow_tex,
                    shadow_sampler,
                    light,
                    lights,
                    world_pos,
                ),
            );
        }
        if is_point > LIGHT_SELECTOR_SPLIT {
            radiance = scale3(
                radiance,
                point_shadow::<SCB, STB, SSB, LIGHTS_B>(
                    shadow_cube_tex,
                    shadow_tex,
                    shadow_sampler,
                    light,
                    lights,
                    world_pos,
                ),
            );
        }
    }
    radiance
}
