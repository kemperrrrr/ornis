//! Shared layout of the GPU particle records and their parameter uniform.
//!
//! The host packs particle records and the `ParticleParams` uniform columns;
//! the shader reads the same words through the typed SDK. Both sides import
//! these constants instead of restating the layout, and the host asserts in
//! tests that its struct sizes match the word counts here.

/// `f32` words of one particle record.
///
/// The record is fully self-contained: spawn state, the curves' endpoints and
/// the flipbook playback settings (so the shared simulate pass never needs
/// per-emitter data) and the values the sort and the draw need. Survivors and
/// spawns append to a compact list without a side table.
pub const RECORD_WORDS: u32 = 30;
/// First word of the world-space position (`vec3`).
pub const POSITION: u32 = 0;
/// First word of the world-space velocity (`vec3`).
pub const VELOCITY: u32 = 3;
/// Age in seconds.
pub const AGE: u32 = 6;
/// Lifetime in seconds; the particle dies when `age >= lifetime`.
pub const LIFETIME: u32 = 7;
/// Billboard size at birth.
pub const SIZE_START: u32 = 8;
/// Billboard size at death.
pub const SIZE_END: u32 = 9;
/// First word of the linear RGBA colour at birth (`vec4`).
pub const COLOR_START: u32 = 10;
/// First word of the linear RGBA colour at death (`vec4`).
pub const COLOR_END: u32 = 14;
/// Monotonic id of the spawn that created the particle.
pub const BIRTH: u32 = 18;
/// Sort key: negated view-space depth (ascending sorts far to near).
pub const KEY: u32 = 19;
/// Alpha flag: `1` blends premultiplied alpha, `0` stays pure additive.
pub const BLEND: u32 = 20;
/// Draw style: [`STYLE_BILLBOARD`] or [`STYLE_MESH`].
pub const STYLE: u32 = 21;
/// Rotation around the view axis, in radians.
///
/// Spawned uniform in `[0, 2π)` ([`TAU`]) when the emitter's angular-speed
/// range is nonzero, and `0` otherwise (a default emitter keeps the unrotated
/// frame). The simulation advances it by `angular_speed · dt` every step and
/// wraps it back into the range. The billboard draw turns its corner basis by
/// it and the mesh draw turns the instance offset in the view plane.
pub const ANGLE: u32 = 22;
/// Rotation speed in radians per second, sampled from the emitter's
/// `angular_speed` range.
pub const ANGULAR_SPEED: u32 = 23;
/// Flipbook frame index the sprite samples from the atlas.
///
/// The spawn starts it at `0`; the simulation re-selects it from the age (see
/// [`FLIPBOOK_RATE`]) every step, so the draw only reads it.
pub const FLIPBOOK_FRAME: u32 = 24;
/// Flipbook playback rate in frames per second.
pub const FLIPBOOK_RATE: u32 = 25;
/// Frames in the sprite atlas (`1..=columns · rows`).
pub const FLIPBOOK_COUNT: u32 = 26;
/// Flipbook mode: [`FLIPBOOK_LOOP`] or [`FLIPBOOK_ONCE`].
pub const FLIPBOOK_MODE: u32 = 27;
/// Columns of the sprite atlas grid.
pub const ATLAS_COLUMNS: u32 = 28;
/// Rows of the sprite atlas grid.
pub const ATLAS_ROWS: u32 = 29;

/// Flipbook mode that wraps to the first frame after the last.
pub const FLIPBOOK_LOOP: f32 = 0.0;
/// Flipbook mode that clamps on the last frame.
pub const FLIPBOOK_ONCE: f32 = 1.0;

/// Draw style of a camera-facing billboard sprite.
pub const STYLE_BILLBOARD: f32 = 0.0;
/// Draw style of one instance of the frame's shared mesh.
pub const STYLE_MESH: f32 = 1.0;
/// Draw-style gate value that draws every particle.
pub const STYLE_ALL: f32 = -1.0;

/// `vec4` columns of the `ParticleParams` uniform.
///
/// Every column is a `vec4<f32>`: the host packs scalars four per column and
/// the shader unpacks with `vec4_lane`, so the WGSL uniform layout (16-byte
/// aligned vectors) and the plain `[[f32; 4]; N]` host struct agree by
/// construction.
pub const PARAM_COLUMNS: usize = 32;
/// `(dt, spawn_count, first_birth, seed)`.
pub const COL_FRAME: usize = 0;
/// `(capacity, counter_write, sort_k_shift, sort_j_shift)`.
pub const COL_LIST: usize = 1;
/// `(drag, lifetime_min, lifetime_max, spread_cos)`.
pub const COL_STEP: usize = 2;
/// `(speed_min, speed_max, size_start, size_end)`.
pub const COL_SPEED: usize = 3;
/// `(gravity.x, gravity.y, gravity.z, soft_distance)`.
pub const COL_GRAVITY: usize = 4;
/// `(wind.x, wind.y, wind.z, depth_clear)`.
///
/// `depth_clear` mirrors [`DEPTH_CLEAR`]: the value the frame plans clear the
/// hardware depth to.
pub const COL_WIND: usize = 5;
/// `(shape_extent.x, shape_extent.y, shape_extent.z, shape_kind)`.
pub const COL_SHAPE: usize = 6;
/// `(draw_style, mesh_index_count, draw_mode, blend_alpha)`.
///
/// `draw_style` is the spawn style of an emitter block and the draw gate of a
/// draw block ([`STYLE_ALL`] draws every particle); `mesh_index_count` is the
/// index count of the frame's shared mesh (`0` without one), carried as a
/// bitcast `u32` (`f32::from_bits` on the host, `f32::to_bits` in the kernel)
/// so counts past `2^24` stay exact; `draw_mode` gates the blend flag of the
/// forward layer; `blend_alpha` is the emitter's blend flag.
pub const COL_VIEW: usize = 7;
/// `(direction.x, direction.y, direction.z, reserved)`.
pub const COL_EMIT: usize = 8;
/// Start colour RGBA.
pub const COL_COLOR_START: usize = 9;
/// End colour RGBA.
pub const COL_COLOR_END: usize = 10;
/// First column of the view-projection matrix (`mat4`).
pub const COL_VIEW_PROJ: usize = 11;
/// First column of the inverse view-projection matrix (`mat4`).
pub const COL_INV_VIEW_PROJ: usize = 15;
/// `(camera_pos.x, camera_pos.y, camera_pos.z, forward.x)`.
pub const COL_CAMERA: usize = 19;
/// `(forward.y, forward.z, right.x, right.y)`.
pub const COL_FORWARD: usize = 20;
/// `(right.z, up.x, up.y, up.z)`.
pub const COL_RIGHT: usize = 21;
/// `(origin.x, origin.y, origin.z, reserved)`.
pub const COL_ORIGIN: usize = 22;
/// `(collision_mode, restitution, friction, reserved)`.
///
/// `collision_mode` is [`COLLISION_NONE`], [`COLLISION_KILL`] or
/// [`COLLISION_BOUNCE`]; `restitution` and `friction` are the bounce factors,
/// clamped to `[0, 1]` by the host.
pub const COL_COLLISION: usize = 23;
/// `(field_kind, center.x, center.y, center.z)`.
///
/// `field_kind` is [`FIELD_NONE`], [`FIELD_ATTRACTOR`] or
/// [`FIELD_TURBULENCE`]; the remaining lanes are the field centre in world
/// space.
pub const COL_FIELD: usize = 24;
/// `(strength, radius, frequency, phase)` of the field.
///
/// `radius` is the attractor falloff radius, `frequency` the turbulence
/// spatial frequency and `phase` its sine offset; lanes the kind does not use
/// are zero.
pub const COL_FIELD_PARAMS: usize = 25;
/// `(angular_speed_min, angular_speed_max, reserved, reserved)`.
///
/// The spawn samples the particle's rotation speed uniformly from the range;
/// lanes 2 and 3 are reserved and zero.
pub const COL_ANGULAR: usize = 26;
/// `(spawn_offset, total_spawns, reserved, reserved)`.
///
/// `spawn_offset` is the cumulative spawn count of the emitters before this
/// one in the frame; `total_spawns` is the frame's whole spawn reservation.
/// Both travel as bitcast `u32` (`f32::from_bits` on the host, `f32::to_bits`
/// in the kernel) so counts past `2^24` stay exact. The spawn kernel places a
/// particle at `base + spawn_offset + id`, where `base` is the survivor count
/// the simulate dispatch left in the counter, and the args kernel publishes
/// `min(base + total_spawns, capacity)`; spawns therefore never contend with
/// the counter and a saturated list keeps the first slots in (survivor, then
/// spawn) order.
pub const COL_SPAWN: usize = 27;
/// `(frames_per_second, frame_count, columns, rows)` of the sprite atlas.
///
/// The spawn kernel copies the four values into the particle record, where
/// the shared simulate pass and the draw read them.
pub const COL_FLIPBOOK: usize = 28;
/// `(mode, reserved, reserved, reserved)` of the flipbook.
///
/// `mode` is [`FLIPBOOK_LOOP`] or [`FLIPBOOK_ONCE`]; the other lanes are zero.
pub const COL_FLIPBOOK_MODE: usize = 29;
/// `(draw_windows, reserved, reserved, reserved)`.
///
/// `draw_windows` is the number of rank window pairs of the draw-indirect
/// buffer the recording publishes ([`DRAW_WINDOWS`] when alpha billboard and
/// mesh particles interleave, `1` when the list order is irrelevant). The
/// args kernel splits the live list into `draw_windows` windows of
/// `ceil(live / draw_windows)` ranks; the host draws exactly as many pairs.
pub const COL_DRAW: usize = 30;
/// `(collider_count, max_colliders, reserved, reserved)` of the analytic
/// physics colliders the simulate kernel tests.
///
/// `collider_count` bounds the collider-buffer walk; `max_colliders` is the
/// buffer's capacity. The kernel clamps the declared count by both lanes and
/// by [`MAX_COLLIDERS`], so a corrupt uniform can never walk past the
/// uploaded storage. Lanes 2 and 3 are reserved and zero.
pub const COL_COLLIDERS: usize = 31;

/// Field kind that adds no acceleration.
pub const FIELD_NONE: u32 = 0;
/// Field kind that pulls particles toward its centre.
pub const FIELD_ATTRACTOR: u32 = 1;
/// Field kind that swirls particles around its centre.
pub const FIELD_TURBULENCE: u32 = 2;

/// Smallest field radius, in world units.
///
/// A zero radius would divide the attractor falloff by zero; the host clamps
/// to this and the kernel guards the squared distance.
pub const MIN_FIELD_RADIUS: f32 = 1.0e-3;
/// Smallest turbulence frequency, in radians per world unit.
pub const MIN_FIELD_FREQUENCY: f32 = 1.0e-3;
/// Largest turbulence frequency: past it the sine swirl aliases per step.
pub const MAX_FIELD_FREQUENCY: f32 = 1.0e4;
/// Squared distance below which a field centre counts as reached.
///
/// The direction to an attractor is undefined at its centre; inside this
/// epsilon the field contributes nothing instead of a huge pull.
pub const MIN_FIELD_DISTANCE2: f32 = 1.0e-8;

/// Collision mode that lets particles pass through geometry.
pub const COLLISION_NONE: u32 = 0;
/// Collision mode that kills a particle behind a surface.
pub const COLLISION_KILL: u32 = 1;
/// Collision mode that bounces a particle off a surface.
pub const COLLISION_BOUNCE: u32 = 2;

/// Largest distance, in world units, a bounce pulls a particle back to the
/// surface.
///
/// A particle can only cross the surface by its own travel over one frame; a
/// larger penetration means it was already behind (spawned inside geometry,
/// or the surface moved). Capping the correction keeps such a particle from
/// teleporting through the wall to the near side.
pub const MAX_BOUNCE_CORRECTION: f32 = 1.0;

/// `f32` words of one analytic collider in the collider storage buffer.
///
/// The buffer is a plain `array<f32>`: one collider is [`COLLIDER_WORDS`]
/// consecutive words, laid out by the [`COLLIDER_CENTER`],
/// [`COLLIDER_EXTENT`] and [`COLLIDER_ROTATION`] offsets.
pub const COLLIDER_WORDS: u32 = 12;
/// First word of a collider: `(center.x, center.y, center.z, radius)`.
///
/// `radius` is the sphere radius of a [`COLLIDER_SPHERE`] and unused (`0`)
/// by the other kinds.
pub const COLLIDER_CENTER: u32 = 0;
/// First word of a collider: `(extent.x, extent.y, extent.z, kind)`.
///
/// `extent` is the box half extents of a [`COLLIDER_BOX`] and the outward
/// unit normal of a [`COLLIDER_PLANE`] (the center is then a point on the
/// plane).
pub const COLLIDER_EXTENT: u32 = 4;
/// First word of a collider's world rotation quaternion (x, y, z, w).
///
/// Only a [`COLLIDER_BOX`] reads it; the other kinds store the identity.
pub const COLLIDER_ROTATION: u32 = 8;

/// Analytic sphere collider.
pub const COLLIDER_SPHERE: u32 = 1;
/// Oriented box collider (rotation quaternion, half extents).
pub const COLLIDER_BOX: u32 = 2;
/// Half-space (infinite plane): the extent is the outward unit normal, the
/// free side is `dot(x - center, normal) > 0`.
pub const COLLIDER_PLANE: u32 = 3;

/// Budget of analytic colliders the particle simulation tests per step.
///
/// The simulate kernel walks one bounded loop per particle over this many
/// colliders (it clamps the uniform count to it); the host uploads at most
/// `MAX_COLLIDERS · COLLIDER_WORDS · 4` bytes per recording. Bodies past the
/// budget are dropped (and counted), so the per-frame cost stays bounded no
/// matter how large the physics world grows.
pub const MAX_COLLIDERS: u32 = 64;

/// Hardware depth the frame plans clear the scene depth to.
///
/// The particle kernels compare a depth read against it to recognise the
/// background: at or past this value there is no surface (soft fade passes the
/// sprite through, collision ignores it). The value is wgpu's default clear of
/// a non-reversed depth range, `1.0` (far plane), and is packed into
/// the fourth lane of [`COL_WIND`] for consumers that read the uniform.
pub const DEPTH_CLEAR: f32 = 1.0;

/// Smallest squared length of a depth-derived surface normal.
///
/// The world-space differences between neighbouring depth texels are tiny; the
/// guard keeps a degenerate (parallel or zero) cross product at the fallback
/// instead of dividing by zero.
pub const MIN_NORMAL_LEN2: f32 = 1.0e-30;

/// Rank windows the alpha draw splits the sorted list into.
///
/// Billboard and mesh particles are two pipelines, so their draws are
/// style-major; alternating the pair over the far-to-near list in rank
/// windows keeps the blending order exact as long as one window holds one
/// particle, and bounds an inversion to two particles of the same window
/// (`ceil(live / DRAW_WINDOWS)` consecutive ranks) beyond that. Additive
/// emitters need no order: their draws commute over the windows.
pub const DRAW_WINDOWS: u32 = 16;
/// `u32` words of one window pair: the billboard record then the mesh record.
pub const ARGS_WINDOW_WORDS: u32 = ARGS_BILLBOARD_WORDS + ARGS_MESH_WORDS;
/// `u32` words of the draw-indirect buffer: [`DRAW_WINDOWS`] window pairs.
///
/// Window `w` starts at `w * ARGS_WINDOW_WORDS` and holds the non-indexed
/// billboard record at [`ARGS_BILLBOARD`] (`DrawIndirectArgs`:
/// `(vertex_count, instance_count, first_vertex, first_instance)`) followed
/// by the indexed mesh record at [`ARGS_MESH`] (`DrawIndexedIndirectArgs`:
/// `(index_count, instance_count, first_index, base_vertex, first_instance)`).
/// The args kernel writes one pair per rank window of the list and the host
/// draws them in order; a recording with a single window draws the whole
/// list as one pair.
pub const ARGS_WORDS: u32 = ARGS_WINDOW_WORDS * DRAW_WINDOWS;
/// First word of the billboard record of a window.
pub const ARGS_BILLBOARD: u32 = 0;
/// Words of the non-indexed billboard record.
pub const ARGS_BILLBOARD_WORDS: u32 = 4;
/// First word of the indexed mesh record.
pub const ARGS_MESH: u32 = ARGS_BILLBOARD + ARGS_BILLBOARD_WORDS;
/// Words of the indexed mesh record.
pub const ARGS_MESH_WORDS: u32 = 5;
/// Word of the vertex count (four vertices of the billboard strip).
pub const ARGS_VERTEX_COUNT: u32 = ARGS_BILLBOARD;
/// Word of the instance count (live particles, written by the args kernel).
pub const ARGS_INSTANCE_COUNT: u32 = ARGS_BILLBOARD + 1;
/// Word of the first vertex.
pub const ARGS_FIRST_VERTEX: u32 = ARGS_BILLBOARD + 2;
/// Word of the first instance.
pub const ARGS_FIRST_INSTANCE: u32 = ARGS_BILLBOARD + 3;
/// Word of the index count (the shared mesh's indices, or `0`).
pub const ARGS_INDEX_COUNT: u32 = ARGS_MESH;
/// Word of the mesh instance count (live particles).
pub const ARGS_INDEX_INSTANCE_COUNT: u32 = ARGS_MESH + 1;
/// Word of the first index.
pub const ARGS_FIRST_INDEX: u32 = ARGS_MESH + 2;
/// Word of the base vertex.
pub const ARGS_BASE_VERTEX: u32 = ARGS_MESH + 3;
/// Word of the first mesh instance.
pub const ARGS_FIRST_INDEX_INSTANCE: u32 = ARGS_MESH + 4;

/// `u32` words of the ping-pong counters.
///
/// Words `0` and `1` alternate as the source and destination list counts:
/// a frame reads one and clears/writes the other, so two lists can live in
/// the same buffer pair without a CPU-side reset racing the recorded
/// dispatches. Word [`QUERY_COUNTER`] accumulates the collider queries of one
/// recording and is cleared by that recording's clear dispatch.
pub const COUNTER_WORDS: u32 = 3;
/// Counter word of a recording's collider query count.
///
/// The clear dispatch zeroes it, then the simulate kernel adds the active
/// collider count once per workgroup of walking particles (lane 0 adds the
/// tests of its whole group), so the word is exactly the number of analytic
/// particle-collider tests of that recording. It is one word of the shared
/// counter buffer, not one per ping-pong half: a frame that records more
/// than once ends with the total of its last recording. Tests and the bench
/// read it back to check the budget.
pub const QUERY_COUNTER: u32 = 2;

/// Threads per compute workgroup of the particle kernels.
pub const WORKGROUP_SIZE: u32 = 64;

/// Key of a padded sort slot: larger than any finite particle depth.
pub const SENTINEL_KEY: f32 = 1.0e30;

/// Birth id of a padded sort slot.
pub const SENTINEL_BIRTH: f32 = 4_294_967_295.0;

/// Smallest squared jitter length normalized to a direction.
///
/// A hash triple can come out (almost) zero; the guard keeps the direction a
/// finite unit vector instead of dividing by zero.
pub const MIN_JITTER_LEN2: f32 = 1.0e-12;

/// Scale of the uniform-to-[0, 1) conversion (`1 / 2^24`): the top 24 bits of
/// a hash are exact in `f32`.
pub const UNIT_SCALE: f32 = 5.960_464_5e-8;

/// Full turn in radians.
///
/// The spawn angle is uniform over one turn and the simulation wraps the
/// advanced angle back into it, so the rotation stays bounded for any
/// lifetime.
pub const TAU: f32 = core::f32::consts::TAU;

/// Odd offset of the per-stream hash, from the golden ratio.
pub const STREAM_GOLDEN: u32 = 0x9e37_79b9;

/// Hash streams consumed per spawn: eight values, two streams apart.
pub const STREAMS_PER_BIRTH: u32 = 16;
/// Hash stream of the shape offset's first uniform (y and z follow).
pub const STREAM_SHAPE_X: u32 = 3;
/// Hash stream of the shape offset's second uniform.
pub const STREAM_SHAPE_Y: u32 = 4;
/// Hash stream of the shape offset's third uniform.
pub const STREAM_SHAPE_Z: u32 = 5;
/// Hash stream of the initial speed.
pub const STREAM_SPEED: u32 = 6;
/// Hash stream of the lifetime.
pub const STREAM_LIFETIME: u32 = 7;
/// Hash stream of the initial rotation angle.
pub const STREAM_ANGLE: u32 = 8;
/// Hash stream of the rotation speed.
pub const STREAM_ANGULAR_SPEED: u32 = 9;
/// Hash stream of the flipbook phase, outside the per-birth block so it never
/// collides with a spawn stream.
pub const STREAM_FLIPBOOK: u32 = STREAMS_PER_BIRTH;

/// Fourth lane of a `vec4`: the `w` component, the alpha, the 4th field.
pub const LANE_W: usize = 3;
/// Lanes of a `vec4`.
pub const VEC4_LANES: usize = 4;

/// First avalanche multiplier of the spawn hash.
pub const HASH_MUL_A: u32 = 0x7feb_352d;
/// Second avalanche multiplier of the spawn hash.
pub const HASH_MUL_B: u32 = 0x846c_a68b;
/// First right shift of the spawn hash.
pub const HASH_SHIFT_A: u32 = 16;
/// Second right shift of the spawn hash.
pub const HASH_SHIFT_B: u32 = 15;
/// Final right shift of the spawn hash.
pub const HASH_SHIFT_C: u32 = 16;
/// Bits dropped so the top 24 bits of a hash stay exact in `f32`.
pub const HASH_MANTISSA_SHIFT: u32 = 8;
