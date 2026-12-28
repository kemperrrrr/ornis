//! Sprite collection, layer sorting and vertex generation for one draw.

use std::ops::Range;

use super::atlas::SpriteSheet;
use super::sprite::{Sprite, SpriteBlend};

/// Triangles per sprite quad (two triangles).
const TRIANGLES_PER_SPRITE: u32 = 2;
/// Vertices per triangle.
const VERTICES_PER_TRIANGLE: u32 = 3;
/// Vertices one sprite emits.
pub const VERTICES_PER_SPRITE: u32 = TRIANGLES_PER_SPRITE * VERTICES_PER_TRIANGLE;
/// Floats per interleaved vertex: position `xy`, uv `uv`, color `rgba`.
pub const VERTEX_FLOATS: usize = 8;
/// Half a texel in normalized units: the inset that keeps linear sampling
/// inside its own frame.
const HALF_TEXEL: f32 = 0.5;

/// Texel magnification rule of the atlas sampler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FilterMode {
    /// One texel per fragment: crisp pixel art at any scale.
    #[default]
    Nearest,
    /// Bilinear interpolation: smooth scaling of photographic art.
    Linear,
}

/// Out-of-range addressing rule of the atlas sampler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AddressMode {
    /// Clamp to the edge texel (no wrapping).
    #[default]
    ClampToEdge,
    /// Tile the atlas.
    Repeat,
    /// Tile mirrored.
    MirrorRepeat,
}

/// One interleaved sprite vertex, laid out for the GPU pipeline.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SpriteVertex {
    /// 2D world-space position.
    pub position: [f32; 2],
    /// Atlas texture coordinate.
    pub uv: [f32; 2],
    /// Linear RGBA tint.
    pub color: [f32; 4],
}

/// A contiguous slice of vertices sharing one blend mode.
///
/// Runs are in draw order: rasterizing them in sequence with blending on
/// gives the layer order of the batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteRun {
    /// Blend mode of every vertex in the run.
    pub blend: SpriteBlend,
    /// Vertex range in [`PreparedBatch::vertices`].
    pub vertices: Range<u32>,
}

/// Sorted vertices and their blend runs, ready to upload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreparedBatch {
    vertices: Vec<SpriteVertex>,
    runs: Vec<SpriteRun>,
}

impl PreparedBatch {
    /// Interleaved vertices in draw order.
    pub fn vertices(&self) -> &[SpriteVertex] {
        &self.vertices
    }

    /// Blend runs covering every vertex exactly once, in order.
    pub fn runs(&self) -> &[SpriteRun] {
        &self.runs
    }

    /// True when there is nothing to draw.
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }
}

/// Sprites of one sheet, collected per frame and sorted by layer.
///
/// Pushing is cheap (a `Vec` append); the sort and vertex expansion happen
/// once in [`prepare`](Self::prepare). Within a layer, sprites keep their
/// insertion order (stable sort), so a caller can control ties.
///
/// `filter` and `address` configure the sampler the GPU pass builds;
/// `sheet` says which atlas every queued sprite's UVs refer to.
#[derive(Debug, Clone)]
pub struct SpriteBatch {
    /// Atlas the queued sprites sample.
    pub sheet: SpriteSheet,
    /// Sampler magnification rule.
    pub filter: FilterMode,
    /// Sampler addressing rule.
    pub address: AddressMode,
    sprites: Vec<Sprite>,
}

impl SpriteBatch {
    /// Empty batch sampling `sheet` with nearest/clamp (the pixel-art
    /// default).
    pub fn new(sheet: SpriteSheet) -> Self {
        Self {
            sheet,
            filter: FilterMode::Nearest,
            address: AddressMode::ClampToEdge,
            sprites: Vec::new(),
        }
    }

    /// Appends one sprite.
    pub fn push(&mut self, sprite: Sprite) {
        self.sprites.push(sprite);
    }

    /// Appends every sprite of `sprites`.
    pub fn extend(&mut self, sprites: impl IntoIterator<Item = Sprite>) {
        self.sprites.extend(sprites);
    }

    /// Drops every sprite, keeping the sheet and sampler settings.
    pub fn clear(&mut self) {
        self.sprites.clear();
    }

    /// Number of queued sprites.
    pub fn len(&self) -> usize {
        self.sprites.len()
    }

    /// True when no sprite is queued.
    pub fn is_empty(&self) -> bool {
        self.sprites.is_empty()
    }

    /// Indices of the sprites in draw order: ascending layer, stable within
    /// a layer.
    pub fn sorted_indices(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.sprites.len()).collect();
        order.sort_by_key(|index| self.sprites[*index].layer);
        order
    }

    /// Sorts the sprites and expands them into vertices and blend runs.
    ///
    /// With [`FilterMode::Linear`] every UV rectangle is inset by half a
    /// texel first, so filtering never reads a neighbouring frame.
    pub fn prepare(&self) -> PreparedBatch {
        let half_texel = [
            HALF_TEXEL / self.sheet.texture_size[0] as f32,
            HALF_TEXEL / self.sheet.texture_size[1] as f32,
        ];
        let mut vertices = Vec::with_capacity(self.sprites.len() * VERTICES_PER_SPRITE as usize);
        let mut runs: Vec<SpriteRun> = Vec::new();
        for index in self.sorted_indices() {
            let mut sprite = self.sprites[index];
            if self.filter == FilterMode::Linear {
                sprite.uv = sprite.uv.inset(half_texel);
            }
            let start = vertices.len() as u32;
            push_quad(&mut vertices, &sprite);
            match runs.last_mut() {
                Some(run) if run.blend == sprite.blend => {
                    run.vertices.end = start + VERTICES_PER_SPRITE;
                }
                _ => runs.push(SpriteRun {
                    blend: sprite.blend,
                    vertices: start..start + VERTICES_PER_SPRITE,
                }),
            }
        }
        PreparedBatch { vertices, runs }
    }
}

/// Appends the two triangles of `sprite` (top-left, top-right, bottom-left,
/// then top-right, bottom-right, bottom-left).
fn push_quad(vertices: &mut Vec<SpriteVertex>, sprite: &Sprite) {
    let [top_left, top_right, bottom_left, bottom_right] = sprite.corners();
    let corners = [
        (top_left, false, false),
        (top_right, true, false),
        (bottom_left, false, true),
        (top_right, true, false),
        (bottom_right, true, true),
        (bottom_left, false, true),
    ];
    vertices.extend(corners.map(|(position, right, bottom)| SpriteVertex {
        position,
        uv: sprite.uv_at(right, bottom),
        color: sprite.color,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprite2d::atlas::UvRect;
    use ornis_render_core::TextureHandle;

    fn sheet() -> SpriteSheet {
        SpriteSheet::new(TextureHandle::from_raw(0), [16, 16], [8, 8]).expect("sheet")
    }

    fn sprite(layer: i32, blend: SpriteBlend) -> Sprite {
        Sprite::new(UvRect::FULL, [8.0, 8.0])
            .on_layer(layer)
            .blended(blend)
    }

    #[test]
    fn layers_sort_and_ties_keep_insertion_order() {
        let mut batch = SpriteBatch::new(sheet());
        batch.push(sprite(2, SpriteBlend::Alpha));
        batch.push(sprite(-1, SpriteBlend::Alpha));
        batch.push(sprite(2, SpriteBlend::Additive));
        assert_eq!(batch.sorted_indices(), [1, 0, 2]);
        assert_eq!(batch.len(), 3);
        assert!(!batch.is_empty());
        batch.clear();
        assert!(batch.is_empty());
    }

    #[test]
    fn runs_split_at_blend_changes_and_cover_all_vertices() {
        let mut batch = SpriteBatch::new(sheet());
        batch.extend([
            sprite(0, SpriteBlend::Alpha),
            sprite(1, SpriteBlend::Alpha),
            sprite(2, SpriteBlend::Additive),
            sprite(3, SpriteBlend::Alpha),
            sprite(4, SpriteBlend::Opaque),
        ]);
        let prepared = batch.prepare();
        assert_eq!(prepared.vertices().len(), 5 * 6);
        let runs = prepared.runs();
        assert_eq!(runs.len(), 4);
        assert_eq!(runs[0].blend, SpriteBlend::Alpha);
        assert_eq!(runs[0].vertices, 0..12);
        assert_eq!(runs[1].blend, SpriteBlend::Additive);
        assert_eq!(runs[1].vertices, 12..18);
        assert_eq!(runs[2].blend, SpriteBlend::Alpha);
        assert_eq!(runs[3].blend, SpriteBlend::Opaque);
        assert_eq!(runs[3].vertices.end, 30);
        let covered: u32 = runs.iter().map(|run| run.vertices.len() as u32).sum();
        assert_eq!(covered, prepared.vertices().len() as u32);
    }

    #[test]
    fn empty_batch_prepares_nothing() {
        let prepared = SpriteBatch::new(sheet()).prepare();
        assert!(prepared.is_empty());
        assert!(prepared.runs().is_empty());
    }

    #[test]
    fn quad_triangles_carry_corner_positions_and_uvs() {
        let uv = UvRect::new([0.25, 0.5], [0.75, 1.0]);
        let mut batch = SpriteBatch::new(sheet());
        batch.push(
            Sprite::new(uv, [2.0, 4.0])
                .at([5.0, 5.0])
                .anchored([0.0, 0.0]),
        );
        let prepared = batch.prepare();
        let v = prepared.vertices();
        // Top-left of the quad.
        assert_eq!(v[0].position, [5.0, 5.0]);
        assert_eq!(v[0].uv, [0.25, 0.5]);
        // Second triangle starts at the top-right corner.
        assert_eq!(v[3], v[1]);
        assert_eq!(v[4].position, [7.0, 9.0]);
        assert_eq!(v[4].uv, [0.75, 1.0]);
        // Both bottom vertices share the bottom edge.
        assert_eq!(v[2].position[1], 9.0);
        assert_eq!(v[5].position[1], 9.0);
    }

    #[test]
    fn linear_filtering_insets_uvs_by_half_a_texel() {
        let uv = UvRect::new([0.0, 0.0], [0.5, 0.5]);
        let mut batch = SpriteBatch::new(sheet());
        batch.push(Sprite::new(uv, [8.0, 8.0]));
        let nearest = batch.prepare();
        assert_eq!(nearest.vertices()[0].uv, [0.0, 0.0]);
        batch.filter = FilterMode::Linear;
        let linear = batch.prepare();
        let half = 0.5 / 16.0;
        assert!((linear.vertices()[0].uv[0] - half).abs() < 1.0e-6);
        assert!((linear.vertices()[0].uv[1] - half).abs() < 1.0e-6);
        assert!((linear.vertices()[4].uv[0] - (0.5 - half)).abs() < 1.0e-6);
    }
}
