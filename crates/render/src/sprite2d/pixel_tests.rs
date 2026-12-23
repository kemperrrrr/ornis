#![cfg(test)]
//! Headless pixel gate for the 2D sprite pass (#498): atlas frame selection,
//! nearest magnification of pixel art, layer order, alpha/additive blending
//! and a golden-frame comparison.
//!
//! In-crate (`#[cfg(test)]`) on purpose: the shared integration harness would
//! duplicate its readback helper, and this gate only needs a device, a target
//! and a blocking read-back. Skip contract: no adapter means a printed SKIP
//! note (CI runs it on lavapipe; `ORNIS_REQUIRE_GPU` turns the skip into a
//! failure).

use super::batch::{AddressMode, FilterMode, SpriteBatch};
use super::camera::Camera2d;
use super::gpu::{SpriteDraw, SpriteRenderer2D, clear_target};
use super::sprite::{Sprite, SpriteBlend};
use crate::gpu_test;
use crate::textures::{CpuImage, GpuTexture, TextureCache, TextureHandle, TextureRole};

/// Offscreen frame extent (square keeps the pixel math obvious).
const W: u32 = 128;
/// Offscreen frame height.
const H: u32 = 128;
/// Read-back format of the pixel-art and golden cases.
const SRGB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Read-back format of the blending-math cases (linear storage, no encode).
const LINEAR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Bytes per RGBA8 pixel.
const BPP: u32 = 4;
/// `copy_texture_to_buffer` row alignment.
const ROW_ALIGN: u32 = 256;
/// Per-channel tolerance of the golden comparison.
const TOL: u8 = 2;
/// Pixels the golden may differ by more than [`TOL`] on.
const GOLDEN_BUDGET: usize = 64;
/// Opaque alpha of a full-colour texel.
const OPAQUE: u8 = 255;
/// Driven frame size of the atlas cases.
const BLOCK: f32 = 32.0;
/// RGB channel count before alpha.
const RGB: usize = 3;

/// Four opaque quadrant colours: red, green, blue, yellow (row-major).
const QUADRANTS: [[u8; 4]; 4] = [
    [255, 0, 0, OPAQUE],
    [0, 255, 0, OPAQUE],
    [0, 0, 255, OPAQUE],
    [255, 255, 0, OPAQUE],
];

/// Opens a device or prints the SKIP note.
fn with_device(gate: impl FnOnce(&wgpu::Device, &wgpu::Queue)) {
    if gpu_test::adapter().is_err() {
        eprintln!("SKIP: no wgpu adapter (CI runs this on lavapipe)");
        return;
    }
    let (device, queue) = gpu_test::device(wgpu::Features::empty(), false).expect("device");
    gate(&device, &queue);
}

/// Camera over the frame: one world unit is one pixel, y down.
fn camera() -> Camera2d {
    Camera2d::from_viewport([W, H]).expect("viewport")
}

/// Uploads `texels` as a `size` RGBA8 image and returns its handle.
// qual:allow(srp, max_parameters=6) reason: "test helper: the device pair, cache, texels, size and role are all genuinely independent inputs"
fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cache: &mut TextureCache,
    texels: &[[u8; 4]],
    size: [u32; 2],
    role: TextureRole,
) -> TextureHandle {
    let flat: Vec<u8> = texels.iter().flat_map(|texel| *texel).collect();
    let image = CpuImage::from_rgba8(size[0], size[1], flat).expect("valid image");
    cache
        .upload_cached(device, queue, &image, role)
        .expect("upload")
}

/// The 2x2 atlas of [`QUADRANTS`].
fn quadrant_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cache: &mut TextureCache,
) -> super::atlas::SpriteSheet {
    let handle = upload(
        device,
        queue,
        cache,
        &QUADRANTS,
        [2, 2],
        TextureRole::BaseColor,
    );
    super::atlas::SpriteSheet::new(handle, [2, 2], [1, 1]).expect("sheet")
}

/// One-pixel white atlas.
fn white_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cache: &mut TextureCache,
) -> super::atlas::SpriteSheet {
    let handle = upload(
        device,
        queue,
        cache,
        &[[255, 255, 255, OPAQUE]],
        [1, 1],
        TextureRole::BaseColor,
    );
    super::atlas::SpriteSheet::new(handle, [1, 1], [1, 1]).expect("sheet")
}

/// Linear-storage white atlas for exact blend arithmetic.
fn linear_white_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cache: &mut TextureCache,
) -> super::atlas::SpriteSheet {
    let handle = upload(
        device,
        queue,
        cache,
        &[[255, 255, 255, OPAQUE]],
        [1, 1],
        TextureRole::Occlusion,
    );
    super::atlas::SpriteSheet::new(handle, [1, 1], [1, 1]).expect("sheet")
}

/// RGBA of pixel `(x, y)`.
fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * BPP) as usize;
    [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
}

/// Renders one frame into a fresh target: black clear, then `record`.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    record: impl FnOnce(&mut SpriteRenderer2D, &mut wgpu::CommandEncoder, &wgpu::TextureView),
) -> Vec<u8> {
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sprite2d pixel gate target"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut renderer = SpriteRenderer2D::new(device, format, 1);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sprite2d pixel gate"),
    });
    clear_target(&mut encoder, &view, wgpu::Color::BLACK);
    record(&mut renderer, &mut encoder, &view);
    queue.submit([encoder.finish()]);
    read_back(device, queue, &target)
}

/// Copies the target into a mapped buffer and strips the row padding.
fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::Texture) -> Vec<u8> {
    let padded = (W * BPP).div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sprite2d pixel gate readback"),
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("sprite2d pixel gate readback"),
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

/// A sprite of `frame` at `(x, y)` sized `size` with the top-left anchor.
fn sprite_frame(sheet: &super::atlas::SpriteSheet, frame: u32, x: f32, y: f32) -> Sprite {
    Sprite::new(sheet.frame(frame).expect("frame"), [BLOCK, BLOCK])
        .at([x, y])
        .anchored([0.0, 0.0])
}

#[test]
// qual:allow(dry, boilerplate) reason: "every draw repeats the same SpriteDraw literal; a helper would hide which test uses which batch"
fn nearest_magnification_keeps_atlas_texels_crisp() {
    with_device(|device, queue| {
        let mut cache = TextureCache::new();
        let sheet = quadrant_atlas(device, queue, &mut cache);
        let atlas: &GpuTexture = cache.get(sheet.texture).expect("uploaded");
        let mut batch = SpriteBatch::new(sheet);
        for index in 0..QUADRANTS.len() as u32 {
            let x = (index % 2) as f32 * BLOCK;
            let y = (index / 2) as f32 * BLOCK;
            batch.push(sprite_frame(&sheet, index, x, y));
        }
        let nearest = render(device, queue, SRGB, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &batch,
                    atlas,
                },
            );
        });
        for (index, color) in QUADRANTS.iter().enumerate() {
            let x = (index as u32 % 2) * BLOCK as u32;
            let y = (index as u32 / 2) * BLOCK as u32;
            for (dx, dy) in [(0, 0), (31, 0), (0, 31), (16, 16), (31, 31)] {
                assert_eq!(
                    pixel(&nearest, x + dx, y + dy),
                    *color,
                    "frame {index} pixel ({dx}, {dy}) must be the exact atlas texel"
                );
            }
        }
        // Linear filtering must interpolate *inside* a frame: with a 4x4
        // atlas of 2x2-texel frames the half-texel inset cannot collapse the
        // UV window, so a pixel near the frame edge mixes the neighbouring
        // green texel in.
        let mixed: Vec<[u8; 4]> = QUADRANTS.into_iter().cycle().take(16).collect();
        let mixed_handle = upload(
            device,
            queue,
            &mut cache,
            &mixed,
            [4, 4],
            TextureRole::BaseColor,
        );
        let mixed_sheet =
            super::atlas::SpriteSheet::new(mixed_handle, [4, 4], [2, 2]).expect("sheet");
        let mixed_atlas = cache.get(mixed_handle).expect("uploaded");
        let mut linear = SpriteBatch::new(mixed_sheet);
        linear.filter = FilterMode::Linear;
        linear.push(sprite_frame(&mixed_sheet, 0, 0.0, 0.0));
        let linear = render(device, queue, SRGB, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &linear,
                    atlas: mixed_atlas,
                },
            );
        });
        let edge = pixel(&linear, 30, 0);
        assert!(
            edge[1] > 10,
            "linear filtering must blend the neighbouring green texel in, got {edge:?}"
        );
    });
}

#[test]
fn layers_draw_later_sprites_on_top_regardless_of_push_order() {
    with_device(|device, queue| {
        let mut cache = TextureCache::new();
        let sheet = white_atlas(device, queue, &mut cache);
        let atlas = cache.get(sheet.texture).expect("uploaded");
        let red = Sprite::new(super::atlas::UvRect::FULL, [64.0, 64.0])
            .at([64.0, 64.0])
            .colored([1.0, 0.0, 0.0, 1.0])
            .on_layer(0);
        let green = Sprite::new(super::atlas::UvRect::FULL, [BLOCK, BLOCK])
            .at([64.0, 64.0])
            .colored([0.0, 1.0, 0.0, 1.0])
            .on_layer(1);
        // Green is pushed first but has the higher layer.
        let mut batch = SpriteBatch::new(sheet);
        batch.push(green);
        batch.push(red);
        let frame = render(device, queue, SRGB, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &batch,
                    atlas,
                },
            );
        });
        assert_eq!(pixel(&frame, 64, 64), [0, 255, 0, OPAQUE], "layer 1 wins");
        // Only red covers the left edge.
        assert_eq!(pixel(&frame, 36, 64), [255, 0, 0, OPAQUE]);
    });
}

#[test]
// qual:allow(dry, boilerplate) reason: "every draw repeats the same SpriteDraw literal; a helper would hide which test uses which batch"
fn additive_blending_adds_and_alpha_blending_does_not() {
    with_device(|device, queue| {
        let mut cache = TextureCache::new();
        let sheet = linear_white_atlas(device, queue, &mut cache);
        let atlas = cache.get(sheet.texture).expect("uploaded");
        let half_red = Sprite::new(super::atlas::UvRect::FULL, [BLOCK, BLOCK])
            .at([BLOCK, BLOCK])
            .colored([0.5, 0.0, 0.0, 1.0]);
        let half_green = Sprite::new(super::atlas::UvRect::FULL, [BLOCK, BLOCK])
            .at([BLOCK, BLOCK])
            .colored([0.0, 0.5, 0.0, 1.0]);
        let mut additive = SpriteBatch::new(sheet);
        additive.address = AddressMode::ClampToEdge;
        additive.push(half_red.blended(SpriteBlend::Additive));
        additive.push(half_green.blended(SpriteBlend::Additive));
        let summed = render(device, queue, LINEAR, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &additive,
                    atlas,
                },
            );
        });
        let overlap = pixel(&summed, BLOCK as u32, BLOCK as u32);
        assert!(
            overlap[0].abs_diff(128) <= 1 && overlap[1].abs_diff(128) <= 1 && overlap[2] == 0,
            "additive overlap must sum the two half tints, got {overlap:?}"
        );
        let mut alpha = SpriteBatch::new(sheet);
        alpha.push(half_red);
        alpha.push(half_green.with_opacity(0.5));
        let blended = render(device, queue, LINEAR, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &alpha,
                    atlas,
                },
            );
        });
        let mixed = pixel(&blended, BLOCK as u32, BLOCK as u32);
        // Half-alpha green over the red: each channel keeps half of its
        // source, unlike the additive sum which kept both at full weight.
        assert!(
            mixed[0].abs_diff(64) <= 2 && mixed[1].abs_diff(64) <= 2,
            "alpha blend must keep the lower sprite at half weight, got {mixed:?}"
        );
        assert_ne!(mixed, overlap, "alpha and additive must differ");
    });
}

#[test]
// qual:allow(dry, boilerplate) reason: "every draw repeats the same SpriteDraw literal; a helper would hide which test uses which batch"
fn two_cameras_in_one_frame_keep_their_own_matrices() {
    with_device(|device, queue| {
        let mut cache = TextureCache::new();
        let sheet = white_atlas(device, queue, &mut cache);
        let atlas = cache.get(sheet.texture).expect("uploaded");
        // Red 32px quad at world origin, green 16px quad at world x=64.
        let mut first = SpriteBatch::new(sheet);
        first.push(
            Sprite::new(super::atlas::UvRect::FULL, [BLOCK, BLOCK])
                .at([0.0, 0.0])
                .colored([1.0, 0.0, 0.0, 1.0]),
        );
        let mut second = SpriteBatch::new(sheet);
        second.push(
            Sprite::new(super::atlas::UvRect::FULL, [BLOCK / 2.0, BLOCK / 2.0])
                .at([64.0, 0.0])
                .colored([0.0, 1.0, 0.0, 1.0]),
        );
        // Two cameras in one encoder: the second view is shifted right by 64
        // world units, so the green quad lands where the red one is.
        let camera_a = Camera2d::new([0.0, 0.0], [W as f32, H as f32]).expect("camera");
        let camera_b = Camera2d::new([64.0, 0.0], [W as f32, H as f32]).expect("camera");
        let frame = render(device, queue, SRGB, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera_a,
                    batch: &first,
                    atlas,
                },
            );
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera_b,
                    batch: &second,
                    atlas,
                },
            );
        });
        // Red sits at the frame centre under camera A; the green overlap is
        // smaller, so a red ring stays visible.
        assert_eq!(pixel(&frame, 50, 64), [255, 0, 0, OPAQUE]);
        assert_eq!(pixel(&frame, 64, 64), [0, 255, 0, OPAQUE]);
        // A shared (last-wins) camera would move red to the left edge.
        assert_eq!(pixel(&frame, 8, 64), [0, 0, 0, OPAQUE]);
    });
}

#[test]
fn composite_frame_matches_golden() {
    with_device(|device, queue| {
        let mut cache = TextureCache::new();
        let sheet = quadrant_atlas(device, queue, &mut cache);
        let atlas = cache.get(sheet.texture).expect("uploaded");
        let mut batch = SpriteBatch::new(sheet);
        // Background quad, a flipped one, an alpha ghost and an additive glow.
        batch.push(
            sprite_frame(&sheet, 2, 0.0, 0.0)
                .on_layer(0)
                .colored([0.5, 0.5, 0.5, 1.0]),
        );
        batch.push(sprite_frame(&sheet, 1, BLOCK, 16.0).on_layer(1));
        batch.push(
            sprite_frame(&sheet, 0, 80.0, 64.0)
                .flipped(true, false)
                .on_layer(2),
        );
        batch.push(
            sprite_frame(&sheet, 3, 48.0, 48.0)
                .with_opacity(0.5)
                .on_layer(3),
        );
        batch.push(
            sprite_frame(&sheet, 1, 96.0, 16.0)
                .blended(SpriteBlend::Additive)
                .colored([0.5, 0.5, 0.5, 1.0])
                .on_layer(4),
        );
        let frame = render(device, queue, SRGB, |renderer, encoder, target| {
            renderer.draw(
                device,
                encoder,
                SpriteDraw {
                    target,
                    camera: &camera(),
                    batch: &batch,
                    atlas,
                },
            );
        });
        assert_matches_golden("sprite2d_frame.png", &frame);
    });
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
    if std::env::var_os("ORNIS_WRITE_SPRITE_GOLDEN").is_some() {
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
