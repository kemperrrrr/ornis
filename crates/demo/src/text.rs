//! Text demo encoding: pretty RON in the scene-format style.
//!
//! The version is the first field, so a reader can refuse an unknown file
//! before trusting the rest of the document. Reading always enables
//! `implicit_some` as the default extension: files written here carry the
//! `#![enable(implicit_some)]` header, and older or hand-edited files
//! without it still accept bare optional values.

use ron::extensions::Extensions;
use ron::ser::PrettyConfig;

use crate::{DEMO_FORMAT_VERSION, Demo, DemoError};

/// Version probe renamed to the document's RON struct name, so it can read
/// the first field of a real file before the body is validated.
mod probe {
    use serde::Deserialize;

    /// Only the leading version field; everything else is ignored.
    #[derive(Deserialize)]
    #[serde(rename = "Demo")]
    pub struct VersionProbe {
        pub format: u32,
    }
}

/// Reader options: `implicit_some` is the default extension, matching the
/// scene loader's tolerance for files without the enable header.
fn read_options() -> ron::Options {
    ron::Options::default().with_default_extension(Extensions::IMPLICIT_SOME)
}

/// Writer config: named structs and the `implicit_some` header, like the
/// scene format.
fn write_config() -> PrettyConfig {
    PrettyConfig::default()
        .struct_names(true)
        .extensions(Extensions::IMPLICIT_SOME)
}

impl Demo {
    /// Serializes the demo as pretty RON text.
    ///
    /// # Errors
    /// [`DemoError::UnknownVersion`] when the document is not this build's
    /// version, [`DemoError::RonSerialize`] when RON cannot represent it.
    pub fn to_text(&self) -> Result<String, DemoError> {
        self.validate_version()?;
        let mut text = ron::Options::default().to_string_pretty(self, write_config())?;
        text.push('\n');
        Ok(text)
    }

    /// Parses a text demo, refusing unknown versions with a clear message.
    ///
    /// # Errors
    /// [`DemoError::RonParse`] for malformed RON,
    /// [`DemoError::UnknownVersion`] when the leading `format` field is not
    /// this build's version.
    pub fn from_text(text: &str) -> Result<Self, DemoError> {
        let probe: probe::VersionProbe = read_options().from_str(text)?;
        if probe.format != DEMO_FORMAT_VERSION {
            return Err(DemoError::UnknownVersion {
                found: probe.format,
                supported: DEMO_FORMAT_VERSION,
            });
        }
        Ok(read_options().from_str(text)?)
    }
}
