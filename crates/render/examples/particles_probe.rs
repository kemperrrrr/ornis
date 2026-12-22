// qual:allow(srp, file_length=355) reason: "one demo probe: the four looks, the headless frame loop and its readback"
//! Particle demo probe: fire, smoke, sparks and rain through the frame plan.
//!
//! Run from the workspace root:
//!   cargo run -p ornis-render --example particles_probe
//!
//! The scene is deterministic (fixed seeds, fixed 1/60 s step): four emitters
//! cover the four looks of the particle system — additive fire, sorted
//! premultiplied-alpha smoke, short-lived mesh sparks and a box-shaped rain
//! volume. Every frame renders headlessly through [`RenderFrame3D`] and is
//! read back; the probe prints the emitter setup and the lit-pixel count of
//! each frame, and PASS when the last frame drew something.

use glam::Mat4;
use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_render::particles::EmitterInstance;
use ornis_render::particles::EmitterShape;
use ornis_render::particles::ParticleBlend;
use ornis_render::particles::ParticleEmitter;
use ornis_render::particles::ParticleForces;
use ornis_render::particles::ParticleStyle;
use ornis_render::render_backend::RenderContext;
use ornis_render::{Bloom, RenderFrame3D, Renderer3D, Technique};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
/// RGBA8 bytes per pixel.
const BYTES_PER_PIXEL: u32 = 4;
/// wgpu copy buffer row alignment (bytes).
const COPY_BYTES_PER_ROW_ALIGNMENT: u32 = 256;
/// Frames rendered before the probe judges the picture.
const FRAMES: u32 = 12;
/// Fixed frame step, so spawn accounting is deterministic.
const DT: f32 = 1.0 / 60.0;
/// Camera eye.
const CAMERA: Vec3 = Vec3::new(0.0, 2.2, 8.0);
/// Camera look-at point.
const TARGET: Vec3 = Vec3::new(0.0, 1.2, 0.0);
/// Vertical field of view, degrees.
const FOV_DEGREES: f32 = 50.0;
const NEAR: f32 = 0.1;
const FAR: f32 = 100.0;
/// A texel counts as lit when its brightest channel exceeds this.
const LIT_THRESHOLD: u8 = 2;
/// Rec. 709 luma weights of the peak-luminance report.
const LUMA_RED: f32 = 0.2126;
const LUMA_GREEN: f32 = 0.7152;
const LUMA_BLUE: f32 = 0.0722;
/// Demo mesh: a small sphere for the mesh-style sparks.
const MESH_RADIUS: f32 = 0.03;
const MESH_SECTORS: u32 = 8;
const MESH_STACKS: u32 = 6;
/// Ambient light channels passed to [`Renderer3D::set_lights`].
const AMBIENT_CHANNELS: usize = 3;
/// Demo forces: a gentle downward pull with air drag.
const DEMO_GRAVITY: Vec3 = Vec3::new(0.0, -3.0, 0.0);
const DEMO_DRAG: f32 = 0.5;

/// One named emitter of the demo scene.
struct DemoEmitter {
    name: &'static str,
    instance: EmitterInstance,
}

/// Authored parameters of one demo look: the emitter values the demo
/// varies from the component defaults, plus where the emitter stands.
struct Look {
    name: &'static str,
    shape: EmitterShape,
    extent: Vec3,
    rate: f32,
    lifetime: [f32; 2],
    speed: [f32; 2],
    direction: Vec3,
    spread: f32,
    size: [f32; 2],
    start: Vec4,
    end: Vec4,
    blend: ParticleBlend,
    style: ParticleStyle,
    seed: u32,
    cap: u32,
    origin: Vec3,
}

impl From<&Look> for ParticleEmitter {
    fn from(look: &Look) -> Self {
        Self {
            shape: look.shape,
            shape_extent: look.extent,
            spawn_rate: look.rate,
            lifetime: look.lifetime,
            speed: look.speed,
            direction: look.direction,
            spread_degrees: look.spread,
            size: look.size,
            color_start: look.start,
            color_end: look.end,
            blend: look.blend,
            style: look.style,
            seed: look.seed,
            max_particles: look.cap,
            ..Self::default()
        }
    }
}

/// Fire: a warm additive plume rising from a small ball.
const FIRE: Look = Look {
    name: "fire",
    shape: EmitterShape::Sphere,
    extent: Vec3::splat(0.12),
    rate: 320.0,
    lifetime: [0.5, 1.1],
    speed: [0.9, 2.0],
    direction: Vec3::Y,
    spread: 12.0,
    size: [0.16, 0.03],
    start: Vec4::new(1.0, 0.55, 0.12, 1.0),
    end: Vec4::new(0.8, 0.08, 0.0, 0.0),
    blend: ParticleBlend::Additive,
    style: ParticleStyle::Billboard,
    seed: 0x11,
    cap: 512,
    origin: Vec3::new(-1.6, 0.2, 0.0),
};

/// Smoke: slow alpha puffs above the fire; the alpha blend turns on the
/// far-to-near sort for the whole frame list.
const SMOKE: Look = Look {
    name: "smoke",
    shape: EmitterShape::Box,
    extent: Vec3::new(0.3, 0.05, 0.3),
    rate: 30.0,
    lifetime: [2.0, 4.0],
    speed: [0.3, 0.7],
    direction: Vec3::Y,
    spread: 35.0,
    size: [0.5, 1.4],
    start: Vec4::new(0.22, 0.22, 0.24, 0.35),
    end: Vec4::new(0.4, 0.4, 0.42, 0.0),
    blend: ParticleBlend::Alpha,
    style: ParticleStyle::Billboard,
    seed: 0x22,
    cap: 256,
    origin: Vec3::new(-1.6, 0.6, 0.0),
};

/// Sparks: fast, short-lived instances of the frame mesh.
const SPARKS: Look = Look {
    name: "sparks",
    shape: EmitterShape::Point,
    extent: Vec3::ONE,
    rate: 250.0,
    lifetime: [0.15, 0.5],
    speed: [3.0, 7.0],
    direction: Vec3::Y,
    spread: 70.0,
    size: [0.08, 0.02],
    start: Vec4::new(1.0, 0.9, 0.5, 1.0),
    end: Vec4::new(1.0, 0.3, 0.0, 0.0),
    blend: ParticleBlend::Additive,
    style: ParticleStyle::Mesh,
    seed: 0x33,
    cap: 384,
    origin: Vec3::new(1.6, 0.4, 0.0),
};

/// Rain: a wide flat box raining downward.
const RAIN: Look = Look {
    name: "rain",
    shape: EmitterShape::Box,
    extent: Vec3::new(4.0, 0.1, 4.0),
    rate: 800.0,
    lifetime: [0.6, 1.0],
    speed: [5.0, 8.0],
    direction: Vec3::NEG_Y,
    spread: 3.0,
    size: [0.03, 0.02],
    start: Vec4::new(0.55, 0.7, 0.9, 0.6),
    end: Vec4::new(0.4, 0.5, 0.7, 0.1),
    blend: ParticleBlend::Alpha,
    style: ParticleStyle::Billboard,
    seed: 0x44,
    cap: 1024,
    origin: Vec3::new(0.0, 5.0, 0.0),
};

/// The four demo looks: fire, smoke, sparks, rain.
// qual:allow(test_quality, untested) reason: "headless demo probe: the example is its own check (it exits nonzero when nothing drew)"
fn demo_scene() -> Vec<DemoEmitter> {
    [FIRE, SMOKE, SPARKS, RAIN]
        .into_iter()
        .enumerate()
        .map(|(index, look)| DemoEmitter {
            name: look.name,
            instance: EmitterInstance::placed(
                Entity::new(u32::try_from(index + 1).unwrap_or(u32::MAX)),
                ParticleEmitter::from(&look),
                look.origin,
                Quat::IDENTITY,
            ),
        })
        .collect()
}

/// Headless surface stand-in for the renderer: the probe renders offscreen.
fn surface_config_for(format: wgpu::TextureFormat) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: WIDTH,
        height: HEIGHT,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// Offscreen colour target the frame plan composites into.
// qual:allow(dry, duplicate) reason: "the offscreen target setup repeats the wgpu descriptor boilerplate of the sibling probes; sharing it would couple independent examples"
fn make_target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    // qual:allow(dry, fragment) reason: "wgpu texture-descriptor boilerplate: the fields are the API's required shape, not logic"
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particles probe target"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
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
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

/// Reads the colour target back into tightly packed RGBA8 rows.
fn read_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    label: &str,
) -> Vec<u8> {
    // qual:allow(dry, fragment) reason: "readback staging: the padded row layout is the wgpu copy contract"
    let unpadded = WIDTH * BYTES_PER_PIXEL;
    let padded = unpadded.div_ceil(COPY_BYTES_PER_ROW_ALIGNMENT) * COPY_BYTES_PER_ROW_ALIGNMENT;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (padded * HEIGHT) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(label) });
    // qual:allow(dry, fragment) reason: "the texture-to-buffer copy is the wgpu readback call order, not logic"
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(HEIGHT),
            },
        },
        wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    // qual:allow(dry, fragment) reason: "the map/poll handshake is the wgpu asynchronous readback contract"
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err() {
        eprintln!("GPU poll failed during {label} readback");
        return Vec::new();
    }
    let Ok(Ok(())) = rx.recv() else {
        eprintln!("map {label} readback failed");
        return Vec::new();
    };
    let Ok(data) = slice.get_mapped_range() else {
        eprintln!("get_mapped_range failed for {label}");
        return Vec::new();
    };
    // qual:allow(dry, fragment) reason: "the row repack mirrors the padded-copy layout the readback produced"
    let mut pixels = vec![0u8; (unpadded * HEIGHT) as usize];
    for y in 0..HEIGHT as usize {
        let src = &data[y * padded as usize..][..unpadded as usize];
        pixels[y * unpadded as usize..][..unpadded as usize].copy_from_slice(src);
    }
    drop(data);
    readback.unmap();
    pixels
}

/// `(lit pixels, peak luminance in [0, 1])` of one RGBA8 frame.
// qual:allow(test_quality, untested) reason: "headless demo probe: the example is its own check (it exits nonzero when nothing drew)"
fn lit_stats(pixels: &[u8]) -> (u32, f32) {
    let mut lit = 0u32;
    let mut peak = 0.0f32;
    for texel in pixels.chunks_exact(BYTES_PER_PIXEL as usize) {
        let [r, g, b, _] = [texel[0], texel[1], texel[2], texel[3]];
        if r.max(g).max(b) > LIT_THRESHOLD {
            lit += 1;
        }
        let luminance =
            LUMA_RED * f32::from(r) + LUMA_GREEN * f32::from(g) + LUMA_BLUE * f32::from(b);
        peak = peak.max(luminance);
    }
    (lit, peak / f32::from(u8::MAX))
}

fn main() {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let (target_tex, target_view) = make_target(&device, format);
    let surface_config = surface_config_for(format);
    let renderer = Renderer3D::new(&device, &surface_config, 1);
    let mesh = ornis_render::create_sphere(&device, MESH_RADIUS, MESH_SECTORS, MESH_STACKS);

    let aspect = WIDTH as f32 / HEIGHT as f32;
    let view = glam::camera::rh::view::look_at_mat4(CAMERA, TARGET, Vec3::Y);
    let projection =
        glam::camera::rh::proj::directx::perspective(FOV_DEGREES.to_radians(), aspect, NEAR, FAR);
    let view_proj: Mat4 = projection * view;
    renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), CAMERA.to_array());
    renderer.set_lights(&queue, [0.0; AMBIENT_CHANNELS], &[]);

    let demo = demo_scene();
    let emitters: Vec<EmitterInstance> = demo.iter().map(|d| d.instance.clone()).collect();
    let forces = ParticleForces {
        gravity: DEMO_GRAVITY,
        drag: DEMO_DRAG,
        ..Default::default()
    };

    println!(
        "particle demo: {} emitters, {FRAMES} frames at {WIDTH}x{HEIGHT}",
        demo.len()
    );
    for demo_emitter in &demo {
        let emitter = &demo_emitter.instance.emitter;
        println!(
            "  {:6} {:?} blend {:?} rate {:.0}/s cap {} spread {:.0}deg",
            demo_emitter.name,
            emitter.style,
            emitter.blend,
            emitter.spawn_rate,
            emitter.max_particles,
            emitter.spread_degrees,
        );
    }

    let mut frame = RenderFrame3D::new_with(format, (WIDTH, HEIGHT), Technique::Hybrid, Bloom::Off);
    let mut last = (0u32, 0.0f32);
    for step in 0..FRAMES {
        renderer.set_frame_time(DT);
        renderer.set_particles(&emitters, forces);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("particles probe frame"),
        });
        frame.render(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target: &target_view,
            },
            &renderer,
            &mesh,
            0,
        );
        queue.submit(std::iter::once(encoder.finish()));
        let pixels = read_target(&device, &queue, &target_tex, "particles probe frame");
        last = lit_stats(&pixels);
        println!("frame {step:2}: lit {:5} px, peak {:.3}", last.0, last.1);
    }

    if last.0 > 0 {
        println!("PASS: the particle demo drew {} px", last.0);
    } else {
        eprintln!("FAIL: the particle demo drew nothing");
        std::process::exit(1);
    }
}
