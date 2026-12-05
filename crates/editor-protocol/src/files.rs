//! Wire types of the editor's file listing (`GET /api/files`).
//!
//! The listing is the frontend's view of the sandbox the engine may read and
//! write: `<workspace>/assets` and `<workspace>/editor`. One request lists one
//! directory, and every path in the answer is relative to the workspace root,
//! so the panel never learns an absolute path.

use serde::{Deserialize, Serialize};

/// What a listed entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    /// A directory that can be listed further.
    Directory,
    /// A regular file.
    File,
}

/// One entry of a directory listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// File or directory name, without path separators.
    pub name: String,
    /// Path relative to the workspace root (`assets/…`, `editor/…`).
    pub path: String,
    /// Whether the entry is a directory or a regular file.
    pub kind: FileKind,
    /// Size in bytes; `0` for directories.
    pub size: u64,
}

/// One directory listing: the sandbox root or one of its directories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileListing {
    /// Path of the listed directory relative to the workspace root; empty
    /// for the sandbox root.
    pub path: String,
    /// Path of the parent directory; `None` at the sandbox root.
    pub parent: Option<String>,
    /// Entries of the directory, directories first.
    pub entries: Vec<FileEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_round_trips_through_json() {
        let listing = FileListing {
            path: "assets".into(),
            parent: Some(String::new()),
            entries: vec![
                FileEntry {
                    name: "scenes".into(),
                    path: "assets/scenes".into(),
                    kind: FileKind::Directory,
                    size: 0,
                },
                FileEntry {
                    name: "scene.ron".into(),
                    path: "assets/scene.ron".into(),
                    kind: FileKind::File,
                    size: 2847,
                },
            ],
        };
        let text = serde_json::to_string(&listing).expect("listing serializes");
        let back: FileListing = serde_json::from_str(&text).expect("listing parses");
        assert_eq!(back, listing);
        // The kind is a plain tag, not an object: the frontend switches on it.
        assert!(text.contains("\"kind\":\"directory\""));
    }

    #[test]
    fn root_listing_has_no_parent() {
        let listing: FileListing =
            serde_json::from_str(r#"{"path":"","parent":null,"entries":[]}"#)
                .expect("root listing parses");
        assert_eq!(listing.path, "");
        assert_eq!(listing.parent, None);
        assert!(listing.entries.is_empty());
    }
}
