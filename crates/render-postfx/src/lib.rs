//! Post-processing subsystems extracted from `ornis-render`:
//!
//! - [`auto_exposure`]: log-luminance histogram + EV adaptation compute passes.
//! - [`color_grading`]: white balance, lift/gamma/gain, 3D LUT, tone-mapping, and vignette.

#![warn(missing_docs)]

/// Auto-exposure: log-luminance histogram, EV smoothing, and manual/auto exposure mode.
pub mod auto_exposure;

/// Color grading: lift/gamma/gain, white balance, 3D LUT, tone-mappers, and vignette.
pub mod color_grading;

pub use color_grading::{ColorGrading, Lut3d, LutError, Tonemapper, Vignette, WhiteBalance};
