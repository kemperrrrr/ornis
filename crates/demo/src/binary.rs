//! Binary demo encoding: the compact `.ornis-rec` codec.
//!
//! Little-endian throughout: `u32`/`u64` fixed widths, `f32` by bits,
//! strings and vectors length-prefixed with `u32`. The layout mirrors the
//! header/frames/footer document, so decoding reproduces the [`Demo`]
//! exactly and re-encoding it reproduces the same bytes.

use ornis_core::Tick;

use crate::{
    DEMO_FORMAT_VERSION, DEMO_MAGIC, Demo, DemoError, DemoFooter, DemoFormat, DemoFrame,
    DemoHeader, InputBundle,
};

/// Width of a `u32` field on the wire.
const U32_BYTES: usize = std::mem::size_of::<u32>();
/// Width of a `u64` field on the wire.
const U64_BYTES: usize = std::mem::size_of::<u64>();

impl Demo {
    /// Encodes the demo as binary `.ornis-rec` bytes.
    ///
    /// # Errors
    /// [`DemoError::UnknownVersion`] when the document is not this build's
    /// version, and [`DemoError::Malformed`] when a length prefix exceeds
    /// `u32::MAX` or an input bundle contains a non-finite `f32`.
    pub fn to_binary(&self) -> Result<Vec<u8>, DemoError> {
        self.validate_version()?;
        let mut out = Vec::new();
        out.extend_from_slice(&DEMO_MAGIC);
        out.extend_from_slice(&DEMO_FORMAT_VERSION.to_le_bytes());
        put_string(&mut out, &self.header.engine_version)?;
        put_option_string(&mut out, self.header.scene.as_deref())?;
        out.extend_from_slice(&self.header.seed.to_le_bytes());
        out.extend_from_slice(&self.header.tick_rate.to_le_bytes());
        put_u32_vec(&mut out, &self.header.peers)?;
        out.extend_from_slice(&self.header.input_delay.to_le_bytes());
        out.extend_from_slice(&self.header.start_digest.to_le_bytes());
        let frame_count = checked_len(self.frames.len(), out.len(), "frame count fits in u32")?;
        out.extend_from_slice(&frame_count.to_le_bytes());
        for frame in &self.frames {
            put_frame(&mut out, frame)?;
        }
        out.extend_from_slice(&self.footer.final_digest.to_le_bytes());
        out.extend_from_slice(&self.footer.tick_count.to_le_bytes());
        Ok(out)
    }

    /// Decodes binary `.ornis-rec` bytes.
    ///
    /// # Errors
    /// [`DemoError::BadMagic`] when the magic is missing,
    /// [`DemoError::UnknownVersion`] when the version is not this build's,
    /// [`DemoError::Truncated`] on a short stream,
    /// [`DemoError::InvalidUtf8`] on a malformed string and
    /// [`DemoError::Malformed`] on invalid tags, non-finite floats or
    /// trailing bytes.
    pub fn from_binary(bytes: &[u8]) -> Result<Self, DemoError> {
        let mut reader = read_preamble(bytes)?;
        let header = read_header(&mut reader)?;
        let frames = reader.frames()?;
        let footer = read_footer(&mut reader)?;
        ensure_exhausted(&reader)?;
        Ok(Self {
            format: DEMO_FORMAT_VERSION,
            header,
            frames,
            footer,
        })
    }

    /// Decodes either encoding, detected from the leading bytes.
    ///
    /// # Errors
    /// Whatever the selected decoder returns, plus
    /// [`DemoError::InvalidUtf8`] for text bytes that are not UTF-8.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DemoError> {
        match DemoFormat::detect(bytes) {
            DemoFormat::Binary => Self::from_binary(bytes),
            DemoFormat::Text => {
                let text = std::str::from_utf8(bytes)
                    .map_err(|error| DemoError::InvalidUtf8(error.to_string()))?;
                Self::from_text(text)
            }
        }
    }

    /// Encodes the demo in `format`.
    ///
    /// # Errors
    /// Whatever the selected encoder returns.
    pub fn to_bytes(&self, format: DemoFormat) -> Result<Vec<u8>, DemoError> {
        match format {
            DemoFormat::Binary => self.to_binary(),
            DemoFormat::Text => Ok(self.to_text()?.into_bytes()),
        }
    }
}

/// Validates magic and version, and positions a reader after them.
fn read_preamble(bytes: &[u8]) -> Result<Reader<'_>, DemoError> {
    ensure_magic(bytes)?;
    let mut reader = Reader::new(bytes, DEMO_MAGIC.len());
    let format = reader.u32()?;
    ensure_version(format)?;
    Ok(reader)
}

/// Refuses a stream that does not start with the demo magic.
fn ensure_magic(bytes: &[u8]) -> Result<(), DemoError> {
    if bytes.starts_with(&DEMO_MAGIC) {
        Ok(())
    } else {
        Err(DemoError::BadMagic)
    }
}

/// Refuses a format version this build does not read.
fn ensure_version(format: u32) -> Result<(), DemoError> {
    if format == DEMO_FORMAT_VERSION {
        Ok(())
    } else {
        Err(DemoError::UnknownVersion {
            found: format,
            supported: DEMO_FORMAT_VERSION,
        })
    }
}

/// Reads the session header.
fn read_header(reader: &mut Reader<'_>) -> Result<DemoHeader, DemoError> {
    Ok(DemoHeader {
        engine_version: reader.string()?,
        scene: reader.option_string()?,
        seed: reader.u64()?,
        tick_rate: reader.u32()?,
        peers: reader.u32_vec()?,
        input_delay: reader.u32()?,
        start_digest: reader.u64()?,
    })
}

/// Reads the end-of-journal summary.
fn read_footer(reader: &mut Reader<'_>) -> Result<DemoFooter, DemoError> {
    Ok(DemoFooter {
        final_digest: reader.u64()?,
        tick_count: reader.u64()?,
    })
}

/// Refuses trailing bytes: a decode/encode round-trip would silently drop
/// them and stop being lossless.
fn ensure_exhausted(reader: &Reader<'_>) -> Result<(), DemoError> {
    if reader.remaining() == 0 {
        Ok(())
    } else {
        Err(DemoError::Malformed {
            offset: reader.offset,
            what: "end of demo",
        })
    }
}

/// Converts a slice length to a wire `u32` without silent truncation.
fn checked_len(len: usize, offset: usize, what: &'static str) -> Result<u32, DemoError> {
    u32::try_from(len).map_err(|_| DemoError::Malformed { offset, what })
}

/// Writes a length-prefixed UTF-8 string.
fn put_string(out: &mut Vec<u8>, value: &str) -> Result<(), DemoError> {
    let len = checked_len(value.len(), out.len(), "string length fits in u32")?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

/// Writes an optional string as a presence byte plus payload.
fn put_option_string(out: &mut Vec<u8>, value: Option<&str>) -> Result<(), DemoError> {
    match value {
        Some(value) => {
            out.push(1);
            put_string(out, value)
        }
        None => {
            out.push(0);
            Ok(())
        }
    }
}

/// Writes a length-prefixed `u32` vector.
fn put_u32_vec(out: &mut Vec<u8>, values: &[u32]) -> Result<(), DemoError> {
    let len = checked_len(values.len(), out.len(), "u32 vector length fits in u32")?;
    out.extend_from_slice(&len.to_le_bytes());
    for value in values {
        out.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

/// Writes one finite `f32` by its little-endian bits.
fn put_f32(out: &mut Vec<u8>, value: f32) -> Result<(), DemoError> {
    if !value.is_finite() {
        return Err(DemoError::Malformed {
            offset: out.len(),
            what: "finite f32 in input bundle",
        });
    }
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

/// Writes one frame: tick, input bundle and state digest.
fn put_frame(out: &mut Vec<u8>, frame: &DemoFrame) -> Result<(), DemoError> {
    out.extend_from_slice(&frame.tick.get().to_le_bytes());
    put_u32_vec(out, &frame.input.keys)?;
    let buttons_len = checked_len(
        frame.input.mouse_buttons.len(),
        out.len(),
        "mouse_buttons length fits in u32",
    )?;
    out.extend_from_slice(&buttons_len.to_le_bytes());
    out.extend_from_slice(&frame.input.mouse_buttons);
    for value in frame
        .input
        .pointer_position
        .iter()
        .chain(frame.input.pointer_delta.iter())
    {
        put_f32(out, *value)?;
    }
    put_f32(out, frame.input.wheel_delta)?;
    out.extend_from_slice(&frame.digest.to_le_bytes());
    Ok(())
}

/// Bounds-checked little-endian reader whose `offset` tracks the true byte
/// position in the original demo stream.
struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    /// Starts reading `bytes` at `offset`.
    fn new(bytes: &'a [u8], offset: usize) -> Self {
        Self { bytes, offset }
    }

    /// Bytes not consumed yet.
    fn remaining(&self) -> usize {
        self.bytes.len() - self.offset
    }

    /// Consumes exactly `count` bytes or reports how many are missing.
    fn take(&mut self, count: usize) -> Result<&'a [u8], DemoError> {
        let remaining = self.remaining();
        if count > remaining {
            return Err(DemoError::Truncated {
                offset: self.offset,
                needed: count - remaining,
            });
        }
        let slice = &self.bytes[self.offset..self.offset + count];
        self.offset += count;
        Ok(slice)
    }

    /// Reads one byte.
    fn u8(&mut self) -> Result<u8, DemoError> {
        let bytes = self.take(1)?;
        Ok(bytes[0])
    }

    /// Reads a little-endian `u32`.
    fn u32(&mut self) -> Result<u32, DemoError> {
        let bytes = self.take(U32_BYTES)?;
        let mut array = [0_u8; U32_BYTES];
        array.copy_from_slice(bytes);
        Ok(u32::from_le_bytes(array))
    }

    /// Reads a little-endian `u64`.
    fn u64(&mut self) -> Result<u64, DemoError> {
        let bytes = self.take(U64_BYTES)?;
        let mut array = [0_u8; U64_BYTES];
        array.copy_from_slice(bytes);
        Ok(u64::from_le_bytes(array))
    }

    /// Reads a finite `f32` by its bits.
    fn f32(&mut self) -> Result<f32, DemoError> {
        let offset = self.offset;
        let value = f32::from_bits(self.u32()?);
        if !value.is_finite() {
            return Err(DemoError::Malformed {
                offset,
                what: "finite f32 in input bundle",
            });
        }
        Ok(value)
    }

    /// Reads a length-prefixed UTF-8 string.
    fn string(&mut self) -> Result<String, DemoError> {
        let len = self.u32()? as usize;
        let bytes = self.take(len)?;
        String::from_utf8(bytes.to_vec()).map_err(|error| DemoError::InvalidUtf8(error.to_string()))
    }

    /// Reads a presence byte and, when set, a string.
    fn option_string(&mut self) -> Result<Option<String>, DemoError> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.string()?)),
            _ => Err(DemoError::Malformed {
                offset: self.offset - 1,
                what: "option tag 0 or 1",
            }),
        }
    }

    /// Reads a length-prefixed `u32` vector.
    fn u32_vec(&mut self) -> Result<Vec<u32>, DemoError> {
        let len = self.u32()?;
        let mut values = Vec::new();
        for _ in 0..len {
            values.push(self.u32()?);
        }
        Ok(values)
    }

    /// Reads a length-prefixed byte vector.
    fn u8_vec(&mut self) -> Result<Vec<u8>, DemoError> {
        let len = self.u32()? as usize;
        Ok(self.take(len)?.to_vec())
    }

    /// Reads one input bundle.
    fn input(&mut self) -> Result<InputBundle, DemoError> {
        Ok(InputBundle {
            keys: self.u32_vec()?,
            mouse_buttons: self.u8_vec()?,
            pointer_position: [self.f32()?, self.f32()?],
            pointer_delta: [self.f32()?, self.f32()?],
            wheel_delta: self.f32()?,
        })
    }

    /// Reads one frame.
    fn frame(&mut self) -> Result<DemoFrame, DemoError> {
        Ok(DemoFrame {
            tick: Tick::new(self.u64()?),
            input: self.input()?,
            digest: self.u64()?,
        })
    }

    /// Reads the frame list; allocation grows only as fields parse, so a
    /// corrupt count cannot reserve memory up front.
    fn frames(&mut self) -> Result<Vec<DemoFrame>, DemoError> {
        let count = self.u32()?;
        let mut frames = Vec::new();
        for _ in 0..count {
            frames.push(self.frame()?);
        }
        Ok(frames)
    }
}
