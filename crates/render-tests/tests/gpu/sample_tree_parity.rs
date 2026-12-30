//! GPU blend-tree sample parity (issue #636): Clip, Blend1d, Blend2d,
//! Freeform2d, Machine and Switch nodes match the CPU `skel_sample`
//! reference within [`CPU_GPU_TOLERANCE`].

use ornis_animation::{
    CPU_GPU_TOLERANCE, ClipId, MachineCursor, SkelTree, SkelTreePlayer, SwitchCursor, TreeChild,
    TreeChild2d, TreeNodeDef, TreeParam, freeform_cache,
};
use ornis_core::units::Seconds;
use ornis_core::{Engine, Entity};

use super::sample_parity::{assert_gpu_matches_cpu, clip, player, with_gpu};

fn install_two_clip_tree(
    engine: &mut Engine,
    root: Entity,
    playlist: Entity,
    tree: impl FnOnce(ClipId, ClipId) -> SkelTree,
    player_setup: impl FnOnce(&mut SkelTreePlayer),
) {
    let store = engine.world_mut().store_mut().expect("store");
    let other = store.create_entity();
    store.insert_cold(
        other,
        clip(
            "run",
            glam::Vec3::new(0.8, 0.0, 0.0),
            glam::Quat::from_rotation_z(1.0),
        ),
    );
    store.insert_cold(root, tree(ClipId(playlist), ClipId(other)));
    store.insert(root, SkelTreePlayer::default());
    let mut players = store.write_lane::<SkelTreePlayer>().expect("tree players");
    let tree_player = players.get_mut(root).expect("tree player");
    tree_player.leaves = vec![player(playlist, 0.5), player(other, 0.5)];
    player_setup(tree_player);
}

fn check_tree(
    tree: impl FnOnce(ClipId, ClipId) -> SkelTree,
    player_setup: impl FnOnce(&mut SkelTreePlayer),
) {
    with_gpu(|engine, root, playlist, device, queue| {
        install_two_clip_tree(engine, root, playlist, tree, player_setup);
        assert_gpu_matches_cpu(engine, root, device, queue, CPU_GPU_TOLERANCE);
    });
}

#[test]
fn blend_tree_matches_cpu() {
    check_tree(
        |idle, run| SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: run },
                TreeNodeDef::Blend1d {
                    axis: 0,
                    children: vec![
                        TreeChild {
                            position: 0.0,
                            node: 0,
                        },
                        TreeChild {
                            position: 1.0,
                            node: 1,
                        },
                    ],
                },
            ],
            params: vec![TreeParam {
                name: "speed".into(),
                default: 0.5,
            }],
        },
        |tree_player| {
            tree_player.params = vec![0.5];
        },
    );
}

#[test]
fn blend2d_tree_matches_cpu() {
    check_tree(
        |idle, run| SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: run },
                TreeNodeDef::Blend2d {
                    axes: [0, 1],
                    children: vec![
                        TreeChild2d {
                            position: [0.0, 0.0],
                            node: 0,
                        },
                        TreeChild2d {
                            position: [1.0, 0.0],
                            node: 1,
                        },
                        TreeChild2d {
                            position: [0.0, 1.0],
                            node: 1,
                        },
                        TreeChild2d {
                            position: [1.0, 1.0],
                            node: 1,
                        },
                    ],
                },
            ],
            params: vec![
                TreeParam {
                    name: "x".into(),
                    default: 0.5,
                },
                TreeParam {
                    name: "y".into(),
                    default: 0.5,
                },
            ],
        },
        |tree_player| {
            tree_player.params = vec![0.5, 0.5];
        },
    );
}

#[test]
fn freeform_tree_matches_cpu() {
    let children = vec![
        TreeChild2d {
            position: [0.0, 0.0],
            node: 0,
        },
        TreeChild2d {
            position: [1.0, 0.0],
            node: 1,
        },
        TreeChild2d {
            position: [0.0, 1.0],
            node: 1,
        },
    ];
    let cache = freeform_cache(&children);
    check_tree(
        |idle, run| SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: run },
                TreeNodeDef::Freeform2d {
                    axes: [0, 1],
                    children,
                },
            ],
            params: vec![
                TreeParam {
                    name: "x".into(),
                    default: 0.25,
                },
                TreeParam {
                    name: "y".into(),
                    default: 0.25,
                },
            ],
        },
        |tree_player| {
            tree_player.params = vec![0.25, 0.25];
            tree_player.freeforms = vec![cache];
        },
    );
}

#[test]
fn machine_tree_matches_cpu() {
    check_tree(
        |idle, run| SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: run },
                TreeNodeDef::Machine {
                    states: vec![0, 1],
                    initial: 1,
                    transitions: Vec::new(),
                },
            ],
            params: Vec::new(),
        },
        |tree_player| {
            tree_player.machines = vec![MachineCursor {
                state: 1,
                from: Some(0),
                elapsed: Seconds::new(0.4),
                duration: Seconds::new(1.0),
            }];
        },
    );
}

#[test]
fn switch_tree_matches_cpu() {
    check_tree(
        |idle, run| SkelTree {
            nodes: vec![
                TreeNodeDef::Clip { clip: idle },
                TreeNodeDef::Clip { clip: run },
                TreeNodeDef::Switch {
                    param: 0,
                    children: vec![0, 1],
                    fade: Seconds::new(1.0),
                },
            ],
            params: vec![TreeParam {
                name: "sel".into(),
                default: 1.0,
            }],
        },
        |tree_player| {
            tree_player.params = vec![1.0];
            tree_player.switches = vec![SwitchCursor {
                child: 1,
                from: Some(0),
                elapsed: Seconds::new(0.4),
                duration: Seconds::new(1.0),
            }];
        },
    );
}
