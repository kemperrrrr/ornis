//! The `custom` scene of the frame A/B (#126, step 3): [`CUSTOM_COUNT`]
//! rigid custom spheres (one shared `sphere_soup` of
//! [`CUSTOM_TESSELLATION`], converted like an inline `MeshDesc::Custom`)
//! on the scene grid, through the production path of custom geometry:
//! `stage_custom_meshes`, `select_custom_lods`, `custom_draw_items`, and
//! the g-buffer and shadow passes with those draws. Custom meshes never
//! join the culled batch, so every one of them is drawn every frame and
//! frame culling stays `Off`.
//!
//! Three arms interleave in blocks: `off` ([`LodSelection::OFF`], every
//! custom at its source mesh), `lod` ([`BENCH_LOD`], levels generated
//! once per mesh contents and picked per entity, the shadow views at each
//! entity's color level, #373), and `lod_full` (`lod` with the shadow
//! views at level 0, [`ShadowLod::Full`]: the frame before #373). The
//! `off_tri` and `lod_tri` arms are `off` and `lod` with the per-triangle
//! culling of #235 ([`TriangleCulling::On`]): its compute pass runs inside
//! the timed g-buffer submission. Their `frame ab custom` lines carry the
//! staging and selection as `upload` inside `cpu`; the `triangles` lines
//! give the color triangles of a block's last frame, its custom count per
//! level, the triangles each shadow view draws, and the color triangles
//! the culling replaced by degenerate ones.

use std::sync::Arc;
use std::time::Instant;

use ornis_animation::SkinningMode;
use ornis_core::Entity;
use ornis_render::antialias::MotionValidity;
use ornis_render::extraction::{CustomLod, CustomMeshEntry, MeshPose};
use ornis_render::mesh_upload::custom_vertices;
use ornis_render::{
    CustomGbufferDraw, FrameCulling, LodSelection, MAX_LOD_LEVELS, Mesh, Renderer3D, ShadowLod,
    StagedCustomMesh, TriangleCulling, create_sphere, custom_draw_items, sphere_soup,
};

use super::arms::BENCH_LOD;
use super::report::{Sample, Series, Writes, report};
use super::scene::{EYE, grid, lit_renderer};
use super::stamps::{Stamps, timed_passes};
use super::{BLOCK_FRAMES, ROUNDS, WARM_FRAMES, submit_and_wait};

/// Custom entities of the scene.
const CUSTOM_COUNT: usize = 1024;
/// Sectors and stacks of the custom sphere (radius 1, scaled to the grid's
/// 0.5 by each instance).
const CUSTOM_TESSELLATION: (u32, u32) = (32, 16);
/// Camera far plane (m): past the farthest grid corner.
const CUSTOM_FAR: f32 = 400.0;
/// One arm: name, selection, shadow level, and triangle culling.
type CustomArm = (&'static str, LodSelection, ShadowLod, TriangleCulling);
/// The arms.
const CUSTOM_ARMS: [CustomArm; 5] = [
    (
        "off",
        LodSelection::OFF,
        ShadowLod::Camera,
        TriangleCulling::Off,
    ),
    (
        "off_tri",
        LodSelection::OFF,
        ShadowLod::Camera,
        TriangleCulling::On,
    ),
    ("lod_full", BENCH_LOD, ShadowLod::Full, TriangleCulling::Off),
    ("lod", BENCH_LOD, ShadowLod::Camera, TriangleCulling::Off),
    ("lod_tri", BENCH_LOD, ShadowLod::Camera, TriangleCulling::On),
];

/// Color triangles, customs per level, triangles per shadow view, and
/// color triangles the triangle culling dropped, of a frame.
type Triangles = (usize, [usize; MAX_LOD_LEVELS], usize, usize);

/// GPU objects and scene state of the custom A/B.
struct CustomBench {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    /// The (empty) shared batch's mesh.
    batch: Mesh,
    entries: Vec<CustomMeshEntry>,
    view_proj: glam::Mat4,
    stamps: Option<Stamps>,
    /// Triangles of the latest frame.
    triangles: Triangles,
}

/// One rigid entry per grid instance, all sharing the converted sphere.
fn custom_entries() -> Vec<CustomMeshEntry> {
    let (sectors, stacks) = CUSTOM_TESSELLATION;
    let (positions, indices) = sphere_soup(1.0, sectors, stacks);
    let (vertices, indices) = custom_vertices(&positions, &indices).expect("valid sphere soup");
    let (vertices, indices): (Arc<[_]>, Arc<[u32]>) = (vertices.into(), indices.into());
    grid(CUSTOM_COUNT, 1.0)
        .into_iter()
        .enumerate()
        .map(|(index, instance)| CustomMeshEntry {
            entity: Entity::new(index as u32),
            vertices: Arc::clone(&vertices),
            indices: Arc::clone(&indices),
            instance,
            motion_valid: MotionValidity::Valid,
            skinning: SkinningMode::Cpu,
            joint_palette: None,
            ik: None,
            pose: MeshPose::Skinned,
            morph_targets: Vec::new().into(),
            morph_stage: None,
            lod: CustomLod::Generate,
        })
        .collect()
}

/// Color triangles of `staged`, its count per level, and the triangles of
/// its draws `customs` in one shadow view under `shadow`.
fn frame_triangles(
    staged: &[StagedCustomMesh],
    customs: &[CustomGbufferDraw<'_>],
    shadow: ShadowLod,
) -> Triangles {
    let mut levels = [0; MAX_LOD_LEVELS];
    for entry in staged {
        levels[usize::from(entry.lod)] += 1;
    }
    let triangles = staged
        .iter()
        .map(|entry| entry.color_level().triangles() as usize)
        .sum();
    let shadow = customs
        .iter()
        .map(|custom| custom.shadow_level(shadow).triangles() as usize)
        .sum();
    (triangles, levels, shadow, 0)
}

impl CustomBench {
    fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let (renderer, view_proj) = lit_renderer(&device, &queue, CUSTOM_FAR, false);
        renderer.set_frame_culling(FrameCulling::Off);
        let entries = custom_entries();
        let instances: Vec<_> = entries.iter().map(|entry| entry.instance).collect();
        renderer.upload_instances(&device, &queue, &instances);
        Self {
            batch: create_sphere(&device, 1.0, 8, 6),
            stamps: Stamps::new(&device, &queue),
            entries,
            device,
            queue,
            renderer,
            view_proj,
            triangles: (0, [0; MAX_LOD_LEVELS], 0, 0),
        }
    }

    /// One frame: staging and selection (`upload`), both encodes (`cpu`
    /// with the staging), then the timed submissions.
    fn frame(&mut self) -> Sample {
        let (device, queue, renderer) = (&self.device, &self.queue, &self.renderer);
        let stamps = self.stamps.as_ref();
        let clock = Instant::now();
        let mut staged = renderer.stage_custom_meshes(device, queue, &self.entries);
        renderer.select_custom_lods(&self.view_proj, &mut staged);
        let upload = clock.elapsed();
        renderer.set_camera(queue, &self.view_proj.to_cols_array_2d(), EYE);
        let customs = custom_draw_items(&staged, 0);
        let mut gbuffer = device.create_command_encoder(&Default::default());
        let targets = renderer.profile_gbuffer_targets();
        timed_passes(stamps, &mut gbuffer, 0, |encoder| {
            renderer.render_custom_prepasses(device, encoder, &customs);
            renderer.render_gbuffer_with_custom(
                device,
                encoder,
                &targets,
                &self.batch,
                0,
                &customs,
            );
        });
        let mut shadows = device.create_command_encoder(&Default::default());
        timed_passes(stamps, &mut shadows, 1, |encoder| {
            renderer.render_shadows_with_custom(device, encoder, &self.batch, 0, &customs);
        });
        let cpu = clock.elapsed();
        if let Some(stamps) = stamps {
            stamps.resolve(&mut shadows);
        }
        let gbuffer = submit_and_wait(device, queue, gbuffer);
        let shadows = submit_and_wait(device, queue, shadows);
        let gpu = stamps.map_or([None; 2], |stamps| stamps.read(device, queue));
        self.triangles = frame_triangles(&staged, &customs, renderer.shadow_lod());
        Sample {
            cpu,
            upload,
            writes: Writes { calls: 0, bytes: 0 },
            gbuffer,
            shadows,
            gpu,
        }
    }

    /// A block of [`BLOCK_FRAMES`] frames under `arm`, the warm-up (the
    /// levels generated again after an `off` block) left out.
    fn block(&mut self, (_, selection, shadow, culling): CustomArm, series: &mut Series) {
        self.renderer.set_lod_selection(selection);
        self.renderer.set_shadow_lod(shadow);
        self.renderer.set_triangle_culling(culling);
        for index in 0..BLOCK_FRAMES {
            let sample = self.frame();
            if index >= WARM_FRAMES {
                series.samples.push(sample);
            }
        }
        self.triangles.3 = self.dropped();
    }

    /// Color triangles the last frame's culling replaced by degenerate
    /// ones (`0` without culling).
    fn dropped(&self) -> usize {
        let Some(snapshot) = self
            .renderer
            .triangle_cull_snapshot(&self.device, &self.queue)
        else {
            return 0;
        };
        snapshot
            .draws
            .iter()
            .flatten()
            .map(|(first, range)| {
                snapshot.indices[*first as usize..][..range.len()]
                    .chunks_exact(3)
                    .filter(|triangle| triangle[0] == triangle[1] && triangle[1] == triangle[2])
                    .count()
            })
            .sum()
    }
}

/// Runs every arm of the `custom` scene and prints their lines.
pub(super) fn run_custom(device: wgpu::Device, queue: wgpu::Queue) {
    let mut bench = CustomBench::new(device, queue);
    let mut series: [Series; CUSTOM_ARMS.len()] = std::array::from_fn(|_| Series::default());
    let mut last = [(0, [0; MAX_LOD_LEVELS], 0, 0); CUSTOM_ARMS.len()];
    for round in 0..ROUNDS {
        for slot in 0..CUSTOM_ARMS.len() {
            // Alternate the order per round: neither end always runs first.
            let index = match round.is_multiple_of(2) {
                true => slot,
                false => CUSTOM_ARMS.len() - 1 - slot,
            };
            bench.block(CUSTOM_ARMS[index], &mut series[index]);
            last[index] = bench.triangles;
        }
    }
    assert_triangles(last);
    for (&(name, ..), series) in CUSTOM_ARMS.iter().zip(&series) {
        assert!(series.occlusion.is_none());
        println!("{}", report("custom", name, series));
    }
    for (&(name, ..), (triangles, levels, shadow, dropped)) in CUSTOM_ARMS.iter().zip(last) {
        println!(
            "frame ab custom {name} triangles: camera {triangles} levels {levels:?} \
             shadow per view {shadow} culled {dropped}"
        );
    }
}

/// Panics unless `off` draws every custom at level 0 everywhere,
/// `lod_full` coarsens only the color draws, `lod` the shadow draws with
/// them (#373), and the culled arms draw the same levels and drop color
/// triangles (#235).
fn assert_triangles([off, off_tri, full, lod, lod_tri]: [Triangles; CUSTOM_ARMS.len()]) {
    assert!(
        off_tri.0 == off.0 && off_tri.3 > 0 && off.3 == 0,
        "off_tri culls the level-0 draws: {off_tri:?} {off:?}"
    );
    assert!(
        lod_tri.0 == lod.0 && lod.3 == 0,
        "lod_tri draws the lod levels: {lod_tri:?} {lod:?}"
    );
    assert!(
        off.1[0] == CUSTOM_COUNT && off.2 == off.0,
        "off draws every custom at level 0: {off:?}"
    );
    assert!(
        lod.0 < off.0 && lod.1[0] < CUSTOM_COUNT,
        "lod coarsens: {lod:?}"
    );
    assert!(
        full.0 == lod.0 && full.2 == off.2,
        "lod_full keeps level 0 shadows: {full:?}"
    );
    assert_eq!(lod.2, lod.0, "lod shadows draw the color levels");
}
