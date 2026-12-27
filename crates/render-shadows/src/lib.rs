//! Shadow subsystems extracted from `ornis-render`:
//!
//! - [`math`]: directional, cascaded (CSM), spot, and point-cube shadow matrices and constants.
//! - [`shadow_atlas`]: budgeted square shadow atlas with importance scoring, hysteresis, and static caching.
//! - [`ies`]: IES photometric profile packing, slot validation, and GPU `R32Float` atlas.

#![warn(missing_docs)]

/// IES photometric atlas: profile packing, slot validation, and GPU texture upload.
pub mod ies;

/// Cascaded shadow map (CSM) splits, frustum slicing, and texel-snapped projections.
pub mod csm;

/// Pure shadow matrix math and constants (directional, CSM, spot, point cube).
pub mod math;

/// Budgeted shadow atlas for local lights (point and spot) and shelf packing.
pub mod shadow_atlas;
