//! IES photometric profile lookup for the deferred light walk.
//!
//! A light's `direction.w` is a slot of the shared IES atlas (0 = no
//! profile). The atlas is a `1024×1024` `R32Float` image of `64` slots,
//! each `128×128`: the x axis is the horizontal angle over a full turn and
//! the y axis the vertical angle over `180` degrees (`ornis_texture` owns
//! the layout, `ornis_render` fills it from LM-63 profiles).
//!
//! The lookup is by direction from the light to the fragment in the
//! light's own frame: the polar angle from the light axis and the azimuth
//! around it. Slot 0 returns exactly `1.0` before any texture read, so a
//! light without a profile keeps its radiance bit for bit.

use ornis_gpu_openpbr::layers::normalize3;
use ornis_gpu_openpbr::math::scale3;
use ornis_gpu_openpbr::math::sub3;
use ornis_gpu_openpbr::math::v3;
use ornis_gpu_pbr::AREA_KIND_EDGE;
use ornis_gpu_pbr::Frame;
use ornis_gpu_pbr::IES_HORIZONTAL_DEG;
use ornis_gpu_pbr::IES_SLOT_SIZE;
use ornis_gpu_pbr::IES_SLOTS_PER_AXIS;
use ornis_gpu_pbr::IES_VERTICAL_DEG;
use ornis_gpu_pbr::LIGHT_DIRECTION_WORD;
use ornis_gpu_pbr::LIGHT_IES_SLOT_WORD;
use ornis_gpu_pbr::LIGHT_KIND_WORD;
use ornis_gpu_pbr::LIGHT_POSITION_WORD;
use ornis_gpu_pbr::LIGHT_SELECTOR_SPLIT;
use ornis_gpu_pbr::LightRef;
use ornis_gpu_pbr::POINT_OR_SPOT_KIND_EDGE;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::acos;
use ornis_gpu_shader::atan2;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::cross_lane;
use ornis_gpu_shader::dot3;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::length3;

use crate::layout::CLUSTERED_LIGHTS_BINDING;
use crate::layout::GROUP;
use crate::layout::IES_ATLAS_BINDING;
use crate::walk::EPS;
use crate::walk::max_f32;
use crate::walk::mix3;
use crate::walk::step;

/// `direction.w` below which a light carries no IES profile (slot 0).
const IES_SLOT_EDGE: f32 = 0.5;
/// `|axis.y|` at or above which the horizontal basis uses the x helper.
const AXIS_VERTICAL_EDGE: f32 = 0.99;

/// Texel of one axis inside a slot: `angle` over `span` degrees across the
/// slot's `128` texels, clamped to the last texel.
#[inline(always)]
fn ies_axis_texel(angle: f32, span: f32) -> u32 {
    let side = IES_SLOT_SIZE as f32;
    clamp(floor(angle / span * side), 0.0, side - 1.0) as u32
}

/// Atlas x texel of a profile direction: `slot` selects the tile column and
/// `horizontal` runs over a full turn across the `128` texels.
///
/// Pure coordinate math, split from the texture read so the host tests can
/// pin the tile arithmetic without a GPU.
#[inline(always)]
pub(crate) fn ies_texel_x(slot: u32, horizontal: f32) -> u32 {
    (slot % IES_SLOTS_PER_AXIS) * IES_SLOT_SIZE + ies_axis_texel(horizontal, IES_HORIZONTAL_DEG)
}

/// Atlas y texel of a profile direction: `slot` selects the tile row and
/// `polar` spans `0..=180` degrees across the `128` texels.
#[inline(always)]
pub(crate) fn ies_texel_y(slot: u32, polar: f32) -> u32 {
    (slot / IES_SLOTS_PER_AXIS) * IES_SLOT_SIZE + ies_axis_texel(polar, IES_VERTICAL_DEG)
}

/// Relative intensity of one light's IES profile toward the fragment, or
/// exactly `1.0` when the light carries none.
///
/// `direction.w` is the atlas slot ([`LIGHT_IES_SLOT_WORD`]); slot 0 means
/// no profile and returns before any texture read, so a light without a
/// profile keeps its radiance bit for bit. The profile is indexed by the
/// direction from the light to the fragment in the light's own frame: the
/// polar angle from the light axis (`direction.xyz`) spans `0..=180` degrees
/// and the azimuth around it a full turn.
///
/// A spot light's axis is its aim; a point light has no authored
/// orientation, so its axis is the stored `direction.xyz` the renderer
/// stages (`+Z`). Area lights reserve `direction.w` as 0 (#304) and are
/// excluded by kind as well, so they never read a profile.
#[inline(always)]
pub(crate) fn ies_intensity(
    ies_atlas: &Texture2d<GROUP, IES_ATLAS_BINDING>,
    lights: &Storage<u32, GROUP, CLUSTERED_LIGHTS_BINDING, ReadOnly>,
    light: &LightRef,
    frame: &Frame,
) -> f32 {
    let slot = light.word::<CLUSTERED_LIGHTS_BINDING>(lights, LIGHT_IES_SLOT_WORD);
    if slot < IES_SLOT_EDGE {
        return 1.0;
    }
    let kind = light.word::<CLUSTERED_LIGHTS_BINDING>(lights, LIGHT_KIND_WORD);
    let is_punctual = step(POINT_OR_SPOT_KIND_EDGE, kind) * (1.0 - step(AREA_KIND_EDGE, kind));
    if is_punctual < LIGHT_SELECTOR_SPLIT {
        return 1.0;
    }
    let axis = normalize3(light.xyz::<CLUSTERED_LIGHTS_BINDING>(lights, LIGHT_DIRECTION_WORD));
    let to_frag = sub3(
        frame.world_pos,
        light.xyz::<CLUSTERED_LIGHTS_BINDING>(lights, LIGHT_POSITION_WORD),
    );
    let dist = length3(to_frag.x, to_frag.y, to_frag.z);
    let dir = scale3(to_frag, 1.0 / max_f32(dist, EPS));
    // A basis around the light axis, tilted off world up when the axis is
    // (nearly) vertical so the cross product cannot collapse.
    let abs_y = if axis.y < 0.0 { -axis.y } else { axis.y };
    let helper = mix3(
        v3(0.0, 1.0, 0.0),
        v3(1.0, 0.0, 0.0),
        step(AXIS_VERTICAL_EDGE, abs_y),
    );
    let u_axis = normalize3(v3(
        cross_lane::<0>(helper.x, helper.y, helper.z, axis.x, axis.y, axis.z),
        cross_lane::<1>(helper.x, helper.y, helper.z, axis.x, axis.y, axis.z),
        cross_lane::<2>(helper.x, helper.y, helper.z, axis.x, axis.y, axis.z),
    ));
    let v_axis = v3(
        cross_lane::<0>(axis.x, axis.y, axis.z, u_axis.x, u_axis.y, u_axis.z),
        cross_lane::<1>(axis.x, axis.y, axis.z, u_axis.x, u_axis.y, u_axis.z),
        cross_lane::<2>(axis.x, axis.y, axis.z, u_axis.x, u_axis.y, u_axis.z),
    );
    let rad_to_deg = IES_VERTICAL_DEG / ornis_gpu_openpbr::math::PI;
    let polar = acos(clamp(
        dot3(axis.x, axis.y, axis.z, dir.x, dir.y, dir.z),
        -1.0,
        1.0,
    )) * rad_to_deg;
    let azimuth = atan2(
        dot3(dir.x, dir.y, dir.z, v_axis.x, v_axis.y, v_axis.z),
        dot3(dir.x, dir.y, dir.z, u_axis.x, u_axis.y, u_axis.z),
    ) * rad_to_deg;
    let horizontal = if azimuth < 0.0 {
        azimuth + IES_HORIZONTAL_DEG
    } else {
        azimuth
    };
    let x = ies_texel_x(slot as u32, horizontal);
    let y = ies_texel_y(slot as u32, polar);
    ies_atlas.load::<0>(x, y)
}

#[cfg(test)]
mod tests {
    /// Slots tile the atlas row-major and the angles map onto the slot
    /// rectangle, clamped inside the tile at the edges.
    #[test]
    fn ies_texels_tile_the_atlas_by_slot_and_angle() {
        use super::ies_texel_x;
        use super::ies_texel_y;
        assert_eq!((ies_texel_x(0, 0.0), ies_texel_y(0, 0.0)), (0, 0));
        assert_eq!((ies_texel_x(1, 0.0), ies_texel_y(1, 0.0)), (128, 0));
        assert_eq!((ies_texel_x(8, 0.0), ies_texel_y(8, 0.0)), (0, 128));
        assert_eq!(
            (ies_texel_x(63, 359.9), ies_texel_y(63, 179.9)),
            (1023, 1023)
        );
        // Halfway angles land on the middle texel of the slot.
        assert_eq!((ies_texel_x(0, 180.0), ies_texel_y(0, 90.0)), (64, 64));
        // Out-of-range angles clamp inside the tile instead of crossing it.
        assert_eq!((ies_texel_x(0, 360.0), ies_texel_y(0, 180.0)), (127, 127));
        assert_eq!((ies_texel_x(0, -1.0), ies_texel_y(0, -1.0)), (0, 0));
    }
}
