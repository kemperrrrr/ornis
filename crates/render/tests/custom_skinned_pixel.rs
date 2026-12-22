//! Pixel gate for the production custom-mesh path (`RenderSubmit` staging
//! through `RenderFrame3D`): one skinned entry — GPU-blended and CPU
//! fallback — must render non-black pixels, and the unified `*_with_custom`
//! passes must keep spheres pixel-identical. Runs headless — on CI via
//! lavapipe, locally on any adapter; skipped when no adapter is found.
//! The scene and harness live in `common` (shared with the S5b/E1/E2
//! parity gates). Geometry is synthesized inline (no binary fixtures),
//! mirroring the extraction `custom_quad_*` / `push_skinned_triangle`
//! fixtures.

// The harness is shared across the gate binaries; this gate uses only
// the square-scene part of it.
mod common;

use glam::Mat4;
use ornis_animation::{JointId, JointPose, Skeleton, SkinnedMesh, SkinningMode};
use ornis_assets::scene::{MaterialDesc, MeshDesc, TransformDesc};
use ornis_core::Engine;
use ornis_core::units::Clamped01;

/// Orange dielectric shared by the gate entries (matches the diagnosed
/// all-Custom character materials closely enough to prove the draw).
fn orange_dielectric() -> MaterialDesc {
    MaterialDesc::Dielectric {
        base_color: [1.0, 0.45, 0.1],
        roughness: Clamped01::new(0.5),
        emission: [0.0, 0.0, 0.0],
        metallic: ornis_core::Metallic::new(0.0),
    }
}

/// Inline two-joint scene: a root (`root` + `child`, identity pose) plus one
/// skinned triangle entity filling the headless camera frustum (bind
/// positions around the origin in the `z = 0` plane, `+Z` normals).
/// Identity skin, so GPU blend and CPU rows coincide — the gate proves the
/// draw path, not the blend math (pinned unit-side by the parity tests).
fn push_two_joint_triangle(engine: &mut Engine) {
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<Skeleton>();
        store.register::<JointPose>();
        store.register::<SkinnedMesh>();
    }
    let root = {
        let store = engine.world_mut().store_mut().expect("store");
        let root = store.create_entity();
        store.insert(
            root,
            Skeleton::new(
                vec![None, Some(JointId::from_raw(0))],
                vec![Mat4::IDENTITY; 2],
                vec!["root".to_string(), "child".to_string()],
            ),
        );
        store.insert(root, JointPose::identity(2));
        root
    };
    let positions = vec![[-1.5, -1.5, 0.0], [1.5, -1.5, 0.0], [0.0, 1.5, 0.0]];
    {
        let store = engine.world_mut().store_mut().expect("store");
        let mesh = store.create_entity();
        store.insert(mesh, TransformDesc::IDENTITY);
        store.insert(
            mesh,
            MeshDesc::Custom {
                positions: positions.clone(),
                indices: vec![0, 1, 2],
            },
        );
        store.insert(mesh, orange_dielectric());
        store.insert(
            mesh,
            SkinnedMesh::new(
                root,
                vec![[1, 0, 0, 0], [0, 0, 0, 0], [0, 1, 0, 0]],
                vec![
                    [1.0, 0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0, 0.0],
                    [0.5, 0.5, 0.0, 0.0],
                ],
                positions,
                vec![[0.0, 0.0, 1.0]; 3],
                vec![[0.0, 0.0]; 3],
                vec![0, 1, 2],
            ),
        );
    }
}

/// Pixels with any lit channel (alpha ignored — the composite clears to
/// opaque black, so lit geometry is exactly the non-black set).
fn nonblack_count(pixels: &[u8]) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|pixel| pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0)
        .count()
}

#[test]
fn skinned_entry_renders_nonblack_through_production_path() {
    common::with_headless_scene(|scene| {
        let mut engine = Engine::new();
        push_two_joint_triangle(&mut engine);
        let upload = ornis_render::extract_render_data(engine.world().store().expect("store"));
        assert_eq!(upload.custom_meshes.len(), 1, "one skinned entry");
        assert_eq!(
            upload.custom_meshes[0].skinning,
            SkinningMode::Gpu,
            "identity two-joint skin stages a palette"
        );
        // Production staging: the same call `RenderSubmit` makes.
        let staged =
            scene
                .renderer
                .stage_custom_meshes(&scene.device, &scene.queue, &upload.custom_meshes);
        assert_eq!(staged.len(), 1, "valid entry stages, never skipped");
        scene
            .renderer
            .upload_materials(&scene.device, &scene.queue, &upload.materials);
        let instances: Vec<ornis_render::InstanceData> =
            staged.iter().map(|entry| entry.instance).collect();
        scene
            .renderer
            .upload_instances(&scene.device, &scene.queue, &instances);
        let items = ornis_render::custom_draw_items(&staged, 0);
        let pixels = common::render_frame_pixels(scene, |plan, context| {
            plan.render_with_custom(context, &scene.renderer, &scene.mesh, 0, &items);
        });
        let empty = common::render_frame_pixels(scene, |plan, context| {
            plan.render(context, &scene.renderer, &scene.mesh, 0);
        });
        assert_eq!(nonblack_count(&empty), 0, "empty frame stays black");
        assert_ne!(pixels, empty, "skinned entry must draw something");
        assert!(
            nonblack_count(&pixels) > 100,
            "skinned entry covers real pixels, got {}",
            nonblack_count(&pixels)
        );
    });
}

#[test]
fn cpu_fallback_entry_renders_nonblack_through_production_path() {
    common::with_headless_scene(|scene| {
        let mut engine = Engine::new();
        push_two_joint_triangle(&mut engine);
        // Destroy every skeleton root: the mesh lane outlives its
        // skeleton, so extraction falls back to CPU rows with no palette
        // (same honesty as the `missing_skeleton_*` extraction test).
        let roots: Vec<ornis_core::Entity> = {
            let store = engine.world().store().expect("store");
            store
                .read_lane::<Skeleton>()
                .map(|lane| lane.entities.clone())
                .unwrap_or_default()
        };
        for root in roots {
            let store = engine.world_mut().store_mut().expect("store");
            if store.is_alive(root) {
                store.destroy_entity(root);
            }
        }
        let upload = ornis_render::extract_render_data(engine.world().store().expect("store"));
        assert_eq!(upload.custom_meshes.len(), 1, "one skinned entry");
        assert_eq!(
            upload.custom_meshes[0].skinning,
            SkinningMode::Cpu,
            "skeletonless skin falls back to CPU rows"
        );
        assert!(upload.custom_meshes[0].joint_palette.is_none());
        let staged =
            scene
                .renderer
                .stage_custom_meshes(&scene.device, &scene.queue, &upload.custom_meshes);
        assert_eq!(staged.len(), 1, "CPU entry stages its pre-skinned rows");
        scene
            .renderer
            .upload_materials(&scene.device, &scene.queue, &upload.materials);
        let instances: Vec<ornis_render::InstanceData> =
            staged.iter().map(|entry| entry.instance).collect();
        scene
            .renderer
            .upload_instances(&scene.device, &scene.queue, &instances);
        let items = ornis_render::custom_draw_items(&staged, 0);
        let pixels = common::render_frame_pixels(scene, |plan, context| {
            plan.render_with_custom(context, &scene.renderer, &scene.mesh, 0, &items);
        });
        assert_ne!(
            pixels,
            common::render_frame_pixels(scene, |plan, context| {
                plan.render(context, &scene.renderer, &scene.mesh, 0);
            }),
            "CPU fallback entry must draw something"
        );
        assert!(
            nonblack_count(&pixels) > 100,
            "CPU fallback covers real pixels, got {}",
            nonblack_count(&pixels)
        );
    });
}

#[test]
fn unified_custom_path_keeps_spheres_pixel_identical() {
    common::with_headless_scene(|scene| {
        // Empty customs through the unified passes must match the legacy
        // reference exactly — spheres-unchanged by construction, pinned.
        let unified = common::render_frame_pixels(scene, |plan, context| {
            plan.render_with_custom(context, &scene.renderer, &scene.mesh, 1, &[]);
        });
        assert_eq!(
            common::sequential_reference_pixels(scene),
            unified,
            "empty customs must render exactly like the legacy path"
        );
    });
}

/// Three-joint chain with rest offsets, a driving clip and an IK stack, plus
/// one skinned triangle and one object attached to a node. Returns the
/// engine; `mode` selects the IK path.
// qual:allow(complexity, max_function_lines=151) reason: "one fixture: lanes, one root, one node with an attached object and one skinned mesh; splitting it would only spread the setup of a single scene"
fn push_ik_triangle(engine: &mut Engine, mode: ornis_animation::IkMode) {
    use ornis_animation::{
        BasePull, ClipId, Effector, IkLocalPose, IkMode, IkStack, JointTrack, Key, KeyTrack,
        SkelClip, SkelPlayer, TwoBoneIk,
    };
    use ornis_core::Stage;
    use ornis_core::units::Seconds;
    {
        let store = engine.world_mut().store_mut().expect("store");
        store.register::<Skeleton>();
        store.register::<JointPose>();
        store.register::<SkinnedMesh>();
        store.register::<IkStack>();
        store.register::<IkMode>();
        store.register::<IkLocalPose>();
        store.register::<SkelPlayer>();
        store.register_cold::<SkelClip>();
        store.register::<ornis_core::Transform>();
        store.register::<ornis_core::GlobalTransform>();
        store.register::<ornis_core::ChildOf>();
    }
    // A hierarchy node mirrors joint 1: the clip drives it through the joint
    // track, and an attach object hangs under it (#532).
    let (node, _attached) = {
        let store = engine.world_mut().store_mut().expect("store");
        let node = store.create_entity();
        let local = ornis_core::Transform::from_translation(glam::Vec3::X);
        store.insert(node, local);
        store.insert(node, ornis_core::GlobalTransform::from_local(local));
        let attached = store.create_entity();
        let local = ornis_core::Transform::from_translation(glam::Vec3::new(0.0, 1.0, 0.0));
        store.insert(attached, local);
        store.insert(attached, ornis_core::GlobalTransform::from_local(local));
        store.insert(attached, ornis_core::ChildOf(node));
        store.insert(attached, TransformDesc::IDENTITY);
        store.insert(
            attached,
            MeshDesc::Custom {
                positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                indices: vec![0, 1, 2],
            },
        );
        store.insert(attached, orange_dielectric());
        (node, attached)
    };
    let root = {
        let store = engine.world_mut().store_mut().expect("store");
        let playlist = store.create_entity();
        store.insert_cold(
            playlist,
            SkelClip {
                name: "ik".to_string(),
                duration: 10.0,
                tracks: vec![JointTrack {
                    joint: JointId::from_raw(1),
                    node: Some(node),
                    translation: KeyTrack::linear(Vec::new()),
                    rotation: KeyTrack::linear(vec![Key {
                        time: 0.0,
                        value: glam::Quat::from_rotation_z(0.5),
                    }]),
                    scale: KeyTrack::linear(Vec::new()),
                }],
            },
        );
        let root = store.create_entity();
        let rest = (0..3)
            .map(|index| ornis_animation::JointTrs {
                translation: if index == 0 {
                    glam::Vec3::ZERO
                } else {
                    glam::Vec3::new(1.0, 0.0, 0.0)
                },
                rotation: glam::Quat::IDENTITY,
                scale: glam::Vec3::ONE,
            })
            .collect();
        store.insert(
            root,
            Skeleton::new(
                vec![None, Some(JointId::from_raw(0)), Some(JointId::from_raw(1))],
                vec![Mat4::IDENTITY; 3],
                vec!["root".to_string(), "mid".to_string(), "end".to_string()],
            )
            .with_rest(rest),
        );
        store.insert(root, JointPose::identity(3));
        store.insert(
            root,
            SkelPlayer {
                clip: ClipId(playlist),
                time: Seconds::ZERO,
                speed: Seconds::new(1.0),
                weight: Clamped01::ONE,
                playing: true,
                looping: true,
            },
        );
        store.insert(
            root,
            IkStack {
                effectors: vec![Effector::TwoBone(TwoBoneIk {
                    root: JointId::from_raw(0),
                    mid: JointId::from_raw(1),
                    end: JointId::from_raw(2),
                    target: glam::Vec3::new(1.0, 1.0, 0.0),
                    weight: Clamped01::ONE,
                })],
                base: Some(BasePull {
                    joint: JointId::from_raw(0),
                    weight: Clamped01::ONE,
                }),
            },
        );
        store.insert(root, IkMode::Cpu);
        store.insert(root, IkLocalPose::default());
        root
    };
    if mode.is_gpu() {
        let store = engine.world_mut().store_mut().expect("store");
        store.insert(root, mode);
    }
    let positions = vec![[-1.5, -1.5, 0.0], [1.5, -1.5, 0.0], [0.0, 1.5, 0.0]];
    {
        let store = engine.world_mut().store_mut().expect("store");
        let mesh = store.create_entity();
        store.insert(mesh, TransformDesc::IDENTITY);
        // A skinned mesh under the node: its palette carries the CPU world
        // pose, so the node patch composes the GPU-vs-CPU node delta into the
        // per-object model the vertex stage multiplies after skinning.
        store.insert(mesh, ornis_core::ChildOf(node));
        store.insert(mesh, ornis_core::GlobalTransform::default());
        store.insert(
            mesh,
            MeshDesc::Custom {
                positions: positions.clone(),
                indices: vec![0, 1, 2],
            },
        );
        store.insert(mesh, orange_dielectric());
        store.insert(
            mesh,
            SkinnedMesh::new(
                root,
                vec![[0, 1, 0, 0], [1, 2, 0, 0], [2, 0, 0, 0]],
                vec![[1.0, 0.0, 0.0, 0.0]; 3],
                positions,
                vec![[0.0, 0.0, 1.0]; 3],
                vec![[0.0, 0.0]; 3],
                vec![0, 1, 2],
            ),
        );
    }
    engine.add_stage_system(Stage::PostFrame, ornis_animation::SkelSampleSystem::new());
}

/// Pixels of one frame of the IK scene in `mode`.
fn ik_frame(scene: &common::HeadlessScene, mode: ornis_animation::IkMode) -> Vec<u8> {
    let mut engine = Engine::new();
    push_ik_triangle(&mut engine, mode);
    engine.run_frame(1.0 / 60.0);
    let upload = ornis_render::extract_render_data(engine.world().store().expect("store"));
    assert_eq!(
        upload.custom_meshes.len(),
        2,
        "one skinned entry and one attached object"
    );
    if mode.is_gpu() {
        let ik = upload
            .custom_meshes
            .iter()
            .find_map(|entry| entry.ik.as_ref())
            .expect("the node-tracked root is admitted");
        assert!(
            !ik.attach_targets.is_empty(),
            "the attached object is staged into the GPU node pass"
        );
    }
    // qual:allow(dry, fragment) reason: "the staging/upload sequence is the production call order every gate in this file repeats; a harness helper would hide it"
    // The slot-aware staging resolves the attach targets against the final
    // per-object slots, so the pixel gate really draws the GPU node patch.
    let known_slots: Vec<(ornis_core::Entity, u32)> = upload
        .instance_entities
        .iter()
        .enumerate()
        .map(|(index, entity)| (*entity, index as u32))
        .collect();
    let custom_base = upload.instances.len() as u32;
    let staged = scene.renderer.stage_custom_meshes_at(
        &scene.device,
        &scene.queue,
        &upload.custom_meshes,
        &known_slots,
        custom_base,
    );
    scene
        .renderer
        .upload_materials(&scene.device, &scene.queue, &upload.materials);
    assert_eq!(staged.len(), 2, "valid entries stage");
    if mode.is_gpu() {
        // The attached skinned mesh draws through a palette, so its node
        // delta must be routed into that palette (#563), not the per-object
        // model the vertex stage multiplies after skinning.
        let draw = staged
            .iter()
            .find_map(|entry| entry.ik.as_deref())
            .expect("the GPU solve is staged");
        assert!(
            draw.palette_attaches,
            "the skinned attachment composes its node delta into the palette"
        );
    }
    let mut instances: Vec<ornis_render::InstanceData> = upload.instances.clone();
    instances.extend(staged.iter().map(|entry| entry.instance));
    scene
        .renderer
        .upload_instances(&scene.device, &scene.queue, &instances);
    let items = ornis_render::custom_draw_items(&staged, custom_base);
    common::render_frame_pixels(scene, |plan, context| {
        plan.render_with_custom(context, &scene.renderer, &scene.mesh, 0, &items);
    })
}

#[test]
fn gpu_ik_entry_renders_like_the_cpu_reference() {
    use ornis_animation::IkMode;
    common::with_headless_scene(|scene| {
        // Bit-identical is the promise for a static camera and a deterministic
        // scene; the palette parity keeps the difference at the last ulp, so
        // allow a handful of edge pixels (driver FMA ordering).
        let cpu = ik_frame(scene, IkMode::Cpu);
        let gpu = ik_frame(scene, IkMode::Gpu);
        assert!(nonblack_count(&cpu) > 100, "the CPU IK scene draws");
        let differing = cpu
            .chunks_exact(4)
            .zip(gpu.chunks_exact(4))
            .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 2))
            .count();
        let total = cpu.len() / 4;
        assert!(
            differing * 100 < total,
            "GPU IK frame differs from the CPU reference on {differing} of {total} pixels"
        );
    });
}
