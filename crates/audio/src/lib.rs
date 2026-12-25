#![warn(missing_docs)]
//! Ornis audio: clip decoding, an ECS-driven [`engine::AudioEngine`] and
//! platform backends (cpal on native, Web Audio on wasm).
//!
//! Pipeline: decoded [`source::AudioClip`]s are registered by id; per-entity
//! [`source::AudioSource`] components reference a clip and carry playback
//! state. Each frame [`engine::AudioEngine::step`] scans the world, derives
//! spatialization from the listener position and submits mix inputs to the
//! active [`backend::AudioBackendTrait`] implementation.
pub mod backend;
/// World↔audio bridge ([`bridge::install_gameplay_audio_bridge`]).
pub mod bridge;
/// Symphonia-based decoders producing clips from files or in-memory bytes.
pub mod decoder;
/// The ECS-facing playback orchestrator ([`engine::AudioEngine`]).
pub mod engine;
/// Per-frame schedule driver ([`schedule::AudioPlugin`]).
pub mod schedule;
/// Core data types: clips, sources, listener/spatial parameters.
pub mod source;

pub use backend::AudioBackend;
pub use decoder::{DecodeError, decode_bytes, decode_file};
pub use engine::AudioEngine;
pub use schedule::{AudioHost, AudioPlugin};
pub use source::{
    AudioClip, AudioListener, AudioSource, AudioState, ClipId, MixInput, SampleBuffer,
    SpatialParams, VoiceId,
};
