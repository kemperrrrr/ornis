//! GPU particles: emitters, a deterministic CPU reference and the render pass.
//!
//! [`ParticleEmitter`] is the ECS component: an emitter shape, a spawn rate
//! (plus a one-shot or repeating burst), lifetime/speed/rotation ranges,
//! linear colour/size curves, a blend mode, a draw style, a sprite-sheet
//! flipbook and a seed.
//! Extraction places it on the entity transform ([`EmitterInstance`]); the
//! renderer advances one
//! [`EmitterRuntime`] per entity, spawns the frame's particles with a
//! stateless hash of `(seed, birth id)`, integrates them in a compute pass and
//! draws billboards or instances of the frame's shared mesh with draw-indirect
//! records of the live count.
//!
//! [`ParticleEffect`] is the reusable asset (emitters plus shared forces and
//! field) a scene references with [`ParticleEffectRef`]. The loader parses the
//! referenced RON file into the effect component next to the entity, and
//! extraction expands its emitters after the entity's own `ParticleEmitter`
//! (slots `1..`, see [`EmitterInstance::slot`]); the component path stays
//! unchanged when no effect is present.
//!
//! # Determinism
//!
//! A particle's initial state is a pure function of the emitter seed and its
//! birth id, and the integration of one particle does not depend on its slot
//! in the list. The GPU list order is therefore not deterministic (the
//! survivor append counter is atomic) but the *set* of particles is, even
//! past saturation: survivors keep the first slots, and every spawn takes the
//! deterministic slot `survivor count + emitter offset + id`, so a full list
//! keeps the first `capacity` slots in (survivor, then spawn) order instead
//! of an arbitrary atomic subset. [`reference::simulate`] reproduces the list
//! on the CPU for tests and tooling.
//!
//! # Emitter limits
//!
//! [`ParticleEmitter::max_particles`] bounds the spawns one frame reserves for
//! that emitter; the GPU list capacity is the next power of two of the summed
//! limits of the frame's emitters (the bitonic sort needs a power of two). The
//! live count of one emitter can therefore exceed its own limit while the
//! whole list stays bounded. Changing an emitter set or a limit rebuilds the
//! list buffers around the new capacity and migrates the live list and its
//! count into them (clamped when the capacity shrinks): birth ids keep
//! advancing, and only the records past a smaller capacity drop.
//!
//! # Blending
//!
//! Additive emitters need no order. Premultiplied-alpha emitters are drawn
//! with `ONE / ONE_MINUS_SRC_ALPHA`; when any alpha emitter is present the
//! list is sorted far-to-near by a bitonic network in compute (see the `gpu`
//! module). Billboard, ribbon and mesh particles are separate pipelines, so
//! their draws are style-major; the pass alternates them over [`DRAW_WINDOWS`]
//! rank windows of the sorted list, which is exact while a window holds one
//! particle and bounds an inversion to two particles of one window beyond
//! that. The choice
//! over OIT: the sort is one pass over the existing list with no extra
//! attachments or composite step, and the particle count is bounded by design,
//! so the `O(n log² n)` network stays cheap; OIT would add two full-screen
//! targets and a resolve pass to every plan.
//!
//! [`DRAW_WINDOWS`]: ornis_gpu_abi::particles::DRAW_WINDOWS
//!
//! # Sprite textures
//!
//! [`ParticleEmitter::texture`] names a material in the frame's deduplicated
//! material table; `None` falls back to the frame-level [`ParticleTexture`]
//! resource. The host packs distinct sprite textures into one 4×4 atlas
//! (slot 0 is the frame-level texture or the white fallback), pinning each
//! material to a stable slot. The spawn kernel stamps that slot into the
//! particle record, while the draw resolves the slot's UV rectangle from the
//! current frame's uniform block and composes the flipbook cell UV inside it;
//! atlas rebuilds therefore cannot leave live particles with stale UVs.
//! Because every emitter samples the same bound atlas view, the pass needs no
//! per-texture draw split: alpha particles stay in exact far-to-near order
//! across all textures, and a frame without custom emitter textures keeps the
//! identity tile `(0, 0, 1, 1)` and is bit-identical to the single-texture
//! path.
//!
//! Limitations: `MaterialIdx` is a frame-table index, not a persistent asset
//! id (a reloaded scene must rebind materials); sources above 512 px are
//! scaled down into the 512x512 tile; at most 15 custom textures are packed
//! at once (slots expire after their own particle-lifetime grace window); tile
//! mip chains are blitted per tile by the translated `ornis-gpu-particle-atlas`
//! shader from the source's own sampler, so compressed (BC7, ASTC, ETC2) and
//! float render-target base colours are supported. The shared atlas sampler
//! carries the strongest anisotropy among the packed material samplers.
//!
//! # Trails
//!
//! [`ParticleEmitter::trail_length`] turns a particle's recent path into a
//! ribbon: the simulation keeps a ring of the last
//! [`MAX_TRAIL_POINTS`]
//! positions (with the age each was recorded at) inside the record, and a
//! second vertex stage expands it into a triangle strip. The ring lives in the
//! record on purpose: records travel through compaction and sorting, so the
//! history needs no identity mapping of its own, and one particle's trail
//! costs a fixed ring of `MAX_TRAIL_POINTS × 4` words whatever its lifetime
//! (the list memory is `capacity × RECORD_WORDS`). A long lifetime wraps the
//! ring instead of growing it, and a trail length past the maximum is clamped.
//!
//! `trail_length` counts history points, not segments: `n` points span `n - 1`
//! ribbon segments, so a full trail is eight points (seven segments).
//!
//! The ribbon is one instance per particle, drawn with the particle's sort key
//! and the same premultiplied fragment stage as the sprite: additive emitters
//! need no order, alpha emitters are ordered per particle (the quads of one
//! ribbon are not sorted against each other). The billboard, trail and mesh
//! draws alternate over rank windows of the sorted list, so a particle's
//! ribbon and sprite (or mesh head) composite in far-to-near order (exact
//! while a window holds one particle, bounded otherwise).
//!
//! The ribbon stage is style-independent: billboard- and mesh-style particles
//! both expand their recorded history here, so a mesh emitter with
//! `trail_length > 0` instances the frame's shared mesh at the head and draws
//! the ribbon along its path. With `trail_length == 0` the ring is never
//! advanced and the ribbon stage is not recorded, so the frame is
//! bit-identical to one without trails.
//!
//! The ribbon draw is sticky once a trail emitter existed: live particles keep
//! their history in the record, so disabling the emitter or setting
//! `trail_length` back to `0` does not cut the ribbons of particles that are
//! still drawing their sprites (the record decides what a particle draws).
//! Re-enabling the trail resumes from the kept history; only a fresh
//! `ParticleState` starts without the ribbon draw.
//!
//! # Depth collision
//!
//! [`ParticleCollision`] (a [`ParticleForces`] field) resolves particles
//! against the scene depth in the simulate kernel: `Kill` drops a particle
//! behind a surface, `Bounce` pushes it out along the surface normal (recovered
//! from the depth buffer's neighbouring texels) and reflects its velocity with
//! a restitution/friction pair. The depth read is GPU-only; the CPU reference
//! mirrors the response in [`reference::collide`] for a known surface depth and
//! normal.
//!
//! # Physics colliders
//!
//! The same step also tests a bounded set of analytic colliders
//! ([`ParticleColliders`]: sphere, oriented box and half-space) uploaded from
//! the physics world into a storage buffer. The test is world-space, so bodies
//! outside the camera frustum or hidden behind others still contact particles
//! (unlike the depth path, which only sees what the camera sees). The budget is
//! [`MAX_COLLIDERS`](ornis_gpu_abi::particles::MAX_COLLIDERS): the kernel walks
//! at most that many per particle, the host uploads at most
//! `MAX_COLLIDERS · COLLIDER_WORDS · 4` bytes per recording (into a per-slot
//! ring like the parameter blocks), and the recording's query count lands in
//! the GPU counter word
//! ([`QUERY_COUNTER`](ornis_gpu_abi::particles::QUERY_COUNTER), one atomic per
//! workgroup). The response only acts on a velocity moving into the contact:
//! an outward velocity, already reflected by the depth path off the same body,
//! keeps its speed. The CPU reference mirrors the narrowphase and response in
//! [`reference::collider_contact`] and [`reference::collide_bodies`], and
//! [`reference::simulate_with_colliders`] runs the whole loop. The test is per
//! step (no continuous collision), so a particle traveling farther than a
//! collider's thickness in one step can tunnel, like the depth path.
//!
//! # Events and sub-emitters
//!
//! The simulate kernel appends every particle death and depth hit to a
//! bounded event ring (kind, birth id, emitter owner id, position, age); a
//! frame without sub-emitters records no event at all. [`SubEmitter`] (an
//! optional field of [`ParticleEmitter`]) consumes its parent's events in the
//! same frame and spawns children at the event position with a seed mixed from
//! the parent event. The ring counts the events it cannot keep in a drop
//! counter instead of overwriting them silently; [`reference::EventRing`]
//! mirrors the accounting on the CPU. One ring serves every sub-emitter of the
//! frame, so a busy parent can starve a quiet one (the drops make it visible,
//! not impossible).
//!
//! Owner ids are stable per emitter, not frame-list indices: a record outlives
//! the frame, so growing, reordering or disabling the emitter list must not
//! hand an old particle's events to another emitter. Children are stamped in a
//! separate high id range, so their events never re-trigger a parent.
//!
//! # Off mode
//!
//! With no emitters (or all disabled) the pass records nothing: the frame is
//! bit-identical to a build without the particle pass, which the tests pin.
//! An emitter without a [`SubEmitter`] records no event either, so adding the
//! feature leaves its frame unchanged.

#![warn(missing_docs)]

pub mod colliders;
pub mod params;
pub mod reference;
mod reference_colliders;
mod reference_curl;

pub mod gpu;
#[cfg(feature = "test-util")]
#[doc(hidden)]
pub mod headless_test;
pub mod shader;

#[cfg(test)]
mod tests;

pub use gpu::ParticleCamera;
pub use gpu::ParticleLayer;
pub use gpu::ParticleState;
pub use gpu::ParticleStates;

pub use colliders::ParticleCollider;
pub use colliders::ParticleColliderShape;
pub use colliders::ParticleColliderStats;
pub use colliders::ParticleColliders;
pub use gpu::ParticleSpriteAtlas;
pub use params::ParticleParams;
pub use reference::SimParticle;
pub use reference::collide;
pub use reference::collide_bodies;
pub use reference::collider_contact;
pub use reference::integrate;
pub use reference::simulate;
pub use reference::simulate_with_colliders;
pub use reference::soft_fade;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_gpu_abi::particles::COLLISION_BOUNCE;
use ornis_gpu_abi::particles::COLLISION_KILL;
use ornis_gpu_abi::particles::COLLISION_NONE;
use ornis_gpu_abi::particles::FIELD_ATTRACTOR;
use ornis_gpu_abi::particles::FIELD_NONE;
use ornis_gpu_abi::particles::FIELD_TURBULENCE;
use ornis_gpu_abi::particles::MAX_CURVE_KEYS;
use ornis_gpu_abi::particles::MAX_FIELD_EVOLUTION;
use ornis_gpu_abi::particles::MAX_FIELD_FREQUENCY;
use ornis_gpu_abi::particles::MAX_TRAIL_POINTS;
use ornis_gpu_abi::particles::MAX_TURBULENCE_OCTAVES;
use ornis_gpu_abi::particles::MIN_FIELD_FREQUENCY;
use ornis_gpu_abi::particles::MIN_FIELD_RADIUS;
use ornis_gpu_abi::particles::MIN_TURBULENCE_OCTAVES;
use ornis_macros::RegisterComponent;
use serde::Deserialize;
use serde::Serialize;

use ornis_render_core::MaterialIdx;

/// Default upper bound of live particles per emitter.
pub const DEFAULT_MAX_PARTICLES: u32 = 1024;

/// Hard upper bound of [`ParticleEmitter::max_particles`], so one emitter
/// cannot allocate an unbounded list.
pub const MAX_PARTICLES_LIMIT: u32 = 65_536;

/// Smallest GPU list capacity; the sort pads to a power of two at least this.
pub const MIN_CAPACITY: u32 = 64;

/// Tiles per axis of the frame's particle sprite atlas.
///
/// Tile 0 holds the frame-level [`ParticleTexture`] (or the white fallback);
/// the remaining tiles hold distinct per-emitter textures, assigned in first
/// appearance order and capped at [`MAX_PARTICLE_SPRITE_TEXTURES`].
pub const SPRITE_ATLAS_GRID: u32 = 4;

/// Largest number of distinct sprite textures packed in one frame's atlas.
pub const MAX_PARTICLE_SPRITE_TEXTURES: u32 = SPRITE_ATLAS_GRID * SPRITE_ATLAS_GRID;

/// UV rectangle `(offset_u, offset_v, scale_u, scale_v)` of one sprite tile.
pub type SpriteTile = [f32; 4];

/// Half-texel inset keeping linear sampling on a tile's texel centres.
const HALF_TEXEL: f32 = 0.5;

/// UV rectangle of the `column`/`row` tile holding a `width × height` sprite
/// inside a square tile of `tile_size` pixels.
///
/// The rectangle is inset by half a texel on each side so a linear sampler
/// stays on the source's texel centers and never blends with a neighbouring
/// tile. A one-pixel source collapses to its single centre texel.
#[must_use]
pub fn sprite_tile(column: u32, row: u32, width: u32, height: u32, tile_size: u32) -> SpriteTile {
    let grid = SPRITE_ATLAS_GRID as f32;
    let tile = tile_size.max(1) as f32;
    let atlas = tile * grid;
    let width = (width.max(1) as f32).min(tile);
    let height = (height.max(1) as f32).min(tile);
    [
        (column as f32 * tile + HALF_TEXEL) / atlas,
        (row as f32 * tile + HALF_TEXEL) / atlas,
        (width - 1.0) / atlas,
        (height - 1.0) / atlas,
    ]
}

/// First owner id of a sub-emitter child.
///
/// Top-level emitters get dense owner ids below it and a child's id is
/// `SUB_EMITTER_OWNER_BASE + parent owner`, so a child's events never match a
/// parent (the owner chain cannot loop). Both ranges stay below `2^24`, the
/// largest integer an `f32` represents exactly (the owner word is stored
/// numerically, not bitcast).
pub const SUB_EMITTER_OWNER_BASE: u32 = 1 << 23;

/// Shortest lifetime the simulation accepts, in seconds.
const MIN_LIFETIME: f32 = 1.0e-3;
/// Default emission cone half angle, in degrees.
const DEFAULT_SPREAD_DEGREES: f32 = 20.0;
/// Widest emission cone: the full sphere.
const MAX_SPREAD_DEGREES: f32 = 180.0;
/// Default gravity, world units per second squared (Earth).
const DEFAULT_GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);
/// Default soft-particle fade distance, in world units.
const DEFAULT_SOFT_DISTANCE: f32 = 0.1;
/// Default frame rate of the settings fallback.
const DEFAULT_FRAME_RATE: f32 = 60.0;
/// Longest frame step the spawn accounting accepts, in seconds.
const MAX_FRAME_DT: f32 = 0.25;
/// Default flipbook rate, frames per second.
const DEFAULT_FRAMES_PER_SECOND: f32 = 12.0;
/// Largest atlas side a flipbook accepts.
const MAX_ATLAS_SIDE: u32 = 256;
/// Largest flipbook rate, frames per second.
const MAX_FRAMES_PER_SECOND: f32 = 1000.0;

/// Shape a spawn point is drawn from.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmitterShape {
    /// Every particle spawns at the emitter origin.
    #[default]
    Point = 0,
    /// Uniform direction times `u · radius`: a filled ball.
    Sphere = 1,
    /// Uniform inside the half-extent box.
    Box = 2,
}

impl EmitterShape {
    /// Shape id the shader reads.
    pub fn kernel_id(self) -> u32 {
        self as u32
    }
}

/// How particles respond to the scene depth.
///
/// The depth read and the surface reconstruction run in the simulate kernel;
/// [`reference::collide`] mirrors the response math on the host for a known
/// surface depth and normal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum ParticleCollision {
    /// Particles pass through geometry (the default).
    #[default]
    None,
    /// A particle behind a surface dies.
    Kill,
    /// A particle behind a surface bounces off it.
    Bounce {
        /// Fraction of the normal speed kept by the bounce: `0` sticks to the
        /// surface, `1` is elastic.
        restitution: f32,
        /// Fraction of the tangential speed the bounce removes: `0` slides,
        /// `1` stops.
        friction: f32,
    },
}

impl ParticleCollision {
    /// The mode id the shader reads ([`COLLISION_NONE`], [`COLLISION_KILL`]
    /// or [`COLLISION_BOUNCE`]).
    pub fn kernel_id(self) -> u32 {
        match self {
            Self::None => COLLISION_NONE,
            Self::Kill => COLLISION_KILL,
            Self::Bounce { .. } => COLLISION_BOUNCE,
        }
    }

    /// A copy with non-finite factors replaced and every factor clamped to
    /// `[0, 1]`.
    pub fn sanitized(self) -> Self {
        match self {
            Self::Bounce {
                restitution,
                friction,
            } => Self::Bounce {
                restitution: finite_or(restitution, 0.0, 0.0).clamp(0.0, 1.0),
                friction: finite_or(friction, 0.0, 0.0).clamp(0.0, 1.0),
            },
            other => other,
        }
    }

    /// The uniform lanes `(mode, restitution, friction)` of the response.
    pub fn lanes(self) -> (f32, f32, f32) {
        let sanitized = self.sanitized();
        let mode = sanitized.kernel_id() as f32;
        match sanitized {
            Self::Bounce {
                restitution,
                friction,
            } => (mode, restitution, friction),
            _ => (mode, 0.0, 0.0),
        }
    }
}

/// Default octave count when a turbulence asset omits the field.
///
/// Three is the chosen default level of detail: the former sine turbulence
/// had no octaves, so this is not carried over from it.
fn default_turbulence_octaves() -> u32 {
    3
}

/// A force field the particles are driven by, in addition to gravity and
/// wind.
///
/// The field is evaluated at the particle's position every step: an attractor
/// pulls toward its centre with a distance falloff, turbulence curls a
/// gradient-noise vector potential (divergence-free by construction) around
/// it, damped by distance, with a configurable octave count and temporal
/// evolution driven by the simulation time. [`ParticleField::None`] adds
/// nothing, so a frame without a field stays bit-identical. Values are
/// sanitized on use ([`Self::sanitized`]): a broken scene value degrades to
/// zero instead of poisoning the simulation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum ParticleField {
    /// No field (the default).
    #[default]
    None,
    /// Pull toward `center`, strongest at the centre.
    Attractor {
        /// World-space centre the particles are pulled toward.
        #[serde(with = "wire_vec3")]
        center: Vec3,
        /// Pull acceleration at the centre, world units per second squared.
        strength: f32,
        /// Distance scale of the falloff, in world units (`> 0`).
        radius: f32,
    },
    /// Divergence-free curl noise around `center`, local to its neighbourhood.
    Turbulence {
        /// World-space centre of the field.
        #[serde(with = "wire_vec3")]
        center: Vec3,
        /// Peak acceleration budget of the curl field, world units per second
        /// squared.
        strength: f32,
        /// Base spatial frequency, cycles per world unit.
        frequency: f32,
        /// Number of fractal octaves, clamped to
        /// `MIN_TURBULENCE_OCTAVES..=MAX_TURBULENCE_OCTAVES`.
        #[serde(default = "default_turbulence_octaves")]
        octaves: u32,
        /// Scroll rate of the potential along its z axis per second of
        /// simulation time; `0` keeps the field static.
        ///
        /// The renderer and the CPU reference accumulate simulation time in
        /// `f64`. The noise is not periodic in time, so the time is never
        /// wrapped: the GPU receives the whole lattice cells of
        /// `evolution · time` as an integer and only the fraction as `f32`,
        /// which keeps the field continuous and precise over long runs.
        #[serde(default)]
        evolution: f32,
    },
}

impl ParticleField {
    /// The kind id the shader reads ([`FIELD_NONE`], [`FIELD_ATTRACTOR`] or
    /// [`FIELD_TURBULENCE`]).
    pub fn kernel_id(self) -> u32 {
        match self {
            Self::None => FIELD_NONE,
            Self::Attractor { .. } => FIELD_ATTRACTOR,
            Self::Turbulence { .. } => FIELD_TURBULENCE,
        }
    }

    /// A copy with non-finite values replaced and the radius/frequency,
    /// octave count and evolution rate clamped to their valid ranges.
    pub fn sanitized(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Attractor {
                center,
                strength,
                radius,
            } => Self::Attractor {
                center: finite_vec3(center, Vec3::ZERO),
                strength: finite_scalar(strength),
                radius: finite_or(radius, MIN_FIELD_RADIUS, MIN_FIELD_RADIUS),
            },
            Self::Turbulence {
                center,
                strength,
                frequency,
                octaves,
                evolution,
            } => Self::Turbulence {
                center: finite_vec3(center, Vec3::ZERO),
                strength: finite_scalar(strength),
                frequency: finite_or(frequency, MIN_FIELD_FREQUENCY, MIN_FIELD_FREQUENCY)
                    .min(MAX_FIELD_FREQUENCY),
                octaves: octaves.clamp(MIN_TURBULENCE_OCTAVES, MAX_TURBULENCE_OCTAVES),
                evolution: finite_scalar(evolution)
                    .clamp(-MAX_FIELD_EVOLUTION, MAX_FIELD_EVOLUTION),
            },
        }
    }

    /// Translates a turbulence centre by `origin`, so an asset with a zero
    /// centre keeps full field strength around the entity that references it
    /// (the kernel damping depends on the distance to the centre). `Attractor`
    /// and `None` keep their explicit world-space meaning.
    #[must_use]
    pub fn anchored(self, origin: Vec3) -> Self {
        match self {
            Self::Turbulence {
                center,
                strength,
                frequency,
                octaves,
                evolution,
            } => Self::Turbulence {
                center: center + origin,
                strength,
                frequency,
                octaves,
                evolution,
            },
            other => other,
        }
    }

    /// `(kind, center)` packed into [`COL_FIELD`](ornis_gpu_abi::particles::COL_FIELD).
    pub fn kind_and_center(self) -> (u32, Vec3) {
        let sanitized = self.sanitized();
        match sanitized {
            Self::None => (FIELD_NONE, Vec3::ZERO),
            Self::Attractor { center, .. } | Self::Turbulence { center, .. } => {
                (sanitized.kernel_id(), center)
            }
        }
    }

    /// `(strength, radius_or_octaves, frequency)` packed into
    /// [`COL_FIELD_PARAMS`](ornis_gpu_abi::particles::COL_FIELD_PARAMS); lanes
    /// the kind does not use are zero.
    pub fn params(self) -> (f32, f32, f32) {
        match self.sanitized() {
            Self::None => (0.0, 0.0, 0.0),
            Self::Attractor {
                strength, radius, ..
            } => (strength, radius, 0.0),
            Self::Turbulence {
                strength,
                frequency,
                octaves,
                ..
            } => (strength, octaves as f32, frequency),
        }
    }

    /// Sanitized temporal evolution rate of the turbulence; fields other
    /// than turbulence do not evolve.
    pub(crate) fn evolution_rate(self) -> f32 {
        match self.sanitized() {
            Self::Turbulence { evolution, .. } => evolution,
            Self::None | Self::Attractor { .. } => 0.0,
        }
    }
}

/// How the particles of an emitter composite.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParticleBlend {
    /// Order independent, pure add (`alpha = 0`).
    #[default]
    Additive = 0,
    /// Premultiplied alpha, sorted far-to-near.
    Alpha = 1,
}

impl ParticleBlend {
    /// Alpha flag the shader and the args kernel read.
    pub fn alpha_flag(self) -> f32 {
        self as u32 as f32
    }
}

/// How the particles of an emitter are drawn.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ParticleStyle {
    /// Camera-facing sprite quad (the default).
    #[default]
    Billboard = 0,
    /// One instance of the frame's shared mesh per particle, transformed by
    /// the particle record.
    Mesh = 1,
}

impl ParticleStyle {
    /// Style id the shader reads.
    pub fn kernel_id(self) -> u32 {
        self as u32
    }
}

/// How a flipbook plays past its last frame.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FlipbookMode {
    /// Wrap to the first frame.
    #[default]
    Loop = 0,
    /// Hold the last frame.
    Once = 1,
}

impl FlipbookMode {
    /// Mode id the shader reads.
    pub fn kernel_id(self) -> u32 {
        self as u32
    }
}

/// Sprite-sheet animation of an emitter's particles.
///
/// The bound sprite texture is an atlas of `columns × rows` cells; a particle
/// plays `frame_count` of them at `frames_per_second` from a per-particle
/// random phase. [`FlipbookMode::Loop`] wraps after the last frame,
/// [`FlipbookMode::Once`] holds it. The default (1×1 atlas, one frame) samples
/// the whole texture exactly like the unatlased path.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleFlipbook {
    /// Atlas grid columns (`>= 1`).
    pub columns: u32,
    /// Atlas grid rows (`>= 1`).
    pub rows: u32,
    /// Frames to play, `1..=columns · rows`.
    pub frame_count: u32,
    /// What happens after the last frame.
    pub mode: FlipbookMode,
    /// Playback rate, frames per second.
    pub frames_per_second: f32,
}

impl Default for ParticleFlipbook {
    fn default() -> Self {
        Self {
            columns: 1,
            rows: 1,
            frame_count: 1,
            mode: FlipbookMode::Loop,
            frames_per_second: DEFAULT_FRAMES_PER_SECOND,
        }
    }
}

impl ParticleFlipbook {
    /// A copy with the grid at least one cell, the frame count inside the
    /// grid and the rate finite and non-negative.
    pub fn sanitized(self) -> Self {
        let columns = self.columns.clamp(1, MAX_ATLAS_SIDE);
        let rows = self.rows.clamp(1, MAX_ATLAS_SIDE);
        let cells = columns.saturating_mul(rows);
        Self {
            columns,
            rows,
            frame_count: self.frame_count.clamp(1, cells),
            mode: self.mode,
            frames_per_second: finite_or(self.frames_per_second, DEFAULT_FRAMES_PER_SECOND, 0.0)
                .min(MAX_FRAMES_PER_SECOND),
        }
    }

    /// `(frames_per_second, frame_count, columns, rows)` packed into
    /// [`COL_FLIPBOOK`](ornis_gpu_abi::particles::COL_FLIPBOOK).
    pub fn lanes(self) -> (f32, f32, f32, f32) {
        let sanitized = self.sanitized();
        (
            sanitized.frames_per_second,
            sanitized.frame_count as f32,
            sanitized.columns as f32,
            sanitized.rows as f32,
        )
    }
}

/// Largest number of children one event spawns, a bound on the per-event loop.
pub const MAX_SUB_EMITTER_CHILDREN: u32 = 16;

/// Parent event a [`SubEmitter`] reacts to.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubEmitterEvent {
    /// The parent particle died: its lifetime ran out.
    #[default]
    Death = 0,
    /// The parent particle hit the scene depth (killed or bounced).
    Collision = 1,
}

impl SubEmitterEvent {
    /// Kind id the shader stores in the event entry.
    pub fn kernel_id(self) -> u32 {
        self as u32
    }

    /// Bit of the shader's event-kind mask that selects this event.
    pub fn mask(self) -> u32 {
        1 << self.kernel_id()
    }
}

/// A child emitter driven by its parent's events.
///
/// When a particle of the parent emitter dies (or collides, per [`Self::on`])
/// the GPU event ring records the event, and the sub-emitter spawn kernel
/// spawns [`Self::count`] children of [`Self::emitter`] at the event position.
/// The child birth and seed are hashed from the event (parent birth, child
/// owner, kind and age), so a child never reproduces its parent's randomness
/// and the repeated events of one particle never reuse a live child's ids.
///
/// Only the event-driven spawns run: the child emitter's
/// [`ParticleEmitter::spawn_rate`] and [`ParticleEmitter::burst`] are ignored,
/// and its [`ParticleEmitter::max_particles`] only contributes to the GPU list
/// capacity - it is not a live per-emitter cap, exactly like a top-level
/// emitter's limit (the shared list is the only bound).
///
/// One level is expanded: the child emitter's own `sub_emitter` is sanitized
/// but not run (its events carry an owner id outside every parent range).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubEmitter {
    /// Parent event that spawns the children.
    pub on: SubEmitterEvent,
    /// Children spawned per event (`0` disables, capped at
    /// [`MAX_SUB_EMITTER_CHILDREN`]).
    pub count: u32,
    /// The child emitter, placed at the event position.
    pub emitter: Box<ParticleEmitter>,
}

impl SubEmitter {
    /// A copy with the count capped and the child emitter sanitized.
    pub fn sanitized(&self) -> Self {
        Self {
            on: self.on,
            count: self.count.min(MAX_SUB_EMITTER_CHILDREN),
            emitter: Box::new(self.emitter.sanitized()),
        }
    }

    /// The number of children one event spawns (0 disables the sub-emitter).
    pub fn children(&self) -> u32 {
        self.count.min(MAX_SUB_EMITTER_CHILDREN)
    }
}

/// One key of a particle's size/colour curve, at an age fraction.
///
/// The curve is the piecewise linear profile through the emitter's start
/// endpoint at time `0`, these interior keys and its end endpoint at time `1`.
/// Values are sanitized on use: the time is clamped to `[0, 1]` and only keys
/// strictly inside `(0, 1)` survive (a key at an endpoint would replace it or
/// be discarded by it), keys are ordered by time (the first key at a time
/// wins, at most [`MAX_CURVE_KEYS`]
/// survive), the size is non-negative and the colour lanes are finite and
/// non-negative (HDR colour is kept; only negatives clamp).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleCurveKey {
    /// Age fraction of the key.
    pub time: f32,
    /// Billboard size at the key.
    pub size: f32,
    /// Linear RGBA at the key.
    #[serde(with = "wire_vec4")]
    pub color: Vec4,
}

impl ParticleCurveKey {
    /// The neutral key at time zero with a zero look.
    pub const NONE: Self = Self {
        time: 0.0,
        size: 0.0,
        color: Vec4::ZERO,
    };

    /// A copy with a finite time in `[0, 1]` and a finite non-negative look.
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            time: finite_or(self.time, 0.0, 0.0).min(1.0),
            size: finite_or(self.size, 0.0, 0.0),
            color: finite_vec4(self.color, Vec4::ZERO).max(Vec4::ZERO),
        }
    }
}

/// Fixed-capacity interior keys of one look curve, sanitized for packing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookCurve {
    /// Keys in force (`0..=MAX_CURVE_KEYS`).
    pub count: u32,
    /// The keys ordered by time; entries past `count` are
    /// [`ParticleCurveKey::NONE`].
    pub keys: [ParticleCurveKey; MAX_CURVE_KEYS as usize],
}

impl LookCurve {
    /// No interior keys: the 2-key linear endpoint pair of a default emitter.
    pub const NONE: Self = Self {
        count: 0,
        keys: [ParticleCurveKey::NONE; MAX_CURVE_KEYS as usize],
    };

    /// The sanitized keys of `keys`: interior times only (`(0, 1)`), ordered
    /// by time, deduplicated and capped at
    /// [`MAX_CURVE_KEYS`].
    #[must_use]
    pub fn from_keys(keys: &[ParticleCurveKey]) -> Self {
        let sanitized = sanitize_curve_keys(keys);
        let mut slots = [ParticleCurveKey::NONE; MAX_CURVE_KEYS as usize];
        for (slot, key) in slots.iter_mut().zip(&sanitized) {
            *slot = *key;
        }
        Self {
            count: sanitized.len() as u32,
            keys: slots,
        }
    }

    /// The keys in force (the count clamped to the packed capacity).
    #[must_use]
    pub fn keys(&self) -> &[ParticleCurveKey] {
        let count = (self.count as usize).min(self.keys.len());
        &self.keys[..count]
    }
}

/// The ECS particle emitter.
///
/// The entity transform places the emitter: its translation is the spawn
/// origin and its rotation turns [`Self::direction`]. Ranges are
/// `[start, end]` pairs sampled uniformly; values are sanitized on use
/// ([`Self::sanitized`]), so a broken scene value degrades to the default
/// instead of poisoning the simulation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, RegisterComponent)]
// qual:allow(srp, god_struct) reason: "one emitter description: the shape/emission fields and the look fields are authored and edited together as one component"
#[component(name = "ParticleEmitter")]
pub struct ParticleEmitter {
    /// Spawn shape inside the emitter.
    pub shape: EmitterShape,
    /// Sphere radius or box half extents of the spawn shape.
    #[serde(with = "wire_vec3")]
    pub shape_extent: Vec3,
    /// Particles spawned per second.
    pub spawn_rate: f32,
    /// One-shot spawns: the count is reserved on the frame this value
    /// changes (the first use counts as a change from `0`), on top of the
    /// continuous [`Self::spawn_rate`].
    ///
    /// With a positive [`Self::burst_interval`] it is instead the number of
    /// particles emitted by every repeating burst.
    pub burst: u32,
    /// Seconds between repeating bursts. `0` (the default) keeps
    /// [`Self::burst`] a one-shot that re-arms only when its value changes.
    #[serde(default)]
    pub burst_interval: f32,
    /// Seconds before the first repeating burst; `0` (the default) starts the
    /// schedule immediately. Only used with a positive [`Self::burst_interval`].
    #[serde(default)]
    pub burst_delay: f32,
    /// Total number of bursts of a repeating schedule (`0`, the default,
    /// repeats without limit). Only used with a positive
    /// [`Self::burst_interval`].
    #[serde(default)]
    pub burst_repeats: u32,
    /// Lifetime range in seconds.
    pub lifetime: [f32; 2],
    /// Initial speed range in world units per second.
    pub speed: [f32; 2],
    /// Rotation speed range in radians per second: the particle angle
    /// advances by `angular_speed · dt` every step.
    pub angular_speed: [f32; 2],
    /// Central emission direction (in the emitter's local space).
    #[serde(with = "wire_vec3")]
    pub direction: Vec3,
    /// Half angle of the emission cone, in degrees (`0` is a straight beam,
    /// `180` the full sphere).
    pub spread_degrees: f32,
    /// Billboard size range in world units.
    pub size: [f32; 2],
    /// Linear RGBA at birth.
    #[serde(with = "wire_vec4")]
    pub color_start: Vec4,
    /// Linear RGBA at death.
    #[serde(with = "wire_vec4")]
    pub color_end: Vec4,
    /// Interior keys of the size/colour curve between the endpoints: with
    /// none the look is the plain linear [`Self::size`] /
    /// [`Self::color_start`]→[`Self::color_end`] pair.
    #[serde(default)]
    pub curve: Vec<ParticleCurveKey>,
    /// Compositing mode.
    pub blend: ParticleBlend,
    /// Draw style: camera-facing billboards or instances of the frame mesh.
    pub style: ParticleStyle,
    /// Sprite-sheet animation of the particle texture.
    #[serde(default)]
    pub flipbook: ParticleFlipbook,
    /// Per-emitter sprite texture: the base-colour map of a material in the
    /// frame's deduplicated material table (the same index space as
    /// [`ParticleTexture`]).
    ///
    /// `None` (the default) uses the frame's [`ParticleTexture`] resource;
    /// with no custom textures at all the frame is bit-identical to the
    /// single-texture path. Emitters with different textures share one bound
    /// sprite atlas, each particle carrying a stable slot index resolved
    /// against the current frame's tile table, so alpha depth order is
    /// unchanged and atlas rebuilds never invalidate live particles.
    ///
    /// Note: `MaterialIdx` is an index into the frame's material table, so a
    /// serialized scene must rebuild its material table in the same order
    /// (or rebind this field) for the reference to stay valid.
    #[serde(default)]
    pub texture: Option<MaterialIdx>,
    /// Child emitter spawned on this emitter's particle events; `None` (the
    /// default) spawns nothing and leaves the frame unchanged.
    #[serde(default)]
    pub sub_emitter: Option<SubEmitter>,
    /// Trail length in history points: `0` (the default) draws only the
    /// particle body (billboard sprite or shared mesh), a value draws a ribbon
    /// through the last `n` recorded positions as well, for both draw styles,
    /// clamped to [`MAX_TRAIL_POINTS`].
    /// `n` points span `n - 1` ribbon segments.
    ///
    /// The history is sampled once per simulation step and lives in the
    /// particle record (a fixed ring), so one particle's trail memory is
    /// bounded by the maximum whatever its lifetime.
    #[serde(default)]
    pub trail_length: u32,
    /// Hash seed of the spawns.
    pub seed: u32,
    /// Upper bound of live particles of this emitter.
    pub max_particles: u32,
    /// `false` skips the emitter without dropping its runtime state.
    pub enabled: bool,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self {
            shape: EmitterShape::Point,
            shape_extent: Vec3::ONE,
            spawn_rate: 100.0,
            burst: 0,
            burst_interval: 0.0,
            burst_delay: 0.0,
            burst_repeats: 0,
            lifetime: [1.0, 2.0],
            speed: [0.2, 1.0],
            angular_speed: [0.0, 0.0],
            direction: Vec3::Y,
            spread_degrees: 20.0,
            size: [0.05, 0.02],
            color_start: Vec4::ONE,
            color_end: Vec4::new(1.0, 1.0, 1.0, 0.0),
            curve: Vec::new(),
            blend: ParticleBlend::Additive,
            style: ParticleStyle::Billboard,
            flipbook: ParticleFlipbook::default(),
            texture: None,
            sub_emitter: None,
            trail_length: 0,
            seed: 0,
            max_particles: DEFAULT_MAX_PARTICLES,
            enabled: true,
        }
    }
}

impl ParticleEmitter {
    /// A copy where every non-finite value is replaced and every range is
    /// ordered and clamped: the simulation and the shader can rely on it.
    pub fn sanitized(&self) -> Self {
        let mut copy = self.clone();
        copy.shape_extent = finite_vec3(copy.shape_extent, Vec3::ONE).max(Vec3::ZERO);
        copy.spawn_rate = finite_or(copy.spawn_rate, 0.0, 0.0);
        copy.burst_interval = finite_or(copy.burst_interval, 0.0, 0.0);
        copy.burst_delay = finite_or(copy.burst_delay, 0.0, 0.0);
        copy.lifetime = ordered_range(copy.lifetime, MIN_LIFETIME);
        copy.speed = ordered_range(copy.speed, 0.0);
        copy.angular_speed = ordered_range(copy.angular_speed, 0.0);
        copy.direction = finite_vec3(copy.direction, Vec3::Y);
        copy.spread_degrees = finite_or(copy.spread_degrees, DEFAULT_SPREAD_DEGREES, 0.0)
            .clamp(0.0, MAX_SPREAD_DEGREES);
        copy.size = [
            finite_or(copy.size[0], 0.0, 0.0),
            finite_or(copy.size[1], 0.0, 0.0),
        ];
        copy.color_start = finite_vec4(copy.color_start, Vec4::ONE);
        copy.color_end = finite_vec4(copy.color_end, Vec4::new(1.0, 1.0, 1.0, 0.0));
        copy.curve = sanitize_curve_keys(&copy.curve);
        copy.flipbook = copy.flipbook.sanitized();
        copy.sub_emitter = copy.sub_emitter.as_ref().map(SubEmitter::sanitized);
        copy.trail_length = copy.trail_length.min(MAX_TRAIL_POINTS);
        copy.max_particles = if copy.max_particles == 0 {
            DEFAULT_MAX_PARTICLES
        } else {
            copy.max_particles.min(MAX_PARTICLES_LIMIT)
        };
        copy
    }

    /// Cosine of the emission cone half angle: `1` is a straight beam.
    pub fn spread_cos(&self) -> f32 {
        self.spread_degrees.to_radians().cos()
    }
}

/// Frame forces the host applies to every particle emitter.
///
/// Inserted as an ECS resource (`Resources`), it reaches the particle pass
/// through the frame submit; absent, the defaults apply. The frame delta is
/// not part of it: the submit uses the renderer's measured frame time (the
/// same value auto-exposure reads).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParticleForces {
    /// Constant acceleration (gravity).
    #[serde(with = "wire_vec3")]
    pub gravity: Vec3,
    /// Constant wind acceleration.
    #[serde(with = "wire_vec3")]
    pub wind: Vec3,
    /// Linear drag coefficient, per second.
    pub drag: f32,
    /// Soft-particle fade distance in world units (`0` is a hard cutoff).
    pub soft_distance: f32,
    /// Depth collision response.
    pub collision: ParticleCollision,
    /// Force field driving the particles besides gravity and wind.
    pub field: ParticleField,
}

impl Default for ParticleForces {
    fn default() -> Self {
        let settings = ParticleSettings::default();
        Self {
            gravity: settings.gravity,
            wind: settings.wind,
            drag: settings.drag,
            soft_distance: settings.soft_distance,
            collision: settings.collision,
            field: settings.field,
        }
    }
}

impl ParticleForces {
    /// The default forces with gravity taken from the physics world.
    #[must_use]
    pub fn from_physics_gravity(gravity: Vec3) -> Self {
        Self {
            gravity,
            ..Self::default()
        }
    }

    /// A copy with non-finite values replaced and negatives clamped: the
    /// same rules as [`ParticleSettings::sanitized`], which the frame apply
    /// also uses.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let settings = self.settings(1.0 / DEFAULT_FRAME_RATE).sanitized();
        Self {
            gravity: settings.gravity,
            wind: settings.wind,
            drag: settings.drag,
            soft_distance: settings.soft_distance,
            collision: settings.collision,
            field: settings.field,
        }
    }

    /// The frame's forces: an explicit resource wins, otherwise the physics
    /// world's gravity fills the default.
    #[must_use]
    pub fn resolved(explicit: Option<Self>, physics_gravity: Option<Vec3>) -> Self {
        explicit
            .or_else(|| physics_gravity.map(Self::from_physics_gravity))
            .unwrap_or_default()
    }

    /// The full settings at frame delta `dt`.
    #[must_use]
    pub fn settings(self, dt: f32) -> ParticleSettings {
        ParticleSettings {
            gravity: self.gravity,
            wind: self.wind,
            drag: self.drag,
            soft_distance: self.soft_distance,
            collision: self.collision,
            field: self.field,
            dt,
        }
    }
}

/// ECS resource naming the material whose base-colour map the particle
/// sprites sample (smoke/fire textures).
///
/// `RenderSubmit` resolves it through the frame's material table and texture
/// cache, like the decal material maps; absent, or with an unbound map, the
/// sprites draw the plain radial disc with the white fallback.
///
/// The index addresses the *frame's* deduplicated material table
/// (`FrameUpload::materials`),
/// which is rebuilt every frame: a stored index is only meaningful for the
/// frame that produced it. Hosts set it from the same extraction they submit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticleTexture(pub MaterialIdx);

/// Frame-level forces, timing and soft-particle distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleSettings {
    /// Constant acceleration (gravity).
    pub gravity: Vec3,
    /// Constant wind acceleration.
    pub wind: Vec3,
    /// Linear drag coefficient, per second.
    pub drag: f32,
    /// Soft-particle fade distance in world units (`0` is a hard cutoff).
    pub soft_distance: f32,
    /// Depth collision response.
    pub collision: ParticleCollision,
    /// Force field driving the particles besides gravity and wind.
    pub field: ParticleField,
    /// Frame delta in seconds, for the spawn accounting and integration.
    pub dt: f32,
}

impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            gravity: DEFAULT_GRAVITY,
            wind: Vec3::ZERO,
            drag: 0.0,
            soft_distance: DEFAULT_SOFT_DISTANCE,
            collision: ParticleCollision::None,
            field: ParticleField::None,
            dt: 1.0 / DEFAULT_FRAME_RATE,
        }
    }
}

impl ParticleSettings {
    /// A copy with non-finite values replaced and negatives clamped.
    pub fn sanitized(&self) -> Self {
        Self {
            gravity: finite_vec3(self.gravity, DEFAULT_GRAVITY),
            wind: finite_vec3(self.wind, Vec3::ZERO),
            drag: finite_or(self.drag, 0.0, 0.0),
            soft_distance: finite_or(self.soft_distance, DEFAULT_SOFT_DISTANCE, 0.0),
            collision: self.collision.sanitized(),
            field: self.field.sanitized(),
            dt: finite_or(self.dt, 1.0 / DEFAULT_FRAME_RATE, 0.0).min(MAX_FRAME_DT),
        }
    }
}

/// One emitter placed in the world by extraction.
#[derive(Debug, Clone, PartialEq)]
pub struct EmitterInstance {
    /// Entity that owns the emitter: the runtime state is keyed by it.
    pub entity: Entity,
    /// Sub-key of the emitter on its entity: `0` for the entity's own
    /// [`ParticleEmitter`], `1 + index` for the emitters of a
    /// [`ParticleEffect`]. Runtime spawn accounting is keyed by
    /// `(entity, slot)`, so several emitters can share one entity.
    pub slot: u32,
    /// The component value (sanitized by extraction).
    pub emitter: ParticleEmitter,
    /// World-space origin (the entity translation).
    pub origin: Vec3,
    /// World-space emission direction (the entity rotation applied).
    pub direction: Vec3,
    /// World rotation of the entity: a sub-emitter places its child with it.
    pub rotation: Quat,
    /// Force set of the [`ParticleEffect`] this emitter came from, if any.
    ///
    /// `None` uses the frame's forces (an explicit [`ParticleForces`]
    /// resource, otherwise the physics gravity default). Submit groups
    /// emitters by their effective forces so several effects simulate with
    /// their own gravity, drag and field.
    pub forces: Option<ParticleForces>,
}

impl EmitterInstance {
    /// Places `emitter` with a world translation and rotation.
    pub fn placed(entity: Entity, emitter: ParticleEmitter, origin: Vec3, rotation: Quat) -> Self {
        let emitter = emitter.sanitized();
        let direction = rotation * emitter.direction;
        Self {
            entity,
            slot: 0,
            emitter,
            origin,
            direction,
            rotation,
            forces: None,
        }
    }

    /// The same emitter under another sub-key of its entity (see
    /// [`Self::slot`]).
    #[must_use]
    pub fn with_slot(mut self, slot: u32) -> Self {
        self.slot = slot;
        self
    }

    /// Attaches the effect's sanitized force set to this emitter.
    #[must_use]
    pub fn with_forces(mut self, forces: ParticleForces) -> Self {
        self.forces = Some(forces);
        self
    }
}

/// One frame's spawn reservation of an emitter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpawnBatch {
    /// Birth id of the first spawn.
    pub first_birth: u32,
    /// Number of spawns.
    pub count: u32,
}

/// Dimensionless tolerance of the accumulated repeating-burst clock relative
/// to one interval; absorbs frame-time rounding without inventing extra
/// bursts for intervals shorter than an absolute time epsilon.
const BURST_RATIO_EPSILON: f64 = 1.0e-6;

/// Per-emitter CPU state that survives frames: the fractional spawn carry,
/// the next birth id, the last reserved burst, the repeating-burst clock and
/// the stable owner id.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EmitterRuntime {
    /// Fractional particle carried into the next frame.
    carry: f32,
    /// Birth id the next spawn gets.
    next_birth: u32,
    /// Authored burst value the last reservation consumed.
    last_burst: u32,
    /// Accumulated time of the repeating-burst schedule, in seconds.
    burst_time: f64,
    /// Bursts already emitted by the repeating-burst schedule.
    bursts_fired: u64,
    /// Repeating schedule the clock is currently running, so a changed
    /// interval, delay or repeat count restarts it at zero.
    schedule_interval: f32,
    /// Delay of [`Self::schedule_interval`].
    schedule_delay: f32,
    /// Repeat count of [`Self::schedule_interval`].
    schedule_repeats: u32,
    /// Stable owner id stamped into the emitter's records (see
    /// [`EmitterRuntimes::entry`]).
    pub(crate) owner: u32,
}

impl EmitterRuntime {
    /// Advances the emitter by `dt` and reserves its spawns.
    ///
    /// The continuous part is `count = floor(carry + rate · dt)`; the
    /// fraction stays in `carry`. Without a repeating schedule (a zero or
    /// non-finite [`ParticleEmitter::burst_interval`]) a changed
    /// [`ParticleEmitter::burst`] (including the first use, which differs
    /// from the initial `0`) reserves its increase once: a one-shot burst
    /// that re-arms only when the authored value moves again.
    ///
    /// With a positive [`ParticleEmitter::burst_interval`] the bursts follow
    /// the accumulated frame time: the first one fires after
    /// [`ParticleEmitter::burst_delay`] (at once for `0`), then one every
    /// interval, each reserving [`ParticleEmitter::burst`] spawns.
    /// [`ParticleEmitter::burst_repeats`] caps the total burst count (`0`
    /// repeats without limit). The birth ids advance by the whole
    /// reservation even for spawns past [`ParticleEmitter::max_particles`]
    /// (they are dropped, never reissued).
    pub fn advance(&mut self, emitter: &ParticleEmitter, dt: f32) -> SpawnBatch {
        let rate = if emitter.spawn_rate.is_finite() {
            emitter.spawn_rate.max(0.0)
        } else {
            0.0
        };
        let step = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.carry += rate * step;
        // Guard against an overflow of the f32 carry before the cast.
        self.carry = self.carry.min(MAX_PARTICLES_LIMIT as f32);
        let rate_count = self.carry as u32;
        self.carry -= rate_count as f32;
        let reserved = self.burst_spawns(emitter, step);
        let count = rate_count.saturating_add(reserved);
        let first_birth = self.next_birth;
        self.next_birth = self.next_birth.wrapping_add(count);
        SpawnBatch {
            first_birth,
            count: count.min(emitter.max_particles),
        }
    }

    /// Spawns of the one-shot or repeating burst for this step.
    fn burst_spawns(&mut self, emitter: &ParticleEmitter, step: f32) -> u32 {
        let interval = finite_or(emitter.burst_interval, 0.0, 0.0);
        if interval <= 0.0 {
            self.burst_time = 0.0;
            self.bursts_fired = 0;
            let reserved = emitter.burst.saturating_sub(self.last_burst);
            self.last_burst = emitter.burst;
            return reserved;
        }
        self.repeating_burst_spawns(emitter, step, interval)
    }

    /// Spawns of the repeating-burst schedule of this step.
    fn repeating_burst_spawns(
        &mut self,
        emitter: &ParticleEmitter,
        step: f32,
        interval: f32,
    ) -> u32 {
        let delay = finite_or(emitter.burst_delay, 0.0, 0.0);
        let repeats = emitter.burst_repeats;
        if self.schedule_interval != interval
            || self.schedule_delay != delay
            || self.schedule_repeats != repeats
        {
            self.burst_time = 0.0;
            self.bursts_fired = 0;
            self.schedule_interval = interval;
            self.schedule_delay = delay;
            self.schedule_repeats = repeats;
        }
        self.last_burst = emitter.burst;
        if repeats != 0 && self.bursts_fired >= u64::from(repeats) {
            return 0;
        }
        self.burst_time += f64::from(step);
        let elapsed = self.burst_time;
        let delay = f64::from(delay);
        let interval = f64::from(interval);
        if elapsed + interval * BURST_RATIO_EPSILON < delay {
            return 0;
        }
        let due = ((elapsed - delay) / interval + BURST_RATIO_EPSILON)
            .floor()
            .max(0.0) as u64;
        let due = due.saturating_add(1);
        let scheduled = if repeats == 0 {
            due
        } else {
            due.min(u64::from(repeats))
        };
        let new_bursts = scheduled.saturating_sub(self.bursts_fired);
        self.bursts_fired = scheduled;
        let reserved = new_bursts.saturating_mul(u64::from(emitter.burst));
        u32::try_from(reserved).unwrap_or(u32::MAX)
    }
}

/// Runtime state of every emitter of the scene, keyed by entity and slot
/// (see [`EmitterInstance::slot`]).
///
/// A runtime also carries the emitter's stable owner id, assigned once from a
/// monotonic counter when the `(entity, slot)` first appears: an emitter keeps
/// its id across frames however the frame's list grows, reorders or disables
/// entries. A removed emitter's id is retired (never reissued until the
/// counter wraps), so records it left behind cannot attribute their events to
/// a later emitter.
#[derive(Debug, Default)]
pub struct EmitterRuntimes {
    entries: HashMap<(Entity, u32), EmitterRuntime>,
    /// Next owner id to hand out; wrapped into the parent range.
    next_owner: u32,
}

impl EmitterRuntimes {
    /// Runtime of `(entity, slot)`, created on first use with the next stable
    /// owner id (below `SUB_EMITTER_OWNER_BASE`).
    pub fn entry(&mut self, entity: Entity, slot: u32) -> &mut EmitterRuntime {
        let owner = self.next_owner % SUB_EMITTER_OWNER_BASE;
        match self.entries.entry((entity, slot)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                self.next_owner = self.next_owner.wrapping_add(1);
                entry.insert(EmitterRuntime {
                    owner,
                    ..EmitterRuntime::default()
                })
            }
        }
    }

    /// Runtime of `(entity, slot)` if it ran before.
    pub fn get(&self, entity: Entity, slot: u32) -> Option<&EmitterRuntime> {
        self.entries.get(&(entity, slot))
    }

    /// Drops the state of emitters that are no longer present.
    pub fn retain_present(&mut self, present: &[(Entity, u32)]) {
        self.entries.retain(|key, _| present.contains(key));
    }

    /// Number of tracked emitters.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no emitter is tracked.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// One emitter of a [`ParticleEffect`]: the component value plus a
/// local-space placement offset.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ParticleEffectEmitter {
    /// Emitter parameters: the same value as the `ParticleEmitter` component.
    pub emitter: ParticleEmitter,
    /// Offset from the effect entity's origin, rotated by its rotation.
    #[serde(with = "wire_vec3", default)]
    pub offset: Vec3,
}

impl ParticleEffectEmitter {
    /// Places this emitter under `slot` of `entity`.
    pub fn placed(
        &self,
        entity: Entity,
        slot: u32,
        origin: Vec3,
        rotation: Quat,
    ) -> EmitterInstance {
        EmitterInstance::placed(
            entity,
            self.emitter.clone(),
            origin + rotation * self.offset,
            rotation,
        )
        .with_slot(slot)
    }
}

/// Reusable particle-effect asset: a set of emitters plus the forces and
/// field they share.
///
/// The asset file is RON ([`Self::from_ron`] / [`Self::to_ron`]). A scene
/// references it with [`ParticleEffectRef`]; the loader parses the file into
/// this value as a component of the referencing entity, and extraction
/// expands its emitters next to the entity's own [`ParticleEmitter`]. The
/// forces are sanitized and anchored to the referencing entity's world origin
/// on extraction, so assets are position-independent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ParticleEffect {
    /// Emitters of the effect, in spawn order.
    #[serde(default)]
    pub emitters: Vec<ParticleEffectEmitter>,
    /// Forces and field applied to every emitter of the effect.
    #[serde(default)]
    pub forces: ParticleForces,
}

impl ornis_core::RegisterComponent for ParticleEffect {
    const COMPONENT_NAME: &'static str = "ParticleEffect";
    // Nested paths: the inspector addresses the force fields inside the
    // `forces` object (the emitter list stays one raw value; each emitter is
    // the `ParticleEmitter` component shape).
    const FIELDS: &'static [ornis_core::FieldMeta] = &[
        ornis_core::FieldMeta {
            name: "emitters",
            path: "emitters",
            type_name: "Vec<ParticleEffectEmitter>",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "gravity",
            path: "forces.gravity",
            type_name: "Vec3",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "wind",
            path: "forces.wind",
            type_name: "Vec3",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "drag",
            path: "forces.drag",
            type_name: "f32",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "soft_distance",
            path: "forces.soft_distance",
            type_name: "f32",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "collision",
            path: "forces.collision",
            type_name: "ParticleCollision",
            writable: true,
        },
        ornis_core::FieldMeta {
            name: "field",
            path: "forces.field",
            type_name: "ParticleField",
            writable: true,
        },
    ];
}

impl ParticleEffect {
    /// Registry name of the component (matches the derive attribute).
    pub const NAME: &str = "ParticleEffect";

    /// A copy with every emitter sanitized and every force value finite.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        Self {
            emitters: self
                .emitters
                .iter()
                .map(|effect_emitter| ParticleEffectEmitter {
                    emitter: effect_emitter.emitter.sanitized(),
                    offset: finite_vec3(effect_emitter.offset, Vec3::ZERO),
                })
                .collect(),
            forces: self.forces.sanitized(),
        }
    }

    /// Parses a RON asset file; the result is sanitized.
    ///
    /// # Errors
    ///
    /// [`ParticleEffectError::Parse`] when the text is not an effect.
    pub fn from_ron(text: &str) -> Result<Self, ParticleEffectError> {
        Ok(ron::from_str::<Self>(text)?.sanitized())
    }

    /// Serializes the effect as pretty RON (the asset file form).
    ///
    /// # Errors
    ///
    /// [`ParticleEffectError::Serialize`] when the effect cannot be written.
    pub fn to_ron(&self) -> Result<String, ParticleEffectError> {
        Ok(ron::ser::to_string_pretty(
            &self.sanitized(),
            ron::ser::PrettyConfig::default(),
        )?)
    }

    /// Appends the effect's emitters to `out`, placed at `origin`/`rotation`
    /// under slots `1..=emitters.len()`: slot `0` is the entity's own
    /// [`ParticleEmitter`], so the two paths never share spawn accounting.
    ///
    /// Each instance carries the effect's sanitized [`Self::forces`] with a
    /// turbulence centre anchored to its placed origin, so the submit can
    /// group emitters by force set instead of applying one frame's forces
    /// to every effect.
    pub fn extend_instances(
        &self,
        entity: Entity,
        origin: Vec3,
        rotation: Quat,
        out: &mut Vec<EmitterInstance>,
    ) {
        let forces = self.forces.sanitized();
        for (index, effect_emitter) in self.emitters.iter().enumerate() {
            let slot = u32::try_from(index + 1).unwrap_or(u32::MAX);
            let instance = effect_emitter.placed(entity, slot, origin, rotation);
            let anchored = ParticleForces {
                field: forces.field.anchored(instance.origin),
                ..forces
            };
            out.push(instance.with_forces(anchored));
        }
    }
}

/// Scene reference to a [`ParticleEffect`] asset file.
///
/// The path is workspace-relative and sandboxed like scene paths. Loading a
/// scene parses each referenced file into a [`ParticleEffect`] component on
/// the same entity; the reference is what a scene file persists, the parsed
/// effect is runtime state (never saved).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, RegisterComponent)]
#[component(name = "ParticleEffectRef")]
pub struct ParticleEffectRef {
    /// Path of the effect asset, e.g. `assets/particles/spark.particle.ron`.
    pub path: String,
}

impl ParticleEffectRef {
    /// Registry name of the component (matches the derive attribute).
    pub const NAME: &str = "ParticleEffectRef";
}

/// Failure parsing or writing a [`ParticleEffect`] asset.
#[derive(Debug, thiserror::Error)]
pub enum ParticleEffectError {
    /// The RON text is not a particle effect.
    #[error("particle effect RON: {0}")]
    Parse(#[from] ron::error::SpannedError),
    /// The effect could not be written as RON.
    #[error("particle effect RON serialization: {0}")]
    Serialize(#[from] ron::error::Error),
}

/// Replaces a non-finite `value` with zero.
fn finite_scalar(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

/// Replaces non-finite `value` with `fallback` and clamps to `min`.
fn finite_or(value: f32, fallback: f32, min: f32) -> f32 {
    if value.is_finite() {
        value.max(min)
    } else {
        fallback
    }
}

/// Sanitizes `keys` into a time-ordered, deduplicated, capped list of interior
/// keys.
///
/// Every key is sanitized ([`ParticleCurveKey::sanitized`]) and keys at the
/// endpoint times `0`/`1` are dropped: the endpoints own those values (a key at
/// `0` would replace the start, a key at `1` is always discarded by the end),
/// so a curve only ever carries keys strictly inside `(0, 1)`. The list is
/// sorted by time, the first key at a repeated time wins, and at most
/// [`MAX_CURVE_KEYS`](ornis_gpu_abi::particles::MAX_CURVE_KEYS) remain: the
/// record's fixed curve region.
fn sanitize_curve_keys(keys: &[ParticleCurveKey]) -> Vec<ParticleCurveKey> {
    let mut sanitized: Vec<ParticleCurveKey> = keys
        .iter()
        .map(|key| key.sanitized())
        .filter(|key| key.time > 0.0 && key.time < 1.0)
        .collect();
    sanitized.sort_by(|a, b| a.time.total_cmp(&b.time));
    sanitized.dedup_by(|later, earlier| later.time <= earlier.time);
    sanitized.truncate(MAX_CURVE_KEYS as usize);
    sanitized
}

/// Orders a range pair and raises both ends to `min`.
fn ordered_range(range: [f32; 2], min: f32) -> [f32; 2] {
    let first = finite_or(range[0], min, min);
    let second = finite_or(range[1], min, min);
    [first.min(second), first.max(second)]
}

/// Replaces non-finite lanes of `value` with the lanes of `fallback`.
fn finite_vec3(value: Vec3, fallback: Vec3) -> Vec3 {
    Vec3::new(
        if value.x.is_finite() {
            value.x
        } else {
            fallback.x
        },
        if value.y.is_finite() {
            value.y
        } else {
            fallback.y
        },
        if value.z.is_finite() {
            value.z
        } else {
            fallback.z
        },
    )
}

/// Replaces non-finite lanes of `value` with the lanes of `fallback`.
fn finite_vec4(value: Vec4, fallback: Vec4) -> Vec4 {
    Vec4::new(
        if value.x.is_finite() {
            value.x
        } else {
            fallback.x
        },
        if value.y.is_finite() {
            value.y
        } else {
            fallback.y
        },
        if value.z.is_finite() {
            value.z
        } else {
            fallback.z
        },
        if value.w.is_finite() {
            value.w
        } else {
            fallback.w
        },
    )
}

/// Serializes a `Vec3` as a triple of numbers.
mod wire_vec3 {
    use glam::Vec3;
    use serde::Deserialize;
    use serde::Deserializer;
    use serde::Serialize as _;
    use serde::Serializer;

    /// Writes `value` as `(x, y, z)`.
    // qual:allow(test_quality, untested) reason: "serde field adapter: exercised through the component round-trip test, which the call graph cannot see"
    pub(crate) fn serialize<S: Serializer>(value: &Vec3, serializer: S) -> Result<S::Ok, S::Error> {
        (value.x, value.y, value.z).serialize(serializer)
    }

    /// Reads `(x, y, z)` into a `Vec3`.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec3, D::Error> {
        let (x, y, z) = <(f32, f32, f32)>::deserialize(deserializer)?;
        Ok(Vec3::new(x, y, z))
    }
}

/// Serializes a `Vec4` as four numbers.
mod wire_vec4 {
    use glam::Vec4;
    use serde::Deserialize;
    use serde::Deserializer;
    use serde::Serialize as _;
    use serde::Serializer;

    /// Writes `value` as `(x, y, z, w)`.
    // qual:allow(test_quality, untested) reason: "serde field adapter: exercised through the component round-trip test, which the call graph cannot see"
    pub(crate) fn serialize<S: Serializer>(value: &Vec4, serializer: S) -> Result<S::Ok, S::Error> {
        (value.x, value.y, value.z, value.w).serialize(serializer)
    }

    /// Reads `(x, y, z, w)` into a `Vec4`.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec4, D::Error> {
        let (x, y, z, w) = <(f32, f32, f32, f32)>::deserialize(deserializer)?;
        Ok(Vec4::new(x, y, z, w))
    }
}
