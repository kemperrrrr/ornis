// qual:allow(srp, file_length=625) reason: "one kernel module: spawn, simulate, the force field, the depth collision and its normal reconstruction"
// qual:allow(srp, max_independent_clusters=9) reason: "the collision helpers (projection, world tap, neighbour pick, surface depth and normal) are one reconstruction, split only for the translator; the field helpers and the curve unpack are separate small formulas"
//! Spawn and simulate kernels.
//!
//! The simulate dispatch integrates the source list and appends the survivors
//! through the destination counter, which afterwards holds exactly the
//! survivor count (only their order in the list is not deterministic). Spawn
//! dispatches do not touch that counter: each computes its slot as
//! `base + spawn_offset + id`, where `base` is the survivor count read from
//! the counter (an atomic add of zero) and `spawn_offset` is the CPU-side
//! cumulative spawn count of the previous emitters of the frame. A record is
//! only written when its slot is inside the buffer, so a saturated list keeps
//! a deterministic prefix: every survivor, then the spawns in (emitter,
//! birth) order. The args kernel publishes the clamped live count.
//!
//! The simulate kernel also resolves the frame's depth collision (kill or
//! bounce) against the scene depth buffer, then the bounded analytic physics
//! colliders, after the integration step, and appends a death or collision
//! entry to the event ring (see [`crate::events`]). When both paths see the
//! same body, the analytic pass keeps the outward velocity the depth bounce
//! produced.
//!
//! The per-particle math lives in [`spawn_particle`]
//! and [`integrate_particle`], which the host
//! reference calls too.

use ornis_gpu_abi::particles::COL_ANGULAR;
use ornis_gpu_abi::particles::COL_CAMERA;
use ornis_gpu_abi::particles::COL_COLLIDERS;
use ornis_gpu_abi::particles::COL_COLLISION;
use ornis_gpu_abi::particles::COL_COLOR_END;
use ornis_gpu_abi::particles::COL_COLOR_START;
use ornis_gpu_abi::particles::COL_CURVE;
use ornis_gpu_abi::particles::COL_CURVE_KEY;
use ornis_gpu_abi::particles::COL_EMIT;
use ornis_gpu_abi::particles::COL_FIELD;
use ornis_gpu_abi::particles::COL_FIELD_PARAMS;
use ornis_gpu_abi::particles::COL_FLIPBOOK;
use ornis_gpu_abi::particles::COL_FLIPBOOK_MODE;
use ornis_gpu_abi::particles::COL_FORWARD;
use ornis_gpu_abi::particles::COL_FRAME;
use ornis_gpu_abi::particles::COL_GRAVITY;
use ornis_gpu_abi::particles::COL_INV_VIEW_PROJ;
use ornis_gpu_abi::particles::COL_LIST;
use ornis_gpu_abi::particles::COL_ORIGIN;
use ornis_gpu_abi::particles::COL_SHAPE;
use ornis_gpu_abi::particles::COL_SPAWN;
use ornis_gpu_abi::particles::COL_SPEED;
use ornis_gpu_abi::particles::COL_STEP;
use ornis_gpu_abi::particles::COL_TILE;
use ornis_gpu_abi::particles::COL_TRAIL;
use ornis_gpu_abi::particles::COL_VIEW;
use ornis_gpu_abi::particles::COL_VIEW_ORIGIN;
use ornis_gpu_abi::particles::COL_VIEW_PROJ;
use ornis_gpu_abi::particles::COL_WIND;
use ornis_gpu_abi::particles::COLLISION_KILL;
use ornis_gpu_abi::particles::COLLISION_NONE;
use ornis_gpu_abi::particles::CURVE_KEY_COLUMNS;
use ornis_gpu_abi::particles::EVENT_COLLISION;
use ornis_gpu_abi::particles::EVENT_DEATH;
use ornis_gpu_abi::particles::FIELD_ATTRACTOR;
use ornis_gpu_abi::particles::FIELD_TURBULENCE;
use ornis_gpu_abi::particles::MAX_BOUNCE_CORRECTION;
use ornis_gpu_abi::particles::MAX_COLLIDERS;
use ornis_gpu_abi::particles::MIN_FIELD_DISTANCE2;
use ornis_gpu_abi::particles::MIN_NORMAL_LEN2;
use ornis_gpu_abi::particles::QUERY_COUNTER;
use ornis_gpu_abi::particles::RECORD_WORDS;
use ornis_gpu_abi::particles::WORKGROUP_SIZE;
use ornis_gpu_shader::AtomicU32;
use ornis_gpu_shader::DepthTexture2d;
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::ReadWrite;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Vec3;
use ornis_gpu_shader::abs;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::sqrt;

use crate::Curve;
use crate::CurveKey;
use crate::Params;
use crate::Particle;
use crate::ParticleParams;
use crate::SpawnDesc;
use crate::StepDesc;
use crate::ZERO;
use crate::collide::CollisionDesc;
use crate::collide::ViewDesc;
use crate::collide::collide_bodies;
use crate::column;
use crate::events::push_event;
use crate::integrate_particle;
use crate::record::load_src;
use crate::record::store_dst;
use crate::spawn_particle;
use crate::vec_add;
use crate::vec_cross;
use crate::vec_dot;
use crate::vec_scale;
use crate::vec_sub;
use crate::view_key;
use ornis_gpu_shader::Uniform;

/// Largest homogeneous divisor the depth reconstruction accepts.
const EPS: f32 = 1.0e-6;
/// Half of the NDC span, to map NDC to `[0, 1]`.
const HALF: f32 = 0.5;
/// Offset from a texel index to its centre.
const PIXEL_CENTER: f32 = 0.5;
/// `w` lane of a homogeneous vector, and of the matrix column holding it.
const W_LANE: usize = 3;
/// Returned by [`surface_under`] when there is no scene surface under the
/// particle (outside the camera, or over the depth clear).
const NO_SURFACE: f32 = -1.0;
/// Sample of the depth texture a compute dispatch reads: no fragment sample
/// index exists, so sample 0 is correct for the 1x and the multisampled build.
const DEPTH_SAMPLE: u32 = 0;

/// The force field of one frame, unpacked from the parameter uniform.
#[derive(Clone, Copy)]
pub struct FieldDesc {
    /// [`FIELD_NONE`](ornis_gpu_abi::particles::FIELD_NONE),
    /// [`FIELD_ATTRACTOR`] or [`FIELD_TURBULENCE`].
    pub kind: u32,
    /// World-space centre of the field.
    pub center: Vec3,
    /// Attractor pull or turbulence amplitude.
    pub strength: f32,
    /// Attractor falloff radius, in world units.
    pub radius: f32,
    /// Turbulence spatial frequency, in cycles per world unit.
    pub frequency: f32,
    /// Turbulence octave count (clamped by the kernel).
    pub octaves: u32,
    /// Whole lattice cells of the evolution shift, as wrapping `u32` bits
    /// matching the lattice hash.
    pub evolution_cell: u32,
}

/// Acceleration of the force field at `position` for the fractional part
/// `time` of the evolution shift (see [`crate::StepDesc::evolution_fraction`]).
///
/// [`FIELD_NONE`](ornis_gpu_abi::particles::FIELD_NONE) adds nothing; an
/// attractor pulls toward its centre and turbulence curls a gradient-noise
/// potential, both falling off with distance so the field stays local.
#[inline(always)]
pub fn field_acceleration_at(position: Vec3, field: FieldDesc, time: f32) -> Vec3 {
    if field.kind == FIELD_ATTRACTOR {
        return attractor(position, field);
    }
    if field.kind == FIELD_TURBULENCE {
        return turbulence(position, field, time);
    }
    ZERO
}

/// Attractor pull: direction to the centre scaled by the distance falloff.
///
/// The pull is `strength / (1 + d²/radius²)` and zero inside
/// [`MIN_FIELD_DISTANCE2`], where the direction is undefined.
#[inline(always)]
fn attractor(position: Vec3, field: FieldDesc) -> Vec3 {
    let offset = vec_sub(field.center, position);
    let distance2 = vec_dot(offset, offset);
    if distance2 <= MIN_FIELD_DISTANCE2 {
        return ZERO;
    }
    let radius2 = field.radius * field.radius;
    let falloff = 1.0 / (1.0 + distance2 / radius2);
    let inverse = 1.0 / sqrt(distance2);
    vec_scale(offset, field.strength * falloff * inverse)
}

/// Turbulence: divergence-free curl noise of a gradient-noise vector
/// potential around the field centre, damped by distance so the field is
/// local (`1 / (1 + d²·frequency²)`).
#[inline(always)]
fn turbulence(position: Vec3, field: FieldDesc, time: f32) -> Vec3 {
    let offset = vec_sub(position, field.center);
    crate::curl_noise::turbulence(
        offset,
        field.strength,
        field.frequency,
        field.octaves,
        time,
        field.evolution_cell,
    )
}

/// The destination counter word of the ping-pong pair.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn write_word(params: Params) -> u32 {
    let (_, counter_write, _, _) = column::<{ COL_LIST }>(params);
    counter_write as u32
}

/// The source counter word: the other half of the ping-pong pair.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn read_word(params: Params) -> u32 {
    let write = write_word(params);
    if write == 0 { 1 } else { 0 }
}

/// List capacity in records.
#[inline(always)]
fn capacity(params: Params) -> u32 {
    let (capacity, _, _, _) = column::<{ COL_LIST }>(params);
    capacity as u32
}

/// Active collider count of the recording, clamped to the buffer budget.
///
/// The uniform is host data: the declared count is clamped by the buffer's
/// advertised capacity and by [`MAX_COLLIDERS`], so a corrupt lane can never
/// walk past the uploaded storage.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn collider_budget(params: Params) -> u32 {
    let (declared_lane, max_lane, _, _) = column::<{ COL_COLLIDERS }>(params);
    let declared = declared_lane as u32;
    let max_colliders = max_lane as u32;
    let capped = if max_colliders < MAX_COLLIDERS {
        max_colliders
    } else {
        MAX_COLLIDERS
    };
    if declared < capped { declared } else { capped }
}

/// Camera eye and forward axis, the pair the sort key needs.
#[inline(always)]
fn camera_axes(params: Params) -> (Vec3, Vec3) {
    let (cx, cy, cz, fx) = column::<{ COL_CAMERA }>(params);
    let (fy, fz, _, _) = column::<{ COL_FORWARD }>(params);
    (Vec3::new(cx, cy, cz), Vec3::new(fx, fy, fz))
}

/// World position shifted into the uploaded camera frame.
#[inline(always)]
fn view_position(params: Params, position: Vec3) -> Vec3 {
    let (ox, oy, oz, _) = column::<{ COL_VIEW_ORIGIN }>(params);
    Vec3::new(position.x - ox, position.y - oy, position.z - oz)
}

/// Depth the scene pass cleared to, uploaded in `wind.w`.
#[inline(always)]
fn depth_clear(params: Params) -> f32 {
    let (_, _, _, clear) = column::<{ COL_WIND }>(params);
    clear
}

/// Whether `raw` belongs to a surface under the uploaded clear value.
#[inline(always)]
fn is_surface(params: Params, raw: f32) -> bool {
    let clear = depth_clear(params);
    if clear < HALF { raw > 0.0 } else { raw < clear }
}

/// Lane `ROW` of `view_proj · (x, y, z, w)`.
#[inline(always)]
fn clip_lane<const ROW: usize>(params: Params, x: f32, y: f32, z: f32, w: f32) -> f32 {
    params.vec4_lane::<{ COL_VIEW_PROJ }, ROW>() * x
        + params.vec4_lane::<{ COL_VIEW_PROJ + 1 }, ROW>() * y
        + params.vec4_lane::<{ COL_VIEW_PROJ + 2 }, ROW>() * z
        + params.vec4_lane::<{ COL_VIEW_PROJ + W_LANE }, ROW>() * w
}

/// Lane `LANE` of `inv_view_proj · (x, y, z, 1)`.
#[inline(always)]
fn inv_lane<const LANE: usize>(params: Params, x: f32, y: f32, z: f32) -> f32 {
    params.vec4_lane::<{ COL_INV_VIEW_PROJ }, LANE>() * x
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + 1 }, LANE>() * y
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + 2 }, LANE>() * z
        + params.vec4_lane::<{ COL_INV_VIEW_PROJ + W_LANE }, LANE>()
}

/// View depth of `position`: its distance along the camera forward axis.
#[inline(always)]
fn view_depth(params: Params, position: Vec3) -> f32 {
    let (camera, forward) = camera_axes(params);
    vec_dot(vec_sub(position, camera), forward)
}

/// Texel index of `value` on an axis of `size` texels.
#[inline(always)]
fn pixel_index(value: f32, size: u32) -> u32 {
    if size == 0 {
        return 0;
    }
    if value <= 0.0 {
        return 0;
    }
    if value < size as f32 {
        return value as u32;
    }
    size - 1
}

/// Inverse homogeneous divisor of clip `w`: `0` when the position is behind
/// the camera or degenerate (the zero also maps a NaN `w` here).
#[inline(always)]
fn clip_inverse(w: f32) -> f32 {
    if w > EPS { 1.0 / w } else { 0.0 }
}

/// Texel column of NDC `x` on a depth buffer `size` texels wide.
#[inline(always)]
fn pixel_x(ndc: f32, size: u32) -> u32 {
    pixel_index((ndc * HALF + HALF) * size as f32, size)
}

/// Texel row of NDC `y` on a depth buffer `size` texels high (rows run
/// top-down, NDC y runs bottom-up).
#[inline(always)]
fn pixel_y(ndc: f32, size: u32) -> u32 {
    pixel_index((HALF - ndc * HALF) * size as f32, size)
}

/// Projection of `position` on the depth buffer:
/// `(inverse w, ndc x, ndc y, texel x, texel y)`.
///
/// `inverse` is `0` when the position is behind the camera or the clip is
/// non-finite; the texel pair is then the clamped fallback and must not be
/// read as the particle's pixel.
#[inline(always)]
fn project_pixel(
    params: Params,
    depth: DepthTexture2d<0, 6>,
    position: Vec3,
) -> (f32, f32, f32, u32, u32) {
    let viewed = view_position(params, position);
    let clip_x = clip_lane::<0>(params, viewed.x, viewed.y, viewed.z, 1.0);
    let clip_y = clip_lane::<1>(params, viewed.x, viewed.y, viewed.z, 1.0);
    let clip_w = clip_lane::<{ W_LANE }>(params, viewed.x, viewed.y, viewed.z, 1.0);
    let inverse = clip_inverse(clip_w);
    let ndc_x = clip_x * inverse;
    let ndc_y = clip_y * inverse;
    let width = depth.width() as u32;
    let height = depth.height() as u32;
    (
        inverse,
        ndc_x,
        ndc_y,
        pixel_x(ndc_x, width),
        pixel_y(ndc_y, height),
    )
}

/// World position of texel `(x, y)` at hardware depth `raw`.
#[inline(always)]
fn world_at(params: Params, depth: DepthTexture2d<0, 6>, x: u32, y: u32, raw: f32) -> Vec3 {
    let width = depth.width() as f32;
    let height = depth.height() as f32;
    let ndc_x = (x as f32 + PIXEL_CENTER) / width * 2.0 - 1.0;
    let ndc_y = 1.0 - (y as f32 + PIXEL_CENTER) / height * 2.0;
    let w = inv_lane::<{ W_LANE }>(params, ndc_x, ndc_y, raw);
    let divisor = if w > EPS { w } else { EPS };
    Vec3::new(
        inv_lane::<0>(params, ndc_x, ndc_y, raw) / divisor,
        inv_lane::<1>(params, ndc_x, ndc_y, raw) / divisor,
        inv_lane::<2>(params, ndc_x, ndc_y, raw) / divisor,
    )
}

/// Unit vector of `value`, or `fallback` when it is shorter than
/// [`MIN_NORMAL_LEN2`].
#[inline(always)]
fn unit_or(value: Vec3, fallback: Vec3) -> Vec3 {
    let length2 = value.x * value.x + value.y * value.y + value.z * value.z;
    if length2 > MIN_NORMAL_LEN2 {
        let inverse = 1.0 / sqrt(length2);
        Vec3::new(value.x * inverse, value.y * inverse, value.z * inverse)
    } else {
        fallback
    }
}

/// One axis of the normal taps: `(neighbour index, raw depth, weight)`.
///
/// The side closer to `centre` wins between two surfaces; a side on the depth
/// clear is dropped (weight `0`) and a real surface beats the background, so a
/// silhouette does not tilt the normal. `along_x` picks which coordinate of the
/// depth load is the varying one.
#[inline(always)]
// qual:allow(srp, max_parameters=6) reason: "one argument per tap input: the depth, the two candidate coordinates, the centre depth and the axis"
fn neighbour(
    params: Params,
    depth: DepthTexture2d<0, 6>,
    low: u32,
    high: u32,
    row: u32,
    centre: f32,
    along_x: bool,
) -> (u32, f32, f32) {
    let low_raw = if along_x {
        depth.load_at_sample(low, row, DEPTH_SAMPLE)
    } else {
        depth.load_at_sample(row, low, DEPTH_SAMPLE)
    };
    let high_raw = if along_x {
        depth.load_at_sample(high, row, DEPTH_SAMPLE)
    } else {
        depth.load_at_sample(row, high, DEPTH_SAMPLE)
    };
    let prefer_low = abs(low_raw - centre) < abs(high_raw - centre);
    let low_surface = is_surface(params, low_raw);
    let high_surface = is_surface(params, high_raw);
    let low_wins = if low_surface { prefer_low } else { false };
    let use_low = if high_surface { low_wins } else { low_surface };
    let index = if use_low { low } else { high };
    let raw = if use_low { low_raw } else { high_raw };
    let keep = if is_surface(params, raw) { 1.0 } else { 0.0 };
    (index, raw, keep)
}

/// World-space unit normal of the scene surface under `position`.
///
/// The centre texel and one neighbour per axis are unprojected through
/// `inv_view_proj`; the cross product of the two world-space tangents is the
/// geometric normal. A neighbour on the depth clear is ignored and the side
/// with the smaller depth jump wins (see [`neighbour`]). Degenerate taps
/// (background, parallel planes) fall back to the forward axis; the caller
/// orients the result.
#[inline(always)]
fn surface_normal(params: Params, depth: DepthTexture2d<0, 6>, position: Vec3) -> Vec3 {
    let (_, forward) = camera_axes(params);
    let (inverse, _, _, x, y) = project_pixel(params, depth, position);
    if inverse == 0.0 {
        return forward;
    }
    let width = depth.width() as u32;
    let height = depth.height() as u32;
    let centre = depth.load_at_sample(x, y, DEPTH_SAMPLE);
    if !is_surface(params, centre) {
        return forward;
    }
    let left_x = f32::max(x as f32 - 1.0, 0.0) as u32;
    let right_x = f32::min(x as f32 + 1.0, width as f32 - 1.0) as u32;
    let up_y = f32::max(y as f32 - 1.0, 0.0) as u32;
    let down_y = f32::min(y as f32 + 1.0, height as f32 - 1.0) as u32;
    let (side_x, side_raw, keep_x) = neighbour(params, depth, left_x, right_x, y, centre, true);
    let (side_y, down_raw, keep_y) = neighbour(params, depth, up_y, down_y, x, centre, false);
    let origin = world_at(params, depth, x, y, centre);
    let side = world_at(params, depth, side_x, y, side_raw);
    let down = world_at(params, depth, x, side_y, down_raw);
    let tangent_x = vec_scale(vec_sub(side, origin), keep_x);
    let tangent_y = vec_scale(vec_sub(down, origin), keep_y);
    unit_or(vec_cross(tangent_x, tangent_y), forward)
}

/// Surface view depth under `position`, or [`NO_SURFACE`] when the particle
/// projects outside the camera or its pixel is at the depth clear.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn surface_under(params: Params, depth: DepthTexture2d<0, 6>, position: Vec3) -> f32 {
    let (inverse, ndc_x, ndc_y, x, y) = project_pixel(params, depth, position);
    // `w > EPS` is false for NaN, so a non-finite clip simply reads as no
    // surface instead of flowing into the pixel index.
    if inverse == 0.0 {
        return NO_SURFACE;
    }
    let raw = depth.load_at_sample(x, y, DEPTH_SAMPLE);
    if !is_surface(params, raw) {
        return NO_SURFACE;
    }
    let surface_w = inv_lane::<{ W_LANE }>(params, ndc_x, ndc_y, raw);
    let divisor = if surface_w > EPS { surface_w } else { EPS };
    view_depth(
        params,
        Vec3::new(
            inv_lane::<0>(params, ndc_x, ndc_y, raw) / divisor,
            inv_lane::<1>(params, ndc_x, ndc_y, raw) / divisor,
            inv_lane::<2>(params, ndc_x, ndc_y, raw) / divisor,
        ),
    )
}

/// The scene surface the particle is behind: the positive view depth of the
/// surface under it, or [`NO_SURFACE`] when it does not collide.
///
/// A particle collides when the frame's mode is not
/// [`COLLISION_NONE`](ornis_gpu_abi::particles::COLLISION_NONE), it projects
/// onto a real surface and lies behind it. The simulate entry computes it once
/// and hands it to [`collide_particle`], so an event can say whether the
/// particle hit without a second depth read.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn collision_surface(particle: Particle, params: Params, depth: DepthTexture2d<0, 6>) -> f32 {
    let (mode, _, _, _) = column::<{ COL_COLLISION }>(params);
    if mode == COLLISION_NONE as f32 {
        return NO_SURFACE;
    }
    let surface = surface_under(params, depth, particle.position);
    if surface <= 0.0 {
        return NO_SURFACE;
    }
    let depth_value = view_depth(params, view_position(params, particle.position));
    if depth_value <= surface {
        return NO_SURFACE;
    }
    surface
}

/// Applies the frame's collision mode to `particle` against the surface at
/// `surface` (see [`collision_surface`]): kills it behind the surface, or
/// bounces it back off the surface normal with the restitution and friction
/// factors.
///
/// The bounce normal comes from the depth neighbours ([`surface_normal`]),
/// oriented toward the camera (the visible side of the surface). The
/// penetration is the view-depth excess projected onto that normal, so an
/// oblique surface is pushed out by the distance that actually separates the
/// particle from its plane. The reflection keeps the tangential velocity
/// (damped by friction) and mirrors the incoming normal velocity by
/// restitution.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
fn collide_particle(
    particle: Particle,
    params: Params,
    depth: DepthTexture2d<0, 6>,
    surface: f32,
) -> Particle {
    let (mode, restitution, friction, _) = column::<{ COL_COLLISION }>(params);
    if surface <= 0.0 {
        return particle;
    }
    if mode == COLLISION_KILL as f32 {
        // Kill: the survivor check (`age < lifetime`) drops the particle.
        return particle.with_motion(
            particle.position,
            particle.velocity,
            particle.age,
            particle.key,
        );
    }
    let (camera, forward) = camera_axes(params);
    let depth_value = view_depth(params, view_position(params, particle.position));
    let recovered = surface_normal(params, depth, particle.position);
    let facing = vec_dot(recovered, forward);
    let normal = if facing > 0.0 {
        vec_scale(recovered, -1.0)
    } else {
        recovered
    };
    // The view-depth excess is the normal separation times `cos`: the
    // particle and the surface point lie on one view ray.
    let cos = vec_dot(forward, normal);
    let signed = (depth_value - surface) * cos;
    let penetration = if signed < 0.0 { -signed } else { 0.0 };
    let correction = if penetration < MAX_BOUNCE_CORRECTION {
        penetration
    } else {
        MAX_BOUNCE_CORRECTION
    };
    let position = vec_add(particle.position, vec_scale(normal, correction));
    let along = vec_dot(particle.velocity, normal);
    // Only the velocity into the surface reflects; `along < 0` is incoming
    // with the normal facing the camera.
    let push = if along < 0.0 { along } else { 0.0 };
    let tangent = vec_sub(particle.velocity, vec_scale(normal, along));
    let velocity = vec_sub(
        vec_scale(tangent, 1.0 - friction),
        vec_scale(normal, push * restitution),
    );
    particle.with_motion(
        position,
        velocity,
        particle.lifetime,
        view_key(view_position(params, position), camera, forward),
    )
}

/// Reads one live record, integrates it, resolves the depth collision,
/// records an event when it died or hit and appends it while it is alive.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
// qual:allow(srp, max_parameters=7) reason: "one parameter per binding the simulate entry declares; `#[gpu_entry]` strips the zero-sized resources, so the compiled entry is `cs_main_simulate(i32)`"
// qual:allow(srp, max_parameters=8) reason: "compute entry point: invocation id plus one parameter per shader binding"
#[allow(clippy::too_many_arguments)]
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_simulate(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] src: Storage<f32, ReadOnly>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 9)] events: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 10, read_only)] colliders: Storage<f32, ReadOnly>,
    #[gpu(depth_texture_2d, group = 0, binding = 6)] depth: DepthTexture2d,
) {
    let (dt, _, _, _) = column::<{ COL_FRAME }>(params);
    let (gx, gy, gz, _) = column::<{ COL_GRAVITY }>(params);
    let (wx, wy, wz, _) = column::<{ COL_WIND }>(params);
    let (drag, _, _, _) = column::<{ COL_STEP }>(params);
    let (field_kind, field_x, field_y, field_z) = column::<{ COL_FIELD }>(params);
    let (field_strength, field_radius, field_frequency, _) = column::<{ COL_FIELD_PARAMS }>(params);
    let (_, _, evolution_fraction, evolution_cell) = column::<{ COL_ANGULAR }>(params);
    let (collision_mode, restitution, friction, _) = column::<{ COL_COLLISION }>(params);
    let collider_count = collider_budget(params);
    let (camera, forward) = camera_axes(params);
    let count = counters.atomic_add(read_word(params), 0);
    let limit = capacity(params);
    let live = if count < limit { count } else { limit };
    // Each survivor reserves the next destination slot; when this dispatch
    // finishes the destination counter is exactly the survivor count, which
    // the spawn dispatches read as their base.
    if id < live {
        let previous = load_src(src, id * RECORD_WORDS);
        let step = StepDesc {
            dt,
            gravity: Vec3::new(gx, gy, gz),
            wind: Vec3::new(wx, wy, wz),
            drag,
            field: FieldDesc {
                kind: field_kind as u32,
                center: Vec3::new(field_x, field_y, field_z),
                strength: field_strength,
                radius: field_radius,
                frequency: field_frequency,
                octaves: field_radius as u32,
                evolution_cell: f32::to_bits(evolution_cell),
            },
            camera,
            forward,
            evolution_fraction,
        };
        let next = integrate_particle(previous, step);
        // Whether the lifetime ran out before the collision response: the
        // response is what turns a kill into a death (it sets the lifetime to
        // the age), so the pre-collision state is what tells an age expiry
        // from a kill.
        let expired = next.age >= next.lifetime;
        let surface = collision_surface(next, params, depth);
        let collided = collide_particle(next, params, depth, surface);
        let body = collide_bodies(
            collided,
            colliders,
            collider_count,
            CollisionDesc {
                mode: collision_mode as u32,
                restitution,
                friction,
            },
            ViewDesc { camera, forward },
        );
        // One atomic per workgroup instead of per particle: lane 0 adds the
        // collider tests of the whole group, the number of walking threads
        // (`walked`, capped by the live count) times the collider count. The
        // clear dispatch zeroed the word, so the frame total stays exact.
        // No tests run without a response mode (the collider walk is
        // skipped); the mask needs the workgroup size to be a power of two.
        let lane = id & (WORKGROUP_SIZE - 1);
        if lane == 0 && collision_mode != COLLISION_NONE as f32 && collider_count > 0 {
            let remaining = live - (id - lane);
            let walked = if remaining < WORKGROUP_SIZE {
                remaining
            } else {
                WORKGROUP_SIZE
            };
            counters.atomic_add(QUERY_COUNTER, walked * collider_count);
        }
        // The history records the resolved position: a bounced particle's
        // newest entry is where it is drawn, not the pre-collision point.
        let mut resolved = body.particle;
        resolved.key = view_key(view_position(params, resolved.position), camera, forward);
        let bounced = crate::push_trail(resolved);
        let hit = surface > 0.0 || body.hit > 0.0;
        if bounced.age < bounced.lifetime {
            // A bounce that survived is still a collision event.
            if hit {
                push_event(EVENT_COLLISION, bounced, params, events, counters);
            }
            let slot = counters.atomic_add(write_word(params), 1);
            if slot < limit {
                store_dst(dst, slot * RECORD_WORDS, bounced);
            }
        } else {
            // Lifetime first: a particle whose lifetime ran out is a death
            // even when it also hit a surface or collider this step (a bounce
            // keeps the lifetime), so only a collision kill is a collision.
            // Two calls with a literal kind instead of one select: the
            // translator rejects the `uitofp i1` LLVM folds a select of
            // `0`/`1` into.
            if hit && !expired {
                push_event(EVENT_COLLISION, bounced, params, events, counters);
            } else {
                push_event(EVENT_DEATH, bounced, params, events, counters);
            }
        }
    }
}

/// Column offset of the second interior curve key from [`COL_CURVE_KEY`].
const KEY1_COLUMN: usize = CURVE_KEY_COLUMNS;
/// Column offset of the third interior curve key from [`COL_CURVE_KEY`].
const KEY2_COLUMN: usize = KEY1_COLUMN + CURVE_KEY_COLUMNS;
/// Column offset of the fourth interior curve key from [`COL_CURVE_KEY`].
const KEY3_COLUMN: usize = KEY2_COLUMN + CURVE_KEY_COLUMNS;

/// The interior curve keys of a spawn block: the count and the four keys, two
/// `vec4` columns each (`(time, size, red, green)`, `(blue, alpha, ·, ·)`).
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
// qual:allow(dry, boilerplate) reason: "the key columns are a fixed unrolled sequence: the translator has no arrays or generics to loop over them"
fn curve_from_params(params: Params) -> Curve {
    let (count, _, _, _) = column::<{ COL_CURVE }>(params);
    let (k0_time, k0_size, k0_red, k0_green) = column::<{ COL_CURVE_KEY }>(params);
    let (k0_blue, k0_alpha, _, _) = column::<{ COL_CURVE_KEY + 1 }>(params);
    let (k1_time, k1_size, k1_red, k1_green) = column::<{ COL_CURVE_KEY + KEY1_COLUMN }>(params);
    let (k1_blue, k1_alpha, _, _) = column::<{ COL_CURVE_KEY + KEY1_COLUMN + 1 }>(params);
    let (k2_time, k2_size, k2_red, k2_green) = column::<{ COL_CURVE_KEY + KEY2_COLUMN }>(params);
    let (k2_blue, k2_alpha, _, _) = column::<{ COL_CURVE_KEY + KEY2_COLUMN + 1 }>(params);
    let (k3_time, k3_size, k3_red, k3_green) = column::<{ COL_CURVE_KEY + KEY3_COLUMN }>(params);
    let (k3_blue, k3_alpha, _, _) = column::<{ COL_CURVE_KEY + KEY3_COLUMN + 1 }>(params);
    Curve {
        count,
        key0: CurveKey {
            time: k0_time,
            size: k0_size,
            red: k0_red,
            green: k0_green,
            blue: k0_blue,
            alpha: k0_alpha,
        },
        key1: CurveKey {
            time: k1_time,
            size: k1_size,
            red: k1_red,
            green: k1_green,
            blue: k1_blue,
            alpha: k1_alpha,
        },
        key2: CurveKey {
            time: k2_time,
            size: k2_size,
            red: k2_red,
            green: k2_green,
            blue: k2_blue,
            alpha: k2_alpha,
        },
        key3: CurveKey {
            time: k3_time,
            size: k3_size,
            red: k3_red,
            green: k3_green,
            blue: k3_blue,
            alpha: k3_alpha,
        },
    }
}

/// The spawn fields of one emitter block, with `origin`, `seed` and `owner`
/// overridden.
///
/// The spawn kernel passes the block's own origin, seed and owner; the
/// sub-emitter kernel passes the event's position, the event-derived seed and
/// the child owner, so both spawns share one unpack.
#[inline(always)]
// qual:allow(test_quality, untested) reason: "shader helper: it runs only in the GPU module; the device gate in ornis-render executes the lowered WGSL"
pub fn spawn_desc(params: Params, origin: Vec3, seed: u32, owner: u32) -> SpawnDesc {
    let (ex, ey, ez, shape) = column::<{ COL_SHAPE }>(params);
    let (dx, dy, dz, _) = column::<{ COL_EMIT }>(params);
    let (speed_min, speed_max, size_start, size_end) = column::<{ COL_SPEED }>(params);
    let (_, lifetime_min, lifetime_max, spread_cos) = column::<{ COL_STEP }>(params);
    let (red, green, blue, alpha) = column::<{ COL_COLOR_START }>(params);
    let (end_red, end_green, end_blue, end_alpha) = column::<{ COL_COLOR_END }>(params);
    let (style, _, _, blend) = column::<{ COL_VIEW }>(params);
    let (angular_min, angular_max, _, _) = column::<{ COL_ANGULAR }>(params);
    let (frame_rate, frame_count, atlas_columns, atlas_rows) = column::<{ COL_FLIPBOOK }>(params);
    let (frame_mode, _, _, _) = column::<{ COL_FLIPBOOK_MODE }>(params);
    let (tile_slot, _, _, _) = column::<{ COL_TILE }>(params);
    let (trail_length, _, _, _) = column::<{ COL_TRAIL }>(params);
    let (camera, forward) = camera_axes(params);
    SpawnDesc {
        seed,
        origin,
        shape: shape as u32,
        extent: Vec3::new(ex, ey, ez),
        direction: Vec3::new(dx, dy, dz),
        spread_cos,
        speed_min,
        speed_max,
        lifetime_min,
        lifetime_max,
        size_start,
        size_end,
        color_start: (red, green, blue, alpha),
        color_end: (end_red, end_green, end_blue, end_alpha),
        blend,
        style,
        angular_speed_min: angular_min,
        angular_speed_max: angular_max,
        frame_rate,
        frame_count,
        frame_mode,
        atlas_columns,
        atlas_rows,
        tile_slot: tile_slot as u32,
        curve: curve_from_params(params),
        trail_length: trail_length as u32,
        camera,
        forward,
        owner,
    }
}

/// Initializes the spawns of this frame: `spawn_count` particles starting at
/// `first_birth`, placed after the simulated survivors.
///
/// The slot is `base + spawn_offset + id`: the survivor count the simulate
/// dispatch left in the counter plus this emitter's CPU-computed offset. The
/// kernel never increments the counter, so the kept set of a saturated list is
/// the first `capacity` slots in (survivor, then spawn) order instead of an
/// atomic race.
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source attribute, not the macro's export name.
#[gpu_entry(compute(threads(64)))]
pub fn cs_main_spawn(
    id: u32,
    #[gpu(uniform, group = 0, binding = 0)] params: Uniform<ParticleParams>,
    #[gpu(storage_buffer, group = 0, binding = 2)] dst: Storage<f32, ReadWrite>,
    #[gpu(storage_buffer, group = 0, binding = 3)] counters: Storage<AtomicU32, ReadWrite>,
) {
    let (_, spawn_count, first_birth_lane, seed_lane) = column::<{ COL_FRAME }>(params);
    let (spawn_offset_lane, _, owner_lane, _) = column::<{ COL_SPAWN }>(params);
    let (ox, oy, oz, _) = column::<{ COL_ORIGIN }>(params);

    let spawns = spawn_count as u32;
    if id < spawns {
        let birth = f32::to_bits(first_birth_lane) + id;
        // The counter holds the survivor count here (spawns never change it),
        // so every spawn of the frame sees the same base.
        let base = counters.atomic_add(write_word(params), 0);
        // Survivors occupy `0..base`; this emitter's spawns continue at its
        // cumulative offset. Past the capacity the slot is simply dropped.
        let slot = base + f32::to_bits(spawn_offset_lane) + id;
        if slot < capacity(params) {
            let desc = spawn_desc(
                params,
                Vec3::new(ox, oy, oz),
                f32::to_bits(seed_lane),
                owner_lane as u32,
            );
            let mut spawned = spawn_particle(desc, birth);
            let (camera, forward) = camera_axes(params);
            spawned.key = view_key(view_position(params, spawned.position), camera, forward);
            store_dst(dst, slot * RECORD_WORDS, spawned);
        }
    }
}
