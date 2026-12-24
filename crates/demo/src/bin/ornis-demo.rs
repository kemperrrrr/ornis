//! Command-line tool for demo files: convert between the binary and text
//! forms, or print what a demo contains.
//!
//! ```sh
//! cargo run -p ornis-demo --bin ornis-demo -- convert session.ornis-rec session.ron
//! cargo run -p ornis-demo --bin ornis-demo -- convert session.ron session.ornis-rec --to binary
//! cargo run -p ornis-demo --bin ornis-demo -- info session.ornis-rec
//! ```

use std::process::ExitCode;

use ornis_demo::{Demo, DemoFormat};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ornis-demo: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Dispatches one command; `Err` carries the user-facing message.
fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("convert") => convert(&args[1..]),
        Some("info") => info(&args[1..]),
        Some("--help" | "-h" | "help") => {
            print_usage();
            Ok(())
        }
        Some(other) => {
            print_usage();
            Err(format!("unknown command `{other}`"))
        }
        None => {
            print_usage();
            Err("missing command".to_string())
        }
    }
}

/// `convert <input> <output> [--to binary|text]`.
fn convert(args: &[String]) -> Result<(), String> {
    let mut positional = Vec::new();
    let mut target = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--to" => {
                if target.is_some() {
                    return Err("duplicate --to flag".to_string());
                }
                let value = iter.next().ok_or("--to requires binary or text")?;
                target = Some(parse_format(value)?);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag `{other}`"));
            }
            other => positional.push(other.to_string()),
        }
    }
    let [input, output] = positional.as_slice() else {
        return Err("convert needs <input> and <output>".to_string());
    };
    let format = match target {
        Some(format) => format,
        None => DemoFormat::from_path(std::path::Path::new(output)).ok_or_else(|| {
            format!("cannot infer the output format from `{output}`; pass --to binary|text")
        })?,
    };
    let demo = Demo::load(input).map_err(|error| error.to_string())?;
    let bytes = demo.to_bytes(format).map_err(|error| error.to_string())?;
    std::fs::write(output, bytes).map_err(|error| error.to_string())?;
    println!("converted {input} -> {output} ({format:?})");
    Ok(())
}

/// `info <file>`.
fn info(args: &[String]) -> Result<(), String> {
    let [path] = args else {
        return Err("info needs exactly one demo file".to_string());
    };
    if path.starts_with('-') {
        return Err(format!("unknown flag `{path}`"));
    }
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let format = DemoFormat::detect(&bytes);
    let demo = Demo::from_bytes(&bytes).map_err(|error| error.to_string())?;
    println!("file:        {path}");
    println!("encoding:    {format:?}");
    println!("format:      {}", demo.format);
    println!("engine:      {}", demo.header.engine_version);
    println!(
        "scene:       {}",
        demo.header.scene.as_deref().unwrap_or("<none>")
    );
    println!("seed:        {}", demo.header.seed);
    println!("tick rate:   {}", demo.header.tick_rate);
    println!("input delay: {}", demo.header.input_delay);
    println!("peers:       {:?}", demo.header.peers);
    println!("start:       {:#018x}", demo.header.start_digest);
    println!("frames:      {}", demo.frames.len());
    println!("ticks:       {}", demo.footer.tick_count);
    println!("final:       {:#018x}", demo.footer.final_digest);
    Ok(())
}

/// Parses `binary`/`text` (case-insensitive).
fn parse_format(value: &str) -> Result<DemoFormat, String> {
    match value.to_ascii_lowercase().as_str() {
        "binary" | "bin" => Ok(DemoFormat::Binary),
        "text" | "ron" => Ok(DemoFormat::Text),
        other => Err(format!("unknown format `{other}`: use binary or text")),
    }
}

/// Prints the command overview to stdout.
fn print_usage() {
    println!(
        "ornis-demo: session demo files\n\
         \n\
         USAGE:\n  \
         ornis-demo convert <input> <output> [--to binary|text]\n  \
         ornis-demo info <file>\n\
         \n\
         The output extension selects the encoding when --to is omitted:\n  \
         .ornis-rec binary, .ron/.txt text."
    );
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use ornis_demo::DemoHeader;

    /// Owned argv slice, like the binary sees it.
    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|value| (*value).to_string()).collect()
    }

    /// Temporary directory removed automatically when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("ornis-demo-cli-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn parse_format_accepts_canonical_names_and_aliases() {
        assert_eq!(parse_format("binary"), Ok(DemoFormat::Binary));
        assert_eq!(parse_format("BIN"), Ok(DemoFormat::Binary));
        assert_eq!(parse_format("text"), Ok(DemoFormat::Text));
        assert_eq!(parse_format("ron"), Ok(DemoFormat::Text));
        assert!(parse_format("json").is_err());
        assert!(parse_format("").is_err());
    }

    #[test]
    fn convert_writes_both_encodings_and_info_reads_them() {
        let dir = TempDir::new("roundtrip");
        let text_in = dir.0.join("in.ron");
        let binary_out = dir.0.join("out.ornis-rec");
        let text_out = dir.0.join("out.ron");
        Demo::new(DemoHeader::default())
            .save(&text_in)
            .expect("save source");
        convert(&args(&[
            text_in.to_str().expect("utf8 path"),
            binary_out.to_str().expect("utf8 path"),
        ]))
        .expect("text -> binary");
        convert(&args(&[
            binary_out.to_str().expect("utf8 path"),
            text_out.to_str().expect("utf8 path"),
            "--to",
            "text",
        ]))
        .expect("binary -> text");
        let original = Demo::load(&text_in).expect("load original");
        assert_eq!(Demo::load(&binary_out).expect("load binary"), original);
        assert_eq!(Demo::load(&text_out).expect("load text"), original);
        info(&args(&[binary_out.to_str().expect("utf8 path")])).expect("info");
    }

    #[test]
    fn convert_and_info_reject_unknown_flags_duplicates_and_bad_arity() {
        assert!(convert(&args(&["in.ron", "out.ron", "--bogus"])).is_err());
        assert!(
            convert(&args(&[
                "in.ron", "out.ron", "--to", "text", "--to", "binary"
            ]))
            .is_err()
        );
        assert!(info(&args(&[])).is_err());
        assert!(info(&args(&["a.ron", "b.ron"])).is_err());
        assert!(info(&args(&["--bogus"])).is_err());
    }

    #[test]
    fn unknown_or_missing_command_reports_usage() {
        assert!(run(&args(&["bogus"])).is_err());
        assert!(run(&[]).is_err());
        assert!(run(&args(&["--help"])).is_ok());
    }
}
