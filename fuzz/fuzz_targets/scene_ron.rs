#![no_main]

//! Fuzzing of scene deserialization from RON — external input (scene
//! files from the editor and disk). Both the legacy four-field format and
//! the component/hierarchy format go through the same parser; a parsed
//! scene must also serialize without panicking. Garbage → Ok or Err, never
//! panic/abort.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data)
        && let Ok(scene) = ornis_assets::scene::Scene::from_ron(s)
    {
        let _ = scene.to_ron();
    }
});
