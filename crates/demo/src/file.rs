//! Path-based demo I/O: read a file by content, write by extension.
//!
//! Kept apart from the document type's own module so the two halves stay
//! honest: [`Demo`] owns its fields, the codecs own the bytes, and this
//! module owns the filesystem edge.

use std::path::Path;

use crate::{Demo, DemoError, DemoFormat};

impl Demo {
    /// Reads a demo file, detecting binary vs text by content.
    ///
    /// # Errors
    /// [`DemoError::Io`] when the file cannot be read and whatever
    /// [`Demo::from_bytes`] returns for its contents.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, DemoError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(&bytes)
    }

    /// Writes the demo to `path`; the extension selects the encoding
    /// (`.ornis-rec` binary, `.ron`/`.txt` text).
    ///
    /// # Errors
    /// [`DemoError::UnknownExtension`] when the extension selects no
    /// encoding, [`DemoError::Io`] on a failed write and whatever
    /// [`Demo::to_bytes`] returns.
    // qual:api — host-facing file output; in-tree callers are the integration tests.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), DemoError> {
        let path = path.as_ref();
        let format = DemoFormat::from_path(path).ok_or_else(|| {
            DemoError::UnknownExtension(
                path.extension()
                    .and_then(|extension| extension.to_str())
                    .unwrap_or_default()
                    .to_string(),
            )
        })?;
        std::fs::write(path, self.to_bytes(format)?)?;
        Ok(())
    }
}
