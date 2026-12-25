//! The demo document: header, per-tick frames and footer.

use std::path::Path;

use ornis_core::Tick;
use serde::{Deserialize, Serialize};

use crate::{DemoError, InputBundle};

/// Magic bytes at the start of every binary demo file.
pub const DEMO_MAGIC: [u8; 8] = *b"ORNISREC";
/// Demo format version this build writes and reads.
///
/// The version is the first field of both forms; a file with any other
/// version is refused before the rest of the document is trusted.
pub const DEMO_FORMAT_VERSION: u32 = 1;

/// On-disk encoding of a demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoFormat {
    /// Compact `.ornis-rec` codec (`docs/networking-design.md` §4.3).
    Binary,
    /// Pretty RON in the scene-format style, readable and editable.
    Text,
}

impl DemoFormat {
    /// Detects the encoding from the leading bytes: the binary form starts
    /// with [`DEMO_MAGIC`], everything else is treated as text.
    pub fn detect(bytes: &[u8]) -> Self {
        if bytes.starts_with(&DEMO_MAGIC) {
            Self::Binary
        } else {
            Self::Text
        }
    }

    /// Encoding selected by a path extension: `.ornis-rec` is binary,
    /// `.ron`/`.txt` are text. `None` for anything else.
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "ornis-rec" => Some(Self::Binary),
            "ron" | "txt" => Some(Self::Text),
            _ => None,
        }
    }

    /// Conventional file extension of the encoding.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Binary => "ornis-rec",
            Self::Text => "ron",
        }
    }
}

/// Session metadata: what the journal was recorded against, in the shape
/// `docs/networking-design.md` §4.3 prescribes for `.ornis-rec`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoHeader {
    /// Version of the engine that recorded the demo (informational).
    pub engine_version: String,
    /// Reference to the starting scene, when the session started from one.
    ///
    /// Together with [`start_digest`](Self::start_digest) this is the link
    /// to the initial state: replay loads the same scene and refuses to run
    /// when the resulting world does not hash to the recorded digest.
    pub scene: Option<String>,
    /// Simulation RNG seed (informational until an RNG resource exists).
    pub seed: u64,
    /// Fixed ticks per second the session ran at.
    pub tick_rate: u32,
    /// Input delay in ticks (informational for a local demo).
    pub input_delay: u32,
    /// Peer ids carried by the session (empty for a local demo).
    pub peers: Vec<u32>,
    /// Digest of the world state at recording start.
    pub start_digest: u64,
}

/// One recorded tick: the input that ran and the state checksum after it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoFrame {
    /// Tick the fixed step reported (one-based, from
    /// [`FixedTime`](ornis_core::FixedTime)).
    pub tick: Tick,
    /// Input the fixed plan saw on this tick.
    pub input: InputBundle,
    /// [`digest_tick`](crate::digest_tick) of the world after the step.
    pub digest: u64,
}

/// End-of-file summary so a reader can check the journal without replaying
/// every frame first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoFooter {
    /// Digest of the last recorded frame (or the start digest when empty).
    pub final_digest: u64,
    /// Number of recorded ticks.
    pub tick_count: u64,
}

/// One recorded session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Demo {
    /// Format version, first field of both encodings.
    pub format: u32,
    /// Session metadata.
    pub header: DemoHeader,
    /// Recorded ticks, in execution order.
    pub frames: Vec<DemoFrame>,
    /// End-of-journal summary.
    pub footer: DemoFooter,
}

impl Demo {
    /// Creates an empty demo for `header` at the current format version.
    pub fn new(header: DemoHeader) -> Self {
        Self {
            format: DEMO_FORMAT_VERSION,
            footer: DemoFooter {
                final_digest: header.start_digest,
                tick_count: 0,
            },
            header,
            frames: Vec::new(),
        }
    }

    /// Refuses a document whose version this build cannot read.
    ///
    /// The codecs already check the version before parsing the body; this
    /// is the same guard for demos constructed in memory.
    pub fn validate_version(&self) -> Result<(), DemoError> {
        if self.format == DEMO_FORMAT_VERSION {
            Ok(())
        } else {
            Err(DemoError::UnknownVersion {
                found: self.format,
                supported: DEMO_FORMAT_VERSION,
            })
        }
    }

    /// Appends a frame and keeps the footer in sync.
    pub fn push_frame(&mut self, frame: DemoFrame) {
        self.footer.final_digest = frame.digest;
        self.footer.tick_count = self.frames.len() as u64 + 1;
        self.frames.push(frame);
    }
}
