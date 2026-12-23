//! 2D sprite shaders on the stable Rust → LLVM IR → WGSL path.
//!
//! One textured, tinted quad pipeline serves every sprite: the vertex stage
//! projects a pre-transformed sprite corner through the 2D camera matrix and
//! forwards the atlas UV and the linear RGBA tint, and the fragment stage
//! samples the atlas with the bound sampler (nearest or linear, clamp or
//! repeat) and multiplies the texel by the tint. Blending is pipeline state,
//! not shader state: the same module draws alpha-blended, additive and
//! opaque sprites.
//!
//! `xtask build-shaders --package ornis-gpu-sprite2d --entry vs_main` and
//! `--entry fs_main` write the two artifacts under
//! `crates/render/src/sprite2d/`: the stages are compiled separately because
//! the vertex module reads the camera and the vertex inputs the fragment
//! module never touches.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::vertex_input_lane;
use ornis_gpu_shader::vertex_position;
use ornis_gpu_shader::vertex_store_2;
use ornis_gpu_shader::vertex_store_4;

/// Vertex input location of the 2D world-space position.
pub const POSITION_LOCATION: u32 = 0;
/// Vertex input location of the atlas UV.
pub const UV_LOCATION: u32 = 1;
/// Vertex input location of the linear RGBA tint.
pub const COLOR_LOCATION: u32 = 2;
/// Vertex output (and fragment input) location of the atlas UV.
pub const UV_OUT_LOCATION: u32 = 0;
/// Vertex output (and fragment input) location of the tint.
pub const COLOR_OUT_LOCATION: u32 = 1;
/// Bind group of the camera uniform and the atlas bindings.
pub const GROUP: u32 = 0;
/// Binding of the camera uniform.
pub const CAMERA_BINDING: u32 = 0;
/// Binding of the atlas sampler.
pub const SAMPLER_BINDING: u32 = 2;

/// Lanes of a `vec2` vertex attribute.
const VEC2_LANES: u32 = 2;
/// Lanes of a `vec4` vertex attribute.
const VEC4_LANES: u32 = 4;
/// Lane of the `x` component.
const X_LANE: u32 = 0;
/// Lane of the `y` component.
const Y_LANE: u32 = 1;
/// Lane of the `z` component.
const Z_LANE: u32 = 2;
/// Lane of the `w` component (the homogeneous coordinate).
const W_LANE: u32 = 3;
/// Uniform field of the view-projection's first column.
const COL_X: usize = 0;
/// Uniform field of the view-projection's second column.
const COL_Y: usize = 1;
/// Uniform field of the view-projection's translation column.
const COL_TRANSLATION: usize = 3;

/// The 2D camera's view-projection: four `vec4` columns of a `mat4`.
///
/// The host uploads the same `[[f32; 4]; 4]` the renderer's `Camera2d`
/// builds; struct id `0` is the only entry of this module's type table.
pub struct Camera2d;

impl GpuStruct for Camera2d {
    /// The camera uniform is struct 0.
    const ID: u32 = 0;
    /// Four `vec4` columns.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4];
}

/// Lane `ROW` of `view_proj · (x, y, 0, 1)`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: runs only in the GPU module; crates/render/tests/sprite2d_frame_pixel.rs executes the lowered WGSL"
fn clip_lane<const ROW: usize>(
    camera: &Uniform<Camera2d, GROUP, CAMERA_BINDING>,
    x: f32,
    y: f32,
) -> f32 {
    camera.vec4_lane::<{ COL_X }, ROW>() * x
        + camera.vec4_lane::<{ COL_Y }, ROW>() * y
        + camera.vec4_lane::<{ COL_TRANSLATION }, ROW>()
}

/// Sprite vertex stage: project the quad corner and forward UV + tint.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's export name.
#[gpu_entry(vertex)]
pub fn vs_main(#[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera2d>) {
    let x = vertex_input_lane::<{ POSITION_LOCATION }, { VEC2_LANES }, { X_LANE }>();
    let y = vertex_input_lane::<{ POSITION_LOCATION }, { VEC2_LANES }, { Y_LANE }>();
    vertex_position(
        clip_lane::<{ X_LANE as usize }>(&camera, x, y),
        clip_lane::<{ Y_LANE as usize }>(&camera, x, y),
        clip_lane::<{ Z_LANE as usize }>(&camera, x, y),
        clip_lane::<{ W_LANE as usize }>(&camera, x, y),
    );
    vertex_store_2::<UV_OUT_LOCATION>(
        vertex_input_lane::<{ UV_LOCATION }, { VEC2_LANES }, { X_LANE }>(),
        vertex_input_lane::<{ UV_LOCATION }, { VEC2_LANES }, { Y_LANE }>(),
    );
    vertex_store_4::<COLOR_OUT_LOCATION>(
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { X_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Y_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Z_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { W_LANE }>(),
    );
}

/// Sprite fragment stage: tint the sampled atlas texel.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's export name.
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(texture_2d, group = 0, binding = 1)] atlas: ornis_gpu_shader::Texture2d,
    #[gpu(sampler, group = 0, binding = 2)] sampler: ornis_gpu_shader::Sampler,
) {
    let u = fragment_input_lane::<{ UV_OUT_LOCATION }, { VEC2_LANES }, { X_LANE }>();
    let v = fragment_input_lane::<{ UV_OUT_LOCATION }, { VEC2_LANES }, { Y_LANE }>();
    let r = atlas.sample_auto_lane::<GROUP, SAMPLER_BINDING, { X_LANE }>(sampler, u, v);
    let g = atlas.sample_auto_lane::<GROUP, SAMPLER_BINDING, { Y_LANE }>(sampler, u, v);
    let b = atlas.sample_auto_lane::<GROUP, SAMPLER_BINDING, { Z_LANE }>(sampler, u, v);
    let a = atlas.sample_auto_lane::<GROUP, SAMPLER_BINDING, { W_LANE }>(sampler, u, v);
    let cr = fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { X_LANE }>();
    let cg = fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { Y_LANE }>();
    let cb = fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { Z_LANE }>();
    let ca = fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { W_LANE }>();
    fragment_store_at::<0>(r * cr, g * cg, b * cb, a * ca);
}
