//! Typed errors of the demo format, codecs, recording and replay.

/// Everything that can go wrong while reading, writing, recording or
/// replaying a demo.
#[derive(Debug, thiserror::Error)]
pub enum DemoError {
    /// A binary demo does not start with [`DEMO_MAGIC`](crate::DEMO_MAGIC).
    #[error("not an Ornis demo file: missing the ORNISREC magic")]
    BadMagic,
    /// The file was written by a format version this build does not read.
    #[error("unknown demo format version {found}; this build reads version {supported}")]
    UnknownVersion {
        /// Version found in the file.
        found: u32,
        /// Version this build reads ([`DEMO_FORMAT_VERSION`](crate::DEMO_FORMAT_VERSION)).
        supported: u32,
    },
    /// The binary stream ended before a field was complete.
    #[error("truncated demo: needed {needed} more byte(s) at offset {offset}")]
    Truncated {
        /// Byte offset where the read started.
        offset: usize,
        /// Number of bytes that were still needed.
        needed: usize,
    },
    /// A length prefix or a string payload is not valid UTF-8.
    #[error("invalid UTF-8 in demo data: {0}")]
    InvalidUtf8(String),
    /// A tag or length field is outside its valid range.
    #[error("malformed demo at offset {offset}: {what}")]
    Malformed {
        /// Byte offset where the malformed field starts.
        offset: usize,
        /// What was expected there.
        what: &'static str,
    },
    /// The text form is not valid RON.
    #[error("demo text is not valid RON: {0}")]
    RonParse(#[from] ron::error::SpannedError),
    /// The text form could not be serialized (unreachable for plain data,
    /// kept typed).
    #[error("demo text serialization failed: {0}")]
    RonSerialize(#[from] ron::Error),
    /// The world has no authoritative component store.
    #[error("the world has no component store to record or verify")]
    MissingStore,
    /// The world has no input resource to apply a demo's input to.
    #[error("the world has no InputState resource for the demo input")]
    MissingInput,
    /// The world is not in the state the demo starts from.
    #[error("start state mismatch: demo starts from {expected:#018x}, the world is {actual:#018x}")]
    StartStateMismatch {
        /// Digest stored in the demo header.
        expected: u64,
        /// Digest of the world handed to replay.
        actual: u64,
    },
    /// A frame ran on a different tick than the one recorded.
    #[error("tick mismatch at frame {frame}: demo has tick {expected}, replay produced {actual}")]
    TickMismatch {
        /// Zero-based frame index.
        frame: usize,
        /// Tick stored in the frame.
        expected: u64,
        /// Tick the engine reported for the replay step.
        actual: u64,
    },
    /// The replayed world state differs from the recorded checksum.
    #[error(
        "state digest mismatch at tick {tick}: demo has {expected:#018x}, replay produced {actual:#018x}"
    )]
    DigestMismatch {
        /// Tick whose state diverged.
        tick: u64,
        /// Digest stored in the demo.
        expected: u64,
        /// Digest recomputed from the replayed world.
        actual: u64,
    },
    /// The footer disagrees with what replay actually produced.
    #[error("demo footer mismatch: {field} says {expected}, replay produced {actual}")]
    FooterMismatch {
        /// Footer field that disagrees.
        field: &'static str,
        /// Value stored in the demo footer.
        expected: u64,
        /// Value the replay produced.
        actual: u64,
    },
    /// File I/O failed.
    #[error("demo file I/O failed: {0}")]
    Io(#[from] std::io::Error),
    /// The path extension does not select a demo encoding.
    #[error("unknown demo file extension `{0}`: use .ornis-rec for binary or .ron/.txt for text")]
    UnknownExtension(String),
}
