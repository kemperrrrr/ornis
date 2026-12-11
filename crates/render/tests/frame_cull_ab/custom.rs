//! The `custom` scene of the frame A/B (#126, step 3): [`CUSTOM_COUNT`]
//! rigid custom spheres (one shared `sphere_soup` of
//! [`CUSTOM_TESSELLATION`], converted like an inline `MeshDesc::Custom`)
//! on the scene grid, through the production path of custom geometry:
//! `stage_custom_meshes`, `select_custom_lods`, `custom_draw_items`, and
//! the g-buffer and shadow passes with those draws. Custom meshes never
//! join the culled batch, so every one of them is drawn every frame and
//! frame culling stays `Off`.
//!
//! Two arms interleave in blocks: `off` ([`LodSelection::OFF`], every
//! custom at its source mesh) and `lod` ([`BENCH_LOD`], levels generated
//! once per mesh contents and picked per entity). Their `frame ab custom`
//! lines carry the staging and selection as `upload` inside `cpu`; the
//! `triangles` lines give the color triangles of a block's last frame
//! and its custom count per level. The shadow views draw level 0 in both
//! arms (#373).

use std::sync::Arc;
use std::time::Instant;

use ornis_animation::SkinningMode;
use ornis_core::Entity;
use ornis_render::antialias::MotionValidity;
use ornis_render::extraction::{CustomLod, CustomMeshEntry, MeshPose};
use ornis_render::mesh_upload::custom_vertices;
use ornis_render::{
    FrameCulling, LodSelection, MAX_LOD_LEVELS, Mesh, Renderer3D, StagedCustomMesh, create_sphere,
    custom_draw_items, sphere_soup,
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
/// The arms: name and selection.
const CUSTOM_ARMS: [(&str, LodSelection); 2] = [("off", LodSelection::OFF), ("lod", BENCH_LOD)];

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
    /// Color triangles and customs per level of the latest frame.
    triangles: usize,
    levels: [usize; MAX_LOD_LEVELS],
}

/// One rigid entry per grid instance, all sharing the converted sphere.
fn custom_entries() -> Vec<CustomMeshEntry> {
    let (sectors, stacks) = CUSTOM_TESSELLATION;
    let (positions, indices) = sphere_soup(1.0, sectors, stacks);
    let (vertices, indices) = custom_vertices(&positions, &indices).expect("valid sphere soup");
    let (vertices, indices): (Arc<[_]>, Arc<[u32]>) = (vertices.into(), indices.into());
    grid(CUSTOM_COUNT)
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
            pose: MeshPose::Skinned,
            morph_targets: Vec::new().into(),
            morph_stage: None,
            lod: CustomLod::Generate,
        })
        .collect()
}

/// Color triangles of `staged` and its count per level.
fn color_triangles(staged: &[StagedCustomMesh]) -> (usize, [usize; MAX_LOD_LEVELS]) {
    let mut levels = [0; MAX_LOD_LEVELS];
    for entry in staged {
        levels[usize::from(entry.lod)] += 1;
    }
    let triangles = staged
        .iter()
        .map(|entry| entry.color_level().triangles() as usize)
        .sum();
    (triangles, levels)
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
            triangles: 0,
            levels: [0; MAX_LOD_LEVELS],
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
        let gpu = stamps.and_then(|stamps| stamps.read(device, queue));
        (self.triangles, self.levels) = color_triangles(&staged);
        Sample {
            cpu,
            upload,
            writes: Writes { calls: 0, bytes: 0 },
            gbuffer,
            shadows,
            gpu,
        }
    }

    /// A block of [`BLOCK_FRAMES`] frames under `selection`, the warm-up
    /// (the levels generated again after an `off` block) left out.
    fn block(&mut self, selection: LodSelection, series: &mut Series) {
        self.renderer.set_lod_selection(selection);
        for index in 0..BLOCK_FRAMES {
            let sample = self.frame();
            if index >= WARM_FRAMES {
                series.samples.push(sample);
            }
        }
    }
}

/// Runs both arms of the `custom` scene and prints their lines.
pub(super) fn run_custom(device: wgpu::Device, queue: wgpu::Queue) {
    let mut bench = CustomBench::new(device, queue);
    let mut series: [Series; CUSTOM_ARMS.len()] = std::array::from_fn(|_| Series::default());
    let mut last = [(0, [0; MAX_LOD_LEVELS]); CUSTOM_ARMS.len()];
    for round in 0..ROUNDS {
        for slot in 0..CUSTOM_ARMS.len() {
            // Alternate the order per round: neither arm always runs first.
            let index = match round.is_multiple_of(2) {
                true => slot,
                false => CUSTOM_ARMS.len() - 1 - slot,
            };
            bench.block(CUSTOM_ARMS[index].1, &mut series[index]);
            last[index] = (bench.triangles, bench.levels);
        }
    }
    let [(off, off_levels), (lod, lod_levels)] = last;
    assert_eq!(
        off_levels[0], CUSTOM_COUNT,
        "off draws every custom at level 0"
    );
    assert!(
        lod < off && lod_levels[0] < CUSTOM_COUNT,
        "lod coarsens: {lod_levels:?}"
    );
    for (&(name, _), series) in CUSTOM_ARMS.iter().zip(&series) {
        assert!(series.occlusion.is_none());
        println!("{}", report("custom", name, series));
    }
    for (&(name, _), (triangles, levels)) in CUSTOM_ARMS.iter().zip(last) {
        println!("frame ab custom {name} triangles: camera {triangles} levels {levels:?}");
    }
}
