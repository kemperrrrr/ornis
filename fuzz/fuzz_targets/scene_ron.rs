#![no_main]

//! Fuzzing of scene deserialization from RON — external input (scene
//! files from the editor and disk). Both the legacy four-field format and
//! the component/hierarchy format go through the same parser; a parsed
//! scene must serialize without panicking, and writing its own output
//! again must be byte-identical (the file format is stable). Garbage →
//! Ok or Err, never panic/abort.
//!
//! No let-chains here: the fuzz crate stays on edition 2021.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(s) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(scene) = ornis_assets::scene::Scene::from_ron(s) else {
        return;
    };
    // Both steps must succeed for an already parsed scene: a failure is
    // exactly the class of bug this target looks for.
    let first = scene
        .to_ron()
        .expect("a parsed scene must serialize");
    let reparsed = ornis_assets::scene::Scene::from_ron(&first)
        .expect("a serialized scene must parse back");
    let second = reparsed.to_ron().expect("a reparsed scene must serialize");
    assert_eq!(first, second, "scene serialization is not idempotent");
});
