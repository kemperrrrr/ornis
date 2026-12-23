//! 2D sprite animation probe: a looping frame clip played at two update rates,
//! a one-shot clip driven to its completion event, and a tween of position,
//! scale, rotation and opacity.
//!
//! Run from the workspace root:
//!   cargo run -p ornis-animation --example sprite_anim
//!
//! Prints the frame each rate lands on (they must agree), the completion
//! count and the tween's final value. No window: the animation primitives are
//! headless by design, the renderer binds their output.

use ornis_animation::{
    ClipEvent, Easing, MovieClip, MoviePlayer, PlayState, SpriteTransform, Tween,
};

/// Update rate of the fast loop, Hz.
const FAST_HZ: f32 = 60.0;
/// Update rate of the slow loop, Hz.
const SLOW_HZ: f32 = 30.0;
/// Update step of the fast loop.
const FAST_DT: f32 = 1.0 / FAST_HZ;
/// Update step of the slow loop.
const SLOW_DT: f32 = 1.0 / SLOW_HZ;
/// Seconds simulated before the two rates are compared (off a frame boundary).
const SECONDS: f32 = 0.55;
/// Duration of one clip frame.
const FRAME_SECONDS: f32 = 0.1;
/// Duration of the property tween.
const TWEEN_SECONDS: f32 = 0.5;
/// Frames of the looping clip.
const LOOP_FRAMES: u32 = 4;
/// Frames of the one-shot clip.
const ONCE_FRAMES: u32 = 3;
/// Safety cap of the one-shot loop (the clip lasts a fraction of it).
const MAX_SECONDS: f32 = 10.0;
/// End position of the tween.
const END_POSITION: [f32; 2] = [100.0, 50.0];
/// End scale of the tween.
const END_SCALE: [f32; 2] = [2.0, 2.0];
/// End rotation of the tween, radians.
const END_ROTATION: f32 = 1.0;

// qual:allow(complexity, error_handling) reason: "probe main: expect is the loud failure mode of a demo"
// qual:allow(iosp) reason: "probe main: simulate, assert and print are the demo script"
fn main() {
    let clip = MovieClip::from_indices(0..LOOP_FRAMES, FRAME_SECONDS, true).expect("clip");
    let mut fast = MoviePlayer::new();
    let mut slow = MoviePlayer::new();
    fast.play(clip.clone());
    slow.play(clip);
    let mut elapsed = 0.0;
    while elapsed < SECONDS {
        fast.advance(FAST_DT);
        elapsed += FAST_DT;
    }
    let mut elapsed = 0.0;
    while elapsed < SECONDS {
        slow.advance(SLOW_DT);
        elapsed += SLOW_DT;
    }
    println!("loop 60Hz -> frame {:?}", fast.atlas_index());
    println!("loop 30Hz -> frame {:?}", slow.atlas_index());
    assert_eq!(fast.atlas_index(), slow.atlas_index(), "rate independent");

    let once = MovieClip::from_indices(0..ONCE_FRAMES, FRAME_SECONDS, false).expect("clip");
    let mut once_player = MoviePlayer::new();
    once_player.play(once);
    let mut completions = 0;
    while once_player.time() < MAX_SECONDS {
        if once_player.advance(FAST_DT) == ClipEvent::Completed {
            completions += 1;
            break;
        }
    }
    println!(
        "once clip -> {:?} after {} completion(s)",
        once_player.state(),
        completions
    );
    assert_eq!(completions, 1);
    assert_eq!(once_player.state(), PlayState::Finished);

    let start = SpriteTransform::IDENTITY;
    let end = SpriteTransform {
        position: END_POSITION,
        scale: END_SCALE,
        rotation: END_ROTATION,
        opacity: 0.0,
    };
    let mut tween = Tween::new(start, end, TWEEN_SECONDS, Easing::EaseOutCubic).expect("tween");
    let mut finished = false;
    while !finished {
        finished = tween.advance(FAST_DT).finished;
    }
    let value = tween.value();
    println!("tween -> {value:?}");
    assert_eq!(value.position, END_POSITION);
    assert_eq!(value.scale, END_SCALE);
    assert_eq!(value.rotation, END_ROTATION);
    assert_eq!(value.opacity, 0.0);
    println!("PASS");
}
