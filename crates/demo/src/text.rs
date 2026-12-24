//! Text demo encoding: pretty RON in the scene-format style.
//!
//! The version is the first field, so a reader can refuse an unknown file
//! before trusting the rest of the document. Reading always enables
//! `implicit_some` as the default extension: files written here carry the
//! `#![enable(implicit_some)]` header, and older or hand-edited files
//! without it still accept bare optional values.

use std::fmt;

use ron::extensions::Extensions;
use ron::ser::PrettyConfig;
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, Visitor};

use crate::{DEMO_FORMAT_VERSION, Demo, DemoError, DemoFooter, DemoFrame, DemoHeader};

/// Single-pass RON deserializer that checks `format` as soon as it is seen
/// and aborts before parsing the rest of an unknown-version document.
struct DemoSeed<'a> {
    bad_version: &'a mut Option<u32>,
}

impl<'de> DeserializeSeed<'de> for DemoSeed<'_> {
    type Value = Demo;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["format", "header", "frames", "footer"];
        deserializer.deserialize_struct("Demo", FIELDS, self)
    }
}

impl<'de> Visitor<'de> for DemoSeed<'_> {
    type Value = Demo;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("struct Demo")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut format = None;
        let mut header: Option<DemoHeader> = None;
        let mut frames: Option<Vec<DemoFrame>> = None;
        let mut footer: Option<DemoFooter> = None;

        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "format" => {
                    if format.is_some() {
                        return Err(de::Error::duplicate_field("format"));
                    }
                    let version: u32 = map.next_value()?;
                    if version != DEMO_FORMAT_VERSION {
                        *self.bad_version = Some(version);
                        return Err(de::Error::custom("unknown demo format version"));
                    }
                    format = Some(version);
                }
                "header" => {
                    if header.is_some() {
                        return Err(de::Error::duplicate_field("header"));
                    }
                    header = Some(map.next_value()?);
                }
                "frames" => {
                    if frames.is_some() {
                        return Err(de::Error::duplicate_field("frames"));
                    }
                    frames = Some(map.next_value()?);
                }
                "footer" => {
                    if footer.is_some() {
                        return Err(de::Error::duplicate_field("footer"));
                    }
                    footer = Some(map.next_value()?);
                }
                _ => {
                    let _ = map.next_value::<IgnoredAny>()?;
                }
            }
        }

        Ok(Demo {
            format: format.ok_or_else(|| de::Error::missing_field("format"))?,
            header: header.ok_or_else(|| de::Error::missing_field("header"))?,
            frames: frames.ok_or_else(|| de::Error::missing_field("frames"))?,
            footer: footer.ok_or_else(|| de::Error::missing_field("footer"))?,
        })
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

/// Verifies every frame's input bundle has finite floating-point fields.
fn validate_inputs(demo: &Demo) -> Result<(), DemoError> {
    for frame in &demo.frames {
        frame
            .input
            .validate_finite()
            .map_err(|what| DemoError::Malformed { offset: 0, what })?;
    }
    Ok(())
}

impl Demo {
    /// Serializes the demo as pretty RON text.
    ///
    /// # Errors
    /// [`DemoError::UnknownVersion`] when the document is not this build's
    /// version, [`DemoError::Malformed`] when an input bundle contains a
    /// non-finite `f32`, and [`DemoError::RonSerialize`] when RON cannot
    /// represent it.
    pub fn to_text(&self) -> Result<String, DemoError> {
        self.validate_version()?;
        validate_inputs(self)?;
        let mut text = ron::Options::default().to_string_pretty(self, write_config())?;
        text.push('\n');
        Ok(text)
    }

    /// Parses a text demo in a single pass, refusing unknown versions with a
    /// clear message before trusting the rest of the document.
    ///
    /// # Errors
    /// [`DemoError::RonParse`] for malformed RON,
    /// [`DemoError::UnknownVersion`] when the leading `format` field is not
    /// this build's version, and [`DemoError::Malformed`] when an input
    /// bundle contains a non-finite `f32`.
    pub fn from_text(text: &str) -> Result<Self, DemoError> {
        let mut bad_version = None;
        let result = read_options().from_str_seed(
            text,
            DemoSeed {
                bad_version: &mut bad_version,
            },
        );
        if let Some(found) = bad_version {
            return Err(DemoError::UnknownVersion {
                found,
                supported: DEMO_FORMAT_VERSION,
            });
        }
        let demo = result?;
        validate_inputs(&demo)?;
        Ok(demo)
    }
}
