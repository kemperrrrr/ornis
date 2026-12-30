//! Loaders that produce the next [`GameScreen`] behind a loading screen.

use super::screen::GameScreen;

/// Outcome of polling a [`SceneLoader`] on a single frame.
pub enum LoadPoll {
    /// Loading is still in progress; keep showing the loading screen.
    Pending,
    /// The next screen is ready to enter.
    Ready(Box<dyn GameScreen>),
    /// Loading failed (e.g. a worker thread panicked or dropped its channel).
    Failed(String),
}

/// Produces the next [`GameScreen`] for a loading-screen transition.
///
/// Polled once per frame while the loading screen is active. Use
/// [`BackgroundLoader::spawn`] for worker-thread loading on native targets or
/// [`StepLoader::new`] for incremental / deterministic loading.
pub trait SceneLoader: Send + 'static {
    /// Advances loading and returns [`LoadPoll::Ready`] when the next screen
    /// is ready, [`LoadPoll::Pending`] while still loading, or
    /// [`LoadPoll::Failed`] if loading cannot complete.
    fn poll(&mut self) -> LoadPoll;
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
    fn poll(&mut self) -> LoadPoll {
        match self.screen.take() {
            Some(screen) => LoadPoll::Ready(screen),
            None => LoadPoll::Failed("ReadyLoader was already consumed".to_owned()),
        }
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
    fn poll(&mut self) -> LoadPoll {
        match (self.poll_fn)() {
            Some(screen) => LoadPoll::Ready(Box::new(screen)),
            None => LoadPoll::Pending,
        }
    }
}

/// Worker-thread [`SceneLoader`] that builds the next screen off the main
/// thread on native targets (and executes on first poll on `wasm32`).
///
/// If the worker thread panics or drops the channel before sending a screen,
/// [`SceneLoader::poll`] returns [`LoadPoll::Failed`] so the loading screen
/// never hangs indefinitely.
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
    fn poll(&mut self) -> LoadPoll {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match self.rx.try_recv() {
                Ok(screen) => LoadPoll::Ready(screen),
                Err(crossbeam_channel::TryRecvError::Empty) => LoadPoll::Pending,
                Err(crossbeam_channel::TryRecvError::Disconnected) => LoadPoll::Failed(
                    "background loader worker disconnected before producing a screen".to_owned(),
                ),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            match self.task.take() {
                Some(f) => LoadPoll::Ready(f()),
                None => LoadPoll::Failed("BackgroundLoader task already consumed".to_owned()),
            }
        }
    }
}
