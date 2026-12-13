//! Shared layout of the deferred decal instance and its mask parameters.
//!
//! The host packs a `DecalInstance` and the shader reads the same words; both
//! sides import these constants instead of restating the layout, and the host
//! asserts at compile time that its word count matches
//! [`DECAL_WORDS`](crate::decal::DECAL_WORDS).

/// `f32` words of the world-to-local matrix (`mat4`).
pub const MODEL_WORDS: u32 = 16;
/// First word of the base colour.
pub const COLOR_OFFSET: u32 = MODEL_WORDS;
/// Alpha lane of the base colour: the strongest mask.
pub const COLOR_ALPHA: u32 = 3;
/// First word of the material parameters.
pub const PARAMS_OFFSET: u32 = COLOR_OFFSET + 4;
/// Roughness lane of the parameters.
pub const PARAM_ROUGHNESS: u32 = 0;
/// Metalness lane of the parameters.
pub const PARAM_METALLIC: u32 = 1;
/// Cosine of the normal cutoff, lane of the parameters.
pub const PARAM_CUTOFF: u32 = 2;
/// Tangent-space normal scale, lane of the parameters (`0` disables the map).
pub const PARAM_NORMAL_SCALE: u32 = 3;
/// First word of the receiver mask.
pub const MASK_OFFSET: u32 = PARAMS_OFFSET + 4;
/// Receiver-mask lane: bit `n` paints layer `n`.
pub const PARAM_RECEIVER: u32 = 0;
/// `f32` words of one decal: `mat4` inverse model, `vec4` colour, `vec4`
/// params, `vec4` receiver mask.
pub const DECAL_WORDS: u32 = MASK_OFFSET + 4;
/// Width of the mask fade at the box walls, in local `[-1, 1]` units.
pub const EDGE_FADE: f32 = 0.15;
/// Tolerance of the normal-cutoff comparison.
///
/// The CPU reference and the GPU reconstruct the surface normal differently,
/// so an exact comparison against `cos(cutoff)` would accept or drop a pixel
/// depending on the last bit.
pub const COS_EPS: f32 = 1.0e-4;
