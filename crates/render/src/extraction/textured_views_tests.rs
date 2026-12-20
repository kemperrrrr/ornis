//! End-to-end glTF seam, scene transport and extraction regression tests.

use super::*;
use ornis_assets::{GltfImporter, ImportedAsset};

fn mirrored_glb() -> Vec<u8> {
    let mut image = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut image, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[128, 128, 255, 255])
            .unwrap();
    }
    let mut bin = Vec::new();
    for value in [
        0.0_f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0,
        1.0, 1.0, 0.0,
    ] {
        bin.extend_from_slice(&value.to_le_bytes());
    }
    for index in [0_u16, 1, 2, 0, 2, 3] {
        bin.extend_from_slice(&index.to_le_bytes());
    }
    let image_len = image.len();
    bin.extend(image);
    let json = format!(
        r#"{{
        "asset":{{"version":"2.0"}},
        "buffers":[{{"byteLength":{}}}],
        "bufferViews":[
            {{"buffer":0,"byteOffset":0,"byteLength":48}},
            {{"buffer":0,"byteOffset":48,"byteLength":32}},
            {{"buffer":0,"byteOffset":80,"byteLength":12}},
            {{"buffer":0,"byteOffset":92,"byteLength":{image_len}}}
        ],
        "accessors":[
            {{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3","min":[-1,0,0],"max":[1,1,1]}},
            {{"bufferView":1,"componentType":5126,"count":4,"type":"VEC2"}},
            {{"bufferView":2,"componentType":5123,"count":6,"type":"SCALAR"}}
        ],
        "images":[{{"bufferView":3,"mimeType":"image/png"}}],
        "textures":[{{"source":0}}],
        "materials":[{{"normalTexture":{{"index":0}}}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},"indices":2,"material":0}}]}}],
        "nodes":[{{"mesh":0}}],"scenes":[{{"nodes":[0]}}],"scene":0
    }}"#,
        bin.len()
    );
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let mut json = json.into_bytes();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut glb = Vec::new();
    for word in [
        0x4654_6c67_u32,
        2,
        (12 + 8 + json.len() + 8 + bin.len()) as u32,
        json.len() as u32,
        0x4e4f_534a,
    ] {
        glb.extend_from_slice(&word.to_le_bytes());
    }
    glb.extend_from_slice(&json);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x004e_4942_u32.to_le_bytes());
    glb.extend_from_slice(&bin);
    glb
}

#[test]
fn mirrored_gltf_scene_ecs_textured_and_disabled_paths() {
    let ImportedAsset::Model(model) = GltfImporter.import_slice(&mirrored_glb()).unwrap() else {
        panic!("expected glTF model");
    };
    let scene = ornis_assets::scene_from_model(&model);
    let scene = Scene::from_ron(&scene.to_ron().unwrap()).unwrap();
    let desc = &scene.entities[0];
    let (positions, indices) = desc.mesh.as_custom().unwrap();
    let baseline = crate::mesh_upload::custom_vertices(positions, indices).unwrap();
    let inv = 1.0 / 5.0_f32.sqrt();
    assert!((baseline.0[0].normal[0] - inv).abs() < 1e-6);
    assert!((baseline.0[0].normal[2] - 2.0 * inv).abs() < 1e-6);

    let mut engine = Engine::new();
    let entity = insert_scene_entities(&mut engine, &scene)[0];
    let store = engine.world().store().unwrap();
    let disabled = extract_render_data(store);
    let original = &disabled.custom_meshes[0];
    assert_eq!(original.indices.as_ref(), baseline.1.as_slice());
    for (a, b) in original.vertices.iter().zip(&baseline.0) {
        assert_eq!(
            (a.position, a.normal, a.uv, a.tangent, a.handedness),
            (b.position, b.normal, b.uv, b.tangent, b.handedness)
        );
    }
    let textured = extract_textured_with_changes(store).0;
    let split = &textured.custom_meshes[0];
    assert_eq!(split.vertices.len(), 6);
    assert_eq!(split.indices.as_ref(), [0, 1, 2, 4, 5, 3]);
    assert_eq!(split.vertices[4].position, original.vertices[0].position);
    assert_eq!(split.vertices[4].normal, original.vertices[0].normal);
    assert_ne!(split.vertices[4].handedness, split.vertices[0].handedness);

    // The requested normal mode still wins when the textured view supplies
    // the topology: Flat replaces the view's resolved smooth normals.
    let mut flat = desc.mesh_attributes.clone().unwrap();
    flat.normal_mode = ornis_assets::scene::NormalMode::Flat;
    let store = engine.world_mut().store_mut().unwrap();
    store.insert(entity, flat);
    let (textured, _, _) = extract_textured_with_changes(store);
    assert_eq!(textured.custom_meshes[0].vertices.len(), 6);
    assert_eq!(
        textured.custom_meshes[0].vertices[0].normal,
        [0.0, 0.0, 1.0],
        "flat face normal replaces the view's resolved normal"
    );

    let mut corrupt = desc.mesh_attributes.clone().unwrap();
    let ornis_assets::mesh_views::TexturedView::Ready(view) =
        &mut corrupt.mesh_views.as_mut().unwrap().textured
    else {
        panic!("view")
    };
    view.indices[0] = 999;
    let store = engine.world_mut().store_mut().unwrap();
    store.insert(entity, corrupt);
    let (textured, _, stats) = extract_textured_with_changes(store);
    assert_eq!(
        textured.custom_meshes[0].indices.as_ref(),
        baseline.1.as_slice()
    );
    assert_eq!(stats.textured_fallbacks, 1);
    assert_eq!(stats.fallback_reasons.stale_view, 1);
    assert_eq!(
        extract_render_data(store).custom_meshes[0].indices.as_ref(),
        baseline.1.as_slice()
    );
    store.insert(entity, desc.mesh_attributes.clone().unwrap());
    let mut edited = desc.mesh.clone();
    if let MeshDesc::Custom { positions, .. } = &mut edited {
        positions[0][0] = 0.25;
    }
    store.insert(entity, edited);
    let (textured, _, stats) = extract_textured_with_changes(store);
    assert_eq!(
        textured.custom_meshes[0].indices.as_ref(),
        baseline.1.as_slice()
    );
    assert_eq!(textured.custom_meshes[0].vertices[0].position[0], 0.25);
    assert_eq!(stats.textured_fallbacks, 1);
    assert_eq!(stats.fallback_reasons.stale_view, 1);
    assert_eq!(
        extract_render_data(store).custom_meshes[0].indices.as_ref(),
        baseline.1.as_slice()
    );
}

#[test]
fn textured_morph_lanes_follow_the_selected_topology() {
    let ImportedAsset::Model(model) = GltfImporter.import_slice(&mirrored_glb()).unwrap() else {
        panic!("expected glTF model");
    };
    let positions = vec![
        [1.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
    ];
    let target = ornis_animation::MorphTarget {
        positions: positions.clone(),
        normals: None,
        tangents: None,
        name: None,
    };
    // Populate both serialized views as an importer would for a morph target.
    let original = ornis_assets::mesh_views::ImportedMorphTarget {
        positions,
        normals: None,
        tangents: None,
    };
    let scene = ornis_assets::scene_from_model(&model);
    let mut scene = scene;
    let views = scene.entities[0]
        .mesh_attributes
        .as_mut()
        .unwrap()
        .mesh_views
        .as_mut()
        .unwrap();
    views.original.morph_targets.push(original.clone());
    let ornis_assets::mesh_views::TexturedView::Ready(view) = &mut views.textured else {
        panic!("view")
    };
    let mut split = original;
    split.positions.extend_from_within(0..1);
    split.positions.extend_from_within(2..3);
    view.morph_targets.push(split);
    let mut engine = Engine::new();
    let entity = insert_scene_entities(&mut engine, &scene)[0];
    let store = engine.world_mut().store_mut().unwrap();
    store.insert_cold(
        entity,
        ornis_animation::MorphTargets::new(vec![target.clone()]),
    );
    store.insert(entity, ornis_animation::MorphWeights::new(vec![1.0]));
    let textured = extract_textured_with_changes(store).0;
    let entry = &textured.custom_meshes[0];
    assert_eq!(entry.morph_targets[0].positions.len(), 6);
    assert_eq!(entry.morph_targets[0].positions[4], target.positions[0]);
    assert_eq!(entry.morph_targets[0].positions[5], target.positions[2]);
    assert!(entry.morph_stage.is_some());
    assert_eq!(
        extract_render_data(store).custom_meshes[0].morph_targets[0]
            .positions
            .len(),
        4
    );
    let mut edited = target;
    edited.positions[0][0] = 9.0;
    store.insert_cold(entity, ornis_animation::MorphTargets::new(vec![edited]));
    let (textured, _, stats) = extract_textured_with_changes(store);
    assert_eq!(
        textured.custom_meshes[0].morph_targets[0].positions.len(),
        4
    );
    assert_eq!(
        textured.custom_meshes[0].morph_targets[0].positions[0][0],
        9.0
    );
    assert_eq!(stats.textured_fallbacks, 1);
    assert_eq!(stats.fallback_reasons.morph_mismatch, 1);
}

#[test]
fn skinned_extraction_keeps_the_original_topology() {
    let ImportedAsset::Model(model) = GltfImporter.import_slice(&mirrored_glb()).unwrap() else {
        panic!("expected glTF model");
    };
    let scene = ornis_assets::scene_from_model(&model);
    let source = &model.primitives[0].mesh;
    let mut engine = Engine::new();
    let entity = insert_scene_entities(&mut engine, &scene)[0];
    let store = engine.world_mut().store_mut().unwrap();
    let root = store.create_entity();
    store.insert(
        entity,
        SkinnedMesh::new(
            root,
            vec![[0; 4]; source.positions.len()],
            vec![[1.0, 0.0, 0.0, 0.0]; source.positions.len()],
            source.positions.clone(),
            source.resolved_normals(),
            source.resolved_uvs(),
            source.indices.clone(),
        ),
    );
    assert_eq!(
        extract_render_data(store).custom_meshes[0].indices.as_ref(),
        source.indices.as_slice()
    );
    let (textured, stats) = extract_with_stats(store, true, None);
    assert_eq!(
        textured.custom_meshes[0].indices.as_ref(),
        source.indices.as_slice()
    );
    assert_eq!(stats.skipped_bad_skin, 0);
}
