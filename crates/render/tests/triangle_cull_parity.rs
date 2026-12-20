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
//! Three more single-sample scenes cover the inputs the first one does
//! not: a sphere crossing the near plane with vertices behind the eye, a
//! mirrored one (`scale.x < 0`, flipped screen winding) and a detail level
//! past the start of both buffers (`first_index > 0`, `base_vertex > 0`);
//! a morphed sphere whose target moves it from beyond the left edge into
//! the frame (the culling must read the morphed rows, so the morph pass
//! runs first); and the first scene moved 10⁴ and 10⁵ m from the world
//! origin, where the kernel's rounding bound outgrows the snapping slack.
//!
//! The single-sample frames near the origin also pin the kernel against its
//! CPU reference ([`triangle_cull_reference`]): every triangle of the
//! read-back copies gets the reference's verdict, but for a rounding tie
//! or two at the slack boundary.

#![cfg(feature = "test-util")]

#[allow(dead_code)]
mod common;

use common::cull_scene::{
    AMBIENT, EYE, FORMAT, FRAME_H, FRAME_W, camera_vp, frame_spec, gray_material, instance_from,
    on_screen,
};
use common::sized::render_and_readback;
use std::sync::Arc;

use glam::{Mat4, Vec3};
use ornis_animation::{MorphTarget, SkinningMode};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::UnitVec3;
use ornis_core::{Engine, Entity};
use ornis_render::extraction::{CustomLod, CustomMeshEntry, MeshPose};
use ornis_render::mesh_upload::custom_vertices;
use ornis_render::morph::stage_morph;
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, LodLevel, MIN_CULLED_TRIANGLES, MSAA_SAMPLE_COUNT,
    MotionValidity, RenderContext, RenderFrame3D, Renderer3D, SINGLE_SAMPLE_COUNT, SkinnedDraw,
    StagedCustomMesh, Technique, TriangleCullSnapshot, TriangleCulling, Vertex, create_sphere,
    custom_draw_items, negotiate_sample_count, triangle_cull_reference, upload_vertex_rows,
};

/// Frames of the TAA series (each with its own jitter).
const TAA_FRAMES: usize = 4;
/// Tessellation of the large sphere: 2 880 triangles.
const LARGE: (u32, u32) = (48, 30);
/// Tessellation of the far sphere: 704 triangles.
const SMALL: (u32, u32) = (24, 16);
/// Degenerate triangles appended to the large sphere's indices.
const DEGENERATE: u32 = 64;
/// Reference disagreements tolerated: one per this many triangles, plus
/// one (rounding ties at the slack boundary between the kernel's and
/// glam's sums).
const TIE_RATIO: usize = 1000;
/// Distances from the world origin of the far scenes (m).
const FAR_OFFSETS: [f32; 2] = [1.0e4, 1.0e5];

/// One custom sphere: its rows and indices, and where it stands.
struct Sphere {
    /// Object-space rows (unit sphere).
    positions: Vec<[f32; 3]>,
    /// Triangle list.
    indices: Vec<u32>,
    /// Placement in the world.
    model: Mat4,
    /// The drawn level, when the buffers hold more than one.
    level: Option<LodLevel>,
}

impl Sphere {
    /// The drawn level's base vertex and indices.
    fn drawn(&self) -> (u32, &[u32]) {
        match self.level {
            Some(level) => (
                level.base_vertex.unsigned_abs(),
                &self.indices[level.indices().start as usize..level.indices().end as usize],
            ),
            None => (0, &self.indices),
        }
    }
}

/// Where the camera stands: the frame's view-projection and eye, moved
/// `offset` from the shared scene's.
#[derive(Clone, Copy)]
struct View {
    /// View-projection of the frame.
    view_proj: Mat4,
    /// World-space eye.
    eye: [f32; 3],
    /// World translation added to every placement.
    offset: Vec3,
}

impl View {
    /// [`camera_vp`] from [`EYE`], moved `offset`.
    fn at(offset: Vec3) -> Self {
        Self {
            view_proj: camera_vp() * Mat4::from_translation(-offset),
            eye: (Vec3::from_array(EYE) + offset).to_array(),
            offset,
        }
    }

    /// `model` moved with the view.
    fn place(&self, model: Mat4) -> Mat4 {
        Mat4::from_translation(self.offset) * model
    }
}

/// The custom geometry of a scene.
enum Customs {
    /// Spheres uploaded as rows (no morphs).
    Spheres(Vec<Sphere>),
    /// Entries staged through the renderer (morphs).
    Entries(Vec<CustomMeshEntry>),
}

impl Customs {
    /// Custom draws of the scene.
    fn len(&self) -> usize {
        match self {
            Self::Spheres(spheres) => spheres.len(),
            Self::Entries(entries) => entries.len(),
        }
    }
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
        level: None,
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
/// the far sphere a few pixels wide, moved with `view`.
fn spheres(view: View) -> Vec<Sphere> {
    let edge =
        Mat4::from_translation(on_screen(-1.0, 0.1, 9.0)) * Mat4::from_scale(Vec3::splat(2.5));
    let mut large = sphere(LARGE, view.place(edge));
    for index in 0..DEGENERATE {
        large.indices.extend([index, index, index + 1]);
    }
    let far =
        Mat4::from_translation(on_screen(0.4, 0.2, 60.0)) * Mat4::from_scale(Vec3::splat(0.6));
    vec![large, sphere(SMALL, view.place(far))]
}

/// A sphere crossing the near plane (vertices behind the eye, the eye just
/// outside), a mirrored one, and one drawn at a second level stored after
/// a first in both buffers.
fn awkward_spheres() -> Vec<Sphere> {
    // 0.65 m around a point 0.4 m ahead and 0.59 m aside: from 0.25 m
    // behind the eye to 1.05 m ahead, 0.71 m from the eye.
    let near =
        Mat4::from_translation(on_screen(1.6, 0.0, 0.4)) * Mat4::from_scale(Vec3::splat(0.65));
    let mirrored = Mat4::from_translation(on_screen(0.5, 0.4, 12.0))
        * Mat4::from_scale(Vec3::new(-1.2, 1.2, 1.2));
    let leveled =
        Mat4::from_translation(on_screen(-0.4, -0.4, 14.0)) * Mat4::from_scale(Vec3::splat(1.5));
    [near, mirrored]
        .map(|model| sphere(LARGE, model))
        .into_iter()
        .chain([second_level(leveled)])
        .collect()
}

/// A [`LARGE`] sphere stored after a [`SMALL`] one in both buffers and
/// drawn as level 1: `first_index` and `base_vertex` past both starts.
fn second_level(model: Mat4) -> Sphere {
    let (first, second) = (sphere(SMALL, model), sphere(LARGE, model));
    let level = LodLevel {
        first_index: first.indices.len() as u32,
        index_count: second.indices.len() as u32,
        base_vertex: first.positions.len() as i32,
    };
    Sphere {
        positions: [first.positions, second.positions].concat(),
        indices: [first.indices, second.indices].concat(),
        model,
        level: Some(level),
    }
}

/// A [`LARGE`] sphere placed beyond the left edge with one morph target
/// (weight 1) moving every vertex into the frame centre.
fn morphed_entry() -> CustomMeshEntry {
    let depth = 10.0;
    let sphere = sphere(LARGE, Mat4::IDENTITY);
    let (vertices, indices) =
        custom_vertices(&sphere.positions, &sphere.indices).expect("valid sphere");
    let beyond = on_screen(-2.6, 0.0, depth);
    let delta = (on_screen(0.0, 0.0, depth) - beyond).to_array();
    let targets = vec![MorphTarget::positions(vec![delta; vertices.len()])];
    let stage = stage_morph(0, vertices.len(), &targets, &[1.0]);
    CustomMeshEntry {
        entity: Entity::new(0),
        vertices: vertices.into(),
        indices: Arc::from(indices),
        instance: instance_from(Mat4::from_translation(beyond)),
        motion_valid: MotionValidity::Valid,
        skinning: SkinningMode::Cpu,
        joint_palette: None,
        ik: None,
        pose: MeshPose::Skinned,
        morph_targets: targets.into(),
        morph_stage: Some(stage),
        lod: CustomLod::Off,
    }
}

/// Uploads `spheres` as classic custom entries (no morphs, CPU draws), each
/// drawn at its level.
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
            let mut mesh =
                upload_vertex_rows(device, &rows, &sphere.indices).expect("valid sphere");
            let lod = match sphere.level {
                Some(level) => {
                    let full = mesh.lod(0);
                    mesh.lods = vec![full, level];
                    1
                }
                None => 0,
            };
            StagedCustomMesh {
                entity: store.create_entity(),
                mesh,
                morph: None,
                ik: None,
                instance: instance_from(sphere.model),
                motion_valid: MotionValidity::Valid,
                draw: SkinnedDraw::Cpu,
                shadow: SkinnedDraw::Cpu,
                lod,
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

/// Renders `frames` frames of `customs` (behind one shared-batch sphere)
/// seen from `view` under `aa` with `samples` and `culling`; returns every
/// frame's pixels and the last frame's culling snapshot.
fn render(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    (aa, samples): (AntiAliasMode, u32),
    (culling, frames): (TriangleCulling, usize),
    (customs, view): (&Customs, View),
) -> (Vec<Vec<u8>>, Option<TriangleCullSnapshot>) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), samples);
    renderer.set_anti_alias(aa);
    renderer.set_triangle_culling(culling);
    assert_eq!(renderer.triangle_culling(), culling);
    renderer.upload_materials(device, queue, &[gray_material()]);
    let mesh = create_sphere(device, 1.0, 16, 12);
    let staged = match customs {
        Customs::Spheres(spheres) => stage(device, spheres),
        Customs::Entries(entries) => renderer.stage_custom_meshes(device, queue, entries),
    };
    assert_eq!(staged.len(), customs.len(), "every custom entry stages");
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
    let shared = Mat4::from_translation(on_screen(0.3, -0.2, 7.0));
    let mut instances = vec![instance_from(view.place(shared))];
    let count = instances.len() as u32;
    instances.extend(staged.iter().map(|entry| entry.instance));
    let pixels = (0..frames)
        .map(|_| {
            renderer.upload_instances(device, queue, &instances);
            renderer.set_camera(queue, &view.view_proj.to_cols_array_2d(), view.eye);
            renderer.set_lights(queue, AMBIENT, &lights());
            let items = custom_draw_items(&staged, count);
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

/// Asserts culling on renders `frames` frames of `customs` from `view`
/// bit-identical to culling off under `aa`, and that every custom draw
/// was culled and drawn from its copy; returns the last snapshot.
fn assert_parity(
    aa: AntiAliasMode,
    frames: usize,
    (customs, view): (&Customs, View),
) -> Option<TriangleCullSnapshot> {
    // `ORNIS_REQUIRE_GPU=1` (CI) turns a missing adapter into a failure.
    let (adapter, device, queue) = common::adapter_or_skip()?;
    let samples = match aa {
        AntiAliasMode::Msaa => negotiate_sample_count(&adapter, MSAA_SAMPLE_COUNT),
        _ => SINGLE_SAMPLE_COUNT,
    };
    let gpu = (&device, &queue);
    let scene = (customs, view);
    let (unculled, none) = render(gpu, (aa, samples), (TriangleCulling::Off, frames), scene);
    assert!(none.is_none(), "culling off makes no copies");
    let (culled, snapshot) = render(gpu, (aa, samples), (TriangleCulling::On, frames), scene);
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
    let snapshot = snapshot.expect("culling on copies the customs' indices");
    assert_eq!(snapshot.draws.len(), customs.len(), "{snapshot:?}");
    assert!(
        snapshot.draws.iter().all(Option::is_some),
        "every custom is culled: {:?}",
        snapshot.draws
    );
    assert!(
        snapshot.drawn as usize >= customs.len(),
        "the colour passes draw the copies, not the source indices: {}",
        snapshot.drawn
    );
    Some(snapshot)
}

/// Whether each triangle of draw `draw`'s copy in `snapshot` is its source
/// triangle of `source` (kept) rather than a degenerate stand-in.
fn kept(snapshot: &TriangleCullSnapshot, draw: usize, source: &[u32]) -> Vec<bool> {
    let (first, range) = snapshot.draws[draw].clone().expect("culled draw");
    assert_eq!(range.len(), source.len(), "the copy spans the drawn level");
    let copy = &snapshot.indices[first as usize..][..range.len()];
    copy.chunks_exact(3)
        .zip(source.chunks_exact(3))
        .map(|(copied, source)| copied == source && source[0] != source[1])
        .collect()
}

/// Per draw of `snapshot`: the triangles the kernel dropped, and the count
/// whose verdict differs from the reference's for `spheres` seen through
/// `view_proj` in a single-sample frame.
fn verdicts(
    snapshot: &TriangleCullSnapshot,
    spheres: &[Sphere],
    view_proj: Mat4,
) -> Vec<(usize, usize)> {
    let target = ((FRAME_W, FRAME_H), SINGLE_SAMPLE_COUNT);
    spheres
        .iter()
        .enumerate()
        .map(|(draw, sphere)| {
            let (base_vertex, source) = sphere.drawn();
            let kept = kept(snapshot, draw, source);
            let reference = triangle_cull_reference(
                (&sphere.positions, base_vertex),
                source,
                (sphere.model, view_proj),
                target,
            );
            let dropped = kept.iter().filter(|kept| !**kept).count();
            let ties = kept
                .iter()
                .zip(&reference)
                .filter(|(gpu, cpu)| gpu != cpu)
                .count();
            (dropped, ties)
        })
        .collect()
}

/// Triangles each of `spheres` draws.
fn triangle_counts(spheres: &[Sphere]) -> Vec<usize> {
    spheres
        .iter()
        .map(|sphere| sphere.drawn().1.len() / 3)
        .collect()
}

/// Asserts `verdicts` disagree with the reference on at most one triangle
/// in [`TIE_RATIO`] (plus one) of each draw's `triangles`.
fn assert_few_ties(verdicts: &[(usize, usize)], triangles: &[usize]) {
    for ((_, ties), count) in verdicts.iter().zip(triangles) {
        assert!(
            *ties <= count / TIE_RATIO + 1,
            "{verdicts:?} of {triangles:?}"
        );
    }
}

#[test]
fn gpu_parity_triangle_cull_single_sample_matches_the_reference() {
    let view = View::at(Vec3::ZERO);
    let spheres = spheres(view);
    let triangles = triangle_counts(&spheres);
    let customs = Customs::Spheres(spheres);
    let Some(snapshot) = assert_parity(AntiAliasMode::Off, 1, (&customs, view)) else {
        return;
    };
    let Customs::Spheres(spheres) = &customs else {
        unreachable!("built as spheres");
    };
    assert!(
        triangles
            .iter()
            .all(|&count| count >= MIN_CULLED_TRIANGLES as usize)
    );
    let verdicts = verdicts(&snapshot, spheres, view.view_proj);
    assert_few_ties(&verdicts, &triangles);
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
fn gpu_parity_triangle_cull_near_plane_mirror_and_level() {
    let view = View::at(Vec3::ZERO);
    let spheres = awkward_spheres();
    let triangles = triangle_counts(&spheres);
    let customs = Customs::Spheres(spheres);
    let Some(snapshot) = assert_parity(AntiAliasMode::Off, 1, (&customs, view)) else {
        return;
    };
    let Customs::Spheres(spheres) = &customs else {
        unreachable!("built as spheres");
    };
    let verdicts = verdicts(&snapshot, spheres, view.view_proj);
    assert_few_ties(&verdicts, &triangles);
    for ((dropped, _), count) in verdicts.iter().zip(&triangles) {
        assert!(
            *dropped > count / 4 && dropped < count,
            "each sphere loses its back faces and keeps its front: {verdicts:?} of \
             {triangles:?}"
        );
    }
}

#[test]
fn gpu_parity_triangle_cull_reads_the_morphed_rows() {
    let entry = morphed_entry();
    let source = entry.indices.clone();
    let customs = Customs::Entries(vec![entry]);
    let view = View::at(Vec3::ZERO);
    let Some(snapshot) = assert_parity(AntiAliasMode::Off, 1, (&customs, view)) else {
        return;
    };
    // Culled from the bind pose, beyond the left edge, every triangle would
    // drop (and the pixels would differ): the morphed sphere at the frame
    // centre keeps the front triangles over a pixel centre.
    let kept = kept(&snapshot, 0, &source);
    let survivors = kept.iter().filter(|kept| **kept).count();
    assert!(
        survivors > kept.len() / 20 && survivors < kept.len(),
        "the culling reads the morphed rows: {survivors} of {} kept",
        kept.len()
    );
}

#[test]
fn gpu_parity_triangle_cull_far_from_the_origin() {
    for distance in FAR_OFFSETS {
        let view = View::at(Vec3::new(distance, 0.0, distance));
        let spheres = spheres(view);
        let customs = Customs::Spheres(spheres);
        let Some(snapshot) = assert_parity(AntiAliasMode::Off, 1, (&customs, view)) else {
            return;
        };
        let Customs::Spheres(spheres) = &customs else {
            unreachable!("built as spheres");
        };
        // The screen tests keep nearly everything this far out (their slack
        // grows with the rounding bound); the degenerates and the part well
        // past the left edge still drop.
        let (large, _) = verdicts(&snapshot, spheres, view.view_proj)[0];
        assert!(
            large > DEGENERATE as usize,
            "{distance} m: {large} dropped of the large sphere"
        );
    }
}

#[test]
fn gpu_parity_triangle_cull_msaa() {
    let view = View::at(Vec3::ZERO);
    assert_parity(
        AntiAliasMode::Msaa,
        1,
        (&Customs::Spheres(spheres(view)), view),
    );
}

#[test]
fn gpu_parity_triangle_cull_taa_follows_the_jitter() {
    let view = View::at(Vec3::ZERO);
    assert_parity(
        AntiAliasMode::Taa,
        TAA_FRAMES,
        (&Customs::Spheres(spheres(view)), view),
    );
}
