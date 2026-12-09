#![no_main]

//! Fuzzing of scene deserialization from RON — external input (scene
//! files from the editor and disk). Both the legacy four-field format and
//! the component/hierarchy format go through the same parser; a parsed
//! scene must serialize without panicking, and writing its own output
//! again must be byte-identical (the file format is stable). Garbage →
//! Ok or Err, never panic/abort.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data)
        && let Ok(scene) = ornis_assets::scene::Scene::from_ron(s)
        && let Ok(first) = scene.to_ron()
        && let Ok(reparsed) = ornis_assets::scene::Scene::from_ron(&first)
    {
        let second = reparsed.to_ron().expect("a serialized scene must parse");
        assert_eq!(first, second, "scene serialization is not idempotent");
    }
});
