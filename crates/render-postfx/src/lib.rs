//! Post-processing subsystems extracted from `ornis-render`:
//!
//! - [`antialias`]: mode selection, temporal jitter, and CPU resolve kernels (TAA, FXAA, SMAA).
//! - [`ao`]: screen-space ambient occlusion (SSAO + GTAO).
//! - [`auto_exposure`]: log-luminance histogram + EV adaptation compute passes.
//! - [`color_grading`]: white balance, lift/gamma/gain, 3D LUT, tone-mapping, and vignette.
//! - [`composite`]: legacy final PBR/UI blend pass and its generated WGSL shader.

#![warn(missing_docs)]

/// Anti-aliasing: mode selection, temporal jitter, and CPU resolve kernels (TAA, FXAA, SMAA).
pub mod antialias;

/// Screen-space ambient occlusion (classic SSAO plus GTAO).
pub mod ao;

/// Auto-exposure: log-luminance histogram, EV smoothing, and manual/auto exposure mode.
pub mod auto_exposure;

/// Color grading: lift/gamma/gain, white balance, 3D LUT, tone-mappers, and vignette.
pub mod color_grading;

/// Final PBR/UI blend pass (legacy path).
pub mod composite;

/// Translated WGSL source and resource table for the legacy composite pass.
pub mod composite_generated;

/// Fullscreen fade overlay applied at the end of the HDR composite pass.
pub mod screen_fade;

pub use color_grading::{ColorGrading, Lut3d, LutError, Tonemapper, Vignette, WhiteBalance};
pub use screen_fade::ScreenFade;
