//! Object-oriented game screen management, smooth transitions, and loading
//! screens over [`GameWorld`].
//!
//! Inspired by `Game.switchScene` (PD-classes / Pixel Dungeon) and Bevy's
//! state lifecycle, without tabular ECS boilerplate: each screen is a single
//! struct implementing [`GameScreen`].
//!
//! On screen exit, [`GameWorld::clear_scene`] despawns the scene lists,
//! synthetic `spawn_scene` roots, and every placed/hierarchy entity (with
//! `Transform`, `GlobalTransform`, `Name`, `Children`, or `ChildOf`) plus
//! `RenderLights`. Assets loaded via [`ScreenContext::load`] are reference-
//! counted: releasing them on exit frees screen-exclusive assets while keeping
//! assets still referenced globally or by another screen. Cross-level data
//! lives in world resources ([`ScreenContext::state`]), which screen exits
//! never touch.

use std::path::Path;

use ornis_assets::{Asset, AssetError, AssetId, Handle};
use ornis_core::{InputState, Seconds};
use ornis_gameplay::{Transition, TransitionMachine, TransitionPhase, TransitionStep};
use ornis_render::ScreenFade;

use crate::game_world::GameWorld;

pub use crate::screen_loader::{BackgroundLoader, LoadPoll, ReadyLoader, SceneLoader, StepLoader};

/// One game screen (main menu, active level, loading screen, game over).
///
/// Implement this trait on a plain struct holding the screen's own state:
///
/// - [`on_enter`](Self::on_enter) populates the world (models, lights, camera).
/// - [`on_update`](Self::on_update) runs once per frame and can request a
///   switch via [`ScreenContext::switch_to`], [`ScreenContext::switch_with`],
///   or [`ScreenContext::switch_via_loading`].
/// - [`on_exit`](Self::on_exit) runs just before all entities of this screen
///   are despawned and screen-scoped assets are unloaded.
pub trait GameScreen: Send + 'static {
    /// Called once when this screen becomes active.
    fn on_enter(&mut self, _ctx: &mut ScreenContext<'_>) {}

    /// Called once per frame while this screen is active.
    fn on_update(&mut self, _ctx: &mut ScreenContext<'_>, _dt: Seconds) {}

    /// Called once just before this screen's entities and assets are freed.
    ///
    /// Screen-switch requests issued inside `on_exit` are ignored (with a
    /// warning on stderr) because a transition out of this screen is already
    /// underway.
    fn on_exit(&mut self, _ctx: &mut ScreenContext<'_>) {}
}

/// Deferred screen-switch request recorded during [`GameScreen`] callbacks.
pub(crate) enum SwitchRequest {
    Direct {
        next: Box<dyn GameScreen>,
        transition: Transition,
    },
    ViaLoading {
        loading: Box<dyn GameScreen>,
        loader: Box<dyn SceneLoader>,
        transition: Transition,
    },
}

/// Per-callback handle handed to [`GameScreen`] methods.
///
/// Gives direct access to [`GameWorld`], [`InputState`], screen-scoped asset
/// loading, cross-level state kept in world resources, and screen-switch
/// requests.
pub struct ScreenContext<'a> {
    world: &'a mut GameWorld,
    screen_assets: &'a mut Vec<AssetId>,
    queued: &'a mut Option<SwitchRequest>,
    phase: TransitionPhase,
}

impl<'a> ScreenContext<'a> {
    /// Shared reference to the active [`GameWorld`].
    #[must_use]
    pub fn world(&self) -> &GameWorld {
        self.world
    }

    /// Mutable reference to the active [`GameWorld`] for spawning entities,
    /// configuring lighting, cameras, and animations.
    pub fn world_mut(&mut self) -> &mut GameWorld {
        self.world
    }

    /// Current per-frame [`InputState`], if present on the world.
    #[must_use]
    pub fn input(&self) -> Option<&InputState> {
        self.world.engine().world().resources().get::<InputState>()
    }

    /// Loads an asset and binds one reference to the current screen.
    ///
    /// When this screen exits, one reference is released from
    /// [`GameWorld::assets_mut`]; the asset is unloaded only if no global
    /// (`world.load(...)`) or other-screen reference remains.
    ///
    /// # Errors
    ///
    /// Forwards any [`AssetError`] from [`GameWorld::load`].
    pub fn load<A: Asset>(&mut self, path: impl AsRef<Path>) -> Result<Handle<A>, AssetError> {
        let handle = self.world.load::<A>(path)?;
        self.screen_assets.push(handle.id());
        Ok(handle)
    }

    /// Registers an already-loaded [`AssetId`] to be unloaded automatically
    /// when the current screen exits.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn track_asset(&mut self, id: AssetId) {
        self.screen_assets.push(id);
    }

    /// Reads state of type `T` preserved across screen transitions.
    ///
    /// Cross-level state is a world resource: unlike the screen's entities
    /// and screen-scoped assets it is not removed when a screen exits.
    #[must_use]
    pub fn state<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.world.engine().world().resources().get::<T>()
    }

    /// Mutable access to state of type `T` preserved across transitions.
    pub fn state_mut<T: Send + Sync + 'static>(&mut self) -> Option<&mut T> {
        self.world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .get_mut::<T>()
    }

    /// Stores `value` as the cross-level state of its type, returning the
    /// previous value of that type.
    pub fn set_state<T: Send + Sync + 'static>(&mut self, value: T) -> Option<T> {
        self.world.engine_mut().world_mut().insert(value)
    }

    /// Requests an immediate switch to `next` with no fade.
    // qual:api — public screen-switching API; in-tree callers are tests or examples.
    pub fn switch_to(&mut self, next: impl GameScreen) {
        self.switch_with(next, Transition::Instant);
    }

    /// Requests a switch to `next` using `transition` (e.g. smooth fade).
    pub fn switch_with(&mut self, next: impl GameScreen, transition: Transition) {
        *self.queued = Some(SwitchRequest::Direct {
            next: Box::new(next),
            transition,
        });
    }

    /// Requests a transition through `loading` while `loader` produces the
    /// next screen.
    pub fn switch_via_loading(
        &mut self,
        loading: impl GameScreen,
        loader: impl SceneLoader,
        transition: Transition,
    ) {
        *self.queued = Some(SwitchRequest::ViaLoading {
            loading: Box::new(loading),
            loader: Box::new(loader),
            transition,
        });
    }

    /// Current transition phase.
    #[must_use]
    pub fn transition_phase(&self) -> TransitionPhase {
        self.phase
    }

    /// Whether a screen transition is currently active.
    #[must_use]
    pub fn is_transitioning(&self) -> bool {
        !matches!(self.phase, TransitionPhase::Idle)
    }
}

/// Owns the active [`GameScreen`], its screen-scoped assets, persistent state,
/// and the [`TransitionMachine`].
pub(crate) struct ScreenDirector {
    active: Option<Box<dyn GameScreen>>,
    screen_assets: Vec<AssetId>,
    machine: TransitionMachine,
    pending_loading: Option<Box<dyn GameScreen>>,
    pending_loader: Option<Box<dyn SceneLoader>>,
    pending_next: Option<Box<dyn GameScreen>>,
    queued: Option<SwitchRequest>,
    last_load_error: Option<String>,
}

impl ScreenDirector {
    pub(crate) fn new() -> Self {
        Self {
            active: None,
            screen_assets: Vec::new(),
            machine: TransitionMachine::new(),
            pending_loading: None,
            pending_loader: None,
            pending_next: None,
            queued: None,
            last_load_error: None,
        }
    }

    pub(crate) fn last_load_error(&self) -> Option<&str> {
        self.last_load_error.as_deref()
    }

    pub(crate) fn transition_phase(&self) -> TransitionPhase {
        self.machine.phase()
    }

    pub(crate) fn is_transitioning(&self) -> bool {
        self.machine.is_active()
    }

    /// Immediately replaces the active screen without fade.
    pub(crate) fn set_initial(&mut self, world: &mut GameWorld, screen: Box<dyn GameScreen>) {
        self.machine = TransitionMachine::new();
        self.pending_loading = None;
        self.pending_loader = None;
        self.pending_next = None;
        self.queued = None;
        self.last_load_error = None;
        #[cfg(not(target_arch = "wasm32"))]
        crate::calibration_boot::end_loading();
        self.exit_active(world);
        self.enter_screen(world, screen);
        world.set_screen_fade(ScreenFade::OFF);
    }

    pub(crate) fn queue(&mut self, request: SwitchRequest) {
        self.queued = Some(request);
    }

    /// Advances transitions and ticks the active screen for one frame.
    pub(crate) fn step(&mut self, world: &mut GameWorld, dt: Seconds) {
        if !self.machine.is_active()
            && let Some(request) = self.queued.take()
        {
            self.start_request(request);
        }

        match self.machine.advance(dt) {
            TransitionStep::SwapToLoading => {
                self.exit_active(world);
                if let Some(loading) = self.pending_loading.take() {
                    self.enter_screen(world, loading);
                    #[cfg(not(target_arch = "wasm32"))]
                    crate::calibration_boot::begin_loading();
                }
            }
            TransitionStep::PollLoader => {
                #[cfg(not(target_arch = "wasm32"))]
                crate::calibration_boot::poll_loading();
                let poll = self
                    .pending_loader
                    .as_mut()
                    .map_or(LoadPoll::Pending, |loader| loader.poll());
                match poll {
                    LoadPoll::Pending => {}
                    LoadPoll::Ready(next) => {
                        #[cfg(not(target_arch = "wasm32"))]
                        crate::calibration_boot::end_loading();
                        self.pending_loader = None;
                        self.machine.finish_loading();
                        self.exit_active(world);
                        self.enter_screen(world, next);
                    }
                    LoadPoll::Failed(reason) => {
                        #[cfg(not(target_arch = "wasm32"))]
                        crate::calibration_boot::end_loading();
                        self.pending_loader = None;
                        self.machine.abort_loading();
                        eprintln!("screen loader failed: {reason}");
                        self.last_load_error = Some(reason);
                    }
                }
            }
            TransitionStep::SwapToNext => {
                self.exit_active(world);
                if let Some(next) = self.pending_next.take() {
                    self.enter_screen(world, next);
                }
            }
            TransitionStep::None | TransitionStep::Completed => {}
        }

        self.sync_fade(world);

        // Tick the active screen unless we are mid-fade-out of an outgoing screen.
        if self.machine.phase() != TransitionPhase::FadingOut {
            if let Some(mut screen) = self.active.take() {
                let phase = self.machine.phase();
                let mut ctx = ScreenContext {
                    world,
                    screen_assets: &mut self.screen_assets,
                    queued: &mut self.queued,
                    phase,
                };
                screen.on_update(&mut ctx, dt);
                self.active = Some(screen);
            }
            if !self.machine.is_active()
                && let Some(request) = self.queued.take()
            {
                self.start_request(request);
                self.sync_fade(world);
            }
        }
    }

    fn start_request(&mut self, request: SwitchRequest) {
        self.last_load_error = None;
        match request {
            SwitchRequest::Direct { next, transition } => {
                self.pending_loading = None;
                self.pending_loader = None;
                self.pending_next = Some(next);
                self.machine.begin(transition, false);
            }
            SwitchRequest::ViaLoading {
                loading,
                loader,
                transition,
            } => {
                self.pending_loading = Some(loading);
                self.pending_loader = Some(loader);
                self.pending_next = None;
                self.machine.begin(transition, true);
            }
        }
    }

    fn exit_active(&mut self, world: &mut GameWorld) {
        if let Some(mut screen) = self.active.take() {
            let mut ignored_queue = None;
            let mut ctx = ScreenContext {
                world,
                screen_assets: &mut self.screen_assets,
                queued: &mut ignored_queue,
                phase: self.machine.phase(),
            };
            screen.on_exit(&mut ctx);
            if ignored_queue.is_some() {
                eprintln!(
                    "GameScreen::on_exit: screen-switch request ignored while a transition is already underway"
                );
            }
            drop(screen);
            world.clear_scene();
            let ids = std::mem::take(&mut self.screen_assets);
            world.unload_assets(&ids);
        }
    }

    fn enter_screen(&mut self, world: &mut GameWorld, mut screen: Box<dyn GameScreen>) {
        let phase = self.machine.phase();
        let mut ctx = ScreenContext {
            world,
            screen_assets: &mut self.screen_assets,
            queued: &mut self.queued,
            phase,
        };
        screen.on_enter(&mut ctx);
        self.active = Some(screen);
    }

    fn sync_fade(&self, world: &mut GameWorld) {
        let alpha = self.machine.fade_alpha();
        let fade = if alpha.get() > 0.0 {
            ScreenFade::new(self.machine.fade_color().to_array(), alpha)
        } else {
            ScreenFade::OFF
        };
        world.set_screen_fade(fade);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use ornis_assets::parse_scene_ron;
    use ornis_assets::scene::Scene;
    use ornis_core::{Clamped01, Color, Entity, Seconds};

    use super::*;

    const MENU_SCENE_RON: &str = r#"Scene(
        name: "menu",
        entities: [
            (
                name: "MenuOrb",
                transform: (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                mesh: Sphere(radius: 1.0, segments: 12, rings: 8),
                material: Dielectric(base_color: (0.2, 0.4, 0.9), roughness: 0.3),
            ),
        ],
        lights: [
            Directional(
                direction: (1.0, 1.0, 1.0),
                intensity: 0.7,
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
        name: "game",
        entities: [
            (
                name: "Hero",
                transform: (translation: (-1.5, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                mesh: Sphere(radius: 1.0, segments: 12, rings: 8),
                material: Dielectric(base_color: (0.9, 0.3, 0.2), roughness: 0.4),
            ),
            (
                name: "Goal",
                transform: (translation: (1.5, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (1.0, 1.0, 1.0)),
                mesh: Sphere(radius: 0.6, segments: 12, rings: 8),
                material: Metal(base_color: (0.9, 0.8, 0.2), roughness: 0.2),
            ),
        ],
        lights: [
            Directional(
                direction: (1.0, 1.0, 1.0),
                intensity: 0.7,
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
                name: "Spinner",
                transform: (translation: (0.0, 0.0, 0.0), rotation: (0.0, 0.0, 0.0, 1.0), scale: (0.5, 0.5, 0.5)),
                mesh: Sphere(radius: 0.5, segments: 12, rings: 8),
                material: Metal(base_color: (0.95, 0.7, 0.2), roughness: 0.2),
            ),
        ],
        lights: [
            Directional(
                direction: (1.0, 1.0, 1.0),
                intensity: 0.7,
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

    fn parse_scene(ron: &str) -> Scene {
        parse_scene_ron(ron).expect("test RON scene must parse")
    }

    struct RecordingScreen {
        name: &'static str,
        ron: &'static str,
        events: Arc<Mutex<Vec<String>>>,
        spawned: Arc<Mutex<Vec<Entity>>>,
        track_asset_id: Option<Arc<Mutex<Option<AssetId>>>>,
    }

    impl GameScreen for RecordingScreen {
        fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
            self.events
                .lock()
                .expect("events lock")
                .push(format!("enter:{}", self.name));
            let scene = parse_scene(self.ron);
            if let Some(slot) = &self.track_asset_id {
                let id = ctx
                    .world_mut()
                    .assets_mut()
                    .load_scene_ron(self.ron)
                    .expect("load_scene_ron");
                ctx.track_asset(id);
                *slot.lock().expect("asset slot") = Some(id);
            }
            ctx.world_mut().replace_scene(&scene);
            ctx.world_mut()
                .set_ambient(Color::linear_rgb(0.1, 0.1, 0.1));
            *self.spawned.lock().expect("spawned lock") = ctx.world().entities().to_vec();
        }

        fn on_update(&mut self, _ctx: &mut ScreenContext<'_>, _dt: Seconds) {
            self.events
                .lock()
                .expect("events lock")
                .push(format!("update:{}", self.name));
        }

        fn on_exit(&mut self, _ctx: &mut ScreenContext<'_>) {
            self.events
                .lock()
                .expect("events lock")
                .push(format!("exit:{}", self.name));
        }
    }

    #[test]
    fn instant_switch_despawns_previous_entities_and_unloads_screen_assets() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let menu_entities = Arc::new(Mutex::new(Vec::new()));
        let game_entities = Arc::new(Mutex::new(Vec::new()));
        let menu_asset = Arc::new(Mutex::new(None));

        let mut world = GameWorld::new();
        world.set_screen(RecordingScreen {
            name: "menu",
            ron: MENU_SCENE_RON,
            events: Arc::clone(&events),
            spawned: Arc::clone(&menu_entities),
            track_asset_id: Some(Arc::clone(&menu_asset)),
        });

        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.screen_fade(), ScreenFade::OFF);
        let old_entities = menu_entities.lock().expect("menu entities").clone();
        assert_eq!(old_entities.len(), 1);
        let old_asset_id = menu_asset
            .lock()
            .expect("menu asset")
            .expect("tracked asset");
        assert!(world.assets().contains(old_asset_id));

        world.switch_screen(
            RecordingScreen {
                name: "game",
                ron: GAME_SCENE_RON,
                events: Arc::clone(&events),
                spawned: Arc::clone(&game_entities),
                track_asset_id: None,
            },
            Transition::Instant,
        );
        world.frame(0.016);

        // Every entity from the previous screen must be dead.
        let store = world.engine().world().store().expect("store");
        for entity in &old_entities {
            assert!(
                !store.is_alive(*entity),
                "previous screen entity {entity:?} leaked"
            );
        }
        // Screen-scoped asset from menu must be unloaded.
        assert!(!world.assets().contains(old_asset_id));
        // New screen entities are live.
        assert_eq!(world.entity_count(), 2);
        for entity in game_entities.lock().expect("game entities").iter() {
            assert!(store.is_alive(*entity));
        }
        assert_eq!(world.screen_fade(), ScreenFade::OFF);

        let log = events.lock().expect("events").clone();
        assert_eq!(
            log,
            vec!["enter:menu", "exit:menu", "enter:game", "update:game"]
        );
    }

    #[test]
    fn switch_despawns_entities_spawned_outside_the_scene_list() {
        struct SpawnOnlyScreen {
            spawned: Arc<Mutex<Vec<Entity>>>,
        }

        impl GameScreen for SpawnOnlyScreen {
            fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
                // Direct store spawns (like `spawn(ModelSpawn)` /
                // `spawn_scene`) never enter the scene entity list.
                let store = ctx
                    .world_mut()
                    .engine_mut()
                    .world_mut()
                    .store_mut()
                    .expect("store");
                let root = store.create_entity();
                store.insert(root, ornis_core::Transform::default());
                let child = store.create_entity();
                store.insert(child, ornis_core::Name("child".to_owned()));
                ornis_core::set_parent(store, child, root).expect("parent");
                *self.spawned.lock().expect("spawned") = vec![root, child];
            }
        }

        struct EmptyScreen;
        impl GameScreen for EmptyScreen {}

        let spawned = Arc::new(Mutex::new(Vec::new()));
        let mut world = GameWorld::new();
        world.set_screen(SpawnOnlyScreen {
            spawned: Arc::clone(&spawned),
        });
        let handles = spawned.lock().expect("spawned").clone();
        assert_eq!(handles.len(), 2);
        assert_eq!(world.entity_count(), 0, "not tracked in the scene list");

        world.switch_screen(EmptyScreen, Transition::Instant);
        world.frame(0.016);

        let store = world.engine().world().store().expect("store");
        for entity in &handles {
            assert!(
                !store.is_alive(*entity),
                "spawned entity {entity:?} leaked across the switch"
            );
        }
    }

    #[test]
    fn fade_transition_ramps_alpha_swaps_and_returns_to_off() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let menu_entities = Arc::new(Mutex::new(Vec::new()));
        let game_entities = Arc::new(Mutex::new(Vec::new()));

        let mut world = GameWorld::new();
        world.set_screen(RecordingScreen {
            name: "menu",
            ron: MENU_SCENE_RON,
            events: Arc::clone(&events),
            spawned: Arc::clone(&menu_entities),
            track_asset_id: None,
        });
        let old_entities = menu_entities.lock().expect("menu").clone();

        world.switch_screen(
            RecordingScreen {
                name: "game",
                ron: GAME_SCENE_RON,
                events: Arc::clone(&events),
                spawned: Arc::clone(&game_entities),
                track_asset_id: None,
            },
            Transition::fade(Seconds::new(0.4)),
        );

        // Mid fade-out: old screen still present, fade alpha at 0.5.
        world.frame(0.2);
        assert_eq!(world.transition_phase(), TransitionPhase::FadingOut);
        assert!((world.screen_fade().alpha.get() - 0.5).abs() < 1e-5);
        assert_eq!(world.entity_count(), 1);

        // Complete fade-out: swaps screens at full opacity.
        world.frame(0.2);
        assert_eq!(world.transition_phase(), TransitionPhase::FadingIn);
        assert_eq!(world.screen_fade().alpha, Clamped01::ONE);
        assert_eq!(world.entity_count(), 2);
        let store = world.engine().world().store().expect("store");
        for entity in &old_entities {
            assert!(!store.is_alive(*entity));
        }

        // Mid fade-in.
        world.frame(0.2);
        assert!((world.screen_fade().alpha.get() - 0.5).abs() < 1e-5);

        // Complete fade-in: back to Idle with fade strictly OFF.
        world.frame(0.2);
        assert_eq!(world.transition_phase(), TransitionPhase::Idle);
        assert_eq!(world.screen_fade(), ScreenFade::OFF);
        assert!(!world.is_transitioning());
    }

    #[test]
    fn loading_screen_and_persistent_state_work_across_transitions() {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        struct RunProgress {
            level: u32,
            score: u32,
        }

        struct LevelScreen {
            level_ron: &'static str,
            increment_level: bool,
        }

        impl GameScreen for LevelScreen {
            fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
                ctx.world_mut().replace_scene(&parse_scene(self.level_ron));
                if self.increment_level
                    && let Some(p) = ctx.state_mut::<RunProgress>()
                {
                    p.level += 1;
                    p.score += 100;
                }
            }
        }

        let loading_entities = Arc::new(Mutex::new(Vec::new()));
        let events = Arc::new(Mutex::new(Vec::new()));

        let mut world = GameWorld::new();
        world.save_state(RunProgress { level: 1, score: 0 });
        world.set_screen(LevelScreen {
            level_ron: MENU_SCENE_RON,
            increment_level: false,
        });
        let menu_entities = world.entities().to_vec();

        let mut polls = 0u32;
        let loader = StepLoader::new(move || {
            polls += 1;
            (polls >= 3).then_some(LevelScreen {
                level_ron: GAME_SCENE_RON,
                increment_level: true,
            })
        });

        world.switch_screen_via_loading(
            RecordingScreen {
                name: "loading",
                ron: LOADING_SCENE_RON,
                events: Arc::clone(&events),
                spawned: Arc::clone(&loading_entities),
                track_asset_id: None,
            },
            loader,
            Transition::fade(Seconds::new(0.2)),
        );

        // Fade out menu -> enter loading screen.
        world.frame(0.25);
        assert_eq!(world.transition_phase(), TransitionPhase::Loading);
        assert_eq!(world.entity_count(), 1);
        let store = world.engine().world().store().expect("store");
        for entity in &menu_entities {
            assert!(
                !store.is_alive(*entity),
                "menu entity must be despawned on loading"
            );
        }
        let spinner_entities = loading_entities.lock().expect("loading").clone();
        assert_eq!(spinner_entities.len(), 1);

        // Polls 1 and 2 keep loading screen active.
        world.frame(0.016);
        world.frame(0.016);
        assert_eq!(world.transition_phase(), TransitionPhase::Loading);

        // Poll 3 completes loading -> loading screen exits & despawns, game screen enters.
        world.frame(0.016);
        assert_eq!(world.transition_phase(), TransitionPhase::FadingIn);
        assert_eq!(world.entity_count(), 2);
        let store = world.engine().world().store().expect("store");
        for entity in &spinner_entities {
            assert!(!store.is_alive(*entity), "loading entity must be despawned");
        }

        // Complete fade-in.
        world.frame(0.25);
        assert_eq!(world.transition_phase(), TransitionPhase::Idle);
        assert_eq!(world.screen_fade(), ScreenFade::OFF);

        // Persistent state survived menu -> loading -> game.
        assert_eq!(
            world.saved_state::<RunProgress>(),
            Some(&RunProgress {
                level: 2,
                score: 100
            })
        );
    }

    #[test]
    fn background_loader_completes_transition() {
        struct EmptyScreen;
        impl GameScreen for EmptyScreen {}

        let mut world = GameWorld::new();
        world.set_screen(EmptyScreen);
        let loader = BackgroundLoader::spawn(|| EmptyScreen);
        world.switch_screen_via_loading(EmptyScreen, loader, Transition::Instant);
        // First frame enters Loading.
        world.frame(0.016);
        // Poll until background thread delivers the screen.
        for _ in 0..200 {
            world.frame(0.016);
            if !world.is_transitioning() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(world.transition_phase(), TransitionPhase::Idle);
        assert_eq!(world.screen_fade(), ScreenFade::OFF);
    }

    #[test]
    fn switch_despawns_synthetic_spawn_scene_root() {
        let dir = std::env::temp_dir().join(format!("ornis_b1_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("b1_spawn.scene.ron");
        std::fs::write(&path, MENU_SCENE_RON).expect("write temp scene");

        struct SpawnSceneScreen {
            path: std::path::PathBuf,
            root: Arc<Mutex<Option<ornis_core::Entity>>>,
        }
        impl GameScreen for SpawnSceneScreen {
            fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
                let handle = ctx.load::<Scene>(&self.path).expect("load scene");
                let root = ctx.world_mut().spawn_scene(&handle).expect("spawn_scene");
                *self.root.lock().expect("root lock") = Some(root);
            }
        }
        struct EmptyScreen;
        impl GameScreen for EmptyScreen {}

        let root_slot = Arc::new(Mutex::new(None));
        let mut world = GameWorld::new();
        world.set_screen(SpawnSceneScreen {
            path: path.clone(),
            root: Arc::clone(&root_slot),
        });
        let root = root_slot.lock().expect("root lock").expect("root spawned");
        assert!(
            world
                .engine()
                .world()
                .store()
                .expect("store")
                .is_alive(root)
        );

        world.switch_screen(EmptyScreen, Transition::Instant);
        world.frame_secs(Seconds::new(0.016));

        let store = world.engine().world().store().expect("store");
        assert!(
            !store.is_alive(root),
            "synthetic spawn_scene root must be despawned"
        );
        assert_eq!(
            store
                .read_lane::<ornis_core::Transform>()
                .map_or(0, |l| l.entities.len()),
            0
        );
        assert_eq!(
            store
                .read_lane::<ornis_core::Children>()
                .map_or(0, |l| l.entities.len()),
            0
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shared_global_and_screen_to_screen_assets_survive_exit_until_last_owner() {
        let dir = std::env::temp_dir().join(format!("ornis_b2_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let global_path = dir.join("shared_global.scene.ron");
        let handoff_path = dir.join("shared_handoff.scene.ron");
        std::fs::write(&global_path, MENU_SCENE_RON).expect("write global scene");
        std::fs::write(&handoff_path, GAME_SCENE_RON).expect("write handoff scene");

        struct LoaderScreen {
            paths: Vec<std::path::PathBuf>,
        }
        impl GameScreen for LoaderScreen {
            fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
                for p in &self.paths {
                    let _ = ctx.load::<Scene>(p).expect("screen load");
                }
            }
        }
        struct EmptyScreen;
        impl GameScreen for EmptyScreen {}

        let mut world = GameWorld::new();
        // 1) Global asset loaded outside any screen.
        let global_handle = world
            .assets_mut()
            .load::<Scene>(&global_path)
            .expect("global load");

        // Screen A loads both the global asset and a handoff asset.
        world.set_screen(LoaderScreen {
            paths: vec![global_path.clone(), handoff_path.clone()],
        });
        assert!(world.assets().contains_path(&global_path));
        assert!(world.assets().contains_path(&handoff_path));

        // Preload handoff asset for Screen B before Screen A exits.
        let handoff_handle = world
            .assets_mut()
            .load::<Scene>(&handoff_path)
            .expect("preload");
        struct ScreenB {
            handoff_id: AssetId,
        }
        impl GameScreen for ScreenB {
            fn on_enter(&mut self, ctx: &mut ScreenContext<'_>) {
                ctx.track_asset(self.handoff_id);
            }
        }

        // Switch A -> B: A releases its refs; global and handoff stay alive.
        world.switch_screen(
            ScreenB {
                handoff_id: handoff_handle.id(),
            },
            Transition::Instant,
        );
        world.frame_secs(Seconds::new(0.016));
        assert!(
            world.assets().get(&global_handle).is_some(),
            "global asset must survive A exit"
        );
        assert!(
            world.assets().get(&handoff_handle).is_some(),
            "handoff asset must survive A exit"
        );

        // Switch B -> Empty: B releases handoff ref -> handoff unloaded, global still alive.
        world.switch_screen(EmptyScreen, Transition::Instant);
        world.frame_secs(Seconds::new(0.016));
        assert!(
            world.assets().get(&global_handle).is_some(),
            "global asset must still be alive"
        );
        assert!(
            world.assets().get(&handoff_handle).is_none(),
            "handoff asset unloaded after last owner exits"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn background_loader_disconnected_worker_does_not_hang() {
        struct LoadingStub;
        impl GameScreen for LoadingStub {}
        struct NextStub;
        impl GameScreen for NextStub {}

        let mut world = GameWorld::new();
        world.set_screen(LoadingStub);
        let loader = BackgroundLoader::spawn::<_, NextStub>(|| {
            panic!("simulated worker failure");
        });
        world.switch_screen_via_loading(LoadingStub, loader, Transition::Instant);
        // Step frames until the worker thread panics and disconnects.
        for _ in 0..200 {
            world.frame_secs(Seconds::new(0.016));
            if world.last_load_error().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            world.last_load_error().is_some(),
            "loader failure must be reported"
        );
        assert_eq!(world.transition_phase(), TransitionPhase::Idle);
        assert_eq!(world.screen_fade(), ScreenFade::OFF);
    }

    #[test]
    fn switch_request_inside_on_exit_is_ignored_without_overriding_target() {
        let entered = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        struct HijackOnExit {
            entered: Arc<Mutex<Vec<&'static str>>>,
        }
        struct RealTarget {
            entered: Arc<Mutex<Vec<&'static str>>>,
        }
        struct HijackTarget {
            entered: Arc<Mutex<Vec<&'static str>>>,
        }
        impl GameScreen for HijackOnExit {
            fn on_exit(&mut self, ctx: &mut ScreenContext<'_>) {
                ctx.switch_to(HijackTarget {
                    entered: Arc::clone(&self.entered),
                });
            }
        }
        impl GameScreen for RealTarget {
            fn on_enter(&mut self, _ctx: &mut ScreenContext<'_>) {
                self.entered.lock().expect("lock").push("real");
            }
        }
        impl GameScreen for HijackTarget {
            fn on_enter(&mut self, _ctx: &mut ScreenContext<'_>) {
                self.entered.lock().expect("lock").push("hijack");
            }
        }

        let mut world = GameWorld::new();
        world.set_screen(HijackOnExit {
            entered: Arc::clone(&entered),
        });
        world.switch_screen(
            RealTarget {
                entered: Arc::clone(&entered),
            },
            Transition::Instant,
        );
        world.frame_secs(Seconds::new(0.016));
        world.frame_secs(Seconds::new(0.016));
        assert_eq!(*entered.lock().expect("lock"), vec!["real"]);
    }
}
