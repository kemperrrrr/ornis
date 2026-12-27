// qual:allow(srp, file_length=510) reason: "one kernel module: the args kernel, the shared view helpers, the per-frame atlas tile table and the billboard/trail/mesh vertex stages plus the fragment stage"
// qual:allow(srp, max_independent_clusters=4) reason: "the args kernel, the per-frame atlas tile table and the shared view/UV helpers are four cohesive groups in one draw kernel module"
//! Particle draw: the indirect args kernel plus the vertex/fragment stages.
//!
//! The args kernel publishes the indirect records of the live count: one set
//! per rank window of the far-to-near list (a single set over the whole list
//! when the order is irrelevant), holding the non-indexed billboard record,
//! the trail ribbon record and the indexed mesh record (index count of the
//! frame's shared mesh) so the host can alternate them in depth order. The
//! billboard vertex stage expands one camera-facing quad per live particle
//! record (four vertices, triangle strip, no vertex buffer); the trail vertex
//! stage expands the record's bounded history into a ribbon strip; the mesh
//! vertex stage draws the shared mesh once per particle (`vs_main_mesh`,
//! indexed, the g-buffer vertex layout), transforming each vertex by the
//! particle's position and size. Every stage writes the same varyings, so the
//! fragment stage runs unchanged for all of them: it turns the UV into a
//! radial sprite, modulates it by the host-provided base-colour texture, fades
//! it against the scene depth (soft particles: no hard seam where a sprite
//! intersects geometry) and writes premultiplied colour, so one pipeline
//! serves additive (`alpha = 0`) and alpha-blended emitters with
//! `ONE / ONE_MINUS_SRC_ALPHA`.

use ornis_gpu_abi::particles::ARGS_BASE_VERTEX;
use ornis_gpu_abi::particles::ARGS_FIRST_INDEX;
use ornis_gpu_abi::particles::ARGS_FIRST_INDEX_INSTANCE;
use ornis_gpu_abi::particles::ARGS_FIRST_INSTANCE;
use ornis_gpu_abi::particles::ARGS_FIRST_VERTEX;
use ornis_gpu_abi::particles::ARGS_INDEX_COUNT;
use ornis_gpu_abi::particles::ARGS_INDEX_INSTANCE_COUNT;
use ornis_gpu_abi::particles::ARGS_INSTANCE_COUNT;
use ornis_gpu_abi::particles::ARGS_TRAIL_FIRST_INSTANCE;
use ornis_gpu_abi::particles::ARGS_TRAIL_FIRST_VERTEX;
use ornis_gpu_abi::particles::ARGS_TRAIL_INSTANCE_COUNT;
use ornis_gpu_abi::particles::ARGS_TRAIL_VERTEX_COUNT;
use ornis_gpu_abi::particles::ARGS_VERTEX_COUNT;
use ornis_gpu_abi::particles::ARGS_WINDOW_WORDS;
use ornis_gpu_abi::particles::COL_CAMERA;
use ornis_gpu_abi::particles::COL_DRAW;
use ornis_gpu_abi::particles::COL_FORWARD;
use ornis_gpu_abi::particles::COL_GRAVITY;
use ornis_gpu_abi::particles::COL_INV_VIEW_PROJ;
use ornis_gpu_abi::particles::COL_LIST;
use ornis_gpu_abi::particles::COL_RIGHT;
use ornis_gpu_abi::particles::COL_SPAWN;
use ornis_gpu_abi::particles::COL_VIEW;
use ornis_gpu_abi::particles::COL_VIEW_ORIGIN;
use ornis_gpu_abi::particles::COL_VIEW_PROJ;
use ornis_gpu_abi::particles::COL_WIND;
use ornis_gpu_abi::particles::DRAW_WINDOWS;
use ornis_gpu_abi::particles::MAX_TRAIL_POINTS;
use ornis_gpu_abi::particles::RECORD_WORDS;
use ornis_gpu_abi::particles::STYLE_ALL;
use ornis_gpu_abi::particles::TRAIL_VERTEX_COUNT;
use ornis_gpu_abi::particles::TRAIL_WORDS;
use ornis_gpu_abi::particles::TRAIL_WORDS_PER_POINT;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Sampler;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Texture2d;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::clamp;
use ornis_gpu_shader::cos;
use ornis_gpu_shader::floor;
use ornis_gpu_shader::fragment_input_lane;
use ornis_gpu_shader::fragment_position_lane;
use ornis_gpu_shader::fragment_sample_index;
use ornis_gpu_shader::fragment_store_at;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::instance_index;
use ornis_gpu_shader::sin;
use ornis_gpu_shader::vertex_index;
use ornis_gpu_shader::vertex_input_lane;
use ornis_gpu_shader::vertex_position;
use ornis_gpu_shader::vertex_store_2;
use ornis_gpu_shader::vertex_store_4;

use crate::Params;
use crate::Particle;
use crate::ParticleParams;
use crate::column;
use crate::record::load_draw;
use crate::record::load_trail;
use crate::vec_add;
use crate::vec_cross;
use crate::vec_scale;
use crate::vec_sub;
use crate::vec_unit_or;
use crate::view_key;
use ornis_gpu_shader::Uniform;

/// Interface location of the quad UV (the billboard vertex output and the
/// fragment input).
const UV_LOCATION: u32 = 0;
/// Interface location of the interpolated particle colour.
const COLOR_LOCATION: u32 = 1;
/// Interface location of `(view depth, alpha flag)`.
const DEPTH_LOCATION: u32 = 2;
/// Mesh vertex input location of the object-space position.
const POSITION_LOCATION: u32 = 0;
/// Mesh vertex input location of the texture coordinates.
const UV_IN_LOCATION: u32 = 2;
/// Lanes of a `vec3` vertex attribute.
const VEC3_LANES: u32 = 3;
/// Lanes of a `vec2` vertex attribute.
const VEC2_LANES: u32 = 2;
/// Bit of `vertex_index` selecting the right column of the quad.
const COLUMN_BIT: u32 = 1;
/// Bit of `vertex_index` selecting the top row of the quad.
const ROW_BIT: u32 = 2;
/// Pixel centre offset.
const PIXEL_CENTER: f32 = 0.5;
/// Smallest homogeneous divisor of the depth reconstruction.
const EPS: f32 = 1.0e-6;
/// Guard for a zero soft-particle distance.
const HUGE: f32 = 1.0e30;
/// Column of a `mat4` that holds the `w` lane (and the translation).
const W_COLUMN: usize = 3;
/// Half of the `[-1, 1]` quad range, to map it to UV `[0, 1]`.
const UV_HALF: f32 = 0.5;
/// Vertices of the billboard triangle strip.
const QUAD_VERTICES: u32 = 4;
/// Age lane inside one history entry: an entry is `(x, y, z, age)`.
const TRAIL_AGE_LANE: u32 = 3;
/// Bit of `vertex_index` selecting the side of the ribbon.
const SIDE_BIT: u32 = 1;
/// Shift from a strip vertex to its history entry (two vertices per entry).
const ENTRY_SHIFT: u32 = 1;
/// Lanes of the interpolated colour.
const COLOR_LANES: u32 = 4;
/// Alpha lane of the colour.
const ALPHA_LANE: u32 = 3;
/// Sampler binding of the sprite base-colour texture.
///
/// The `#[gpu(...)]` attribute needs a literal, so the same number appears
/// there; this constant is what the sample calls name.
const SPRITE_SAMPLER: u32 = 8;

/// The destination counter word of the ping-pong pair.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn write_word(params: Params) -> u32 {
    let (_, counter_write, _, _) = column::<{ COL_LIST }>(params);
    counter_write as u32
}

/// List capacity in records.
#[inline(always)]
fn capacity(params: Params) -> u32 {
    let (capacity, _, _, _) = column::<{ COL_LIST }>(params);
    capacity as u32
}

/// Publishes the clamped live count as the indirect draw records.
///
/// The counter holds the survivor count after the simulate dispatch (the
/// spawns never touch it), so the live count is
/// `min(survivors + total_spawns, capacity)`. It is written back with the
/// clear kernel's read-and-adjust idiom (a wrapped `u32` difference), so the
/// next frame's simulate reads the true live count.
///
/// The records are the `draw_windows` rank windows of the list
/// ([`COL_DRAW`]): window `w` covers ranks
/// `[w · ceil(live / draw_windows), min((w + 1) · ceil(live / draw_windows),
/// live))` of the billboard, trail ribbon and mesh records, so the host can
/// alternate all three draws over the windows in far-to-near order.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(1)))]
pub fn cs_main_args(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 4)] args: Storage<u32, ReadWrite>,
) {
    let survivors = counters.atomic_add(write_word(params), 0);
    let capacity = capacity(params);
    let (_, total_spawns_lane, _, _) = column::<{ COL_SPAWN }>(params);
    let total_spawns = f32::to_bits(total_spawns_lane);
    // Both terms are at most `capacity`, so the sum cannot overflow below
    // a capacity of 2^31.
    let live = if survivors < capacity {
        let requested = survivors + total_spawns;
        if requested < capacity {
            requested
        } else {
            capacity
        }
    } else {
        capacity
    };
    counters.atomic_add(write_word(params), live.wrapping_sub(survivors));
    let (_, index_count, _, _) = column::<{ COL_VIEW }>(params);
    // The index count travels as a bitcast `u32`: an `f32` word would round
    // counts past 2^24.
    let indices = f32::to_bits(index_count);
    let (windows_lane, _, _, _) = column::<{ COL_DRAW }>(params);
    // The host always uploads at least one window; the guard keeps a zeroed
    // frame block from dividing by zero, and the clamp keeps a stray value
    // inside the args buffer.
    let requested = f32::to_bits(windows_lane);
    let at_least_one = if requested > 0 { requested } else { 1 };
    let windows = if at_least_one < DRAW_WINDOWS {
        at_least_one
    } else {
        DRAW_WINDOWS
    };
    let bucket = live.div_ceil(windows);
    let mut window = 0;
    while window < windows {
        let start = window * bucket;
        let count = if start < live {
            let rest = live - start;
            if rest < bucket { rest } else { bucket }
        } else {
            0
        };
        let base = window * ARGS_WINDOW_WORDS;
        // The billboard quad of the window.
        args.store(base + ARGS_VERTEX_COUNT, QUAD_VERTICES);
        args.store(base + ARGS_INSTANCE_COUNT, count);
        args.store(base + ARGS_FIRST_VERTEX, 0);
        args.store(base + ARGS_FIRST_INSTANCE, start);
        // The ribbon strip: two sides per history point, the same window
        // (the vertex stage collapses the particles without a trail).
        args.store(base + ARGS_TRAIL_VERTEX_COUNT, TRAIL_VERTEX_COUNT);
        args.store(base + ARGS_TRAIL_INSTANCE_COUNT, count);
        args.store(base + ARGS_TRAIL_FIRST_VERTEX, 0);
        args.store(base + ARGS_TRAIL_FIRST_INSTANCE, start);
        // The shared mesh instances of the window.
        args.store(base + ARGS_INDEX_COUNT, indices);
        args.store(base + ARGS_INDEX_INSTANCE_COUNT, count);
        args.store(base + ARGS_FIRST_INDEX, 0);
        args.store(base + ARGS_BASE_VERTEX, 0);
        args.store(base + ARGS_FIRST_INDEX_INSTANCE, start);
        window += 1;
    }
}

/// World position shifted into the uploaded camera frame.
#[inline(always)]
fn view_position(params: Params, position: Vec3) -> Vec3 {
    let (ox, oy, oz, _) = column::<{ COL_VIEW_ORIGIN }>(params);
    Vec3::new(position.x - ox, position.y - oy, position.z - oz)
}

/// Lane `ROW` of `view_proj · (x, y, z, w)` after the camera-relative shift.
#[inline(always)]
fn clip_lane<const ROW: usize>(params: Params, x: f32, y: f32, z: f32, w: f32) -> f32 {
    let viewed = view_position(params, Vec3::new(x, y, z));
    params.vec4_lane::<{ COL_VIEW_PROJ }, ROW>() * viewed.x
        + params.vec4_lane::<{ COL_VIEW_PROJ + 1 }, ROW>() * viewed.y
        + params.vec4_lane::<{ COL_VIEW_PROJ + 2 }, ROW>() * viewed.z
        + params.vec4_lane::<{ COL_VIEW_PROJ + W_COLUMN }, ROW>() * w
}

/// Lane `LANE` of `inv_view_proj · (x, y, z, 1)`.
#[inline(always)]
fn inv_lane<const LANE: usize>(params: Params, x: f32, y: f32, z: f32) -> f32 {
    params.vec4_lane::<{ COL_INV_VIEW_PROJ }, LANE>() * x
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + 1 }, LANE>() * y
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + 2 }, LANE>() * z
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + W_COLUMN }, LANE>()
}

/// `1` when `value` equals `gate`, `0` otherwise.
#[inline(always)]
fn matched(value: f32, gate: f32) -> f32 {
    if value == gate { 1.0 } else { 0.0 }
}

/// Camera basis `(right, up, forward)` of the draw, unpacked from the
/// uniform.
#[inline(always)]
fn view_basis(params: Params) -> (Vec3, Vec3, Vec3) {
    let (_, _, _, fx) = column::<{ COL_CAMERA }>(params);
    let (fy, fz, rx, ry) = column::<{ COL_FORWARD }>(params);
    let (rz, ux, uy, uz) = column::<{ COL_RIGHT }>(params);
    (
        Vec3::new(rx, ry, rz),
        Vec3::new(ux, uy, uz),
        Vec3::new(fx, fy, fz),
    )
}

/// Rotates the plane coordinates `(x, y)` by `angle` radians.
#[inline(always)]
fn rotate_plane(x: f32, y: f32, angle: f32) -> (f32, f32) {
    let c = cos(angle);
    let s = sin(angle);
    (x * c - y * s, x * s + y * c)
}

/// Rotates `offset` around the view axis by `angle`: its `(right, up)`
/// components turn, the forward component is kept.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn view_rotate(offset: Vec3, right: Vec3, up: Vec3, forward: Vec3, angle: f32) -> Vec3 {
    let along_right = offset.x * right.x + offset.y * right.y + offset.z * right.z;
    let along_up = offset.x * up.x + offset.y * up.y + offset.z * up.z;
    let along_forward = offset.x * forward.x + offset.y * forward.y + offset.z * forward.z;
    let (rotated_right, rotated_up) = rotate_plane(along_right, along_up, angle);
    Vec3::new(
        right.x * rotated_right + up.x * rotated_up + forward.x * along_forward,
        right.y * rotated_right + up.y * rotated_up + forward.y * along_forward,
        right.z * rotated_right + up.z * rotated_up + forward.z * along_forward,
    )
}

/// Adds one entry of the frame's tile table when `slot` selects it.
///
/// Branchless `select` so the LLVM-to-WGSL translator can lower it without a
/// phi/switch node, which its supported subset does not accept.
macro_rules! accumulate_tile {
    ($params:expr, $slot:expr, $index:expr, $offset_u:ident, $offset_v:ident, $scale_u:ident, $scale_v:ident) => {{
        use ornis_gpu_abi::particles::COL_TILE_TABLE;
        let (ou, ov, su, sv) = column::<{ COL_TILE_TABLE + $index }>($params);
        let weight = if $slot == $index as u32 { 1.0 } else { 0.0 };
        $offset_u += ou * weight;
        $offset_v += ov * weight;
        $scale_u += su * weight;
        $scale_v += sv * weight;
    }};
}

/// UV rectangle `(offset_u, offset_v, scale_u, scale_v)` of atlas `slot` in
/// the current frame's uniform block.
#[inline(always)]
fn tile_rect(params: Params, slot: u32) -> (f32, f32, f32, f32) {
    let mut offset_u = 0.0;
    let mut offset_v = 0.0;
    let mut scale_u = 0.0;
    let mut scale_v = 0.0;
    accumulate_tile!(params, slot, 0, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 1, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 2, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 3, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 4, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 5, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 6, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 7, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 8, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 9, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 10, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 11, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 12, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 13, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 14, offset_u, offset_v, scale_u, scale_v);
    accumulate_tile!(params, slot, 15, offset_u, offset_v, scale_u, scale_v);
    (offset_u, offset_v, scale_u, scale_v)
}

/// UV window of `particle`'s flipbook frame inside its sprite tile, applied to
/// the sprite UV `(u, v)`.
///
/// The particle carries a stable atlas slot, resolved against the *current*
/// frame's tile table, so rebuilding the atlas between frames never leaves a
/// live particle with a stale UV rectangle. The flipbook indexes cells
/// row-major within that tile (`frame % columns` is the cell column,
/// `frame / columns` its row). Texture rows run top-down like the quad's v,
/// so the cell window `(u + column) / columns, (v + row) / rows` is mapped
/// into the tile by `tile_offset + cell * tile_scale`. Without a packed atlas
/// every table entry is the identity tile `(0, 0, 1, 1)`, sampling the whole
/// bound texture exactly as before.
#[inline(always)]
fn atlas_uv(particle: Particle, params: Params, u: f32, v: f32) -> (f32, f32) {
    let frame = particle.flipbook.frame;
    let columns = particle.flipbook.columns;
    let rows = particle.flipbook.rows;
    let row = floor(frame / columns);
    let column = frame - row * columns;
    let cell_u = (u + column) / columns;
    let cell_v = (v + row) / rows;
    let (offset_u, offset_v, scale_u, scale_v) = tile_rect(params, particle.flipbook.tile_slot);
    (offset_u + cell_u * scale_u, offset_v + cell_v * scale_v)
}

/// Size of a particle the draw gates accept, `0` (a zero-area quad) for the
/// other style or blend mode.
///
/// A pipeline draws one style and, on the forward layer, one blend mode: the
/// vertex stage collapses the instances it must not draw because the indirect
/// record counts every live particle. A negative gate draws every value.
#[inline(always)]
fn gated_size(particle: Particle, size: f32, style: f32, mode: f32) -> f32 {
    let style_scale = if style == STYLE_ALL {
        1.0
    } else {
        matched(particle.style, style)
    };
    let mode_scale = if mode == STYLE_ALL {
        1.0
    } else {
        matched(particle.blend, mode)
    };
    size * style_scale * mode_scale
}

/// Curve-evaluated colour and the style/blend-gated quad scale.
#[inline(always)]
fn scaled_look(particle: Particle, params: Params) -> (f32, f32, f32, f32, f32) {
    let (style, _, mode, _) = column::<{ COL_VIEW }>(params);
    let (size, red, green, blue, alpha) = particle.look();
    let scale = gated_size(particle, size, style, mode);
    (scale, red, green, blue, alpha)
}

/// Billboard vertex stage: one camera-facing quad per particle record.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(vertex)]
pub fn vs_main(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] particles: Storage<f32, ReadOnly>,
) {
    let particle = load_draw(particles, instance_index() * RECORD_WORDS);
    let corner = vertex_index();
    let right_bit = corner & COLUMN_BIT;
    let top_bit = corner & ROW_BIT;
    let sx = if right_bit != 0 { 1.0 } else { -1.0 };
    let sy = if top_bit != 0 { 1.0 } else { -1.0 };
    let (right, up, _) = view_basis(params);
    // Draw gates: lane 0 is the style of this pipeline (billboard), lane 2 the
    // blend mode of the forward layer. Negative draws every particle.
    // One curve evaluation per vertex feeds both the quad size and the colour.
    let (scale, red, green, blue, alpha) = scaled_look(particle, params);
    // The corner turns with the particle angle around the quad centre, so a
    // textured sprite rotates; the UV stays the unrotated corner, which ties
    // the texel to the geometry that carries it.
    let (qx, qy) = rotate_plane(sx, sy, particle.angle);
    let world_x = particle.position.x + (right.x * qx + up.x * qy) * scale;
    let world_y = particle.position.y + (right.y * qx + up.y * qy) * scale;
    let world_z = particle.position.z + (right.z * qx + up.z * qy) * scale;
    vertex_position(
        clip_lane::<0>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<1>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<2>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<{ W_COLUMN }>(params, world_x, world_y, world_z, 1.0),
    );
    let (u, v) = atlas_uv(
        particle,
        params,
        sx * UV_HALF + UV_HALF,
        UV_HALF - sy * UV_HALF,
    );
    vertex_store_2::<{ UV_LOCATION }>(u, v);
    vertex_store_4::<{ COLOR_LOCATION }>(red, green, blue, alpha);
    // Third and fourth lanes: the quad's linear corner coordinates, so the
    // fragment can build the disc mask after interpolation (interpolating
    // the mask itself would average zeros). Mesh particles write the centre.
    vertex_store_4::<{ DEPTH_LOCATION }>(-particle.key, particle.blend, sx, sy);
}

/// Mesh vertex stage: the frame's shared mesh, one instance per particle,
/// scaled by the particle size, moved to its position and turned around the
/// view axis by the particle angle.
///
/// The vertex inputs mirror the g-buffer's classic layout (position at
/// location 0, UV at location 2); the particle record is indexed by the
/// instance. The varyings are the billboard stage's, so [`fs_main`] runs
/// unchanged.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(vertex)]
pub fn vs_main_mesh(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] particles: Storage<f32, ReadOnly>,
) {
    let particle = load_draw(particles, instance_index() * RECORD_WORDS);
    let (right, up, forward) = view_basis(params);
    let (scale, red, green, blue, alpha) = scaled_look(particle, params);
    let x = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, 0>();
    let y = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, 1>();
    let z = vertex_input_lane::<{ POSITION_LOCATION }, { VEC3_LANES }, 2>();
    // The instance offset turns in the view plane around the particle
    // position; its forward component is unchanged.
    let offset = Vec3::new(x * scale, y * scale, z * scale);
    let rotated = view_rotate(offset, right, up, forward, particle.angle);
    let world_x = particle.position.x + rotated.x;
    let world_y = particle.position.y + rotated.y;
    let world_z = particle.position.z + rotated.z;
    vertex_position(
        clip_lane::<0>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<1>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<2>(params, world_x, world_y, world_z, 1.0),
        clip_lane::<{ W_COLUMN }>(params, world_x, world_y, world_z, 1.0),
    );
    let input_u = vertex_input_lane::<{ UV_IN_LOCATION }, { VEC2_LANES }, 0>();
    let input_v = vertex_input_lane::<{ UV_IN_LOCATION }, { VEC2_LANES }, 1>();
    let (u, v) = atlas_uv(particle, params, input_u, input_v);
    vertex_store_2::<{ UV_LOCATION }>(u, v);
    vertex_store_4::<{ COLOR_LOCATION }>(red, green, blue, alpha);
    vertex_store_4::<{ DEPTH_LOCATION }>(-particle.key, particle.blend, 0.0, 0.0);
}

/// Ring slot of history entry `index` (0 is newest) of a trail record.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn trail_slot(head: u32, index: u32) -> u32 {
    ((head + MAX_TRAIL_POINTS - index) % MAX_TRAIL_POINTS) * TRAIL_WORDS_PER_POINT
}

/// Position of history entry `index` of `trail`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn trail_point(trail: &[f32; TRAIL_WORDS as usize], head: u32, index: u32) -> Vec3 {
    let slot = trail_slot(head, index) as usize;
    Vec3::new(trail[slot], trail[slot + 1], trail[slot + 2])
}

/// Age of history entry `index` of `trail`.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn trail_age(trail: &[f32; TRAIL_WORDS as usize], head: u32, index: u32) -> f32 {
    trail[(trail_slot(head, index) + TRAIL_AGE_LANE) as usize]
}

/// Trail vertex stage: expands one particle's bounded position history into a
/// camera-facing ribbon (triangle strip, two vertices per history point).
///
/// The history travels inside the record, so a particle keeps its trail
/// through list compaction and sorting without an identity side buffer. Strip
/// vertex `2k + side` is history entry `k`: the tangent is the chord to the
/// next older entry, the width and colour are the particle's curves at that
/// entry's recorded age, so the ribbon narrows and fades toward the tail.
/// Entries past the recorded history collapse to zero width - the indirect
/// record counts every live particle, so the stage gates instead of the
/// dispatch. The draw gate only selects the blend mode: billboard- and
/// mesh-style particles both draw their recorded history as a ribbon beside
/// their sprite or mesh head. The whole ribbon shares the particle's sort key
/// (the quads of one ribbon are not sorted against each other) and the
/// fragment stage is the sprite one, so premultiplied output keeps additive
/// and alpha blending identical to the billboard path.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(vertex)]
pub fn vs_main_trail(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 5, read_only)] particles: Storage<f32, ReadOnly>,
) {
    let base = instance_index() * RECORD_WORDS;
    let particle = load_draw(particles, base);
    let trail = load_trail(particles, base);
    let corner = vertex_index();
    let index = corner >> ENTRY_SHIFT;
    let side = corner & SIDE_BIT;
    let points = particle.trail_length;
    let count = if particle.trail_count < points {
        particle.trail_count
    } else {
        points
    };
    // A record always keeps its spawn entry; `live` guards a zeroed one.
    let live = if count > 0 { count } else { 1 };
    // Clamped in float: an integer `min(index, live - 1)` lowers to a
    // saturating subtract, which the shader subset does not have.
    let entry = clamp(index as f32, 0.0, live as f32 - 1.0) as u32;
    let present = if index < live { 1.0 } else { 0.0 };
    // The ribbon is style-independent: billboard- and mesh-style particles
    // both expand their history here. Only the forward layer's blend-mode
    // gate narrows the draw; the deferred pass uses `STYLE_ALL`.
    let (_, _, mode, _) = column::<{ COL_VIEW }>(params);
    let mode_scale = if mode == STYLE_ALL {
        1.0
    } else {
        matched(particle.blend, mode)
    };
    // A particle without a trail length draws no ribbon at all.
    let trail_scale = if points > 0 { present } else { 0.0 };
    let gate = mode_scale * trail_scale;
    // The tangent chord is clamped at the end of the history.
    let older = if entry + 1 < live { entry + 1 } else { entry };
    let point = trail_point(&trail, particle.trail_head, entry);
    let behind = trail_point(&trail, particle.trail_head, older);
    let (right, _, forward) = view_basis(params);
    let tangent = vec_unit_or(vec_sub(point, behind), forward);
    let across = vec_unit_or(vec_cross(tangent, forward), right);
    let age = trail_age(&trail, particle.trail_head, entry);
    let fraction = particle.curve_fraction(age);
    // One curve evaluation per vertex feeds both the ribbon width and colour.
    let (half_width, red, green, blue, alpha) = particle.look_at(fraction);
    let sign = if side == 0 { -1.0 } else { 1.0 };
    let world = vec_add(point, vec_scale(across, half_width * sign * gate));
    vertex_position(
        clip_lane::<0>(params, world.x, world.y, world.z, 1.0),
        clip_lane::<1>(params, world.x, world.y, world.z, 1.0),
        clip_lane::<2>(params, world.x, world.y, world.z, 1.0),
        clip_lane::<{ W_COLUMN }>(params, world.x, world.y, world.z, 1.0),
    );
    let (u, v) = atlas_uv(
        particle,
        params,
        sign * UV_HALF + UV_HALF,
        entry as f32 / live as f32,
    );
    vertex_store_2::<{ UV_LOCATION }>(u, v);
    vertex_store_4::<{ COLOR_LOCATION }>(red, green, blue, alpha);
    let (cx, cy, cz, _) = column::<{ COL_CAMERA }>(params);
    let viewed = view_position(params, point);
    let depth = -view_key(viewed, Vec3::new(cx, cy, cz), forward);
    vertex_store_4::<{ DEPTH_LOCATION }>(depth, particle.blend, sign * gate, 0.0);
}

/// Lanes of the interpolated depth varying: depth, blend, corner x, corner y.
const DEPTH_LANES: u32 = 4;
/// Lane of the quad's y corner inside that varying.
const CORNER_Y_LANE: u32 = 3;

/// Scene view depth under the fragment, from the hardware depth.
#[inline(always)]
// qual:allow(srp, max_parameters=6) reason: "one argument per fragment input: the uniform, the pixel, the raw depth and the depth size"
fn scene_depth(params: Params, x: u32, y: u32, raw: f32, width: u32, height: u32) -> f32 {
    let u = (x as f32 + PIXEL_CENTER) / width as f32;
    let v = (y as f32 + PIXEL_CENTER) / height as f32;
    let ndc_x = u * 2.0 - 1.0;
    let ndc_y = 1.0 - v * 2.0;
    let w = inv_lane::<{ W_COLUMN }>(params, ndc_x, ndc_y, raw);
    let divisor = if w > EPS { w } else { EPS };
    let world_x = inv_lane::<0>(params, ndc_x, ndc_y, raw) / divisor;
    let world_y = inv_lane::<1>(params, ndc_x, ndc_y, raw) / divisor;
    let world_z = inv_lane::<2>(params, ndc_x, ndc_y, raw) / divisor;
    let (cx, cy, cz, fx) = column::<{ COL_CAMERA }>(params);
    let (fy, fz, _, _) = column::<{ COL_FORWARD }>(params);
    (world_x - cx) * fx + (world_y - cy) * fy + (world_z - cz) * fz
}

/// Soft-particle fade of a sprite at `particle_depth` against the scene.
///
/// `1` while the sprite is in front of the surface (or over the background),
/// ramping to `0` over the emitter's soft distance as the surface comes
/// closer than the sprite: the sprite dissolves into the intersection instead
/// of ending at a hard edge.
#[inline(always)]
// qual:allow(srp, max_parameters=7) reason: "one argument per fragment input: the uniform, the pixel, the raw depth, the depth size and the sprite depth"
fn soft_fade(
    params: Params,
    x: u32,
    y: u32,
    raw: f32,
    width: u32,
    height: u32,
    particle_depth: f32,
) -> f32 {
    let (_, _, _, soft) = column::<{ COL_GRAVITY }>(params);
    let (_, _, _, clear) = column::<{ COL_WIND }>(params);
    let background = if clear < UV_HALF {
        raw <= 0.0
    } else {
        raw >= clear
    };
    if background {
        1.0
    } else {
        let surface = scene_depth(params, x, y, raw, width, height);
        let inverse = if soft > 0.0 { 1.0 / soft } else { HUGE };
        clamp((surface - particle_depth) * inverse, 0.0, 1.0)
    }
}

/// Billboarding fragment stage: textured radial sprite, age colour and soft
/// depth fade.
///
/// The base-colour texture modulates the sprite (RGBA): an untextured host
/// binds a white 1x1 view, so the plain radial disc stays bit-identical.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(fragment)]
pub fn fs_main(
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(depth_texture_2d, group = 0, binding = 6)] depth: DepthTexture2d,
    #[gpu(texture_2d, group = 0, binding = 7)] sprite: Texture2d,
    #[gpu(sampler, group = 0, binding = 8)] sprite_sampler: Sampler,
) {
    let u = fragment_input_lane::<{ UV_LOCATION }, 2, 0>();
    let v = fragment_input_lane::<{ UV_LOCATION }, 2, 1>();
    let red = fragment_input_lane::<{ COLOR_LOCATION }, { COLOR_LANES }, 0>();
    let green = fragment_input_lane::<{ COLOR_LOCATION }, { COLOR_LANES }, 1>();
    let blue = fragment_input_lane::<{ COLOR_LOCATION }, { COLOR_LANES }, 2>();
    let alpha = fragment_input_lane::<{ COLOR_LOCATION }, { COLOR_LANES }, { ALPHA_LANE }>();
    let tex_r = sprite.sample_lane::<0, { SPRITE_SAMPLER }, 0>(sprite_sampler, u, v);
    let tex_g = sprite.sample_lane::<0, { SPRITE_SAMPLER }, 1>(sprite_sampler, u, v);
    let tex_b = sprite.sample_lane::<0, { SPRITE_SAMPLER }, 2>(sprite_sampler, u, v);
    let tex_a = sprite.sample_lane::<0, { SPRITE_SAMPLER }, { ALPHA_LANE }>(sprite_sampler, u, v);
    let particle_depth = fragment_input_lane::<{ DEPTH_LOCATION }, { DEPTH_LANES }, 0>();
    let blend = fragment_input_lane::<{ DEPTH_LOCATION }, { DEPTH_LANES }, 1>();
    let rx = fragment_input_lane::<{ DEPTH_LOCATION }, { DEPTH_LANES }, 2>();
    let ry = fragment_input_lane::<{ DEPTH_LOCATION }, { DEPTH_LANES }, { CORNER_Y_LANE }>();
    let radial = 1.0 - clamp(rx * rx + ry * ry, 0.0, 1.0);
    let width = depth.width() as u32;
    let height = depth.height() as u32;
    let px = fragment_position_lane::<0>();
    let py = fragment_position_lane::<1>();
    let x = if px < width as f32 {
        px as u32
    } else {
        width - 1
    };
    let y = if py < height as f32 {
        py as u32
    } else {
        height - 1
    };
    let raw = depth.load_at_sample(x, y, fragment_sample_index());
    let fade = soft_fade(params, x, y, raw, width, height, particle_depth);
    let coverage = alpha * tex_a * radial * fade;
    fragment_store_at::<0>(
        red * tex_r * coverage,
        green * tex_g * coverage,
        blue * tex_b * coverage,
        coverage * blend,
    );
}
