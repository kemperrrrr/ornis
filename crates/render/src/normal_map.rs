//! CPU reference for tangent-space normals and occlusion.
//!
//! The generator, the decode and the occlusion product live in
//! `ornis-texture`, so the glTF importer and the renderer share one
//! implementation. This module re-exports that reference: mesh upload bakes
//! tangents with it, and the headless gate compares the GPU frame against
//! [`decode_normal_map`] and [`apply_tbn`].

pub use ornis_texture::{
    apply_tbn, combine_occlusion, decode_normal_map, mikktspace_tangents, occlusion_factor,
};
