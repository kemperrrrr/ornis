//! Tests of the custom-mesh LOD (#126, step 3): the level choice against
//! the shared view's, the level cache's generation and sharing, authored
//! levels, and the staged levels of the production staging path.

use super::*;
use crate::antialias::MotionValidity;
use crate::extraction::MeshPose;
use crate::lod::LodSelection;
use crate::mesh_upload::custom_vertices;
use crate::renderer::{MaterialIdx, custom_draw_items};
use glam::{Mat4, Quat, Vec3};
use ornis_animation::SkinningMode;
use ornis_assets::mesh_lod::{AuthoredLod, AuthoredLods};

/// Boundaries of the test selection: with the 60° projection scale `√3`
/// they sit at eye distances of about 17.3, 43.3, and 115.5 radii.
const SELECTION: LodSelection = LodSelection {
    screen_sizes: [0.1, 0.04, 0.015],
    hysteresis: 0.1,
};
/// Eye of the test camera, which looks down `-z`.
const EYE: Vec3 = Vec3::new(0.0, 1.0, 0.0);
/// Sectors and stacks of the test sphere.
const TESSELLATION: (u32, u32) = (32, 24);

/// The unit test sphere of `tessellation`, as a custom soup.
fn soup(tessellation: (u32, u32)) -> (Vec<[f32; 3]>, Vec<u32>) {
    crate::mesh::sphere_soup(1.0, tessellation.0, tessellation.1)
}

/// The test camera: 60° vertical field of view from [`EYE`].
fn view_proj() -> Mat4 {
    let look = glam::camera::rh::view::look_at_mat4(EYE, EYE - Vec3::Z, Vec3::Y);
    let fov = std::f32::consts::FRAC_PI_3;
    glam::camera::rh::proj::directx::perspective(fov, 1.0, 0.1, 1000.0) * look
}

/// An instance scaled by `scale`, `distance` units in front of [`EYE`].
fn placed(distance: f32, scale: f32) -> InstanceData {
    let translation = EYE - Vec3::Z * distance;
    let model =
        Mat4::from_scale_rotation_translation(Vec3::splat(scale), Quat::IDENTITY, translation);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// A renderer of the test surface.
fn test_renderer(device: &wgpu::Device) -> super::super::Renderer3D {
    super::super::Renderer3D::new(
        device,
        &super::super::indirect_draw_gpu::surface_config(),
        1,
    )
}

/// Levels a test expects built inline.
fn built(lods: Option<Arc<CustomLods>>) -> Arc<CustomLods> {
    lods.unwrap_or_else(|| unreachable!("a light mesh builds inline"))
}

/// A rigid entry of `entity` holding the converted `soup` (fresh lanes).
fn rigid_entry(
    entity: u32,
    soup: &(Vec<[f32; 3]>, Vec<u32>),
    instance: InstanceData,
) -> CustomMeshEntry {
    let (vertices, indices) = custom_vertices(&soup.0, &soup.1).unwrap_or_default();
    CustomMeshEntry {
        entity: Entity::new(entity),
        vertices: vertices.into(),
        indices: indices.into(),
        instance,
        motion_valid: MotionValidity::Valid,
        skinning: SkinningMode::Cpu,
        joint_palette: None,
        ik: None,
        pose: MeshPose::Skinned,
        morph_targets: Vec::new().into(),
        morph_stage: None,
        lod: CustomLod::Generate,
    }
}

#[test]
fn custom_levels_follow_the_shared_view() {
    let view = LodView::of(SELECTION, &view_proj());
    let view = view.as_ref();
    let level =
        |distance, scale, levels| custom_level(view, levels, 1.0, &placed(distance, scale), 0);
    assert_eq!(
        [5.0, 30.0, 80.0, 200.0].map(|distance| level(distance, 1.0, 4)),
        [0, 1, 2, 3]
    );
    // The longest model axis scales the sphere: twice the radius moves
    // every boundary twice as far.
    assert_eq!(level(30.0, 2.0, 4), 0);
    assert_eq!(level(80.0, 2.0, 4), 1);
    // The mesh caps the level; a single level, no view, or an orthographic
    // camera keep level 0.
    assert_eq!(level(200.0, 1.0, 2), 1);
    assert_eq!(level(200.0, 1.0, 1), 0);
    assert_eq!(custom_level(None, 4, 1.0, &placed(200.0, 1.0), 0), 0);
    let ortho = glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 100.0);
    assert!(LodView::of(SELECTION, &ortho).is_none());
    // Same products as the shared batch, hysteresis included.
    let shared = LodView::of(SELECTION, &view_proj()).unwrap_or_else(|| unreachable!());
    for previous in 0..4u8 {
        for distance in [16.0, 18.2, 41.0, 45.0, 110.0, 120.0] {
            let instance = placed(distance, 1.5);
            let (center, scale) = instance_sphere(&instance);
            let expected = shared.level(center, scale, previous).min(3);
            assert_eq!(custom_level(view, 4, 1.0, &instance, previous), expected);
        }
    }
}

#[test]
fn levels_are_generated_once_per_contents() {
    let sphere = soup(TESSELLATION);
    let mut cache = LodCache::default();
    let first = rigid_entry(1, &sphere, placed(5.0, 1.0));
    let lods = built(cache.lods(1, &first));
    assert!(lods.levels.len() > 1, "{:?}", lods.levels);
    assert_eq!(lods.levels[0].index_count as usize, first.indices.len());
    assert_eq!(&lods.indices[..first.indices.len()], &first.indices[..]);
    assert!(
        lods.levels
            .windows(2)
            .all(|pair| pair[1].index_count < pair[0].index_count)
    );
    // A second entity with the same contents shares the generation.
    let twin = built(cache.lods(1, &rigid_entry(2, &sphere, placed(9.0, 1.0))));
    assert!(Arc::ptr_eq(&lods, &twin));
    assert_eq!(cache.generated(), 1);
    cache.end_frame(1);
    // Unchanged contents in fresh lanes: kept; an entity not staged: dropped.
    let kept = built(cache.lods(2, &rigid_entry(1, &sphere, placed(5.0, 1.0))));
    assert!(Arc::ptr_eq(&lods, &kept));
    cache.end_frame(2);
    assert!(!cache.by_entity.contains_key(&Entity::new(2)));
    // Changed contents generate again.
    let changed = built(cache.lods(3, &rigid_entry(1, &soup((24, 16)), placed(5.0, 1.0))));
    assert!(!Arc::ptr_eq(&lods, &changed));
    assert_eq!(cache.generated(), 2);
    drop((lods, twin, kept, changed));
    cache.end_frame(4);
    assert!(cache.by_entity.is_empty() && cache.by_content.is_empty());
}

/// Authored levels holding `soups`.
fn authored(soups: &[(Vec<[f32; 3]>, Vec<u32>)]) -> CustomLod {
    let levels = soups
        .iter()
        .map(|(positions, indices)| AuthoredLod {
            positions: positions.clone(),
            indices: indices.clone(),
            ..AuthoredLod::default()
        })
        .collect();
    AuthoredLods::new(levels).map_or(CustomLod::Generate, CustomLod::Authored)
}

#[test]
fn authored_levels_replace_generation_with_their_own_rows() {
    let sphere = soup(TESSELLATION);
    let coarse = [soup((16, 12)), soup((8, 6)), soup((6, 4)), soup((4, 3))];
    let mut entry = rigid_entry(1, &sphere, placed(5.0, 1.0));
    entry.lod = authored(&coarse);
    let mut cache = LodCache::default();
    let lods = built(cache.lods(1, &entry));
    // The source, then the first three authored levels with their rows.
    assert_eq!(lods.levels.len(), MAX_LOD_LEVELS);
    let rows = lods.vertices.as_deref().unwrap_or_default();
    let source_rows = entry.vertices.len();
    let bytes = bytemuck::cast_slice::<Vertex, u8>;
    assert_eq!(bytes(&rows[..source_rows]), bytes(&entry.vertices));
    assert_eq!(&lods.indices[..entry.indices.len()], &entry.indices[..]);
    let mut base = source_rows;
    for (level, (positions, indices)) in lods.levels[1..].iter().zip(&coarse) {
        let (level_rows, level_indices) = custom_vertices(positions, indices).unwrap_or_default();
        assert_eq!(level.base_vertex as usize, base);
        assert_eq!(level.indices().len(), level_indices.len());
        let staged = &lods.indices[level.first_index as usize..][..level_indices.len()];
        assert_eq!(staged, &level_indices[..]);
        assert_eq!(bytes(&rows[base..][..level_rows.len()]), bytes(&level_rows));
        base += level_rows.len();
    }
    assert_eq!(rows.len(), base);
    // The same levels share; the generated entry of the same rows does not.
    let twin = built(cache.lods(
        1,
        &CustomMeshEntry {
            entity: Entity::new(2),
            ..entry.clone()
        },
    ));
    assert!(Arc::ptr_eq(&lods, &twin));
    let generated = built(cache.lods(1, &rigid_entry(3, &sphere, placed(5.0, 1.0))));
    assert!(generated.vertices.is_none());
    assert!(!Arc::ptr_eq(&lods, &generated));
    // New authored levels on the same entity rebuild.
    entry.lod = authored(&coarse[..1]);
    assert_eq!(built(cache.lods(2, &entry)).levels.len(), 2);
    // No level converts: generated levels instead.
    let broken = (coarse[0].0.clone(), vec![0, 1, u32::MAX]);
    entry.lod = authored(&[broken]);
    let fallback = built(cache.lods(3, &entry));
    assert!(fallback.vertices.is_none() && fallback.levels.len() > 1);
}

#[test]
fn staged_rigid_customs_carry_and_select_their_levels() {
    let Some((device, queue)) = super::super::test_util::try_device() else {
        return;
    };
    let renderer = test_renderer(&device);
    let sphere = soup(TESSELLATION);
    let mut skinned = rigid_entry(3, &sphere, placed(200.0, 1.0));
    skinned.lod = CustomLod::Off;
    let entries = [
        rigid_entry(1, &sphere, placed(5.0, 1.0)),
        rigid_entry(2, &sphere, placed(200.0, 1.0)),
        skinned,
    ];
    let source = entries[0].indices.len() as u32;
    renderer.set_lod_selection(SELECTION);
    let mut staged = renderer.stage_custom_meshes(&device, &queue, &entries);
    assert_eq!(staged.len(), entries.len());
    for entry in &staged[..2] {
        assert!(entry.mesh.lods.len() > 1);
        assert_eq!(entry.mesh.num_indices, source, "shadows draw level 0");
        assert!((entry.mesh.bounding_radius - 1.0).abs() < 1e-3);
    }
    assert!(
        staged[2].mesh.lods.is_empty(),
        "skinned entries get no levels"
    );
    renderer.select_custom_lods(&view_proj(), &mut staged);
    let top = (staged[1].mesh.lods.len() - 1) as u8;
    assert_eq!(
        staged.iter().map(|entry| entry.lod).collect::<Vec<_>>(),
        [0, top, 0]
    );
    let items = custom_draw_items(&staged, 0);
    assert_eq!(
        items[1].color_level(),
        staged[1].mesh.lods[usize::from(top)]
    );
    assert_eq!(items[1].color_level(), staged[1].color_level());
    assert_eq!(items[0].color_level().indices(), 0..source);
    // Selection off: staged without levels, everything at level 0.
    renderer.set_lod_selection(LodSelection::OFF);
    let mut staged = renderer.stage_custom_meshes(&device, &queue, &entries);
    renderer.select_custom_lods(&view_proj(), &mut staged);
    assert!(
        staged
            .iter()
            .all(|entry| entry.mesh.lods.is_empty() && entry.lod == 0)
    );
    assert!(staged.iter().all(|entry| entry.mesh.num_indices == source));
    // On again: the same buffers carry the levels again.
    renderer.set_lod_selection(SELECTION);
    let mut staged = renderer.stage_custom_meshes(&device, &queue, &entries);
    renderer.select_custom_lods(&view_proj(), &mut staged);
    assert_eq!(
        staged.iter().map(|entry| entry.lod).collect::<Vec<_>>(),
        [0, top, 0]
    );
    for entry in &staged[..2] {
        assert_eq!(entry.mesh.num_indices, source);
        assert_eq!(entry.mesh.lods.len(), usize::from(top) + 1);
    }
}

/// Staging the same allocations as last frame keeps the buffers without
/// comparing a byte, leveled or not (#379); equal contents in fresh
/// allocations are compared once, kept without an upload, and then
/// recognized by their handles too.
#[test]
fn unchanged_handles_skip_the_byte_comparison() {
    let Some((device, queue)) = super::super::test_util::try_device() else {
        return;
    };
    let renderer = test_renderer(&device);
    let stats = || super::super::read_lock(&renderer.custom_mesh_cache).stats();
    let sphere = soup(TESSELLATION);
    let entries = [
        rigid_entry(1, &sphere, placed(5.0, 1.0)),
        rigid_entry(2, &sphere, placed(200.0, 1.0)),
    ];
    for selection in [SELECTION, LodSelection::OFF] {
        renderer.set_lod_selection(selection);
        // Switching selection changes the handles: compared once.
        renderer.stage_custom_meshes(&device, &queue, &entries);
        let settled = stats();
        for _ in 0..3 {
            renderer.stage_custom_meshes(&device, &queue, &entries);
        }
        assert_eq!(stats().compares, settled.compares, "{selection:?}");
        assert_eq!(stats().writes, settled.writes, "{selection:?}");
    }
    let fresh = [
        rigid_entry(1, &sphere, placed(5.0, 1.0)),
        rigid_entry(2, &sphere, placed(200.0, 1.0)),
    ];
    let before = stats();
    renderer.stage_custom_meshes(&device, &queue, &fresh);
    let after = stats();
    assert_eq!(after.compares, before.compares + 4, "rows and indices each");
    assert_eq!(after.writes, before.writes);
    assert_eq!(after.allocations, before.allocations);
    renderer.stage_custom_meshes(&device, &queue, &fresh);
    assert_eq!(stats().compares, after.compares);
}

#[test]
fn heavy_meshes_build_in_the_background_and_draw_level_zero_meanwhile() {
    let heavy = rigid_entry(1, &soup((128, 96)), placed(5.0, 1.0));
    assert!(heavy.indices.len() > build::INLINE_INDICES);
    let mut cache = LodCache::default();
    assert!(cache.lods(1, &heavy).is_none());
    assert_eq!(cache.builds.in_flight(), 1);
    // Not ready: the entity selects level 0. A light mesh still builds
    // inline in the same frame.
    let light = rigid_entry(2, &soup(TESSELLATION), placed(5.0, 1.0));
    built(cache.lods(1, &light));
    cache.end_frame(1);
    let mut frame = 1;
    let lods = loop {
        frame += 1;
        if let Some(lods) = cache.lods(frame, &heavy) {
            break lods;
        }
        cache.end_frame(frame);
        assert!(frame < 20_000, "the background build never finished");
        std::thread::sleep(std::time::Duration::from_millis(1));
    };
    assert!(lods.levels.len() > 1);
    assert_eq!(lods.levels[0].index_count as usize, heavy.indices.len());
    assert_eq!(cache.builds.in_flight(), 0);
    assert_eq!(cache.generated(), 2);
    // Kept like an inline build.
    let kept = built(cache.lods(frame + 1, &heavy));
    assert!(Arc::ptr_eq(&lods, &kept));
}
