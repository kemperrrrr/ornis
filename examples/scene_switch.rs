//! Scene switching demo (#502): smooth fade transitions between a menu scene,
//! a loading screen, and a gameplay scene, with persistent state across
//! transitions and automatic cleanup of the previous screen's entities.
//!
//! There is no native game UI in ornis yet, so the menu is a distinct 3D scene
//! (cool blue ambient + centerpiece spheres), the loading screen is a warm
//! amber scene, and the gameplay scene is a sunlit arena whose layout advances
//! using cross-level state kept in world resources.
//!
//! Press `Space` to switch screens at any time, or let the demo cycle
//! automatically every few seconds.
//!
//! Run with: `cargo run --example scene_switch` (`--frames N` exits after N
//! frames).

use glam::Vec3;
use ornis_app::{GameScreen, GameWorld, ScreenContext, StepLoader, Transition, TransitionPhase};
use ornis_assets::parse_scene_ron;
use ornis_assets::scene::Scene;
use ornis_core::{Degrees, KeyCode, Seconds};
use ornis_render::OrbitCamera;

const MENU_SCENE_RON: &str = r#"Scene(
    name: "menu",
    entities: [
        (
            name: "MenuCenter",
            transform: (translation: (0.0, 0.8, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 1.0, segments: 32, rings: 24),
            material: Metal(base_color: (0.25, 0.55, 0.95), roughness: 0.18),
        ),
        (
            name: "MenuAccentLeft",
            transform: (translation: (-2.2, 0.4, 0.5), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 0.45, segments: 24, rings: 16),
            material: Metal(base_color: (0.95, 0.78, 0.22), roughness: 0.25),
        ),
        (
            name: "MenuAccentRight",
            transform: (translation: (2.2, 0.4, -0.5), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 0.45, segments: 24, rings: 16),
            material: Metal(base_color: (0.95, 0.78, 0.22), roughness: 0.25),
        ),
    ],
    lights: [
        Directional(
            direction: (1.0, 1.0, 0.8),
            intensity: 0.75,
            color: (1.0, 1.0, 1.0),
        ),
    ],
    camera: (
        position: (0.0, 2.0, 6.0),
        target: (0.0, 0.5, 0.0),
        up: (0.0, 1.0, 0.0),
        fov: 45.0,
        near: 0.1,
        far: 100.0,
    ),
    ambient: (0.10, 0.10, 0.15),
)"#;

const LOADING_SCENE_RON: &str = r#"Scene(
    name: "loading",
    entities: [
        (
            name: "LoadingBeacon",
            transform: (translation: (0.0, 0.5, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 0.6, segments: 24, rings: 16),
            material: Metal(base_color: (0.98, 0.68, 0.15), roughness: 0.15),
        ),
    ],
    lights: [
        Directional(
            direction: (1.0, 1.0, 0.8),
            intensity: 0.75,
            color: (1.0, 1.0, 1.0),
        ),
    ],
    camera: (
        position: (0.0, 2.0, 6.0),
        target: (0.0, 0.5, 0.0),
        up: (0.0, 1.0, 0.0),
        fov: 45.0,
        near: 0.1,
        far: 100.0,
    ),
    ambient: (0.10, 0.10, 0.15),
)"#;

const GAME_SCENE_RON: &str = r#"Scene(
    name: "gameplay",
    entities: [
        (
            name: "PlayerOrb",
            transform: (translation: (-2.0, 0.7, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 0.75, segments: 32, rings: 24),
            material: Dielectric(base_color: (0.20, 0.82, 0.38), roughness: 0.35),
        ),
        (
            name: "ArenaPillar",
            transform: (translation: (0.0, 1.0, -1.2), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 1.0, segments: 32, rings: 24),
            material: Dielectric(base_color: (0.86, 0.32, 0.20), roughness: 0.45),
        ),
        (
            name: "GoalCrystal",
            transform: (translation: (2.3, 0.6, 0.6), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
            mesh: Sphere(radius: 0.55, segments: 24, rings: 16),
            material: Metal(base_color: (0.96, 0.85, 0.25), roughness: 0.12),
        ),
    ],
    lights: [
        Directional(
            direction: (1.0, 1.0, 0.8),
            intensity: 0.75,
            color: (1.0, 1.0, 1.0),
        ),
    ],
    camera: (
        position: (0.0, 2.0, 6.0),
        target: (0.0, 0.5, 0.0),
        up: (0.0, 1.0, 0.0),
        fov: 45.0,
        near: 0.1,
        far: 100.0,
    ),
    ambient: (0.10, 0.10, 0.15),
)"#;

/// Seconds without input after which the demo switches screens by itself.
const AUTO_SWITCH_SECONDS: f32 = 3.0;
/// Number of frames the demo loading screen stays visible.
const LOADING_FRAMES: u32 = 18;
/// Half-duration (seconds) of each fade-out / fade-in transition.
const FADE_HALF_DURATION_SECS: f32 = 0.45;
/// Camera eye position shared across the demo scenes.
const CAMERA_EYE: Vec3 = Vec3::new(0.0, 2.2, 6.2);
/// Camera look-at target shared across the demo scenes.
const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 0.6, 0.0);
/// Vertical field of view (degrees) of the demo camera.
const CAMERA_FOV_DEGREES: f32 = 45.0;

/// Cross-level state preserved across screen transitions.
#[derive(Debug, Clone, Copy)]
struct RunProgress {
    level: u32,
    visits: u32,
}

fn parse_demo_scene(ron: &str) -> Option<Scene> {
    parse_scene_ron(ron).ok()
}

/// Smooth fade used by every demo transition.
fn demo_fade() -> Transition {
    Transition::fade(Seconds::new(FADE_HALF_DURATION_SECS))
}

/// Edge detector for `Space` plus an unattended auto-switch timer.
#[derive(Default)]
struct SwitchTrigger {
    elapsed: f32,
    space_was_down: bool,
}

impl SwitchTrigger {
    /// Advances by `dt` and reports whether a switch should start now.
    fn fired(&mut self, ctx: &ScreenContext<'_>, dt: Seconds) -> bool {
        if ctx.transition_phase() != TransitionPhase::Idle {
            return false;
        }
        self.elapsed += dt.get();
        let space_down = ctx
            .input()
            .is_some_and(|input| input.keycode_down(KeyCode::Space));
        let pressed = space_down && !self.space_was_down;
        self.space_was_down = space_down;
        pressed || self.elapsed >= AUTO_SWITCH_SECONDS
    }
}

/// Starts the menu -> loading -> gameplay transition.
fn start_game(ctx: &mut ScreenContext<'_>) {
    let mut frames = 0u32;
    let loader = StepLoader::new(move || {
        frames += 1;
        (frames >= LOADING_FRAMES).then(PlayScreen::default)
    });
    ctx.switch_via_loading(LoadingScreen, loader, demo_fade());
}

/// Menu screen: cool blue studio scene, no native UI widgets.
#[derive(Default)]
struct MenuScreen {
    trigger: SwitchTrigger,
}

impl GameScreen for MenuScreen {
    fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
        if let Some(scene) = parse_demo_scene(MENU_SCENE_RON) {
            ctx.world_mut().replace_scene(&scene);
        }
    }

    fn on_update(&mut self, ctx: &mut ScreenContext<'_>, dt: Seconds) {
        if self.trigger.fired(ctx, dt) {
            start_game(ctx);
        }
    }
}

/// Lightweight loading screen displayed while the next gameplay scene loads.
struct LoadingScreen;

impl GameScreen for LoadingScreen {
    fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
        if let Some(scene) = parse_demo_scene(LOADING_SCENE_RON) {
            ctx.world_mut().replace_scene(&scene);
        }
    }
}

/// Gameplay screen: warm sunlit arena that tracks visits in persistent state.
#[derive(Default)]
struct PlayScreen {
    trigger: SwitchTrigger,
}

impl GameScreen for PlayScreen {
    fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
        if let Some(progress) = ctx.state_mut::<RunProgress>() {
            progress.visits += 1;
            progress.level += 1;
        } else {
            ctx.set_state(RunProgress {
                level: 1,
                visits: 1,
            });
        }
        if let Some(scene) = parse_demo_scene(GAME_SCENE_RON) {
            ctx.world_mut().replace_scene(&scene);
        }
    }

    fn on_update(&mut self, ctx: &mut ScreenContext<'_>, dt: Seconds) {
        if self.trigger.fired(ctx, dt) {
            ctx.switch_with(MenuScreen::default(), demo_fade());
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut world = GameWorld::new();
    world.set_title("Ornis — Scene Switch Demo (Space to switch)");
    world.spawn(
        OrbitCamera::looking_at(CAMERA_EYE, CAMERA_TARGET).with_fov(Degrees(CAMERA_FOV_DEGREES)),
    );
    world.set_screen(MenuScreen::default());
    ornis::run(world)
}
