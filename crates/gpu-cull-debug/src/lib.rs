//! Line shaders of the culling debug overlay (#241) on the stable Rust →
//! LLVM IR → WGSL path.
//!
//! The overlay draws a line list over the composited frame: three great
//! circles per bounding sphere, and the edges of the culling frusta. Every
//! line vertex is a point of a unit shape scaled and moved by a sphere:
//!
//! * [`vs_main`] takes the sphere (`center`, `radius`) and the colour as
//!   per-instance inputs, one instance per sphere the host classified
//!   (visible, outside the frustum, dropped by distance or size). A frustum
//!   edge is the unit sphere `(0, 0, 0, 1)` around world-space endpoints.
//! * [`vs_main_hidden`] draws the instances the Hi-Z occlusion test culled on the
//!   GPU: the instance index walks the test's culled list, and the sphere is
//!   the one the test used (translation and longest model axis of the
//!   per-object record), so no list ever reaches the CPU.
//! * [`fs_main`] writes the colour the vertex stage chose.
//!
//! `xtask build-shaders --package ornis-gpu-cull-debug --entry <entry>`
//! writes one artifact per entry: the two vertex modules read different
//! bindings.

#![no_std]
#![warn(missing_docs)]

use ornis_gpu_shader::GpuStruct;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::TYPE_TAG_VEC4;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::instance_index;
use ornis_gpu_shader::vertex_input_lane;
use ornis_gpu_shader::vertex_position;
use ornis_gpu_shader::vertex_store_4;

/// Vertex input location of the unit-shape point.
pub const POINT_LOCATION: u32 = 0;
/// Instance input location of the sphere (`xyz` center, `w` radius).
pub const SPHERE_LOCATION: u32 = 1;
/// Instance input location of the line colour.
pub const COLOR_LOCATION: u32 = 2;
/// Vertex output (and fragment input) location of the colour.
pub const COLOR_OUT_LOCATION: u32 = 0;

/// Lanes of the point input.
const VEC3_LANES: u32 = 3;
/// Lanes of the sphere and the colour.
const VEC4_LANES: u32 = 4;
/// Lane of the `x` component.
const X_LANE: u32 = 0;
/// Lane of the `y` component.
const Y_LANE: u32 = 1;
/// Lane of the `z` component.
const Z_LANE: u32 = 2;
/// Lane of the `w` component (the radius, the alpha).
const W_LANE: u32 = 3;

/// Camera field of the view-projection's first column.
const VIEW_PROJ: usize = 0;
/// Offset of the translation column among the four `vec4` columns.
const LAST_COLUMN: usize = 3;

/// `f32` words in one per-object record (the 52-word `PerObject` layout).
pub const RECORD_WORDS: u32 = 52;
/// Word offset of the model matrix's second column.
const AXIS_Y: u32 = 4;
/// Word offset of the model matrix's third column.
const AXIS_Z: u32 = 8;
/// Word offset of the record's translation column.
const TRANSLATION: u32 = 12;

/// Red of an instance the occlusion test culled.
pub const HIDDEN_R: f32 = 1.0;
/// Green of an instance the occlusion test culled.
pub const HIDDEN_G: f32 = 0.2;
/// Blue of an instance the occlusion test culled.
pub const HIDDEN_B: f32 = 1.0;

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

/// Lane `LANE` of the unit-shape point.
#[inline(always)]
fn point_lane<const LANE: u32>() -> f32 {
    vertex_input_lane::<{ POINT_LOCATION }, { VEC3_LANES }, { LANE }>()
}

/// Writes the clip position of the world point `(x, y, z)`.
#[inline(always)]
fn emit_position(camera: &Uniform<Camera, 0, 0>, x: f32, y: f32, z: f32) {
    vertex_position(
        clip_lane::<{ X_LANE as usize }>(camera, x, y, z),
        clip_lane::<{ Y_LANE as usize }>(camera, x, y, z),
        clip_lane::<{ Z_LANE as usize }>(camera, x, y, z),
        clip_lane::<{ W_LANE as usize }>(camera, x, y, z),
    );
}

/// Bounds vertex stage: the unit-shape point on the instance's sphere, in
/// the instance's colour.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main")]`.
#[gpu_entry(vertex)]
pub fn vs_main(#[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>) {
    let radius = vertex_input_lane::<{ SPHERE_LOCATION }, { VEC4_LANES }, { W_LANE }>();
    let x = vertex_input_lane::<{ SPHERE_LOCATION }, { VEC4_LANES }, { X_LANE }>()
        + point_lane::<X_LANE>() * radius;
    let y = vertex_input_lane::<{ SPHERE_LOCATION }, { VEC4_LANES }, { Y_LANE }>()
        + point_lane::<Y_LANE>() * radius;
    let z = vertex_input_lane::<{ SPHERE_LOCATION }, { VEC4_LANES }, { Z_LANE }>()
        + point_lane::<Z_LANE>() * radius;
    emit_position(&camera, x, y, z);
    vertex_store_4::<COLOR_OUT_LOCATION>(
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { X_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Y_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { Z_LANE }>(),
        vertex_input_lane::<{ COLOR_LOCATION }, { VEC4_LANES }, { W_LANE }>(),
    );
}

/// Length of `(x, y, z)`: one WGSL `length`, like the cull kernels' radius.
#[inline(always)]
fn length3(x: f32, y: f32, z: f32) -> f32 {
    ornis_gpu_shader::Vec3::new(x, y, z).length()
}

/// The larger of two lengths.
#[inline(always)]
fn longer(a: f32, b: f32) -> f32 {
    if b > a { b } else { a }
}

/// Length of the model axis whose first word is `base + axis`.
#[inline(always)]
fn axis_length(records: &Storage<f32, 0, 1, ReadOnly>, base: u32, axis: u32) -> f32 {
    length3(
        records.load(base + axis),
        records.load(base + axis + 1),
        records.load(base + axis + 2),
    )
}

/// Occlusion vertex stage: the unit-shape point on the sphere of the
/// culled-list entry `instance_index`, in [`HIDDEN_R`], [`HIDDEN_G`],
/// [`HIDDEN_B`].
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main_hidden")]`.
#[gpu_entry(vertex)]
pub fn vs_main_hidden(
    #[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] records: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2, read_only)] hidden: Storage<u32, ReadOnly>,
) {
    let base = hidden.load(instance_index()) * RECORD_WORDS;
    let radius = longer(
        longer(
            axis_length(&records, base, 0),
            axis_length(&records, base, AXIS_Y),
        ),
        axis_length(&records, base, AXIS_Z),
    );
    let x = records.load(base + TRANSLATION) + point_lane::<X_LANE>() * radius;
    let y = records.load(base + TRANSLATION + 1) + point_lane::<Y_LANE>() * radius;
    let z = records.load(base + TRANSLATION + 2) + point_lane::<Z_LANE>() * radius;
    emit_position(&camera, x, y, z);
    vertex_store_4::<COLOR_OUT_LOCATION>(HIDDEN_R, HIDDEN_G, HIDDEN_B, 1.0);
}

/// Overlay fragment stage: the colour the vertex stage chose.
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
