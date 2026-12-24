//! Streaming tilemap geometry: the visible window as one indexed mesh.
//!
//! The window is chunk-aligned: every map chunk inside the visible cell range
//! owns a fixed vertex slot in every layer, so a single dirty chunk is one
//! contiguous `write_buffer` instead of a rebuild. Layers are laid out bottom
//! to top and drawn with one indexed draw: opaque and alpha-blended tiles both
//! composite in primitive order, which is exactly the layer order.
//!
//! Empty cells keep their slot with a degenerate quad: a fixed layout is what
//! makes partial updates cheap, and a zero-area triangle rasterizes nothing.

use wgpu::util::DeviceExt as _;

use super::map::{CHUNK_SIZE, Cell, CellRange, Chunk, TileMap, View2d};
use super::tileset::{TileId, TileSet};
use crate::mesh::{Mesh, Vertex};

/// Vertices per tile quad.
const QUAD_VERTICES: u32 = 4;
/// Indices per tile quad (two triangles).
const QUAD_INDICES: u32 = 6;
/// Cells per chunk.
const CHUNK_CELLS: u32 = CHUNK_SIZE * CHUNK_SIZE;
/// Surface normal of every tile (facing the camera).
const TILE_NORMAL: [f32; 3] = [0.0, 0.0, 1.0];
/// Surface tangent of every tile.
const TILE_TANGENT: [f32; 3] = [1.0, 0.0, 0.0];
/// Bitangent sign for the identity UV frame.
const TILE_HANDEDNESS: [f32; 2] = [1.0, 0.0];
/// Half a span: half a texel of UV inset, half the diagonal.
const HALF: f32 = 0.5;
/// World-depth step per layer: higher layers sit closer to the camera so the
/// g-buffer's depth test lets them overdraw coplanar lower tiles.
const LAYER_DEPTH: f32 = 1.0e-3;
/// Quad corner index of the top-left vertex.
const CORNER_TOP_LEFT: u32 = 0;
/// Quad corner index of the top-right vertex.
const CORNER_TOP_RIGHT: u32 = 1;
/// Quad corner index of the bottom-left vertex.
const CORNER_BOTTOM_LEFT: u32 = 2;
/// Quad corner index of the bottom-right vertex.
const CORNER_BOTTOM_RIGHT: u32 = 3;
/// Lane of `[min_x, min_y, max_x, max_y]` holding `min_x`.
const RECT_MIN_X: usize = 0;
/// Lane of the rectangle holding `min_y`.
const RECT_MIN_Y: usize = 1;
/// Lane of the rectangle holding `max_x`.
const RECT_MAX_X: usize = 2;
/// Lane of the rectangle holding `max_y`.
const RECT_MAX_Y: usize = 3;

/// What one [`TilemapMesh::sync`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TilemapSync {
    /// True when the visible window moved and the mesh was rebuilt.
    pub rebuilt: bool,
    /// Chunks re-uploaded (dirty chunks inside the window).
    pub chunks: u32,
}

/// Fixed vertex-slot layout of a chunk-aligned window.
///
/// Pure arithmetic over chunk counts and layers; the mesh owns one of these
/// next to its buffers so the slot math is testable without a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowLayout {
    /// First chunk (top-left) of the window.
    pub chunk_min: Chunk,
    /// Chunks of the window along `x` and `y`.
    pub chunks: [u32; 2],
    /// Layers the slots were sized for.
    pub layers: usize,
}

impl WindowLayout {
    /// Layout covering the chunks of `range` for `layers` layers.
    pub fn new(range: CellRange, layers: usize) -> Self {
        let chunk_min = Chunk::of(range.min);
        let last_cell = Cell::new(range.max.x.max(range.min.x), range.max.y.max(range.min.y));
        let last = Chunk::of(last_cell);
        Self {
            chunk_min,
            chunks: [
                (last.x - chunk_min.x + 1) as u32,
                (last.y - chunk_min.y + 1) as u32,
            ],
            layers,
        }
    }

    /// Chunk slots of one layer.
    pub fn slots(&self) -> u32 {
        self.chunks[0] * self.chunks[1]
    }

    /// Slot index of `chunk`, or `None` outside the window.
    pub fn slot(&self, chunk: Chunk) -> Option<u32> {
        // Checked: public chunk coordinates can be arbitrarily far apart.
        let x = u32::try_from(chunk.x.checked_sub(self.chunk_min.x)?).ok()?;
        let y = u32::try_from(chunk.y.checked_sub(self.chunk_min.y)?).ok()?;
        if x >= self.chunks[0] || y >= self.chunks[1] {
            return None;
        }
        Some(y * self.chunks[0] + x)
    }

    /// Chunk of `slot`: inverse of [`Self::slot`].
    pub fn chunk_of_slot(&self, slot: u32) -> Chunk {
        Chunk {
            x: self.chunk_min.x + (slot % self.chunks[0]) as i32,
            y: self.chunk_min.y + (slot / self.chunks[0]) as i32,
        }
    }

    /// Vertex index where `(layer, slot)` starts.
    pub fn slot_vertex(&self, layer: usize, slot: u32) -> u32 {
        ((layer as u32 * self.slots() + slot) * CHUNK_CELLS) * QUAD_VERTICES
    }

    /// Total vertices of the window.
    pub fn vertex_count(&self) -> u32 {
        self.layers as u32 * self.slots() * CHUNK_CELLS * QUAD_VERTICES
    }
}

/// One indexed mesh covering the visible tilemap window.
pub struct TilemapMesh {
    mesh: Mesh,
    range: CellRange,
    layout: WindowLayout,
}

impl TilemapMesh {
    /// Builds the mesh for the current visible window of `map`.
    ///
    /// The map's dirty chunks are drained: the freshly built mesh already
    /// reflects them, and a later [`sync`](Self::sync) must not re-upload
    /// them.
    pub fn new(device: &wgpu::Device, map: &mut TileMap, tileset: &TileSet, view: &View2d) -> Self {
        let range = map.visible_range(view);
        let layout = WindowLayout::new(range, map.layer_count());
        let mut mesh = Self {
            mesh: empty_mesh(device),
            range,
            layout,
        };
        mesh.rebuild(device, map, tileset);
        drain_dirty(map);
        mesh
    }

    /// The drawable mesh.
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    /// Brings the mesh up to date with `map` and `view`.
    ///
    /// A moved or resized window rebuilds the mesh (bounded by the viewport);
    /// otherwise every dirty chunk inside the window is re-uploaded
    /// individually. Dirty chunks outside the window are dropped: a move
    /// rebuilds, so they are re-uploaded when the window reaches them.
    // qual:allow(iosp) reason: "one streaming step: compare the window, then either rebuild or upload each dirty chunk"
    pub fn sync(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        map: &mut TileMap,
        tileset: &TileSet,
        view: &View2d,
    ) -> TilemapSync {
        let range = map.visible_range(view);
        if range != self.range || map.layer_count() != self.layout.layers {
            self.range = range;
            self.layout = WindowLayout::new(range, map.layer_count());
            self.rebuild(device, map, tileset);
            // The rebuilt mesh already reflects every dirty chunk.
            drain_dirty(map);
            return TilemapSync {
                rebuilt: true,
                chunks: 0,
            };
        }
        let mut chunks = 0;
        for layer in 0..map.layer_count() {
            for chunk in map.take_dirty(layer) {
                if self.layout.slot(chunk).is_some() {
                    self.write_chunk(queue, map, tileset, layer, chunk);
                    chunks += 1;
                }
            }
        }
        TilemapSync {
            rebuilt: false,
            chunks,
        }
    }

    /// Recreates both buffers and fills every slot from the map.
    ///
    /// A map without layers gets the placeholder mesh: wgpu rejects
    /// zero-sized buffers, and there is nothing to draw.
    // qual:allow(iosp) reason: "one allocation pass: gather the vertices, derive the static index list, then upload"
    // qual:allow(dry, boilerplate) reason: "wgpu buffer descriptors are struct literals with one non-default field each"
    fn rebuild(&mut self, device: &wgpu::Device, map: &TileMap, tileset: &TileSet) {
        if self.layout.layers == 0 {
            self.mesh = empty_mesh(device);
            return;
        }
        let vertex_count = self.layout.vertex_count();
        let mut vertices = Vec::with_capacity(vertex_count as usize);
        for layer in 0..self.layout.layers {
            for slot in 0..self.layout.slots() {
                let chunk = self.layout.chunk_of_slot(slot);
                QuadWriter::new(&mut vertices, map, tileset).chunk(layer, chunk);
            }
        }
        let indices = indices_for(vertex_count / QUAD_VERTICES);
        self.mesh = Mesh {
            vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("tilemap vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            }),
            index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("tilemap indices"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            num_indices: indices.len() as u32,
            vertex_count: vertices.len() as u32,
            // Tiles are placed in world coordinates, not around the object
            // origin, so a radius measured from the origin would be wrong for
            // a window away from it. Unbounded keeps the mesh out of the
            // unit-mesh shared batch (#337), like other custom meshes.
            bounding_radius: f32::INFINITY,
            lods: Vec::new(),
        };
    }

    /// Overwrites one chunk's vertex slot.
    // qual:allow(iosp) reason: "one slot update: expand the chunk, then write its range"
    fn write_chunk(
        &mut self,
        queue: &wgpu::Queue,
        map: &TileMap,
        tileset: &TileSet,
        layer: usize,
        chunk: Chunk,
    ) {
        let slot = self.layout.slot(chunk).expect("caller checked the window");
        let mut vertices = Vec::with_capacity((CHUNK_CELLS * QUAD_VERTICES) as usize);
        QuadWriter::new(&mut vertices, map, tileset).chunk(layer, chunk);
        let offset =
            self.layout.slot_vertex(layer, slot) as u64 * std::mem::size_of::<Vertex>() as u64;
        queue.write_buffer(
            &self.mesh.vertex_buffer,
            offset,
            bytemuck::cast_slice(&vertices),
        );
    }
}

/// Drains the dirty chunks of every layer.
fn drain_dirty(map: &mut TileMap) {
    for layer in 0..map.layer_count() {
        map.take_dirty(layer);
    }
}

/// Expands map cells into tile quads.
///
/// One writer owns the output and the two inputs, so the per-cell math stays a
/// two-argument method instead of a six-argument free function.
struct QuadWriter<'a> {
    vertices: &'a mut Vec<Vertex>,
    map: &'a TileMap,
    tileset: &'a TileSet,
}

impl<'a> QuadWriter<'a> {
    /// Writer appending to `vertices`.
    fn new(vertices: &'a mut Vec<Vertex>, map: &'a TileMap, tileset: &'a TileSet) -> Self {
        Self {
            vertices,
            map,
            tileset,
        }
    }

    /// Appends every cell of `chunk` in `layer`.
    fn chunk(&mut self, layer: usize, chunk: Chunk) {
        let origin = chunk.origin();
        for row in 0..CHUNK_SIZE {
            for column in 0..CHUNK_SIZE {
                self.cell(layer, origin.offset(column as i32, row as i32));
            }
        }
    }

    /// Appends one tile quad, or a degenerate quad for an empty cell.
    fn cell(&mut self, layer: usize, cell: Cell) {
        let z = layer as f32 * LAYER_DEPTH;
        let Some(uv) = self
            .map
            .tile(layer, cell)
            .and_then(|tile: TileId| self.tileset.uv(tile))
        else {
            self.vertices
                .extend([empty_vertex(z); QUAD_VERTICES as usize]);
            return;
        };
        let texel = [
            HALF / self.tileset.texture_size[0] as f32,
            HALF / self.tileset.texture_size[1] as f32,
        ];
        let uv = uv.inset(texel);
        let rect = self.map.cell_rect(cell);
        self.vertices.extend([
            vertex(rect[RECT_MIN_X], rect[RECT_MIN_Y], z, uv.min[0], uv.min[1]),
            vertex(rect[RECT_MAX_X], rect[RECT_MIN_Y], z, uv.max[0], uv.min[1]),
            vertex(rect[RECT_MIN_X], rect[RECT_MAX_Y], z, uv.min[0], uv.max[1]),
            vertex(rect[RECT_MAX_X], rect[RECT_MAX_Y], z, uv.max[0], uv.max[1]),
        ]);
    }
}

/// A tile vertex at `(x, y, z)` with texture coordinate `(u, v)`.
fn vertex(x: f32, y: f32, z: f32, u: f32, v: f32) -> Vertex {
    Vertex {
        position: [x, y, z],
        normal: TILE_NORMAL,
        uv: [u, v],
        tangent: TILE_TANGENT,
        handedness: TILE_HANDEDNESS,
    }
}

/// The all-zero quad of an empty cell at depth `z`.
fn empty_vertex(z: f32) -> Vertex {
    vertex(0.0, 0.0, z, 0.0, 0.0)
}

/// A mesh with one dummy vertex so the buffers exist before the first rebuild.
// qual:allow(dry, boilerplate) reason: "wgpu buffer descriptors are struct literals with one non-default field each"
fn empty_mesh(device: &wgpu::Device) -> Mesh {
    let vertex = empty_vertex(0.0);
    Mesh {
        vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tilemap placeholder vertices"),
            contents: bytemuck::bytes_of(&vertex),
            usage: wgpu::BufferUsages::VERTEX,
        }),
        index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tilemap placeholder indices"),
            contents: bytemuck::cast_slice(&[0u32]),
            usage: wgpu::BufferUsages::INDEX,
        }),
        num_indices: 0,
        vertex_count: 1,
        bounding_radius: 0.0,
        lods: Vec::new(),
    }
}

/// Static indices of a quad grid: quad `n` uses vertices `4n..4n+4` wound
/// counter-clockwise in clip space (`TL, BL, TR` / `TR, BL, BR`).
fn indices_for(quads: u32) -> Vec<u32> {
    let mut indices = Vec::with_capacity((quads * QUAD_INDICES) as usize);
    for quad in 0..quads {
        let base = quad * QUAD_VERTICES;
        let tl = base + CORNER_TOP_LEFT;
        let tr = base + CORNER_TOP_RIGHT;
        let bl = base + CORNER_BOTTOM_LEFT;
        let br = base + CORNER_BOTTOM_RIGHT;
        indices.extend_from_slice(&[tl, bl, tr, tr, bl, br]);
    }
    indices
}

#[cfg(test)]
mod render_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> WindowLayout {
        let range = CellRange {
            min: Cell::new(0, 0),
            max: Cell::new(31, 17),
        };
        WindowLayout::new(range, 2)
    }

    #[test]
    fn indices_wind_each_quad_counter_clockwise() {
        let indices = indices_for(2);
        assert_eq!(indices.len(), 2 * QUAD_INDICES as usize);
        assert_eq!(&indices[..6], &[0, 2, 1, 1, 2, 3]);
        assert_eq!(&indices[6..12], &[4, 6, 5, 5, 6, 7]);
    }

    #[test]
    fn window_layout_maps_chunks_to_slots() {
        let layout = layout();
        // 32x18 cells is 2x2 chunks.
        assert_eq!(layout.chunks, [2, 2]);
        assert_eq!(layout.slots(), 4);
        assert_eq!(layout.slot(Chunk { x: 0, y: 0 }), Some(0));
        assert_eq!(layout.slot(Chunk { x: 1, y: 0 }), Some(1));
        assert_eq!(layout.slot(Chunk { x: 0, y: 1 }), Some(2));
        assert_eq!(layout.slot(Chunk { x: 1, y: 1 }), Some(3));
        assert_eq!(layout.slot(Chunk { x: 2, y: 0 }), None);
        assert_eq!(layout.slot(Chunk { x: -1, y: 0 }), None);
        assert_eq!(layout.chunk_of_slot(3), Chunk { x: 1, y: 1 });
    }

    #[test]
    fn layer_slots_do_not_overlap() {
        let layout = layout();
        let layer_stride = layout.slots() * CHUNK_CELLS * QUAD_VERTICES;
        assert_eq!(layout.slot_vertex(0, 0), 0);
        assert_eq!(layout.slot_vertex(1, 0), layer_stride);
        assert_eq!(
            layout.slot_vertex(1, 3),
            layer_stride + 3 * CHUNK_CELLS * QUAD_VERTICES
        );
        assert_eq!(layout.vertex_count(), 2 * layer_stride);
    }

    #[test]
    fn layout_window_is_chunk_aligned() {
        let map = TileMap::new(40, 24, [16.0, 16.0], 1).expect("map");
        let view = View2d::new([8.0, 8.0], [32.0, 32.0]).expect("view");
        let range = map.visible_range(&view);
        let layout = WindowLayout::new(range, 1);
        // Cells 0..=2 on both axes all live in chunk (0,0).
        assert_eq!(range.min, Cell::new(0, 0));
        assert_eq!(layout.chunks, [1, 1]);
        assert_eq!(layout.slot(Chunk { x: 0, y: 0 }), Some(0));
    }

    #[test]
    fn quad_writer_expands_cells_and_layers() {
        let mut map = TileMap::new(4, 4, [16.0, 16.0], 2).expect("map");
        map.set_tile(0, Cell::new(0, 0), Some(TileId::from_raw(0)))
            .expect("set");
        map.set_tile(1, Cell::new(1, 1), Some(TileId::from_raw(1)))
            .expect("set");
        let tileset = TileSet::new(
            crate::textures::TextureHandle::from_raw(0),
            [16, 16],
            [8, 8],
        )
        .expect("tileset");
        let mut vertices = Vec::new();
        QuadWriter::new(&mut vertices, &map, &tileset).chunk(0, Chunk { x: 0, y: 0 });
        // One chunk is 256 cells, four vertices each.
        assert_eq!(
            vertices.len(),
            CHUNK_CELLS as usize * QUAD_VERTICES as usize
        );
        // The painted cell is the first one of the chunk and carries its UV.
        assert_eq!(vertices[0].position, [0.0, 0.0, 0.0]);
        assert!(vertices[0].uv[0] > 0.0, "inset UV is inside the tile");
        // The second layer sits closer to the camera.
        let mut upper = Vec::new();
        QuadWriter::new(&mut upper, &map, &tileset).chunk(1, Chunk { x: 0, y: 0 });
        assert_eq!(uppermost_z(&upper), LAYER_DEPTH);
        // The empty cells of the layer are degenerate.
        assert_eq!(vertices[4].position, [0.0; 3]);
    }

    /// Largest z of a vertex list (the layer depth of its non-empty quads).
    fn uppermost_z(vertices: &[Vertex]) -> f32 {
        vertices
            .iter()
            .map(|vertex| vertex.position[2])
            .fold(f32::MIN, f32::max)
    }
}
