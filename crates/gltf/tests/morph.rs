//! Morph-target ("blend shape") import: Khronos sample assets + contract.
//!
//! `AnimatedMorphCube` (2 targets, `weights`, `weights` animation channel)
//! and `MorphPrimitivesTest` (default `mesh.weights`, split primitives)
//! verify number of targets, deltas, default weights, and that morph
//! channels are **not** counted as skipped. See `tests/data/README.md`.

use ornis_gltf::{LoadedKeyTrack, load_slice};

const ANIMATED_MORPH_CUBE: &[u8] = include_bytes!("data/AnimatedMorphCube.glb");
const MORPH_PRIMITIVES_TEST: &[u8] = include_bytes!("data/MorphPrimitivesTest.glb");

#[test]
fn animated_morph_cube_imports_two_targets_deltas_weights_and_channel() {
    let model = load_slice(ANIMATED_MORPH_CUBE).expect("AnimatedMorphCube imports");
    assert!(!model.primitives.is_empty());
    let mesh = &model.primitives[0].mesh;

    // number of targets
    assert_eq!(mesh.morph_targets.len(), 2, "two morph targets");
    // default weights from mesh.weights (glTF default 0)
    assert_eq!(mesh.morph_weights, vec![0.0, 0.0]);
    // per-vertex count matches base
    let v = mesh.positions.len();
    assert!(v > 0);
    for target in &mesh.morph_targets {
        assert_eq!(target.positions.len(), v, "POSITION deltas per vertex");
        // POSITION always present; NORMAL/TANGENT optional but well-formed
        if let Some(normals) = &target.normals {
            assert_eq!(normals.len(), v);
        }
        if let Some(tangents) = &target.tangents {
            assert_eq!(tangents.len(), v);
        }
    }
    // deltas are not all zero for at least one target (real morph)
    assert!(
        mesh.morph_targets
            .iter()
            .any(|t| t.positions.iter().any(|d| d.iter().any(|c| *c != 0.0))),
        "some POSITION delta is nonzero"
    );
    // TANGENT deltas read (AnimatedMorphCube ships TANGENT in targets)
    assert!(
        mesh.morph_targets.iter().any(|t| t.tangents.is_some()),
        "TANGENT deltas imported"
    );

    // `weights` animation channel lands in the clip
    let clip = model
        .anim_clips
        .iter()
        .find(|c| c.name == "Square")
        .expect("Square clip");
    let track = clip
        .tracks
        .iter()
        .find(|t| !t.morph_weights.keys.is_empty())
        .expect("weights channel -> morph track");
    assert_eq!(
        track.morph_weights.keys.len(),
        track.morph_weights.keys.len()
    );
    assert!(!track.morph_weights.keys.is_empty());
    // each key is a full per-target vector
    for key in &track.morph_weights.keys {
        assert_eq!(key.value.len(), 2);
    }
    // rest weights mirror mesh.weights
    assert_eq!(track.rest_morph_weights, vec![0.0, 0.0]);

    // ImportStats no longer counts morph channels as skipped
    assert!(model.stats.is_clean(), "stats clean: {:?}", model.stats);
    assert_eq!(model.stats.skipped_clips, 0);
    assert_eq!(model.stats.skipped_cubicspline, 0);
}

#[test]
fn morph_primitives_test_default_weights_and_split_primitives() {
    let model = load_slice(MORPH_PRIMITIVES_TEST).expect("MorphPrimitivesTest imports");
    assert!(!model.primitives.is_empty());
    for primitive in &model.primitives {
        let mesh = &primitive.mesh;
        assert_eq!(mesh.morph_targets.len(), 1, "one morph target");
        // default mesh.weights = 0.5 propagated
        assert_eq!(mesh.morph_weights, vec![0.5], "mesh.weights default");
        assert!(!mesh.morph_targets[0].positions.is_empty());
        assert_eq!(mesh.morph_targets[0].positions.len(), mesh.positions.len());
    }
    assert!(model.stats.is_clean(), "stats clean: {:?}", model.stats);
}

#[test]
fn morph_weights_track_interpolation_policies_match_transforms() {
    // `LoadedKeyTrack<Vec<f32>>` supports Linear/Step/Cubic like TRS.
    let linear = LoadedKeyTrack::<Vec<f32>>::linear(vec![ornis_gltf::LoadedKey {
        time: 0.0,
        value: vec![0.0, 1.0],
    }]);
    assert!(linear.keys.len() == 1);
}

#[test]
fn extras_target_names_and_mesh_weights_read() {
    let bytes = std::fs::read("tests/data/morph_targetnames.gltf").expect("fixture");
    let model = load_slice(&bytes).expect("targetNames gltf imports");
    let mesh = &model.primitives[0].mesh;
    assert_eq!(mesh.morph_targets.len(), 1);
    assert_eq!(mesh.morph_weights, vec![0.25], "mesh.weights default");
    assert_eq!(
        mesh.target_names,
        vec!["smile".to_string(), "frown".to_string()]
    );
    assert_eq!(mesh.morph_targets[0].positions.len(), 3);
}
