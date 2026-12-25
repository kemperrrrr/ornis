//! Backend abstraction over platform audio output.
//!
//! [`AudioBackendTrait`] lets the engine stay headless-testable: production
//! builds wire the real backend (native cpal thread or Web Audio), while
//! tests inject a mock that records `play` calls.

use crate::source::{MixInput, VoiceId};

/// Backend abstraction so `AudioEngine` can run headless in tests. The real
/// `AudioBackend` (cpal/native or wasm) implements this; tests inject a mock.
pub trait AudioBackendTrait: std::any::Any {
    /// Start playing one mixed input and return its voice handle. Fire-and-forget:
    /// implementations queue the sound internally; failures are logged, never propagated.
    fn play(&mut self, input: MixInput) -> VoiceId;
    /// Change pitch/playback rate of the live voice `voice` (already normalized
    /// by the caller or sanitized by the backend). Finished or unknown voices
    /// are ignored. Defaults to a no-op for backends without live rate control.
    fn set_pitch(&mut self, _voice: VoiceId, _pitch: f32) {}
    /// Ergonomic downcast helper for tests inspecting a concrete backend.
    fn as_any(&self) -> &dyn std::any::Any;
}

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::AudioBackend;

#[cfg(target_arch = "wasm32")]
mod wasm;
#[cfg(target_arch = "wasm32")]
pub use wasm::AudioBackend;

#[cfg(not(target_arch = "wasm32"))]
impl AudioBackendTrait for AudioBackend {
    fn play(&mut self, input: MixInput) -> VoiceId {
        AudioBackend::play(self, input)
    }
    fn set_pitch(&mut self, voice: VoiceId, pitch: f32) {
        AudioBackend::set_pitch(self, voice, pitch);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(target_arch = "wasm32")]
impl AudioBackendTrait for AudioBackend {
    fn play(&mut self, input: MixInput) -> VoiceId {
        AudioBackend::play(self, input)
    }
    fn set_pitch(&mut self, voice: VoiceId, pitch: f32) {
        AudioBackend::set_pitch(self, voice, pitch);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
