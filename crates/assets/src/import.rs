//! glTF [`Model`](ornis_gltf::Model) → editor [`Scene`](crate::scene::Scene)
//! flattening.
//!
//! [`scene_from_model`] is the flat view the editor instantiates: every
//! imported primitive becomes one entity at the node's world TRS. The
//! [`Model`](ornis_gltf::Model) itself keeps the node tree. Cameras, lights
//! and ambient come from host defaults — a glTF file carries no editor
//! lighting rig. Images and map factors remain alongside the scalar fallback;
//! the frame renderer still uses the scalar material.

use ornis_gltf::{Model, ModelPrimitive};

use crate::mesh_lod::{AuthoredLod, AuthoredLods};
use crate::scene::{
    CameraDesc, CameraProjection, EntityDesc, MaterialDesc, MeshDesc, Scene, TransformDesc,
};

/// Indices per triangle (flat soup alignment).
const TRIANGLE_VERTS: usize = 3;
/// Default ambient for glTF imports (matches the editor scene default).
const DEFAULT_AMBIENT_RGB: [f32; 3] = [0.10, 0.10, 0.15];
/// Default camera eye height (m).
const DEFAULT_CAMERA_EYE_Y: f32 = 2.5;
/// Default camera eye distance along +Z (m).
const DEFAULT_CAMERA_EYE_Z: f32 = 9.0;
/// Default vertical FOV (degrees).
const DEFAULT_CAMERA_FOV_DEG: f32 = 60.0;
/// Default near clip (m).
const DEFAULT_CAMERA_NEAR: f32 = 0.1;
/// Default far clip (m).
const DEFAULT_CAMERA_FAR: f32 = 100.0;

/// Default viewing camera for imported scenes (matches the editor default).
fn default_camera() -> CameraDesc {
    CameraDesc {
        position: glam::Vec3::new(0.0, DEFAULT_CAMERA_EYE_Y, DEFAULT_CAMERA_EYE_Z),
        target: glam::Vec3::ZERO,
        up: ornis_core::units::UnitVec3::Y,
        fov: ornis_core::units::Degrees::new(DEFAULT_CAMERA_FOV_DEG),
        near: ornis_core::units::Meters::new(DEFAULT_CAMERA_NEAR),
        far: ornis_core::units::Meters::new(DEFAULT_CAMERA_FAR),
        projection: CameraProjection::Perspective,
        ..CameraDesc::default()
    }
}

/// Flattens a glTF [`Model`] into an editor [`Scene`].
///
/// Every mesh primitive becomes one entity whose transform is
/// [`Model::world_transform`](ornis_gltf::Model::world_transform) of its
/// node (the old baked world TRS). The entity name is the node name, or
/// `mesh_{node}_{ordinal}` when the node is unnamed. Scalar metalness is
/// the glTF factor: a clamped `1` keeps [`MaterialDesc::Metal`], every
/// other value is [`MaterialDesc::Dielectric`] carrying that number.
/// The result feeds the same replace path as `.ron` scenes.
pub fn scene_from_model(model: &Model) -> Scene {
    Scene {
        name: model.name.clone(),
        entities: model
            .primitives
            .iter()
            .enumerate()
            .map(|(index, primitive)| entity_from_primitive(model, index, primitive))
            .collect(),
        lights: Vec::new(),
        camera: default_camera(),
        ambient: DEFAULT_AMBIENT_RGB,
        format: crate::scene::SCENE_FORMAT_LEGACY,
        resources: Vec::new(),
    }
}

/// Flattens a model while retaining both mesh topologies and all vertex lanes.
///
/// The envelope also provides a parallel, index-addressed view of the mesh
/// data now carried by the scene's mesh attributes.
// qual:test_helper — the scene envelope is exercised by the import tests; production reads mesh attributes
pub fn scene_with_mesh_views_from_model(model: &Model) -> crate::mesh_views::SceneWithMeshViews {
    crate::mesh_views::SceneWithMeshViews {
        scene: scene_from_model(model),
        mesh_views: model.primitives.iter().map(|p| (&p.mesh).into()).collect(),
    }
}

fn entity_from_primitive(model: &Model, index: usize, primitive: &ModelPrimitive) -> EntityDesc {
    let (positions, indices) = primitive.mesh.clone().into_custom();
    let _typed: Vec<ornis_gltf::Triangle> = indices
        .chunks_exact(TRIANGLE_VERTS)
        .map(|corner| ornis_gltf::Triangle::from_raw([corner[0], corner[1], corner[2]]))
        .collect();
    let world = model.world_transform(primitive.node);
    EntityDesc {
        name: primitive_name(model, index, primitive),
        transform: TransformDesc::from_arrays(
            world.translation.to_array(),
            world.rotation.get().to_array(),
            world.scale.to_array(),
        ),
        mesh: MeshDesc::Custom { positions, indices },
        material: material_from_gltf(&primitive.material),
        mesh_attributes: Some(crate::scene::MeshAttributes {
            normal_mode: if primitive.mesh.normals.is_some() {
                crate::scene::NormalMode::Imported
            } else {
                // No NORMAL: glTF means "generate". Recorded explicitly so
                // authored TANGENT (if any) is not paired with regenerated
                // normals; the upload falls back to the same smooth rule.
                crate::scene::NormalMode::Smooth
            },
            normals: primitive.mesh.normals.clone(),
            uvs: primitive.mesh.uvs.clone(),
            tangents: primitive.mesh.tangents.clone(),
            mesh_views: Some((&primitive.mesh).into()),
            lods: authored_lods(&primitive.lods),
        }),
        material_images: {
            let images = crate::material_images::MaterialImages::from(&primitive.material);
            (images != Default::default()).then_some(images)
        },
        ..EntityDesc::default()
    }
}

/// The `MSFT_lod` levels of a primitive as authored levels (`None`
/// without any; at most [`AuthoredLods::MAX_LEVELS`]).
fn authored_lods(levels: &[ornis_gltf::LoadedLod]) -> Option<AuthoredLods> {
    AuthoredLods::new(levels.iter().map(authored_lod).collect())
}

/// One imported level as an authored level: the same lanes, cloned once.
fn authored_lod(level: &ornis_gltf::LoadedLod) -> AuthoredLod {
    let ornis_gltf::LoadedLod {
        positions,
        indices,
        normals,
        uvs,
        tangents,
    } = level.clone();
    AuthoredLod {
        positions,
        indices,
        normals,
        uvs,
        tangents,
    }
}

/// Node name, else `mesh_{node}_{ordinal}` among that node's primitives.
fn primitive_name(model: &Model, index: usize, primitive: &ModelPrimitive) -> String {
    if let Some(name) = model
        .nodes
        .get(primitive.node.index())
        .and_then(|node| node.name.clone())
    {
        return name;
    }
    let ordinal = model.primitives[..index]
        .iter()
        .filter(|other| other.node == primitive.node)
        .count();
    format!("mesh_{}_{ordinal}", primitive.node.0)
}

fn material_from_gltf(material: &ornis_gltf::LoadedMaterial) -> MaterialDesc {
    // glTF roughness is already in [0, 1]; the clamp keeps malformed
    // payloads loadable (same leniency as the `serde` impl). Metalness
    // uses the same clamp (`Metallic::new`: NaN → 0, outside [0, 1] folds
    // in). A full metal keeps the authored `Metal` preset — that is the
    // old edge and glTF's default factor of 1. Every other factor,
    // including values the old `>= 0.5` switch called metal, stays on
    // `Dielectric` and keeps the number.
    let roughness = ornis_core::units::Clamped01::new(material.roughness);
    let metallic = ornis_core::Metallic::new(material.metallic);
    if metallic.get() == 1.0 {
        MaterialDesc::Metal {
            base_color: material.base_color,
            roughness,
            emission: material.emission,
            metallic,
        }
    } else {
        MaterialDesc::Dielectric {
            base_color: material.base_color,
            roughness,
            emission: material.emission,
            metallic,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ornis_core::Transform;
    use ornis_gltf::{ImportStats, LoadedMaterial, LoadedMesh, ModelNode, ModelPrimitive, NodeIdx};

    fn mesh() -> LoadedMesh {
        LoadedMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            indices: vec![0, 1, 2],
            normals: None,
            uvs: None,
            joints: None,
            weights: None,
            morph_targets: vec![],
            morph_weights: vec![],
            target_names: vec![],
            tangents: None,
            textured_view: Default::default(),
        }
    }

    fn material() -> LoadedMaterial {
        LoadedMaterial {
            base_color: [0.9, 0.8, 0.2],
            metallic: 1.0,
            roughness: 0.2,
            emission: [0.0, 0.0, 0.0],
            normal_scale: 1.0,
            occlusion_strength: 1.0,
            textures: Default::default(),
        }
    }

    #[test]
    fn wiring_maps_geometry_and_scalar_materials() {
        let model = Model {
            name: "wired".into(),
            nodes: vec![ModelNode {
                name: Some("part".into()),
                parent: None,
                local: Transform {
                    translation: glam::Vec3::new(1.0, 2.0, 3.0),
                    rotation: ornis_core::UnitQuat::IDENTITY,
                    scale: glam::Vec3::splat(2.0),
                },
                primitives: vec![0],
                skin: None,
            }],
            roots: vec![NodeIdx(0)],
            primitives: vec![ModelPrimitive {
                node: NodeIdx(0),
                mesh: mesh(),
                material: material(),
                lods: Vec::new(),
            }],
            skins: Vec::new(),
            skel_clips: Vec::new(),
            anim_clips: Vec::new(),
            stats: ImportStats::default(),
        };
        let scene = scene_from_model(&model);
        assert_eq!(scene.name, "wired");
        assert_eq!(scene.entities.len(), 1);
        let entity = &scene.entities[0];
        assert_eq!(entity.name, "part");
        assert_eq!(entity.transform.translation.to_array(), [1.0, 2.0, 3.0]);
        assert_eq!(entity.transform.scale.to_array(), [2.0, 2.0, 2.0]);
        assert!(matches!(entity.mesh, MeshDesc::Custom { .. }));
        assert!(matches!(entity.material, MaterialDesc::Metal { .. }));
        assert_eq!(entity.material.metallic_units().get(), 1.0);
        assert!(scene.lights.is_empty());
    }

    #[test]
    fn msft_lod_levels_become_authored_mesh_lods() {
        let coarse = ornis_gltf::LoadedLod {
            positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            indices: vec![0, 1, 2],
            normals: None,
            uvs: Some(vec![[0.0, 0.0]; 3]),
            tangents: None,
        };
        let primitive = ModelPrimitive {
            node: NodeIdx(0),
            mesh: mesh(),
            material: material(),
            lods: vec![coarse.clone()],
        };
        let model = Model {
            name: "lod".into(),
            nodes: vec![ModelNode {
                name: None,
                parent: None,
                local: Transform::IDENTITY,
                primitives: vec![0],
                skin: None,
            }],
            roots: vec![NodeIdx(0)],
            primitives: vec![primitive],
            skins: Vec::new(),
            skel_clips: Vec::new(),
            anim_clips: Vec::new(),
            stats: ImportStats::default(),
        };
        let scene = scene_from_model(&model);
        let attributes = scene.entities[0].mesh_attributes.as_ref().unwrap();
        let lods = attributes.lods.as_ref().unwrap();
        assert_eq!(lods.levels().len(), 1);
        assert_eq!(lods.levels()[0].positions, coarse.positions);
        assert_eq!(lods.levels()[0].indices, coarse.indices);
        assert_eq!(lods.levels()[0].uvs, coarse.uvs);
        let text = ron::to_string(&scene.entities[0]).unwrap();
        let back: EntityDesc = ron::from_str(&text).unwrap();
        assert_eq!(back.mesh_attributes.unwrap().lods.as_ref(), Some(lods));
        let plain = authored_lods(&[]);
        assert!(plain.is_none());
    }

    #[test]
    fn old_entity_serialization_without_attributes_still_round_trips() {
        let entity = entity_from_primitive(
            &Model {
                name: "test".into(),
                nodes: vec![ModelNode {
                    name: None,
                    parent: None,
                    local: Transform::IDENTITY,
                    primitives: vec![0],
                    skin: None,
                }],
                roots: vec![NodeIdx(0)],
                primitives: vec![ModelPrimitive {
                    node: NodeIdx(0),
                    mesh: mesh(),
                    material: material(),
                    lods: Vec::new(),
                }],
                skins: vec![],
                skel_clips: vec![],
                anim_clips: vec![],
                stats: ImportStats::default(),
            },
            0,
            &ModelPrimitive {
                node: NodeIdx(0),
                mesh: mesh(),
                material: material(),
                lods: Vec::new(),
            },
        );
        let mut old = entity;
        old.mesh_attributes = None;
        old.material_images = None;
        let ron = ron::to_string(&old).unwrap();
        assert!(!ron.contains("mesh_attributes"));
        assert!(!ron.contains("material_images"));
        let decoded: EntityDesc = ron::from_str(&ron).unwrap();
        assert!(decoded.mesh_attributes.is_none());
        assert!(decoded.material_images.is_none());
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("mesh_attributes"));
        assert!(!json.contains("material_images"));
        let decoded: EntityDesc = serde_json::from_str(&json).unwrap();
        assert!(decoded.mesh_attributes.is_none());
        assert!(decoded.material_images.is_none());
    }

    #[test]
    fn mesh_views_survive_ron_and_json_with_all_vertex_lanes() {
        let mut original = mesh();
        original.joints = Some(vec![[1, 2, 3, 4]; 3]);
        original.weights = Some(vec![[0.4, 0.3, 0.2, 0.1]; 3]);
        original.morph_targets = vec![ornis_gltf::LoadedMorphTarget {
            positions: vec![[1.0, 0.0, 0.0]; 3],
            normals: Some(vec![[0.0, 1.0, 0.0]; 3]),
            tangents: Some(vec![[0.0, 0.0, 1.0]; 3]),
        }];
        original.morph_weights = vec![0.5];
        original.target_names = vec!["shape".into()];
        let mut view = original.clone();
        view.positions.push(view.positions[0]);
        view.indices[0] = 3;
        view.joints.as_mut().unwrap().push([1, 2, 3, 4]);
        view.weights.as_mut().unwrap().push([0.4, 0.3, 0.2, 0.1]);
        view.morph_targets[0].positions.push([1.0, 0.0, 0.0]);
        view.morph_targets[0]
            .normals
            .as_mut()
            .unwrap()
            .push([0.0, 1.0, 0.0]);
        view.morph_targets[0]
            .tangents
            .as_mut()
            .unwrap()
            .push([0.0, 0.0, 1.0]);
        original.textured_view = ornis_gltf::TexturedView::Ready(Box::new(view));
        let model = Model {
            name: "views".into(),
            nodes: vec![ModelNode {
                name: None,
                parent: None,
                local: Transform::IDENTITY,
                primitives: vec![0],
                skin: None,
            }],
            roots: vec![NodeIdx(0)],
            primitives: vec![ModelPrimitive {
                node: NodeIdx(0),
                mesh: original,
                material: material(),
                lods: Vec::new(),
            }],
            skins: vec![],
            skel_clips: vec![],
            anim_clips: vec![],
            stats: ImportStats::default(),
        };
        let envelope = scene_with_mesh_views_from_model(&model);
        assert_eq!(
            envelope.scene.entities[0].mesh.as_custom().unwrap().0.len(),
            3
        );
        let expected = envelope.scene.entities[0].mesh_attributes.clone();
        let ron_scene = envelope.scene.to_ron().unwrap();
        let decoded = Scene::from_ron(&ron_scene).unwrap();
        assert_eq!(decoded.entities[0].mesh_attributes, expected);
        let json_scene = serde_json::to_string(&envelope.scene).unwrap();
        let decoded: Scene = serde_json::from_str(&json_scene).unwrap();
        assert_eq!(decoded.entities[0].mesh_attributes, expected);
        for (text, json) in [
            (ron::to_string(&envelope).unwrap(), false),
            (serde_json::to_string(&envelope).unwrap(), true),
        ] {
            let back: crate::mesh_views::SceneWithMeshViews = if json {
                serde_json::from_str(&text).unwrap()
            } else {
                ron::from_str(&text).unwrap()
            };
            assert_eq!(back.mesh_views, envelope.mesh_views);
        }
    }

    #[test]
    fn legacy_mesh_attributes_without_views_parse_in_ron_and_json() {
        let ron = "(normals:None,uvs:None,tangents:None)";
        let json = r#"{"normals":null,"uvs":null,"tangents":null}"#;
        let a: crate::scene::MeshAttributes = ron::from_str(ron).unwrap();
        let b: crate::scene::MeshAttributes = serde_json::from_str(json).unwrap();
        assert_eq!(a, b);
        assert!(a.mesh_views.is_none());
        assert_eq!(a.normal_mode, crate::scene::NormalMode::Imported);
        // The default mode stays off the wire; an explicit one round-trips.
        assert!(!ron::to_string(&a).unwrap().contains("normal_mode"));
        let flat = crate::scene::MeshAttributes {
            normal_mode: crate::scene::NormalMode::AutoSmooth {
                angle_degrees: 45.0,
            },
            ..Default::default()
        };
        let text = ron::to_string(&flat).unwrap();
        assert!(text.contains("normal_mode"));
        assert_eq!(
            ron::from_str::<crate::scene::MeshAttributes>(&text).unwrap(),
            flat
        );
        let json = serde_json::to_string(&flat).unwrap();
        assert_eq!(
            serde_json::from_str::<crate::scene::MeshAttributes>(&json).unwrap(),
            flat
        );
    }

    #[test]
    fn partial_metallic_factor_is_not_snapped() {
        // 0.3 used to fall under the 0.5 threshold and render as a pure
        // dielectric. The factor, albedo, roughness and emission all stay.
        let mut source = material();
        source.base_color = [0.1, 0.2, 0.3];
        source.metallic = 0.3;
        source.roughness = 0.55;
        source.emission = [0.2, 0.0, 0.1];
        let desc = material_from_gltf(&source);
        assert!(matches!(
            desc,
            MaterialDesc::Dielectric {
                emission: [0.2, 0.0, 0.1],
                ..
            }
        ));
        assert!((desc.metallic_units().get() - 0.3).abs() < f32::EPSILON);
        assert_eq!(desc.base_color_units().as_array(), [0.1, 0.2, 0.3]);
        assert!((desc.roughness_units().get() - 0.55).abs() < f32::EPSILON);

        // Above the old threshold, still the factor — not a full metal.
        source.metallic = 0.9;
        let above = material_from_gltf(&source);
        assert!(matches!(above, MaterialDesc::Dielectric { .. }));
        assert!((above.metallic_units().get() - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn metallic_edges_keep_the_old_presets() {
        let mut source = material();
        source.metallic = 0.0;
        let dielectric = material_from_gltf(&source);
        assert!(matches!(dielectric, MaterialDesc::Dielectric { .. }));
        assert_eq!(dielectric.metallic_units().get(), 0.0);

        source.metallic = 1.0;
        let metal = material_from_gltf(&source);
        assert!(matches!(metal, MaterialDesc::Metal { .. }));
        assert_eq!(metal.metallic_units().get(), 1.0);
    }

    #[test]
    fn flatten_composes_parent_and_names_unnamed_nodes() {
        let model = Model {
            name: "nested".into(),
            nodes: vec![
                ModelNode {
                    name: None,
                    parent: None,
                    local: Transform::from_translation(glam::Vec3::new(10.0, 0.0, 0.0)),
                    primitives: vec![0],
                    skin: None,
                },
                ModelNode {
                    name: Some("child".into()),
                    parent: Some(NodeIdx(0)),
                    local: Transform::from_translation(glam::Vec3::new(0.0, 5.0, 0.0)),
                    primitives: vec![1],
                    skin: None,
                },
            ],
            roots: vec![NodeIdx(0)],
            primitives: vec![
                ModelPrimitive {
                    node: NodeIdx(0),
                    mesh: mesh(),
                    material: material(),
                    lods: Vec::new(),
                },
                ModelPrimitive {
                    node: NodeIdx(1),
                    mesh: mesh(),
                    material: material(),
                    lods: Vec::new(),
                },
            ],
            skins: Vec::new(),
            skel_clips: Vec::new(),
            anim_clips: Vec::new(),
            stats: ImportStats::default(),
        };
        let scene = scene_from_model(&model);
        assert_eq!(scene.entities[0].name, "mesh_0_0");
        assert_eq!(
            scene.entities[0].transform.translation.to_array(),
            [10.0, 0.0, 0.0]
        );
        assert_eq!(scene.entities[1].name, "child");
        assert_eq!(
            scene.entities[1].transform.translation.to_array(),
            [10.0, 5.0, 0.0]
        );
    }
}
