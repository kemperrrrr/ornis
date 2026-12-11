//! Headless GPU pixel gates for the per-triangle culling of custom meshes
//! (#235, [`Renderer3D::set_triangle_culling`]).
//!
//! Two renderers draw the same frames through the frame plan, one with
//! triangle culling on, and every frame must render bit-identical pixels:
//! the culled copy keeps the triangle order and only replaces triangles
//! that produce no fragment by degenerate ones. The scene holds two dense
//! custom spheres: a large one crossing the left frame edge (its far half
//! back-facing, part of it off-screen, plus explicit degenerate
//! triangles), and a small far one whose triangles fall between pixel
//! centres. The matrix covers a single-sample target (the pixel-centre
//! test on), 4× MSAA (the test off), and TAA (the culling follows the
//! jittered camera of every frame).
//!
//! The single-sample frame also pins the kernel against its CPU reference
//! ([`triangle_cull_reference`]): every triangle of the read-back copies
//! gets the reference's verdict, but for a handful of rounding ties at the
//! slack boundary.

#![cfg(feature = "test-util")]

#[allow(dead_code)]
mod common;

use common::cull_scene::{
    AMBIENT, EYE, FORMAT, FRAME_H, FRAME_W, camera_vp, frame_spec, gray_material, instance_from,
    on_screen,
};
use common::sized::render_and_readback;
use glam::{Mat4, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::Engine;
use ornis_core::units::UnitVec3;
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, MIN_CULLED_TRIANGLES, MSAA_SAMPLE_COUNT, MotionValidity,
    RenderContext, RenderFrame3D, Renderer3D, SINGLE_SAMPLE_COUNT, SkinnedDraw, StagedCustomMesh,
    Technique, TriangleCullSnapshot, TriangleCulling, Vertex, create_sphere, custom_draw_items,
    negotiate_sample_count, triangle_cull_reference, upload_vertex_rows,
};

/// Frames of the TAA series (each with its own jitter).
const TAA_FRAMES: usize = 4;
/// Tessellation of the large sphere: 2 880 triangles.
const LARGE: (u32, u32) = (48, 30);
/// Tessellation of the far sphere: 704 triangles.
const SMALL: (u32, u32) = (24, 16);
/// Degenerate triangles appended to the large sphere's indices.
const DEGENERATE: u32 = 64;
/// Reference disagreements tolerated per culled triangle count (rounding
/// ties at the slack boundary between the kernel's and glam's sums).
const TIE_RATIO: usize = 200;

/// One custom sphere: its rows and indices, and where it stands.
struct Sphere {
    /// Object-space rows (unit sphere).
    positions: Vec<[f32; 3]>,
    /// Triangle list.
    indices: Vec<u32>,
    /// Placement in the world.
    model: Mat4,
}

/// A UV sphere of radius 1 with `sectors × stacks` quads, every triangle
/// wound counter-clockwise seen from outside.
fn sphere((sectors, stacks): (u32, u32), model: Mat4) -> Sphere {
    let mut positions = Vec::new();
    for stack in 0..=stacks {
        let polar = std::f32::consts::PI * stack as f32 / stacks as f32;
        for sector in 0..=sectors {
            let azimuth = std::f32::consts::TAU * sector as f32 / sectors as f32;
            let (sin_p, cos_p) = polar.sin_cos();
            let (sin_a, cos_a) = azimuth.sin_cos();
            positions.push([sin_p * cos_a, cos_p, sin_p * sin_a]);
        }
    }
    let row = sectors + 1;
    let mut indices = Vec::new();
    for stack in 0..stacks {
        for sector in 0..sectors {
            let (a, b) = (stack * row + sector, (stack + 1) * row + sector);
            for [i0, i1, i2] in [[a, b, a + 1], [a + 1, b, b + 1]] {
                indices.extend(outward(&positions, [i0, i1, i2]));
            }
        }
    }
    Sphere {
        positions,
        indices,
        model,
    }
}

/// `triangle` wound counter-clockwise seen from outside the unit sphere.
fn outward(positions: &[[f32; 3]], triangle: [u32; 3]) -> [u32; 3] {
    let [a, b, c] = triangle.map(|index| Vec3::from_array(positions[index as usize]));
    let [i0, i1, i2] = triangle;
    match (b - a).cross(c - a).dot(a + b + c) >= 0.0 {
        true => [i0, i1, i2],
        false => [i0, i2, i1],
    }
}

/// The large sphere crossing the left edge (with degenerate triangles) and
/// the far sphere a few pixels wide.
fn spheres() -> [Sphere; 2] {
    let edge =
        Mat4::from_translation(on_screen(-1.0, 0.1, 9.0)) * Mat4::from_scale(Vec3::splat(2.5));
    let mut large = sphere(LARGE, edge);
    for index in 0..DEGENERATE {
        large.indices.extend([index, index, index + 1]);
    }
    let far =
        Mat4::from_translation(on_screen(0.4, 0.2, 60.0)) * Mat4::from_scale(Vec3::splat(0.6));
    [large, sphere(SMALL, far)]
}

/// Uploads `spheres` as classic custom entries (no morphs, CPU draws).
fn stage(device: &wgpu::Device, spheres: &[Sphere]) -> Vec<StagedCustomMesh> {
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    spheres
        .iter()
        .map(|sphere| {
            let rows: Vec<Vertex> = sphere
                .positions
                .iter()
                .map(|&position| Vertex {
                    position,
                    normal: position,
                    uv: [0.5, 0.5],
                    tangent: [1.0, 0.0, 0.0],
                    handedness: [1.0, 0.0],
                })
                .collect();
            let mesh = upload_vertex_rows(device, &rows, &sphere.indices).expect("valid sphere");
            StagedCustomMesh {
                entity: store.create_entity(),
                mesh,
                morph: None,
                instance: instance_from(sphere.model),
                motion_valid: MotionValidity::Valid,
                draw: SkinnedDraw::Cpu,
                shadow: SkinnedDraw::Cpu,
                lod: 0,
            }
        })
        .collect()
}

/// The key light, without shadows (the culling covers the camera passes
/// only; shadow views read the source indices either way).
fn lights() -> [LightDesc; 1] {
    [LightDesc::Directional {
        direction: UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3)).expect("non-zero axis"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Disabled,
    }]
}

/// Renders `frames` frames of [`spheres`] (behind one shared-batch sphere)
/// under `aa` with `samples` and `culling`; returns every frame's pixels
/// and the last frame's culling snapshot.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (aa, samples): (AntiAliasMode, u32),
    (culling, frames): (TriangleCulling, usize),
) -> (Vec<Vec<u8>>, Option<TriangleCullSnapshot>) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), samples);
    renderer.set_anti_alias(aa);
    renderer.set_triangle_culling(culling);
    assert_eq!(renderer.triangle_culling(), culling);
    renderer.upload_materials(device, queue, &[gray_material()]);
    let mesh = create_sphere(device, 1.0, 16, 12);
    let customs = stage(device, &spheres());
    let wiring = AaWiring::new(aa);
    let size = (FRAME_W, FRAME_H);
    let mut plan = RenderFrame3D::new_with_aa_samples(
        FORMAT,
        size,
        Technique::Hybrid,
        Bloom::Off,
        wiring,
        samples,
    );
    let mut instances = vec![instance_from(Mat4::from_translation(on_screen(
        0.3, -0.2, 7.0,
    )))];
    let count = instances.len() as u32;
    instances.extend(customs.iter().map(|entry| entry.instance));
    let pixels = (0..frames)
        .map(|_| {
            renderer.upload_instances(device, queue, &instances);
            renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
            renderer.set_lights(queue, AMBIENT, &lights());
            let items = custom_draw_items(&customs, count);
            render_and_readback(device, queue, &frame_spec(), |encoder, target| {
                let context = RenderContext {
                    device,
                    queue,
                    encoder,
                    target,
                };
                plan.render_with_custom(context, &renderer, &mesh, count, &items);
            })
        })
        .collect();
    (pixels, renderer.triangle_cull_snapshot(device, queue))
}

/// Asserts culling on renders `frames` frames bit-identical to culling off
/// under `aa`, and that both spheres were culled and drawn from their
/// copies; returns the last snapshot.
fn assert_parity(aa: AntiAliasMode, frames: usize) -> Option<TriangleCullSnapshot> {
    // `ORNIS_REQUIRE_GPU=1` (CI) turns a missing adapter into a failure.
    let (adapter, device, queue) = common::adapter_or_skip()?;
    let samples = match aa {
        AntiAliasMode::Msaa => negotiate_sample_count(&adapter, MSAA_SAMPLE_COUNT),
        _ => SINGLE_SAMPLE_COUNT,
    };
    let (unculled, none) = render(
        &device,
        &queue,
        (aa, samples),
        (TriangleCulling::Off, frames),
    );
    assert!(none.is_none(), "culling off makes no copies");
    let (culled, snapshot) = render(
        &device,
        &queue,
        (aa, samples),
        (TriangleCulling::On, frames),
    );
    for (frame, (off, on)) in unculled.iter().zip(&culled).enumerate() {
        let differing = off
            .chunks(4)
            .zip(on.chunks(4))
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(
            differing, 0,
            "{aa:?} ×{samples} frame {frame}: pixels differ"
        );
    }
    let snapshot = snapshot.expect("culling on copies the spheres' indices");
    assert_eq!(snapshot.draws.len(), 2, "{snapshot:?}");
    assert!(
        snapshot.draws.iter().all(Option::is_some),
        "both spheres are culled: {:?}",
        snapshot.draws
    );
    assert!(
        snapshot.drawn >= 2,
        "the colour passes draw the copies, not the source indices: {}",
        snapshot.drawn
    );
    Some(snapshot)
}

/// Per draw of `snapshot`: the triangles the kernel dropped, and the count
/// whose verdict differs from the reference's for `spheres` in a
/// single-sample frame.
fn verdicts(snapshot: &TriangleCullSnapshot, spheres: &[Sphere]) -> Vec<(usize, usize)> {
    let target = ((FRAME_W, FRAME_H), SINGLE_SAMPLE_COUNT);
    snapshot
        .draws
        .iter()
        .zip(spheres)
        .map(|(draw, sphere)| {
            let (first, range) = draw.clone().expect("culled draw");
            let copy = &snapshot.indices[first as usize..][..range.len()];
            let reference = triangle_cull_reference(
                (&sphere.positions, 0),
                &sphere.indices,
                (sphere.model, camera_vp()),
                target,
            );
            let kept = copy
                .chunks_exact(3)
                .zip(sphere.indices.chunks_exact(3))
                .map(|(copied, source)| copied == source && source[0] != source[1]);
            let dropped = kept.clone().filter(|kept| !kept).count();
            let ties = kept
                .zip(&reference)
                .filter(|(gpu, cpu)| gpu != *cpu)
                .count();
            (dropped, ties)
        })
        .collect()
}

#[test]
fn gpu_parity_triangle_cull_single_sample_matches_the_reference() {
    let Some(snapshot) = assert_parity(AntiAliasMode::Off, 1) else {
        return;
    };
    let spheres = spheres();
    let triangles: Vec<usize> = spheres
        .iter()
        .map(|sphere| sphere.indices.len() / 3)
        .collect();
    assert!(
        triangles
            .iter()
            .all(|&count| count >= MIN_CULLED_TRIANGLES as usize)
    );
    let verdicts = verdicts(&snapshot, &spheres);
    for ((_, ties), count) in verdicts.iter().zip(&triangles) {
        assert!(*ties <= count / TIE_RATIO, "{verdicts:?} of {triangles:?}");
    }
    let [(large, _), (far, _)] = [verdicts[0], verdicts[1]];
    assert!(
        large > triangles[0] / 2 && large < triangles[0],
        "the far half, the off-screen part and the degenerates drop, the rest stays: \
         {verdicts:?}"
    );
    assert!(
        far > triangles[1] * 3 / 4 && far < triangles[1],
        "most of the far sphere (about 3.5 px wide) misses every pixel centre, the \
         triangles over one stay: {verdicts:?}"
    );
}

#[test]
fn gpu_parity_triangle_cull_msaa() {
    assert_parity(AntiAliasMode::Msaa, 1);
}

#[test]
fn gpu_parity_triangle_cull_taa_follows_the_jitter() {
    assert_parity(AntiAliasMode::Taa, TAA_FRAMES);
}
