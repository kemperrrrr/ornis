//! Loaders that produce the next [`GameScreen`] behind a loading screen.

use super::screen::GameScreen;

/// Produces the next [`GameScreen`] for a loading-screen transition.
///
/// Polled once per frame while the loading screen is active. Use
/// [`BackgroundLoader::spawn`] for worker-thread loading on native targets or
/// [`StepLoader::new`] for incremental / deterministic loading.
pub trait SceneLoader: Send + 'static {
    /// Advances loading and returns `Some(screen)` when the next screen is
    /// ready to enter.
    fn poll(&mut self) -> Option<Box<dyn GameScreen>>;
}

/// A [`SceneLoader`] whose screen is already constructed.
pub struct ReadyLoader {
    screen: Option<Box<dyn GameScreen>>,
}

impl ReadyLoader {
    /// Wraps an already-built screen so it resolves on the first poll.
    #[must_use]
    pub fn new(screen: impl GameScreen) -> Self {
        Self {
            screen: Some(Box::new(screen)),
        }
    }
}

impl SceneLoader for ReadyLoader {
    fn poll(&mut self) -> Option<Box<dyn GameScreen>> {
        self.screen.take()
    }
}

/// Closure-backed [`SceneLoader`] polled once per frame.
///
/// Useful for incremental frame-sliced loading, wasm32 hosts, and
/// deterministic tests.
pub struct StepLoader<F> {
    poll_fn: F,
}

impl<F, S> StepLoader<F>
where
    F: FnMut() -> Option<S> + Send + 'static,
    S: GameScreen,
{
    /// Creates a loader driven by `poll_fn`.
    #[must_use]
    pub fn new(poll_fn: F) -> Self {
        Self { poll_fn }
    }
}

impl<F, S> SceneLoader for StepLoader<F>
where
    F: FnMut() -> Option<S> + Send + 'static,
    S: GameScreen,
{
    fn poll(&mut self) -> Option<Box<dyn GameScreen>> {
        (self.poll_fn)().map(|screen| Box::new(screen) as Box<dyn GameScreen>)
    }
}

/// Worker-thread [`SceneLoader`] that builds the next screen off the main
/// thread on native targets (and executes on first poll on `wasm32`).
pub struct BackgroundLoader {
    #[cfg(not(target_arch = "wasm32"))]
    rx: crossbeam_channel::Receiver<Box<dyn GameScreen>>,
    #[cfg(target_arch = "wasm32")]
    task: Option<Box<dyn FnOnce() -> Box<dyn GameScreen> + Send>>,
}

impl BackgroundLoader {
    /// Spawns `work` to construct the next screen while the loading screen
    /// stays responsive.
    #[must_use]
    pub fn spawn<F, S>(work: F) -> Self
    where
        F: FnOnce() -> S + Send + 'static,
        S: GameScreen,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx) = crossbeam_channel::bounded(1);
            std::thread::spawn(move || {
                let screen: Box<dyn GameScreen> = Box::new(work());
                let _ = tx.send(screen);
            });
            Self { rx }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                task: Some(Box::new(move || Box::new(work()) as Box<dyn GameScreen>)),
            }
        }
    }
}

impl SceneLoader for BackgroundLoader {
    fn poll(&mut self) -> Option<Box<dyn GameScreen>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.rx.try_recv().ok()
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.task.take().map(|f| f())
        }
    }
}
