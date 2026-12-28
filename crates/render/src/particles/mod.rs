//! GPU-simulated particle emitters, CPU reference, colliders, and `Renderer3D`
//! integration.
//!
//! The core particle subsystem lives in [`ornis_render_particles`] and is
//! re-exported here verbatim to preserve `ornis_render::particles::*`.
//! `Renderer3D` entry points and the material-table sprite atlas builder stay
//! in `ornis-render` because they bind directly to `GpuTexturedMaterials` and
//! `Renderer3D`'s internal frame state.

mod gpu_renderer;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod sprite_atlas;

#[cfg(test)]
mod tests;

pub use ornis_render_particles::*;
