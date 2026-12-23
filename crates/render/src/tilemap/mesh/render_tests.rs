//! Headless render gate for the tilemap window: tiles rasterize in layer
//! order without seams, a one-cell edit re-uploads exactly one chunk and
//! changes exactly that cell's pixels, and the composite frame matches a
//! golden image.
//!
//! Test-only (`#[cfg(test)] mod render_tests;`): the shared harness's readback
//! helper is not reachable from the library, so this file carries its own
//! blocking read-back. Skip contract: no adapter prints SKIP (CI runs on
//! lavapipe; `ORNIS_REQUIRE_GPU` turns the skip into a failure).

// qual:allow(srp, file_length=414) reason: "one gate file: the scene, its frame, read-back and golden comparison of the same pass"

use glam::Mat4;
use ornis_core::units::LinearRgb;

use super::super::map::{Cell, TileMap, View2d};
use super::super::tileset::{TileId, TileSet};
use super::{TilemapMesh, TilemapSync};
use crate::extraction::unlit_material;
use crate::flags::Bloom;
use crate::frame_exec::RenderFrame3D;
use crate::gpu_test;
use crate::render_backend::RenderContext;
use crate::renderer::TexturedGbufferDraw;
use crate::textures::{CpuImage, MaterialTextureSet, TextureCache, TextureRole};
use crate::{InstanceData, MaterialIdx, Renderer3D};

/// Frame extent in pixels.
const W: u32 = 128;
/// Frame height in pixels.
const H: u32 = 128;
/// Read-back format (linear storage keeps blend math exact).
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
/// `copy_texture_to_buffer` row alignment.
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
/// Pixels per map cell in this 1:1 view.
const CELL_PX: u32 = TILE_WORLD as u32;
/// Golden image name under `tests/data`.
const GOLDEN: &str = "tilemap_frame.png";
/// Environment variable that rewrites the golden instead of comparing.
const GOLDEN_ENV: &str = "ORNIS_WRITE_TILEMAP_GOLDEN";
/// Per-channel golden tolerance.
const TOL: u8 = 2;
/// Pixels the golden may differ by more than [`TOL`] on.
const GOLDEN_BUDGET: usize = 64;
/// A tile pixel must be at least this bright to count as painted.
const LIT_SUM: u32 = 60;
/// RGB channels before alpha.
const RGB: usize = 3;

/// One headless tilemap scene with its renderer and plan.
struct Scene {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    plan: RenderFrame3D,
    cache: TextureCache,
    textures: MaterialTextureSet,
    map: TileMap,
    tileset: TileSet,
    tile_mesh: TilemapMesh,
    view: View2d,
}

/// Swap-chain-less surface configuration for the renderer.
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

/// Pixel-aligned 2D projection: world `(0, 0)` is the top-left pixel and `y`
/// grows down, matching map and texture space.
fn view_projection() -> Mat4 {
    glam::camera::rh::proj::directx::orthographic(0.0, W as f32, H as f32, 0.0, -1.0, 1.0)
}

/// Atlas pixels: one solid colour per 8x8 tile.
fn atlas_pixels() -> Vec<u8> {
    let mut pixels = vec![0u8; (ATLAS_TEXELS * ATLAS_TEXELS * BPP) as usize];
    for tile in 0..ATLAS_TILES * ATLAS_TILES {
        let color = TILE_COLORS[tile as usize];
        let origin = [
            (tile % ATLAS_TILES) * TILE_TEXELS,
            (tile / ATLAS_TILES) * TILE_TEXELS,
        ];
        for y in origin[1]..origin[1] + TILE_TEXELS {
            for x in origin[0]..origin[0] + TILE_TEXELS {
                let i = ((y * ATLAS_TEXELS + x) * BPP) as usize;
                pixels[i..i + BPP as usize].copy_from_slice(&color);
            }
        }
    }
    pixels
}

/// Opens a scene, or `None` (with the SKIP note) when no adapter exists.
fn scene() -> Option<Scene> {
    if gpu_test::adapter().is_err() {
        if crate::gpu_required() {
            panic!("ORNIS_REQUIRE_GPU is set but no wgpu adapter is available");
        }
        eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
        return None;
    }
    let (device, queue) = gpu_test::device(wgpu::Features::empty(), false).ok()?;
    let mut cache = TextureCache::new();
    let image = CpuImage::from_rgba8(ATLAS_TEXELS, ATLAS_TEXELS, atlas_pixels()).ok()?;
    let handle = cache
        .upload_cached(&device, &queue, &image, TextureRole::Emissive)
        .ok()?;
    let mut textures = MaterialTextureSet::default();
    // The unlit shader outputs emission, so the atlas is the emissive map:
    // the base-color map would multiply a black base and never reach the
    // output.
    textures.set(TextureRole::Emissive, handle);
    let mut renderer = Renderer3D::new(&device, &surface_config(), 1);
    renderer.ensure_textured_gbuffer(&device, &queue);
    renderer.upload_materials(
        &device,
        &queue,
        &[unlit_material(LinearRgb::new([1.0, 1.0, 1.0]))],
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
    let mut map = TileMap::new(MAP_CELLS, MAP_CELLS, [TILE_WORLD; 2], 2).ok()?;
    for y in 0..MAP_CELLS as i32 {
        for x in 0..MAP_CELLS as i32 {
            let tile = ((x + y) % 2) as u32;
            map.set_tile(0, Cell::new(x, y), Some(TileId::from_raw(tile)))
                .ok()?;
        }
    }
    for (x, y) in [(2, 2), (5, 5)] {
        map.set_tile(1, Cell::new(x, y), Some(TileId::from_raw(2)))
            .ok()?;
    }
    let tileset = TileSet::new(handle, [ATLAS_TEXELS; 2], [TILE_TEXELS; 2]).ok()?;
    let view = View2d::new([0.0, 0.0], [W as f32, H as f32]).ok()?;
    let tile_mesh = TilemapMesh::new(&device, &mut map, &tileset, &view);
    let plan = RenderFrame3D::new_textured(FORMAT, (W, H), Bloom::Off);
    Some(Scene {
        device,
        queue,
        renderer,
        plan,
        cache,
        textures,
        map,
        tileset,
        tile_mesh,
        view,
    })
}

/// Renders one frame of the scene and reads it back.
fn render(scene: &mut Scene) -> Vec<u8> {
    let target = scene.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("tilemap gate target"),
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
    let mut encoder = scene
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("tilemap gate"),
        });
    let draw = TexturedGbufferDraw {
        mesh: scene.tile_mesh.mesh(),
        instance_offset: 0,
        instance_count: 1,
        textures: &scene.textures,
        cache: &scene.cache,
    };
    scene
        .plan
        .render_textured(
            RenderContext {
                device: &scene.device,
                queue: &scene.queue,
                encoder: &mut encoder,
                target: &view,
            },
            &scene.renderer,
            scene.tile_mesh.mesh(),
            0,
            &[],
            &[draw],
        )
        .expect("compatible frame");
    scene.queue.submit([encoder.finish()]);
    read_back(&scene.device, &scene.queue, &target)
}

/// Copies the target into a mapped buffer and strips the row padding.
// qual:allow(dry, fragment) reason: "buffer mapping and row stripping repeat the read-back shape; it is one linear sequence"
fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::Texture) -> Vec<u8> {
    let padded = (W * BPP).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("tilemap gate readback"),
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("tilemap gate readback"),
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
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll readback");
    let data = slice.get_mapped_range().expect("mapped");
    // qual:allow(dry, fragment) reason: "row-wise copy out of the padded readback is the standard strip loop"
    let mut pixels = vec![0u8; (W * H * BPP) as usize];
    let row_bytes = (W * BPP) as usize;
    for y in 0..H as usize {
        let row = &data[y * padded as usize..][..row_bytes];
        pixels[y * row_bytes..][..row_bytes].copy_from_slice(row);
    }
    drop(data);
    readback.unmap();
    pixels
}

/// RGBA of pixel `(x, y)`.
fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * BPP) as usize;
    [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
}

/// Index of the brightest RGB channel (0 red, 1 green, 2 blue).
fn dominant(px: [u8; 4]) -> usize {
    let rgb = [px[0], px[1], px[2]];
    (0..RGB).max_by_key(|channel| rgb[*channel]).unwrap_or(0)
}

/// True when the pixel is painted (not the black clear colour).
fn lit(px: [u8; 4]) -> bool {
    px[..RGB].iter().map(|c| u32::from(*c)).sum::<u32>() > LIT_SUM
}

#[test]
fn window_renders_tiles_in_layer_order_without_seams() {
    let Some(mut scene) = scene() else {
        return;
    };
    let frame = render(&mut scene);
    // Checkerboard: (0,0) is tile 0 (red), (1,0) tile 1 (green).
    let red = pixel(&frame, CELL_PX / 2, CELL_PX / 2);
    assert!(
        lit(red) && dominant(red) == 0,
        "cell (0,0) must be red: {red:?}"
    );
    let green = pixel(&frame, CELL_PX + CELL_PX / 2, CELL_PX / 2);
    assert!(
        lit(green) && dominant(green) == 1,
        "cell (1,0) must be green: {green:?}"
    );
    // No seam: the last pixel of one tile and the first of the next are both
    // fully painted, each in its own colour.
    let left = pixel(&frame, CELL_PX - 1, CELL_PX / 2);
    let right = pixel(&frame, CELL_PX, CELL_PX / 2);
    assert!(
        lit(left) && dominant(left) == 0,
        "left tile edge is not solid red: {left:?}"
    );
    assert!(
        lit(right) && dominant(right) == 1,
        "right tile edge is not solid green: {right:?}"
    );
    // Layer 1 draws over layer 0: cell (2,2) is tile 2 (blue).
    let layered = pixel(&frame, 2 * CELL_PX + CELL_PX / 2, 2 * CELL_PX + CELL_PX / 2);
    assert!(
        lit(layered) && dominant(layered) == 2,
        "layer 1 must cover layer 0: {layered:?}"
    );
}

#[test]
fn editing_one_cell_reuploads_one_chunk_and_changes_one_region() {
    let Some(mut scene) = scene() else {
        return;
    };
    let before = render(&mut scene);
    let cell = Cell::new(1, 1);
    assert!(
        scene
            .map
            .set_tile(0, cell, Some(TileId::from_raw(2)))
            .expect("set tile"),
        "the cell must change"
    );
    let sync = scene.tile_mesh.sync(
        &scene.device,
        &scene.queue,
        &mut scene.map,
        &scene.tileset,
        &scene.view,
    );
    assert_eq!(
        sync,
        TilemapSync {
            rebuilt: false,
            chunks: 1
        },
        "one edited cell is one dirty chunk"
    );
    let after = render(&mut scene);
    let mut changed_inside = 0;
    let mut changed_outside = 0;
    for y in 0..H {
        for x in 0..W {
            if pixel(&before, x, y) == pixel(&after, x, y) {
                continue;
            }
            let inside = (CELL_PX..2 * CELL_PX).contains(&x) && (CELL_PX..2 * CELL_PX).contains(&y);
            if inside {
                changed_inside += 1;
            } else {
                changed_outside += 1;
            }
        }
    }
    assert!(changed_inside > 0, "the edited cell must repaint");
    assert_eq!(
        changed_outside, 0,
        "pixels outside the edited cell must not change"
    );
}

#[test]
fn composite_frame_matches_golden() {
    let Some(mut scene) = scene() else {
        return;
    };
    // A second layer tile and a cell edit make the golden cover layers too.
    scene
        .map
        .set_tile(1, Cell::new(6, 2), Some(TileId::from_raw(3)))
        .expect("set tile");
    scene
        .map
        .set_tile(0, Cell::new(4, 6), Some(TileId::from_raw(3)))
        .expect("set tile");
    scene.tile_mesh.sync(
        &scene.device,
        &scene.queue,
        &mut scene.map,
        &scene.tileset,
        &scene.view,
    );
    let frame = render(&mut scene);
    assert_matches_golden(GOLDEN, &frame);
}

fn golden_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn load_golden(name: &str) -> Vec<u8> {
    let path = golden_path(name);
    let bytes = std::fs::read(&path).expect("golden");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("png header");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("png size")];
    let info = reader.next_frame(&mut buf).expect("png frame");
    assert_eq!((info.width, info.height), (W, H), "{name}");
    buf[..info.buffer_size()].to_vec()
}

fn write_golden(name: &str, pixels: &[u8]) {
    let path = golden_path(name);
    std::fs::create_dir_all(path.parent().expect("data dir")).expect("mkdir");
    let file = std::fs::File::create(&path).expect("create golden");
    let mut encoder = png::Encoder::new(file, W, H);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .expect("png header")
        .write_image_data(pixels)
        .expect("png data");
    eprintln!("wrote {}", path.display());
}

fn assert_matches_golden(name: &str, pixels: &[u8]) {
    if std::env::var_os(GOLDEN_ENV).is_some() {
        write_golden(name, pixels);
        return;
    }
    let golden = load_golden(name);
    assert_eq!(pixels.len(), golden.len(), "{name}");
    let mut bad = 0usize;
    let mut worst = 0u8;
    for (a, b) in pixels.chunks_exact(4).zip(golden.chunks_exact(4)) {
        let delta = (0..RGB).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        worst = worst.max(delta);
        bad += usize::from(delta > TOL);
    }
    eprintln!("{name}: bad={bad} (budget {GOLDEN_BUDGET}) worst={worst}");
    assert!(
        bad <= GOLDEN_BUDGET,
        "{name}: {bad} pixels differ by >{TOL} (budget {GOLDEN_BUDGET}), worst {worst}"
    );
}
