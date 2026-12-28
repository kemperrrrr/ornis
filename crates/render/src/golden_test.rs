//! Golden-frame helpers shared by the in-crate 2D pixel gates
//! (`sprite2d` and `tilemap`): locate, decode, encode and compare the
//! checked-in RGBA8 snapshots under `crates/render-tests/tests/data`.

use std::path::{Path, PathBuf};

/// RGB channel count before alpha.
const RGB: usize = 3;

/// Path of the golden `name` under `../render-tests/tests/data`.
fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../render-tests/tests/data")
        .join(name)
}

/// Decoded RGBA8 pixels of the golden `name`, which must be `size` pixels.
pub(crate) fn load_golden(name: &str, size: [u32; 2]) -> Vec<u8> {
    let path = golden_path(name);
    let bytes = std::fs::read(&path).expect("golden");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("png header");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("png size")];
    let info = reader.next_frame(&mut buf).expect("png frame");
    assert_eq!((info.width, info.height), (size[0], size[1]), "{name}");
    buf[..info.buffer_size()].to_vec()
}

/// Writes `pixels` (`size` RGBA8 pixels) as the golden `name`.
pub(crate) fn write_golden(name: &str, pixels: &[u8], size: [u32; 2]) {
    let path = golden_path(name);
    std::fs::create_dir_all(path.parent().expect("data dir")).expect("mkdir");
    let file = std::fs::File::create(&path).expect("create golden");
    let mut encoder = png::Encoder::new(file, size[0], size[1]);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .expect("png header")
        .write_image_data(pixels)
        .expect("png data");
    eprintln!("wrote {}", path.display());
}

/// Compares `pixels` (`size` RGBA8 pixels) with the golden `name`: at
/// most `budget` pixels may differ by more than `tol` on any RGB
/// channel. When the environment variable `write_env` is set, the frame
/// is written as the new golden instead.
pub(crate) fn assert_matches_golden(
    name: &str,
    pixels: &[u8],
    write_env: &str,
    size: [u32; 2],
    tol: u8,
    budget: usize,
) {
    if std::env::var_os(write_env).is_some() {
        write_golden(name, pixels, size);
        return;
    }
    let golden = load_golden(name, size);
    assert_eq!(pixels.len(), golden.len(), "{name}");
    let mut bad = 0usize;
    let mut worst = 0u8;
    for (a, b) in pixels.chunks_exact(4).zip(golden.chunks_exact(4)) {
        let delta = (0..RGB).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        worst = worst.max(delta);
        bad += usize::from(delta > tol);
    }
    eprintln!("{name}: bad={bad} (budget {budget}) worst={worst}");
    assert!(
        bad <= budget,
        "{name}: {bad} pixels differ by >{tol} (budget {budget}), worst {worst}"
    );
}
