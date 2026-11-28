//! Scalar wave math a shader kernel calls across a crate boundary.
//!
//! Every function here is deliberately **not** `#[inline]`: rustc then emits a
//! plain `pub fn` as a definition in this crate's module and a `declare` in the
//! caller's, so a shader that calls one only translates when the whole
//! dependency closure is linked into one module (see
//! `crates/gpu-shaders-cross-crate` and `onnx_llvm2gpu::translate_modules_*`).
//! A crate full of `#[inline(always)]` wrappers would prove nothing: those are
//! folded into the caller and never cross a boundary.
//!
//! The arithmetic stays in the translator's subset — scalar `f32`, one natural
//! loop with a single exit, `if`/`else` — because the point of the fixture is
//! the *boundary*, not the body. It is `no_std` and allocates nothing.

#![no_std]
#![warn(missing_docs)]

/// End of the input range [`smoothstep`] interpolates over (see [`wave`]).
const WAVE_EDGE0: f32 = -1.0;
/// Start of that range the other way round.
const WAVE_EDGE1: f32 = 1.0;
/// Half amplitude of the wave, so [`wave`] stays inside `phase ± 0.5`.
const WAVE_AMPLITUDE: f32 = 0.5;
/// Cubic Hermite coefficients of `smoothstep`: `t²(3 − 2t)`.
const HERMITE_SCALE: f32 = 3.0;
/// Coefficient of the `t²` term in that polynomial.
const HERMITE_TAPER: f32 = 2.0;

/// Smooth Hermite interpolation between two edges.
///
/// Returns `0` at `edge0`, `1` at `edge1`, and clamps outside them. Not
/// `#[inline]`, so the body stays in this crate's module.
#[must_use]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (HERMITE_SCALE - HERMITE_TAPER * t)
}

/// One damped wave step: `smoothstep` shaped, scaled, plus a phase offset.
///
/// Calls [`smoothstep`] across the same boundary, so the linked module has one
/// crate calling another *and* both being lowered into the shader.
#[must_use]
pub fn wave(x: f32, phase: f32) -> f32 {
    smoothstep(WAVE_EDGE0, WAVE_EDGE1, x) * WAVE_AMPLITUDE + phase
}

/// A loop the translator must lower as a loop, not unroll: sum of `n` copies
/// of `x` weighted by their index, with a single exit.
///
/// This is the shape `opt-level=1` keeps structured; it exists so the fixture
/// exercises multi-block control flow in a helper of another crate, not only
/// straight-line arithmetic. It only stays a loop when `n` is not a constant at
/// the call site — the fixture passes a uniform, so the trip count is unknown
/// until the shader runs.
#[must_use]
pub fn weighted_sum(x: f32, n: u32) -> f32 {
    let mut total = 0.0;
    let mut i = 0u32;
    while i < n {
        total += x * (i as f32);
        i += 1;
    }
    total
}
