//! ECS-driven audio engine bridging the world and the platform backend.
//!
//! [`AudioEngine`] owns the clip registry and the active-source map. Each
//! [`step`](AudioEngine::step) scans entities carrying an [`AudioSource`],
//! submits a mix input once for every source newly entering
//! [`AudioState::Playing`] (spatial parameters derived relative to the
//! listener), forwards live [`AudioSource::pitch`] changes to the active
//! voice and untracks paused, stopped or despawned entities. Clip
//! registration ids are never reused.

use std::collections::HashMap;

use glam::Vec3;
use ornis_core::{Entity, SmartStore};
use ornis_gameplay::Position;

use crate::backend::{AudioBackend, AudioBackendTrait};
use crate::source::{
    AudioClip, AudioSource, AudioState, ClipId, MixInput, SpatialParams, VoiceId, normalize_pitch,
};

/// Listener distance below which azimuth is treated as undefined (m).
const SPATIAL_NEAR_EPS: f32 = 0.001;

/// Live voice state tracked per playing entity for change detection.
struct ActivePlayback {
    voice: VoiceId,
    pitch: f32,
}

/// Bridges the ECS world and the audio backend.
///
/// Each [`step`](AudioEngine::step) scans every entity carrying an
/// [`AudioSource`]: entities newly marked [`AudioState::Playing`] get their
/// mix input (with spatial parameters derived relative to the listener)
/// submitted to the backend once, then tracked as active; active sources
/// whose pitch changed receive a `set_pitch` update without restarting the
/// clip; paused/stopped or despawned entities are untracked. Clip storage
/// is owned here and referenced by registration index.
pub struct AudioEngine {
    backend: Box<dyn AudioBackendTrait>,
    clips: Vec<AudioClip>,
    active: HashMap<Entity, ActivePlayback>,
    _listener_pos: Vec3,
    _listener_gain: f32,
}

impl AudioEngine {
    /// Create an engine on the platform's real audio output.
    ///
    /// # Errors
    /// Propagates backend construction failure (no mixer thread).
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            backend: Box::new(AudioBackend::new()?),
            clips: Vec::new(),
            active: HashMap::new(),
            _listener_pos: Vec3::ZERO,
            _listener_gain: 1.0,
        })
    }

    /// Build an engine around an arbitrary backend — used by headless tests.
    pub fn with_backend(backend: Box<dyn AudioBackendTrait>) -> Self {
        Self {
            backend,
            clips: Vec::new(),
            active: HashMap::new(),
            _listener_pos: Vec3::ZERO,
            _listener_gain: 1.0,
        }
    }

    /// Store a clip and return its stable registration id for
    /// [`AudioSource::clip_id`]. Ids are never reused.
    pub fn register_clip(&mut self, clip: AudioClip) -> ClipId {
        let id = ClipId::from(self.clips.len());
        self.clips.push(clip);
        id
    }

    /// Move/listen the virtual listener. Spatial attenuation and panning are
    /// computed relative to this position; `gain` is a master multiplier
    /// applied to every source's volume (e.g. a global mute/duck).
    pub fn set_listener(&mut self, pos: Vec3, gain: f32) {
        self._listener_pos = pos;
        self.set_gain(gain);
    }

    /// Duck the master gain without moving the listener; negative input is
    /// clamped to 0. Used by the world↔audio bridge when only an
    /// [`AudioListener`](crate::source::AudioListener) resource (no listener
    /// entity) is present.
    pub fn set_gain(&mut self, gain: f32) {
        self._listener_gain = gain.max(0.0);
    }

    /// Access the underlying backend (typically downcast via
    /// [`AudioBackendTrait::as_any`] in tests).
    pub fn backend(&self) -> &dyn AudioBackendTrait {
        &*self.backend
    }

    /// One frame of orchestration: submit newly-playing sources, push live
    /// pitch changes to already-playing voices, drop stopped/paused/despawned
    /// ones. Cheap no-op when no [`AudioSource`] lane exists in `store`.
    pub fn step(&mut self, store: &SmartStore) {
        self.update_sources(store);
    }

    /// Forward a changed (already normalized) pitch to an already-active
    /// voice without replaying the clip. Returns `true` when `entity` is
    /// already tracked as playing.
    fn sync_live_pitch(&mut self, entity: Entity, pitch: f32) -> bool {
        let Some(active) = self.active.get_mut(&entity) else {
            return false;
        };
        if active.pitch != pitch {
            self.backend.set_pitch(active.voice, pitch);
            active.pitch = pitch;
        }
        true
    }

    fn update_sources(&mut self, store: &SmartStore) {
        let sources = match store.read_lane::<AudioSource>() {
            Some(lane) => lane,
            None => return,
        };

        // Authoritative placement first: gameplay [`Position`] (kept fresh by
        // `transform_update` / the physics bridge), raw `Vec3` as back-compat.
        let pos_lane = store.read_lane::<Position>();
        let vec_lane = store.read_lane::<Vec3>();
        let source_pos = |entity: Entity| {
            pos_lane
                .as_ref()
                .and_then(|lane| lane.get(entity))
                .map(|p| p.0)
                .or_else(|| vec_lane.as_ref().and_then(|lane| lane.get(entity)).copied())
        };
        let mut seen: std::collections::HashSet<Entity> = std::collections::HashSet::new();

        for i in 0..sources.data.len() {
            let entity = sources.entities[i];
            let source = &sources.data[i];
            seen.insert(entity);

            match source.state {
                AudioState::Playing => {
                    let clip_id = match source.clip_id {
                        Some(id) if id.index() < self.clips.len() => id,
                        _ => continue,
                    };

                    if self.sync_live_pitch(entity, normalize_pitch(source.pitch)) {
                        continue;
                    }

                    let spatial = if source.spatial {
                        source_pos(entity).map(|pos| {
                            let diff = pos - self._listener_pos;
                            let distance = diff.length();
                            let azimuth = if distance > SPATIAL_NEAR_EPS {
                                (diff.x / distance).asin()
                            } else {
                                0.0
                            };
                            SpatialParams {
                                distance,
                                azimuth,
                                elevation: 0.0,
                                rolloff_factor: 1.0,
                                reference_distance: 1.0,
                            }
                        })
                    } else {
                        None
                    };

                    let mut input = MixInput::new(&self.clips[clip_id.index()], source, spatial);
                    // Master listener gain ducks every source equally.
                    input.volume *= self._listener_gain;
                    let pitch = input.pitch;
                    let voice = self.backend.play(input);
                    self.active.insert(entity, ActivePlayback { voice, pitch });
                }
                AudioState::Stopped | AudioState::Paused => {
                    self.active.remove(&entity);
                }
            }
        }

        self.active.retain(|entity, _| seen.contains(entity));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records every `play` call and live pitch update so the engine's
    /// orchestration can be asserted without a real audio device.
    struct MockBackend {
        plays: Vec<MixInput>,
        pitch_updates: Vec<(VoiceId, f32)>,
    }

    impl MockBackend {
        fn new() -> Self {
            Self {
                plays: Vec::new(),
                pitch_updates: Vec::new(),
            }
        }
    }

    impl AudioBackendTrait for MockBackend {
        fn play(&mut self, input: MixInput) -> VoiceId {
            let voice = VoiceId::from_raw(self.plays.len() as u64);
            self.plays.push(input);
            voice
        }
        fn set_pitch(&mut self, voice: VoiceId, pitch: f32) {
            self.pitch_updates.push((voice, pitch));
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    fn sample_clip() -> AudioClip {
        // One second of 440 Hz mono at 48 kHz.
        let len = 48_000;
        let mut data = Vec::with_capacity(len);
        for i in 0..len {
            data.push((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 48_000.0).sin());
        }
        AudioClip {
            sample_rate: 48_000,
            channels: 1,
            samples: std::sync::Arc::new(data),
        }
    }

    fn playing_source(clip_id: ClipId, spatial: bool) -> AudioSource {
        AudioSource {
            clip_id: Some(clip_id),
            volume: 1.0,
            pitch: 1.0,
            looping: false,
            spatial,
            state: AudioState::Playing,
        }
    }

    fn stopped_source(clip_id: ClipId) -> AudioSource {
        AudioSource {
            clip_id: Some(clip_id),
            volume: 1.0,
            pitch: 1.0,
            looping: false,
            spatial: false,
            state: AudioState::Stopped,
        }
    }

    #[test]
    fn step_plays_sources_marked_playing() {
        let clip = sample_clip();
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(clip);

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        store.register::<Vec3>();
        let e = store.create_entity();
        store.insert(e, playing_source(clip_id, false));

        engine.step(&store);

        // One play call for the single playing source.
        let mock = engine.backend().as_any();
        let mock = mock.downcast_ref::<MockBackend>().expect("backend is mock");
        assert_eq!(mock.plays.len(), 1);
        // Non-spatial source -> no spatial params in the mix input.
        assert!(mock.plays[0].spatial.is_none());
    }

    #[test]
    fn step_computes_spatial_params_from_listener() {
        let clip = sample_clip();
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(clip);

        // Listener is 3 units to the -X of the source at (2, 0, 0), so the
        // source sits 5 units to the +X of the listener.
        engine.set_listener(Vec3::new(-3.0, 0.0, 0.0), 1.0);

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        store.register::<Vec3>();
        let e = store.create_entity();
        store.insert(e, Vec3::new(2.0, 0.0, 0.0));
        store.insert(e, playing_source(clip_id, true));

        engine.step(&store);

        let mock = engine.backend().as_any();
        let mock = mock.downcast_ref::<MockBackend>().expect("backend is mock");
        assert_eq!(mock.plays.len(), 1);
        let sp = mock.plays[0].spatial.as_ref().expect("spatial source");
        assert!(
            (sp.distance - 5.0).abs() < 1e-3,
            "distance = {}",
            sp.distance
        );
        assert!((sp.azimuth - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
    }

    #[test]
    fn listener_gain_ducks_volume() {
        let clip = sample_clip();
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(clip);
        engine.set_listener(Vec3::ZERO, 0.5);

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        store.register::<Vec3>();
        let e = store.create_entity();
        store.insert(e, playing_source(clip_id, false));

        engine.step(&store);

        let mock = engine.backend().as_any();
        let mock = mock.downcast_ref::<MockBackend>().expect("backend is mock");
        assert_eq!(mock.plays.len(), 1);
        // Source volume is 1.0, listener gain 0.5 -> mixed volume 0.5.
        assert!(
            (mock.plays[0].volume - 0.5).abs() < 1e-6,
            "volume = {}",
            mock.plays[0].volume
        );
    }

    #[test]
    fn step_skips_already_active_and_stopped() {
        let clip = sample_clip();
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(clip);

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        store.register::<Vec3>();
        let playing = store.create_entity();
        store.insert(playing, playing_source(clip_id, false));
        let stopped = store.create_entity();
        store.insert(stopped, stopped_source(clip_id));

        engine.step(&store);
        // Only the playing source produced a play call.
        {
            let mock = engine.backend().as_any();
            let mock = mock.downcast_ref::<MockBackend>().expect("backend is mock");
            assert_eq!(mock.plays.len(), 1);
        }

        // Second step: playing source is now active, so no new play.
        engine.step(&store);
        let mock = engine.backend().as_any();
        let mock = mock.downcast_ref::<MockBackend>().expect("backend is mock");
        assert_eq!(mock.plays.len(), 1);
    }

    fn set_pitch_in_store(store: &SmartStore, entity: Entity, pitch: f32) {
        let mut lane = store
            .write_lane::<AudioSource>()
            .expect("AudioSource lane registered");
        lane.get_mut(entity).expect("source entity present").pitch = pitch;
    }

    #[test]
    fn step_passes_initial_pitch_and_updates_live_voice() {
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(sample_clip());

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        let a = store.create_entity();
        let mut sa = playing_source(clip_id, false);
        sa.pitch = 1.5;
        store.insert(a, sa);
        let b = store.create_entity();
        store.insert(b, playing_source(clip_id, false));

        engine.step(&store);
        {
            let mock = engine
                .backend()
                .as_any()
                .downcast_ref::<MockBackend>()
                .expect("backend is mock");
            assert_eq!(mock.plays.len(), 2);
            assert_eq!(mock.plays[0].pitch, 1.5);
            assert_eq!(mock.plays[1].pitch, 1.0);
            assert!(mock.pitch_updates.is_empty());
        }

        // Live change on b only; a unchanged. Second identical step is a no-op.
        set_pitch_in_store(&store, b, 2.0);
        engine.step(&store);
        engine.step(&store);
        {
            let mock = engine
                .backend()
                .as_any()
                .downcast_ref::<MockBackend>()
                .expect("backend is mock");
            assert_eq!(mock.plays.len(), 2, "pitch change must not restart clip");
            assert_eq!(mock.pitch_updates, vec![(VoiceId::from_raw(1), 2.0)]);
        }

        // Invalid pitch normalizes to 1.0 on both engine and backend.
        set_pitch_in_store(&store, b, f32::NAN);
        engine.step(&store);
        set_pitch_in_store(&store, b, -3.0); // normalizes to same 1.0 -> deduped
        engine.step(&store);
        let mock = engine
            .backend()
            .as_any()
            .downcast_ref::<MockBackend>()
            .expect("backend is mock");
        assert_eq!(
            mock.pitch_updates,
            vec![(VoiceId::from_raw(1), 2.0), (VoiceId::from_raw(1), 1.0)]
        );
    }

    #[test]
    fn stopped_source_receives_no_further_pitch_updates() {
        let mut engine = AudioEngine::with_backend(Box::new(MockBackend::new()));
        let clip_id = engine.register_clip(sample_clip());

        let mut store = SmartStore::new();
        store.register::<AudioSource>();
        let e = store.create_entity();
        store.insert(e, playing_source(clip_id, false));

        engine.step(&store);
        {
            let mut lane = store.write_lane::<AudioSource>().expect("lane");
            lane.get_mut(e).expect("entity").state = AudioState::Stopped;
        }
        engine.step(&store);
        set_pitch_in_store(&store, e, 2.5);
        engine.step(&store);

        let mock = engine
            .backend()
            .as_any()
            .downcast_ref::<MockBackend>()
            .expect("backend is mock");
        assert_eq!(mock.plays.len(), 1);
        assert!(mock.pitch_updates.is_empty());
    }
}
