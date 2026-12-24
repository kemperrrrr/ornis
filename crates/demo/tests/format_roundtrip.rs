//! Encoding round-trips, version refusal, malformed inputs and text-form
//! robustness.

mod common;

use std::path::Path;

use ornis_demo::{DEMO_MAGIC, Demo, DemoError, DemoFormat, DemoHeader};

use common::record_ticks;

/// Canonical text of a recorded demo.
fn demo_text() -> String {
    record_ticks(4).to_text().expect("text")
}

#[test]
fn binary_and_text_round_trip_losslessly() {
    let demo = record_ticks(6);
    let text = demo.to_text().expect("text");
    let binary = demo.to_binary().expect("binary");

    let from_text = Demo::from_text(&text).expect("parse text");
    let from_binary = Demo::from_binary(&binary).expect("parse binary");
    assert_eq!(from_text, demo);
    assert_eq!(from_binary, demo);

    // Canonical encoders: the same document yields the same bytes/characters.
    assert_eq!(from_text.to_text().expect("re-text"), text);
    assert_eq!(from_binary.to_binary().expect("re-binary"), binary);

    // Cross conversion in both directions is lossless too.
    assert_eq!(from_text.to_binary().expect("text -> binary"), binary);
    assert_eq!(from_binary.to_text().expect("binary -> text"), text);
}

#[test]
fn text_form_starts_with_version_field() {
    let text = demo_text();
    assert!(
        text.contains("Demo(\n    format: 1,"),
        "version must open the document, got:\n{text}"
    );
}

#[test]
fn binary_form_starts_with_magic_and_version() {
    let binary = record_ticks(1).to_binary().expect("binary");
    assert_eq!(&binary[..8], b"ORNISREC");
    assert_eq!(&binary[8..12], &1_u32.to_le_bytes());
}

#[test]
fn format_detection_and_extensions() {
    let demo = record_ticks(2);
    let binary = demo.to_binary().expect("binary");
    let text = demo.to_text().expect("text");
    assert_eq!(DemoFormat::detect(&binary), DemoFormat::Binary);
    assert_eq!(DemoFormat::detect(text.as_bytes()), DemoFormat::Text);
    assert_eq!(
        DemoFormat::from_path(Path::new("a.ornis-rec")),
        Some(DemoFormat::Binary)
    );
    assert_eq!(
        DemoFormat::from_path(Path::new("a.ron")),
        Some(DemoFormat::Text)
    );
    assert_eq!(
        DemoFormat::from_path(Path::new("a.txt")),
        Some(DemoFormat::Text)
    );
    assert_eq!(DemoFormat::from_path(Path::new("a.bin")), None);
    assert_eq!(DemoFormat::Binary.extension(), "ornis-rec");
    assert_eq!(DemoFormat::Text.extension(), "ron");
}

#[test]
fn from_bytes_detects_both_encodings() {
    let demo = record_ticks(3);
    let binary = demo.to_binary().expect("binary");
    let text = demo.to_text().expect("text");
    assert_eq!(Demo::from_bytes(&binary).expect("binary bytes"), demo);
    assert_eq!(Demo::from_bytes(text.as_bytes()).expect("text bytes"), demo);
    assert_eq!(
        demo.to_bytes(DemoFormat::Binary).expect("encode binary"),
        binary
    );
    assert_eq!(
        demo.to_bytes(DemoFormat::Text).expect("encode text"),
        text.as_bytes()
    );
}

#[test]
fn file_round_trip_uses_the_extension() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("demo-io");
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let demo = record_ticks(3);
    let binary_path = dir.join("session.ornis-rec");
    let text_path = dir.join("session.ron");
    demo.save(&binary_path).expect("save binary");
    demo.save(&text_path).expect("save text");
    assert_eq!(Demo::load(&binary_path).expect("load binary"), demo);
    assert_eq!(Demo::load(&text_path).expect("load text"), demo);
    assert!(matches!(
        demo.save(dir.join("session.bin")),
        Err(DemoError::UnknownExtension(_))
    ));
}

#[test]
fn unknown_text_version_is_refused_with_a_clear_message() {
    let text = demo_text().replacen("format: 1", "format: 99", 1);
    let error = Demo::from_text(&text).expect_err("version 99 must be refused");
    assert!(matches!(
        error,
        DemoError::UnknownVersion {
            found: 99,
            supported: 1
        }
    ));
    assert!(error.to_string().contains("unknown demo format version 99"));
}

#[test]
fn version_only_text_is_refused_for_unknown_and_incomplete_for_known() {
    let unknown = "Demo(format: 42)";
    assert!(matches!(
        Demo::from_text(unknown),
        Err(DemoError::UnknownVersion { found: 42, .. })
    ));
    // A known version still has to carry the rest of the document.
    let incomplete = "Demo(format: 1)";
    assert!(matches!(
        Demo::from_text(incomplete),
        Err(DemoError::RonParse(_))
    ));
}

#[test]
fn unknown_binary_version_is_refused() {
    let mut binary = record_ticks(2).to_binary().expect("binary");
    binary[8..12].copy_from_slice(&9_u32.to_le_bytes());
    assert!(matches!(
        Demo::from_binary(&binary),
        Err(DemoError::UnknownVersion {
            found: 9,
            supported: 1
        })
    ));
}

#[test]
fn bad_magic_and_every_truncation_are_refused() {
    let binary = record_ticks(3).to_binary().expect("binary");
    assert!(matches!(
        Demo::from_binary(b"not a demo"),
        Err(DemoError::BadMagic)
    ));
    for len in 0..binary.len() {
        assert!(
            Demo::from_binary(&binary[..len]).is_err(),
            "prefix of {len} bytes must not decode"
        );
    }
    assert!(Demo::from_binary(&binary).is_ok());
}

#[test]
fn trailing_binary_bytes_report_true_stream_offset() {
    let mut binary = record_ticks(2).to_binary().expect("binary");
    let expected_offset = binary.len();
    binary.extend_from_slice(b"junk");
    assert!(matches!(
        Demo::from_binary(&binary),
        Err(DemoError::Malformed { offset, .. }) if offset == expected_offset
    ));
}

#[test]
fn invalid_utf8_and_bad_option_tag_are_refused_with_exact_offsets() {
    // 8 bytes magic + 4 bytes version + 4 bytes string len (2) + 2 invalid UTF-8 bytes.
    let mut bad_utf8 = Vec::new();
    bad_utf8.extend_from_slice(&DEMO_MAGIC);
    bad_utf8.extend_from_slice(&1_u32.to_le_bytes());
    bad_utf8.extend_from_slice(&2_u32.to_le_bytes());
    bad_utf8.extend_from_slice(&[0xff, 0xfe]);
    assert!(matches!(
        Demo::from_binary(&bad_utf8),
        Err(DemoError::InvalidUtf8(_))
    ));
    // Non-UTF-8 text bytes via from_bytes.
    assert!(matches!(
        Demo::from_bytes(&[0xff, 0xfe, 0xfd]),
        Err(DemoError::InvalidUtf8(_))
    ));

    // 8 bytes magic + 4 bytes version + 4 bytes empty engine_version len + invalid option tag at offset 16.
    let mut bad_tag = Vec::new();
    bad_tag.extend_from_slice(&DEMO_MAGIC);
    bad_tag.extend_from_slice(&1_u32.to_le_bytes());
    bad_tag.extend_from_slice(&0_u32.to_le_bytes());
    let tag_offset = bad_tag.len();
    bad_tag.push(2);
    assert!(matches!(
        Demo::from_binary(&bad_tag),
        Err(DemoError::Malformed { offset, .. }) if offset == tag_offset
    ));
}

#[test]
fn huge_binary_counts_fail_without_preallocating() {
    // Empty header followed by frame count = u32::MAX must return Truncated, not OOM.
    let mut binary = Demo::new(DemoHeader::default())
        .to_binary()
        .expect("empty binary");
    // Footer is 16 bytes; frame count sits right before it.
    let count_offset = binary.len() - 16 - 4;
    binary[count_offset..count_offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        Demo::from_binary(&binary),
        Err(DemoError::Truncated { .. })
    ));

    // Huge string length right after version also fails cleanly at offset 16.
    let mut huge_str = Vec::new();
    huge_str.extend_from_slice(&DEMO_MAGIC);
    huge_str.extend_from_slice(&1_u32.to_le_bytes());
    huge_str.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        Demo::from_binary(&huge_str),
        Err(DemoError::Truncated { offset: 16, .. })
    ));
}

#[test]
fn non_finite_input_floats_are_refused_in_both_encodings() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut demo = record_ticks(1);
        demo.frames[0].input.pointer_position[0] = bad;
        assert!(matches!(demo.to_binary(), Err(DemoError::Malformed { .. })));
        assert!(matches!(demo.to_text(), Err(DemoError::Malformed { .. })));
    }

    // Corrupt a valid binary frame's wheel_delta bits to NaN and verify decode rejects it.
    let mut binary = record_ticks(1).to_binary().expect("binary");
    // Layout at end: wheel_delta (4 bytes) + frame digest (8 bytes) + footer (16 bytes).
    let wheel_offset = binary.len() - 16 - 8 - 4;
    binary[wheel_offset..wheel_offset + 4].copy_from_slice(&f32::NAN.to_bits().to_le_bytes());
    assert!(matches!(
        Demo::from_binary(&binary),
        Err(DemoError::Malformed { offset, .. }) if offset == wheel_offset
    ));

    // RON accepts NaN / inf literals; from_text must reject them as Malformed.
    let text = record_ticks(1).to_text().expect("text").replacen(
        "wheel_delta: 0.0",
        "wheel_delta: NaN",
        1,
    );
    assert!(matches!(
        Demo::from_text(&text),
        Err(DemoError::Malformed { .. })
    ));
}

#[test]
fn garbage_text_is_refused() {
    assert!(matches!(
        Demo::from_text("this is not a demo"),
        Err(DemoError::RonParse(_))
    ));
    assert!(matches!(
        Demo::from_text("Demo(format: 1, header: (seed: \"nope\"), frames: [], footer: ())"),
        Err(DemoError::RonParse(_))
    ));
}

#[test]
fn hand_edited_text_reads_and_is_no_longer_the_recording() {
    let demo = record_ticks(3);
    let text = demo.to_text().expect("text");
    // Edit the first frame's digest and add a comment: both are legal text.
    let original = demo.frames[0].digest;
    let edited = text.replacen(
        &format!("digest: {original}"),
        &format!("digest: {}\n            // tuned by hand", original ^ 0xff),
        1,
    );
    let parsed = Demo::from_text(&edited).expect("edited text still parses");
    assert_eq!(parsed.frames[0].digest, original ^ 0xff);
    assert_eq!(parsed.frames.len(), demo.frames.len());
    assert_ne!(parsed, demo);
}

#[test]
fn in_memory_version_is_checked_by_both_encoders() {
    let mut demo = record_ticks(1);
    demo.format = 7;
    assert!(matches!(
        demo.to_text(),
        Err(DemoError::UnknownVersion { found: 7, .. })
    ));
    assert!(matches!(
        demo.to_binary(),
        Err(DemoError::UnknownVersion { found: 7, .. })
    ));
}

#[test]
fn header_and_footer_survive_the_round_trip() {
    let mut demo = record_ticks(2);
    demo.header = DemoHeader {
        engine_version: "9.9.9".to_string(),
        scene: None,
        seed: u64::MAX,
        tick_rate: 120,
        input_delay: 3,
        peers: vec![4, 9],
        start_digest: demo.header.start_digest,
    };
    let demo = Demo::from_text(&demo.to_text().expect("text")).expect("parse");
    assert_eq!(demo.header.engine_version, "9.9.9");
    assert_eq!(demo.header.scene, None);
    assert_eq!(demo.header.seed, u64::MAX);
    assert_eq!(demo.header.tick_rate, 120);
    assert_eq!(demo.header.input_delay, 3);
    assert_eq!(demo.header.peers, vec![4, 9]);
    assert_eq!(demo.footer.tick_count, 2);
}
