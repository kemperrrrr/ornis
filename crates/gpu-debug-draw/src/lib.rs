//! Immediate-mode debug line shaders (#163) on the stable Rust → LLVM IR →
//! WGSL path.
//!
//! The debug draw pass is one line list of world-space segments: every
//! vertex carries its world position and a linear RGBA color, and the
//! vertex stage projects it through the frame camera. Two pipelines share
//! these modules in `ornis-render`: one depth-tested against the opaque
//! g-buffer depth, one drawn over everything.
//!
//! `xtask build-shaders --package ornis-gpu-debug-draw --entry vs_main` and
//! `--entry fs_main` write the two artifacts: the stages are compiled
//! separately because the vertex module reads the camera and the vertex
//! inputs the fragment module never touches.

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
use ornis_gpu_shader::vertex_store_4;

/// Vertex input location of the world-space position.
pub const POSITION_LOCATION: u32 = 0;
/// Vertex input location of the linear RGBA color.
pub const COLOR_LOCATION: u32 = 1;
/// Vertex output (and fragment input) location of the color.
pub const COLOR_OUT_LOCATION: u32 = 0;

/// Lanes of the position input.
const VEC3_LANES: u32 = 3;
/// Lanes of the color input and output.
const VEC4_LANES: u32 = 4;
/// Lane of the `x` component.
const X_LANE: u32 = 0;
/// Lane of the `y` component.
const Y_LANE: u32 = 1;
/// Lane of the `z` component.
const Z_LANE: u32 = 2;
/// Lane of the `w` component (the homogeneous coordinate, the alpha).
const W_LANE: u32 = 3;

/// Camera field of the view-projection's first column.
const VIEW_PROJ: usize = 0;
/// Offset of the translation column among the four `vec4` columns.
const LAST_COLUMN: usize = 3;

/// The frame camera's view-projection: the leading four `vec4` columns of
/// the renderer's camera uniform (the binding is larger; only these are
/// read).
pub struct Camera;

impl GpuStruct for Camera {
    /// The camera uniform is struct 0.
    const ID: u32 = 0;
    /// Four `vec4` columns.
    const FIELD_TAGS: &'static [u8] = &[TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4, TYPE_TAG_VEC4];
}

/// Lane `LANE` of `view_proj · (x, y, z, 1)`.
#[inline(always)]
fn clip_lane<const LANE: usize>(camera: &Uniform<Camera, 0, 0>, x: f32, y: f32, z: f32) -> f32 {
    camera.vec4_lane::<{ VIEW_PROJ }, { LANE }>() * x
        + camera.vec4_lane::<{ VIEW_PROJ + 1 }, { LANE }>() * y
        + camera.vec4_lane::<{ VIEW_PROJ + 2 }, { LANE }>() * z
        + camera.vec4_lane::<{ VIEW_PROJ + LAST_COLUMN }, { LANE }>()
}

/// Debug line vertex stage: projects the world position and forwards the
/// per-vertex color.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main(#[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>) {
    let x = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, { X_LANE }>();
    let y = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, { Y_LANE }>();
    let z = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, { Z_LANE }>();
    vertex_position(
        clip_lane::<{ X_LANE as usize }>(&camera, x, y, z),
        clip_lane::<{ Y_LANE as usize }>(&camera, x, y, z),
        clip_lane::<{ Z_LANE as usize }>(&camera, x, y, z),
        clip_lane::<{ W_LANE as usize }>(&camera, x, y, z),
    );
    vertex_store_4::<COLOR_OUT_LOCATION>(
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { X_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Y_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Z_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { W_LANE }>(),
    );
}

/// Debug line fragment stage: writes the interpolated color.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "fs_main")]`.
#[gpu_entry(fragment)]
pub fn fs_main() {
    fragment_store_at::<0>(
        fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { X_LANE }>(),
        fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { Y_LANE }>(),
        fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { Z_LANE }>(),
        fragment_input_lane::<{ COLOR_OUT_LOCATION }, { VEC4_LANES }, { W_LANE }>(),
    );
}
