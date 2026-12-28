//! Sky, HDRI environments, procedural Preetham atmosphere, and GPU-baked
//! split-sum image-based lighting (IBL) extracted from `ornis-render`.

#![warn(missing_docs)]

/// Image-based lighting: environment cubes, BRDF LUT, and GPU upload targets.
pub mod ibl;
/// Sky and environment maps: HDRI cubes, procedural sky, and colour sampling.
pub mod sky;
/// Generated WGSL resource table and source for the GPU sky/IBL bake pass.
pub mod sky_bake_generated;
/// GPU compute bake of the sky cube and split-sum IBL.
pub mod sky_gpu;
mod sky_gpu_io;
mod sky_gpu_read;
mod sky_gpu_upload;
mod sky_preetham;
