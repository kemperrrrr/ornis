//! CPU frame time of `skel_sample` for 100, 1000 and 5000 skeletons.
//!
//! CPU mode is the default path. GPU mode skips the CPU pose evaluation of
//! admitted roots (`SampleMode::Gpu` + `IkMode::Gpu`); the compute dispatch
//! itself is not timed here.
//!
//! ```sh
//! cargo run --release -p ornis-animation --example sample_bench
//! ```

use std::time::Instant;

use glam::{Mat4, Quat, Vec3};
use ornis_animation::{
    ClipId, IkLocalPose, IkMode, IkStack, JointId, JointPose, JointTrack, JointTrs, Key, KeyTrack,
    SampleMode, SkelClip, SkelPlayer, SkelSampleSystem, Skeleton,
};
use ornis_assets::scene::TransformDesc;
use ornis_core::units::{Clamped01, Seconds};
use ornis_core::{Engine, Entity, Stage};

const JOINTS: usize = 16;
const WARMUP: u32 = 8;
const FRAMES: u32 = 32;
const DT: f32 = 1.0 / 60.0;
const MICROS: f64 = 1e6;
const COUNT_SMALL: usize = 100;
const COUNT_MID: usize = 1000;
const COUNT_LARGE: usize = 5000;

fn skeleton() -> Skeleton {
    Skeleton::new(
        (0..JOINTS)
            .map(|index| {
                if index == 0 {
                    None
                } else {
                    Some(JointId::from_raw((index - 1) as u32))
                }
            })
            .collect(),
        vec![Mat4::IDENTITY; JOINTS],
        (0..JOINTS).map(|index| format!("j{index}")).collect(),
    )
    .with_rest(
        (0..JOINTS)
            .map(|index| JointTrs {
                translation: if index == 0 { Vec3::ZERO } else { Vec3::X },
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            })
            .collect(),
    )
}

fn clip() -> SkelClip {
    SkelClip {
        name: "bench".into(),
        duration: 1.0,
        tracks: (0..JOINTS)
            .map(|joint| JointTrack {
                joint: JointId::from_raw(joint as u32),
                node: None,
                translation: KeyTrack::linear(vec![
                    Key {
                        time: 0.0,
                        value: Vec3::ZERO,
                    },
                    Key {
                        time: 1.0,
                        value: Vec3::new(0.1, 0.0, 0.0),
                    },
                ]),
                rotation: KeyTrack::linear(vec![
                    Key {
                        time: 0.0,
                        value: Quat::IDENTITY,
                    },
                    Key {
                        time: 1.0,
                        value: Quat::from_rotation_z(0.2),
                    },
                ]),
                scale: KeyTrack::linear(Vec::new()),
            })
            .collect(),
    }
}

fn world(count: usize, mode: SampleMode) -> Option<Engine> {
    let mut engine = Engine::new();
    {
        let store = engine.world_mut().store_mut()?;
        store.register::<SkelPlayer>();
        store.register::<Skeleton>();
        store.register::<JointPose>();
        store.register::<IkStack>();
        store.register::<IkMode>();
        store.register::<IkLocalPose>();
        store.register::<SampleMode>();
        store.register::<TransformDesc>();
        store.register_cold::<SkelClip>();
        let playlist = store.create_entity();
        store.insert_cold(playlist, clip());
        for _ in 0..count {
            let root = store.create_entity();
            store.insert(root, TransformDesc::IDENTITY);
            store.insert(root, skeleton());
            store.insert(root, JointPose::identity(JOINTS));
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
                    effectors: Vec::new(),
                    base: None,
                },
            );
            store.insert(root, IkMode::Gpu);
            store.insert(root, IkLocalPose::default());
            store.insert(root, mode);
        }
    }
    engine.add_stage_system(Stage::PostFrame, SkelSampleSystem::new());
    Some(engine)
}

fn measure(count: usize, mode: SampleMode) -> f64 {
    let Some(mut engine) = world(count, mode) else {
        return 0.0;
    };
    for _ in 0..WARMUP {
        engine.run_frame(DT);
    }
    let start = Instant::now();
    for _ in 0..FRAMES {
        engine.run_frame(DT);
    }
    start.elapsed().as_secs_f64() * MICROS / f64::from(FRAMES)
}

fn main() {
    println!("sample-bench us/frame (skel_sample, release)");
    for count in [COUNT_SMALL, COUNT_MID, COUNT_LARGE] {
        let cpu = measure(count, SampleMode::Cpu);
        let gpu = measure(count, SampleMode::Gpu);
        println!("skeletons={count} cpu_us={cpu:.1} gpu_mode_cpu_us={gpu:.1}");
    }
    let _ = Entity::new(0);
}
