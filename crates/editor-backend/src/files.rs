//! Directory listing for the editor's Project panel.
//!
//! The listing reads the same sandbox the scene commands may touch
//! (`<workspace>/assets` and `<workspace>/editor`), so the panel can only
//! show what the engine is allowed to read. Paths are exchanged relative to
//! the workspace root; the absolute location never leaves this module.

use std::fs;
use std::path::{Path, PathBuf};

use editor_protocol::{FileEntry, FileKind, FileListing};

use crate::remote::{ScenePath, ScenePathError, SceneRoots};
/// Why a listing request was rejected.
#[derive(Debug, thiserror::Error)]
pub enum ListingError {
    /// The path leaves the sandbox (`<workspace>/assets`, `<workspace>/editor`).
    #[error("path escapes the sandbox: {path}")]
    OutsideSandbox {
        /// The path as the client sent it.
        path: String,
    },
    /// The path exists but is not a directory.
    #[error("not a directory: {path}")]
    NotADirectory {
        /// The path as the client sent it.
        path: String,
    },
    /// The directory could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The path that failed to read.
        path: String,
        /// The filesystem error.
        #[source]
        source: std::io::Error,
    },
}

/// Lists one directory of the editor sandbox.
///
/// `raw` is the workspace-relative directory path: empty for the sandbox root,
/// `assets` or `editor` for the two sandbox roots, `assets/scenes` for a
/// directory inside one of them. The answer is sorted with directories first,
/// so the panel can show folders above files.
///
/// # Errors
///
/// [`ListingError::OutsideSandbox`] when the path leaves the sandbox,
/// [`ListingError::NotADirectory`] when the path is not a directory, and
/// [`ListingError::Io`] when the directory cannot be read.
pub fn list_directory(roots: &SceneRoots, raw: &str) -> Result<FileListing, ListingError> {
    let requested = raw.trim();
    if requested.is_empty() {
        return Ok(root_listing(roots));
    }
    let (directory, listed) = resolve_listing(roots, requested)?;
    let entries = read_entries(&directory, &listed).map_err(|source| ListingError::Io {
        path: requested.to_owned(),
        source,
    })?;
    let parent = parent_path(&listed);
    Ok(FileListing {
        path: listed,
        parent,
        entries,
    })
}

/// Resolves the requested directory inside the sandbox.
///
/// The answer is the absolute directory and its workspace-relative path:
/// the relative path comes from the resolved (lexically normalized) path,
/// so the raw request may carry `./`, a trailing slash or a duplicated
/// separator, and the panel still sees one canonical spelling.
fn resolve_listing(roots: &SceneRoots, requested: &str) -> Result<(PathBuf, String), ListingError> {
    let resolved = ScenePath::resolve(roots, requested).map_err(|error| match error {
        ScenePathError::Empty => ListingError::OutsideSandbox {
            path: requested.to_owned(),
        },
        ScenePathError::OutsideSandbox { path } => ListingError::OutsideSandbox { path },
    })?;
    let directory = resolved.as_path().to_path_buf();
    if !directory.is_dir() {
        return Err(ListingError::NotADirectory {
            path: requested.to_owned(),
        });
    }
    let listed = relative_path(roots, &directory).ok_or_else(|| ListingError::OutsideSandbox {
        path: requested.to_owned(),
    })?;
    Ok((directory, listed))
}

/// Reads one directory into listing entries, directories first.
///
/// `listed` is the workspace-relative path of the directory: the entries
/// carry it as their prefix, so the panel never learns an absolute path.
fn read_entries(directory: &Path, listed: &str) -> std::io::Result<Vec<FileEntry>> {
    let read = fs::read_dir(directory)?;
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // Hidden entries are not project content: the panel would only show
        // editor droppings (`.DS_Store`, `.gitkeep`).
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let kind = if file_type.is_dir() {
            FileKind::Directory
        } else {
            FileKind::File
        };
        let size = match kind {
            FileKind::Directory => 0,
            FileKind::File => entry.metadata().map(|meta| meta.len()).unwrap_or(0),
        };
        entries.push(FileEntry {
            path: join_relative(listed, &name),
            name,
            kind,
            size,
        });
    }
    // Directories first, then files, each group by name (case-insensitive).
    // The key is cached: the lowercase form is computed once per entry, not
    // on every comparison.
    entries.sort_by_cached_key(|entry| {
        (
            // Directories first: `false` sorts before `true`.
            matches!(entry.kind, FileKind::File),
            entry.name.to_lowercase(),
        )
    });
    Ok(entries)
}

/// The sandbox root: the two directories the engine may read and write.
fn root_listing(roots: &SceneRoots) -> FileListing {
    let entries = ["assets", "editor"]
        .into_iter()
        .filter(|name| {
            let directory = if *name == "assets" {
                roots.assets.as_path()
            } else {
                roots.editor.as_path()
            };
            directory.is_dir()
        })
        .map(|name| FileEntry {
            path: name.to_owned(),
            name: name.to_owned(),
            kind: FileKind::Directory,
            size: 0,
        })
        .collect();
    FileListing {
        path: String::new(),
        parent: None,
        entries,
    }
}

/// The parent of a listed directory; `None` for the sandbox root itself.
fn parent_path(listed: &str) -> Option<String> {
    if listed.is_empty() {
        return None;
    }
    let parent = Path::new(listed).parent()?;
    let parent = parent.to_string_lossy().replace('\\', "/");
    if parent == "." {
        Some(String::new())
    } else {
        Some(parent)
    }
}

/// The workspace-relative path of an entry inside the sandbox.
fn relative_path(roots: &SceneRoots, path: &Path) -> Option<String> {
    path.strip_prefix(&roots.root)
        .ok()
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
}

/// Joins a relative directory path and an entry name.
fn join_relative(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// The workspace root of a sandbox, for tests that need it.
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A sandbox in a temporary directory: `assets/` and `editor/` inside it.
    fn temp_sandbox(tag: &str) -> (SceneRoots, PathBuf) {
        let dir = std::env::temp_dir().join(format!("ornis-listing-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("assets/scenes")).expect("create sandbox");
        fs::create_dir_all(dir.join("editor")).expect("create sandbox");
        fs::write(dir.join("assets/scene.ron"), "()").expect("write file");
        fs::write(dir.join("assets/scenes/level.ron"), "()").expect("write file");
        (SceneRoots::new(&dir), dir)
    }

    #[test]
    fn root_listing_shows_the_two_sandbox_roots() {
        let (roots, _dir) = temp_sandbox("root");
        let listing = list_directory(&roots, "").expect("root lists");
        assert_eq!(listing.path, "");
        assert_eq!(listing.parent, None);
        let names: Vec<&str> = listing.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["assets", "editor"]);
        assert!(
            listing
                .entries
                .iter()
                .all(|e| e.kind == FileKind::Directory)
        );
    }

    #[test]
    fn directory_listing_sorts_folders_first_and_measures_files() {
        let (roots, _dir) = temp_sandbox("entries");
        let listing = list_directory(&roots, "assets").expect("assets lists");
        assert_eq!(listing.path, "assets");
        assert_eq!(listing.parent.as_deref(), Some(""));
        let first = &listing.entries[0];
        assert_eq!(first.name, "scenes");
        assert_eq!(first.kind, FileKind::Directory);
        assert_eq!(first.path, "assets/scenes");
        let scene = listing
            .entries
            .iter()
            .find(|entry| entry.name == "scene.ron")
            .expect("scene row");
        assert_eq!(scene.kind, FileKind::File);
        assert_eq!(scene.path, "assets/scene.ron");
        assert_eq!(scene.size, 2);
    }

    #[test]
    fn nested_directory_listing_names_its_parent() {
        let (roots, _dir) = temp_sandbox("parent");
        let listing = list_directory(&roots, "assets/scenes").expect("scenes list");
        assert_eq!(listing.path, "assets/scenes");
        assert_eq!(listing.parent.as_deref(), Some("assets"));
    }

    #[test]
    fn the_listed_path_is_canonical() {
        let (roots, _dir) = temp_sandbox("canonical");
        // `./assets/`, `assets` and `assets/` are one directory, and
        // `assets//scenes` is one spelling of `assets/scenes`: the panel must
        // not see several spellings of the same place.
        for raw in ["./assets/", "assets", "assets/"] {
            let listing = list_directory(&roots, raw).expect("lists");
            assert_eq!(listing.path, "assets", "raw: {raw}");
        }
        let listing = list_directory(&roots, "assets//scenes").expect("lists");
        assert_eq!(listing.path, "assets/scenes");
    }

    #[test]
    fn paths_outside_the_sandbox_are_rejected() {
        let (roots, _dir) = temp_sandbox("escape");
        let error = list_directory(&roots, "../").expect_err("parent path is refused");
        assert!(matches!(error, ListingError::OutsideSandbox { .. }));
        let error = list_directory(&roots, "crates").expect_err("sibling directory is refused");
        assert!(matches!(error, ListingError::OutsideSandbox { .. }));
    }

    #[test]
    fn a_file_is_not_a_directory() {
        let (roots, _dir) = temp_sandbox("file");
        let error = list_directory(&roots, "assets/scene.ron").expect_err("file is refused");
        assert!(matches!(error, ListingError::NotADirectory { .. }));
    }

    /// A link that points out of the sandbox must not become a window into
    /// the filesystem: the listing resolves the path and refuses it.
    #[cfg(unix)]
    #[test]
    fn a_symlink_out_of_the_sandbox_is_refused() {
        use std::os::unix::fs::symlink;

        let (roots, dir) = temp_sandbox("symlink");
        let outside = dir
            .parent()
            .expect("temp root")
            .join("ornis-listing-outside");
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(&outside).expect("create outside dir");
        fs::write(outside.join("secret.ron"), "()").expect("write outside file");

        // A directory link out of the sandbox.
        symlink(&outside, dir.join("assets/escape")).expect("create directory symlink");
        let error = list_directory(&roots, "assets/escape").expect_err("symlink is refused");
        assert!(
            matches!(error, ListingError::OutsideSandbox { .. }),
            "directory symlink out of the sandbox is refused: {error}"
        );

        // A file link out of the sandbox.
        symlink(outside.join("secret.ron"), dir.join("assets/leak.ron"))
            .expect("create file symlink");
        let error = list_directory(&roots, "assets/leak.ron").expect_err("symlink is refused");
        assert!(
            matches!(error, ListingError::OutsideSandbox { .. }),
            "file symlink out of the sandbox is refused: {error}"
        );

        let _ = fs::remove_dir_all(&outside);
    }

    /// A link that stays inside the sandbox is ordinary content: it lists.
    #[cfg(unix)]
    #[test]
    fn a_symlink_inside_the_sandbox_lists() {
        use std::os::unix::fs::symlink;

        let (roots, dir) = temp_sandbox("symlink-inside");
        symlink(dir.join("assets/scenes"), dir.join("assets/alias")).expect("create symlink");
        let listing = list_directory(&roots, "assets/alias").expect("symlink lists");
        assert_eq!(listing.path, "assets/alias");
        let names: Vec<&str> = listing.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["level.ron"], "the link lists its target");
    }
}
