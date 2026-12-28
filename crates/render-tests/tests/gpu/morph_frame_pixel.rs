//! Full-frame gate for morph targets through the **production** path
//! (issue #153): extraction → `stage_custom_meshes` → the compute pre-pass →
//! the shipped g-buffer pass → composite → pixels.
//!
//! What this pins that the unit-level GPU gates cannot:
//! * a static (unskinned) mesh with morph weights renders the **morphed**
//!   geometry, not the bind pose;
//! * morph weights `0` render a frame **bit-for-bit** identical to the same
//!   scene with no morph targets at all — the "no morph costs nothing" claim;
//! * a scene without morphs is unchanged by the plumbing (every existing
//!   golden gate stays valid).
//!
//! Skips without an adapter; `ORNIS_REQUIRE_GPU=1` makes it mandatory (CI runs
//! it on lavapipe, `WGPU_BACKEND=vulkan`).

#[allow(dead_code)]
use super::common;

use ornis_animation::{MorphTarget, MorphTargets, MorphWeights};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::Engine;
use ornis_core::units::Clamped01;

/// Orange dielectric shared with `custom_skinned_pixel`.
fn orange_dielectric() -> MaterialDesc {
    MaterialDesc::Dielectric {
        base_color: [1.0, 0.45, 0.1],
        roughness: Clamped01::new(0.5),
        emission: [0.0, 0.0, 0.0],
        metallic: ornis_core::Metallic::new(0.0),
    }
}

/// Quad in the `z = 0` plane, facing `+Z` — the camera looks down `-Z`.
fn quad_positions() -> Vec<[f32; 3]> {
    vec![
        [-1.5, -1.5, 0.0],
        [1.5, -1.5, 0.0],
        [1.5, 1.5, 0.0],
        [-1.5, 1.5, 0.0],
    ]
}

/// Pushes one static custom quad; `morphs` selects the variant.
///
/// `MorphTargets` + `MorphWeights` are the lanes render extraction reads for an
/// unskinned mesh (a skinned one keeps the targets on `SkinnedMesh`).
fn push_quad(engine: &mut Engine, morphs: Option<(Vec<MorphTarget>, Vec<f32>)>) {
    let store = engine.world_mut().store_mut().expect("store");
    store.register::<MorphWeights>();
    store.register_cold::<MorphTargets>();
    let positions = quad_positions();
    let entity = store.create_entity();
    store.insert(entity, TransformDesc::IDENTITY);
    store.insert(
        entity,
        MeshDesc::Custom {
            positions,
            indices: vec![0, 1, 2, 0, 2, 3],
        },
    );
    store.insert(entity, orange_dielectric());
    if let Some((targets, weights)) = morphs {
        store.insert_cold(entity, MorphTargets::new(targets));
        store.insert(entity, MorphWeights::new(weights));
    }
}

/// A target that pushes every vertex `+Z` by `delta`.
fn push_target(delta: f32) -> MorphTarget {
    MorphTarget::positions(vec![[0.0, 0.0, delta]; 4])
}

/// Renders the scene's one custom entry through the production staging path.
fn render_scene_pixels(scene: &common::HeadlessScene, engine: &Engine) -> Vec<u8> {
    let upload = ornis_render::extract_render_data(engine.world().store().expect("store"));
    assert_eq!(upload.custom_meshes.len(), 1, "one custom entry");
    let staged =
        scene
            .renderer
            .stage_custom_meshes(&scene.device, &scene.queue, &upload.custom_meshes);
    assert_eq!(staged.len(), 1, "the entry stages");
    scene
        .renderer
        .upload_materials(&scene.device, &scene.queue, &upload.materials);
    let instances: Vec<ornis_render::InstanceData> =
        staged.iter().map(|entry| entry.instance).collect();
    scene
        .renderer
        .upload_instances(&scene.device, &scene.queue, &instances);
    let items = ornis_render::custom_draw_items(&staged, 0);
    common::render_frame_pixels(scene, |plan, context| {
        plan.render_with_custom(context, &scene.renderer, &scene.mesh, 0, &items);
    })
}

#[test]
fn morph_weights_change_the_rendered_frame() {
    // A weight-1 morph moves the quad closer to the camera along +Z. Facing a
    // lit directional light, the moved quad covers more pixels: the frame must
    // differ from the same scene with zero weights.
    common::with_headless_scene(|scene| {
        let mut morphed = Engine::new();
        push_quad(&mut morphed, Some((vec![push_target(1.5)], vec![1.0])));
        let mut rest = Engine::new();
        push_quad(&mut rest, Some((vec![push_target(1.5)], vec![0.0])));

        let morphed_pixels = render_scene_pixels(scene, &morphed);
        let rest_pixels = render_scene_pixels(scene, &rest);
        assert_ne!(
            morphed_pixels, rest_pixels,
            "weight 1 must render the morphed geometry"
        );
        assert!(
            morphed_pixels.chunks_exact(4).any(|p| p[0] != 0),
            "the morphed quad still covers pixels"
        );
    });
}

#[test]
fn zero_weights_render_bit_for_bit_like_no_morph_targets() {
    // The strongest claim of the feature: an entity carrying morph targets but
    // weighted 0 is pixel-identical to the same entity with no morph data at
    // all, so adding morphs to an asset cannot shift an existing frame.
    common::with_headless_scene(|scene| {
        let mut with_targets = Engine::new();
        push_quad(&mut with_targets, Some((vec![push_target(1.5)], vec![0.0])));
        let mut without = Engine::new();
        push_quad(&mut without, None);

        let zeroed = render_scene_pixels(scene, &with_targets);
        let plain = render_scene_pixels(scene, &without);
        assert_eq!(
            zeroed, plain,
            "weights 0 must be a bit-for-bit no-op relative to no morph targets"
        );
    });
}

#[test]
fn morph_targets_leave_a_plain_scene_untouched() {
    // Regression guard for the staging plumbing: a scene with no morph data at
    // all stages no pre-pass and draws exactly as before.
    common::with_headless_scene(|scene| {
        let mut engine = Engine::new();
        push_quad(&mut engine, None);
        let upload = ornis_render::extract_render_data(engine.world().store().expect("store"));
        assert!(
            upload.custom_meshes[0].morph_stage.is_none(),
            "no morph targets means no pre-pass"
        );
        let pixels = render_scene_pixels(scene, &engine);
        assert!(
            pixels.chunks_exact(4).any(|p| p[0] != 0),
            "the plain quad still draws"
        );
    });
}
