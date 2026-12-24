//! 2D sprite rendering: atlas frames, layer-sorted batching, pixel-art
//! filtering and alpha/additive blending.
//!
//! The module is split along the frame path: [`atlas`](crate::sprite2d::atlas) turns a texture and a
//! frame grid into normalized UV rectangles, [`sprite`](crate::sprite2d::sprite) is the per-quad
//! description (position, size, anchor, tint, layer, blend), [`batch`](crate::sprite2d::batch)
//! collects sprites, sorts them by layer and expands them into interleaved
//! vertices with one blend run per contiguous mode, [`camera`](crate::sprite2d::camera) is the
//! orthographic 2D view with world/screen conversion, and [`gpu`](crate::sprite2d::gpu) uploads the
//! batch through the generated `ornis-gpu-sprite2d` pipelines.
//!
//! Pixel-art crispness comes from the sampler, not the shader: the batch
//! defaults to [`FilterMode::Nearest`](crate::sprite2d::batch::FilterMode::Nearest) with clamped addressing, and the GPU
//! pass builds its samplers per filter/address pair.
//!
//! # Example
//!
//! ```no_run
//! use ornis_render::sprite2d::{Sprite, SpriteBatch, SpriteSheet};
//! use ornis_render::textures::TextureHandle;
//!
//! let sheet = SpriteSheet::new(TextureHandle::from_raw(0), [256, 256], [16, 16])?;
//! let mut batch = SpriteBatch::new(sheet);
//! if let Some(uv) = sheet.frame(3) {
//!     batch.push(Sprite::new(uv, [16.0, 16.0]).at([32.0, 48.0]).on_layer(1));
//! }
//! # Ok::<(), ornis_render::sprite2d::SheetError>(())
//! ```

pub mod atlas;
pub mod batch;
pub mod camera;
pub mod gpu;
mod pipeline;
#[cfg(test)]
mod pixel_tests;
pub mod sprite;

pub use atlas::{SheetError, SpriteSheet, UvRect};
pub use batch::{
    AddressMode, FilterMode, PreparedBatch, SpriteBatch, SpriteRun, SpriteVertex,
    VERTICES_PER_SPRITE,
};
pub use camera::{Camera2d, Camera2dError};
pub use gpu::{SpriteDraw, SpriteRenderer2D, clear_target};
pub use sprite::{Sprite, SpriteBlend};
