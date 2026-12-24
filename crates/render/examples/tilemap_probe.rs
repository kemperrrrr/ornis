//! Tilemap probe: a layered 8x8 map from one tileset rendered headless, one
//! cell edited at runtime, then rendered again.
//!
//! Run from the workspace root:
//!   cargo run -p ornis-render --example tilemap_probe
//!
//! Writes `target/tilemap_probe_before.png` and `target/tilemap_probe_after.png`
//! and prints the number of re-uploaded chunks. Without a wgpu adapter it
//! prints SKIP and exits 0; the pixel assertions live in the in-crate tilemap
//! gate, this probe is the runnable demonstration.

// qual:allow(srp, max_independent_clusters=4) reason: "atlas, map, render and readback are independent helpers of one probe"

use std::error::Error;

use glam::Mat4;
use ornis_core::units::LinearRgb;

use ornis_render::gpu_test;
use ornis_render::renderer::TexturedGbufferDraw;
use ornis_render::tilemap::{Cell, TileId, TileMap, TileMapError, TileSet, TilemapMesh, View2d};
use ornis_render::{
    Bloom, InstanceData, MaterialIdx, RenderFrame3D, Renderer3D,
    render_backend::RenderContext,
    textures::{CpuImage, MaterialTextureSet, TextureCache, TextureRole},
};

/// Frame extent in pixels.
const W: u32 = 128;
/// Frame height in pixels.
const H: u32 = 128;
/// Read-back format.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Map cells per axis.
const MAP_CELLS: u32 = 8;
/// World size of one tile.
const TILE_WORLD: f32 = 16.0;
/// Texel size of one tile.
const TILE_TEXELS: u32 = 8;
/// Atlas tiles per axis.
const ATLAS_TILES: u32 = 2;
/// Atlas edge in texels.
const ATLAS_TEXELS: u32 = TILE_TEXELS * ATLAS_TILES;
/// Bytes per RGBA8 pixel.
const BPP: u32 = 4;
/// Read-back row alignment.
const ROW_ALIGN: u32 = 256;
/// Opaque alpha.
const OPAQUE: u8 = 255;
/// Tile colours by tile index: red, green, blue, yellow.
const TILE_COLORS: [[u8; 4]; 4] = [
    [255, 0, 0, OPAQUE],
    [0, 255, 0, OPAQUE],
    [0, 0, 255, OPAQUE],
    [255, 255, 0, OPAQUE],
];
/// Cell edited between the two frames.
const EDIT_CELL: Cell = Cell::new(3, 3);
/// Tile painted into the edited cell (blue, on layer 1).
const EDIT_TILE: TileId = TileId::from_raw(2);

/// Atlas pixels: one solid colour per 8x8 tile.
fn atlas_pixels() -> Vec<u8> {
    let mut pixels = vec![0u8; (ATLAS_TEXELS * ATLAS_TEXELS * BPP) as usize];
    for y in 0..ATLAS_TEXELS {
        for x in 0..ATLAS_TEXELS {
            let tile = (y / TILE_TEXELS) * ATLAS_TILES + x / TILE_TEXELS;
            let color = TILE_COLORS[tile as usize];
            let i = ((y * ATLAS_TEXELS + x) * BPP) as usize;
            pixels[i..i + BPP as usize].copy_from_slice(&color);
        }
    }
    pixels
}

/// Two-layer checkerboard with a sparse foreground.
fn build_map() -> Result<TileMap, TileMapError> {
    let mut map = TileMap::new(MAP_CELLS, MAP_CELLS, [TILE_WORLD; 2], 2)?;
    for y in 0..MAP_CELLS as i32 {
        for x in 0..MAP_CELLS as i32 {
            let tile = ((x + y) % 2) as u32;
            map.set_tile(0, Cell::new(x, y), Some(TileId::from_raw(tile)))?;
        }
    }
    map.set_tile(1, Cell::new(2, 2), Some(TileId::from_raw(2)))?;
    Ok(map)
}

/// Pixel-aligned 2D projection (world top-left is pixel top-left, y down).
fn view_projection() -> Mat4 {
    glam::camera::rh::proj::directx::orthographic(0.0, W as f32, H as f32, 0.0, -1.0, 1.0)
}

/// Surface configuration for the headless renderer.
fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: FORMAT,
        width: W,
        height: H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

// qual:allow(dry, boilerplate) reason: "wgpu setup descriptors are struct literals with one non-default field each"
fn main() -> Result<(), Box<dyn Error>> {
    if gpu_test::adapter().is_err() {
        eprintln!("SKIP: no wgpu adapter");
        return Ok(());
    }
    let (device, queue) =
        gpu_test::device(wgpu::Features::empty(), false).map_err(std::io::Error::other)?;
    let mut cache = TextureCache::new();
    let image = CpuImage::from_rgba8(ATLAS_TEXELS, ATLAS_TEXELS, atlas_pixels())?;
    let handle = cache.upload_cached(&device, &queue, &image, TextureRole::Emissive)?;
    let mut textures = MaterialTextureSet::default();
    textures.set(TextureRole::Emissive, handle);
    let mut renderer = Renderer3D::new(&device, &surface_config(), 1);
    renderer.ensure_textured_gbuffer(&device, &queue);
    renderer.upload_materials(
        &device,
        &queue,
        &[ornis_render::unlit_material(LinearRgb::new([
            1.0, 1.0, 1.0,
        ]))],
    );
    // qual:allow(dry, fragment) reason: "the instance literal repeats the model/normal/material shape every renderer upload has"
    let model = Mat4::IDENTITY;
    renderer.upload_instances(
        &device,
        &queue,
        &[InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    renderer.set_camera(
        &queue,
        &view_projection().to_cols_array_2d(),
        [0.0, 0.0, 1.0],
    );
    renderer.set_lights(&queue, [0.0, 0.0, 0.0], &[]);
    let tileset = TileSet::new(handle, [ATLAS_TEXELS; 2], [TILE_TEXELS; 2])?;
    let view = View2d::new([0.0, 0.0], [W as f32, H as f32])?;
    let mut map = build_map()?;
    let mut tile_mesh = TilemapMesh::new(&device, &mut map, &tileset, &view);
    let mut plan = RenderFrame3D::new_textured(FORMAT, (W, H), Bloom::Off);
    let before = render(
        &device,
        &queue,
        Frame {
            plan: &mut plan,
            renderer: &renderer,
            tile_mesh: &tile_mesh,
            cache: &cache,
            textures: &textures,
        },
    )?;
    write_png("target/tilemap_probe_before.png", &before)?;
    map.set_tile(1, EDIT_CELL, Some(EDIT_TILE))?;
    let sync = tile_mesh.sync(&device, &queue, &mut map, &tileset, &view);
    println!("edited {EDIT_CELL:?}: {} chunk(s) re-uploaded", sync.chunks);
    let after = render(
        &device,
        &queue,
        Frame {
            plan: &mut plan,
            renderer: &renderer,
            tile_mesh: &tile_mesh,
            cache: &cache,
            textures: &textures,
        },
    )?;
    write_png("target/tilemap_probe_after.png", &after)?;
    let changed = before
        .chunks_exact(BPP as usize)
        .zip(after.chunks_exact(BPP as usize))
        .filter(|(a, b)| a != b)
        .count();
    assert!(changed > 0, "the edited cell must change the frame");
    println!("{changed} changed pixels");
    println!("PASS");
    Ok(())
}

/// Borrowed pieces of one frame draw.
struct Frame<'a> {
    plan: &'a mut RenderFrame3D,
    renderer: &'a Renderer3D,
    tile_mesh: &'a TilemapMesh,
    cache: &'a TextureCache,
    textures: &'a MaterialTextureSet,
}

/// Renders one frame of the tilemap and reads it back.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    frame: Frame<'_>,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let Frame {
        plan,
        renderer,
        tile_mesh,
        cache,
        textures,
    } = frame;
    // qual:allow(dry, fragment) reason: "wgpu texture descriptors repeat by shape for every offscreen target"
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("tilemap probe target"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("tilemap probe"),
    });
    plan.render_textured(
        RenderContext {
            device,
            queue,
            encoder: &mut encoder,
            target: &view,
        },
        renderer,
        tile_mesh.mesh(),
        0,
        &[],
        &[TexturedGbufferDraw {
            mesh: tile_mesh.mesh(),
            instance_offset: 0,
            instance_count: 1,
            textures,
            cache,
        }],
    )?;
    queue.submit([encoder.finish()]);
    read_back(device, queue, &target)
}

/// Copies the target into a mapped buffer and strips the row padding.
fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let padded = (W * BPP).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    // qual:allow(dry, fragment) reason: "the readback buffer and copy descriptors repeat the same wgpu shape"
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("tilemap probe readback"),
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("tilemap probe readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely())?;
    let data = slice.get_mapped_range()?;
    // qual:allow(dry, fragment) reason: "row-wise copy out of the padded readback is the standard strip loop"
    let mut pixels = vec![0u8; (W * H * BPP) as usize];
    let row_bytes = (W * BPP) as usize;
    for y in 0..H as usize {
        let row = &data[y * padded as usize..][..row_bytes];
        pixels[y * row_bytes..][..row_bytes].copy_from_slice(row);
    }
    drop(data);
    readback.unmap();
    Ok(pixels)
}

/// Writes RGBA pixels as a PNG.
// qual:allow(test_quality, untested) reason: "probe: exercised by running it, not by unit tests"
fn write_png(path: &str, pixels: &[u8]) -> Result<(), Box<dyn Error>> {
    let file = std::fs::File::create(path)?;
    let mut png = png::Encoder::new(file, W, H);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(pixels)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_has_four_distinct_tiles() {
        let pixels = atlas_pixels();
        assert_eq!(pixels.len(), (ATLAS_TEXELS * ATLAS_TEXELS * BPP) as usize);
        // Top-left texel of each tile of the 2x2 atlas, row-major like TILE_COLORS.
        let corners = [(0, 0), (1, 0), (0, 1), (1, 1)];
        for (tile, (column, row)) in corners.into_iter().enumerate() {
            let (x, y) = (column * TILE_TEXELS, row * TILE_TEXELS);
            let i = ((y * ATLAS_TEXELS + x) * BPP) as usize;
            assert_eq!(
                pixels[i..i + BPP as usize],
                TILE_COLORS[tile],
                "tile {tile}"
            );
        }
    }

    #[test]
    fn map_is_a_two_layer_checkerboard() {
        let map = build_map().expect("map");
        assert_eq!(map.layer_count(), 2);
        assert_eq!(map.tile(0, Cell::new(0, 0)), Some(TileId::from_raw(0)));
        assert_eq!(map.tile(0, Cell::new(1, 0)), Some(TileId::from_raw(1)));
        assert_eq!(map.tile(1, Cell::new(2, 2)), Some(TileId::from_raw(2)));
        assert_eq!(map.tile(1, Cell::new(0, 0)), None);
    }

    #[test]
    fn view_projection_maps_the_world_corners_to_clip() {
        let matrix = view_projection();
        let top_left = matrix * glam::Vec4::new(0.0, 0.0, 0.0, 1.0);
        let bottom_right = matrix * glam::Vec4::new(W as f32, H as f32, 0.0, 1.0);
        assert_eq!([top_left.x, top_left.y], [-1.0, 1.0]);
        assert_eq!([bottom_right.x, bottom_right.y], [1.0, -1.0]);
    }

    #[test]
    fn surface_config_matches_the_frame() {
        let config = surface_config();
        assert_eq!((config.width, config.height), (W, H));
        assert_eq!(config.format, FORMAT);
    }
}
