//! Deterministic session demos (`.ornis-rec`): record fixed ticks, replay
//! them with per-tick digest verification, and convert between the binary
//! and the text form losslessly.
//!
//! A demo is the input journal of a session plus a checksum of the world
//! state after every tick ([`Demo`]). Recording captures one
//! [`InputBundle`] per [`Engine::run_fixed_step`](ornis_core::Engine::run_fixed_step)
//! call; replay applies the same bundle to [`InputState`](ornis_core::InputState)
//! and re-runs the fixed plan, comparing the recomputed digest with the
//! recorded one ([`replay`]).
//!
//! Two encodings carry the same data:
//!
//! * binary ([`Demo::to_binary`]) — the compact `.ornis-rec` codec from
//!   `docs/networking-design.md` §4.3;
//! * text ([`Demo::to_text`]) — a pretty RON document in the scene-format
//!   style, readable and editable by hand, with the format version as the
//!   first field. Unknown versions are refused before the rest of the
//!   document is trusted.
//!
//! The conversion is lossless in both directions: binary → text → binary
//! reproduces the original bytes (the encoders are canonical) and
//! text → binary → text reproduces the canonical text, with the parsed
//! [`Demo`] equal at every hop.
//!
//! [`Engine::run_fixed_step`]: ornis_core::Engine::run_fixed_step
#![warn(missing_docs)]

mod binary;
mod digest;
mod error;
mod file;
mod format;
mod input;
mod record;
mod replay;
mod text;

pub use digest::{Fnv1a64, digest_tick, digest_world};
pub use error::DemoError;
pub use format::{
    DEMO_FORMAT_VERSION, DEMO_MAGIC, Demo, DemoFooter, DemoFormat, DemoFrame, DemoHeader,
};
pub use input::InputBundle;
pub use record::DemoRecorder;
pub use replay::{ReplayOptions, ReplayReport, replay};
